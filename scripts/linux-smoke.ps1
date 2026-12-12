# linux-smoke.ps1 - run the musl-static `lanc` inside QEMU/Alpine (Linux host check).
#
# Why: this machine has no WSL/Docker; QEMU + Alpine live is the fallback.
# Prereqs:
#   1) Alpine virt ISO (e.g. alpine-virt-3.22.8-x86_64.iso);
#   2) extract kernel/initramfs: tar -xf <iso> -C $out boot/vmlinuz-virt boot/initramfs-virt
#      boot with -kernel/-initrd and console=ttyS0 (serial only works that way);
#   3) musl static lanc: cargo build --release -p lanc --target x86_64-unknown-linux-musl
#      (RUSTFLAGS='-C linker=rust-lld').
# Notes:
#   - this QEMU build has virtfs/9p disabled; we serve files from the host over
#     http://10.0.2.2:<HttpPort> with python -m http.server;
#   - -accel tcg (WHPX boots but gives no serial output with -kernel/console=ttyS0);
#   - capture rule: clear the buffer before each command and match a STANDALONE
#     output line (never a string that appears in the echoed command), otherwise
#     the echo of the command itself satisfies the match and every step returns
#     instantly (this bug made an earlier build/run attempt useless).
#
# Usage:
#   powershell -File scripts\linux-smoke.ps1 -Quick        # boot + 3 sanity cmds
#   powershell -File scripts\linux-smoke.ps1               # CLI/LSP/check/emit-ir/fmt
#   powershell -File scripts\linux-smoke.ps1 -BuildRun     # + apk clang/lld + build/run
param(
    [string]$Iso = 'C:\Users\20823\AppData\Local\Temp\alpine-virt.iso',
    [string]$Boot = "$env:TEMP\alpine-boot\boot",
    [string]$Share = "$env:TEMP\share",
    [string]$Lanc = 'C:\Users\20823\Desktop\Man语言开发\target\x86_64-unknown-linux-musl\release\lanc',
    [int]$Port = 4630,
    [int]$HttpPort = 8770,
    [string]$Log = "$env:TEMP\linux-smoke.log",
    [switch]$Quick,
    [switch]$BuildRun
)
$ErrorActionPreference = 'Stop'
$qemu = 'C:\Program Files\qemu\qemu-system-x86_64.exe'
Get-Process qemu-system-x86_64 -ErrorAction SilentlyContinue | Stop-Process -Force
New-Item -ItemType Directory -Path $Share -Force | Out-Null
Copy-Item $Lanc (Join-Path $Share 'lanc') -Force
$http = Start-Process -FilePath 'python' -ArgumentList @('-m','http.server',"$HttpPort",'--bind','127.0.0.1','--directory',$Share) -PassThru -WindowStyle Hidden -RedirectStandardError "$env:TEMP\httpsrv.err"
Start-Sleep -Seconds 2
Start-Process -FilePath $qemu -ArgumentList @('-accel','tcg','-m','2048','-smp','2','-kernel',"$Boot\vmlinuz-virt",'-initrd',"$Boot\initramfs-virt",'-append','console=ttyS0','-cdrom',$Iso,'-display','none','-serial',"tcp:127.0.0.1:$Port,server=on,wait=off",'-netdev','user,id=n0','-device','virtio-net-pci,netdev=n0','-no-reboot') -WindowStyle Hidden -RedirectStandardError "$env:TEMP\qemu-smoke.err" | Out-Null
Start-Sleep -Seconds 3
$c = New-Object System.Net.Sockets.TcpClient
for ($i=0; $i -lt 30; $i++) { try { $c.Connect('127.0.0.1',$Port); break } catch { Start-Sleep -Seconds 1 } }
if (-not $c.Connected) { throw 'serial connect failed' }
$stream = $c.GetStream()
$buf = New-Object byte[] 8192
$transcript = New-Object System.Text.StringBuilder

function Send-Line { param([string]$line) $b=[Text.Encoding]::ASCII.GetBytes("$line`r"); $stream.Write($b,0,$b.Length); $stream.Flush() }

# Read until a standalone output line matches $linePattern, or timeout.
# The buffer starts empty, so the echoed command line never satisfies a
# standalone match (it is prefixed by the prompt).
function Wait-Line {
    param([string]$linePattern, [int]$sec = 60)
    $sb = New-Object System.Text.StringBuilder
    $deadline = [DateTime]::UtcNow.AddSeconds($sec)
    while ([DateTime]::UtcNow -lt $deadline) {
        if ($stream.DataAvailable) {
            $n = $stream.Read($buf,0,$buf.Length)
            if ($n -gt 0) { [void]$sb.Append([Text.Encoding]::UTF8.GetString($buf,0,$n)) }
        } else { Start-Sleep -Milliseconds 120 }
        $text = $sb.ToString()
        if ($text -match $linePattern) { return $text }
    }
    return $sb.ToString()
}

# Send a command, wait for a standalone marker line, record, return output.
function Cmd {
    param([string]$line, [string]$marker, [int]$sec = 120)
    Send-Line $line
    $out = Wait-Line "(?m)^\s*$marker\s*$" $sec
    [void]$transcript.Append("`n### $line`n").Append($out)
    return $out
}

$ok = $true
try {
    [void](Wait-Line 'login:' 240)
    Send-Line 'root'
    [void](Wait-Line '(?m)^[^\r\n]*#\s*$' 30)
    [void](Cmd 'ip link set eth0 up; udhcpc -i eth0 -q -n 2>/dev/null; echo NET_OK' 'NET_OK' 90)
    [void](Cmd "wget -q -O /tmp/lanc http://10.0.2.2:$HttpPort/lanc && chmod +x /tmp/lanc && /tmp/lanc --version; echo VER_OK" 'VER_OK' 90)
    if ($Quick) {
        [void](Cmd 'uname -m; ls / | head -3; echo QUICK_OK' 'QUICK_OK' 60)
    } else {
        [void](Cmd '/tmp/lanc doctor; echo DOC_OK' 'DOC_OK' 240)
        [void](Cmd 'mkdir -p /tmp/p && cd /tmp/p && /tmp/lanc new demo >/dev/null 2>&1; cd demo && /tmp/lanc --check src/main.man; echo CHK_OK' 'CHK_OK' 120)
        [void](Cmd 'cd /tmp/p/demo && /tmp/lanc --emit-ir src/main.man | head -2; echo IR_OK' 'IR_OK' 60)
        [void](Cmd 'cd /tmp/p/demo && /tmp/lanc fmt --check src/main.man; echo FMT_OK' 'FMT_OK' 60)
    }
    if ($BuildRun) {
        [void](Cmd 'printf "https://mirrors.tuna.tsinghua.edu.cn/alpine/v3.22/main\nhttps://mirrors.tuna.tsinghua.edu.cn/alpine/v3.22/community\n" > /etc/apk/repositories; (apk add --no-progress clang lld >/tmp/apk.log 2>&1; touch /tmp/apk.done) & echo APK_STARTED' 'APK_STARTED' 30)
        $ready = $false
        for ($i = 0; $i -lt 120; $i++) {
            $o = Cmd 'ls /tmp/apk.done >/dev/null 2>&1 && echo APK_DONE' 'APK_DONE' 10
            if ($o -match '(?m)^\s*APK_DONE\s*$') { $ready = $true; break }
            Start-Sleep -Seconds 15
        }
        if ($ready) {
            [void](Cmd 'which clang lld; tail -3 /tmp/apk.log; echo TOOLS_OK' 'TOOLS_OK' 30)
            # `lanc build` 不接受 -o：项目模式产物固定 target/<name>（build.rs 契约）。
            [void](Cmd 'cd /tmp/p/demo && /tmp/lanc build; echo "BUILD_EXIT=$?"; ls -l target 2>&1; echo BUILD_OK' 'BUILD_OK' 240)
            [void](Cmd 'cd /tmp/p/demo && ./target/demo; echo "RUN_EXIT=$?"; echo RUN_OK' 'RUN_OK' 60)
        } else {
            [void]$transcript.Append("`napk add timed out`n"); $ok = $false
        }
    }
}
finally {
    [IO.File]::WriteAllText($Log, $transcript.ToString(), (New-Object Text.UTF8Encoding($false)))
    try { Send-Line 'poweroff' } catch {}
    Start-Sleep -Seconds 2
    Get-Process qemu-system-x86_64 -ErrorAction SilentlyContinue | Stop-Process -Force
    if (-not $http.HasExited) { $http | Stop-Process -Force }
    $c.Close()
}
Write-Output "log=$Log ok=$ok"
