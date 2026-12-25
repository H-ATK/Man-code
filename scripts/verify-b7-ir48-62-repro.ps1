# verify-b7-ir48-62-repro.ps1 -- independent B7 R1-R18 / IR-48..62 reproduction (verify task-72; 2026-12-25)
# Runs representative probes (54 Man cases: IR-48..62 + R5/R6/R9 precision/boundary) across R28 baseline and every B7 R1..R18 rebuild.
# Read-only; writes JSON evidence only. No gate/lock; no repo target/ used.
param(
  [string]$BuildRoot = 'C:\tmp',
  [string]$R28Exe = 'C:\tmp\ir47-r28-target\debug\lanc.exe',
  [string]$CasesDir = '',
  [string]$OutJson = '',
  [switch]$SkipMatrix
)
$ErrorActionPreference = 'Stop'
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $CasesDir) { $CasesDir = Join-Path $scriptDir 'verify-b7-ir48-62-cases' }
if (-not $OutJson) { $OutJson = Join-Path (Split-Path -Parent $scriptDir) 'docs\l9.5\verify-b7-r1-r18-ir48-62-repro-2026-12-25.json' }
$meta = Get-Content -LiteralPath (Join-Path $CasesDir '_meta.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$caseNames = @($meta | ForEach-Object { $_.name })
$rounds = @('R1','R2','R3','R4','R5','R6','R7','R8','R9','R10','R11','R12','R13','R14','R15','R16','R17','R18')
$builds = [ordered]@{}
$builds['R28'] = $R28Exe
foreach ($r in $rounds) { $builds[$r] = Join-Path $BuildRoot ("b7-$r-target\debug\lanc.exe") }
$tags = @('R28') + $rounds
$missing = @(); foreach ($t in $tags) { if (-not (Test-Path -LiteralPath $builds[$t])) { $missing += "$t=$($builds[$t])" } }
if ($missing.Count -gt 0) { throw ("missing builds: " + ($missing -join '; ')) }

function Get-FirstError([string]$err) {
  $lines = ($err -replace "`r", '') -split "`n"
  foreach ($l in $lines) { $s = $l.Trim(); if ($s -match '^error(\[|:| )') { return $s } }
  foreach ($l in $lines) { $s = $l.Trim(); if ($s) { return $s } }
  return ''
}
$matrix = [ordered]@{}
$full = @{}
$tmp = Join-Path $env:TEMP ('b7-repro-' + [Guid]::NewGuid().ToString('N').Substring(0, 8)); New-Item -ItemType Directory -Force -Path $tmp | Out-Null
foreach ($t in $tags) {
  $exe = (Resolve-Path -LiteralPath $builds[$t]).Path
  $m = [ordered]@{}
  foreach ($c in $meta) {
    $f = Join-Path $CasesDir ($c.name + '.man')
    $so = Join-Path $tmp ($t + '-' + $c.name + '.o'); $se = Join-Path $tmp ($t + '-' + $c.name + '.e')
    $p = Start-Process -FilePath $exe -ArgumentList @('--check', $f) -Wait -PassThru -NoNewWindow -RedirectStandardOutput $so -RedirectStandardError $se
    $out = if (Test-Path $so) { Get-Content -LiteralPath $so -Raw -Encoding UTF8 } else { '' }
    $err = if (Test-Path $se) { Get-Content -LiteralPath $se -Raw -Encoding UTF8 } else { '' }
    $text = (($out + "`n" + $err) -replace "`r", '').Trim()
    $first = Get-FirstError $err
    $actual = if ($p.ExitCode -eq 0) { 'allow' } else { 'reject' }
    $eb = ($text -match 'E-BORROW-CONFLICT')
    $m[$c.name] = [ordered]@{ rc = $p.ExitCode; actual = $actual; eb = $eb; first = $first }
    if ($t -eq 'R28' -or $t -eq 'R18' -or $t -eq $c.round) { $full["$t|$($c.name)"] = $text }
  }
  $matrix[$t] = $m
}
Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue

function RoundNum([string]$r) { return [int]($r.Substring(1)) }
$overrides = @{
  'R5_R6_T1_old_z_after_replace' = @{ R28 = 'reject'; R5 = 'reject'; R6 = 'reject'; R18 = 'reject' }
  'R9_mut_copy_still_reject' = @{ R28 = 'allow'; R7 = 'reject'; R8 = 'reject'; R9 = 'reject'; R18 = 'reject' }
  'R9_GB_write_root_after_copy_reject' = @{ R28 = 'reject'; R8 = 'reject'; R9 = 'reject'; R18 = 'reject' }
  'R5_R6_S4_array_replace_allow' = @{ R28 = 'reject'; R5 = 'reject'; R6 = 'allow'; R18 = 'allow' }
  'R9_GE_shared_ref_copy_allow' = @{ R28 = 'reject'; R8 = 'reject'; R9 = 'allow'; R18 = 'allow' }
}
$checks = @(); $violations = @()
foreach ($c in $meta) {
  $name = $c.name; $rnd = $c.round; $kind = $c.kind
  $exp = @{}
  if ($overrides.ContainsKey($name)) {
    foreach ($k in $overrides[$name].Keys) { $exp[$k] = $overrides[$name][$k] }
  } elseif ($kind -eq 'reject') {
    $prev = if ($rnd -eq 'R1') { 'R28' } else { 'R' + (RoundNum $rnd - 1) }
    $exp['R28'] = 'allow'; $exp[$prev] = 'allow'; $exp[$rnd] = 'reject'; $exp['R18'] = 'reject'
  } elseif ($kind -eq 'allow') {
    $exp['R28'] = 'allow'; $exp[$rnd] = 'allow'; $exp['R18'] = 'allow'
  } elseif ($kind -eq 'precision') {
    if ($rnd -eq 'R6') { $exp['R28'] = 'reject'; $exp['R5'] = 'reject'; $exp['R6'] = 'allow'; $exp['R18'] = 'allow' }
    elseif ($rnd -eq 'R9') { $exp['R28'] = 'reject'; $exp['R8'] = 'reject'; $exp['R9'] = 'allow'; $exp['R18'] = 'allow' }
    else { $exp['R28'] = 'reject'; $exp[$rnd] = 'allow'; $exp['R18'] = 'allow' }
  }
  foreach ($t in $exp.Keys) {
    $want = $exp[$t]; $got = $matrix[$t][$name]
    $ok = ($got.actual -eq $want)
    if ($want -eq 'reject' -and ($t -eq $rnd -or $t -eq 'R18')) { $ok = $ok -and $got.eb }
    $checks += [ordered]@{ case = $name; round = $rnd; kind = $kind; at = $t; expected = $want; actual = $got.actual; eb = $got.eb; ok = $ok; first = $got.first }
    if (-not $ok) { $violations += "$name @ $t expected=$want actual=$($got.actual) eb=$($got.eb) first=$($got.first)" }
  }
}
$perRound = @()
foreach ($r in $rounds) {
  $rcases = @($meta | Where-Object { $_.round -eq $r })
  $rchecks = @($checks | Where-Object { $_.round -eq $r })
  $perRound += [ordered]@{ round = $r; cases = $rcases.Count; checks = $rchecks.Count; passed = @($rchecks | Where-Object { $_.ok }).Count; failed = @($rchecks | Where-Object { -not $_.ok }).Count; cases_names = @($rcases | ForEach-Object { $_.name }) }
}
$r28 = [ordered]@{
  fn_reject_probes = @($meta | Where-Object { $_.kind -eq 'reject' -and ($matrix['R28'][$_.name].actual -eq 'allow') } | ForEach-Object { $_.name })
  fp_precision_probes = @($meta | Where-Object { $_.kind -eq 'precision' -and ($matrix['R28'][$_.name].actual -eq 'reject') } | ForEach-Object { $_.name })
  allow_probes = @($meta | Where-Object { $_.kind -eq 'allow' -and ($matrix['R28'][$_.name].actual -eq 'allow') } | ForEach-Object { $_.name })
  r28_reject_other = @($meta | Where-Object { $matrix['R28'][$_.name].actual -eq 'reject' } | ForEach-Object { $_.name })
}
$res = [ordered]@{
  schema = 'man-verify-b7-ir48-62-repro/v1'
  at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:sszzz')
  task = 'task-72 (verify-release); B7 R1-R18 / IR-48..62 [P0] independent reproduction (R28 baseline -> per-round fix; R5/R6/R9 precision/boundary)'
  ir_status = 'IR-48..62 [P0] OPEN per Lead D189/v37 (62 findings/CLOSED 31/OPEN 22; P0 18: IR-01/02/03 + IR-48..62); B7 R1-R18 fix; NOT closed/sign-off by verify; P27 independent review pending'
  cases_dir = (Resolve-Path -LiteralPath $CasesDir).Path
  cases = @($meta | ForEach-Object { [ordered]@{ name = $_.name; round = $_.round; kind = $_.kind; role = $_.role } })
  cases_sha256 = @{}
  builds = [ordered]@{}
  matrix = $matrix
  checks = $checks
  per_round = $perRound
  default_checks_passed = @($checks | Where-Object { $_.ok }).Count
  default_checks_total = $checks.Count
  violations = $violations
  r28_baseline = $r28
  verdict = [ordered]@{ all_checks_ok = ($violations.Count -eq 0); violations_count = $violations.Count; r28_fn_reject_count = $r28.fn_reject_probes.Count; r28_fp_precision = $r28.fp_precision_probes; r18_all_ok = (@($checks | Where-Object { $_.at -eq 'R18' -and -not $_.ok }).Count -eq 0) }
}
foreach ($f in (Get-ChildItem -LiteralPath $CasesDir -Filter '*.man' | Sort-Object Name)) { $res.cases_sha256[$f.Name] = (Get-FileHash -LiteralPath $f.FullName -Algorithm SHA256).Hash.ToLower() }
foreach ($t in $tags) { $b = Get-Item -LiteralPath $builds[$t]; $res.builds[$t] = [ordered]@{ path = $builds[$t]; sha256 = (Get-FileHash -LiteralPath $builds[$t] -Algorithm SHA256).Hash.ToLower(); bytes = $b.Length; mtime = $b.LastWriteTime.ToString('yyyy-MM-ddTHH:mm:ss') } }
$outDir = Split-Path -Parent $OutJson; if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Force -Path $outDir | Out-Null }
[IO.File]::WriteAllText($OutJson, (($res | ConvertTo-Json -Depth 12) + "`n"), (New-Object System.Text.UTF8Encoding($false)))
"checks=$($checks.Count) passed=$($checks | Where-Object { $_.ok }).Count violations=$($violations.Count)"
"R28 FN reject probes=$($r28.fn_reject_probes.Count); R28 FP precision=[$($r28.fp_precision_probes -join ',')]"
if ($violations.Count -gt 0) { $violations | Select-Object -First 20 | ForEach-Object { "VIOL: $_" } }
"WROTE $OutJson"
