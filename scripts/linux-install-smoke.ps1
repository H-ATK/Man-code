# linux-install-smoke.ps1 - run the new D61 install.sh inside QEMU/Alpine (real Linux host).
#
# Why: the local Git Bash has no ln/chmod/sha256sum, so the Linux tar installer can only
# be exercised for real inside a Linux guest. This boots Alpine (kernel/initramfs taken
# from the virt ISO), serves a portable package over HTTP, and drives install/uninstall
# over the serial console.
#
# Prereqs (same as scripts/linux-smoke.ps1):
#   1) Alpine virt ISO + extracted boot/vmlinuz-virt + boot/initramfs-virt
#   2) musl static lanc: cargo build --release -p lanc --target x86_64-unknown-linux-musl
#   3) QEMU: C:\Program Files\qemu\qemu-system-x86_64.exe
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\linux-install-smoke.ps1
#
# Exit 0 = all D61 assertions passed; 1 = something failed (see -Log transcript).

param(
    [string]$Iso = "$env:TEMP\alpine-virt.iso",
    [string]$Boot = "$env:TEMP\alpine-boot\boot",
    [string]$Share = "$env:TEMP\d61-share",
    [string]$Lanc = '',
    [int]$Port = 4631,
    [int]$HttpPort = 8771,
    [string]$Log = "$env:TEMP\d61-linux-install.log"
)

$ErrorActionPreference = 'Stop'
$qemu = 'C:\Program Files\qemu\qemu-system-x86_64.exe'
$repo = Split-Path -Parent $PSScriptRoot
if (-not $Lanc) { $Lanc = Join-Path $repo 'target\x86_64-unknown-linux-musl\release\lanc' }

foreach ($p in @($Iso, "$Boot\vmlinuz-virt", "$Boot\initramfs-virt", $Lanc, $qemu)) {
    if (-not (Test-Path $p)) { Write-Output "missing prerequisite: $p"; exit 2 }
}

# ---- build the portable package served over HTTP -------------------------------
Get-Process qemu-system-x86_64 -ErrorAction SilentlyContinue | Stop-Process -Force
if (Test-Path $Share) { Remove-Item $Share -Recurse -Force }
New-Item -ItemType Directory -Path (Join-Path $Share 'pkg') -Force | Out-Null
$pkg = Join-Path $Share 'pkg'
New-Item -ItemType Directory -Path (Join-Path $pkg 'bin') -Force | Out-Null
Copy-Item $Lanc (Join-Path $pkg 'bin\lanc') -Force
Copy-Item (Join-Path $repo 'README.md') (Join-Path $pkg 'README.md') -Force
Copy-Item (Join-Path $repo 'mans.toml') (Join-Path $pkg 'mans.toml') -Force
Copy-Item (Join-Path $repo 'LICENSE') (Join-Path $pkg 'LICENSE') -Force
Copy-Item (Join-Path $repo 'dist\linux\install.sh') (Join-Path $pkg 'install.sh') -Force
'{"version":"0.1.0","product":"man-lang"}' | Set-Content -LiteralPath (Join-Path $pkg 'manifest.json') -Encoding ASCII
$tar = Join-Path $env:ProgramFiles 'Git\usr\bin\tar.exe'
if (-not (Test-Path $tar)) { $tar = 'C:\Users\20823\git\usr\bin\tar.exe' }
if (-not (Test-Path $tar)) { $tar = 'tar.exe' }
& $tar -czf (Join-Path $Share 'pkg.tgz') -C $pkg .
if (-not (Test-Path (Join-Path $Share 'pkg.tgz'))) { Write-Output 'tar failed'; exit 2 }

$http = Start-Process -FilePath 'python' -ArgumentList @('-m', 'http.server', "$HttpPort", '--bind', '127.0.0.1', '--directory', $Share) -PassThru -WindowStyle Hidden -RedirectStandardError "$env:TEMP\d61-http.err"
Start-Sleep -Seconds 2
if ($http.HasExited) { Write-Output "http server failed (port $HttpPort busy?)"; exit 2 }

Start-Process -FilePath $qemu -ArgumentList @(
    '-accel', 'tcg', '-m', '2048', '-smp', '2',
    '-kernel', "$Boot\vmlinuz-virt", '-initrd', "$Boot\initramfs-virt",
    '-append', 'console=ttyS0',
    '-cdrom', $Iso, '-display', 'none',
    '-serial', "tcp:127.0.0.1:$Port,server=on,wait=off",
    '-netdev', 'user,id=n0', '-device', 'virtio-net-pci,netdev=n0',
    '-no-reboot') -WindowStyle Hidden -RedirectStandardError "$env:TEMP\d61-qemu.err" | Out-Null
Start-Sleep -Seconds 3

$c = New-Object System.Net.Sockets.TcpClient
for ($i = 0; $i -lt 30; $i++) {
    try { $c.Connect('127.0.0.1', $Port); break } catch { Start-Sleep -Seconds 1 }
}
if (-not $c.Connected) { Write-Output 'serial connect failed'; exit 2 }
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
        }
        else { Start-Sleep -Milliseconds 120 }
        $text = $sb.ToString()
        if ($text -match $linePattern) { return $text }
    }
    return $sb.ToString()
}

function Cmd {
    param([string]$line, [string]$marker, [int]$sec = 120)
    Send-Line $line
    $out = Wait-Line "(?m)^\s*($marker)\s*$" $sec
    [void]$transcript.Append("`n### $line`n").Append($out)
    return $out
}

$failures = New-Object System.Collections.Generic.List[string]
function Expect {
    param([string]$Name, [string]$Pattern)
    if ($transcript.ToString() -match $Pattern) { Write-Host "PASS: $Name" }
    else { Write-Host "FAIL: $Name" -ForegroundColor Red; $failures.Add($Name) }
}
function Reject {
    param([string]$Name, [string]$Pattern)
    if ($transcript.ToString() -match $Pattern) { Write-Host "FAIL: $Name" -ForegroundColor Red; $failures.Add($Name) }
    else { Write-Host "PASS: $Name (absent)" }
}

try {
    [void](Wait-Line 'login:' 300)
    Send-Line 'root'
    [void](Wait-Line '(?m)^[^\r\n]*#\s*$' 60)

    [void](Cmd 'ip link set eth0 up; udhcpc -i eth0 -q -n 2>/dev/null; echo NET_OK' 'NET_OK' 120)

    [void](Cmd "wget -qO /tmp/pkg.tgz http://10.0.2.2:$HttpPort/pkg.tgz && mkdir -p /tmp/pkg && tar -xzf /tmp/pkg.tgz -C /tmp/pkg && echo FETCH_OK || echo FETCH_FAIL" 'FETCH_OK|FETCH_FAIL' 120)
    [void](Cmd 'cd /tmp/pkg && sh install.sh --prefix /tmp/inst >/tmp/inst.log 2>&1; echo "INSTALL_EXIT=$?"; echo INSTALL_DONE' 'INSTALL_DONE' 180)
    [void](Cmd 'test -f /tmp/inst/lib/man/install-manifest.json && echo MANIFEST_OK || echo MANIFEST_FAIL; grep -q "\"created_root\": true" /tmp/inst/lib/man/install-manifest.json && echo ROOTFLAG_OK || echo ROOTFLAG_FAIL; s=$(sha256sum /tmp/inst/lib/man/bin/lanc | cut -d" " -f1); grep -q "$s" /tmp/inst/lib/man/install-manifest.json && echo SHA_OK || echo SHA_FAIL; test -L /tmp/inst/bin/lanc && echo SYMLINK_OK || echo SYMLINK_NOTLINK; test -x /tmp/inst/bin/lanc && echo EXEC_OK || echo EXEC_FAIL; echo META_DONE' 'META_DONE' 120)
    [void](Cmd '/tmp/inst/lib/man/bin/lanc --version; echo VER_DONE' 'VER_DONE' 120)
    [void](Cmd 'echo keep > /tmp/inst/lib/man/private.txt; echo PRIV_OK' 'PRIV_OK' 60)

    [void](Cmd 'cd /tmp/pkg && sh install.sh --prefix /tmp/inst --uninstall >/tmp/un1.log 2>&1; echo "UN1_EXIT=$?"; echo UN1_DONE' 'UN1_DONE' 120)
    [void](Cmd 'test -f /tmp/inst/lib/man/private.txt && echo USERFILE_OK || echo USERFILE_FAIL; test -e /tmp/inst/bin/lanc && echo BINLEFT || echo BINGONE; test -e /tmp/inst/lib/man/install-manifest.json && echo MANLEFT || echo MANGONE; echo CHECK1_DONE' 'CHECK1_DONE' 60)
    [void](Cmd 'cd /tmp/pkg && sh install.sh --prefix /tmp/inst --uninstall >/tmp/un2.log 2>&1; echo "UN2_EXIT=$?"; cat /tmp/un2.log; echo UN2_DONE' 'UN2_DONE' 120)
    # created_root: a fresh prefix must be removed by uninstall (no user files kept there).
    [void](Cmd 'rm -rf /tmp/inst; cd /tmp/pkg && sh install.sh --prefix /tmp/inst3 >/dev/null 2>&1; echo "I3_EXIT=$?"; sh install.sh --prefix /tmp/inst3 --uninstall >/dev/null 2>&1; echo "U3_EXIT=$?"; test -e /tmp/inst3 && echo ROOTDIR_LEFT || echo ROOTDIR_GONE; echo ROOTTEST_DONE' 'ROOTTEST_DONE' 180)

    [void](Cmd 'printf "export FOO=1\n" > /tmp/ref; mkdir -p /tmp/home; cp /tmp/ref /tmp/home/.bashrc; HOME=/tmp/home SHELL=/bin/bash sh /tmp/pkg/install.sh --prefix /tmp/inst2 --modify-path >/dev/null 2>&1; echo "MK_INSTALL=$?"; grep -q "# >>> man-lang >>>" /tmp/home/.bashrc && echo MARK_IN_OK || echo MARK_IN_FAIL; echo MARK_DONE' 'MARK_DONE' 120)
    [void](Cmd 'HOME=/tmp/home sh /tmp/pkg/install.sh --prefix /tmp/inst2 --uninstall >/dev/null 2>&1; echo "MK_UNINSTALL=$?"; diff /tmp/ref /tmp/home/.bashrc >/dev/null 2>&1 && echo HOME_RESTORED || echo HOME_DIFF; test -e /tmp/inst2 && echo MKROOT_LEFT || echo MKROOT_GONE; echo CHECK2_DONE' 'CHECK2_DONE' 120)

    Write-Host ""
    Write-Host "== assertions =="
    Expect 'network up' '(?m)^\s*NET_OK\s*$'
    Expect 'package fetched+extracted' '(?m)^\s*FETCH_OK\s*$'
    Expect 'install exit 0' 'INSTALL_EXIT=0'
    Expect 'manifest written' '(?m)^\s*MANIFEST_OK\s*$'
    Expect 'manifest created_root=true' '(?m)^\s*ROOTFLAG_OK\s*$'
    Expect 'manifest sha256 matches' '(?m)^\s*SHA_OK\s*$'
    Expect 'bin/lanc is a symlink' '(?m)^\s*SYMLINK_OK\s*$'
    Expect 'bin/lanc executable' '(?m)^\s*EXEC_OK\s*$'
    Expect 'installed lanc runs (musl)' 'lanc \d'
    Expect 'user file survived uninstall' '(?m)^\s*USERFILE_OK\s*$'
    Expect 'bin/lanc removed' '(?m)^\s*BINGONE\s*$'
    Expect 'manifest removed' '(?m)^\s*MANGONE\s*$'
    Expect 'install root removed (fresh prefix)' '(?m)^\s*ROOTDIR_GONE\s*$'
    Expect 'fresh-prefix install exit 0' 'I3_EXIT=0'
    Expect 'fresh-prefix uninstall exit 0' 'U3_EXIT=0'
    Expect 'first uninstall exit 0' 'UN1_EXIT=0'
    Expect 'second uninstall exit 0' 'UN2_EXIT=0'
    Expect 'second uninstall is a no-op' 'nothing to uninstall'
    Expect '--modify-path install exit 0' 'MK_INSTALL=0'
    Expect 'profile marker block added' '(?m)^\s*MARK_IN_OK\s*$'
    Expect 'profile restored byte-identically' '(?m)^\s*HOME_RESTORED\s*$'
    Expect 'modify-path install root removed' '(?m)^\s*MKROOT_GONE\s*$'
    Reject 'no FETCH_FAIL' '(?m)^\s*FETCH_FAIL\s*$'
    Reject 'no manifest fail' '(?m)^\s*MANIFEST_FAIL\s*$'
    Reject 'no sha fail' '(?m)^\s*SHA_FAIL\s*$'
    Reject 'no user-file fail' '(?m)^\s*USERFILE_FAIL\s*$'
    Reject 'no leftover bin' '(?m)^\s*BINLEFT\s*$'
    Reject 'no leftover manifest' '(?m)^\s*MANLEFT\s*$'
    Reject 'no leftover root dir' '(?m)^\s*ROOTDIR_LEFT\s*$'
    Reject 'no home diff' '(?m)^\s*HOME_DIFF\s*$'
    Reject 'no modify-path root left' '(?m)^\s*MKROOT_LEFT\s*$'
}
finally {
    [IO.File]::WriteAllText($Log, $transcript.ToString(), (New-Object Text.UTF8Encoding($false)))
    try { Send-Line 'poweroff' } catch {}
    Start-Sleep -Seconds 2
    Get-Process qemu-system-x86_64 -ErrorAction SilentlyContinue | Stop-Process -Force
    if (-not $http.HasExited) { $http | Stop-Process -Force }
    $c.Close()
}

Write-Host "log=$Log failures=$($failures.Count)"
if ($failures.Count -eq 0) { exit 0 } else { exit 1 }
