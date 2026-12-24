# c4vm-run.ps1 -- C+4 clean Ubuntu 24.04 VM (QEMU TCG; fresh overlay; phase1 online stage -> phase2 -nic none offline tests)
# verify task-48; pinned head 7539ff37; C+4 internal candidate (NOT release-ready). Reads C+4 assets from -Archive.
param(
  [Parameter(Mandatory=$true)][string]$Archive,
  [int]$Port = 8033,
  [int]$TimeoutMin = 12,
  [switch]$KeepOverlay
)
$ErrorActionPreference = 'Stop'
$script:keepOv = $false
$T = Join-Path $env:TEMP 'f04-vm\c4vm'
$H = Join-Path $T 'http'
$Q = 'C:\Program Files\qemu\qemu-system-x86_64.exe'
$QIMG = 'C:\Program Files\qemu\qemu-img.exe'
$Base = 'C:\Users\20823\Desktop\Man大文件\f04-cloud\noble-server-cloudimg-amd64.img'
$sh = Join-Path $T 'stage.sh'; $ro = Join-Path $T 'run-offline.sh'
$P1 = Join-Path $T 'phase1.log'; $P2 = Join-Path $T 'phase2.log'; $OV = Join-Path $T 'overlay-c4.qcow2'
New-Item -ItemType Directory -Force -Path $H | Out-Null
function Log([string]$m) { $line = "[$(Get-Date -Format 'HH:mm:ss')] $m"; Write-Host $line; Add-Content -LiteralPath (Join-Path $T 'run.log') -Value $line -Encoding UTF8 }
function Indent([string]$text) { return ((($text -replace "`r", '') -split "`n") | ForEach-Object { '      ' + $_ }) -join "`n" }
function LinkOrCopy([string]$src, [string]$dst) {
  if (Test-Path -LiteralPath $dst) { Remove-Item -LiteralPath $dst -Force }
  try { New-Item -ItemType HardLink -Path $dst -Target $src -ErrorAction Stop | Out-Null } catch { Copy-Item -LiteralPath $src -Destination $dst -Force }
}
if (-not (Test-Path -LiteralPath $Archive)) { throw "archive missing: $Archive" }
$tar = Get-ChildItem -LiteralPath $Archive -Filter '*linux*x86_64*full.tar.gz' | Select-Object -First 1
$deb = Get-ChildItem -LiteralPath $Archive -Filter '*.deb' | Select-Object -First 1
$ins = Join-Path $Archive 'install.sh'
if (-not $tar -or -not $deb -or -not (Test-Path -LiteralPath $ins)) { throw 'C+4 linux assets missing in archive (tar/deb/install.sh)' }
if (-not (Test-Path -LiteralPath $Base)) { throw "base image missing: $Base" }
function ShaOf([string]$p) { return (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLower() }
$tarSha = ShaOf $tar.FullName; $debSha = ShaOf $deb.FullName; $insSha = ShaOf $ins
$sumsLinuxPath = Join-Path $Archive 'SHA256SUMS-linux'
$sumsText = if (Test-Path -LiteralPath $sumsLinuxPath) { Get-Content -LiteralPath $sumsLinuxPath -Raw -Encoding UTF8 } else { '' }
$sumsOk = ($sumsText -match [regex]::Escape($tarSha)) -and ($sumsText -match [regex]::Escape($debSha)) -and ($sumsText -match [regex]::Escape($insSha))
if (-not $sumsOk) { throw "archive SHA256SUMS-linux mismatch: tar=$tarSha deb=$debSha install=$insSha" }
Log ("archive=$Archive tar=$($tar.Name) deb=$($deb.Name) install=$insSha; SHA256SUMS-linux verified (tar/deb/install)")
LinkOrCopy $tar.FullName (Join-Path $H 'c4-tar.tar.gz')
LinkOrCopy $deb.FullName (Join-Path $H 'c4-deb.deb')
LinkOrCopy $ins (Join-Path $H 'install.sh')
LinkOrCopy $sh (Join-Path $H 'stage.sh'); LinkOrCopy $ro (Join-Path $H 'run-offline.sh')
$boot = @'
#!/bin/bash
if [ ! -f /opt/c4/staged ]; then bash /opt/c4/stage.sh; else bash /opt/c4/run-offline.sh; fi
'@
[IO.File]::WriteAllText((Join-Path $H 'boot.sh'), ($boot -replace "`r`n", "`n"), (New-Object System.Text.UTF8Encoding($false)))
$unit = @'
[Unit]
Description=MAN C+4 clean VM test
After=local-fs.target
[Service]
Type=oneshot
ExecStart=/opt/c4/boot.sh
[Install]
WantedBy=multi-user.target
'@
$ud = @"
#cloud-config
hostname: man-c4-vm
manage_etc_hosts: true
disable_root: false
ssh_pwauth: false
chpasswd:
  expire: false
  list: |
    root:man123
package_update: false
package_upgrade: false
write_files:
  - path: /opt/c4/stage.sh
    permissions: '0755'
    content: |
$(Indent (Get-Content -LiteralPath $sh -Raw -Encoding UTF8))
  - path: /opt/c4/run-offline.sh
    permissions: '0755'
    content: |
$(Indent (Get-Content -LiteralPath $ro -Raw -Encoding UTF8))
  - path: /opt/c4/boot.sh
    permissions: '0755'
    content: |
$(Indent $boot)
  - path: /etc/systemd/system/c4-test.service
    permissions: '0644'
    content: |
$(Indent $unit)
runcmd:
  - [ systemctl, enable, --now, c4-test.service ]
"@
[IO.File]::WriteAllText((Join-Path $H 'user-data'), $ud, (New-Object System.Text.UTF8Encoding($false)))
[IO.File]::WriteAllText((Join-Path $H 'meta-data'), "instance-id: c4-clean-7539ff37`nlocal-hostname: man-c4-vm`n", (New-Object System.Text.UTF8Encoding($false)))
# http server
$httpLog = Join-Path $T 'http.log'; $httpErr = Join-Path $T 'http.err'
$http = Start-Process -FilePath 'python' -ArgumentList @('-m','http.server',"$Port",'--bind','127.0.0.1','--directory',$H) -PassThru -WindowStyle Hidden -RedirectStandardOutput $httpLog -RedirectStandardError $httpErr
try {
  $okPort = $false
  for ($i = 0; $i -lt 30; $i++) { try { $c = New-Object Net.Sockets.TcpClient; $c.Connect('127.0.0.1', $Port); $c.Close(); $okPort = $true; break } catch { Start-Sleep -Milliseconds 300 } }
  if (-not $okPort) { throw "http port $Port not ready" }
  Log "http server pid=$($http.Id) port=$Port"
  if (Test-Path -LiteralPath $OV) { Remove-Item -LiteralPath $OV -Force }
  & $QIMG create -f qcow2 -F qcow2 -b $Base $OV 12G 2>&1 | Out-Null
  function Run-Phase([string]$phase, [string]$log, [string]$netMode) {
    Remove-Item -LiteralPath $log -Force -ErrorAction SilentlyContinue
    $err = Join-Path $T ("$phase.err")
    $args = @('-accel','tcg','-cpu','max','-m','4096','-smp','2','-drive',"file=$OV,if=virtio,format=qcow2")
    if ($netMode -eq 'user') { $args += @('-netdev','user,id=n0','-device','virtio-net-pci,netdev=n0','-smbios',"type=1,serial=ds=nocloud-net;s=http://10.0.2.2:$Port/") } else { $args += @('-nic','none') }
    $args += @('-display','none','-serial',"file:$log",'-no-reboot','-monitor','none')
    $p = Start-Process -FilePath $Q -ArgumentList $args -PassThru -WindowStyle Hidden -RedirectStandardError $err
    Log "$phase qemu pid=$($p.Id) started net=$netMode"
    $deadline = (Get-Date).AddMinutes($TimeoutMin); $exited = $false
    while ((Get-Date) -lt $deadline) { if ($p.HasExited) { $exited = $true; break }; Start-Sleep -Seconds 5 }
    if (-not $exited) { Log "$phase timeout -> kill own qemu"; try { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue } catch {} }
    Log "$phase ended exited=$exited log_bytes=$(if(Test-Path -LiteralPath $log){(Get-Item -LiteralPath $log).Length}else{0})"
    return $exited
  }
  $ok1 = Run-Phase 'phase1' $P1 'user'
  $p1log = ''
  # QEMU may exit a few seconds before the serial log is flushed; poll for the stage marker.
  for ($i = 0; $i -lt 40; $i++) {
    if (Test-Path -LiteralPath $P1) { $p1log = Get-Content -LiteralPath $P1 -Encoding UTF8 -Raw; if ($p1log -match 'C4VM_PHASE1_STAGE_DONE') { break } }
    Start-Sleep -Seconds 1
  }
  Log ("phase1 stage marker=" + [bool]($p1log -match 'C4VM_PHASE1_STAGE_DONE') + " log_bytes=" + $(if (Test-Path -LiteralPath $P1) { (Get-Item -LiteralPath $P1).Length } else { 0 }))
  if (-not ($p1log -match 'C4VM_PHASE1_STAGE_DONE')) { Log 'PHASE1 INCOMPLETE - skip phase2'; $script:keepOv = $true; throw 'phase1 stage marker missing' }
  $ok2 = Run-Phase 'phase2' $P2 'none'
  $p2log = if (Test-Path -LiteralPath $P2) { Get-Content -LiteralPath $P2 -Encoding UTF8 -Raw } else { '' }
  $lines = @($p2log -split "`r?`n" | Where-Object { $_ -match '^(PASS:|FAIL|NOTE/ENV|=== MAN C\+4|OS=|NET ifaces|ISOLATION|ADDR:|ROUTE:|SHA:|ASSET:|A[0-9]+ |C[0-9]+ |D[0-9]+ |E[0-9]+ )' })
  $lines | ForEach-Object { Write-Host $_.Substring(0, [Math]::Min(200, $_.Length)) }
  $pass = @($p2log -split "`r?`n" | Where-Object { $_ -match '^PASS:' }).Count
  $fail = @($p2log -split "`r?`n" | Where-Object { $_ -match '^FAIL' }).Count
  $note = @($p2log -split "`r?`n" | Where-Object { $_ -match '^NOTE/ENV' }).Count
  $summary = @($p2log -split "`r?`n" | Where-Object { $_ -match 'SUMMARY: pass=' }) | Select-Object -Last 1
  Log "phase2 pass=$pass fail=$fail note=$note summary=$summary"
  Log 'done'
} catch {
  Log ("ERROR: " + $_.Exception.Message); throw
} finally {
  try { if ($http -and -not $http.HasExited) { Stop-Process -Id $http.Id -Force -ErrorAction SilentlyContinue } } catch {}
  if (-not $KeepOverlay -and -not $script:keepOv) { try { Remove-Item -LiteralPath $OV -Force -ErrorAction SilentlyContinue } catch {} }
}
