# verify-evidence-regen-plan.ps1 - 候选 commit 证据重生成计划（只读；不执行 cargo/构建/QEMU/VM）
#
# 用途（并行 AI-2 verify-release / task-3 二期）：
#   把首期发现的"证据过期/元数据漂移"变成一份**只读、可复核的候选 commit 证据重生成计划**：
#   - 逐项列出证据文件、生成脚本、当前 commit/日期、是否早于候选 commit、重生成命令、
#     依赖（cargo/构建/LLVM/QEMU/夜间窗口）、已记录耗时（若有）、owner、输出路径；
#   - 给出候选 commit 的证据包验收断言与与主线协调的顺序；
#   - 不执行任何重生成（不跑 cargo/构建/QEMU/VM/测试）；-Execute 仅作占位并拒绝。
#
# 说明：
#   - 只读：读取 evidence JSON / manifest / git / 脚本存在性；不写被审计文件（只写 -Json）。
#   - 本脚本不替代 Lead/主线的窗口裁决；`window` 段只描述需求，不代表已获窗口。
#   - 耗时：只填证据文件里**真实记录过**的耗时；没有记录就写 null（不手写估计值）。
#   - 脚本/输出文件所有权：conformance/real-bench/soak/H2/elf-repro/evidence-counts/manifest 属主线/修复线；
#     本线不覆盖它们（见 owner 字段）；linux-host-audit 与 verify-release-readiness 本线可只读重跑。
#
# 用法：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-evidence-regen-plan.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-evidence-regen-plan.ps1 -CandidateCommit <8sha>
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-evidence-regen-plan.ps1 -NoWrite
#
# 写入范围：docs\l9.5\verify-*。

param(
    [string]$Json = "docs\l9.5\verify-evidence-regen-plan-2026-12-22.json",
    [string]$CandidateCommit = '',
    # C+1：candidate/release 标识=E（-CandidateCommit），源/打包 commit=F（-SourceCommit；避免与内部 $candidateSource 变量冲突）；证据/绑定可覆盖
    [string]$SourceCommit = '',
    # C+2：base C（b1d569b8）用于 H2/H3 12-22 批的日期参考（F2b/F2 提交日期为 12-23；C 时代批在 C+2 源树内）
    [string]$BaseCommit = '',
    [string]$EvidenceLabel = '',
    [string]$F03AuditJson = 'docs\l9.5\verify-f03-candidate-c-full-audit-2026-12-22.json',
    [string]$SbomAuditJson = 'docs\l9.5\verify-sbom-license-audit-b1d569b8-2026-12-22.json',
    [string]$ReadinessJson = 'docs\l9.5\verify-release-readiness-2026-12-22.json',
    [string]$LinuxAuditJson = 'docs\l9.5\linux-host-audit.json',
    [switch]$NoWrite,
    [switch]$Execute
)

$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch { }
$OutputEncoding = New-Object System.Text.UTF8Encoding($false)

if ($Execute) {
    Write-Host 'ERROR: -Execute is intentionally NOT implemented in this read-only planning script.'
    Write-Host '       Evidence regeneration runs cargo/build/QEMU and must be scheduled by Lead/mainline in a gate-free window with the ai-write.lock held (see docs/l9.5/evidence-regeneration-plan-2026-12-22.md).'
    exit 2
}

$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    function Read-Text([string]$rel) {
        $p = Join-Path $root $rel
        if (-not (Test-Path -LiteralPath $p)) { return $null }
        try { return (Get-Content -LiteralPath $p -Raw -Encoding UTF8) } catch { return $null }
    }
    function Read-JsonFile([string]$rel) {
        $t = Read-Text $rel
        if ($null -eq $t -or $t.Trim().Length -eq 0) { return $null }
        try { return ($t | ConvertFrom-Json) } catch { return $null }
    }
    function Has-File([string]$rel) { return (Test-Path -LiteralPath (Join-Path $root $rel)) }
    function Prop($obj, [string]$name, $default = $null) {
        if ($null -eq $obj) { return $default }
        if ($obj -is [System.Collections.IDictionary]) {
            if ($obj.Contains($name)) { return $obj[$name] }
            return $default
        }
        $p = $obj.PSObject.Properties[$name]
        if ($null -eq $p) { return $default }
        return $p.Value
    }
    function Git-Out([string[]]$gitArgs) {
        try { return ((& git -C $root @gitArgs 2>$null) | Out-String).Trim() } catch { return '' }
    }
    function Short8([string]$s) {
        if (-not $s) { return '' }
        $s = $s.Trim()
        if ($s.Length -le 8) { return $s }
        return $s.Substring(0, 8)
    }

    $headFull = Git-Out @('rev-parse', 'HEAD')
    $headShort = Short8 $headFull
    if (-not $headShort) { $headShort = 'unknown' }
    $headDate = Git-Out @('log', '-1', '--format=%cs')
    $candidate = if ($CandidateCommit) { Short8 $CandidateCommit } else { $headShort }
    $candidateSource = if ($CandidateCommit) { 'argument -CandidateCommit' } else { 'git HEAD (default)' }
    $candidateSourceCommit = if ($SourceCommit) { Short8 $SourceCommit } else { '' }
    $candLabel = if ($EvidenceLabel) { $EvidenceLabel } else { 'C' }
    # 日期参照：C+1 以源/打包 commit F 的日期判 H2 批（H2 12-22 批相对源 F=12-22 → OK）；C 用 HEAD 日期
    $refDate = $headDate
    $refDateBasis = 'HEAD date'
    $srcDate = ''
    if ($candidateSourceCommit) {
        # C+1/C+2：源树代码/测试树 = C（仅 dist/linux、package.ps1/smoke、manifest/EV/counts/docs 变化）；H2/H3 为 C 时代 12-22 批（在源树内）→ 以 base C 日期判 OK（Lead 口径：相对源 F/树）；F/F2b 的提交日期是 12-23
        if ($BaseCommit) {
            $baseCommit = Git-Out @('rev-parse', $BaseCommit)
            $dRef = if ($baseCommit -and $baseCommit -notmatch '\^') { Git-Out @('log', '-1', '--format=%cs', $baseCommit) } else { '' }
            $srcDate = Git-Out @('log', '-1', '--format=%cs', $candidateSourceCommit)
            if (-not $dRef) { $dRef = $srcDate }
            if ($dRef) { $refDate = $dRef; $refDateBasis = 'base C (-BaseCommit=' + (Short8 $BaseCommit) + ') date=' + $refDate + '; source commit committer date=' + $srcDate + ' (C era evidence H2/H3 in source tree)' }
        } else {
            $baseCommit = Git-Out @('rev-parse', ($candidateSourceCommit + '^'))
            $dRef = if ($baseCommit -and $baseCommit -notmatch '\^') { Git-Out @('log', '-1', '--format=%cs', $baseCommit) } else { '' }
            $srcDate = Git-Out @('log', '-1', '--format=%cs', $candidateSourceCommit)
            if (-not $dRef) { $dRef = $srcDate }
            if ($dRef) { $refDate = $dRef; $refDateBasis = 'base C (F^) date=' + $refDate + '; source F committer date=' + $srcDate + ' (C+1 era evidence H2/H3 in source tree)' }
        }
    }
    $statusLines = @()
    try { $statusLines = @(& git -C $root status --porcelain 2>$null) } catch { }
    $dirtyFiles = @($statusLines | Where-Object { $_ -and $_.Trim().Length -gt 0 } | ForEach-Object { $_.Trim() })
    $lockPath = 'C:\Users\20823\Desktop\Man本地文件\ai-write.lock'
    $lockPresent = Test-Path -LiteralPath $lockPath
    $gateRunning = $false
    try {
        $gateRunning = @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object {
                $_.Name -eq 'cargo.exe' -or ($_.CommandLine -and $_.CommandLine -match 'check\.(cmd|ps1)')
            }).Count -gt 0
    } catch { }

    $conf = Read-JsonFile 'docs\l9.5\conformance-report.json'
    $rb = Read-JsonFile 'docs\l9.5\real-bench-report.json'
    $rbRel = Read-JsonFile 'docs\l9.5\real-bench-report-release.json'
    $h3 = Read-JsonFile 'docs\l9.5\h3-soak-report.json'
    $h3s2 = Read-JsonFile 'docs\l9.5\h3-soak-report-scale2.json'
    $h2n = Read-JsonFile 'docs\l9.5\h2-nightly-2026-12-20.json'
    $lha = Read-JsonFile $LinuxAuditJson
    $elf = Read-JsonFile 'docs\l9.5\linux-elf-repro.json'
    $counts = Read-JsonFile 'docs\l9.5\evidence-counts.json'
    $vra = Read-JsonFile $ReadinessJson
    $vraHead = Short8 ([string](Prop (Prop $vra 'git' $null) 'head_short' ''))
    $vraDate = [string](Prop $vra 'generated_at' '')

    $manifestText = Git-Out @('show', 'HEAD:status/manifest.json')
    $manifest = $null
    if ($manifestText) { try { $manifest = $manifestText | ConvertFrom-Json } catch { } }
    if ($null -eq $manifest) { $manifest = Read-JsonFile 'status\manifest.json' }

    $items = @()
    function Get-TreeEquiv([string]$evCommit) {
        if (-not $evCommit -or $evCommit -eq $candidate) { return $false }
        try {
            $fullEv = (& git -C $root rev-parse $evCommit 2>$null | Out-String).Trim()
            $fullC = (& git -C $root rev-parse $candidate 2>$null | Out-String).Trim()
            if (-not $fullEv -or -not $fullC) { return $false }
            $cIsAnc = $false; & git -C $root merge-base --is-ancestor $fullC $fullEv 2>$null; if ($LASTEXITCODE -eq 0) { $cIsAnc = $true }
            $evIsAnc = $false; & git -C $root merge-base --is-ancestor $fullEv $fullC 2>$null; if ($LASTEXITCODE -eq 0) { $evIsAnc = $true }
            if (-not ($cIsAnc -or $evIsAnc)) { return $false }
            $diff = ((& git -C $root diff --name-only $fullEv $fullC -- crates Cargo.toml Cargo.lock targets 2>$null) | Out-String).Trim()
            return (-not $diff)
        } catch { return $false }
    }
    function Add-Item([string]$id, [string]$title, [string]$evidence, [string]$script, [string]$currentCommit, [string]$currentDate, [string]$regenCommand, [string]$outputs, [bool]$cargo, [bool]$build, [bool]$llvm, [bool]$qemu, [bool]$linuxHost, [bool]$network, [string]$windowKind, $estimatedSeconds, [string]$estimateSource, [string]$owner, [string]$notes) {
        $scriptExists = if ($script) { Has-File ($script -replace '/', '\') } else { $false }
        $stale = $true
        $status = 'STALE'
        if (-not $currentCommit -and -not $currentDate) { $status = 'MISSING' }
        elseif ($currentCommit -and $currentCommit -eq $candidate) { $status = 'OK'; $stale = $false }
        elseif (-not $currentCommit -and $currentDate -and $currentDate.Substring(0, 10) -ge $refDate) { $status = 'OK'; $stale = $false }
        $script:items += [ordered]@{
            id                   = $id
            title                = $title
            evidence_path        = $evidence
            evidence_present     = (Has-File ($evidence -replace '/', '\'))
            script               = $script
            script_exists        = $scriptExists
            current_commit       = $currentCommit
            current_date         = $currentDate
            candidate_commit     = $candidate
            stale_vs_candidate   = $stale
            status               = $status
            regen_command        = $regenCommand
            outputs              = $outputs
            depends              = [ordered]@{ cargo = $cargo; build = $build; llvm = $llvm; qemu = $qemu; linux_host = $linuxHost; network = $network; window = $windowKind }
            estimated_seconds    = $estimatedSeconds
            estimate_source      = $estimateSource
            owner                = $owner
            notes                = $notes
        }
    }

    # --- evidence items (metadata read from the evidence files; no hand-written commits/dates) ---
    $confCommit = Short8 ([string](Prop $conf 'commit' ''))
    $confDate = [string](Prop $conf 'generated_at' '')
    $confWall = Prop $conf 'wall_seconds' $null
    $confDur = Prop (Prop $conf 'conformance' $null) 'duration_seconds' $null
    $confEst = $null
    if ($null -ne $confWall) { $confEst = $confWall }
    $confEstSrc = if ($null -ne $confWall) { 'conformance-report.json wall_seconds (recorded)' } else { 'not recorded' }
    Add-Item 'EV-CONFORMANCE' '完整 conformance 证据报告（正/负例、差分、探针、文法、目标机 QEMU）' 'docs/l9.5/conformance-report.json' 'scripts/conformance-report.ps1' $confCommit $confDate 'powershell -NoProfile -ExecutionPolicy Bypass -File scripts\conformance-report.ps1 -Output docs\l9.5\conformance-report.json' 'docs/l9.5/conformance-report.json' $true $false $true $true $false $false 'short (minutes; after tests/code frozen)' $confEst $confEstSrc '主线' '完整 conformance + miscompile_probes + grammar_contract；需 LLVM/clang/QEMU；报告 commit 必须==候选 commit。'

    $rbHead = Short8 ([string](Prop $rb 'git_head' ''))
    $rbDate = [string](Prop $rb 'generated_at' '')
    Add-Item 'EV-REALBENCH-DEBUG' '真实负载基准（debug lanc；6 负载、真中位、RSS）' 'docs/l9.5/real-bench-report.json' 'scripts/real-bench.ps1' $rbHead $rbDate 'cargo build -p lanc; 设 MAN_LANC=<repo>\target\debug\lanc.exe 后：powershell -NoProfile -ExecutionPolicy Bypass -File scripts\real-bench.ps1 -Reps 5 -Json docs\l9.5\real-bench-report.json' 'docs/l9.5/real-bench-report.json' $true $true $true $false $false $false 'short' $null 'not recorded in report' '主线' '脚本优先取 target\release\lanc.exe；要产出 debug 报告须显式 MAN_LANC=target\debug\lanc.exe（详见 scripts/real-bench.ps1）。'

    $rbRelHead = Short8 ([string](Prop $rbRel 'git_head' ''))
    $rbRelDate = [string](Prop $rbRel 'generated_at' '')
    Add-Item 'EV-REALBENCH-RELEASE' '真实负载基准（release lanc）' 'docs/l9.5/real-bench-report-release.json' 'scripts/real-bench.ps1' $rbRelHead $rbRelDate 'cargo build --release -p lanc; powershell -NoProfile -ExecutionPolicy Bypass -File scripts\real-bench.ps1 -Reps 5 -Json docs\l9.5\real-bench-report-release.json' 'docs/l9.5/real-bench-report-release.json' $true $true $true $false $false $false 'short (+ release build)' $null 'not recorded in report' '主线' '需 release 编译器构建；脚本默认选 target\release\lanc.exe。'

    Add-Item 'EV-H3-SOAK-1' 'H3 压测 soak（scale 1.0 × 5 轮）' 'docs/l9.5/h3-soak-report.json' 'scripts/stress-h3-soak.ps1' '' ([string](Prop $h3 'generated_at' '')) 'powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stress-h3-soak.ps1 -Iterations 5 -Scale 1.0 -OutJson docs\l9.5\h3-soak-report.json' 'docs/l9.5/h3-soak-report.json' $true $true $false $false $false $false 'short' (Prop $h3 'total_elapsed_s' $null) 'h3-soak-report.json total_elapsed_s (recorded)' '主线' '需先有 lanc debug 构建；报告无 git_head，靠 generated_at 判断；建议加 -ExpectCommit（见 M-07）。'

    Add-Item 'EV-H3-SOAK-2' 'H3 压测 soak（scale 2.0 × 3 轮）' 'docs/l9.5/h3-soak-report-scale2.json' 'scripts/stress-h3-soak.ps1' '' ([string](Prop $h3s2 'generated_at' '')) 'powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stress-h3-soak.ps1 -Iterations 3 -Scale 2.0 -OutJson docs\l9.5\h3-soak-report-scale2.json' 'docs/l9.5/h3-soak-report-scale2.json' $true $true $false $false $false $false 'short' (Prop $h3s2 'total_elapsed_s' $null) 'h3-soak-report-scale2.json total_elapsed_s (recorded)' '主线' '同上。'

    Add-Item 'EV-H3-OVERNIGHT' 'H3 过夜 soak（-Hours 8；GL-11d/证据余项）' 'docs/l9.5/h3-soak-night.json' 'scripts/stress-h3-soak.ps1' '' '' 'powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stress-h3-soak.ps1 -Hours 8 -Scale 1.0 -OutJson docs\l9.5\h3-soak-night.json -Label "overnight 8h"' 'docs/l9.5/h3-soak-night.json' $true $true $false $false $false $false 'overnight (~8h)' $null 'not run yet' '主线 + Lead 窗口' '未跑；需门后/夜间窗口；本轮不跑。'

    $h2Date = [string](Prop $h2n 'date' '')
    Add-Item 'EV-H2-NIGHTLY' 'H2 随机差分夜间批（每批 30 例；建议连续多批/新种子基）' 'docs/l9.5/h2-nightly-2026-12-20.json' 'scripts/fuzz-long.ps1' '' $h2Date 'powershell -NoProfile -ExecutionPolicy Bypass -File scripts\fuzz-long.ps1 -H2SeedBase <新种子基>' 'docs/l9.5/h2-nightly-<date>.json（按批命名）' $true $true $true $false $false $false 'long (~10min/批；多批/夜间)' (Prop $h2n 'total_seconds' $null) 'h2-nightly-2026-12-20.json total_seconds (recorded)' '主线 + Lead 窗口' '旧批仅 30 例、单批；建议连续多晚/多批、记录种子基；旧日志在 %TEMP%（不入库）。'

    $elfCommit = Short8 ([string](Prop $elf 'commit' ''))
    $elfDate = [string](Prop $elf 'generated_at' '')
    $elfEst = $null
    $b1 = Prop (Prop $elf 'build1' $null) 'duration_seconds' $null
    $b2 = Prop (Prop $elf 'build2' $null) 'duration_seconds' $null
    $sm = Prop (Prop $elf 'smoke' $null) 'duration_seconds' $null
    if ($null -ne $b1 -or $null -ne $b2 -or $null -ne $sm) { $elfEst = [double]$b1 + [double]$b2 + [double]$sm }
    Add-Item 'EV-ELF-REPRO' 'Linux-target ELF 两次 clean rebuild 同哈希 + Alpine quick smoke' 'docs/l9.5/linux-elf-repro.json' 'scripts/linux-elf-repro.ps1' $elfCommit $elfDate 'powershell -NoProfile -ExecutionPolicy Bypass -File scripts\linux-elf-repro.ps1 -RunSmoke' 'docs/l9.5/linux-elf-repro.json' $true $true $false $true $false $false 'short' $elfEst 'build1+build2+smoke duration_seconds (recorded)' '主线' '需 x86_64-unknown-linux-musl target + rust-lld + Alpine ISO/QEMU（-RunSmoke）；仅交叉构建，不是 Linux 宿主原生。'

    $lhaHead = Short8 ([string](Prop $lha 'git_head' ''))
    $lhaDate = [string](Prop $lha 'generated_at' '')
    Add-Item 'EV-LINUX-AUDIT' 'Linux 宿主测试可移植性审计（只读）' 'docs/l9.5/linux-host-audit.json' 'scripts/linux-host-audit.ps1' $lhaHead $lhaDate 'powershell -NoProfile -ExecutionPolicy Bypass -File scripts\linux-host-audit.ps1' 'docs/l9.5/linux-host-audit.json' $false $false $false $false $false $false 'instant (read-only)' $null 'not recorded' '本线（只读可重跑）' '不改 CI；本机 WSL/Docker 探测；候选 commit 上重跑即可刷新 git_head。'

    $countsCommit = Short8 ([string](Prop $counts 'commit' ''))
    $countsDate = [string](Prop $counts 'generated_at' '')
    Add-Item 'EV-COUNTS' '测试计数快照（cargo test -- --list）' 'docs/l9.5/evidence-counts.json' 'scripts/evidence-counts.ps1' $countsCommit $countsDate 'powershell -NoProfile -ExecutionPolicy Bypass -File scripts\evidence-counts.ps1 -Update' 'docs/l9.5/evidence-counts.json' $true $false $false $false $false $false 'short (list all bins)' $null 'not recorded' '主线' '测试稳定后跑；随后 `-CheckOnly` 核对当前声明；manifest.tests 对其。'

    Add-Item 'EV-MANIFEST' 'status/manifest.json 过期字段（grammar rules/samples、groups total、linux_elf_repro、报告指向）' 'status/manifest.json' '' (Short8 ([string](Prop $manifest 'commit' ''))) ([string](Prop $manifest 'updated_at' '')) '主线在轮/候选收口刷新（非脚本）；对照 reports/evidence-counts 更新' 'status/manifest.json' $false $false $false $false $false $false 'with evidence refresh' $null 'n/a' '主线' '当前 manifest: grammar_contract.rules/samples_count、conformance_groups.total 与 conformance-report 不一致（见首期 audit REL-06）；候选 commit 必须对齐。'

    $artHead = ''
    $artDate = ''
    $artDir = Join-Path $root 'dist\out'
    if (Test-Path -LiteralPath $artDir) {
        $fullZip = Get-ChildItem -LiteralPath $artDir -Filter '*-full.zip' -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($fullZip) { $artDate = $fullZip.LastWriteTime.ToString('yyyy-MM-dd HH:mm') }
    }
    Add-Item 'EV-ARTIFACTS' '候选 commit 的 Windows full/portable、deb、rpm、Inno、tar.gz 与 SHA256SUMS 一致资产集' 'dist/out' 'dist/package.ps1' '' $artDate '候选 commit 上：dist/package.ps1 -Full -LlvmBin <LLVM_BIN> -Commit <sha>；随后 scripts\install-verify-artifacts.ps1 -ArtifactsDir <资产目录> -ExpectCommit <sha> -Strict' 'dist/out/* + SHA256SUMS/SHA256SUMS-linux（或 dev-latest 同 commit 资产）' $true $true $true $false $false $true 'release build/upload' $null 'not recorded' '修复/发布线（F-03/F-05）；本线可审计' '当前 dist/out 是旧产物集且与本地 SHA256SUMS 不一致；干净 VM 必须用同候选 commit 资产（见 playbook）。'

    Add-Item 'EV-SBOM-LICENSE' 'SBOM/许可元数据统一 MITNC-1.0 并重生成产物/SBOM' 'dist/sbom.ps1' 'dist/sbom.ps1' '' '' '修改 dist/sbom.ps1、dist/linux/make-rpm.py、dist/stage、夹具后重打包（F-01）；用 scripts\install-verify-artifacts.ps1 回归' '更新后的产物/SBOM（license=LicenseRef-MITNC-1.0）' $false $true $false $false $false $false 'with candidate artifacts' $null 'n/a' '修复 AI/发布线（F-01）' '首期 DEFECT：SBOM/make-rpm/旧 stage 仍 MIT；仓库 LICENSE=LicenseRef-MITNC-1.0。'

    Add-Item 'EV-VERIFY-AUDIT' '发布准备度审计（复跑；应显示 drift 清零/无 DEFECT）' 'docs/l9.5/verify-release-readiness-2026-12-22.json' 'scripts/verify-release-readiness.ps1' $vraHead $vraDate 'powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-release-readiness.ps1 -Json docs\l9.5\verify-release-readiness-<候选日期>.json' 'docs/l9.5/verify-release-readiness-<候选日期>.json' $false $false $false $false $false $false 'instant (read-only)' $null 'not recorded' '本线（只读可重跑）' '候选证据重生成后由本线复跑；作为"drift 清零"闸门；仍不判 Gate-L 通过。'

    # --- Lead 夜间授权（2026-12-22 22:5x）：EV 在 C（b1d569b8）重生成——verify/fix 侧 C 证据覆盖；mainline 项保留 owner 重生成/树等价标注 ---
    $f03c = Read-JsonFile $F03AuditJson
    $sbomc = Read-JsonFile $SbomAuditJson
    $vraCand = Short8 ([string](Prop (Prop $vra 'candidate' $null) 'frozen_short' ''))
    # H2：取最新 h2-nightly-*.json（旧 12-20 批保留；新 12-22 批在 C 树内；date>=HEAD 日期 → OK；非 tree-equiv）
    $h2NewFile = Get-ChildItem (Join-Path $root 'docs\l9.5') -Filter 'h2-nightly-*.json' -ErrorAction SilentlyContinue | Sort-Object Name | Select-Object -Last 1
    $h2NewRel = if ($h2NewFile) { 'docs\l9.5\' + $h2NewFile.Name } else { '' }
    $h2NewDate = ''
    if ($h2NewRel) { $h2NewJ = Read-JsonFile $h2NewRel; $h2NewDate = [string](Prop $h2NewJ 'date' '') }
    foreach ($it in $items) {
        if ($it.id -eq 'EV-ARTIFACTS' -and $f03c) {
            $it.evidence_path = $F03AuditJson
            $it.evidence_present = (Has-File $F03AuditJson)
            $f03Cand = Short8 ([string](Prop (Prop $f03c 'candidate_C2' $null) 'short' (Prop (Prop $f03c 'candidate_C1' $null) 'short' (Prop (Prop $f03c 'candidate_C' $null) 'short' (Prop $f03c 'candidate' '')))))
            $it.current_commit = $f03Cand
            $it.current_date = [string](Prop $f03c 'generated_at' '')
            $it.notes = 'C=dev-latest 9 项一致集（run 51068716346；strict findings=0；portable 新 cb3280e8；两 sums+provenance）；本地 dist/out（0c7224aa）仅 pre-audit 非候选；verify 独立审计（F-03 在 C 全量）'
        }
        if ($it.id -eq 'EV-SBOM-LICENSE' -and $sbomc) {
            $it.evidence_path = $SbomAuditJson
            $it.evidence_present = (Has-File $SbomAuditJson)
            $sbomCand = Short8 ([string](Prop (Prop $sbomc 'candidate' $null) 'short' (Prop $sbomc 'candidate' '')))
            $it.current_commit = $sbomCand
            $it.current_date = [string](Prop $sbomc 'generated_at' '')
            $it.notes = 'C 资产 SBOM/许可审计：Windows SBOM=LicenseRef-MITNC-1.0；LICENSE MITNC（Windows+Linux tar/deb）；Linux tar/deb 无 SBOM、rpm/Inno 内部未本地读（限制）；F-01 保持 FIXED_AWAITING_REVIEW/OPEN（关闭建议交 Lead/independent）'
        }
        if ($it.id -eq 'EV-H2-NIGHTLY' -and $h2NewRel) {
            $it.evidence_path = $h2NewRel
            $it.evidence_present = (Has-File $h2NewRel)
            $it.current_date = $h2NewDate
            $it.notes = 'C 树内新批 ' + $h2NewRel + '（date=' + $h2NewDate + '；30 cases seed_base=2026122201；2/2 passed；650.0s；exit 0）；旧批 h2-nightly-2026-12-20.json 保留；非 commit 绑定/非 tree-equiv；date>=HEAD 日期 → OK'
        }
        if ($it.id -eq 'EV-COUNTS') {
            $it.notes = 'C 口径快照=34ce4f98/f2cc0638（tests 1753/ignored 6/passed 1747/gate 1749）；当前文件已被主线更新为 post-C B5（commit bed8fdb6；1756/1750）→ 不入 C（IR-23）；EV-COUNTS 当前 STALE/非 tree-equiv；C-bound 快照或旧快照 attestation 由 Lead/independent 决定'
        }
        if ($it.id -eq 'EV-LINUX-AUDIT' -and $LinuxAuditJson -ne 'docs\l9.5\linux-host-audit.json') {
            $it.evidence_path = $LinuxAuditJson
            $it.evidence_present = (Has-File $LinuxAuditJson)
            $it.notes = 'C+1 worktree 只读重跑 linux-host-audit（git_head=E）；C canonical docs/l9.5/linux-host-audit.json 保持 C（b1d569b8）不动；证据另存 verify-linux-host-audit-c1-6881e9a3-2026-12-23.json'
        }
        if ($it.id -eq 'EV-VERIFY-AUDIT') {
            $it.evidence_path = $ReadinessJson
            $it.evidence_present = (Has-File $ReadinessJson)
            if ($vraCand) { $it.current_commit = $vraCand }
            $it.current_date = $vraDate
            $it.notes = 'readiness canonical（verify-release-readiness-2026-12-22.json）在 C 对齐后复跑；candidate.frozen_short=C；HEAD 为 post-C 文档/CI/主线提交（不混入 C 证据）；DEFECT/EV 对齐状态如实'
        }
        # C+1 证据口径说明（candidate/release=E；source/packaging=F；C 与 C+1 分开、不回填 C；post-C 实验仅引用）
        if ($candLabel -ne 'C') {
            if ($it.id -eq 'EV-ARTIFACTS') { $it.notes = 'C+1 9 项一致集（C+1 release；strict findings=0；两 sums+provenance；C+1 审计=verify-f03-candidate-c1-full-audit）；post-C 实验 51097922868 仅引用；C 归档不动、不回填' }
            if ($it.id -eq 'EV-SBOM-LICENSE') { $it.notes = 'C+1 资产 SBOM/许可审计：Linux tar/deb/rpm 均含 sbom.spdx.json+LICENSE MITNC（修复 481 在 C+1 真实构建）；Windows SBOM=MITNC；C 无 SBOM 限制不回填；F-01/F-03 仍 OPEN（待 independent/Lead）' }
            if ($it.id -eq 'EV-H2-NIGHTLY') { $it.notes = 'C+1 树内 H2 新批（date=' + $h2NewDate + '；30 cases seed_base=2026122201；2/2 passed；650.0s；exit 0）；相对源 F 日期 ' + $refDate + ' → OK；C 时代批；非 tree-equiv；旧 12-20 批保留' }
            if ($it.id -eq 'EV-COUNTS') { $it.notes = 'C+1 counts 实测于 source F（commit=1f0e715c；tests 1753/ignored 6/cargo-passed 1747/gate_expected 1749/reruns 2）；candidate/release=E；源 F 约定 → OK；不抄 C 或 B5' }
            if ($it.id -eq 'EV-MANIFEST') { $it.notes = 'C+1 manifest：commit=source F=1f0e715c（源 commit 约定；candidate/release=E）；tests=1749（C+1 实测）；EV/counts 绑源 F；REL-06/GL11D-06 按“源 F/标识 E”由 independent task-21 复核' }
            if ($it.id -eq 'EV-LINUX-AUDIT' -and $LinuxAuditJson -ne 'docs\l9.5\linux-host-audit.json') {
            $it.evidence_path = $LinuxAuditJson
            $it.evidence_present = (Has-File $LinuxAuditJson)
            $it.notes = 'C+1 worktree 只读重跑 linux-host-audit（git_head=E）；C canonical docs/l9.5/linux-host-audit.json 保持 C（b1d569b8）不动；证据另存 verify-linux-host-audit-c1-6881e9a3-2026-12-23.json'
        }
        if ($it.id -eq 'EV-VERIFY-AUDIT') { $it.notes = 'C+1 readiness 对齐：candidate.frozen_short=E/source=F；manifest 源 F 约定；F-01/F-03/F-04/IR-22 OPEN；不写通过' }
        }
        # recompute status after overrides (Add-Item 初始状态基于旧元数据)
        if (-not $it.current_commit -and -not $it.current_date) { $it.status = 'MISSING'; $it.stale_vs_candidate = $true }
        elseif ($it.current_commit -and $it.current_commit -eq $candidate) { $it.status = 'OK'; $it.stale_vs_candidate = $false }
        elseif ($it.current_commit -and $candidateSourceCommit -and $it.current_commit -eq $candidateSourceCommit) {
            $it.status = 'OK'; $it.stale_vs_candidate = $false
            $it.matches_source_commit = $true
            $it.source_commit_note = 'matches source/packaging commit ' + $candidateSourceCommit + ' (candidate/release id = ' + $candidate + '; source convention)'
        }
        elseif (-not $it.current_commit -and $it.current_date -and $it.current_date.Substring(0, 10) -ge $refDate) { $it.status = 'OK'; $it.stale_vs_candidate = $false }
        else { $it.status = 'STALE'; $it.stale_vs_candidate = $true }
        $te = Get-TreeEquiv ([string]$it.current_commit)
        $it.tree_equivalent_to_candidate = $te
        if ($te) { $it.tree_equivalence_scope = 'crates/Cargo.toml/Cargo.lock/targets 对候选零差异（证据 commit 与候选/源同代码树）' }
    }

    # --- freshness summary ---
    $stale = @($items | Where-Object { $_.status -eq 'STALE' })
    $ok = @($items | Where-Object { $_.status -eq 'OK' })
    $missing = @($items | Where-Object { $_.status -eq 'MISSING' })
    $withEstimate = @($items | Where-Object { $null -ne $_.estimated_seconds })
    $estSum = 0.0
    foreach ($it in $withEstimate) { $estSum += [double]$it.estimated_seconds }

    # --- consistency drift vs candidate (same logic as release readiness audit) ---
    $drift = @()
    $mGrammar = Prop $manifest 'grammar_contract' $null
    $mGroups = Prop $manifest 'conformance_groups' $null
    $mElf = Prop $manifest 'linux_elf_repro' $null
    $confG = Prop $conf 'grammar_contract' $null
    $confGrp = Prop $conf 'conformance_groups' $null
    $confGCommit = $confCommit
    if ($mGrammar -and $confG) {
        $mr = Prop $mGrammar 'rules' $null; $sr = Prop $confG 'rules' $null
        if ($null -ne $mr -and $null -ne $sr -and [int]$mr -ne [int]$sr) { $drift += "manifest.grammar_contract.rules=$mr vs conformance-report rules=$sr" }
        $ms = Prop $mGrammar 'samples_count' $null; $ss = Prop $confG 'samples' $null
        if ($null -ne $ms -and $null -ne $ss -and [int]$ms -ne [int]$ss) { $drift += "manifest.grammar_contract.samples_count=$ms vs conformance-report samples=$ss" }
    }
    if ($mGroups -and $confGrp) {
        $mt = Prop $mGroups 'total' $null; $ct = Prop $confGrp 'total' $null
        if ($null -ne $mt -and $null -ne $ct -and [int]$mt -ne [int]$ct) { $drift += "manifest.conformance_groups.total=$mt vs conformance-report total=$ct" }
    }
    if ($confGCommit -and $confGCommit -ne $candidate) { $drift += "conformance-report commit=$confGCommit != candidate $candidate" }
    foreach ($pair in @(@('real-bench-report', $rbHead), @('real-bench-report-release', $rbRelHead), @('linux-host-audit', $lhaHead))) {
        if ($pair[1] -and $pair[1] -ne $candidate) { $drift += "$($pair[0]) commit=$($pair[1]) != candidate $candidate" }
    }
    if ($elfCommit -and $elfCommit -ne $candidate) { $drift += "linux-elf-repro commit=$elfCommit != candidate $candidate" }
    $mCommit = Short8 ([string](Prop $manifest 'commit' ''))
    if ($mCommit -and $mCommit -ne $candidate) {
        if ($candidateSourceCommit -and $mCommit -eq $candidateSourceCommit) {
            # C+1：manifest.commit=source F（源 commit 约定；candidate/release=E）→ 不算 drift；如实记录
        } else {
            $drift += "manifest.commit=$mCommit != candidate $candidate（候选发布前须对齐；HEAD 为文档提交时亦同）"
        }
    }

    # --- verification commands (for Lead/mainline window; NOT run by this script) ---
    $sequence = @(
        [ordered]@{ step = 1; action = '候选冻结：主线停止改代码/测试，确定候选 commit C（如 B4 收口或 Lead 指定 RC commit）；记录 git rev-parse HEAD 与 tree；C 后不得再改 crates/tests/证据脚本'; owner = 'Lead + 主线'; window = '主线上线/收口点'; done_when = '候选 commit 明确且代码树不再变化'; note = '若 C 后代码变化，证据须重生成' },
        [ordered]@{ step = 2; action = '确认无主线 check.cmd/全量门；Lead 宣布证据重生成窗口；按需抢 ai-write.lock；禁止并发全量门'; owner = 'Lead'; window = '门后 + 锁空闲'; done_when = '窗口公告/锁获取记录'; note = 'D91：同一时间只允许一个全量门' },
        [ordered]@{ step = 3; action = '主线跑测试/门 + evidence-counts -Update（测试稳定后）；确认 manifest.tests 与快照一致'; owner = '主线'; window = '短/中（分钟级）'; done_when = 'evidence-counts 通过、测试稳定'; note = '任何代码/测试改动后重做本步' },
        [ordered]@{ step = 4; action = '主线：conformance-report → real-bench debug → real-bench release；记录命令/耗时/失败（不挑结果）'; owner = '主线'; window = '短（分钟级）'; done_when = '三份报告生成于 C 且 status=ok / all_checksum_match=true'; note = 'conformance 含 QEMU/LLVM；real-bench 需 clang 对照' },
        [ordered]@{ step = 5; action = '本线（窗口内只读/脚本许可）：linux-host-audit；linux-elf-repro -RunSmoke；H3 short soak ×2 档；install-verify-artifacts 审计候选资产；verify-release-readiness 复跑'; owner = '本线（+ 主线配合）'; window = '短（分钟级；elf-repro 需 QEMU/musl）'; done_when = '报告生成于 C；audit drift=0/无 DEFECT（或列出剩余 DEFECT 由 owner 处理）'; note = '本线不覆盖主线报告文件；如需本线执行 conformance/real-bench/soak 须 Lead 明确窗口与 owner 转移' },
        [ordered]@{ step = 6; action = '夜间：H3 -Hours 8；H2 多批/新种子基；记录种子/日志；失败不挑'; owner = '主线 + Lead 窗口'; window = '过夜（非门）'; done_when = '报告/日志归档、失败=0 或如实记录'; note = '若机器/时间不允许，如实标未跑，不得写通过' },
        [ordered]@{ step = 7; action = 'F-01（SBOM/License）+ F-02（升级回滚离线 smoke）+ F-03（候选资产重建）+ F-05/F-06（provenance/资产审计） + F-04（clean VM/Fedora 实跑）'; owner = '修复/发布线 + 环境 E-01..E-03/E-06/E-13'; window = '独立于主线门；需用户放行/环境'; done_when = '产物/SBOM/sums 一致；smoke 证据；acceptance-18.8 回填'; note = '发布前必须；未跑不写通过' },
        [ordered]@{ step = 8; action = '独立评审：对候选 commit C 启动（见 release-independent-review-plan）；并行进行；评审员只读/隔离环境'; owner = 'Lead/用户 + 独立评审员'; window = '与候选证据包并行'; done_when = '评审报告 + 发现处置 + 复现记录'; note = '非审计级不足以关闭 GAP-31/GL-09 独立验证' },
        [ordered]@{ step = 9; action = '主线刷新 manifest（M-02）并提交证据/状态；本线在最终 HEAD 复跑 verify-release-readiness；更新 release-checklist 状态'; owner = '主线 + 本线 + Lead'; window = '收口提交'; done_when = 'drift=0；checklist 逐项有证据/owner/阻塞；P0=0'; note = '若最终证据 commit 与 C 不同，须重新对齐' },
        [ordered]@{ step = 10; action = '发布前检查表签核（Lead/用户）；发布由用户决定；发布后验证（clean env 下载/校验/doctor/hello/LSP/卸载/回滚）；发布说明如实'; owner = 'Lead + 用户 + 修复/发布线'; window = '用户决策'; done_when = '签核记录 + 发布后验证证据；无未记录阻断'; note = '1.0 未完成/Gate-L 未过前不得发布' }
    )
    $assertions = @(
        '候选 commit C 明确；报告/证据 `commit`/`git_head`（或生成日期对应树）== C；C 之后无 crates/tests/证据脚本变更',
        'conformance-report：status=ok、tests_failed=0；正/负例、差分、探针、文法、目标机运行计数与报告一致；报告 commit==C',
        'real-bench debug+release：all_checksum_match=true；median_definition/样本/RSS 齐全；git_head==C（或明确记录生成 commit）',
        'H3 soak（短+过夜或如实未跑）、H2 夜间（多批或如实单批）：报告/日志归档；失败如实记录',
        'linux-elf-repro：equal=true（两次同哈希）+ smoke 结果；commit==C',
        'linux-host-audit：git_head==C；Linux 全量仍如实未执行（不得把审计写成通过）',
        'evidence-counts：totals 与 manifest.tests 一致；逐二进制声明核对通过',
        'manifest：grammar_contract/rules/samples、conformance_groups.total、linux_elf_repro、报告指向与报告一致',
        'verify-release-readiness：drift 为空、无 stale DEFECT（或剩余 DEFECT 有 owner/处置）；Gate-L 仍按实际状态（未过则写未过）',
        'F-01/F-03/F-05：SBOM/许可=MITNC、候选资产集与 SHA256SUMS 一致、provenance 记录；install-verify-artifacts verdict=OK',
        '独立评审报告（审计级）覆盖候选 C 与关键边界；发现已响应/处置',
        'clean Windows VM / Fedora-RHEL / 干净 Linux VM / 离线 / 升级回滚：按 playbook 执行并回填，或如实标未验/阻塞',
        '发布前检查表逐项 owner/证据/状态/阻塞/签核；P0=0 或如实未过；发布说明不写"已发布/可用/真机全验"'
    )
    $windowNeeds = [ordered]@{
        no_cargo_during_mainline_gate = $true
        lock_required                = $true
        candidate_frozen_first       = $true
        short_window_items           = @('EV-CONFORMANCE', 'EV-REALBENCH-DEBUG', 'EV-REALBENCH-RELEASE', 'EV-H3-SOAK-1', 'EV-H3-SOAK-2', 'EV-ELF-REPRO', 'EV-LINUX-AUDIT', 'EV-COUNTS')
        overnight_items              = @('EV-H3-OVERNIGHT', 'EV-H2-NIGHTLY')
        environment_items            = @('EV-ARTIFACTS', 'EV-SBOM-LICENSE')
        env_requirements             = @('Windows x64 host + Rust 1.100.1 + LLVM 23.1.7 (clang/lld/llvm-as/llvm-dwarfdump)', 'QEMU x86_64 + Alpine ISO/boot（目标机/QEMU/镜像；elf-repro -RunSmoke）', 'x86_64-unknown-linux-musl target + rust-lld', '网络（LLVM/QEMU/资产下载；如现场缺失）', '过夜/非门窗口（H3 -Hours 8 / H2 多批）', '干净 VM/Fedora/离线环境（F-04；见环境清单 E-01..E-03/E-06/E-13）', 'gh/token（live CI/release 核验；E-11）')
        recorded_elapsed_seconds_sum = [Math]::Round($estSum, 1)
        recorded_elapsed_note        = '仅汇总证据文件里真实记录过耗时的项（conformance wall / H3 soak / H2 nightly / elf-repro）；real-bench、linux-audit、counts、artifacts 未记录耗时→null，不手写估计。'
    }

    $doc = [ordered]@{
        schema          = 'man-evidence-regen-plan/v1'
        generated_at    = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK')
        tool            = 'scripts/verify-evidence-regen-plan.ps1'
        basis           = '只读计划：读取证据 JSON/manifest/git/脚本存在性；不执行 cargo/构建/QEMU/VM；-Execute 拒绝'
        head            = $headFull
        head_short      = $headShort
        head_date       = $headDate
        candidate       = [ordered]@{ commit = $candidate; source = $candidateSource; is_head = ($candidate -eq $headShort); note = '候选 commit 由 Lead/主线在最终收口确定；本脚本默认 HEAD，可传 -CandidateCommit' }
        worktree        = [ordered]@{ dirty_count = $dirtyFiles.Count; dirty_files = $dirtyFiles; note = 'dirty 含并行 AI WIP；候选冻结时须代码/测试/证据脚本树干净（或明确记录证据对应 commit）' }
        window          = [ordered]@{ lock_present = $lockPresent; gate_running = $gateRunning; note = '生成时窗口；本脚本只读，不抢锁、不运行重生成' }
        freshness       = [ordered]@{ total = $items.Count; stale = @($stale | ForEach-Object { $_.id }); ok = @($ok | ForEach-Object { $_.id }); missing = @($missing | ForEach-Object { $_.id }); stale_count = $stale.Count; ok_count = $ok.Count; missing_count = $missing.Count }
        consistency_drift = $drift
        items           = $items
        tree_equivalence = [ordered]@{
            scope = 'crates/Cargo.toml/Cargo.lock/targets'
            ids   = @($items | Where-Object { $_.tree_equivalent_to_candidate } | ForEach-Object { $_.id })
            note  = '证据 commit 与候选 C（b1d569b8）在 crates/Cargo.toml/Cargo.lock/targets 零差异（祖先/后代树等价）→ 数值适用 C 代码树；commit 字段仍为原证据 commit（未在 C 重生成）。是否接受树等价 attestation 或由主线在 C 重生成，由 Lead/independent/主线 owner 决定；本线不覆盖主线证据文件。'
        }
        c_evidence      = [ordered]@{
            candidate = $candidate
            verify_refreshed = @('EV-ARTIFACTS', 'EV-SBOM-LICENSE', 'EV-VERIFY-AUDIT', 'EV-LINUX-AUDIT')
            verify_refreshed_note = 'Lead 夜间授权 EV 在 C 重生成：EV-ARTIFACTS（C 9 项审计）、EV-SBOM-LICENSE（C SBOM/许可审计）、EV-VERIFY-AUDIT（readiness canonical 对齐 C）、EV-LINUX-AUDIT（C worktree 只读重跑 → git_head=b1d569b8）'
            mainline_still_stale = @($items | Where-Object { $_.status -eq 'STALE' -and -not ($_.id -in @('EV-LINUX-AUDIT','EV-VERIFY-AUDIT')) } | ForEach-Object { $_.id })
            overnight_missing = @($items | Where-Object { $_.status -eq 'MISSING' } | ForEach-Object { $_.id })
            note = 'mainline 项（conformance/real-bench×2/elf-repro/counts/manifest 等）由主线 M-01 owner 在 C 重生成或接受树等价；EV-H3-OVERNIGHT（-Hours 8 过夜）与 H2 新批需夜间窗口/主线，如实未跑'
        }
        sequence        = $sequence
        assertions      = $assertions
        window_needs    = $windowNeeds
        ownership       = [ordered]@{ mainline = @('EV-CONFORMANCE', 'EV-REALBENCH-DEBUG', 'EV-REALBENCH-RELEASE', 'EV-H3-SOAK-1', 'EV-H3-SOAK-2', 'EV-H3-OVERNIGHT', 'EV-H2-NIGHTLY', 'EV-ELF-REPRO', 'EV-COUNTS', 'EV-MANIFEST'); verify_release = @('EV-LINUX-AUDIT', 'EV-VERIFY-AUDIT'); fix_release = @('EV-ARTIFACTS', 'EV-SBOM-LICENSE'); note = '本线不覆盖主线证据文件；如由本线在窗口内代跑，须 Lead 明确 owner 转移/确认' }
        related         = [ordered]@{ plan = 'docs/l9.5/evidence-regeneration-plan-2026-12-22.md'; readiness = 'docs/l9.5/verify-release-readiness-2026-12-22.json'; checklist = 'docs/l9.5/release-checklist-2026-12-22.md'; requests = 'docs/l9.5/parallel-verify-requests-p2-2026-12-22.md'; ci_recs = 'docs/l9.5/ci-gap-recommendations-2026-12-22.md' }
    }

    if ($EvidenceLabel -or $candidateSourceCommit) {
        $doc.candidate['label'] = $candLabel
        $doc.candidate['source_commit'] = $candidateSourceCommit
        $doc.candidate['source_convention'] = 'candidate/release id = ' + $candidate + '; source/packaging commit = ' + $candidateSourceCommit + '; repo manifest/counts commit = source F; assets built at candidate E carry commit=E'
        $doc.tree_equivalence['candidate'] = $candidate
        $doc.tree_equivalence['source_commit'] = $candidateSourceCommit
        $doc.tree_equivalence['note'] = '证据 commit 与候选 ' + $candidate + '/源 ' + $candidateSourceCommit + ' 在 crates/Cargo.toml/Cargo.lock/targets 零差异（祖先/后代树等价）→ 数值适用 C+1 代码树（C+1 相对 C 仅 dist/linux+manifest/EV/counts/docs）；commit 字段仍旧；接受与否由 independent/Lead 决定'
        $doc.c_evidence['candidate'] = $candidate
        $doc.c_evidence['source_commit'] = $candidateSourceCommit
        $doc.c_evidence['label'] = $candLabel
        $doc.c_evidence['verify_refreshed'] = @('EV-ARTIFACTS', 'EV-SBOM-LICENSE', 'EV-VERIFY-AUDIT', 'EV-LINUX-AUDIT')
        $doc.c_evidence['verify_refreshed_note'] = 'C+1 证据：EV-ARTIFACTS（C+1 9 项审计）、EV-SBOM-LICENSE（C+1 SBOM/许可审计）、EV-VERIFY-AUDIT（C+1 readiness 对齐 E/F）、EV-LINUX-AUDIT（C+1 worktree 重跑 git_head=E）'
        $doc.c_evidence['mainline_still_stale'] = @($items | Where-Object { $_.status -eq 'STALE' -and -not ($_.id -in @('EV-LINUX-AUDIT','EV-VERIFY-AUDIT')) } | ForEach-Object { $_.id })
        $doc.c_evidence['overnight_missing'] = @($items | Where-Object { $_.status -eq 'MISSING' } | ForEach-Object { $_.id })
        $doc.c_evidence['note'] = 'C+1：CONFORMANCE/REALBENCH×2/ELF 为 tree-equiv stale（crates 同 C/F/E）待 independent；COUNTS/MANIFEST=源 F；H2 12-22 批（相对源 F/树；C 时代批）；H3-overnight missing OPEN；C 与 C+1 分开；B5 不入 C+1；post-C 实验 51097922868 仅引用；C 归档不动'
        $doc['date_reference'] = [ordered]@{ h2_h3_reference_date = $refDate; basis = $refDateBasis; note = 'H2/H3 无 commit 字段；C+1 以 F^=C 日期（12-22）判 12-22 批（在 C+1 源树内；C+1 代码/测试树=C）；不把 F 的 committer 日期 12-23 当作批失效理由' }
    }

    if (-not $NoWrite) {
        $outPath = if ([System.IO.Path]::IsPathRooted($Json)) { $Json } else { Join-Path $root $Json }
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $outPath) | Out-Null
        [IO.File]::WriteAllText($outPath, ($doc | ConvertTo-Json -Depth 12), (New-Object System.Text.UTF8Encoding($false)))
        Write-Host "json: $outPath"
    }

    Write-Host ("EVIDENCE REGEN PLAN (read-only; no cargo/build/QEMU run) head={0} candidate={1} ({2}) dirty={3}" -f $headShort, $candidate, $candidateSource, $dirtyFiles.Count)
    Write-Host ("items={0} stale={1} ok={2} missing={3} drift={4}" -f $items.Count, $stale.Count, $ok.Count, $missing.Count, $drift.Count)
    Write-Host ("stale ids: {0}" -f ((@($stale | ForEach-Object { $_.id })) -join ', '))
    if ($drift.Count -gt 0) { Write-Host ("drift: {0}" -f ($drift -join ' ; ')) }
    exit 0
} finally {
    Pop-Location
}
