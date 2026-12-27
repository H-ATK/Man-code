# verify-task-168-rocky10-airgap-clean-vm.ps1 -- task-143 second-distro clean VM: Fedora 43 cloud image (QEMU TCG; fresh overlay; phase1 local-disk vvfat assets / fallback host HTTP -> phase2 -nic none offline).
# Current-tree Linux full tar (musl) + C4 old tar rollback baseline. VM/TCG only; not physical/air-gap; not Gate-L/release pass.
param(
  [string]$Assets = 'C:\tmp\t143-assets',
  [string]$Commit = '',
  [int]$Port = 8040,
  [int]$TimeoutMin = 16,
  [string]$OutJson = 'docs\l9.5\verify-task-168-rocky10-clean-vm-2026-12-28.json',
  [switch]$KeepOverlay
)
$ErrorActionPreference = 'Stop'
$script:keepOv = $false
$T = Join-Path $env:TEMP 't143-rocky10-airgap-vm'
$H = Join-Path $T 'http'; $VV = 'C:\tmp\t143-vvfat'
$Q = 'C:\Program Files\qemu\qemu-system-x86_64.exe'
$QIMG = 'C:\Program Files\qemu\qemu-img.exe'
$Base = 'C:\Users\20823\Desktop\Man大文件\f04-cloud\rocky10\Rocky-10-GenericCloud-Base-10.3-20261112.0.x86_64.qcow2'
$P1 = Join-Path $T 'phase1.log'; $P2 = Join-Path $T 'phase2.log'; $OV = Join-Path $T 'overlay-t143-rocky10-airgap.qcow2'
$lockDir = 'C:\Users\20823\Desktop\Man本地文件\ai-write.lock'
$repo = 'C:\Users\20823\Desktop\Man语言开发'
New-Item -ItemType Directory -Force -Path $H | Out-Null
function Log([string]$m) { $line = "[$(Get-Date -Format 'HH:mm:ss')] $m"; Write-Host $line; Add-Content -LiteralPath (Join-Path $T 'run.log') -Value $line -Encoding UTF8 }
function Indent([string]$text) { return ((($text -replace "`r", '') -split "`n") | ForEach-Object { '      ' + $_ }) -join "`n" }
function ShaOf([string]$p) { return (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLower() }
if (-not (Test-Path -LiteralPath $Base)) { throw "base image missing: $Base" }
$curTar = Join-Path $Assets 'current.tar.gz'; $curIns = Join-Path $Assets 'current-install.sh'; $oldTar = Join-Path $Assets 'old-c4.tar.gz'; $curDeb = Join-Path $Assets 'current.deb'; $curRpm = Join-Path $Assets 'current.rpm'
foreach ($p in @($curTar,$curIns,$oldTar,$curDeb,$curRpm)) { if (-not (Test-Path -LiteralPath $p)) { throw "asset missing: $p" } }
$curTarSha = ShaOf $curTar; $curInsSha = ShaOf $curIns; $oldTarSha = ShaOf $oldTar; $curDebSha = ShaOf $curDeb; $curRpmSha = ShaOf $curRpm
if (-not $Commit) { $Commit = (git -C $repo rev-parse HEAD | Out-String).Trim() }
$oldCommit = '7539ff37ec5d92394510af6412a2b72883ec8d0b038bd9e731165bb5af0e5866'
Log ("commit=$Commit curTar=$($curTarSha.Substring(0,16)) oldTar=$($oldTarSha.Substring(0,16)) ins=$($curInsSha.Substring(0,16))")
$other = @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match 'cargo|checks-' })
if ($other.Count -gt 0) { Log ("busy warning (B13/mainline active; continuing with our independent Fedora VM; no cargo/check run by verify): " + ($other.ProcessName -join ',')) }
$lockOk = $false
try {
  if (Test-Path -LiteralPath $lockDir) {
    $owner = Join-Path $lockDir 'owner.txt'
    if (-not (Test-Path -LiteralPath $owner)) {
      Set-Content -LiteralPath $owner -Value "parallel AI-2 verify-release task-143 clean-VM $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')" -Encoding UTF8 -ErrorAction Stop
      $lockOk = $true
    } else {
      $c = Get-Content -LiteralPath $owner -Raw -ErrorAction SilentlyContinue
      if ($c -match 'parallel AI-2' -and $c -match 'task-143') { $lockOk = $true }
    }
  }
} catch { Log ("lock owner write failed: " + $_.Exception.Message) }
Log "lock_acquired=$lockOk (dir=$lockDir)"
try {
  foreach ($f in @(@($curTar,'current.tar.gz'),@($curIns,'current-install.sh'),@($oldTar,'old-c4.tar.gz'),@($curDeb,'current.deb'),@($curRpm,'current.rpm'))) { Copy-Item -LiteralPath $f[0] -Destination (Join-Path $H $f[1]) -Force }
  $stage = Get-Content -LiteralPath (Join-Path $repo 'scripts\verify-t143-airgap-stage.sh') -Raw -Encoding UTF8
  $offline = Get-Content -LiteralPath (Join-Path $repo 'scripts\verify-t143-airgap-offline.sh') -Raw -Encoding UTF8
  $offline = $offline.Replace('@CUR_COMMIT@',$Commit).Replace('@OLD_COMMIT@',$oldCommit).Replace('@CUR_TAR_SHA@',$curTarSha).Replace('@OLD_TAR_SHA@',$oldTarSha).Replace('@CUR_DEB_SHA@',$curDebSha).Replace('@CUR_RPM_SHA@',$curRpmSha).Replace('@CUR_SHORT@',$Commit.Substring(0,8)).Replace('@OLD_SHORT@',$oldCommit.Substring(0,8))
  [IO.File]::WriteAllText((Join-Path $H 'stage.sh'), ($stage -replace "`r`n", "`n"), (New-Object System.Text.UTF8Encoding($false)))
  [IO.File]::WriteAllText((Join-Path $H 'run-offline.sh'), ($offline -replace "`r`n", "`n"), (New-Object System.Text.UTF8Encoding($false)))
  $expected = @("$curTarSha  current.tar.gz", "$curInsSha  current-install.sh", "$oldTarSha  old-c4.tar.gz", "$curDebSha  current.deb", "$curRpmSha  current.rpm") -join "`n"
  [IO.File]::WriteAllText((Join-Path $H 'expected.sha256'), ($expected + "`n"), (New-Object System.Text.UTF8Encoding($false)))
  Copy-Item -LiteralPath (Join-Path $H 'run-offline.sh') -Destination (Join-Path $VV 'run-offline.sh') -Force; Copy-Item -LiteralPath (Join-Path $H 'expected.sha256') -Destination (Join-Path $VV 'expected.sha256') -Force
  $bootLines = @('#!/bin/bash','if [ ! -f /opt/t143/staged ]; then bash /opt/t143/stage.sh; else bash /opt/t143/run-offline.sh; fi')
  $boot = $bootLines -join "`n"
  $unitLines = @('[Unit]','Description=MAN T143 clean VM test','After=local-fs.target','[Service]','Type=oneshot','ExecStart=/opt/t143/boot.sh','[Install]','WantedBy=multi-user.target')
  $unit = $unitLines -join "`n"
  $udLines = @('#cloud-config','hostname: man-t143-rocky10-airgap-vm','manage_etc_hosts: true','disable_root: false','ssh_pwauth: false','chpasswd:','  expire: false','  list: |','    root:man123','package_update: false','package_upgrade: false','write_files:','  - path: /opt/t143/stage.sh',"    permissions: '0755'",'    content: |',(Indent $stage),'  - path: /opt/t143/run-offline.sh',"    permissions: '0755'",'    content: |',(Indent $offline),'  - path: /opt/t143/boot.sh',"    permissions: '0755'",'    content: |',(Indent $boot),'  - path: /etc/systemd/system/t143-test.service',"    permissions: '0644'",'    content: |',(Indent $unit),'runcmd:','  - [ systemctl, enable, --now, t143-test.service ]')
  $ud = $udLines -join "`n"
  [IO.File]::WriteAllText((Join-Path $H 'user-data'), ($ud + "`n"), (New-Object System.Text.UTF8Encoding($false)))
  [IO.File]::WriteAllText((Join-Path $H 'meta-data'), "instance-id: t143-clean`nlocal-hostname: man-t143-rocky10-airgap-vm`n", (New-Object System.Text.UTF8Encoding($false)))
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
      $qargs = @('-accel','tcg','-cpu','max','-m','4096','-smp','2','-drive',"file=$OV,if=virtio,format=qcow2")
      $qargs += @('-drive',"file=fat:rw:C:\tmp\t143-vv-a,format=raw,if=virtio",'-drive',"file=fat:rw:C:\tmp\t143-vv-b,format=raw,if=virtio",'-drive',"file=C:\tmp\t143-seed.iso,media=cdrom,readonly=on",'-nic','none')
      $qargs += @('-display','none','-serial',"file:$log",'-no-reboot','-monitor','none')
      $p = Start-Process -FilePath $Q -ArgumentList $qargs -PassThru -WindowStyle Hidden -RedirectStandardError $err
      Log "$phase qemu pid=$($p.Id) started net=$netMode"
      $deadline = (Get-Date).AddMinutes($TimeoutMin); $exited = $false
      while ((Get-Date) -lt $deadline) { if ($p.HasExited) { $exited = $true; break }; Start-Sleep -Seconds 5 }
      if (-not $exited) { Log "$phase timeout -> kill own qemu"; try { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue } catch {} }
      Log "$phase ended exited=$exited log_bytes=$(if(Test-Path -LiteralPath $log){(Get-Item -LiteralPath $log).Length}else{0})"
      return $exited
    }
    $ok1 = Run-Phase 'phase1' $P1 'none'
    $p1log = ''
    for ($i = 0; $i -lt 40; $i++) {
      if (Test-Path -LiteralPath $P1) { $p1log = Get-Content -LiteralPath $P1 -Encoding UTF8 -Raw; if ($p1log -match 'T143VM_PHASE1_STAGE_DONE') { break } }
      Start-Sleep -Seconds 1
    }
    Log ("phase1 stage marker=" + [bool]($p1log -match 'T143VM_PHASE1_STAGE_DONE') + " sha_rc0=" + [bool]($p1log -match 'SHA_CHECK_RC=0'))
    if (-not ($p1log -match 'T143VM_PHASE1_STAGE_DONE')) { $script:keepOv = $true; throw 'phase1 stage marker missing' }
    $ok2 = Run-Phase 'phase2' $P2 'none'
    $p2log = if (Test-Path -LiteralPath $P2) { Get-Content -LiteralPath $P2 -Encoding UTF8 -Raw } else { '' }
    $pass = @($p2log -split "`r?`n" | Where-Object { $_ -match '^PASS:' }).Count
    $fail = @($p2log -split "`r?`n" | Where-Object { $_ -match '^FAIL' }).Count
    $note = @($p2log -split "`r?`n" | Where-Object { $_ -match '^NOTE/ENV' }).Count
    $summary = @($p2log -split "`r?`n" | Where-Object { $_ -match 'SUMMARY: pass=' }) | Select-Object -Last 1
    Log "phase2 pass=$pass fail=$fail note=$note summary=$summary"
    $outLines = @($p2log -split "`r?`n" | Where-Object { $_ -match '^(PASS:|FAIL|NOTE/ENV|=== MAN T143|OS=|NET ifaces|ISOLATION|ADDR:|ROUTE:|SHA:|VER:|VER-OLD:|VER-UP:|VER-RB:|DOC:|RES:|SHA_CHECK_RC=|LOG:)' })
    $outLines | ForEach-Object { Write-Host $_.Substring(0, [Math]::Min(200, $_.Length)) }
    $res = [ordered]@{
      schema = 'man-verify-t143-linux-clean-vm/v1'; at = (Get-Date -Format 'yyyy-MM-ddTHH:mm:ssK');
      task = 'task-143 Fedora second-distro clean-VM evidence (second distro: Fedora 43; current tree; VM/TCG; local-disk vvfat assets preferred (fallback HTTP) -> phase2 -nic none; not strict air-gap; not physical; not Gate-L/release)';
      vm = [ordered]@{ base_image = $Base; accel = 'tcg'; cpu = 'max'; mem_mb = 4096; smp = 2; phase2_net = '-nic none' };
      commit = $Commit; old_commit = $oldCommit;
      assets = [ordered]@{ current_tar = [ordered]@{ path = $curTar; sha256 = $curTarSha; bytes = (Get-Item -LiteralPath $curTar).Length }; current_install_sh = [ordered]@{ path = $curIns; sha256 = $curInsSha }; old_c4_tar = [ordered]@{ path = $oldTar; sha256 = $oldTarSha } };
      results = [ordered]@{ pass = $pass; fail = $fail; note = $note; summary = $summary; phase1_marker = [bool]($p1log -match 'T143VM_PHASE1_STAGE_DONE'); sha_check_rc0 = [bool]($p1log -match 'SHA_CHECK_RC=0'); phase2_exited = $ok2 };
      log_lines = $outLines
      logs = [ordered]@{ phase1 = $P1; phase2 = $P2; run = (Join-Path $T 'run.log') };
      boundary = 'VM/TCG only; Fedora 43 STRICT AIR-GAP clean VM: no NIC in phase1/phase2; split vvfat local asset disks (vv-a/vv-b); cloud-init seed via cidata ISO cdrom; not physical hardware; not Windows clean VM; not UEFI; not Gate-L pass; not release; GAP-35 remains OPEN; no signoff'
    }
    $jpath = if ([IO.Path]::IsPathRooted($OutJson)) { $OutJson } else { Join-Path $repo $OutJson }
    [IO.File]::WriteAllText($jpath, (($res | ConvertTo-Json -Depth 8) + "`n"), (New-Object System.Text.UTF8Encoding($false)))
    Log "json=$jpath"
  } finally {
    try { if ($http -and -not $http.HasExited) { Stop-Process -Id $http.Id -Force -ErrorAction SilentlyContinue } } catch {}
    if (-not $KeepOverlay -and -not $script:keepOv) { try { Remove-Item -LiteralPath $OV -Force -ErrorAction SilentlyContinue } catch {} }
  }
} finally {
  if ($lockOk) { try { Remove-Item -LiteralPath (Join-Path $lockDir 'owner.txt') -Force -ErrorAction SilentlyContinue; Log 'lock owner.txt removed' } catch {} }
}
