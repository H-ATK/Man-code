# evidence-counts.ps1 — B2-R1（GAP-25 余项 / R21 独立评审建议）：证据里的**逐二进制测试计数**自动核对
#
# 背景（R21 独立评审 P2）：证据/台账/HANDOFF/manifest 里的逐二进制计数是人工摘录 → R13–R20 出现系统性写错
# （replace_drop 3→2、hashmap 3→4 等）；评审建议「用 `cargo test -- --list` 生成计数，并加检查让证据声明与实测
# 一致；否则别引用逐二进制计数」。
#
# 用法：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\evidence-counts.ps1 -Update
#       # 跑遍所有测试二进制的 --list，写 docs\l9.5\evidence-counts.json（快照），并核对当前声明
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\evidence-counts.ps1 -CheckOnly
#       # 不跑 cargo：用快照核对「当前声明」（CI/check.ps1 用；快照过期 → 总数不符会报错）
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\evidence-counts.ps1 -CheckOnly -Files docs\l9.5\gap-xxx.md,docs\l9.5\yyy.md
#
# 检查范围（如实）：
# - 总数：快照 `totals.passed` 必须等于 `status\manifest.json` 的 `tests`（当前测试总数真源）；
# - 逐二进制：`docs\l9.5\mainline-40-rounds-2026-12-20-b2.md` 的**最后一行**（当前轮）+ `-Files` 指定的证据文件；
#   历史行/历史证据不检（逐二进制计数是**当轮快照**，后续测试增删会变；总数以门为准）；
# - 声明格式：`` `bin` N ``（N=该二进制测试总数）或 `` `bin` N/M ignored ``（N=passed、M=ignored；N+M=总数）；
#   未在快照里的 bin 名不当作声明（例如 `input_flow` 之类普通文本）；不匹配 → 列出并 exit 1。
#
# 规则：每轮改测试后跑 `-Update` 重生成快照；证据里只对**当前轮**引用逐二进制计数，历史描述用「当时」。
param(
    [switch]$Update,
    [switch]$CheckOnly,
    [string]$Snapshot = 'docs/l9.5/evidence-counts.json',
    [string[]]$Files = @()
)
$ErrorActionPreference = 'Continue'
if ($Files.Count -gt 0) { $Files = @($Files | ForEach-Object { $_ -split ',' } | Where-Object { $_ }) }
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo
$snapPath = if ([IO.Path]::IsPathRooted($Snapshot)) { $Snapshot } else { Join-Path $repo $Snapshot }

function Count-List([string]$pkg, [string[]]$targetArgs) {
    # 跑 `cargo test -p pkg <target> -- --list`；返回 (tests, ok)。用临时文件收输出，避免管道影响 $LASTEXITCODE。
    $args2 = @('test', '-p', $pkg) + $targetArgs + @('--', '--list')
    $tmp = [IO.Path]::GetTempFileName()
    try {
        & cargo @args2 *> $tmp
        $code = $LASTEXITCODE
        if ($code -ne 0) { return @{ tests = 0; ok = $false } }
        $out = Get-Content -Raw -Encoding UTF8 $tmp
        $n = ([regex]::Matches($out, '(?m)^[^\r\n]+: test\s*$')).Count
        return @{ tests = $n; ok = $true }
    } finally {
        Remove-Item -Force $tmp -ErrorAction SilentlyContinue
    }
}

function Count-IgnoredAttrsInDir([string]$dir) {
    $n = 0
    if (Test-Path $dir) {
        foreach ($f in (Get-ChildItem $dir -Recurse -Filter '*.rs' -ErrorAction SilentlyContinue)) {
            $t = Get-Content -Raw -Encoding UTF8 $f.FullName
            $n += ([regex]::Matches($t, '(?m)^\s*#\[ignore')).Count
        }
    }
    return $n
}

function Count-IgnoredAttrs([string]$path) {
    if (-not (Test-Path $path)) { return 0 }
    $t = Get-Content -Raw -Encoding UTF8 $path
    return ([regex]::Matches($t, '(?m)^\s*#\[ignore')).Count
}

function Get-ActualBins {
    # 用 `cargo metadata` 发现**所有** test/lib/bin 目标（避免漏掉 bin:lanc 等；R21 评审：计数必须从实测来）。
    $bins = [ordered]@{}
    $md = & cargo metadata --no-deps --format-version 1 2>$null | Out-String | ConvertFrom-Json
    foreach ($pkg in $md.packages) {
        $srcDir = Join-Path (Split-Path -Parent $pkg.manifest_path) 'src'
        foreach ($tg in $pkg.targets) {
            $kinds = @($tg.kind)
            $name = [string]$tg.name
            if ($kinds -contains 'test') {
                $r = Count-List $pkg.name @('--test', $name)
                if ($r.ok) {
                    $ign = Count-IgnoredAttrs ([string]$tg.src_path)
                    # 键 = pkg/name（不同 crate 可能同名测试二进制，如 manc/lanc 的 cli；裸名别名见 Check-Claims）
                    $bins["$($pkg.name)/$name"] = [ordered]@{ package = $pkg.name; kind = 'test'; tests = $r.tests; ignored = $ign }
                }
            } elseif ($kinds -contains 'lib') {
                $r = Count-List $pkg.name @('--lib')
                if ($r.ok -and $r.tests -gt 0) {
                    $bins["$($pkg.name)/lib:$($pkg.name)"] = [ordered]@{ package = $pkg.name; kind = 'lib'; tests = $r.tests; ignored = (Count-IgnoredAttrsInDir $srcDir) }
                }
            } elseif ($kinds -contains 'bin') {
                $r = Count-List $pkg.name @('--bin', $name)
                if ($r.ok) {
                    $ign = Count-IgnoredAttrsInDir $srcDir
                    $bins["bin:$name"] = [ordered]@{ package = $pkg.name; kind = 'bin'; tests = $r.tests; ignored = $ign }
                }
            }
        }
    }
    return $bins
}

function Read-Snapshot {
    if (-not (Test-Path $snapPath)) { throw "缺快照 $snapPath：先跑 scripts\evidence-counts.ps1 -Update" }
    $j = Get-Content -Raw -Encoding UTF8 $snapPath | ConvertFrom-Json
    $bins = [ordered]@{}
    foreach ($p in $j.bins.PSObject.Properties) {
        $bins[$p.Name] = [ordered]@{ tests = [int]$p.Value.tests; ignored = [int]$p.Value.ignored }
    }
    return @{ raw = $j; bins = $bins }
}

function Get-ClaimText([string]$rel, [bool]$lastRoundRowOnly) {
    $p = Join-Path $repo $rel
    if (-not (Test-Path $p)) { return $null }
    $t = Get-Content -Raw -Encoding UTF8 $p
    if ($lastRoundRowOnly) {
        # 取最后一个 `| B2-R...` 开头的表格行（当前轮）；没有则返回 $null。
        $rows = @($t -split "`n" | Where-Object { $_ -match '^\|\s*B2-R\d+' })
        if ($rows.Count -eq 0) { return $null }
        return $rows[$rows.Count - 1]
    }
    return $t
}

function Check-Claims($bins, $manifest) {
    $bad = @()
    $checked = 0
    # 1) 总数：manifest.tests 必须等于快照 totals.passed
    $actualPassed = 0
    $actualTests = 0
    $actualIgnored = 0
    foreach ($k in $bins.Keys) {
        $actualTests += $bins[$k].tests
        $actualIgnored += $bins[$k].ignored
    }
    $actualPassed = $actualTests - $actualIgnored
    $mt = $null
    if (Test-Path (Join-Path $repo 'status\manifest.json')) {
        $m = Get-Content -Raw -Encoding UTF8 (Join-Path $repo 'status\manifest.json') | ConvertFrom-Json
        if ($null -ne $m.tests) { $mt = [int]$m.tests }
    }
    # 门的 passed = (tests - ignored) + 2：check.ps1 在 `cargo test --quiet` 之外**显式**再跑 2 个 ignored 测试
    # （QEMU boot smoke `checks::global_address_is_valid_at_runtime` + `fuzz_h1_structural_smoke`；二者在 cargo test
    # 里记 ignored，显式跑时记 passed）。故 gate 总数 = 非 ignored 数 + 2（1653 + 2 = 1655；ignored 6）。
    $explicitRuns = 2
    $gatePassed = $actualPassed + $explicitRuns
    if ($null -ne $mt) {
        $checked++
        if ($mt -ne $gatePassed) {
            $bad += "manifest.tests=$mt ≠ 预期门 passed=$gatePassed（快照 tests=$actualTests ignored=$actualIgnored → cargo passed=$actualPassed + $explicitRuns 显式 ignored 重跑；快照过期？跑 -Update）"
        }
    }
    # 2) 逐二进制声明
    $targets = @()
    $targets += @{ rel = 'docs\l9.5\mainline-40-rounds-2026-12-20-b2.md'; last = $true }
    foreach ($f in $Files) { $targets += @{ rel = $f; last = $false } }
    # 别名解析：lanc 的测试二进制用裸名；非 lanc 的裸名仅在不与其他包冲突时可用；也接受完整键 pkg/name。
    $alias = @{}
    $bareCount = @{}
    foreach ($k in $bins.Keys) {
        $b = $k
        if ($b -match '^([^/]+)/(.+)$') { $b = $Matches[2] }
        if ($b -match '^(lib|bin):') { continue }
        if (-not $bareCount.ContainsKey($b)) { $bareCount[$b] = 0 }
        $bareCount[$b] = $bareCount[$b] + 1
    }
    foreach ($k in $bins.Keys) {
        $alias[$k] = $k
        if ($k -match '^([^/]+)/(.+)$') {
            $pkgName = $Matches[1]; $b = $Matches[2]
            if ($b -match '^lib:(.+)$') { $alias["lib:$($Matches[1])"] = $k }
            elseif ($b -match '^bin:(.+)$') { $alias["bin:$($Matches[1])"] = $k }
            elseif ($pkgName -eq 'lanc') { $alias[$b] = $k }
            elseif ($bareCount[$b] -eq 1) { $alias[$b] = $k }
        }
    }
    $pat = '`([A-Za-z0-9_:./-]+)`\s+(\d+)(?:\s*/\s*(\d+)\s+ignored)?'
    foreach ($tg in $targets) {
        $txt = Get-ClaimText $tg.rel $tg.last
        if ($null -eq $txt) { continue }
        foreach ($m in [regex]::Matches($txt, $pat)) {
            $name = $m.Groups[1].Value
            if (-not $alias.ContainsKey($name)) { continue }
            $a = $bins[$alias[$name]]
            $n = [int]$m.Groups[2].Value
            $ig = if ($m.Groups[3].Success) { [int]$m.Groups[3].Value } else { $null }
            $checked++
            if ($null -ne $ig) {
                $expPassed = $a.tests - $a.ignored
                if ($n -ne $expPassed -or $ig -ne $a.ignored) {
                    $bad += "$($tg.rel): ``$name`` $n/$ig ignored ≠ 实际 $expPassed/$($a.ignored) ignored（tests=$($a.tests)）"
                }
            } else {
                $expPassed = $a.tests - $a.ignored
                if ($n -ne $a.tests -and $n -ne $expPassed) {
                    $bad += "$($tg.rel): ``$name`` $n ≠ 实际 tests=$($a.tests)（passed=$expPassed ignored=$($a.ignored)）"
                }
            }
        }
    }
    return @{ bad = $bad; checked = $checked; actualTests = $actualTests; actualIgnored = $actualIgnored; actualPassed = $actualPassed }
}

$doUpdate = $Update -or (-not $CheckOnly)
$bins = $null
if ($doUpdate) {
    Write-Host '== evidence-counts: 采集实际测试计数（cargo test -- --list；几十个测试二进制，约 1 分钟）=='
    $bins = Get-ActualBins
    $tests = 0; $ign = 0
    foreach ($k in $bins.Keys) { $tests += $bins[$k].tests; $ign += $bins[$k].ignored }
    $head = ''
    try { $head = (& git rev-parse HEAD 2>$null | Out-String).Trim() } catch { }
    $doc = [ordered]@{
        schema       = 'man-evidence-counts/v1'
        generated_at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK')
        commit       = $head
        method       = 'cargo test -p <pkg> --test <bin> -- --list (tests); #[ignore] lines in source (ignored)'
        totals       = [ordered]@{ tests = $tests; ignored = $ign; cargo_passed = ($tests - $ign); gate_expected = ($tests - $ign + 2); explicit_ignored_reruns = 2 }
        bins         = $bins
        note         = '逐二进制计数快照：证据/台账中的当前轮逐二进制计数必须与 bins 一致；历史轮计数是当时快照不检；总数以 manifest.tests 为准（= cargo tests - ignored + 2 显式 ignored 重跑：checks::global_address_is_valid_at_runtime + fuzz_h1_structural_smoke）；每轮改测试后跑 -Update。'
    }
    $outDir = Split-Path -Parent $snapPath
    if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Force -Path $outDir | Out-Null }
    $json = ($doc | ConvertTo-Json -Depth 6) -replace "`r`n", "`n"
    [IO.File]::WriteAllText($snapPath, $json + "`n", (New-Object Text.UTF8Encoding($false)))
    Write-Host ("快照已写：{0}（bins={1} tests={2} ignored={3} passed={4}）" -f $snapPath, $bins.Count, $tests, $ign, ($tests - $ign))
} else {
    $s = Read-Snapshot
    $bins = $s.bins
}
$res = Check-Claims $bins $null
Write-Host ("evidence-counts: bins={0} 实际 tests={1} ignored={2} cargo-passed={3} 门预期={4}（+2 显式 ignored 重跑）；已核对声明 {5} 处" -f $bins.Count, $res.actualTests, $res.actualIgnored, $res.actualPassed, ($res.actualPassed + 2), $res.checked)
if ($res.bad.Count -gt 0) {
    Write-Host ("FAILED：{0} 处声明与实测不符：" -f $res.bad.Count) -ForegroundColor Red
    foreach ($b in $res.bad) { Write-Host ("  - " + $b) -ForegroundColor Red }
    exit 1
}
Write-Host 'EVIDENCE COUNTS OK'
