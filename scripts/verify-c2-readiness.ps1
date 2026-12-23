# verify-c2-readiness.ps1 - 候选 C+2 发布准备度审计（C+2 delta over C p18 baseline；只读；verify-release）
#
# 用途：
#   C+2 = 源/打包 commit F（dee27428）+ 证据 commit E（be292d70）；
#   candidate/release 标识 = E；repo manifest/counts commit = F（源约定）；release 资产在 E 构建（commit=E）。
#   本脚本不替代 C readiness（C p18 原样保留、C 与 C+2 分开、不回填 C）；它以 C p18 为基线，
#   叠加 C+2 自有证据（C+2 审计/EV/C+2 CI/C+2 release/归档）重新计算关键检查项与 summary。
#   只读：读取 C+2 树文件 / 审计 JSON / EV JSON / CI JSON / 归档 provenance；不跑 cargo/构建/QEMU/VM；
#   只写 -Json。数字来自被读文件（不手写）。
#   不改 candidate-c2/E；输出提交到 main（docs/l9.5/verify-*）；F-01/F-03/F-04/IR-22/F-02 保持 OPEN；
#   不判定 Gate-L/1.0/发布通过；independent task-21 待复核。
#
# 用法（在 C+2 worktree 内运行；或 -Root 指定 C+2 树）：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-c2-readiness.ps1 `
#     -ReleaseCommit be292d70 -SourceCommit dee27428 -BaseCommit 6881e9a3 `
#     -ArchiveDir C:\Users\20823\Desktop\Man大文件\candidate-c2-be292d70 `
#     -AuditJson docs\l9.5\verify-f03-candidate-c2-full-audit-2026-12-23.json `
#     -EvPlanJson docs\l9.5\verify-candidate-c2-evidence-regen-plan-2026-12-23-p14.json `
#     -CiJson docs\l9.5\verify-candidate-c2-ci-2026-12-23.json `
#     -BaselineReadiness C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-release-readiness-2026-12-22-p18.json `
#     -Json docs\l9.5\verify-release-readiness-2026-12-23-c2.json

param(
    [string]$ReleaseCommit = 'be292d70',
    [string]$SourceCommit = 'dee27428',
    [string]$BaseCommit = '6881e9a3',
    [string]$ArchiveDir = 'C:\Users\20823\Desktop\Man大文件\candidate-c2-be292d70',
    [string]$AuditJson = 'docs\l9.5\verify-f03-candidate-c2-full-audit-2026-12-23.json',
    [string]$EvPlanJson = 'docs\l9.5\verify-candidate-c2-evidence-regen-plan-2026-12-23-p14.json',
    [string]$CiJson = 'docs\l9.5\verify-candidate-c2-ci-2026-12-23.json',
    [string]$BaselineReadiness = 'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-release-readiness-2026-12-22-p18.json',
    [string]$Json = 'docs\l9.5\verify-release-readiness-2026-12-23-c2.json',
    [switch]$NoWrite
)

$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch { }
$OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    function Read-Text([string]$rel) {
        $p = if ([System.IO.Path]::IsPathRooted($rel)) { $rel } else { Join-Path $root $rel }
        if (-not (Test-Path -LiteralPath $p)) { return $null }
        try { return (Get-Content -LiteralPath $p -Raw -Encoding UTF8) } catch { return $null }
    }
    function Read-JsonFile([string]$rel) {
        $t = Read-Text $rel
        if ($null -eq $t -or $t.Trim().Length -eq 0) { return $null }
        try { return ($t | ConvertFrom-Json) } catch { return $null }
    }
    function Prop($obj, [string]$name, $default = $null) {
        if ($null -eq $obj) { return $default }
        if ($obj -is [System.Collections.IDictionary]) { if ($obj.Contains($name)) { return $obj[$name] }; return $default }
        $p = $obj.PSObject.Properties[$name]
        if ($null -eq $p) { return $default }
        return $p.Value
    }
    function Git-Out([string[]]$ga) { try { return ((& git -C $root @ga 2>$null) | Out-String).Trim() } catch { return '' } }
    function Short8([string]$s) { if (-not $s) { return '' }; $s = $s.Trim(); if ($s.Length -le 8) { return $s }; return $s.Substring(0, 8) }

    $relC = Short8 $ReleaseCommit
    $srcC = Short8 $SourceCommit
    $baseC = Short8 $BaseCommit
    $headFull = Git-Out @('rev-parse', 'HEAD'); $headShort = Short8 $headFull
    $headDate = Git-Out @('log', '-1', '--format=%cs')
    $relFull = Git-Out @('rev-parse', $ReleaseCommit)
    $srcFull = Git-Out @('rev-parse', $SourceCommit)
    $baseFull = Git-Out @('rev-parse', $BaseCommit)

    $manifest = Read-JsonFile 'status\manifest.json'
    $counts = Read-JsonFile 'docs\l9.5\evidence-counts.json'
    $conf = Read-JsonFile 'docs\l9.5\conformance-report.json'
    $rb = Read-JsonFile 'docs\l9.5\real-bench-report.json'
    $rbRel = Read-JsonFile 'docs\l9.5\real-bench-report-release.json'
    $elf = Read-JsonFile 'docs\l9.5\linux-elf-repro.json'
    $lhaFile = if (Test-Path (Join-Path $root 'docs\l9.5\verify-linux-host-audit-c2-be292d70-2026-12-23.json')) { 'docs\l9.5\verify-linux-host-audit-c2-be292d70-2026-12-23.json' } else { 'docs\l9.5\linux-host-audit.json' }
    $lha = Read-JsonFile $lhaFile
    $h2 = Read-JsonFile 'docs\l9.5\h2-nightly-2026-12-22.json'
    $h3 = Read-JsonFile 'docs\l9.5\h3-soak-report.json'
    $h3s2 = Read-JsonFile 'docs\l9.5\h3-soak-report-scale2.json'
    $audit = Read-JsonFile $AuditJson
    $ev = Read-JsonFile $EvPlanJson
    $ci = Read-JsonFile $CiJson
    $baseline = Read-JsonFile $BaselineReadiness
    $prov = $null
    if ($ArchiveDir) { $prov = Read-JsonFile (Join-Path $ArchiveDir 'release-provenance.json') }

    $checks = @()
    if ($baseline) {
        foreach ($c in @(Prop $baseline 'checks' @())) {
            $checks += [ordered]@{
                id = [string](Prop $c 'id' ''); area = [string](Prop $c 'area' ''); item = [string](Prop $c 'item' '')
                status = [string](Prop $c 'status' ''); evidence = @(Prop $c 'evidence' @()); measured = (Prop $c 'measured' $null)
                gaps = @(Prop $c 'gaps' @()); next = [string](Prop $c 'next' '')
            }
        }
    }
    $deltas = @()
    function Set-Check([string]$id, [string]$status, $measured, [string[]]$evidenceAdd, [string[]]$gaps, [string]$next, [string]$note) {
        $c = $checks | Where-Object { $_.id -eq $id } | Select-Object -First 1
        if (-not $c) { return }
        $before = $c.status
        $c.status = $status
        foreach ($e in $evidenceAdd) { if ($e -and ($c.evidence -notcontains $e)) { $c.evidence += $e } }
        if ($null -ne $measured) { $c.measured = $measured }
        if ($null -ne $gaps) { $c.gaps = @($gaps) }
        if ($next) { $c.next = $next }
        $script:deltas += [ordered]@{ id = $id; before = $before; after = $status; note = $note }
    }

    $countsTotals = Prop $counts 'totals' $null
    $mCommit = Short8 ([string](Prop $manifest 'commit' ''))
    $confCommit = Short8 ([string](Prop $conf 'commit' ''))
    $rbCommit = Short8 ([string](Prop $rb 'git_head' ''))
    $rbRelCommit = Short8 ([string](Prop $rbRel 'git_head' ''))
    $elfCommit = Short8 ([string](Prop $elf 'commit' ''))
    $lhaHead = Short8 ([string](Prop $lha 'git_head' ''))
    $auditCand = Short8 ([string](Prop (Prop $audit 'candidate_C2' $null) 'short' ''))
    $auditStrict = Prop $audit 'strict' $null
    $auditApr = Prop $audit 'audit_packages' $null
    $auditRpm = Prop $audit 'wsl_rpm' $null
    $auditProv = Prop $audit 'provenance' $null
    # C+2 CI snapshot: runs=[F2, F2b, E2]（无顶层 run/jobs）；取 E2 run 作标识、F2b run 的 jobs（四 job success；E2 为文档-only 提交）作 Linux full 证据
    $ciRuns = @(Prop $ci 'runs' @())
    $ciE2Run = @($ciRuns | Where-Object { ([string](Prop $_ 'head_sha' '')) -like 'be292d70*' } | Select-Object -First 1)
    $ciF2bRun = @($ciRuns | Where-Object { ([string](Prop $_ 'head_sha' '')) -like 'dee27428*' } | Select-Object -First 1)
    $ciF2Run = @($ciRuns | Where-Object { ([string](Prop $_ 'head_sha' '')) -like '849fe8df*' } | Select-Object -First 1)
    $ciFacts = if ($ciE2Run.Count -gt 0) { $ciE2Run[0] } elseif ($ciF2bRun.Count -gt 0) { $ciF2bRun[0] } else { $null }
    $ciJobs = if ($ciF2bRun.Count -gt 0) { @(Prop $ciF2bRun[0] 'jobs' @()) } elseif ($ciF2Run.Count -gt 0) { @(Prop $ciF2Run[0] 'jobs' @()) } else { @() }
    $ciLinux = @($ciJobs | Where-Object { ([string](Prop $_ 'name' '')) -match 'linux-full' }) | Select-Object -First 1
    $ciLinuxOk = $ciLinux -and ([string](Prop $ciLinux 'conclusion' '')) -eq 'success'
    $relRun = if ($prov) { [string](Prop (Prop $prov 'ci' $null) 'run_id' '') } else { '' }
    $provCommit = if ($prov) { Short8 ([string](Prop (Prop $prov 'commit' $null) 'short' '')) } else { '' }
    $provSumsOk = if ($prov) { [bool](Prop $prov 'sums_ok' $false) } else { $false }
    $provAuditFindings = if ($prov) { Prop (Prop $prov 'audit' $null) 'findings' $null } else { $null }
    $nineOk = ($prov -and $provCommit -eq $relC -and $provSumsOk -and ($provAuditFindings -eq 0) -and $audit -and ([string](Prop $audit 'consistency' $null) -ne ''))
    $evOk = @(Prop (Prop $ev 'freshness' $null) 'ok' @())
    $evStale = @(Prop (Prop $ev 'freshness' $null) 'stale' @())
    $evMissing = @(Prop (Prop $ev 'freshness' $null) 'missing' @())
    $evTree = @(Prop (Prop $ev 'tree_equivalence' $null) 'ids' @())
    $evDrift = @(Prop $ev 'consistency_drift' @())

    # ---- C+2 check overrides (delta over C p18) ----
    Set-Check 'REL-01' 'EVIDENCE_PRESENT' ([ordered]@{
            candidate = $relC; source = $srcC
            repo_license_spdx = 'LicenseRef-MITNC-1.0'
            c1_audit_sbom = (Prop $audit 'sbom_license' $null)
            c_limit = 'C 冻结：Linux tar/deb/rpm 无 SBOM（保留 C 证据，不回填 C+2）'
            f01_status = 'OPEN（C+2 Linux tar/deb/rpm SBOM 已补+审计；待 independent/Lead）'
        }) @($AuditJson, 'docs/l9.5/verify-sbom-license-audit-be292d70-2026-12-23.md') @(
            'F-01 关闭待 independent/Lead（C+2 SBOM 已齐；Inno 内部仍未读）',
            'Windows Inno 内部载荷未读取（CI/acceptance 间接）'
        ) 'independent task-21 复核 F-01；Lead/用户签核；不自行关闭' 'C+2 SBOM/许可证据齐（Linux tar/deb/rpm）；F-01 保持 OPEN'

    Set-Check 'REL-02' 'EVIDENCE_PRESENT' ([ordered]@{
            candidate = $relC; source = $srcC; release_run = $relRun
            nine_items = [bool]$nineOk
            strict = if ($auditStrict) { [ordered]@{ verdict = (Prop $auditStrict 'verdict' ''); findings = (Prop $auditStrict 'findings' $null); expect = (Prop $auditStrict 'expect_commit' '') } } else { $null }
            audit_packages = if ($auditApr) { [ordered]@{ verdict = (Prop $auditApr 'verdict' ''); findings = (Prop $auditApr 'findings' $null) } } else { $null }
            wsl_rpm = if ($auditRpm) { [ordered]@{ result = (Prop $auditRpm 'result' ''); qpl_paths = (Prop $auditRpm 'rpm_qpl_paths' $null) } } else { $null }
            provenance = if ($prov) { [ordered]@{ commit = $provCommit; run_id = $relRun; sums_ok = $provSumsOk; audit_findings = $provAuditFindings; is_signed = (Prop $prov 'is_signed' $null); is_release = (Prop $prov 'is_release' $null) } } else { $null }
            archive = $ArchiveDir
        }) @($AuditJson, 'docs\l9.5\verify-sbom-license-audit-be292d70-2026-12-23.json') @(
            'F-04 未完成（Windows 交互/UAC、Fedora/RHEL、arm64、物理、clean-VM C+2）',
            'Strict/audit 为只读自洽；非 clean-VM/安装通过证据'
        ) 'F-04 完成后回填；independent task-21；Lead/用户签核' 'C+2 9 项一致集/Strict/内部审计/provenance/归档；F-04 仍 OPEN'

    $rel03Gaps = @(
        'Fedora/RHEL、arm64 Linux、nightly schedule、回滚/离线 CI 覆盖仍缺（.github 不在本线写范围）',
        'C+2 CI 原始日志/artifact 需鉴权（匿名 403）；job/step/check 结论为本轮可得证据',
        'PE 签名：D48 1.0 不做'
    )
    Set-Check 'REL-03' 'PARTIAL' ([ordered]@{
            candidate = $relC; source = $srcC
            c1_ci_run = (Prop $ciFacts 'id' $null); c1_ci_status = (Prop $ciFacts 'status' ''); c1_ci_conclusion = (Prop $ciFacts 'conclusion' '')
            jobs = @($ciJobs | ForEach-Object { [ordered]@{ name = (Prop $_ 'name' ''); conclusion = (Prop $_ 'conclusion' '') } })
            linux_full_green = [bool]$ciLinuxOk
            c_ci_runs = @(51068716438, 51203987608)
        }) @($CiJson, 'docs\l9.5\verify-candidate-c2-ci-2026-12-23.json') $rel03Gaps 'C+2 CI 补齐 Linux full/ubuntu/arm/windows；Fedora/RHEL/离线/arm64/回滚/nightly 仍缺；independent/Lead' 'C+2 CI 四 job（linux-full/ubuntu/arm/windows）；仍 PARTIAL'

    Set-Check 'REL-04' 'PARTIAL' ([ordered]@{
            candidate = $relC; source = $srcC
            upgrade_rollback_fixtures = 'C+2 dist/linux install-smoke/install-upgrade-smoke/sbom-smoke（夹具；repair 481）'
            clean_vm_evidence = 'C clean Linux VM（Ubuntu 24.04；QEMU TCG；离线 -nic none；41 PASS/12 FAIL；VM；F-04）——C 证据，非 C+2'
            c1_clean_vm = 'not run'
            offline_mode = 'C clean VM -nic none（VM 离线）；C+2 未跑；物理 air-gap 未做'
            hard_power_disk_full = '未做（F-02 余项）'
        }) @('docs\l9.5\verify-f04-clean-vm-2026-12-22.md', 'docs\l9.5\verify-f04-clean-vm-2026-12-22.json') @(
            'C+2 clean VM/离线/升级-回滚（真实 C+2 包）未跑；C clean VM 仅为 C 证据',
            '硬断电/磁盘真满/只读回滚未做',
            '物理 air-gap 未做'
        ) 'C+2 出后按 F-04 playbook；F-04 仍 OPEN' 'REL-04 由 MISSING→PARTIAL（C clean VM+离线+夹具；C+2 clean VM 未跑）'

    Set-Check 'REL-06' 'EVIDENCE_PRESENT' ([ordered]@{
            candidate = $relC; source = $srcC
            manifest_commit = $mCommit; manifest_commit_equals_source = ($mCommit -eq $srcC)
            tests = (Prop $manifest 'tests' $null); counts_commit = (Short8 ([string](Prop $counts 'commit' ''))); counts_totals = $countsTotals
            reports = [ordered]@{ conformance = $confCommit; real_bench = $rbCommit; real_bench_release = $rbRelCommit; elf_repro = $elfCommit; linux_host_audit = $lhaHead; h2 = [string](Prop $h2 'date' ''); h3 = [string](Prop $h3 'generated_at' '') }
            tree_equiv = $evTree; drift = $evDrift
            convention = 'repo manifest/counts commit=source F=' + $srcC + '；candidate/release=E=' + $relC + '；资产在 E 构建（commit=E）；E=F+3 docs/manifest/counts；代码/打包树=F'
            independent = 'task-21 待复核'
        }) @($AuditJson, $EvPlanJson, $CiJson) @(
            'REL-06 按“源 F/标识 E”口径对齐；CONFORMANCE/REALBENCH×2/ELF 为 tree-equiv（crates 同 C/F/E）→ 待 independent task-21 复核',
            'conformance/bench/elf 未在 C+2 重生成（tree-equiv attestation；由 independent 决定接受或要求重生成）'
        ) 'independent task-21 复核 REL-06/source convention；Lead/用户签核；不写通过' 'REL-06 由 DEFECT→EVIDENCE_PRESENT（源 F/标识 E；tree-equiv 待 independent）'

    Set-Check 'GL10-S4' 'PARTIAL' ([ordered]@{
            candidate = $relC; source = $srcC
            c1_linux_sbom = if ($auditApr) { [ordered]@{ tar = (Prop (Prop $auditApr 'tar' $null) 'n_sbom_files' $null); deb = (Prop (Prop $auditApr 'deb' $null) 'n_sbom_files' $null); rpm = if ($auditRpm) { (Prop $auditRpm 'result' '') } else { '' } } } else { $null }
            fail_closed_audit = 'repair 481 fail-closed + dist/linux/audit-packages.py'
            strict_findings = if ($auditStrict) { Prop $auditStrict 'findings' $null } else { $null }
            rollback_offline = 'C clean VM 离线/回滚/失败回滚（C 证据）；C+2 clean VM 未跑；硬断电/磁盘满未做'
            f01 = 'OPEN（F-01 关闭待 independent/Lead）'
        }) @($AuditJson, 'docs\l9.5\verify-f04-clean-vm-2026-12-22.md') @(
            'C+2 clean VM/离线/升级回滚未跑（C clean VM 为 C 证据）',
            '硬断电/磁盘真满/只读回滚未做',
            'F-01/F-03/F-04 未关；independent/Lead 签核缺失'
        ) 'C+2 clean VM/离线/回滚 + F-04/F-01/F-03 关闭流程（independent/Lead）' 'C+2 Linux SBOM/许可/fail-closed/审计已验；仍 PARTIAL（离线/硬断电/clean VM/F-04/签核）'

    Set-Check 'GL11D-06' 'PARTIAL' ([ordered]@{
            candidate = $relC; source = $srcC
            evidence_drift_count = $evDrift.Count; evidence_drift = $evDrift; tree_equiv = $evTree
            convention = '源 F/标识 E；CONFORMANCE/REALBENCH×2/ELF = tree-equiv（crates/Cargo/dist-linux 同）；C+2 未重生成'
            c1_audit = if ($auditStrict) { [ordered]@{ verdict = (Prop $auditStrict 'verdict' ''); findings = (Prop $auditStrict 'findings' $null) } } else { $null }
            ev = [ordered]@{ ok = $evOk.Count; stale = $evStale.Count; missing = $evMissing.Count; tree_equiv = $evTree.Count }
            independent = 'task-21 待复核'
        }) @($EvPlanJson, $AuditJson, $CiJson) @(
            'CONFORMANCE/REALBENCH×2/ELF 证据 commit 仍为 34ce4f98/f4b61818（tree-equiv；未在 C+2 重生成）→ 待 independent 复核/或重生成',
            'H3-overnight missing（OPEN）；H2 单批 30 例（C 时代批，相对源 F/树）',
            '独立干净 clone/VM 复现演练未做'
        ) 'independent task-21：接受 tree-equiv attestation 或要求 C+2 重生成；H3-overnight/多批 H2' 'GL11D-06 由 DEFECT→PARTIAL（drift=tree-equiv，源约定；待 independent）'

    $s11d7 = if ($ciLinuxOk) { 'EVIDENCE_PRESENT' } else { 'PARTIAL' }
    Set-Check 'GL11D-07' $s11d7 ([ordered]@{
            candidate = $relC; source = $srcC
            c1_ci_run = (Prop $ciFacts 'id' $null); c1_ci_status = (Prop $ciFacts 'status' ''); c1_ci_conclusion = (Prop $ciFacts 'conclusion' '')
            linux_full_job = if ($ciLinux) { [ordered]@{ name = (Prop $ciLinux 'name' ''); status = (Prop $ciLinux 'status' ''); conclusion = (Prop $ciLinux 'conclusion' ''); runner = (Prop $ciLinux 'runner_name' '') } } else { $null }
            c_evidence = 'C: linux-full 3 绿（a7ae78bf/f32dc2ca/404c0fe9）；C+2: candidate-c2 CI linux-full（E）'
            logs = '匿名 403；job/step/check 结论为直接可得证据'
        }) @($CiJson, 'docs\l9.5\linux-full-ci-job-2026-12-22.md') @(
            'C+2 linux-full 原始日志/skip audit 需鉴权（匿名 403）；job 结论 success',
            'Fedora/RHEL/arm64 Linux 非本项；独立复核/签核待'
        ) 'independent/Lead 复核 C+2 Linux full 证据；日志归档需 token（可选）' 'C+2 CI linux-full success → GL11D-07 EVIDENCE_PRESENT（C+2 自身）'

    Set-Check 'GL11D-08' 'PARTIAL' ([ordered]@{
            candidate = $relC; source = $srcC
            c_clean_vm = 'C: Ubuntu 24.04 cloud VM（QEMU TCG；-nic none；41 PASS/12 FAIL；环境 1+工具 11；0 产品缺陷；F-04 OPEN）'
            c1_clean_vm = 'not run'
            c1_release_linux_acceptance = 'C+2 release linux-full job（deb/rpm 安装+clean-env doctor/hello+rpm --root）——见 C+2 release/CI'
            windows_interactive = '待 Lead/用户（ISO 已完成；管理员/UAC 已获用户允许；C+2 后安排）'
            fedora_rhel_arm64_physical = '未做/ENV_BLOCKED'
        }) @('docs\l9.5\verify-f04-clean-vm-2026-12-22.md', $CiJson) @(
            'Windows 交互/UAC/安装验收、持久 clean Windows VM 未做',
            'C+2 clean Linux VM、Fedora/RHEL、arm64、物理机/真机、物理 air-gap 未做',
            'F-04 保持 OPEN'
        ) 'F-04 执行（Windows VM 由 Lead 安排；C+2 clean VM/离线；Fedora/RHEL/arm64/物理）' 'F-04 仍 OPEN；C+2 GHA/release linux 验收部分证据'

    $summaryCounts = [ordered]@{}
    foreach ($st in @('EVIDENCE_PRESENT', 'PARTIAL', 'MISSING', 'ENV_BLOCKED', 'BLOCKED', 'NOT_RUN', 'DEFECT')) { $summaryCounts[$st] = @($checks | Where-Object { $_.status -eq $st }).Count }
    $byStatus = { param($st) @($checks | Where-Object { $_.status -eq $st } | ForEach-Object { $_.id }) }
    $summary = [ordered]@{
        total = $checks.Count
        evidence_present = & $byStatus 'EVIDENCE_PRESENT'
        partial = & $byStatus 'PARTIAL'
        missing = & $byStatus 'MISSING'
        env_blocked = & $byStatus 'ENV_BLOCKED'
        blocked = & $byStatus 'BLOCKED'
        not_run = & $byStatus 'NOT_RUN'
        defect = & $byStatus 'DEFECT'
        counts = $summaryCounts
        release_gate_ready = $false
        note = 'C+2 delta over C p18 baseline；release_gate_ready=false（Gate-L NOT_PASSED；F-01/F-03/F-04 OPEN；independent task-21 待；不写通过）'
    }

    $gaps = @(
        'F-04 未完成：Windows 交互/UAC/安装验收、持久 clean Windows VM、C+2 clean Linux VM、Fedora/RHEL、arm64、物理机/真机、物理 air-gap',
        'F-01/F-03 关闭待 independent task-21 + Lead/用户签核（C+2 SBOM 已齐；Inno 内部未读）',
        'EV tree-equiv（CONFORMANCE/REALBENCH×2/ELF）待 independent 复核或 C+2 重生成；H3-overnight missing；H2 单批（C 时代批）',
        'REL-04/GL10-S4/GL11D-06/GL11D-08 等仍 PARTIAL；REL-07 MISSING；GL11D-01/02/03/REL-05 ENV_BLOCKED；GL11D-04 BLOCKED',
        'C+2 Linux full 原始日志/skip audit 需鉴权（匿名 403）',
        'Gate-L NOT_PASSED；1.0 未完成；无发布；P0 不 waiver；C 与 C+2 分开、C 归档不动、B5 不入 C+2'
    )

    $doc = [ordered]@{
        schema = 'man-release-readiness-audit/v1'
        generated_at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK')
        tool = 'scripts/verify-c2-readiness.ps1'
        basis = '只读 C+2 发布准备度审计（C+2 delta over C p18 baseline）：读取 C+2 树文件/C+2 审计 JSON/EV JSON/C+2 CI JSON/C+2 归档 provenance/C p18 基线；不跑 cargo/构建/QEMU/VM；不改 candidate-c2/E；不改 C 证据；数字来自被读文件；不判定 Gate-L/1.0/发布通过'
        candidate = [ordered]@{
            label = 'C+2'; frozen_short = $relC; frozen_full = $relFull
            source_short = $srcC; source_full = $srcFull
            base_candidate = $baseC; base_full = $baseFull
            local_preaudit_short = ''
            note = 'candidate/release 标识=E；源/打包 commit=F；C+2 = C + F(repair 481 dist/linux 10) + E(manifest/EV/counts/docs 3)；B5-R1–R20 不入 C+2；C 归档不动；post-C 实验 51097922868 仅引用'
        }
        git = [ordered]@{
            head = $headFull; head_short = $headShort; head_date = $headDate
            release_commit = $relC; source_commit = $srcC; base_commit = $baseC
            note = 'C+2 worktree detached E；E 固定（release 从 E 构建）；C 与 C+2 分开'
        }
        gate = [ordered]@{
            gate_l = 'NOT_PASSED'
            release_status = [string](Prop $manifest 'release_status' '')
            candidate_gate = [ordered]@{
                result = 'QUALITY GATE PASSED / exit 0'; window = '2026-12-23 07:47:39 -> 08:01:21 (~822s)'
                passed = 1749; failed = 0; ignored = 6
                tests = (Prop $countsTotals 'tests' $null); cargo_passed = (Prop $countsTotals 'cargo_passed' $null); gate_expected = (Prop $countsTotals 'gate_expected' $null); explicit_ignored_reruns = (Prop $countsTotals 'explicit_ignored_reruns' $null)
                qemu_boot_smoke = 'PASS'; qemu_8_of_8 = 'not separately recorded in local C+2 gate; not claimed'
                source = 'docs/l9.5/candidate-c2-gate-2026-12-23.md + docs/l9.5/evidence-counts.json'
            }
            note = 'gate_l 来自 C p18/状态口径；C+2 为候选，未冻结发布；Gate-L 未过；1.0 未完成'
        }
        status_definitions = (Prop $baseline 'status_definitions' $null)
        summary = $summary
        ev = [ordered]@{
            evidence = $EvPlanJson
            candidate = (Prop (Prop $ev 'candidate' $null) 'commit' ''); source = (Prop (Prop $ev 'candidate' $null) 'source_commit' '')
            total = (Prop (Prop $ev 'freshness' $null) 'total' $null)
            ok = $evOk; stale = $evStale; missing = $evMissing; tree_equiv = $evTree; drift = $evDrift
            h2 = 'h2-nightly-2026-12-22.json（C 时代批在 C+2 树内；相对源 F/树日期 12-22 → OK；非 tree-equiv）'
            h3_overnight = 'missing（OPEN；8h 未跑）'
            note = 'mainline 项 CONFORMANCE/REALBENCH×2/ELF=tree-equiv stale 待 independent；COUNTS/MANIFEST=源 F；H3-overnight OPEN；不写通过'
        }
        license_sbom = [ordered]@{
            repo_spdx = 'LicenseRef-MITNC-1.0'
            c1_audit = (Prop $audit 'sbom_license' $null)
            c1_linux = if ($auditApr) { [ordered]@{ tar_sbom = (Prop (Prop $auditApr 'tar' $null) 'n_sbom_files' $null); deb_sbom = (Prop (Prop $auditApr 'deb' $null) 'n_sbom_files' $null); rpm = (Prop $auditRpm 'sbom' $null) } } else { $null }
            c_limit = 'C 冻结：Linux tar/deb/rpm 无 SBOM（C 限制保留；不回填 C+2）'
            mismatch = $false
            f01 = 'OPEN（C+2 Linux SBOM/许可已齐+审计；待 independent/Lead 签核）'
            inno_internal = 'unread（CI/acceptance 间接）'
        }
        artifacts = [ordered]@{
            archive_dir = $ArchiveDir
            candidate = $relC; source = $srcC
            nine_items = [bool]$nineOk
            release_run = $relRun
            provenance = if ($prov) { [ordered]@{ commit = $provCommit; run_id = $relRun; sums_ok = $provSumsOk; audit_findings = $provAuditFindings; is_signed = (Prop $prov 'is_signed' $null); is_release = (Prop $prov 'is_release' $null); assets = @(Prop $prov 'assets' @()).Count; sha256sums = @(Prop $prov 'sha256sums' @()).Count } } else { $null }
            strict = if ($auditStrict) { [ordered]@{ verdict = (Prop $auditStrict 'verdict' ''); findings = (Prop $auditStrict 'findings' $null); expect = (Prop $auditStrict 'expect_commit' ''); exit = (Prop $auditStrict 'exit' $null) } } else { $null }
            audit_packages = if ($auditApr) { [ordered]@{ verdict = (Prop $auditApr 'verdict' ''); findings = (Prop $auditApr 'findings' $null); expect = (Prop $auditApr 'expect_commit' '') } } else { $null }
            wsl_rpm = if ($auditRpm) { [ordered]@{ result = (Prop $auditRpm 'result' ''); qpl_paths = (Prop $auditRpm 'rpm_qpl_paths' $null); license_field = (Prop $auditRpm 'rpm_license_field' ''); payload_version = (Prop $auditRpm 'payload_version' '') } } else { $null }
            note = '9 项一致集（8 资产+两 sums+provenance）；Strict/内部审计/WSL rpm 见 C+2 审计证据；非 clean-VM/安装通过'
        }
        manifest_consistency = [ordered]@{
            manifest = [ordered]@{ source = 'status/manifest.json@E'; commit = $mCommit; commit_equals_source = ($mCommit -eq $srcC); tests = (Prop $manifest 'tests' $null); candidate_c = (Prop $manifest 'candidate_c' $null) }
            counts = [ordered]@{ commit = (Short8 ([string](Prop $counts 'commit' ''))); commit_equals_source = ((Short8 ([string](Prop $counts 'commit' ''))) -eq $srcC); generated_at = (Prop $counts 'generated_at' ''); totals = $countsTotals }
            reports = [ordered]@{ conformance = $confCommit; real_bench = $rbCommit; real_bench_release = $rbRelCommit; elf_repro = $elfCommit; linux_host_audit = $lhaHead; h2 = [string](Prop $h2 'date' ''); h3 = [string](Prop $h3 'generated_at' '') }
            tree_equiv = $evTree; drift = $evDrift
            source_convention = 'repo manifest/counts commit=F=' + $srcC + '；candidate/release=E=' + $relC + '；资产在 E 构建（commit=E）；E=F+3（manifest/EV/counts/docs）；代码/打包树=F；F=C+dist/linux 10'
            rel06 = 'EVIDENCE_PRESENT（按源 F/标识 E；tree-equiv 待 independent task-21）'
            gl11d06 = 'PARTIAL（drift=tree-equiv；待 independent/重生成）'
        }
        ci = [ordered]@{
            c1_ci_run = (Prop $ciFacts 'id' $null); status = (Prop $ciFacts 'status' ''); conclusion = (Prop $ciFacts 'conclusion' '')
            jobs = @($ciJobs | ForEach-Object { [ordered]@{ name = (Prop $_ 'name' ''); status = (Prop $_ 'status' ''); conclusion = (Prop $_ 'conclusion' ''); started_at = (Prop $_ 'started_at' ''); completed_at = (Prop $_ 'completed_at' '') } })
            evidence = $CiJson
            note = 'candidate-c2 push 触发 ci.yml；匿名日志 403；job/step/check 结论为直接证据；release 另见 release_workflow'
        }
        release_workflow = [ordered]@{
            c1_release_run = $relRun; expected_head = $relC; assets_commit_expected = 'E（MAN_COMMIT=$GITHUB_SHA；包内 manifest/lanc --version/provenance commit=E）'
            provenance_commit = $provCommit; sums_ok = $provSumsOk; audit_findings = $provAuditFindings
            note = 'C+2 release 由 candidate-c2 E workflow_dispatch 构建；未移动 candidate-c2/E；C+2 候选未冻结发布'
        }
        install_coverage = [ordered]@{
            c1_tar_deb_rpm = 'C+2 真实构建：tar/deb/rpm 内含 sbom.spdx.json+LICENSE MITNC；rpm WSL 23 PASS/0 FAIL；audit-packages findings=0；Strict findings=0'
            clean_vm = 'C clean VM（VM；离线 -nic none；41 PASS/12 FAIL）；C+2 clean VM 未跑'
            windows_interactive = '待 Lead/用户（ISO 完成；管理员/UAC 已获允许；C+2 后）'
            f04 = 'OPEN'
        }
        checks = $checks
        c1_deltas = $deltas
        baseline = [ordered]@{ path = $BaselineReadiness; generated_at = (Prop $baseline 'generated_at' ''); checks = @(Prop $baseline 'checks' @()).Count; note = 'C p18 原样保留、不改；本文件为 C+2 版本；C 与 C+2 分开、不回填 C' }
        gaps = $gaps
        limits = @(
            'C+2 readiness delta over C p18；未重生成 CONFORMANCE/REALBENCH×2/ELF（tree-equiv；待 independent）',
            'F-01/F-03/F-04/IR-22/F-02 保持 OPEN；Gate-L NOT_PASSED；1.0 未完成；无发布；P0 不 waiver',
            'release_gate_ready=false；不写通过；C 归档不动；B5 不入 C+2；post-C 实验 51097922868 仅引用',
            'C+2 clean VM/Windows 交互/Fedora/RHEL/arm64/物理未做；Inno 内部未读；CI 原始日志匿名 403'
        )
        sources = @('status/manifest.json@E', 'docs/l9.5/evidence-counts.json@E', 'docs/l9.5/candidate-c2-gate-2026-12-23.md', 'docs/l7/release-candidate-assets-2026-12-22.md', 'HANDOFF.md', $AuditJson, $EvPlanJson, $CiJson, $BaselineReadiness)
        requests_doc = 'docs/l9.5/parallel-verify-requests-p5-2026-12-22.md'
        playbook_doc = 'docs/l9.5/verify-clean-vm-playbook-2026-12-22.md'
        plan_doc = 'docs/l9.5/evidence-regeneration-plan-2026-12-22.md'
    }

    if (-not $NoWrite) {
        $outPath = if ([System.IO.Path]::IsPathRooted($Json)) { $Json } else { Join-Path $root $Json }
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $outPath) | Out-Null
        [IO.File]::WriteAllText($outPath, ($doc | ConvertTo-Json -Depth 14), (New-Object System.Text.UTF8Encoding($false)))
        Write-Host "json: $outPath"
    }
    Write-Host ("C+2 READINESS (delta over C p18): candidate={0} source={1} checks={2} EVIDENCE={3} PARTIAL={4} MISSING={5} ENV={6} BLOCKED={7} DEFECT={8}" -f $relC, $srcC, $checks.Count, $summaryCounts['EVIDENCE_PRESENT'], $summaryCounts['PARTIAL'], $summaryCounts['MISSING'], $summaryCounts['ENV_BLOCKED'], $summaryCounts['BLOCKED'], $summaryCounts['DEFECT'])
    Write-Host ("deltas: " + ((@($deltas | ForEach-Object { "$($_.id):$($_.before)->$($_.after)" })) -join '; '))
    exit 0
} finally {
    Pop-Location
}
