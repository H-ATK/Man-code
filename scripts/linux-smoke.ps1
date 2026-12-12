# linux-smoke.ps1 — 在 QEMU 里用 Alpine live 系统跑 lanc 的 Linux 冒烟。
#
# 依赖（本机没有 WSL/Docker 时的替代方案）：
#   1) Alpine virt ISO（如 alpine-virt-3.22.8-x86_64.iso）；
#   2) 从 ISO 里取出内核/initramfs（Windows 自带 bsdtar 能读 ISO）：
#        tar -xf alpine-virt.iso -C $out boot/vmlinuz-virt boot/initramfs-virt
#      用 -kernel/-initrd 启动，并传 console=ttyS0 才拿得到串口；
#   3) musl 静态的 lanc：cargo build --release -p lanc --target x86_64-unknown-linux-musl
#      （RUSTFLAGS='-C linker=rust-lld'）。
#
# 注意：
#   - 本机 QEMU 构建的 virtfs/9p 是 disabled，所以用 host 的 python http.server
#     在 10.0.2.2 上给 guest 传文件，不用 -virtfs；
#   - 加速用 -accel tcg（WHPX 能起，但 -kernel + console=ttyS0 下串口无输出）；
#   - -Full 需要 guest 里 apk add clang lld（TCG 下很慢），默认只跑不需要 clang 的步骤。
#
# 用法：
#   powershell -File scripts\linux-smoke.ps1 -Log out.log            # 基础步骤
#   powershell -File scripts\linux-smoke.ps1 -Full -Log out.log      # 加 build/run
param(
    [string]$Iso = 'C:\Users\20823\AppData\Local\Temp\alpine-virt.iso',
    [string]$Boot = "$env:TEMP\alpine-boot\boot",
    [string]$Share = "$env:TEMP\share",
    [int]$Port = 4610,
    [int]$HttpPort = 8765,
    [string]$Log = "$env:TEMP\linux-smoke.log",
    [bool]$Full = $false
)
$ErrorActionPreference = 'Stop'
$qemu = 'C:\Program Files\qemu\qemu-system-x86_64.exe'
Get-Process qemu-system-x86_64 -ErrorAction SilentlyContinue | Stop-Process -Force
New-Item -ItemType Directory -Path $Share -Force | Out-Null
Copy-Item 'C:\Users\20823\Desktop\Man语言开发\target\x86_64-unknown-linux-musl\release\lanc' (Join-Path $Share 'lanc') -Force

$http = Start-Process -FilePath 'python' -ArgumentList @('-m','http.server',"$HttpPort",'--bind','127.0.0.1','--directory',$Share) -PassThru -WindowStyle Hidden -RedirectStandardError "$env:TEMP\httpsrv.err"
Start-Sleep -Seconds 2

Start-Process -FilePath $qemu -ArgumentList @(
    '-accel','tcg','-m','2048','-smp','2',
    '-kernel',"$Boot\vmlinuz-virt",'-initrd',"$Boot\initramfs-virt",
    '-append','console=ttyS0',
    '-cdrom',$Iso,'-display','none',
    '-serial',"tcp:127.0.0.1:$Port,server=on,wait=off",
    '-netdev','user,id=n0','-device','virtio-net-pci,netdev=n0',
    '-no-reboot'
) -WindowStyle Hidden -RedirectStandardError "$env:TEMP\qemu-smoke.err" | Out-Null
Start-Sleep -Seconds 3

$c = New-Object System.Net.Sockets.TcpClient
for ($i=0; $i -lt 20; $i++) { try { $c.Connect('127.0.0.1',$Port); break } catch { Start-Sleep -Seconds 1 } }
if (-not $c.Connected) { throw 'serial connect failed' }
$stream = $c.GetStream()
$sb = New-Object System.Text.StringBuilder
$transcript = New-Object System.Text.StringBuilder

function Read-Until {
    param([string]$pattern, [int]$timeoutSec = 120)
    $deadline = [DateTime]::UtcNow.AddSeconds($timeoutSec)
    $buf = New-Object byte[] 8192
    while ([DateTime]::UtcNow -lt $deadline) {
        if ($stream.DataAvailable) {
            $n = $stream.Read($buf,0,$buf.Length)
            if ($n -gt 0) { [void]$sb.Append([Text.Encoding]::UTF8.GetString($buf,0,$n)) }
        } else { Start-Sleep -Milliseconds 120 }
        if ($sb.ToString() -match $pattern) { return $sb.ToString() }
    }
    return $sb.ToString()
}
function Send-Line {
    param([string]$line)
    $b = [Text.Encoding]::ASCII.GetBytes("$line`r")
    $stream.Write($b,0,$b.Length); $stream.Flush()
}
function Step {
    param([string]$cmd, [string]$pattern, [int]$t = 120)
    Send-Line $cmd
    $out = Read-Until $pattern $t
    [void]$transcript.Append("`n### $cmd`n")
    [void]$transcript.Append($out)
}

try {
    [void](Read-Until 'login:' 240)
    Send-Line 'root'
    [void](Read-Until '# ' 30)
    Step 'ip link set eth0 up; udhcpc -i eth0 -q -n; echo NET_DONE' 'NET_DONE' 90
    Step "wget -q -O /tmp/lanc http://10.0.2.2:$HttpPort/lanc && chmod +x /tmp/lanc && echo GET_OK" 'GET_OK' 120
    Step '/tmp/lanc --version; echo VERSION_DONE' 'VERSION_DONE' 30
    Step '/tmp/lanc doctor; echo DOCTOR_DONE' 'DOCTOR_DONE' 240
    Step 'mkdir -p /tmp/p && cd /tmp/p && /tmp/lanc new demo; echo NEW_DONE' 'NEW_DONE' 60
    Step 'cd /tmp/p/demo && ls; /tmp/lanc --check src/main.man; echo CHECK_DONE' 'CHECK_DONE' 60
    Step '/tmp/lanc --emit-ir src/main.man | head -3; echo IR_DONE' 'IR_DONE' 60
    Step '/tmp/lanc fmt --check src/main.man; echo FMT_DONE' 'FMT_DONE' 60
    Step '/tmp/lanc build 2>&1 | head -3; echo BUILD_USAGE_DONE' 'BUILD_USAGE_DONE' 60
    if ($Full) {
        Step 'printf "https://mirrors.tuna.tsinghua.edu.cn/alpine/v3.22/main\nhttps://mirrors.tuna.tsinghua.edu.cn/alpine/v3.22/community\n" > /etc/apk/repositories; apk update >/dev/null 2>&1; apk add --no-progress clang lld >/tmp/apk.log 2>&1; echo APK_ADD_DONE' 'APK_ADD_DONE' 2400
        Step 'cd /tmp/p/demo && /tmp/lanc build -o /tmp/demo.exe src/main.man; echo BUILD_DONE' 'BUILD_DONE' 300
        Step '/tmp/demo.exe; echo RUN_EXIT=$?' 'RUN_EXIT=' 120
    }
    Step 'echo ALL_DONE' 'ALL_DONE' 30
}
finally {
    [IO.File]::WriteAllText($Log, $transcript.ToString(), (New-Object Text.UTF8Encoding($false)))
    try { Send-Line 'poweroff' } catch {}
    Start-Sleep -Seconds 2
    Get-Process qemu-system-x86_64 -ErrorAction SilentlyContinue | Stop-Process -Force
    if (-not $http.HasExited) { $http | Stop-Process -Force }
    $c.Close()
}
Write-Output "log=$Log"
