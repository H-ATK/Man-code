# verify-r12-ir42-repro.ps1 -- repeatable R-12 / IR-42 FP+FN verification (verify; 2026-12-24)
# Cases adapted from independent P20 (a78dbcee) §1.3 / %TEMP%\ir_r12 (verify copies in scripts/verify-r12-cases).
# Expected (correct semantics): Allow => exit 0; Reject => nonzero + E-BORROW-CONFLICT.
#   R20 (ff6bc1b3) observed per P20: P2/P4/P7/P11 accepted (unsound FN), K/B rejected (FP).
#   Current target/debug/lanc.exe may be R21 WIP snapshot; label with -Label; NOT acceptance by itself.
# This script does NOT build, run cargo/check/gate, or modify repo/core. Read-only execution of --check on temp cases.
param(
  [string]$Lanc = 'target\debug\lanc.exe',
  [string]$CasesDir = 'scripts\verify-r12-cases',
  [string]$OutJson = '',
  [string]$Label = 'snapshot'
)
$ErrorActionPreference = 'Continue'
$repo = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
if (-not [System.IO.Path]::IsPathRooted($Lanc)) { $Lanc = Join-Path $repo $Lanc }
if (-not [System.IO.Path]::IsPathRooted($CasesDir)) { $CasesDir = Join-Path $repo $CasesDir }
if ([string]::IsNullOrWhiteSpace($OutJson)) { $OutJson = Join-Path $repo ("docs\l9.5\verify-r12-ir42-" + ($Label -replace '[^A-Za-z0-9_-]', '_') + ".json") }
$expected = [ordered]@{
  'P2_priorq_neg.man' = 'Reject'; 'P4_prior_r16_neg.man' = 'Reject'; 'P7_priorq_b3_before_q3.man' = 'Reject'; 'P11_priorq_neg_print.man' = 'Reject'
  'K_priorq_r18_q3_olda3.man' = 'Allow'; 'B_priorr16q_then_r18.man' = 'Allow'
  'P6_r18_alone_neg.man' = 'Reject'; 'P10_split_neg.man' = 'Reject'
  'C_r18_alone.man' = 'Allow'; 'E_only_vw_q.man' = 'Allow'; 'F_r18_then_r16.man' = 'Allow'
}
if (-not (Test-Path -LiteralPath $Lanc)) { Write-Host ('FATAL: lanc missing: ' + $Lanc); exit 2 }
$bi = Get-Item -LiteralPath $Lanc
$res = [ordered]@{
  schema = 'man-verify-r12-ir42/v1'; label = $Label; at = (Get-Date).ToString('o')
  binary = @{ path = $Lanc; bytes = $bi.Length; mtime = $bi.LastWriteTime.ToString('o'); sha256 = (Get-FileHash -LiteralPath $Lanc -Algorithm SHA256).Hash.ToLower() }
  expected_semantics = 'Allow=exit0; Reject=nonzero+E-BORROW-CONFLICT'; cases = [ordered]@{}; summary = [ordered]@{}
  note = 'verify read-only --check snapshot; NOT acceptance; R21 acceptance requires commit+regression tests+gate+CI+independent; R20 binary (11:53:00) overwritten; P20 matrix is R20 evidence; no cargo/build/gate run here'
}
$ok = 0; $bad = 0; $fp = 0; $fn = 0
foreach ($name in $expected.Keys) {
  $f = Join-Path $CasesDir $name
  if (-not (Test-Path -LiteralPath $f)) { $res.cases[$name] = @{ error = 'case missing' }; $bad++; continue }
  $out = & $Lanc --check $f 2>&1 | Out-String
  $exit = $LASTEXITCODE
  $clean = ($out -replace "`e\[[0-9;?]*[A-Za-z]", '').Trim()
  $lines = @($clean -split "`r?`n" | Where-Object { $_.Trim() } | ForEach-Object { $_.Trim() })
  $first = if ($lines.Count -gt 0) { $lines[0] } else { '' }
  $isRejectErr = ($exit -ne 0) -and ($clean -match 'E-BORROW-CONFLICT|无法写入|borrow')
  $actual = if ($exit -eq 0) { 'Allow' } elseif ($isRejectErr) { 'Reject' } else { 'OtherError' }
  $exp = $expected[$name]
  $verdict = if ($actual -eq $exp) { 'correct' } elseif ($exp -eq 'Reject' -and $actual -eq 'Allow') { 'FN_UNSOUND_ACCEPT' } elseif ($exp -eq 'Allow' -and $actual -eq 'Reject') { 'FP_FALSE_REJECT' } else { 'other_mismatch' }
  if ($verdict -eq 'correct') { $ok++ } else { $bad++; if ($verdict -eq 'FN_UNSOUND_ACCEPT') { $fn++ }; if ($verdict -eq 'FP_FALSE_REJECT') { $fp++ } }
  $res.cases[$name] = [ordered]@{ file = $name; expected = $exp; actual = $actual; exit = $exit; verdict = $verdict; first_line = $first; output = $clean }
  Write-Host ("{0,-34} expected={1,-6} actual={2,-10} exit={3} => {4} | {5}" -f $name, $exp, $actual, $exit, $verdict, $first.Substring(0, [Math]::Min(120, $first.Length)))
}
$res.summary = @{ total = $expected.Count; correct = $ok; mismatch = $bad; fp_false_reject = $fp; fn_unsound_accept = $fn; all_correct = ($bad -eq 0) }
Write-Host ("SUMMARY label=$Label correct=$ok/$($expected.Count) mismatch=$bad fp=$fp fn=$fn binary_mtime=$($bi.LastWriteTime.ToString('yyyy-MM-dd HH:mm:ss')) sha=$((Get-FileHash -LiteralPath $Lanc -Algorithm SHA256).Hash.Substring(0,16))")
[System.IO.File]::WriteAllText($OutJson, ($res | ConvertTo-Json -Depth 10), (New-Object System.Text.UTF8Encoding($false)))
Write-Host ('WROTE ' + $OutJson)
