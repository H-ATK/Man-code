# GAP-25 第八刀 / GL-11j：证据计数自动核对（`evidence-counts.ps1` + 快照 + `check.ps1` 步骤）+ conformance 报告重生成（R19 期 → B2-R1）+ release 编译器真实负载基准 + CI R22 核对

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R1（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重新开 40 轮 B2 R1–R40、每轮结束自动下一轮）；旧台账 `mainline-40-rounds-2026-12-20.md`（R1–R22，终止保留历史）。
> 前置：R20/R21 真实负载基准与真中位；R21 独立评审建议（逐二进制计数自动核对 / conformance 报告重生成 / release 编译器基准）；R22 收口 `44a02eb`。
> 诊断码仍 **102**；内建名仍 **32** 行；无新诊断码/新内建；**无新 Rust 测试**（本轮 = 证据/工具/基准重采；测试数仍 **1655**）。

## 1. 背景（B2-R1 前）

- R21 独立评审（P2）指出：R13–R20 证据/台账/HANDOFF/manifest 的**逐二进制计数是人工摘录** → 系统性写错（`replace_drop` 3→2、`hashmap` 3→4 等）；建议「用 `cargo test -- --list` 生成计数，并加检查让证据声明与实测一致；否则别引用逐二进制计数」。R21 做了人工勘误（21 文件）并写下规则，但**没有自动检查** → 仍可能复发。
- `docs/l9.5/conformance-report.json` 仍是 R19 期（`generated_at 2026-12-20T13:59:50` / commit `5b85d68`），不含 R20–R22 新增测试（`real_bench` 4、`init_flow` 5、`target32_layout` 3…）与 grammar 65/65 规则样本（5 测试/77 样本）。
- 真实负载基准（`real-bench-report.json`）是 R21 用 `target\debug\lanc.exe` 跑的；评审建议「记录/使用 release 编译器基准」；release 编译器（`cargo build --release -p lanc`）此前未用于基准。
- CI R22（`44a02eb`）ci/release 在 R22 收口时仍 queued，B2 起点需核对。

## 2. 证据计数自动核对（`scripts/evidence-counts.ps1` + `docs/l9.5/evidence-counts.json` + `check.ps1` 步骤）

- **发现（实测）**：
  - `cargo metadata --no-deps` 共 **123** 个可测目标（115 `test` + 5 有测试的 `lib` + 3 `bin`）；逐个 `cargo test -p <pkg> <target> -- --list` 实测：**tests=1659、ignored=6、cargo-passed=1653**。
  - ignored 6 = `checks` 1（`global_address_is_valid_at_runtime`）+ `fuzz_h1` 2 + `fuzz_h2` 2 + `stress_h3` 1。
  - **门 passed 口径**：`check.ps1` 在 `cargo test --quiet` 之外**显式再跑 2 个 ignored 测试**（QEMU boot smoke `checks::global_address_is_valid_at_runtime`、`fuzz_h1_structural_smoke`）→ 门 passed = 1653 + 2 = **1655**（= manifest.tests ✓；ignored 6）。
  - 抽样核对（与门日志一致）：`checks` 384（383 passed + 1 ignored）、`cli` 64、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15、`real_bench` 4、`init_flow` 5、`target32_layout` 3、`hashmap` 4、`box_heap` 5、`grammar_contract` 5（l-frontend）、`bin:lanc` 68、`lib:man-codegen-llvm` 79、`fuzz_h1` 2/ignored 2、`fuzz_h2` 2/ignored 2、`stress_h3` 1/ignored 1。
- **脚本**（`scripts/evidence-counts.ps1`；UTF-8 BOM + `Parser::ParseFile` 0 错）：
  - `-Update`：`cargo metadata --no-deps` 发现全部 test/lib/bin 目标（**键 = `pkg/name`**、`pkg/lib:pkg`、`pkg/bin:name`——旧手写枚举漏 `bin:lanc` 且跨包同名覆盖 → 123 bins 正确）；逐个 `--list` 计 tests；源码 `^#[ignore` 行数 = ignored；写快照 `docs/l9.5/evidence-counts.json`（`totals: tests/ignored/cargo_passed/gate_expected/explicit_ignored_reruns`）。
  - `-CheckOnly`（不跑 cargo；`check.ps1` 用）：① `manifest.tests` 必须 == 门预期（`cargo_passed + 2`）；② 核对「当前轮」逐二进制声明：B2 台账**最后一行** + `-Files` 指定证据文件：`` `bin` N ``（N=tests 或 passed）或 `` `bin` N/M ignored ``（N=passed、M=ignored、N+M=tests）；别名：lanc 测试二进制裸名优先、非 lanc 裸名仅不冲突时、也接受 `pkg/name`、`lib:`/`bin:`；不匹配 → 列明细 exit 1。历史行/历史证据不检（逐二进制计数是**当轮快照**）。
  - **坑/过程**：① `$ErrorActionPreference='Stop'` + `cargo` 进度写 stderr → `2>$null` 触发 NativeCommandError → 改 `'Continue'` + `*>` 临时文件收输出（$LASTEXITCODE 更可靠）；② 手写枚举漏 `bin:lanc`、跨包同名（`manc`/`lanc` 的 `cli`）覆盖 → 改 `cargo metadata` + `pkg/name` 键；③ `cargo test -- --list` **包含** ignored 测试（不是只列可跑项）；④ 门总数 ≠ tests - ignored（差 2 = check.ps1 显式重跑的两个 ignored）→ 脚本写死 `explicit_ignored_reruns=2` 并在 note 说明；⑤ `checks` 的 `#[ignore]` 行只有 1 个真属性（`L7331` 是文档注释里的 `` `#[ignore]` `` 文本，正则 `^#[ignore` 不误计）。
- **`scripts/check.ps1`**：新增 `Step 'evidence counts (claims vs snapshot)' { powershell ... evidence-counts.ps1 -CheckOnly }`（快、不跑 cargo；ASCII-only 保持；ParseFile 0 错）；本地 `-CheckOnly` → `EVIDENCE COUNTS OK`。
- **快照** `docs/l9.5/evidence-counts.json`：`schema man-evidence-counts/v1`；`bins=123`、`tests=1659`、`ignored=6`、`cargo_passed=1653`、`gate_expected=1655`、`commit=4dd21e9`（R1 代码提交）。
- **门禁影响**：`check.cmd` 多一个 ~1s 步骤；R1 为**非 P0**（仅脚本/证据/基准/文档；无编译器代码改动）→ 按 D91 本地走快速 precheck + 定向（见 §5），CI 跑完整门（含新步骤）。

## 3. conformance 报告重生成（`docs/l9.5/conformance-report.json`）

- 运行 `scripts/conformance-report.ps1`（**286.2s**；exit 0）；报告 `commit = 4dd21e9`（B2-R1 代码提交），`generated_at` 2026-12-20 22:0x。
- 结果（全绿）：conformance **15 passed / 0 failed**（274.65s；positive **108** / negative **118** / target_runs **15** / stdout_diff **8** / diff_exit **12** / generated_diff **6** / opt_levels **5**）；系统分组 **226/226**（capability 10、concurrency 39、borrow 20、abi 4、pattern 6、control 23、aggregate 49、tooling 19、type 56）；`linux_elf_repro` present=true/equal=true/smoke_ok=true；miscompile_probes **8 passed**（6.98s；regression_cases 10）；**grammar_contract 5 passed**（rules **65**、decisions 12、precedence_levels 11、samples **77**、accept 71、reject 6）。
- 对比旧报告（R19 期 `5b85d68`）：旧 grammar 4 测试/38 样本 → 新 5/77；新报告纳入 R20–R22 新测试与 `target32_layout`；`commit` 从 `5b85d68` → `4dd21e9`。**R21 评审余项「conformance-report 重生成」已闭**。

## 4. release 编译器真实负载基准（`docs/l9.5/real-bench-report-release.json`）

- `cargo build --release -p lanc`（**28.2s**；`target\release\lanc.exe` 4.2MB）；`MAN_LANC=target\release\lanc.exe` 跑 `scripts/real-bench.ps1 -Reps 5 -Json docs\l9.5\real-bench-report-release.json`。
- release 编译器结果（Man/C ms；C/Man）：`sort_heap` 75.31/71.69（0.95）、`hashmap_kv` 52.85/31.64（0.60）、`bytes_parse` 20.58/14.49（0.70）、`text_build` 76.07/60.67（0.80）、`matmul` 22.00/17.07（0.78）、`alloc_churn` 28.52/17.76（0.62）；**真中位 0.74**；6 项校验和逐位一致（655818401/356590083/8803574/234289587/92562621/929882661）。
- 对照 R21 debug 编译器报告（真中位 0.75；0.98/0.72/0.78/0.96/0.67/0.62）：**在噪声内一致**（0.74 vs 0.75）→ lanc 的 debug/release 构建只影响**编译器自身**速度，不改变生成代码（都以 `-O2` 优化同一份 MIR）；基准差异主要来自机器噪声/后台负载（如 hashmap 0.60–0.72、text 0.80–0.96 的波动）。
- **编译器自身速度**（`docs/l9.5/release-compile-speed-2026-12-20.json`）：对 6 个 bench 源 `lanc -O2 -o`（含 clang+lld 链接）debug vs release 各 3 次取最小：debug 393–463ms → release 347–400ms；加速 **1.13–1.27×（中位 1.17×）**；纯 lanc 前端/降级/LLVM 发射加速应更高（未单拆；含固定链接开销）。
- 口径（如实）：6 个小负载、单机、真中位、计时不设门限；release 报告为一次采集；release 编译器不改变生成代码 → **不宣称 release 基准更快**；release 价值在编译吞吐（1.17×）与构建产物。

## 5. 测试、快速门、CI

- 测试数：仍 **1655**（R1 无新 Rust 测试；`evidence-counts.json` 快照实测算出 1659 tests / 6 ignored / 1653 cargo-passed / +2 = 1655 门预期）；诊断码 **102**；内建名 **32** 行。
- **快速门（D91：非 P0 轮 = precheck + 定向；CI 完整门）**：precheck（2026-12-20 21:57:41–21:58:04，≈23.1s）：musl 0、clippy 0、fmt 0、grammar_contract 5/5、real_bench 4/4、`evidence-counts -CheckOnly` 0（EVIDENCE COUNTS OK）→ 2 行/9 passed/0 failed；**未在本地跑全量门**（无编译器改动；CI 完整门在 push 后跑，含新增 evidence-counts 步骤）。
- 证据/验证本身：conformance 报告（15+8+5 tests）、release 基准（6 负载 ×5 次 + 校验和）、release 编译速度（6×3 次）、evidence 快照（123 bins）。
- CI：R22 `44a02eb` ci success + release success（B2 起点核对）；B2 开批 admin `f0cec6c` ci in_progress（B2-R2 回填）；**R1 `4dd21e9` 推送后 pending（B2-R2 回填）**。

## 6. 边界（如实）与后续

- `evidence-counts.ps1` 的**逐二进制声明检查范围仅当前轮**（B2 台账最后一行 + `-Files`）；历史台账/证据/21 历史节不检（计数是当轮快照）；`manifest.tests` 总数检查始终生效；快照需每轮改测试后 `-Update`（否则总数或当前轮声明不符会报错）。
- `-Update` 约 19s（123 个 cargo --list 调用，编译缓存后）；本机 PowerShell 直接跑 `.ps1` 需 `-ExecutionPolicy Bypass`（或经 check.ps1 Step 调 powershell）。
- conformance 报告只在本地 Windows oracle 跑（约 4.8min）；Linux 宿主原生全量仍缺（OQ-U-01；CI ubuntu 仅 build+CLI/install smoke）。
- release 基准仍是 6 个小负载/单机/无 RSS/多机；release 编译器不改变生成代码；release 编译速度含链接开销。
- 仍缺（D90 全部 1.0 必做）：R21 评审首候选**混合路径修复**（`if c { drop(s) } else { s = new }` 保守 `E-DOUBLE-DROP`；`if c { drop(s) }` 可能泄漏）；GAP-03（字段级运行时 drop 标志、FnMut/FnOnce、动态下标元素移出/部分 move、`*r` 引用 T、自定义迭代器/`while let`、`&mut` 引用写非 Copy 字段、元组源语法、OQ-U-07/08/09、线程/锁/SMP/litmus）；GAP-07（`validate`/EFAULT、页表/CR3、TOCTOU/DMA、`cap_revoke_all(domain)`、32 位 `String`/`Vec`/`HashMap` 运行期/32 位堆、低地址用户内存）；GAP-25 余项（H3/连续夜间、Linux 宿主全量、parser 形式等价、更大/多机/RSS 负载）；GL-11c 剩余（HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`、Box 剩余、std/async/TLS/threads）；GL-04b、GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡；GAP-07 仍 🟡；GAP-03 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试数 **1655**。

## 7. 提交与 CI（回填）

- **提交**：**`4dd21e9`**（4 文件 +1160：`scripts/evidence-counts.ps1`、`scripts/check.ps1`、`docs/l9.5/evidence-counts.json`、`docs/l9.5/real-bench-report-release.json`）+ 状态/文档提交（`docs/l9.5/conformance-report.json`、`docs/l9.5/release-compile-speed-2026-12-20.json`、R1 证据、21 §313、P-80、17/22/三环、B2 台账、HANDOFF/交接/manifest）；门后孤儿 0。
- **CI：R22 `44a02eb` ci success + release success（B2 起点核对）；B2 开批 admin `f0cec6c` ci in_progress（B2-R2 回填）；**R1 `4dd21e9` 推送后 pending（B2-R2 回填）**。**
