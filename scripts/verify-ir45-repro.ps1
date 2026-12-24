# verify-ir45-repro.ps1 -- independent IR-45 [P0] reproduction (verify task-58; 2026-12-24, D176/D177)
# Runs R25 probes (A/B/G1-G5 9 reject classes; *q/q-dead/unrelated allow controls; R24 regression old-allow/new-reject)
# against a supplied R25 lanc.exe, and optionally an R24 baseline lanc.exe (expects pre-fix FN).
# Read-only: does not build/modify core/archive; writes only implementation JSON evidence.
param(
  [Parameter(Mandatory=$true)][string]$Lanc,
  [string]$BaselineLanc = '',
  [string]$CasesDir = '',
  [string]$OutJson = '',
  [string]$Label = 'R25-57e69437-rebuild',
  [string]$BaselineLabel = 'R24-eb2fd0d2-rebuild',
  [ValidateSet('residual', 'fixed')][string]$N5Mode = 'residual'
)
$ErrorActionPreference = 'Stop'
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $CasesDir) { $CasesDir = Join-Path $scriptDir 'verify-ir45-cases' }
if (-not $OutJson) { $OutJson = Join-Path (Split-Path -Parent $scriptDir) 'docs\l9.5\verify-ir45-repro-2026-12-24.json' }
if (-not (Test-Path -LiteralPath $Lanc)) { throw "lanc not found: $Lanc" }
$lancFull = (Resolve-Path -LiteralPath $Lanc).Path
$spec = @(
  @{ name='A1_cond_field_move_b3_write'; kind='reject'; group='A'; role='two-branch field Vec move; write earlier b3' },
  @{ name='A2_cond_field_move_c3_write'; kind='reject'; group='A'; role='two-branch field Vec move; write else c3' },
  @{ name='B1_cond_vec_move_b3_write'; kind='reject'; group='B'; role='two-branch Vec local move; write b3' },
  @{ name='G1_cond_single_field_old_d3_write'; kind='reject'; group='G1'; role='single-branch field move; write old d3' },
  @{ name='G2_cond_array_two_branch_y1_write'; kind='reject'; group='G2'; role='two-branch array field move; write earlier y1' },
  @{ name='G3_cond_agg_two_branch_x_write'; kind='reject'; group='G3'; role='two-branch aggregate local move; write earlier x' },
  @{ name='G3b_cond_agg_two_branch_g_write'; kind='reject'; group='G3'; role='two-branch aggregate local move; write else g' },
  @{ name='G4_cond_agg_single_old_z_write'; kind='reject'; group='G4'; role='single-branch aggregate local move; write old z' },
  @{ name='G5_cond_agg_use_move_old_write'; kind='reject'; group='G5'; role='aggregate source s=t single-branch; write old z' },
  @{ name='G4b_cond_agg_single_q_only'; kind='allow'; group='G4'; role='control: *q only + writes after q dead' },
  @{ name='K1_cond_field_q_only_allow'; kind='allow'; group='control'; role='control: *q only' },
  @{ name='K2_cond_field_q_dead_write_allow'; kind='allow'; group='control'; role='control: q dead then writes b3/c3' },
  @{ name='K3_cond_field_unrelated_allow'; kind='allow'; group='control'; role='control: unrelated d3 write' },
  @{ name='K4_cond_vec_q_only_allow'; kind='allow'; group='control'; role='control: *q only' },
  @{ name='K5_cond_vec_q_dead_write_allow'; kind='allow'; group='control'; role='control: q dead then writes' },
  @{ name='K6_cond_agg_q_dead_write_allow'; kind='allow'; group='control'; role='control: q dead then writes' },
  @{ name='K7_cond_multi_push_q_only_allow'; kind='allow'; group='control'; role='control: conditional vec_push *q only' },
  @{ name='R24_reg_old_a3_allow'; kind='allow'; group='R24reg'; role='R24 regression: mandatory R18 overwrite clears old candidate a3 (allow)' },
  @{ name='R24_reg_new_b3_reject'; kind='reject'; group='R24reg'; role='R24 regression: mandatory R18 overwrite keeps new candidate b3 (reject)' },
  @{ name='N5_cond_field_agg_rhs_first_write'; kind='n5'; group='N5'; role='IR-45 residual (R26 doc N5): two-branch agg RHS field projection; write b3' },
  @{ name='N5a_single_field_agg_rhs_first_write'; kind='n5'; group='N5'; role='IR-45 residual (R26 doc N5a): single-branch agg RHS field projection; write b3' },
  @{ name='N5b_cond_agg_local_with_field_proj_first_write'; kind='n5'; group='N5'; role='IR-45 residual (R26 doc N5b): agg local SV2(sb.v) two-branch; write b3' },
  @{ name='N5c_cond_outer_agg_agg_rhs_first_write'; kind='n5'; group='N5'; role='IR-45 residual (R26 doc N5c): nested Outer(Inner(sb.v)) two-branch; write b3' },
  @{ name='K8_cond_field_agg_q_dead_write_allow'; kind='allow'; group='control'; role='N5 control: two-branch agg RHS q dead then writes' },
  @{ name='K9_cond_field_agg_q_only_allow'; kind='allow'; group='control'; role='N5 control: two-branch agg RHS *q only' },
  @{ name='K10_cond_agg_field_proj_q_dead_allow'; kind='allow'; group='control'; role='N5 control: agg local RHS field proj q dead then writes' },
  @{ name='K11_cond_nested_outer_q_dead_allow'; kind='allow'; group='control'; role='N5 control: nested Outer RHS q dead then writes' },
  @{ name='K12_cond_agg_field_proj_q_only_allow'; kind='allow'; group='control'; role='N5 control: agg local RHS field proj *q only' }
)
function Run-Cases([string]$exe, [string]$elabel) {
  $tmp = Join-Path $env:TEMP ('ir45-repro-' + [Guid]::NewGuid().ToString('N').Substring(0, 8)); New-Item -ItemType Directory -Force -Path $tmp | Out-Null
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
    if ($c.kind -eq 'n5') {
      $expected = if ($N5Mode -eq 'residual') { 'allow(pre-fix residual FN)' } else { 'reject(R26 fixed)' }
      $verdict = if ($N5Mode -eq 'residual') { if ($actual -eq 'allow') { 'RESIDUAL_FN' } else { 'FIXED_EARLY' } } else { if ($actual -eq 'reject' -and $hasEb) { 'AS_EXPECTED' } elseif ($actual -eq 'allow') { 'UNSOUND_FN' } else { 'REJECTED_NO_EBORROW' } }
    } else {
      $expected = $c.kind
      $verdict = if ($actual -eq $c.kind) { 'AS_EXPECTED' } elseif ($c.kind -eq 'reject') { 'UNSOUND_FN' } else { 'CONSERVATIVE_FP' }
    }
    $rows += [ordered]@{ name = $c.name; group = $c.group; role = $c.role; expected = $expected; rc = $p.ExitCode; actual = $actual; verdict = $verdict; first_line = $first; has_eborrow = $hasEb; output = $text }
  }
  Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
  $rej = @($rows | Where-Object { $_.expected -eq 'reject' -and $_.group -ne 'R24reg' })
  $allw = @($rows | Where-Object { $_.expected -eq 'allow' -and $_.group -ne 'R24reg' })
  $reg = @($rows | Where-Object { $_.group -eq 'R24reg' })
  $n5rows = @($rows | Where-Object { $_.group -eq 'N5' })
  $fn = @($rej | Where-Object { $_.verdict -eq 'UNSOUND_FN' } | ForEach-Object { $_.name })
  $fp = @($allw | Where-Object { $_.verdict -eq 'CONSERVATIVE_FP' } | ForEach-Object { $_.name })
  $n5fn = @($n5rows | Where-Object { $_.verdict -eq 'RESIDUAL_FN' } | ForEach-Object { $_.name })
  $n5fixed = @($n5rows | Where-Object { $_.verdict -eq 'AS_EXPECTED' }).Count
  [ordered]@{
    label = $elabel; binary = [ordered]@{ path = $exe; sha256 = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLower(); bytes = (Get-Item -LiteralPath $exe).Length; mtime = (Get-Item -LiteralPath $exe).LastWriteTime.ToString('yyyy-MM-ddTHH:mm:ss') }
    version = @((& $exe --version 2>&1 | Select-Object -First 2) | ForEach-Object { $_.ToString().Trim() })
    results = $rows
    reject_classes_total = $rej.Count; reject_classes_rejected = @($rej | Where-Object { $_.actual -eq 'reject' }).Count; fn_cases = $fn
    allow_controls_total = $allw.Count; allow_controls_allowed = @($allw | Where-Object { $_.actual -eq 'allow' }).Count; fp_cases = $fp
    r24_regression_ok = ((@($reg | Where-Object { $_.verdict -eq 'AS_EXPECTED' }).Count) -eq 2)
    nine_reject_ok = (($rej.Count -eq 9) -and (@($rej | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count -eq 9))
    controls_ok = (($allw.Count -eq 13) -and (@($allw | Where-Object { $_.actual -eq 'allow' }).Count -eq 13))
    n5 = [ordered]@{ mode = $N5Mode; total = $n5rows.Count; residual_fn = $n5fn; residual_fn_count = $n5fn.Count; fixed_count = $n5fixed; all_residual_fn = ($n5fn.Count -eq 4 -and $n5rows.Count -eq 4); all_fixed = ($n5fixed -eq 4 -and $n5rows.Count -eq 4) }
  }
}
$res = [ordered]@{
  schema = 'man-verify-ir45-repro/v1'
  at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:sszzz')
  task = 'task-58 (verify-release); IR-45 [P0] independent reproduction (R25 fix / R24 baseline)'
  ir_status = 'IR-45 [P0] OPEN; R25 fixes A/B/G1-G5 9 classes; NOT closed/sign-off by verify; R26 further IR-45-family FN noted separately'
  cases_dir = (Resolve-Path -LiteralPath $CasesDir).Path
  cases_sha256 = @{}
  r25 = Run-Cases $lancFull $Label
}
foreach ($f in (Get-ChildItem -LiteralPath $CasesDir -Filter '*.man' | Sort-Object Name)) { $res.cases_sha256[$f.Name] = (Get-FileHash -LiteralPath $f.FullName -Algorithm SHA256).Hash.ToLower() }
if ($BaselineLanc) {
  if (-not (Test-Path -LiteralPath $BaselineLanc)) { throw "baseline lanc not found: $BaselineLanc" }
  $res.baseline_r24 = Run-Cases ((Resolve-Path -LiteralPath $BaselineLanc).Path) $BaselineLabel
}
$res.verdict = [ordered]@{
  r25_nine_reject = $res.r25.nine_reject_ok
  r25_controls = $res.r25.controls_ok
  r25_r24_regression = $res.r25.r24_regression_ok
  n5_mode = $N5Mode
  r25_n5_residual_fn = if ($N5Mode -eq 'residual') { $res.r25.n5.residual_fn } else { $null }
  r25_n5_residual_confirmed = if ($N5Mode -eq 'residual') { $res.r25.n5.all_residual_fn } else { $null }
  n5_fixed_ok = if ($N5Mode -eq 'fixed') { $res.r25.n5.all_fixed } else { $null }
  r24_baseline_fn = if ($res.baseline_r24) { ($res.baseline_r24.fn_cases -join ',') } else { 'NOTE: no baseline binary supplied' }
  r24_baseline_fn_count = if ($res.baseline_r24) { $res.baseline_r24.fn_cases.Count } else { $null }
  r24_baseline_n5_residual_fn = if ($res.baseline_r24) { $res.baseline_r24.n5.residual_fn } else { $null }
  ir45_reproduced = if ($res.baseline_r24) { ($res.baseline_r24.fn_cases.Count -ge 1 -or $res.baseline_r24.n5.residual_fn_count -ge 1) } else { $null }
  r25_fix_verified = ($res.r25.nine_reject_ok -and $res.r25.controls_ok -and $res.r25.r24_regression_ok)
  r26_n5_fix_verified = if ($N5Mode -eq 'fixed') { ($res.r25.nine_reject_ok -and $res.r25.controls_ok -and $res.r25.r24_regression_ok -and $res.r25.n5.all_fixed) } else { $null }
}
$outDir = Split-Path -Parent $OutJson; if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Force -Path $outDir | Out-Null }
[IO.File]::WriteAllText($OutJson, (($res | ConvertTo-Json -Depth 10) + "`n"), (New-Object System.Text.UTF8Encoding($false)))
"R25 [$Label] nine_reject=$($res.r25.nine_reject_ok) controls=$($res.r25.controls_ok) r24_reg=$($res.r25.r24_regression_ok) fn=[$($res.r25.fn_cases -join ',')] fp=[$($res.r25.fp_cases -join ',')]"
if ($res.baseline_r24) { "R24 baseline [$BaselineLabel] fn=[$($res.baseline_r24.fn_cases -join ',')] count=$($res.baseline_r24.fn_cases.Count) controls=$($res.baseline_r24.controls_ok) r24_reg=$($res.baseline_r24.r24_regression_ok)" }
"WROTE $OutJson"
