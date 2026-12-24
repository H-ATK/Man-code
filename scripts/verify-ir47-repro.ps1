# verify-ir47-repro.ps1 -- independent IR-47 [P0] reproduction (verify task-69; 2026-12-24, D187)
# R28 element/ref-slot assignment + conditional reference-field direct &mut:
#   R1/Q4b/R3b/R2b/R5b/R6/Q5b: R27 baseline FN (exit0) -> R28 reject (E-BORROW-CONFLICT);
#   R1b old z: R27 FP (reject) -> R28 allow; Q4b/Q5b *q-only / q-dead allow.
# Read-only; writes JSON evidence only.
param(
  [Parameter(Mandatory=$true)][string]$Lanc,
  [string]$BaselineLanc = '',
  [string]$CasesDir = '',
  [string]$OutJson = '',
  [string]$Label = 'R28-110b9d2b-rebuild',
  [string]$BaselineLabel = 'R27-a45b1880-rebuild'
)
$ErrorActionPreference = 'Stop'
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $CasesDir) { $CasesDir = Join-Path $scriptDir 'verify-ir47-cases' }
if (-not $OutJson) { $OutJson = Join-Path (Split-Path -Parent $scriptDir) 'docs\l9.5\verify-ir47-repro-2026-12-24.json' }
$spec = @(
  @{ name='R1_straight_vec_write_x'; kind='reject_req'; role='R1 straight Vec slot assignment; write new x (R27 FN; R28 reject)' },
  @{ name='Q4b_cond_vec_write_x'; kind='reject_req'; role='Q4b conditional Vec slot; write x (R27 FN; R28 reject)' },
  @{ name='Q4b_cond_vec_write_y'; kind='reject_req'; role='Q4b conditional Vec slot; write else y (R27 FN; R28 reject)' },
  @{ name='R3b_cond_array_write_y'; kind='reject_req'; role='R3b conditional array slot; write else y (R27 FN; R28 reject)' },
  @{ name='R2b_straight_array_write_x'; kind='reject_req'; role='R2b straight array slot; write x (R27 FN; R28 reject)' },
  @{ name='R5b_cond_elem_refvar_write_x'; kind='reject_req'; role='R5b conditional element slot = ref local r; write x (R27 FN; R28 reject)' },
  @{ name='R6_straight_elem_refvar_write_x'; kind='reject_req'; role='R6 straight element slot = ref local r; write x (R27 FN; R28 reject)' },
  @{ name='Q5b_cond_ref_field_write_y'; kind='reject_req'; role='Q5b conditional ref-field direct &mut; write else y (R27 FN; R28 reject)' },
  @{ name='R3b_cond_array_write_x_extra'; kind='reject_extra'; role='extra: R3b conditional array slot; write x (R27 FN; R28 reject)' },
  @{ name='Q5b_cond_ref_field_write_x_extra'; kind='reject_extra'; role='extra: Q5b conditional ref-field; write x (R27 FN; R28 reject)' },
  @{ name='R1b_straight_vec_old_z_allow'; kind='old_z_allow'; role='R1b straight Vec slot; write old z (q live): R27 reject (=Rust with q; not FP) -> R28 allow (semantic-safe; looser than Rust with q; P26 conservative/semantic difference, no new IR)' },
  @{ name='Q4b_qonly_allow'; kind='allow'; role='Q4b *q only (allow)' },
  @{ name='Q4b_qdead_writes_allow'; kind='allow'; role='Q4b q dead then write x/y/z (allow)' },
  @{ name='Q5b_qonly_allow'; kind='allow'; role='Q5b *q only (allow)' },
  @{ name='Q5b_qdead_writes_allow'; kind='allow'; role='Q5b q dead then write x/y/z (allow)' },
  @{ name='Q4b_old_z_conservative'; kind='old_z_cond'; role='Q4b conditional element; write old z with q live: R27 reject, R28 reject, Rust E0506 (P26: all three reject)' },
  @{ name='Q5b_old_z_conservative'; kind='old_z_cond'; role='Q5b conditional ref-field; write old z with q live: R27 reject, R28 reject, Rust E0506 (P26: all three reject)' }
)
function Run-Cases([string]$exe, [string]$elabel, [switch]$Baseline) {
  $tmp = Join-Path $env:TEMP ('ir47-repro-' + [Guid]::NewGuid().ToString('N').Substring(0, 8)); New-Item -ItemType Directory -Force -Path $tmp | Out-Null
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
      switch ($c.kind) {
        'reject_req' { $expected = 'allow (pre-fix FN expected on R27)'; $verdict = if ($actual -eq 'allow') { 'BASELINE_FN' } else { 'ALREADY_REJECT' } }
        'reject_extra' { $expected = 'allow (pre-fix FN expected on R27)'; $verdict = if ($actual -eq 'allow') { 'BASELINE_FN' } else { 'ALREADY_REJECT' } }
        'old_z_allow' { $expected = 'reject (R27 with q = Rust with q; not FP)'; $verdict = if ($actual -eq 'reject') { 'BASELINE_OLD_Z_REJECT' } else { 'AS_EXPECTED' } }
        'old_z_cond' { $expected = 'reject (all three reject per P26)'; $verdict = if ($actual -eq 'reject') { 'REJECT_AS_EXPECTED' } else { 'BASELINE_ALLOW' } }
        'allow' { $expected = 'allow'; $verdict = if ($actual -eq 'allow') { 'AS_EXPECTED' } else { 'CONSERVATIVE_REJECT' } }
      }
    } else {
      switch ($c.kind) {
        'reject_req' { $expected = 'reject(E-BORROW-CONFLICT)'; $verdict = if ($actual -eq 'reject' -and $hasEb) { 'AS_EXPECTED' } elseif ($actual -eq 'allow') { 'UNSOUND_FN' } else { 'REJECTED_NO_EBORROW' } }
        'reject_extra' { $expected = 'reject(E-BORROW-CONFLICT)'; $verdict = if ($actual -eq 'reject' -and $hasEb) { 'AS_EXPECTED' } elseif ($actual -eq 'allow') { 'UNSOUND_FN' } else { 'REJECTED_NO_EBORROW' } }
        'old_z_allow' { $expected = 'allow (old z borrow ended; R28 allow; Rust with q E0506)'; $verdict = if ($actual -eq 'allow') { 'AS_EXPECTED' } else { 'CONSERVATIVE_FP' } }
        'old_z_cond' { $expected = 'reject (P26: all three reject)'; $verdict = if ($actual -eq 'reject' -and $hasEb) { 'AS_EXPECTED' } elseif ($actual -eq 'allow') { 'ALLOWED_DIVERGES_P26' } else { 'REJECTED_NO_EBORROW' } }
        'allow' { $expected = 'allow'; $verdict = if ($actual -eq 'allow') { 'AS_EXPECTED' } else { 'CONSERVATIVE_FP' } }
      }
    }
    $rows += [ordered]@{ name = $c.name; kind = $c.kind; role = $c.role; expected = $expected; rc = $p.ExitCode; actual = $actual; verdict = $verdict; first_line = $first; has_eborrow = $hasEb; output = $text }
  }
  Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
  $req = @($rows | Where-Object { $_.name -in @('R1_straight_vec_write_x','Q4b_cond_vec_write_x','Q4b_cond_vec_write_y','R3b_cond_array_write_y','R2b_straight_array_write_x','R5b_cond_elem_refvar_write_x','R6_straight_elem_refvar_write_x','Q5b_cond_ref_field_write_y') })
  $ext = @($rows | Where-Object { $_.name -in @('R3b_cond_array_write_x_extra','Q5b_cond_ref_field_write_x_extra') })
  $oz = @($rows | Where-Object { $_.name -eq 'R1b_straight_vec_old_z_allow' })[0]
  $ctl = @($rows | Where-Object { $_.kind -eq 'allow' })
  $ozc = @($rows | Where-Object { $_.kind -eq 'old_z_cond' })
  [ordered]@{
    label = $elabel; binary = [ordered]@{ path = $exe; sha256 = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLower(); bytes = (Get-Item -LiteralPath $exe).Length; mtime = (Get-Item -LiteralPath $exe).LastWriteTime.ToString('yyyy-MM-ddTHH:mm:ss') }
    version = @((& $exe --version 2>&1 | Select-Object -First 2) | ForEach-Object { $_.ToString().Trim() })
    results = $rows
    req_total = $req.Count; req_reject_eborrow = @($req | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count
    extra_total = $ext.Count; extra_reject_eborrow = @($ext | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count
    old_z = [ordered]@{ rc = $oz.rc; actual = $oz.actual; verdict = $oz.verdict; first_line = $oz.first_line }
    controls_total = $ctl.Count; controls_allowed = @($ctl | Where-Object { $_.actual -eq 'allow' }).Count
    old_z_cond_total = $ozc.Count; old_z_cond_rejected = @($ozc | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count
    old_z_cond_ok = (($ozc.Count -eq 2) -and (@($ozc | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count -eq 2))
    baseline_fn = @($rows | Where-Object { $_.verdict -eq 'BASELINE_FN' } | ForEach-Object { $_.name })
    baseline_old_z_reject = @($rows | Where-Object { $_.verdict -eq 'BASELINE_OLD_Z_REJECT' } | ForEach-Object { $_.name })
    required_ok = (($req.Count -eq 8) -and (@($req | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count -eq 8))
    extra_ok = (($ext.Count -eq 2) -and (@($ext | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count -eq 2))
    controls_ok = (($ctl.Count -eq 4) -and (@($ctl | Where-Object { $_.actual -eq 'allow' }).Count -eq 4))
  }
}
$res = [ordered]@{
  schema = 'man-verify-ir47-repro/v1'
  at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:sszzz')
  task = 'task-69 (verify-release); IR-47 [P0] independent reproduction (R28 fix / R27 baseline)'
  ir_status = 'IR-47 [P0] OPEN per Lead D187/v35; R28 110b9d2b fix; NOT closed/sign-off by verify; P26 independent review pending'
  cases_dir = (Resolve-Path -LiteralPath $CasesDir).Path
  cases_sha256 = @{}
  r28 = Run-Cases ((Resolve-Path -LiteralPath $Lanc).Path) $Label
}
foreach ($f in (Get-ChildItem -LiteralPath $CasesDir -Filter '*.man' | Sort-Object Name)) { $res.cases_sha256[$f.Name] = (Get-FileHash -LiteralPath $f.FullName -Algorithm SHA256).Hash.ToLower() }
if ($BaselineLanc) {
  if (-not (Test-Path -LiteralPath $BaselineLanc)) { throw "baseline lanc not found: $BaselineLanc" }
  $res.baseline_r27 = Run-Cases ((Resolve-Path -LiteralPath $BaselineLanc).Path) $BaselineLabel -Baseline
}
$res.verdict = [ordered]@{
  r28_required8_reject = $res.r28.required_ok
  r28_extra2_reject = $res.r28.extra_ok
  r28_old_z_allow = $res.r28.old_z.verdict
  r28_controls_4 = $res.r28.controls_ok
  r28_old_z_cond = $res.r28.old_z_cond_ok
  r27_baseline_fn = if ($res.baseline_r27) { $res.baseline_r27.baseline_fn } else { 'NOTE: no baseline binary supplied' }
  r27_baseline_fn_count = if ($res.baseline_r27) { $res.baseline_r27.baseline_fn.Count } else { $null }
  r27_baseline_old_z_reject = if ($res.baseline_r27) { $res.baseline_r27.baseline_old_z_reject } else { $null }
  r27_baseline_controls = if ($res.baseline_r27) { $res.baseline_r27.controls_ok } else { $null }
  ir47_reproduced = if ($res.baseline_r27) { (($res.baseline_r27.baseline_fn.Count -ge 8) -and ($res.baseline_r27.baseline_old_z_reject -contains 'R1b_straight_vec_old_z_allow')) } else { $null }
  r28_fix_verified = ($res.r28.required_ok -and $res.r28.extra_ok -and $res.r28.controls_ok -and ($res.r28.old_z.verdict -eq 'AS_EXPECTED'))
}
$outDir = Split-Path -Parent $OutJson; if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Force -Path $outDir | Out-Null }
[IO.File]::WriteAllText($OutJson, (($res | ConvertTo-Json -Depth 10) + "`n"), (New-Object System.Text.UTF8Encoding($false)))
"R28 [$Label] required8=$($res.r28.required_ok) extra2=$($res.r28.extra_ok) old_z=$($res.r28.old_z.verdict) controls4=$($res.r28.controls_ok) old_z_cond=$($res.r28.old_z_cond_ok)"
if ($res.baseline_r27) { "R27 baseline [$BaselineLabel] fn_count=$($res.baseline_r27.baseline_fn.Count) old_z_reject=[$($res.baseline_r27.baseline_old_z_reject -join ',')] controls=$($res.baseline_r27.controls_ok) old_z_cond=$($res.baseline_r27.old_z_cond_ok)" }
"WROTE $OutJson"
