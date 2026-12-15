# linux-package-smoke.ps1 - verify dist/package.sh on a real Linux host (QEMU + Alpine).
#
# Pending-list item: "dist/package.sh 未在 Linux 验证".  This boots Alpine from the
# virt ISO, copies a minimal repo tree (Cargo.toml + README + mans.toml + dist/package.sh
# + dist/linux/install.sh + a musl-static target/release/lanc) over HTTP, runs
# `SKIP_BUILD=1 sh dist/package.sh`, and checks the produced tar.zst:
#   - portable tar.zst + SHA256SUMS + manifest.json exist and hash-check passes
#   - manifest fields: schema=1, product=man-lang, version, host, kind=portable-tar.zst, files
#   - tarball extracts; bin/lanc --version works; --check compiles a tiny program;
#     install.sh is executable; manifest.json is inside the tarball
#
# Prereqs (same as scripts/linux-smoke.ps1):
#   1) Alpine virt ISO + extracted boot/vmlinuz-virt + boot/initramfs-virt
#   2) musl static lanc: cargo build --release -p lanc --target x86_64-unknown-linux-musl
#   3) QEMU: C:\Program Files\qemu\qemu-system-x86_64.exe
#
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\linux-package-smoke.ps1
# Exit 0 = all assertions passed; 1 = something failed (see -Log transcript).

param(
    [string]$Iso = "$env:TEMP\alpine-virt.iso",
    [string]$Boot = "$env:TEMP\alpine-boot\boot",
    [string]$Share = "$env:TEMP\pkg-smoke-share",
    [string]$Lanc = '',
    [int]$Port = 4632,
    [int]$HttpPort = 8772,
    [string]$Log = "$env:TEMP\linux-package-smoke.log"
)

$ErrorActionPreference = 'Stop'
$qemu = 'C:\Program Files\qemu\qemu-system-x86_64.exe'
$repo = Split-Path -Parent $PSScriptRoot
if (-not $Lanc) { $Lanc = Join-Path $repo 'target\x86_64-unknown-linux-musl\release\lanc' }

foreach ($p in @($Iso, "$Boot\vmlinuz-virt", "$Boot\initramfs-virt", $Lanc, $qemu)) {
    if (-not (Test-Path $p)) { Write-Output "missing prerequisite: $p"; exit 2 }
}

# ---- build a minimal repo tree served over HTTP -------------------------------
Get-Process qemu-system-x86_64 -ErrorAction SilentlyContinue | Stop-Process -Force
if (Test-Path $Share) { Remove-Item $Share -Recurse -Force }
$src = Join-Path $Share 'repo'
New-Item -ItemType Directory -Path (Join-Path $src 'dist\linux'), (Join-Path $src 'target\release') -Force | Out-Null
Copy-Item (Join-Path $repo 'Cargo.toml') (Join-Path $src 'Cargo.toml') -Force
Copy-Item (Join-Path $repo 'README.md') (Join-Path $src 'README.md') -Force
Copy-Item (Join-Path $repo 'mans.toml') (Join-Path $src 'mans.toml') -Force
Copy-Item (Join-Path $repo 'dist\package.sh') (Join-Path $src 'dist\package.sh') -Force
Copy-Item (Join-Path $repo 'dist\linux\install.sh') (Join-Path $src 'dist\linux\install.sh') -Force
Copy-Item $Lanc (Join-Path $src 'target\release\lanc') -Force
# The host working tree may hold CRLF `.sh` files (git index is LF; a real Linux
# checkout gets LF).  Normalize the text files we serve so the guest sees what a
# clone would see; otherwise `sh dist/package.sh` dies on `\r` (`set: illegal option`).
$utf8 = New-Object Text.UTF8Encoding($false)
foreach ($rel in @('Cargo.toml', 'README.md', 'mans.toml', 'dist\package.sh', 'dist\linux\install.sh')) {
    $p = Join-Path $src $rel
    $t = [IO.File]::ReadAllText($p, [Text.Encoding]::UTF8)
    [IO.File]::WriteAllText($p, $t.Replace("`r`n", "`n"), $utf8)
}
$tar = Join-Path $env:ProgramFiles 'Git\usr\bin\tar.exe'
if (-not (Test-Path $tar)) { $tar = 'C:\Users\20823\git\usr\bin\tar.exe' }
if (-not (Test-Path $tar)) { $tar = 'tar.exe' }
& $tar -cf (Join-Path $Share 'repo.tar') -C $src .
if (-not (Test-Path (Join-Path $Share 'repo.tar'))) { Write-Output 'tar failed'; exit 2 }

# Guest-side install chain (served over HTTP): avoids a very long serial command line
# and keeps the DONE marker out of the echoed command.
$chain = @'
#!/bin/sh
rm -rf /tmp/inst
sh /tmp/man/install.sh --prefix /tmp/inst >/tmp/inst.log 2>&1
echo "INST_EXIT=$?"
ls -l /tmp/inst/bin 2>&1
tail -5 /tmp/inst.log
echo "INST""_DONE"
'@
[IO.File]::WriteAllText((Join-Path $Share 'install-chain.sh'), $chain.Replace("`r`n", "`n"), $utf8)

$http = Start-Process -FilePath 'python' -ArgumentList @('-m', 'http.server', "$HttpPort", '--bind', '127.0.0.1', '--directory', $Share) -PassThru -WindowStyle Hidden -RedirectStandardError "$env:TEMP\pkg-http.err"
Start-Sleep -Seconds 2
Start-Process -FilePath $qemu -ArgumentList @('-accel', 'tcg', '-m', '2048', '-smp', '2', '-kernel', "$Boot\vmlinuz-virt", '-initrd', "$Boot\initramfs-virt", '-append', 'console=ttyS0', '-cdrom', $Iso, '-display', 'none', '-serial', "tcp:127.0.0.1:$Port,server=on,wait=off", '-netdev', 'user,id=n0', '-device', 'virtio-net-pci,netdev=n0', '-no-reboot') -WindowStyle Hidden -RedirectStandardError "$env:TEMP\pkg-qemu.err" | Out-Null
Start-Sleep -Seconds 3
$c = New-Object System.Net.Sockets.TcpClient
for ($i = 0; $i -lt 30; $i++) { try { $c.Connect('127.0.0.1', $Port); break } catch { Start-Sleep -Seconds 1 } }
if (-not $c.Connected) { throw 'serial connect failed' }
$stream = $c.GetStream()
$buf = New-Object byte[] 8192
$transcript = New-Object System.Text.StringBuilder

function Send-Line { param([string]$line) $b = [Text.Encoding]::ASCII.GetBytes("$line`r"); $stream.Write($b, 0, $b.Length); $stream.Flush() }

function Wait-Line {
    param([string]$linePattern, [int]$sec = 60)
    $sb = New-Object System.Text.StringBuilder
    $deadline = [DateTime]::UtcNow.AddSeconds($sec)
    while ([DateTime]::UtcNow -lt $deadline) {
        if ($stream.DataAvailable) {
            $n = $stream.Read($buf, 0, $buf.Length)
            if ($n -gt 0) { [void]$sb.Append([Text.Encoding]::UTF8.GetString($buf, 0, $n)) }
        } else { Start-Sleep -Milliseconds 120 }
        $text = $sb.ToString()
        if ($text -match $linePattern) { return $text }
    }
    return $sb.ToString()
}

function Cmd {
    param([string]$line, [string]$marker, [int]$sec = 120)
    Send-Line $line
    $out = Wait-Line "(?m)^\s*$marker\s*$" $sec
    [void]$transcript.Append("`n### $line`n").Append($out)
    return $out
}

$ok = $true
function Check {
    param([string]$name, [string]$text, [string]$pattern)
    if ($text -match $pattern) {
        [void]$transcript.Append("`nPASS: $name`n")
        Write-Output "PASS: $name"
    } else {
        [void]$transcript.Append("`nFAIL: $name (expected /$pattern/)`n")
        Write-Output "FAIL: $name"
        $script:ok = $false
    }
}

try {
    [void](Wait-Line 'login:' 240)
    Send-Line 'root'
    [void](Wait-Line '(?m)^[^\r\n]*#\s*$' 30)
    [void](Cmd 'ip link set eth0 up; udhcpc -i eth0 -q -n 2>/dev/null; echo NET_OK' 'NET_OK' 90)

    # Alpine mirror + packages needed by package.sh (GNU tar for --zstd, zstd, jq).
    [void](Cmd 'printf "https://mirrors.tuna.tsinghua.edu.cn/alpine/v3.22/main\nhttps://mirrors.tuna.tsinghua.edu.cn/alpine/v3.22/community\n" > /etc/apk/repositories; (apk add --no-progress tar zstd jq >/tmp/apk.log 2>&1; touch /tmp/apk.done) & echo APK_STARTED' 'APK_STARTED' 30)
    $ready = $false
    for ($i = 0; $i -lt 90; $i++) {
        $o = Cmd 'ls /tmp/apk.done >/dev/null 2>&1 && echo APK_DONE' 'APK_DONE' 10
        if ($o -match '(?m)^\s*APK_DONE\s*$') { $ready = $true; break }
        Start-Sleep -Seconds 10
    }
    if (-not $ready) {
        [void]$transcript.Append("`napk add timed out`n")
        Write-Output 'FAIL: apk add timed out'
        $ok = $false
    } else {
        $o = Cmd 'which tar zstd jq; tar --version | head -1; echo TOOLS_OK' 'TOOLS_OK' 30
        Check 'tools (tar/zstd/jq) available' $o 'TOOLS_OK'

        $o = Cmd "wget -q -O /tmp/repo.tar http://10.0.2.2:$HttpPort/repo.tar && mkdir -p /tmp/repo && tar -xf /tmp/repo.tar -C /tmp/repo && ls /tmp/repo; echo GET_OK" 'GET_OK' 90
        Check 'minimal repo tree served + extracted' $o 'Cargo.toml'

        $o = Cmd 'cd /tmp/repo && SKIP_BUILD=1 sh dist/package.sh; echo "PKG_EXIT=$?"' 'PKG_EXIT=[0-9]+' 180
        Check 'package.sh exit 0' $o 'PKG_EXIT=0'
        Check 'package.sh reports tarball' $o 'portable\.tar\.zst'

        $o = Cmd 'ls -l /tmp/repo/dist/out; echo LS_OK' 'LS_OK' 30
        Check 'tarball + SHA256SUMS + manifest.json in dist/out' $o 'SHA256SUMS'
        Check 'tarball named man-lang-<ver>-<host>-portable.tar.zst' $o 'man-lang-[0-9.]+-x86_64-unknown-linux-gnu-portable\.tar\.zst'

        $o = Cmd 'cd /tmp/repo/dist/out && sha256sum -c SHA256SUMS; echo "SUM_EXIT=$?"' 'SUM_EXIT=[0-9]+' 60
        Check 'SHA256SUMS verifies' $o 'SUM_EXIT=0'
        Check 'sha256sum prints OK' $o ': OK'

        $o = Cmd 'cd /tmp/repo && jq -rM ".schema, .product, .version, .host, .kind, (.files|length)" dist/stage/manifest.json; echo MAN_OK' 'MAN_OK' 30
        Check 'manifest schema=1' $o '(?m)^1\s*$'
        Check 'manifest product=man-lang' $o '(?m)^man-lang\s*$'
        Check 'manifest version=0.1.0' $o '(?m)^0\.1\.0\s*$'
        Check 'manifest host=x86_64-unknown-linux-gnu' $o '(?m)^x86_64-unknown-linux-gnu\s*$'
        Check 'manifest kind=portable-tar.zst' $o '(?m)^portable-tar\.zst\s*$'
        Check 'manifest files = 4 (README/mans.toml/install.sh/bin/lanc)' $o '(?m)^4\s*$'

        $o = Cmd 'mkdir -p /tmp/man && tar --zstd -xf /tmp/repo/dist/out/man-lang-0.1.0-x86_64-unknown-linux-gnu-portable.tar.zst -C /tmp/man && ls -l /tmp/man /tmp/man/bin; echo X_OK' 'X_OK' 60
        Check 'tarball extracts (install.sh inside)' $o 'install\.sh'
        Check 'tarball extracts (manifest.json inside)' $o 'manifest\.json'
        Check 'tarball extracts (README.md inside)' $o 'README\.md'
        $o = Cmd 'test -x /tmp/man/bin/lanc && echo LANC_EXEC; echo "LX_EXIT=$?"' 'LX_EXIT=[0-9]+' 30
        Check 'packaged bin/lanc is executable' $o 'LANC_EXEC'

        $o = Cmd '/tmp/man/bin/lanc --version; echo "VER_EXIT=$?"' 'VER_EXIT=[0-9]+' 60
        Check 'packaged lanc --version exit 0' $o 'VER_EXIT=0'
        Check 'packaged lanc --version prints lanc 0.1.0' $o 'lanc 0\.1\.0'

        $o = Cmd 'mkdir -p /tmp/p && printf "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    print(\"hello @{1i64}\")\n    return 0i64\n}\n" > /tmp/p/h.man && /tmp/man/bin/lanc --check /tmp/p/h.man; echo "CHK_EXIT=$?"' 'CHK_EXIT=[0-9]+' 60
        Check 'packaged lanc --check exit 0 on hello.man' $o 'CHK_EXIT=0'

        $o = Cmd 'test -x /tmp/man/install.sh && echo INSTALL_EXEC; echo "IE_EXIT=$?"' 'IE_EXIT=[0-9]+' 30
        Check 'install.sh is executable' $o 'INSTALL_EXEC'

        # #8 全链路：把 tar.zst 解包目录直接交给 install.sh（--prefix 非默认）→ 跑 → 卸载干净。
        # 安装命令放到 guest 脚本里（HTTP 取），避免超长串口命令行与回显标记干扰。
        $o = Cmd "wget -q -O /tmp/ic.sh http://10.0.2.2:$HttpPort/install-chain.sh && sh /tmp/ic.sh" 'INST_DONE' 90
        Check 'install.sh --prefix from tar.zst exit 0' $o 'INST_EXIT=0'
        Check 'installed bin/lanc exists' $o 'lanc'
        $o = Cmd '/tmp/inst/bin/lanc --version >/tmp/iv.txt 2>&1; echo "IV_EXIT=$?"; head -1 /tmp/iv.txt; echo "IV""_DONE"' 'IV_DONE' 30
        Check 'installed lanc --version exit 0' $o 'IV_EXIT=0'
        Check 'installed lanc prints lanc 0.1.0' $o 'lanc 0\.1\.0'
        $o = Cmd 'sh /tmp/man/install.sh --uninstall --prefix /tmp/inst >/tmp/un.log 2>&1; echo "UN_EXIT=$?"; test ! -e /tmp/inst/bin/lanc && echo UN_CLEAN; echo "UN""_DONE"' 'UN_DONE' 60
        Check 'install.sh --uninstall exit 0' $o 'UN_EXIT=0'
        Check 'uninstall removed bin/lanc' $o 'UN_CLEAN'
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
if (-not $ok) { exit 1 }
