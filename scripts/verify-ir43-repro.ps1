# verify-ir43-repro.ps1 -- independent IR-43 [P0] reproduction (verify task-48; 2026-12-24, D176)
# Runs Man probe cases (C1/C2/C3 = expected reject under IR-43; L1 = expected reject; A1-A4/B1 controls)
# against a supplied lanc.exe (C+4 pinned portable zip bin/lanc.exe; NOT the R23 WIP target/debug build).
# Read-only: does not modify core/tests/archive; writes only the JSON evidence file.
param(
  [Parameter(Mandatory=$true)][string]$Lanc,
  [string]$CasesDir = '',
  [string]$OutJson = '',
  [string]$Source = 'C+4 pinned portable zip bin/lanc.exe (archive candidate-c4-7539ff37)'
)
$ErrorActionPreference = 'Stop'
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $CasesDir) { $CasesDir = Join-Path $scriptDir 'verify-ir43-cases' }
if (-not $OutJson) { $OutJson = Join-Path (Split-Path -Parent $scriptDir) 'docs\l9.5\verify-ir43-repro-2026-12-24.json' }
if (-not (Test-Path -LiteralPath $Lanc)) { throw "lanc not found: $Lanc" }
$lancFull = (Resolve-Path -LiteralPath $Lanc).Path
$cases = @(
  @{ name = 'C1'; file = 'C1_cond_push_else_b3_write.man'; expect = 'reject'; role = 'IR-43 FN probe: flag=false, push b3, write b3 while q=&mut *sv.v[0]' },
  @{ name = 'C2'; file = 'C2_cond_push_then_a3_write.man'; expect = 'reject'; role = 'IR-43 FN probe: flag=true, push a3, write a3 while q active' },
  @{ name = 'C3'; file = 'C3_cond_push_both_writes.man'; expect = 'reject'; role = 'IR-43 FN probe: push both candidates, write a3 and b3 while q active' },
  @{ name = 'L1'; file = 'L1_loop_push_a3_write.man'; expect = 'reject'; role = 'loop single-candidate push; expected conservative reject (direction safe)' },
  @{ name = 'A1'; file = 'A1_cond_q_write_only_allow.man'; expect = 'allow'; role = 'control: write only via q (allowed)' },
  @{ name = 'A2'; file = 'A2_cond_q_dead_then_a3_allow.man'; expect = 'allow'; role = 'control: q dead before writing a3 (allowed)' },
  @{ name = 'A3'; file = 'A3_cond_single_candidate_b3_allow.man'; expect = 'allow'; role = 'control: single candidate b3, write b3 (allowed)' },
  @{ name = 'A4'; file = 'A4_cond_single_candidate_a3_reject.man'; expect = 'reject'; role = 'control: single candidate a3, write a3 (reject)' },
  @{ name = 'B1'; file = 'B1_writes_after_cond_r18_like.man'; expect = 'allow'; role = 'control: writes after cond, R18-like (allowed)' }
)
$tmp = Join-Path $env:TEMP ('ir43-' + [Guid]::NewGuid().ToString('N').Substring(0, 8)); New-Item -ItemType Directory -Force -Path $tmp | Out-Null
$v = & $lancFull --version 2>&1 | Out-String
$vexp = ((& $lancFull --version 2>&1 | Select-String 'commit|LLVM|host') | ForEach-Object { $_.Line.Trim() }) -join '; '
$rows = @()
foreach ($c in $cases) {
  $f = Join-Path $CasesDir $c.file
  if (-not (Test-Path -LiteralPath $f)) { throw "case missing: $f" }
  $so = Join-Path $tmp ($c.name + '.out'); $se = Join-Path $tmp ($c.name + '.err')
  $p = Start-Process -FilePath $lancFull -ArgumentList @('--check', $f) -Wait -PassThru -NoNewWindow -RedirectStandardOutput $so -RedirectStandardError $se
  $rc = $p.ExitCode
  $out = if (Test-Path $so) { (Get-Content -LiteralPath $so -Raw -Encoding UTF8) } else { '' }
  $err = if (Test-Path $se) { (Get-Content -LiteralPath $se -Raw -Encoding UTF8) } else { '' }
  $text = (($out + "`n" + $err) -replace "`r", '').Trim()
  $first = ($text -split "`n" | Where-Object { $_.Trim() } | Select-Object -First 1)
  if ($first) { $first = $first.Trim() } else { $first = '' }
  $actual = if ($rc -eq 0) { 'allow' } else { 'reject' }
  $verdict = if ($actual -eq $c.expect) { 'AS_EXPECTED' } elseif ($c.expect -eq 'reject') { 'UNSOUND_FN' } else { 'CONSERVATIVE_FP' }
  $rows += [ordered]@{ name = $c.name; file = $c.file; role = $c.role; expected = $c.expect; rc = $rc; actual = $actual; verdict = $verdict; first_error_line = $first; output = $text }
}
Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
$fnCases = @($rows | Where-Object { $_.verdict -eq 'UNSOUND_FN' } | ForEach-Object { $_.name })
$fpCases = @($rows | Where-Object { $_.verdict -eq 'CONSERVATIVE_FP' } | ForEach-Object { $_.name })
$ir43 = @($rows | Where-Object { $_.name -in @('C1', 'C2', 'C3') -and $_.verdict -eq 'UNSOUND_FN' }).Count
$l1ok = (($rows | Where-Object { $_.name -eq 'L1' }).verdict -eq 'AS_EXPECTED')
$ctrl = @($rows | Where-Object { $_.name -in @('A1', 'A2', 'A3', 'A4', 'B1') -and $_.verdict -ne 'AS_EXPECTED' }).Count -eq 0
$res = [ordered]@{
  schema = 'man-verify-ir43-repro/v1'
  at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:sszzz')
  task = 'task-48 (verify-release); D176 IR-43 independent reproduction'
  source = $Source
  lanc_path = $lancFull
  lanc_sha256 = (Get-FileHash -LiteralPath $lancFull -Algorithm SHA256).Hash.ToLower()
  lanc_version_lines = @($vexp -split '; ')
  cases_dir = (Resolve-Path -LiteralPath $CasesDir).Path
  expected = 'C1/C2/C3 reject; L1 reject; controls A1/A2/A3/B1 allow, A4 reject'
  results = $rows
  fn_cases = $fnCases; fp_cases = $fpCases
  ir43_fn_probes = $ir43; l1_direction_safe_reject = $l1ok; controls_ok = $ctrl
  ir43_reproduced = (($ir43 -eq 3) -and $l1ok)
  notes = @(
    'C1/C2/C3 accepted (exit 0) = unsound FN: writing a borrowed candidate (a3/b3) while q=&mut *sv.v[0] is active.',
    'L1 loop single-candidate rejected (E-BORROW-CONFLICT) = direction safe (not an FP).',
    'Binary is C+4 pinned portable zip bin/lanc.exe (commit 7539ff37); target/debug/lanc.exe was NOT used (mtime 17:33, commit unknown = R23 WIP, uncommitted).',
    'IR-43 [P0] OPEN; C+4 contains R22 code + IR-43 -> not acceptable/not release-ready/not closeable; R23 fix is outside C+4; no waiver; no rebuild.'
  )
}
$outDir = Split-Path -Parent $OutJson; if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Force -Path $outDir | Out-Null }
[IO.File]::WriteAllText($OutJson, (($res | ConvertTo-Json -Depth 8) + "`n"), (New-Object System.Text.UTF8Encoding($false)))
$rows | ForEach-Object { "{0} rc={1} expected={2} actual={3} verdict={4} err=[{5}]" -f $_.name, $_.rc, $_.expected, $_.actual, $_.verdict, $_.first_error_line.Substring(0, [Math]::Min(100, $_.first_error_line.Length)) }
"VERDICT: ir43_reproduced=$($res.ir43_reproduced) FN=$($fnCases -join ',') L1_reject=$l1ok controls_ok=$ctrl -> $OutJson"
