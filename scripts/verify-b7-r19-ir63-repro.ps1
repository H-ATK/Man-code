# verify-b7-r19-ir63-repro.ps1 -- independent IR-63 [P0] reproduction (verify task-75; 2026-12-25, D191/D197/D198; aligned P28 92502d10)
# R18 9cc3add2 baseline vs R19 aa2cdc55: YA/YB/YC fixed (R18 allow -> R19 reject);
# YD (const idx 0) + YD2 (conditional idx always 0) remain ALLOW at R18/R19 = residual FN (Rust E0506; R1 K4 control rejects);
# YL/YM/YN allow; R1 K4 control rejects. IR-63 stays OPEN [P0]; R19 partial fix; no v40. Read-only; writes JSON only.
param(
  [string]$R18Exe = 'C:\tmp\ir63-R18-target\debug\lanc.exe',
  [string]$R19Exe = 'C:\tmp\ir63-R19-target\debug\lanc.exe',
  [string]$CasesDir = '',
  [string]$OutJson = ''
)
$ErrorActionPreference = 'Stop'
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $CasesDir) { $CasesDir = Join-Path $scriptDir 'verify-b7-r19-ir63-cases' }
if (-not $OutJson) { $OutJson = Join-Path (Split-Path -Parent $scriptDir) 'docs\l9.5\verify-b7-r19-ir63-repro-2026-12-25.json' }
$spec = @(
  @{ name='YA_dyn_replace_while_q'; kind='reject'; role='YA dynamic idx q; sv.v=nv (frees buffer -> dangling/UAF); R18 FN -> R19 reject' },
  @{ name='YB_dyn_push_while_q'; kind='reject'; role='YB dynamic idx q; vec_push (realloc -> dangling); R18 FN -> R19 reject' },
  @{ name='YC_dyn_root_write_z2'; kind='reject'; role='YC dynamic idx (0/1) q; z2=6 (q may point z2); R18 FN -> R19 reject' },
  @{ name='YD_const_idx0_write_z2_allow'; kind='residual_yd'; role='YD const idx 0 q; z2=6: R18 allow, R19 allow = RESIDUAL FN; Rust E0506; R1 K4/YC reject; R19 report safe-sequential claim invalid (P28/D198)' },
  @{ name='YD2_cond_always0_write_z2'; kind='reject_extra'; role='YD2 conditional idx always 0 (non-straight block) q; z2=6: R18 allow (extra FN) -> R19 reject (fixed); Rust E0506' },
  @{ name='YL_dyn_normal_rw_allow'; kind='allow'; role='YL dynamic q normal read/write (allow)' },
  @{ name='YM_dyn_other_vec_allow'; kind='allow'; role='YM dynamic q; mutate other Vec (allow)' },
  @{ name='YN_dyn_q_unused_push_allow'; kind='allow'; role='YN dynamic q unused; direct vec_push (NLL allow)' },
  @{ name='R1_K4_q0_write_z2_control'; kind='reject_control'; role='R1 K4 control: direct q=&mut *sv.v[0]; z2=6; R18/R19 reject; Rust E0506' }
)
function Get-FirstError([string]$err) {
  foreach ($l in (($err -replace "`r", '') -split "`n")) { $s = $l.Trim(); if ($s -match '^error(\[|:| )') { return $s } }
  foreach ($l in (($err -replace "`r", '') -split "`n")) { $s = $l.Trim(); if ($s) { return $s } }
  return ''
}
function Run-Cases([string]$exe, [string]$elabel, [switch]$Baseline) {
  $tmp = Join-Path $env:TEMP ('ir63-repro-' + [Guid]::NewGuid().ToString('N').Substring(0, 8)); New-Item -ItemType Directory -Force -Path $tmp | Out-Null
  $rows = @()
  foreach ($c in $spec) {
    $f = Join-Path $CasesDir ($c.name + '.man')
    $so = Join-Path $tmp ($c.name + '.o'); $se = Join-Path $tmp ($c.name + '.e')
    $p = Start-Process -FilePath $exe -ArgumentList @('--check', $f) -Wait -PassThru -NoNewWindow -RedirectStandardOutput $so -RedirectStandardError $se
    $out = if (Test-Path $so) { Get-Content -LiteralPath $so -Raw -Encoding UTF8 } else { '' }
    $err = if (Test-Path $se) { Get-Content -LiteralPath $se -Raw -Encoding UTF8 } else { '' }
    $text = (($out + "`n" + $err) -replace "`r", '').Trim()
    $first = Get-FirstError $err
    $actual = if ($p.ExitCode -eq 0) { 'allow' } else { 'reject' }
    $eb = ($text -match 'E-BORROW-CONFLICT')
    if ($Baseline) {
      switch ($c.kind) {
        'reject' { $expected = 'allow (pre-fix FN expected on R18)'; $verdict = if ($actual -eq 'allow') { 'BASELINE_FN' } else { 'ALREADY_REJECT' } }
        'reject_extra' { $expected = 'allow (extra pre-fix FN expected on R18)'; $verdict = if ($actual -eq 'allow') { 'BASELINE_FN_EXTRA' } else { 'ALREADY_REJECT' } }
        'reject_control' { $expected = 'reject (R1 K4 control)'; $verdict = if ($actual -eq 'reject') { 'CONTROL_REJECT' } else { 'CONTROL_UNEXPECTED_ALLOW' } }
        'residual_yd' { $expected = 'allow (residual FN expected on R18)'; $verdict = if ($actual -eq 'allow') { 'BASELINE_RESIDUAL_FN' } else { 'ALREADY_REJECT' } }
        'allow' { $expected = 'allow'; $verdict = if ($actual -eq 'allow') { 'AS_EXPECTED' } else { 'CONSERVATIVE_REJECT' } }
      }
    } else {
      switch ($c.kind) {
        'reject' { $expected = 'reject(E-BORROW-CONFLICT)'; $verdict = if ($actual -eq 'reject' -and $eb) { 'AS_EXPECTED' } elseif ($actual -eq 'allow') { 'UNSOUND_FN' } else { 'REJECTED_NO_EBORROW' } }
        'reject_extra' { $expected = 'reject(E-BORROW-CONFLICT)'; $verdict = if ($actual -eq 'reject' -and $eb) { 'AS_EXPECTED' } elseif ($actual -eq 'allow') { 'UNSOUND_FN' } else { 'REJECTED_NO_EBORROW' } }
        'reject_control' { $expected = 'reject(E-BORROW-CONFLICT)'; $verdict = if ($actual -eq 'reject' -and $eb) { 'AS_EXPECTED' } elseif ($actual -eq 'allow') { 'CONTROL_UNEXPECTED_ALLOW' } else { 'REJECTED_NO_EBORROW' } }
        'residual_yd' { $expected = 'allow (residual FN; IR-63 OPEN)'; $verdict = if ($actual -eq 'allow') { 'RESIDUAL_FN' } else { 'FIXED_EARLY' } }
        'allow' { $expected = 'allow'; $verdict = if ($actual -eq 'allow') { 'AS_EXPECTED' } else { 'CONSERVATIVE_FP' } }
      }
    }
    $rows += [ordered]@{ name = $c.name; kind = $c.kind; role = $c.role; expected = $expected; rc = $p.ExitCode; actual = $actual; verdict = $verdict; first_line = $first; has_eborrow = $eb; output = $text }
  }
  Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
  $rej = @($rows | Where-Object { $_.kind -eq 'reject' }); $extra = @($rows | Where-Object { $_.kind -eq 'reject_extra' }); $res = @($rows | Where-Object { $_.kind -eq 'residual_yd' }); $ctl = @($rows | Where-Object { $_.kind -eq 'reject_control' }); $allw = @($rows | Where-Object { $_.kind -eq 'allow' })
  [ordered]@{
    label = $elabel; binary = [ordered]@{ path = $exe; sha256 = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLower(); bytes = (Get-Item -LiteralPath $exe).Length; mtime = (Get-Item -LiteralPath $exe).LastWriteTime.ToString('yyyy-MM-ddTHH:mm:ss') }
    version = @((& $exe --version 2>&1 | Select-Object -First 2) | ForEach-Object { $_.ToString().Trim() })
    results = $rows
    reject3_total = $rej.Count; reject3_rejected_eborrow = @($rej | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count
    extra_yd2_total = $extra.Count; extra_yd2_rejected_eborrow = @($extra | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count
    residual_yd_total = $res.Count; residual_yd_allowed = @($res | Where-Object { $_.actual -eq 'allow' }).Count
    control_k4_reject = (@($ctl | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count -eq 1)
    allow3_total = $allw.Count; allow3_allowed = @($allw | Where-Object { $_.actual -eq 'allow' }).Count
    baseline_fn = @($rej | Where-Object { $_.verdict -eq 'BASELINE_FN' } | ForEach-Object { $_.name })
    baseline_residual_fn = @($res | Where-Object { $_.verdict -eq 'BASELINE_RESIDUAL_FN' } | ForEach-Object { $_.name })
    baseline_extra_fn = @($extra | Where-Object { $_.verdict -eq 'BASELINE_FN_EXTRA' } | ForEach-Object { $_.name })
    reject3_ok = (($rej.Count -eq 3) -and (@($rej | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count -eq 3))
    extra_yd2_ok = (($extra.Count -eq 1) -and (@($extra | Where-Object { $_.actual -eq 'reject' -and $_.has_eborrow }).Count -eq 1))
    allow3_ok = (($allw.Count -eq 3) -and (@($allw | Where-Object { $_.actual -eq 'allow' }).Count -eq 3))
    residual_yd_ok = (($res.Count -eq 1) -and (@($res | Where-Object { $_.actual -eq 'allow' }).Count -eq 1))
  }
}
$res = [ordered]@{
  schema = 'man-verify-b7-r19-ir63-repro/v1'; at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:sszzz')
  task = 'task-75 (verify-release); B7 R19 / IR-63 [P0] independent reproduction (R18 baseline -> R19 partial fix; YD residual)'
  ir_status = 'IR-63 [P0] OPEN per P28 92502d10 / D198 / Lead D191 / v39 (63/CLOSED 46/OPEN 8; P0 4: IR-01/02/03/63); R19 aa2cdc55 PARTIAL fix (YA/YB/YC); YD residual FN; no v40; R20 must fix YD; verify does not close/sign off; R20 WIP not in scope'
  p28_alignment = 'P28 92502d10: R19 partial fix; YD R18/R19 allow vs Rust E0506 / R1 K4 reject / R19 YC reject; R19 report YD safe-sequential claim invalid; IR-63 OPEN; no v40; v39 unchanged; R20 must fix YD (D198)'
  cases_dir = (Resolve-Path -LiteralPath $CasesDir).Path; cases_sha256 = @{}
  r19 = Run-Cases ((Resolve-Path -LiteralPath $R19Exe).Path) 'R19-aa2cdc55-rebuild'
}
if (-not (Test-Path -LiteralPath $R18Exe)) { throw "R18 exe missing: $R18Exe" }
$res.baseline_r18 = Run-Cases ((Resolve-Path -LiteralPath $R18Exe).Path) 'R18-9cc3add2-rebuild' -Baseline
foreach ($f in (Get-ChildItem -LiteralPath $CasesDir -Filter '*.man' | Sort-Object Name)) { $res.cases_sha256[$f.Name] = (Get-FileHash -LiteralPath $f.FullName -Algorithm SHA256).Hash.ToLower() }
$res.verdict = [ordered]@{
  r18_baseline_fn = $res.baseline_r18.baseline_fn; r18_baseline_fn_count = $res.baseline_r18.baseline_fn.Count
  r18_baseline_extra_fn = $res.baseline_r18.baseline_extra_fn
  r18_baseline_residual_yd = $res.baseline_r18.baseline_residual_fn
  r19_reject3_fixed = $res.r19.reject3_ok; r19_extra_yd2_fixed = $res.r19.extra_yd2_ok; r19_allow3 = $res.r19.allow3_ok
  r19_yd_residual = $res.r19.residual_yd_ok; r19_yd_residual_cases = @($res.r19.results | Where-Object { $_.kind -eq 'residual_yd' -and $_.actual -eq 'allow' } | ForEach-Object { $_.name })
  r19_k4_control_reject = $res.r19.control_k4_reject
  ir63_reproduced = (($res.baseline_r18.baseline_fn.Count -eq 3) -and ($res.baseline_r18.baseline_residual_fn.Count -eq 1) -and ($res.baseline_r18.baseline_extra_fn.Count -eq 1))
  r19_partial_fix = ($res.r19.reject3_ok -and $res.r19.extra_yd2_ok -and $res.r19.allow3_ok -and $res.r19.residual_yd_ok -and $res.r19.control_k4_reject)
  yd_residual_fn = ($res.r19.residual_yd_ok -and $res.baseline_r18.residual_yd_ok)
  ir63_closed = $false; signoff = $false
  note = 'R19 fixes YA/YB/YC and extra YD2 (conditional idx always 0); YD (const idx 0) remains allow on R18 and R19 = residual FN; Rust E0506; R1 K4 control rejects on R18/R19; YC rejects; IR-63 stays OPEN; R20 must fix YD (P28/D198)'
}
$outDir = Split-Path -Parent $OutJson; if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Force -Path $outDir | Out-Null }
[IO.File]::WriteAllText($OutJson, (($res | ConvertTo-Json -Depth 10) + "`n"), (New-Object System.Text.UTF8Encoding($false)))
"R19 [$($res.r19.label)] reject3=$($res.r19.reject3_ok) allow3=$($res.r19.allow3_ok) yd_residual=$($res.r19.residual_yd_ok) k4=$($res.r19.control_k4_reject)"
"R18 baseline [$($res.baseline_r18.label)] fn_count=$($res.baseline_r18.baseline_fn.Count) residual_yd=[$($res.baseline_r18.baseline_residual_fn -join ',')]"
"WROTE $OutJson"
