# conformance-report.ps1 — GAP-25 证据脚本（第 166–170 轮；R33 补 H2 stdout 差分数；R35 补 H2 退出码差分与生成式差分数；R39 起差分含 `-Os` 六路 + `h2_diff_opt_levels`；新批 R3 起扩 `-O1/-O3` 十路（opt_levels=5）；R11 起目标机 QEMU 五档 15 次 + H2 随机种子常驻 `h2_random_seed_diff_cases`；CI Windows job 产出工件）
# 运行 conformance + miscompile_probes + grammar_contract，产出 JSON（用例数/通过数/目标机运行数/H2 stdout·退出码·生成式差分数/失败归档数/文法规则数/样本数/耗时/哈希）供 21 章与 manifest 引用。
# 用法：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\conformance-report.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\conformance-report.ps1 -Output docs\l9.5\conformance-report.json
# 要求：PATH 里有 cargo、clang（与 scripts\check.cmd 相同）；脚本会自动切到仓库根。
param(
    [string]$Output = "docs/l9.5/conformance-report.json"
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo

function Invoke-TestSuite {
    param([string]$Binary, [string]$Package = 'lanc')
    $tmp = Join-Path ([IO.Path]::GetTempPath()) ("man-report-" + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Force -Path $tmp | Out-Null
    $stdout = Join-Path $tmp "$Binary.out.log"
    $stderr = Join-Path $tmp "$Binary.err.log"
    $start = Get-Date
    try {
        $p = Start-Process -FilePath 'cargo' `
            -ArgumentList @('test', '-p', $Package, '--test', $Binary, '--', '--nocapture') `
            -WorkingDirectory $repo -NoNewWindow -PassThru -Wait `
            -RedirectStandardOutput $stdout -RedirectStandardError $stderr
    }
    catch {
        throw "启动 cargo test --test $Binary 失败：$($_.Exception.Message)"
    }
    $elapsed = [math]::Round(((Get-Date) - $start).TotalSeconds, 2)
    $outText = if (Test-Path $stdout) { [string](Get-Content -LiteralPath $stdout -Raw -Encoding UTF8) } else { '' }
    $errText = if (Test-Path $stderr) { [string](Get-Content -LiteralPath $stderr -Raw -Encoding UTF8) } else { '' }
    $text = "$outText`n$errText"
    $m = [regex]::Match($text, 'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; \d+ filtered out; finished in ([\d.]+)s')
    if (-not $m.Success) {
        $tail = ($text -split "`n" | Select-Object -Last 25) -join "`n"
        throw "无法解析 $Binary 测试结果（cargo exit=$($p.ExitCode)，日志 $tmp）。尾部：`n$tail"
    }
    return [pscustomobject]@{
        Binary = $Binary
        Package = $Package
        ExitCode = $p.ExitCode
        Text = $text
        Status = $m.Groups[1].Value
        Passed = [int]$m.Groups[2].Value
        Failed = [int]$m.Groups[3].Value
        Ignored = [int]$m.Groups[4].Value
        DurationSeconds = [double]$m.Groups[5].Value
        WallSeconds = $elapsed
        LogDir = $tmp
    }
}

function Get-InventorySum {
    param([string]$Text, [string]$Kind)
    $sum = 0
    foreach ($m in [regex]::Matches($Text, "CONFORMANCE_INVENTORY $Kind=(\d+)")) {
        $sum += [int]$m.Groups[1].Value
    }
    return $sum
}

$totalStart = Get-Date
$conformance = Invoke-TestSuite 'conformance'
$probes = Invoke-TestSuite 'miscompile_probes'
$grammar = Invoke-TestSuite 'grammar_contract' 'l-frontend'

$positive = Get-InventorySum $conformance.Text 'positive'
$negative = Get-InventorySum $conformance.Text 'negative'
$targetRuns = Get-InventorySum $conformance.Text 'target_runs'
$stdoutDiff = Get-InventorySum $conformance.Text 'stdout_diff'
$diffExit = Get-InventorySum $conformance.Text 'diff_exit'
$genDiff = Get-InventorySum $conformance.Text 'generated_diff'
$randDiff = Get-InventorySum $conformance.Text 'random_seed_diff'
$optLevels = Get-InventorySum $conformance.Text 'diff_opt_levels'
$regressionCases = Get-InventorySum $probes.Text 'regression_cases'
$grammarRules = 0
$grammarDecisions = 0
$grammarLevels = 0
$grammarSamples = 0
$grammarAccept = 0
$grammarReject = 0
$gm = [regex]::Match($grammar.Text, 'GRAMMAR_CONTRACT rules=(\d+)')
if ($gm.Success) { $grammarRules = [int]$gm.Groups[1].Value }
$gm = [regex]::Match($grammar.Text, 'GRAMMAR_DECISIONS decisions=(\d+) precedence_levels=(\d+)')
if ($gm.Success) {
    $grammarDecisions = [int]$gm.Groups[1].Value
    $grammarLevels = [int]$gm.Groups[2].Value
}
$gm = [regex]::Match($grammar.Text, 'GRAMMAR_SAMPLES total=(\d+) accept=(\d+) reject=(\d+)')
if ($gm.Success) {
    $grammarSamples = [int]$gm.Groups[1].Value
    $grammarAccept = [int]$gm.Groups[2].Value
    $grammarReject = [int]$gm.Groups[3].Value
}
$totalCases = $positive + $negative

# 第 171 轮：conformance 系统分组（5 个套件各打印一行 CONFORMANCE_GROUPS）
$groupsFile = Join-Path $repo 'docs/l9.5/conformance-groups.json'
$groupSpec = Get-Content $groupsFile -Raw -Encoding UTF8 | ConvertFrom-Json
$categoryIds = @($groupSpec.categories | ForEach-Object { $_.id })
$groupTotals = @{}
foreach ($id in $categoryIds) { $groupTotals[$id] = 0 }
$groupTotal = 0
foreach ($line in ($conformance.Text -split "`r?`n")) {
    if ($line -match '^CONFORMANCE_GROUPS\s+(.+)$') {
        $fields = @{}
        foreach ($kv in ($Matches[1] -split '\s+')) {
            $pair = $kv -split '=', 2
            if ($pair.Count -eq 2) { $fields[$pair[0]] = $pair[1] }
        }
        foreach ($id in $categoryIds) {
            if ($fields.ContainsKey($id)) { $groupTotals[$id] += [int]$fields[$id] }
        }
        if ($fields.ContainsKey('total')) { $groupTotal += [int]$fields['total'] }
    }
}
$groupMinMet = $true
$groupMin = [ordered]@{}
foreach ($cat in $groupSpec.categories) {
    $got = [int]$groupTotals[$cat.id]
    $min = [int]$cat.min_total
    $met = ($got -ge $min)
    if (-not $met) { $groupMinMet = $false }
    $groupMin[$cat.id] = [ordered]@{ count = $got; min_total = $min; met = $met }
}
$groupsOk = ($groupTotal -eq $totalCases) -and $groupMinMet
$groupLine = ($categoryIds | ForEach-Object { "$_=$($groupTotals[$_])" }) -join ' '
# 第 172 轮：Linux/ELF 目标产物重建可复现（scripts/linux-elf-repro.ps1 的独立报告）
$linuxElfOk = $true
$linuxElf = [ordered]@{ present = $false; ok = $true }
$linuxPath = Join-Path $repo 'docs/l9.5/linux-elf-repro.json'
if (Test-Path $linuxPath) {
    $lf = Get-Content $linuxPath -Raw -Encoding UTF8 | ConvertFrom-Json
    $linuxElfOk = ([bool]$lf.equal) -and ([bool]$lf.smoke.ok)
    $linuxElf = [ordered]@{
        present = $true
        report = 'docs/l9.5/linux-elf-repro.json'
        target = $lf.target
        equal = [bool]$lf.equal
        hash_sha256 = $lf.build1.hash_sha256
        size_bytes = [int]$lf.build1.size_bytes
        clean_before = [bool]$lf.clean_before
        clean_between = [bool]$lf.clean_between
        smoke_ok = [bool]$lf.smoke.ok
        smoke_exit_code = [int]$lf.smoke.exit_code
        scope = $lf.note
        ok = $linuxElfOk
    }
}
$commit = (& git rev-parse --short HEAD).Trim()
$commitFull = (& git rev-parse HEAD).Trim()
$conformanceHash = (Get-FileHash 'crates/lanc/tests/conformance.rs' -Algorithm SHA256).Hash.ToLower()
$probesHash = (Get-FileHash 'crates/lanc/tests/miscompile_probes.rs' -Algorithm SHA256).Hash.ToLower()
$grammarHash = (Get-FileHash 'crates/l-frontend/tests/grammar_contract.rs' -Algorithm SHA256).Hash.ToLower()
$scriptHash = (Get-FileHash $PSCommandPath -Algorithm SHA256).Hash.ToLower()

$report = [ordered]@{
    schema = 1
    tool = 'scripts/conformance-report.ps1'
    generated_at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:sszzz')
    commit = $commit
    commit_full = $commitFull
    conformance = [ordered]@{
        command = 'cargo test -p lanc --test conformance -- --nocapture'
        status = $conformance.Status
        exit_code = $conformance.ExitCode
        tests_passed = $conformance.Passed
        tests_failed = $conformance.Failed
        tests_ignored = $conformance.Ignored
        duration_seconds = $conformance.DurationSeconds
        positive_cases = $positive
        negative_cases = $negative
        total_cases = $totalCases
        min_cases_200_met = ($totalCases -ge 200)
        target_machine_runs = $targetRuns
        h2_stdout_diff_cases = $stdoutDiff
        h2_diff_exit_cases = $diffExit
        h2_generated_diff_cases = $genDiff
        h2_random_seed_diff_cases = $randDiff
        h2_diff_opt_levels = $optLevels
        target_machine_scope = 'QEMU: aarch64-unknown-none + riscv64-unknown-none-elf + riscv32-unknown-none-elf x -O0/-O1/-O2/-O3/-Os (15 runs); not real hardware'
        source_sha256 = $conformanceHash
    }
    conformance_groups = [ordered]@{
        taxonomy = 'docs/l9.5/conformance-groups.json'
        matching = $groupSpec.matching
        total = $groupTotal
        expected_total = $totalCases
        categories = $groupMin
        min_total_met = $groupMinMet
        ok = $groupsOk
    }
    linux_elf_repro = $linuxElf
    miscompile_probes = [ordered]@{
        command = 'cargo test -p lanc --test miscompile_probes'
        status = $probes.Status
        exit_code = $probes.ExitCode
        tests_passed = $probes.Passed
        tests_failed = $probes.Failed
        tests_ignored = $probes.Ignored
        duration_seconds = $probes.DurationSeconds
        regression_archive_cases = $regressionCases
        source_sha256 = $probesHash
    }
    grammar_contract = [ordered]@{
        command = 'cargo test -p l-frontend --test grammar_contract -- --nocapture'
        status = $grammar.Status
        exit_code = $grammar.ExitCode
        tests_passed = $grammar.Passed
        tests_failed = $grammar.Failed
        tests_ignored = $grammar.Ignored
        duration_seconds = $grammar.DurationSeconds
        rules = $grammarRules
        decisions = $grammarDecisions
        precedence_levels = $grammarLevels
        samples = $grammarSamples
        samples_accept = $grammarAccept
        samples_reject = $grammarReject
        source_sha256 = $grammarHash
    }
    wall_seconds = [math]::Round(((Get-Date) - $totalStart).TotalSeconds, 2)
    script_sha256 = $scriptHash
}

$outFull = if ([IO.Path]::IsPathRooted($Output)) { $Output } else { Join-Path $repo $Output }
$outDir = Split-Path -Parent $outFull
if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Force -Path $outDir | Out-Null }
$json = ($report | ConvertTo-Json -Depth 5) -replace "`r`n", "`n"
[IO.File]::WriteAllText($outFull, $json + "`n", (New-Object Text.UTF8Encoding($false)))
Write-Output "conformance report -> $outFull"
Write-Output ("conformance: status={0} passed={1} failed={2} duration={3}s positive={4} negative={5} target_runs={6} stdout_diff={7} diff_exit={8} generated_diff={9} opt_levels={10}" -f $conformance.Status, $conformance.Passed, $conformance.Failed, $conformance.DurationSeconds, $positive, $negative, $targetRuns, $stdoutDiff, $diffExit, $genDiff, $optLevels)
Write-Output ("conformance_groups: total={0} expected={1} min_total_met={2} {3}" -f $groupTotal, $totalCases, $groupMinMet, $groupLine)
Write-Output ("linux_elf_repro: present={0} equal={1} smoke_ok={2} hash={3}" -f $linuxElf.present, $(if ($linuxElf.present) { $linuxElf.equal } else { 'n/a' }), $(if ($linuxElf.present) { $linuxElf.smoke_ok } else { 'n/a' }), $(if ($linuxElf.present) { $linuxElf.hash_sha256 } else { 'n/a' }))
Write-Output ("miscompile_probes: status={0} passed={1} failed={2} duration={3}s regression_cases={4}" -f $probes.Status, $probes.Passed, $probes.Failed, $probes.DurationSeconds, $regressionCases)
Write-Output ("grammar_contract: status={0} passed={1} failed={2} duration={3}s rules={4} decisions={5} precedence_levels={6} samples={7} accept={8} reject={9}" -f $grammar.Status, $grammar.Passed, $grammar.Failed, $grammar.DurationSeconds, $grammarRules, $grammarDecisions, $grammarLevels, $grammarSamples, $grammarAccept, $grammarReject)
if ($conformance.ExitCode -ne 0 -or $probes.ExitCode -ne 0 -or $grammar.ExitCode -ne 0 -or (-not $groupsOk) -or (-not $linuxElfOk)) {
    Write-Output 'FAILED: 测试未全绿、系统分组不完整或 Linux/ELF 证据未过；报告已如实写入 ok=false。'
    exit 1
}
