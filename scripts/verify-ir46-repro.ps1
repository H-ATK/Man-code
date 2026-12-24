# verify-ir46-repro.ps1 -- independent IR-46 [P0] reproduction (verify task-64; 2026-12-24, D181)
# Runs R27 M-probes (M0/M1/M1b/M2/M3 reject; M0b/q-only/q-dead/unrelated allow; M1c conservative FP; q-live r reassign)
# against R27 lanc.exe and optionally R26 baseline lanc.exe (pre-fix FN). Read-only; writes JSON evidence only.
param(
  [Parameter(Mandatory=$true)][string]$Lanc,
  [string]$BaselineLanc = '',
  [string]$CasesDir = '',
  [string]$OutJson = '',
  [string]$Label = 'R27-a45b1880-rebuild',
  [string]$BaselineLabel = 'R26-f646277b-rebuild'
)
$ErrorActionPreference = 'Stop'
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $CasesDir) { $CasesDir = Join-Path $scriptDir 'verify-ir46-cases' }
if (-not $OutJson) { $OutJson = Join-Path (Split-Path -Parent $scriptDir) 'docs\l9.5\verify-ir46-repro-2026-12-24.json' }
$spec = @(
  @{ name='M0_straight_write_x'; kind='reject'; role='M0 straight reassign r=&mut x; write x (R26 FN; R27 reject)' },
  @{ name='M1_cond_write_x'; kind='reject'; role='M1 two-branch conditional reassign; write x (R26 FN; R27 reject)' },
  @{ name='M1b_cond_write_y'; kind='reject'; role='M1b two-branch conditional reassign; write y (R26 FN; R27 reject)' },
  @{ name='M2_single_write_x'; kind='reject'; role='M2 single-branch reassign; write x (R26 FN; R27 reject)' },
  @{ name='M3_single_old_z'; kind='reject'; role='M3 single-branch reassign; write old z (R26 FN; R27 reject)' },
  @{ name='M0b_straight_old_z_allow'; kind='allow'; role='M0b straight reassign; write old z (allow; Rust allow)' },
  @{ name='M0_qdead_write_x_allow'; kind='allow'; role='M0 q dead then write x (allow)' },
  @{ name='M1_qonly_allow'; kind='allow'; role='M1 *q only (allow)' },
  @{ name='M1_qdead_writes_allow'; kind='allow'; role='M1 q dead then write x/y/z (allow)' },
  @{ name='M1_unrelated_allow'; kind='allow'; role='M1 unrelated w while q live (allow)' },
  @{ name='M1c_cond_old_z_conservative'; kind='conservative_fp'; role='M1c two-branch both overwrite; write old z: R26 allow; R27 conservative reject (Rust allow) — documented FP' },
  @{ name='M_q_live_reassign_r'; kind='q_live_reassign'; role='q live; r=&mut w: R27 reject; Rust 1.100.1 equivalent rc=0 (conservative reject; doc says rustc rejects — nuance)' }
)
function Run-Cases([string]$exe, [string]$elabel, [switch]$Baseline) {
  $tmp = Join-Path $env:TEMP ('ir46-repro-' + [Guid]::NewGuid().ToString('N').Substring(0, 8)); New-Item -ItemType Directory -Force -Path $tmp | Out-Null
  $rows = @()
  foreach ($c in $spec) {
    $f = Join-Path $CasesDir ($c.name + '.man')
    if (-not (Test-Path -LiteralPath $f)) { throw "case missing: $f" }
    $so = Join-Path $tmp ($c.name + '.out'); $se = Join-Path $tmp ($c.name + '.err')
    $p = Start-Process -FilePath $exe -ArgumentList @('--check', $f) -Wait -PassThru -NoNewWindow -RedirectStandardOutput $so -RedirectStandardError $se
    $out = if (Test-Path $so) { Get-Content -LiteralPath $so -Raw -Encoding UTF8 } else { '' }
    $err = if (Test-Path $se) { Get-Content -LiteralPath $se -Raw -Encoding UTF8 } else { '' }
    $text = (($out + "`n" + $err) -replace "`r", '').Trim()
    $first = ($text -split "`n" | Where-Object { $_.Trim() } | Select-Object -First 1); if ($first) { $first = $first.Trim() } else { $first = '' }
    $actual = if ($p.ExitCode -eq 0) { 'allow' } else { 'reject' }
    $hasEb = ($text -match 'E-BORROW-CONFLICT')
    if ($Baseline) {
      $expected = switch ($c.kind) { 'reject' { 'allow (pre-fix FN expected on R26)' } 'allow' { 'allow' } 'conservative_fp' { 'allow' } 'q_live_reassign' { 'allow' } }
      $verdict = if ($c.kind -eq 'reject') { if ($actual -eq 'allow') { 'BASELINE_FN' } else { 'ALREADY_REJECT' } } elseif ($actual -eq 'allow') { 'AS_EXPECTED' } else { 'CONSERVATIVE_REJECT' }
    } else {
      switch ($c.kind) {
        'reject' { $expected = 'reject(E-BORROW-CONFLICT)'; $verdict = if ($actual -eq 'reject' -and $hasEb) { 'AS_EXPECTED' } elseif ($actual -eq 'allow') { 'UNSOUND_FN' } else { 'REJECTED_NO_EBORROW' } }
        'allow' { $expected = 'allow'; $verdict = if ($actual -eq 'allow') { 'AS_EXPECTED' } else { 'CONSERVATIVE_FP' } }
        'conservative_fp' { $expected = 'reject(conservative FP as documented)'; $verdict = if ($actual -eq 'reject' -and $hasEb) { 'CONSERVATIVE_FP_AS_DOCUMENTED' } elseif ($actual -eq 'allow') { 'NOT_REJECTED' } else { 'REJECTED_NO_EBORROW' } }
        'q_live_reassign' { $expected = 'reject(conservative)'; $verdict = if ($actual -eq 'reject') { 'CONSERVATIVE_REJECT' } else { 'ALLOWED' } }
      }
    }
    $rows += [ordered]@{ name = $c.name; role = $c.role; expected = $expected; rc = $p.ExitCode; actual = $actual; verdict = $verdict; first_line = $first; has_eborrow = $hasEb; output = $text }
  }
  Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
  $rej = @($rows | Where-Object { $_.name -in @('M0_straight_write_x','M1_cond_write_x','M1b_cond_write_y','M2_single_write_x','M3_single_old_z') })
  $allw = @($rows | Where-Object { $_.name -in @('M0b_straight_old_z_allow','M0_qdead_write_x_allow','M1_qonly_allow','M1_qdead_writes_allow','M1_unrelated_allow') })
  $m1c = @($rows | Where-Object { $_.name -eq 'M1c_cond_old_z_conservative' })[0]
  $qlive = @($rows | Where-Object { $_.name -eq 'M_q_live_reassign_r' })[0]
  [ordered]@{
    label = $elabel; binary = [ordered]@{ path = $exe; sha256 = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLower(); bytes = (Get-Item -LiteralPath $exe).Length; mtime = (Get-Item -LiteralPath $exe).LastWriteTime.ToString('yyyy-MM-ddTHH:mm:ss') }
    version = @((& $exe --version 2>&1 | Select-Object -First 2) | ForEach-Object { $_.ToString().Trim() })
    results = $rows
    reject5_total = $rej.Count; reject5_rejected_eborrow = @($rej | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count; baseline_fn = @($rej | Where-Object { $_.verdict -eq 'BASELINE_FN' } | ForEach-Object { $_.name })
    allow5_total = $allw.Count; allow5_allowed = @($allw | Where-Object { $_.actual -eq 'allow' }).Count
    m1c = [ordered]@{ rc = $m1c.rc; actual = $m1c.actual; verdict = $m1c.verdict; first_line = $m1c.first_line }
    q_live_reassign = [ordered]@{ rc = $qlive.rc; actual = $qlive.actual; verdict = $qlive.verdict; first_line = $qlive.first_line }
    five_reject_ok = (($rej.Count -eq 5) -and (@($rej | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count -eq 5))
    allow5_ok = (($allw.Count -eq 5) -and (@($allw | Where-Object { $_.actual -eq 'allow' }).Count -eq 5))
  }
}
$res = [ordered]@{
  schema = 'man-verify-ir46-repro/v1'
  at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:sszzz')
  task = 'task-64 (verify-release); IR-46 [P0] independent reproduction (R27 fix / R26 baseline)'
  ir_status = 'IR-46 [P0] OPEN per Lead D181; R27 a45b1880 fix; NOT closed/sign-off by verify; P25 independent review pending'
  cases_dir = (Resolve-Path -LiteralPath $CasesDir).Path
  cases_sha256 = @{}
  r27 = Run-Cases ((Resolve-Path -LiteralPath $Lanc).Path) $Label
}
foreach ($f in (Get-ChildItem -LiteralPath $CasesDir -Filter '*.man' | Sort-Object Name)) { $res.cases_sha256[$f.Name] = (Get-FileHash -LiteralPath $f.FullName -Algorithm SHA256).Hash.ToLower() }
if ($BaselineLanc) {
  if (-not (Test-Path -LiteralPath $BaselineLanc)) { throw "baseline lanc not found: $BaselineLanc" }
  $res.baseline_r26 = Run-Cases ((Resolve-Path -LiteralPath $BaselineLanc).Path) $BaselineLabel -Baseline
}
$res.verdict = [ordered]@{
  r27_five_reject = $res.r27.five_reject_ok
  r27_allow5 = $res.r27.allow5_ok
  r27_m1c_conservative_fp = $res.r27.m1c.verdict
  r27_q_live_reassign = $res.r27.q_live_reassign.verdict
  r26_baseline_fn = if ($res.baseline_r26) { $res.baseline_r26.baseline_fn } else { 'NOTE: no baseline binary supplied' }
  r26_baseline_fn_count = if ($res.baseline_r26) { $res.baseline_r26.baseline_fn.Count } else { $null }
  r26_baseline_allow5 = if ($res.baseline_r26) { $res.baseline_r26.allow5_ok } else { $null }
  ir46_reproduced = if ($res.baseline_r26) { ($res.baseline_r26.baseline_fn.Count -eq 5) } else { $null }
  r27_fix_verified = ($res.r27.five_reject_ok -and $res.r27.allow5_ok)
}
$outDir = Split-Path -Parent $OutJson; if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Force -Path $outDir | Out-Null }
[IO.File]::WriteAllText($OutJson, (($res | ConvertTo-Json -Depth 10) + "`n"), (New-Object System.Text.UTF8Encoding($false)))
"R27 [$Label] five_reject=$($res.r27.five_reject_ok) allow5=$($res.r27.allow5_ok) m1c=$($res.r27.m1c.verdict) qlive=$($res.r27.q_live_reassign.verdict)"
if ($res.baseline_r26) { "R26 baseline [$BaselineLabel] fn=[$($res.baseline_r26.baseline_fn -join ',')] count=$($res.baseline_r26.baseline_fn.Count) allow5=$($res.baseline_r26.allow5_ok) m1c=$($res.baseline_r26.m1c.verdict)" }
"WROTE $OutJson"
