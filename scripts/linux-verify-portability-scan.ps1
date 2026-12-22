# linux-verify-portability-scan.ps1 - Linux full 测试可移植性 spike 扫描（只读；不跑 cargo/构建/QEMU/VM）
#
# 用途（并行 AI-2 verify-release / task-7 三期；支持 M-08/L-01）：
#   对当前测试集做**静态**可移植性盘点，输出机器可读 JSON：
#   - crates/lanc/tests 76 文件 + 其他 crate 集成测试 + 单元测试（计数取 docs/l9.5/evidence-counts.json 快照，缺则正则）；
#   - 每个测试文件的依赖标记（QEMU / clang / LLVM 工具 / 外部命令 / .exe / cfg）与行号样例；
#   - 分类（Linux-ready / host toolchain / QEMU / LLVM tools / mixed / Windows-only / ignored-nightly）；
#   - 最小适配清单（文件:行，人工核对）与 Linux full v1 最小可执行定义（建议，交 Lead/主线评审）；
#   - 工具清单（Linux 需安装/预检）与风险/相对工作量。
#
# 重要：
#   - **静态扫描**：不运行 cargo/测试/QEMU/构建/VM；分类是"标记 + 人工核对"的近似，不是执行结果；
#     精确"哪些测试实际跳过/失败"必须在 Linux GHA/job 实跑后回填（本脚本不写通过）。
#   - 本脚本不修改测试/核心/CI；只写 -Json（docs/l9.5/linux-test-portability-*）。
#   - 计数来源：docs/l9.5/evidence-counts.json（Windows 快照；commit/日期写进输出；非手写）；
#     DAP 集成测试 107 在 Linux 被 `#![cfg(windows)]` 排除（Windows 快照仍计入）。
#
# 用法：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\linux-verify-portability-scan.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\linux-verify-portability-scan.ps1 -NoWrite

param(
    [string]$Json = "docs\l9.5\linux-test-portability-scan-2026-12-22.json",
    [switch]$NoWrite
)

$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch { }
$OutputEncoding = New-Object System.Text.UTF8Encoding($false)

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
    function Git-Out([string[]]$gitArgs) { try { return ((& git -C $root @gitArgs 2>$null) | Out-String).Trim() } catch { return '' } }
    function Short8([string]$s) { if (-not $s) { return '' }; $s = $s.Trim(); if ($s.Length -le 8) { return $s }; return $s.Substring(0, 8) }
    function Lines-Matching([string]$text, [string]$pattern, [int]$max = 4) {
        $out = @()
        $ln = 0
        foreach ($line in ($text -split "`r?`n")) {
            $ln++
            if ($line -match $pattern) { $out += $ln; if ($out.Count -ge $max) { break } }
        }
        return $out
    }
    function Cnt([string]$text, [string]$pattern) { return ([regex]::Matches($text, $pattern)).Count }

    $headFull = Git-Out @('rev-parse', 'HEAD')
    $headShort = Short8 $headFull
    $headDate = Git-Out @('log', '-1', '--format=%cs')
    $statusLines = @()
    try { $statusLines = @(& git -C $root status --porcelain 2>$null) } catch { }
    $dirtyFiles = @($statusLines | Where-Object { $_ -and $_.Trim().Length -gt 0 } | ForEach-Object { $_.Trim() })
    $lockPresent = Test-Path -LiteralPath 'C:\Users\20823\Desktop\Man本地文件\ai-write.lock'
    $gateRunning = $false
    try { $gateRunning = @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object { $_.Name -eq 'cargo.exe' -or ($_.CommandLine -and $_.CommandLine -match 'check\.(cmd|ps1)') }).Count -gt 0 } catch { }

    $counts = Read-JsonFile 'docs\l9.5\evidence-counts.json'
    $binCounts = @{}
    if ($counts) {
        foreach ($p in $counts.bins.PSObject.Properties) { $binCounts[$p.Name] = [ordered]@{ tests = $p.Value.tests; ignored = $p.Value.ignored } }
    }

    # ---- marker patterns ----
    $pQemu = 'qemu-system-[a-z0-9_]+'
    $pClang = 'Command::new\(\s*"clang"|find_tool\(\s*"clang"\)|find_clang|Command::new\(&?clang|clang\.exe'
    $pLlvm = 'llvm-(?:readobj|dwarfdump|nm|as|objcopy|objdump|readelf)'
    $pExtCmd = 'Command::new\(\s*"(?:taskkill|tasklist|powershell|cmd(?:\.exe)?|sh|kill|wsl)"'
    $pRun = '"--run"|"--freestanding"|"--boot-image"|run_in\(|run_ok\(|run_fail\(|spawn_run\(|"build"|"run"|"test"|lanc_test'
    $pDotExe = '\.exe'
    $pCfgWin = 'cfg!\(windows\)|#\[cfg\(windows\)\]|#!\[cfg\(windows\)\]'
    $pSkip = '跳过'

    # ---- curated classification overrides (manual, with reasons; line refs verified at snapshot) ----
    $overrides = @{
        'dap.rs'            = @('EXCLUDED_WINDOWS_ONLY', 'DAP 集成测试：文件首行 `#![cfg(windows)]`（L7）；`lanc dap` 非 Windows 仅返回"只支持 Windows x64"（src/dap.rs:163-168）。Linux 排除 107 tests。')
        'boot.rs'           = @('QEMU_REQUIRED', 'QEMU x86_64 + clang/ld.lld/llvm-objcopy（toolchain_ready L87-96）；缺工具跳过；`--boot-image`/`--freestanding`。')
        'cap_qemu.rs'       = @('QEMU_REQUIRED', 'QEMU x86_64；缺 QEMU 跳过。')
        'fp_context.rs'     = @('QEMU_REQUIRED', 'QEMU x86_64；缺 QEMU 跳过。')
        'interrupts.rs'     = @('QEMU_REQUIRED', 'QEMU x86_64；缺 QEMU 跳过。')
        'isr_async.rs'      = @('QEMU_REQUIRED', 'QEMU x86_64；缺 QEMU 跳过。')
        'isr_shared.rs'     = @('QEMU_REQUIRED', 'QEMU x86_64；缺 QEMU 跳过。')
        'mans_lib.rs'       = @('QEMU_REQUIRED', 'QEMU x86_64；缺 QEMU 跳过。')
        'qemu.rs'           = @('QEMU_REQUIRED', 'QEMU x86_64；缺 QEMU 跳过（L17-18 明示不假装）。')
        'shared.rs'         = @('QEMU_REQUIRED', 'QEMU x86_64；缺 QEMU 跳过。')
        'shared_enum.rs'    = @('QEMU_REQUIRED', 'QEMU x86_64；缺 QEMU 跳过。')
        'target32_heap.rs'  = @('QEMU_REQUIRED', 'QEMU riscv32；缺 QEMU 跳过；clang/ld.lld 交叉。')
        'target32_layout.rs'= @('QEMU_REQUIRED', 'QEMU riscv32；缺 QEMU 跳过。')
        'usermode.rs'       = @('QEMU_REQUIRED', 'QEMU x86_64 + 可选 llvm-as；缺 QEMU 跳过。')
        'user_addr_limit_32.rs' = @('QEMU_REQUIRED', 'QEMU riscv32；缺 QEMU 跳过。')
        'symbols.rs'        = @('LLVM_TOOLS_REQUIRED', 'llvm-nm / llvm-readelf（缺则跳过，L101/114）；`--freestanding --kernel-only` ELF。')
        'checks.rs'         = @('MIXED_ADAPT', '混合：385 tests（1 ignored）；纯 check/emit + host run(--run/build) + QEMU 多目标 + LLVM 工具 + PE/UEFI/OVMF + 硬编码 .exe；需少量适配/门控（见 adaptations）。')
        'cli.rs'            = @('MIXED_ADAPT', '混合：65 tests；大量已用 cfg!(windows) 区分产物名；剩余 demo.exe 断言（L1896-1907）、bin/lanc.exe 拷贝（L1559/1671）、可选 llvm-readelf/llvm-objdump（缺则跳过）。')
        'conformance.rs'    = @('MIXED_ADAPT', '15 tests；Man↔C 差分（clang）、QEMU 目标机（aarch64/riscv64/riscv32）、host/freestanding 可复现；`-g` 可复现仅 Windows（L1537 跳过）；缺 clang/QEMU 跳过。')
        'real_bench.rs'     = @('MIXED_ADAPT', '5 tests；host run + 可选 clang C 基线（find_clang L40-60，PATH 兜底）；临时 `.exe` 名（ELF 可执行）；读 Windows RSS 报告契约（非 Linux RSS 证据）。')
        'test_cmd.rs'       = @('HOST_TOOLCHAIN_REQUIRED', '26 tests；`lanc test` 编译/运行宿主产物 → 需 clang+ld.lld；无 .exe/PE 断言；预期 Linux-ready（需实跑验证）。')
        'fuzz_h1.rs'        = @('IGNORED_NIGHTLY', '2 tests 均 #[ignore]（H1 长跑；由 check.ps1/夜间单独驱动）。')
        'fuzz_h2.rs'        = @('IGNORED_NIGHTLY', '2 tests 均 #[ignore]（H2 夜间；用 clang 做 C 对照）。')
        'stress_h3.rs'      = @('IGNORED_NIGHTLY', '1 test #[ignore]（H3 压测；夜间/发布前）。')
        'lsp.rs'            = @('LINUX_READY_NO_TOOLS', '8 tests；`lanc lsp` stdio 协议（无链接器/QEMU 依赖）。')
        'miscompile_probes.rs' = @('LINUX_READY_NO_TOOLS', '8 tests；--check/--emit-ir/--emit-mir + 运行？无外部工具标记（如需 host run 则需 clang）。')
        'atomics.rs'        = @('LINUX_READY_NO_TOOLS', '5 tests；IR/asm 形状断言（无外部工具标记）。')
    }
    $qemuFiles = @('boot.rs','cap_qemu.rs','fp_context.rs','interrupts.rs','isr_async.rs','isr_shared.rs','mans_lib.rs','qemu.rs','shared.rs','shared_enum.rs','target32_heap.rs','target32_layout.rs','usermode.rs','user_addr_limit_32.rs')

    $lancRows = @()
    $lancDir = Join-Path $root 'crates\lanc\tests'
    $lancFiles = @(Get-ChildItem -LiteralPath $lancDir -File -Filter '*.rs' | Sort-Object Name)
    foreach ($f in $lancFiles) {
        $text = Get-Content -LiteralPath $f.FullName -Raw -Encoding UTF8
        $binKey = 'lanc/' + $f.BaseName
        $tests = $null; $ignored = $null; $countSrc = 'regex'
        if ($binCounts.ContainsKey($binKey)) { $tests = $binCounts[$binKey].tests; $ignored = $binCounts[$binKey].ignored; $countSrc = 'evidence-counts' }
        if ($null -eq $tests) { $tests = Cnt $text '#\[test\]'; $ignored = Cnt $text '#\[ignore' }
        $markers = [ordered]@{
            qemu      = Cnt $text $pQemu
            clang     = Cnt $text $pClang
            llvm_tool = Cnt $text $pLlvm
            ext_cmd   = Cnt $text $pExtCmd
            run_build = Cnt $text $pRun
            dot_exe   = Cnt $text $pDotExe
            cfg_win   = Cnt $text $pCfgWin
            skip_mentions = Cnt $text $pSkip
        }
        $class = ''; $reason = ''
        if ($overrides.ContainsKey($f.Name)) { $class = $overrides[$f.Name][0]; $reason = $overrides[$f.Name][1] }
        elseif ($qemuFiles -contains $f.Name) { $class = 'QEMU_REQUIRED'; $reason = 'QEMU 目标机测试；缺 QEMU 跳过。' }
        elseif ($markers.run_build -gt 0 -or $markers.clang -gt 0) { $class = 'HOST_TOOLCHAIN_REQUIRED'; $reason = '需 host 链接/运行（clang+ld.lld）或 clang 对照；Linux 需工具链。' }
        else { $class = 'LINUX_READY_NO_TOOLS'; $reason = '仅 --check/--emit/pure 断言；无外部工具标记。' }
        $lancRows += [ordered]@{
            file = $f.Name; class = $class; class_reason = $reason
            tests = $tests; ignored = $ignored; count_source = $countSrc
            markers = $markers
            lines = [ordered]@{
                qemu = Lines-Matching $text $pQemu 3
                clang = Lines-Matching $text $pClang 3
                llvm_tool = Lines-Matching $text $pLlvm 3
                ext_cmd = Lines-Matching $text $pExtCmd 3
                dot_exe = Lines-Matching $text $pDotExe 4
                cfg_win = Lines-Matching $text $pCfgWin 3
                skip = Lines-Matching $text $pSkip 3
            }
        }
    }

    # ---- other crate integration tests ----
    $otherRows = @()
    $specialOther = @{
        'l-types/tests/layout.rs'     = @('LINUX_READY_WITH_OPTIONAL_TOOLS', '含 clang 交叉校验（缺 clang 跳过；L428/472/479）；其余 pure；Linux 有 clang 即可。')
        'l-codegen-llvm/tests/drop.rs'= @('LINUX_READY_WITH_OPTIONAL_TOOLS', '含 llvm-as 校验（缺则跳过）；其余 pure。')
        'l-codegen-llvm/tests/emit.rs'= @('LINUX_READY_WITH_OPTIONAL_TOOLS', '含 llvm-as 校验（缺则跳过）；其余 pure。')
        'l-codegen-llvm/tests/oom.rs' = @('LINUX_READY_WITH_OPTIONAL_TOOLS', '含 llvm-as 校验（缺则跳过）；其余 pure。')
        'manc/tests/audit.rs'         = @('LINUX_READY_WITH_OPTIONAL_TOOLS', '旧原型 manc：含 llvm-as 校验（缺则跳过）；`.exe` 仅临时产物名。')
        'manc/tests/cli.rs'           = @('LINUX_READY_WITH_OPTIONAL_TOOLS', '旧原型 manc：clang 可选（缺则跳过）；`.exe` 临时 ELF 名可执行；`cargo test --workspace` 会包含（legacy）。')
        'man-lsp/tests/protocol.rs'   = @('LINUX_READY_NO_TOOLS', 'spawn `man-lsp` 二进制；无外部工具。')
    }
    foreach ($c in @('l-borrow','l-codegen-llvm','l-frontend','l-hir','l-mir','l-types','manc','man-codegen-llvm','man-frontend','man-lsp','man-sema')) {
        $d = Join-Path $root "crates\$c\tests"
        if (-not (Test-Path -LiteralPath $d)) { continue }
        foreach ($f in @(Get-ChildItem -LiteralPath $d -File -Filter '*.rs' | Sort-Object Name)) {
            $text = Get-Content -LiteralPath $f.FullName -Raw -Encoding UTF8
            $rel = "crates/$c/tests/$($f.Name)"
            $binKey = "$c/$($f.BaseName)"
            $tests = $null; $ignored = $null; $countSrc = 'regex'
            if ($binCounts.ContainsKey($binKey)) { $tests = $binCounts[$binKey].tests; $ignored = $binCounts[$binKey].ignored; $countSrc = 'evidence-counts' }
            if ($null -eq $tests) { $tests = Cnt $text '#\[test\]'; $ignored = Cnt $text '#\[ignore' }
            $class = 'LINUX_READY_NO_TOOLS'; $reason = '纯 Rust/无外部工具标记。'
            if ($specialOther.ContainsKey($rel)) { $class = $specialOther[$rel][0]; $reason = $specialOther[$rel][1] }
            elseif ((Cnt $text 'Command::new|clang|llvm-') -gt 0) { $class = 'LINUX_READY_WITH_OPTIONAL_TOOLS'; $reason = '含外部工具调用（需核对跳过/适配）；Linux 通常可用。' }
            $otherRows += [ordered]@{ file = $rel; class = $class; class_reason = $reason; tests = $tests; ignored = $ignored; count_source = $countSrc; markers = [ordered]@{ clang = (Cnt $text 'clang'); llvm_tool = (Cnt $text $pLlvm); ext_cmd = (Cnt $text $pExtCmd); dot_exe = (Cnt $text $pDotExe) }; lines = [ordered]@{ clang = Lines-Matching $text 'clang' 3; llvm_tool = Lines-Matching $text $pLlvm 3 } }
        }
    }

    # ---- unit tests (bin/lib) ----
    $srcFiles = @(Get-ChildItem -LiteralPath (Join-Path $root 'crates\lanc\src') -File -Filter '*.rs')
    $srcRows = @()
    foreach ($f in ($srcFiles | Sort-Object Name)) {
        $text = Get-Content -LiteralPath $f.FullName -Raw -Encoding UTF8
        $realTests = 0
        $lines = $text -split "`r?`n"
        foreach ($l in $lines) { if ($l -match '^\s*#\[test\]\s*$') { $realTests++ } }
        $srcRows += [ordered]@{ file = "crates/lanc/src/$($f.Name)"; tests = $realTests; cfg_windows = (Cnt $text 'cfg\(windows\)'); cfg_unix = (Cnt $text 'cfg\(unix\)'); lines = $lines.Count }
    }
    $unitSummary = [ordered]@{
        lanc_bin_tests = if ($binCounts.ContainsKey('bin:lanc')) { $binCounts['bin:lanc'].tests } else { $null }
        lanc_src_tests_regex = @($srcRows | ForEach-Object { $_.tests } | Measure-Object -Sum).Sum
        dap_unit_tests = ($srcRows | Where-Object { $_.file -match 'dap\.rs' } | ForEach-Object { $_.tests })
        note = 'DAP 集成测试（tests/dap.rs, 107）已 #![cfg(windows)] 排除；src/dap.rs 19 个单测为纯 helper 测试、未引用 cfg(windows) 函数（静态核对），Linux 预计可编译；find_tool/artifact_extension 测试已用 cfg!(windows) 分支。'
        other_units = @('man-codegen-llvm/lib 79', 'man-frontend/lib 9', 'man-sema/lib 4', 'man-lsp/lib 7', 'l-types/lib 2')
    }

    # ---- tools inventory ----
    $toolDefs = @(
        @{ name = 'clang'; pattern = '(?i)\bclang\b'; why = 'lanc 宿主编译按需找到（find_tool）；Man↔C 差分/real_bench/PE 跨目标；缺则相关测试跳过。'; linux = 'LLVM 23.1.7 包自带（推荐与 Windows 同版）或 apt clang' },
        @{ name = 'ld.lld'; pattern = 'ld\.lld'; why = 'Linux/ELF 宿主链接（main.rs:1665-1668 非 Windows 用 ld.lld）；缺则宿主构建失败/跳过。'; linux = 'LLVM 23.1.7 包自带或 apt lld' },
        @{ name = 'lld-link'; pattern = 'lld-link'; why = 'UEFI PE 链接测试（checks.rs tier2_uefi_pe_link）；缺则跳过。'; linux = 'LLVM 23.1.7 包带 lld-link；apt lld 可能无 unversioned，需验证' },
        @{ name = 'llvm-as'; pattern = 'llvm-as'; why = 'IR 校验/部分测试（l-codegen-llvm、manc/audit、usermode）；缺则跳过。'; linux = 'apt llvm 可能只给版本化名；需验证或 LLVM 23.1.7 包' },
        @{ name = 'llvm-dwarfdump'; pattern = 'llvm-dwarfdump'; why = 'DWARF 断言（checks.rs 4 处）；缺则跳过。'; linux = '同上' },
        @{ name = 'llvm-readobj'; pattern = 'llvm-readobj'; why = 'PE/UEFI section 断言（checks.rs link_section/uefi）；缺则跳过。'; linux = '同上' },
        @{ name = 'llvm-readelf'; pattern = 'llvm-readelf'; why = '符号/动态依赖断言（symbols.rs、checks.rs 4196/4233、cli.rs 157）；缺则跳过。'; linux = '同上' },
        @{ name = 'llvm-nm'; pattern = 'llvm-nm'; why = '未定义符号断言（symbols.rs）；缺则跳过。'; linux = '同上' },
        @{ name = 'llvm-objcopy'; pattern = 'llvm-objcopy'; why = 'boot.rs toolchain_ready 要求（boot 镜像/内嵌）；缺则 boot 测试跳过。'; linux = '同上' },
        @{ name = 'llvm-objdump'; pattern = 'llvm-objdump'; why = '反汇编断言（cli.rs inline_asm）；缺则跳过。'; linux = '同上' },
        @{ name = 'qemu-system-x86_64'; pattern = 'qemu-system-x86_64'; why = 'x86_64 内核/ISR/Cap/用户态/UEFI 启动测试；缺则跳过。'; linux = 'apt qemu-system-x86' },
        @{ name = 'qemu-system-aarch64'; pattern = 'qemu-system-aarch64'; why = 'aarch64 目标机运行（conformance/checks）；缺则跳过。'; linux = 'apt qemu-system-arm' },
        @{ name = 'qemu-system-riscv64'; pattern = 'qemu-system-riscv64'; why = 'riscv64 目标机运行；缺则跳过。'; linux = 'apt qemu-system-misc' },
        @{ name = 'qemu-system-riscv32'; pattern = 'qemu-system-riscv32'; why = 'riscv32 目标机运行（target32/user_addr_limit_32/checks/conformance）；缺则跳过。'; linux = 'apt qemu-system-misc' },
        @{ name = 'OVMF/edk2 固件'; pattern = 'edk2|OVMF|ovmf'; why = 'UEFI 真启动测试（checks.rs tier2_uefi_boots_in_ovmf；硬编码 C:\\Program Files\\qemu\\share\\edk2-*.fd L6876-6878/6938）；Linux 需 ovmf 包/路径适配或跳过。'; linux = 'apt ovmf（/usr/share/OVMF/OVMF_CODE*.fd）+ 路径适配' },
        @{ name = 'sh / kill / taskkill'; pattern = '(?i)Command::new\(\s*"(?:taskkill|tasklist|powershell|sh|kill)"'; why = 'checks.rs 已 cfg(unix)/cfg(windows) 分支；install_sh 在 Linux 原生可用；DAP 的 tasklist/taskkill/powershell 仅在 #[cfg(windows)] 文件。'; linux = 'sh/kill 自带；DAP 不适用于 Linux' }
    )
    $tools = @()
    $allText = (@($lancRows | ForEach-Object { $_.file })) -join ','
    $lancFileTexts = @{}
    foreach ($f in $lancFiles) { $lancFileTexts[$f.Name] = Get-Content -LiteralPath $f.FullName -Raw -Encoding UTF8 }
    $otherTexts = @()
    foreach ($c in @('l-borrow','l-codegen-llvm','l-frontend','l-hir','l-mir','l-types','manc','man-codegen-llvm','man-frontend','man-lsp','man-sema')) {
        $d = Join-Path $root "crates\$c\tests"
        if (Test-Path -LiteralPath $d) { foreach ($f in @(Get-ChildItem -LiteralPath $d -File -Filter '*.rs')) { $otherTexts += (Get-Content -LiteralPath $f.FullName -Raw -Encoding UTF8) } }
    }
    $otherAll = $otherTexts -join "`n"
    foreach ($td in $toolDefs) {
        $occ = 0; $fileHits = @(); $firstLines = @()
        foreach ($fn in ($lancFileTexts.Keys | Sort-Object)) {
            $t = $lancFileTexts[$fn]
            $m = [regex]::Matches($t, $td.pattern)
            if ($m.Count -gt 0) { $occ += $m.Count; $fileHits += $fn; if ($firstLines.Count -lt 3) { foreach ($ln in (Lines-Matching $t $td.pattern 2)) { $firstLines += "${fn}:$ln" } } }
        }
        $m2 = [regex]::Matches($otherAll, $td.pattern)
        if ($m2.Count -gt 0) { $occ += $m2.Count; $fileHits += '(other-crates)' }
        $tools += [ordered]@{ name = $td.name; why = $td.why; linux = $td.linux; occurrences = $occ; files = @($fileHits | Select-Object -First 14); sample_lines = @($firstLines | Select-Object -First 5) }
    }

    # ---- curated minimal adaptations (file:line; verified at snapshot; "静态建议, 未执行") ----
    $adaptations = @(
        [ordered]@{ id = 'A-01'; file = 'crates/lanc/tests/dap.rs'; line = '7'; kind = 'EXCLUDE_ON_LINUX(ALREADY_GATED)'; detail = '`#![cfg(windows)]` 已把 107 个 DAP 集成测试排除于 Linux；`lanc dap` 非 Windows 仅返回"只支持 Windows x64"（src/dap.rs:163-168）。不新增 Linux DAP 后端（独立项目）。'; owner = '本线分析/Lead 决定；不需主线改（已门控）' },
        [ordered]@{ id = 'A-02'; file = 'crates/lanc/tests/cli.rs'; line = '1896-1907'; kind = 'ADAPT(host artifact name)'; detail = '`lanc build` 产物/输出硬编码 `target/demo.exe`/`demo.exe`；Linux 产物是 `target/demo`。建议用与 L2387/2587/2782/3317/3648/3769/4267 相同的 `if cfg!(windows) { ... } else { ... }`；或断言 `已构建` 与 host artifact。'; owner = '主线（测试）' },
        [ordered]@{ id = 'A-03'; file = 'crates/lanc/tests/checks.rs'; line = '1677-1678'; kind = 'ADAPT(host artifact name)'; detail = '`bom_in_mans_toml_lock_and_build_is_tolerated` 硬编码 `proj.join("target/demo.exe")`；Linux 应查 `target/demo`（参考 L1311-1316 已有 cfg!(windows) 写法）。'; owner = '主线（测试）' },
        [ordered]@{ id = 'A-04'; file = 'crates/lanc/tests/checks.rs'; line = '3770-3800'; kind = 'GATE_WINDOWS_ONLY / ADAPT(ELF)'; detail = '`link_section_survives_host_pe` 明确 PE 语义（用 llvm-readobj --sections 断言 .mydata）；Linux 宿主产物是 ELF。建议 `#[cfg(windows)]`（Linux 由 `link_section_survives_freestanding_elf` L3805 覆盖）；若想覆盖 Linux 宿主 ELF section 可另写/改名断言。'; owner = '主线（测试）' },
        [ordered]@{ id = 'A-05'; file = 'crates/lanc/tests/checks.rs'; line = '6789-6858'; kind = 'ADAPT_TOOLS(lld-link)'; detail = '`tier2_uefi_pe_link` 需 clang + lld-link + llvm-readobj；Linux 需 LLVM 23.1.7 包（apt lld 的 lld-link 可用性待验证）；缺则测试跳过（不失败）。建议 Linux job 用 LLVM 23.1.7 包并 preflight `lld-link`，否则接受记录为 skip。'; owner = '主线/CI' },
        [ordered]@{ id = 'A-06'; file = 'crates/lanc/tests/checks.rs'; line = '6876-6878, 6938'; kind = 'ADAPT_PATH(OVMF) / SKIP'; detail = '`tier2_uefi_boots_in_ovmf` 硬编码 `C:\\Program Files\\qemu\\share\\edk2-x86_64-code.fd` / `edk2-i386-vars.fd` 与 pflash Windows 路径；Linux 应探测 `OVMF_CODE*`/`OVMF_VARS*`（apt ovmf，`/usr/share/OVMF/`）或 env，找不到则跳过。可先标 Linux skip（Windows gate 已覆盖）。'; owner = '主线（测试）' },
        [ordered]@{ id = 'A-07'; file = 'crates/lanc/tests/conformance.rs'; line = '1537-1540'; kind = 'SKIP_ON_LINUX(ALREADY_HANDLED)'; detail = '`host_debug_executable_build_is_reproducible` 非 Windows 已显式跳过（仅 Windows `/debug:dwarf` 口径）；Linux ELF `-g` 可复现可作为 Phase 2 扩展（非 v1 阻断）。'; owner = '本线分析；无需改（已跳过）' },
        [ordered]@{ id = 'A-08'; file = 'crates/lanc/tests/conformance.rs'; line = '1482-1530, 1591-1660'; kind = 'VALIDATE_ON_LINUX'; detail = '`host_executable_build_is_reproducible` / `freestanding_kernel_build_is_reproducible`：Linux 产物是 ELF；需实跑确认两次构建逐字节一致（ld.lld 默认确定性）；失败则按平台分支/加 `-Wl,--build-id=none`? 实测后定，勿未跑先改。'; owner = '主线（首跑后决定）' },
        [ordered]@{ id = 'A-09'; file = 'crates/lanc/tests/checks.rs'; line = '14286, 14534'; kind = 'WINDOWS_ONLY_TESTS(ALREADY_GATED)'; detail = 'Windows 大小写不敏感/重复条目测试已 `#[cfg(windows)]`；Linux 大小写敏感保持原样。'; owner = '无需改' },
        [ordered]@{ id = 'A-10'; file = 'crates/lanc/tests/checks.rs'; line = '2036-2093, 13724-13728'; kind = 'VALIDATE_ON_LINUX(bin/lanc.exe copy)'; detail = '`doctor` D16 便携布局测试把当前 lanc 拷为 `bin/lanc.exe` 并以之运行；Linux 上为 ELF 命名 `.exe`（可执行，D16 把当前 exe 排除）；预计可用，需首跑确认；若不稳可改为 host 名 `bin/lanc`。'; owner = '主线（首跑确认）' },
        [ordered]@{ id = 'A-11'; file = 'crates/lanc/src/main.rs'; line = '1665-1668, 1683'; kind = 'VALIDATE_ON_LINUX(host link)'; detail = '非 Windows 宿主链接走 `ld.lld`；源码注释明说"Linux 宿主链接走 ld.lld；本轮未在 Linux 实测，登记 GAP-25 后续"（L1683）。Linux CI 现有 `lanc build`+hello smoke 为历史绿灯（Linux job）；`-g`/freestanding/target32/`--emit-asm` 等路径需 spike 实跑验证。'; owner = '主线（spike 首跑）' },
        [ordered]@{ id = 'A-12'; file = 'crates/lanc/tests/checks.rs'; line = '2275-2370'; kind = 'LINUX_READY(install.sh)'; detail = '`install_sh_installs_and_uninstalls` 在 Linux 原生有 `sh` → 更直接可用（Windows 走 Git sh）；断言为安装器机制；预计 Linux 通过，首跑确认。'; owner = '主线（首跑确认）' },
        [ordered]@{ id = 'A-13'; file = 'crates/lanc/tests/checks.rs'; line = '5581'; kind = 'IGNORED_TEST(ALREADY)'; detail = '`global_address_is_valid_at_runtime` 为 `#[ignore]`（单字节串口断言，由 check.ps1 串行跑）；Linux 默认 `cargo test --workspace` 不计；需在 Linux full 额外步骤复跑（同 Windows gate 做法）。'; owner = 'CI 脚本（主线/Lead）' },
        [ordered]@{ id = 'A-14'; file = 'crates/lanc/tests/*'; line = 'skip guards'; kind = 'SKIP_AUDIT'; detail = '大量测试在缺 QEMU/LLVM 工具/`sh`/`clang` 时 `eprintln!("跳过：…")` 并 return（不失败）。Linux full job 必须 **preflight 工具存在** 并 **统计/上报跳过**，否则"绿"可能掩盖关键覆盖缺失（如 QEMU/LLVM 工具未装）。'; owner = 'CI 脚本 + 本线审计' }
    )

    # ---- minimal Linux full definition ----
    $linuxFull = [ordered]@{
        status = 'PROPOSAL (未执行；交 Lead/主线评审；本线不跑 cargo/构建/QEMU)'
        v1_definition = @(
            '触发：候选 commit C（绑定 commit/run id）；环境：ubuntu-latest（x64）+ Rust 1.100.1 固定 + LLVM 23.1.7（推荐同 Windows 版，含 clang/ld.lld/lld-link/llvm-as/llvm-dwarfdump/llvm-readobj/llvm-readelf/llvm-nm/llvm-objcopy/llvm-objdump）+ QEMU（x86_64/aarch64/riscv64/riscv32）+ ovmf（可选，UEFI 真启动）',
            'preflight（fail-fast，缺关键工具即失败，不静默跳过）：command -v clang ld.lld llvm-as llvm-dwarfdump llvm-readobj llvm-readelf llvm-nm llvm-objcopy llvm-objdump qemu-system-x86_64 qemu-system-aarch64 qemu-system-riscv64 qemu-system-riscv32；lld-link/ovmf 若要求 UEFI 覆盖则必装，否则记录 expected skip',
            '主体：cargo test --workspace --no-fail-fast（默认测试；DAP 集成 107 已由 #![cfg(windows)] 排除；fuzz_h1/h2/stress_h3 为 #[ignore] 不进默认）',
            'Linux full 附加步骤（与 Windows gate 对齐的最小集）：(a) 串行/显式复跑 checks.rs 的 ignored 测试 global_address_is_valid_at_runtime（需 QEMU）；(b) H1 结构 fuzz（MAN_FUZZ_CASES/MAN_H1_CASES 小档或 full 由 Lead 定）；(c) H2 差分小档/夜间；H3 夜间/发布前',
            '证据：job 日志 + test summary + skipped/`跳过` 计数 + 工具版本 + commit；上传 artifact；作为 GAP-25/L-01 的 Linux 宿主原生全量证据（不等于真机/clean VM/Fedora/arm64）'
        )
        v1_must_adapt = @('A-02 cli.rs demo.exe（L1896-1907）', 'A-03 checks.rs BOM demo.exe（L1677-1678）', 'A-04 link_section_survives_host_pe 门控（L3770-3800）', 'A-05/A-06 UEFI 测试工具/OVMF 路径（可先 skip）', 'A-14 跳过计数/工具 preflight（CI 脚本）')
        v1_verify_first = @('是否能在 Linux 编译通过（尤其 tests 中 cfg 门控/未用 import/`dap` 单测）——需实跑首轮', 'host link/`--run`/`-g`/freestanding/target32 在 Linux 上是否与 Windows 行为一致（A-08/A-10/A-11）', 'QEMU TCG（GHA 无 KVM）下固定超时是否稳定', 'LLVM 工具版本/名称（apt vs 23.1.7 包）')
        phase2 = @('Linux ELF `-g` 可复现扩展（A-07 之外的 `-g` 断言）', 'Linux 上 fmt/clippy（与 Windows gate 对齐；D91 质量门可选）', 'H2/H3 夜间、conformance 报告在 Linux 的工件化', 'OVMF UEFI 真启动 Linux 适配（A-06）', 'Windows 专属测试的 Linux 等价覆盖（PE→ELF link_section 等）')
        out_of_scope = @('Linux DAP 后端（`lanc dap` 需 ptrace 后端；Windows-only by design；107 tests 排除）', 'PE/MSVC/PDB/`/Brepro`/`/debug` 专属断言（Windows gate 覆盖；Linux 不重复）', '真机/干净 VM/Fedora/RHEL/离线/Windows arm64/target 包 §18.4b（ENV_BLOCKED；另见环境清单）', 'macOS host（非目标）；多机/多核性能（E-10）')
        acceptance_for_L01 = @('Linux full job 在候选 commit C 上绿；记录 skipped 数（DAP 107 为预期的 cfg 排除；其他 skip 必须有工具/环境原因且不掩盖关键项）', 'preflight 确保关键工具存在（无静默 skip）；`跳过` 行归档', '独立评审/Lead 核对；GAP-25 其余项（H2/H3 长期/parser 等价/真机/独立评审）另行关闭', '在通过前：Linux 全量保持"未执行/未通过"；GAP-25 仍 PARTIAL')
    }

    $risks = @(
        [ordered]@{ id = 'R-01'; risk = '测试集在 Linux 上可能编译失败（cfg/未用符号/未用 import；`cargo test` 编译所有 tests）'; severity = '高'; mitigation = '先跑 `cargo test --workspace --no-run`（或直接首轮）定位；预计少量 cfg/警告；不改语义'; owner = '主线' },
        [ordered]@{ id = 'R-02'; risk = 'QEMU 在 GHA 无 KVM（TCG）→ 启动/等待耗时、固定超时（几秒~15s）可能 flaky/fail'; severity = '高'; mitigation = '首跑测耗时；必要时 QEMU 测试单独 job/加 timeout/降低并发（--test-threads）；先记录实测，不预设改超时'; owner = '主线 + CI' },
        [ordered]@{ id = 'R-03'; risk = 'LLVM 工具/版本差异：Windows 用 LLVM 23.1.7；Ubuntu apt 可能给 18/19 且 unversioned 工具（llvm-as/llvm-readobj…）缺失或行为差异'; severity = '高'; mitigation = '**优先用 LLVM 23.1.7 Linux 包**（与 release/Windows 同版，~2GB；候选可缓存/自托管 runner）；或 apt 后验证 unversioned 工具并 preflight；工具缺失=失败或显式 expected skip'; owner = '主线/Lead' },
        [ordered]@{ id = 'R-04'; risk = '宿主链接路径（ld.lld）在 Linux 未实测：`-g`/freestanding/target32/UEFI PE/`--emit-asm`/target32 ABI 等'; severity = '中–高'; mitigation = 'spike 首跑 conformance/boot/symbols/target32；失败项按平台分支/修复；Windows gate 不退化'; owner = '主线' },
        [ordered]@{ id = 'R-05'; risk = '硬编码 `.exe`/PE/OVMF 路径（A-02..A-06）导致少数测试在 Linux 失败或跳过'; severity = '中'; mitigation = '按 adaptations 适配/门控；PE/UEFI 测试可先 Linux skip（Windows 覆盖）；OVMF 路径探测或 skip'; owner = '主线（测试）' },
        [ordered]@{ id = 'R-06'; risk = '"绿"掩盖跳过：缺 QEMU/LLVM 工具时测试 eprintln 跳过仍 pass'; severity = '中–高'; mitigation = 'preflight 工具 + 统计 `跳过` 行 + 明确 expected skip 清单（DAP 107、-g debug 1、UEFI if 缺 OVMF 等）；报告中列明'; owner = 'CI + 本线审计' },
        [ordered]@{ id = 'R-07'; risk = '旧原型 crates（manc/man-*）在 Linux 上的失败/差异（`manc` clang/llvm-as 可选；`.exe` 临时 ELF 名）'; severity = '低–中'; mitigation = '随 `cargo test --workspace` 纳入；首跑确认；若 legacy 专用问题失败，Lead 决定适配或单独 job/排除（需记录，不静默）'; owner = '主线/Lead' },
        [ordered]@{ id = 'R-08'; risk = '测试并发/临时目录/进程清理在 Linux 的差异（checks 的 sweep、install_sh、kill 进程组、`%TEMP%` vs `/tmp`）'; severity = '中'; mitigation = 'checks.rs 已有 cfg(unix) 进程组/`kill` 分支；首跑确认；超时/孤儿由测试自身+CI 处理'; owner = '主线' },
        [ordered]@{ id = 'R-09'; risk = '时间/成本：Linux full + QEMU TCG 的 job 时长可能 > Windows gate；H2/H3 夜间另计'; severity = '中'; mitigation = '先测时长；拆 job（纯 Rust / host-run / QEMU）/缓存 cargo；nightly 独立 workflow（CI-R1）；不塞主线门'; owner = 'Lead/主线' },
        [ordered]@{ id = 'R-10'; risk = '把 Linux full 绿当作 GAP-25 全关/1.0 完成/真机全验'; severity = '高（口径）'; mitigation = 'Linux full 仅 Linux 宿主证据；GAP-25 其余项与 GL-11d 真机/clean VM/Fedora/arm64 另行；GAP-25 P0 仍按实际状态；不写已通过/已发布'; owner = 'Lead/本线' }
    )
    $effort = @(
        [ordered]@{ item = 'DAP 排除（已 cfg）+ 确认'; size = 'S（已具备；无需改）' },
        [ordered]@{ item = 'A-02/A-03 host artifact name（cli/checks 各 1 处）'; size = 'S（约 0.5–1h 含回归）' },
        [ordered]@{ item = 'A-04 PE 测试门控 + A-05/A-06 UEFI 工具/OVMF 适配或 skip'; size = 'S–M（1–3h）' },
        [ordered]@{ item = 'A-14 工具 preflight/跳过统计 + Linux full job（YAML/脚本）'; size = 'S–M（1–3h；CI 由主线/Lead）' },
        [ordered]@{ item = '首轮实跑 + 修 Linux 专属失败（编译/路径/时序/QEMU/工具）'; size = 'M–L（未知，需实跑；预计数轮迭代；不写工期承诺）' },
        [ordered]@{ item = 'Linux DAP ptrace 后端 / PE 等价覆盖 / 夜间 H2/H3 全量'; size = 'L / 独立项目 / 分阶段（不在 v1）' }
    )

    $lancClass = [ordered]@{}
    foreach ($r in $lancRows) { if (-not $lancClass.Contains($r.class)) { $lancClass[$r.class] = [ordered]@{ files = 0; tests = 0 } }; $lancClass[$r.class].files++; if ($r.tests) { $lancClass[$r.class].tests += [int]$r.tests } }
    $otherClass = [ordered]@{}
    foreach ($r in $otherRows) { if (-not $otherClass.Contains($r.class)) { $otherClass[$r.class] = [ordered]@{ files = 0; tests = 0 } }; $otherClass[$r.class].files++; if ($r.tests) { $otherClass[$r.class].tests += [int]$r.tests } }
    $lancTotalTests = 0; foreach ($r in $lancRows) { if ($r.tests) { $lancTotalTests += [int]$r.tests } }
    $otherTotalTests = 0; foreach ($r in $otherRows) { if ($r.tests) { $otherTotalTests += [int]$r.tests } }

    $doc = [ordered]@{
        schema       = 'man-linux-test-portability/v1'
        generated_at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK')
        tool         = 'scripts/linux-verify-portability-scan.ps1'
        basis        = '只读静态扫描（标记 + 人工核对分类）：未运行 cargo/测试/QEMU/构建/VM；分类/适配建议需 Linux 实跑验证；不写通过'
        snapshot     = [ordered]@{ head = $headFull; head_short = $headShort; head_date = $headDate; dirty_count = $dirtyFiles.Count; dirty_files = $dirtyFiles; window = [ordered]@{ lock_present = $lockPresent; gate_running = $gateRunning }; test_counts_source = if ($counts) { "docs/l9.5/evidence-counts.json commit=$(Short8 ([string]$counts.commit)) generated=$($counts.generated_at) totals.tests=$($counts.totals.tests) ignored=$($counts.totals.ignored)" } else { 'evidence-counts.json missing -> regex counts' } }
        summary      = [ordered]@{
            lanc_test_files = $lancRows.Count
            lanc_tests_total = $lancTotalTests
            other_crate_test_files = $otherRows.Count
            other_crate_tests_total = $otherTotalTests
            lanc_classes = $lancClass
            other_crate_classes = $otherClass
            dap_windows_only_tests = if ($binCounts.ContainsKey('lanc/dap')) { $binCounts['lanc/dap'].tests } else { $null }
            ignored_default = if ($counts) { $counts.totals.ignored } else { $null }
            note = 'tests 数为 evidence-counts 快照（Windows；含 DAP 107）；Linux 上 DAP 集成 0（cfg）；fuzz/stress 为 #[ignore]；实际 Linux 运行数/跳过数需实跑回填'
        }
        lanc_tests   = $lancRows
        other_tests  = $otherRows
        unit_tests   = $unitSummary
        src_files    = $srcRows
        tools        = $tools
        adaptations  = $adaptations
        linux_full   = $linuxFull
        risks        = $risks
        effort       = $effort
        out_of_scope_notes = @('本扫描不改测试/核心/CI；适配由主线实施、CI 由主线/Lead 实施；本线提供分类与最小方案。', 'DAP 后端/真机/clean VM/Fedora/离线/arm64/target 包不在 Linux full v1；环境仍 ENV_BLOCKED。', 'Linux full 通过 ≠ Gate-L 通过/1.0 完成/发布；GAP-25 P0 不得 waiver。')
        related      = [ordered]@{ spike_doc = 'docs/l9.5/linux-test-portability-spike-2026-12-22.md'; ci_recs = 'docs/l9.5/ci-gap-recommendations-2026-12-22.md'; env_decision = 'docs/l9.5/env-audit-and-ci-decision-2026-12-22.md'; evidence_index = 'docs/l9.5/verify-evidence-package-index-2026-12-22.md'; requests_p3 = 'docs/l9.5/parallel-verify-requests-p3-2026-12-22.md' }
    }

    if (-not $NoWrite) {
        $outPath = if ([System.IO.Path]::IsPathRooted($Json)) { $Json } else { Join-Path $root $Json }
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $outPath) | Out-Null
        [IO.File]::WriteAllText($outPath, ($doc | ConvertTo-Json -Depth 12), (New-Object System.Text.UTF8Encoding($false)))
        Write-Host "json: $outPath"
    }

    Write-Host ("LINUX PORTABILITY SCAN (static only; no cargo/QEMU/VM run) head={0} dirty={1}" -f $headShort, $dirtyFiles.Count)
    Write-Host ("lanc tests: files={0} tests={1}; other crate tests: files={2} tests={3}" -f $lancRows.Count, $lancTotalTests, $otherRows.Count, $otherTotalTests)
    Write-Host ("lanc classes: {0}" -f (($lancClass.Keys | ForEach-Object { "$_=$($lancClass[$_].files)f/$($lancClass[$_].tests)t" }) -join ' | '))
    Write-Host ("other classes: {0}" -f (($otherClass.Keys | ForEach-Object { "$_=$($otherClass[$_].files)f/$($otherClass[$_].tests)t" }) -join ' | '))
    exit 0
} finally {
    Pop-Location
}
