# 待修专项第 384 轮：单文件编译模式互斥校验 + `--run -o <相对文件名>` 运行路径（`cli` 36→38）（2026-12-20）

> 修复 AI 新窗口（383–422）第 2 轮；项目 **242/280**；goal 轮次头 1/40。
> 来源：新窗口自查（旧清单 §3.2 已瘦身为长期/外部项；本轮为**发现型修复**，两项均不在旧清单——按「修复即删」原则不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/main.rs`（+68/−1）、`crates/lanc/src/cli.rs`（+3 help）、`crates/lanc/tests/cli.rs`（+2 端到端，+184）；提交 `d9bcd27`（基于 `df7637a`）。

## 1. 真 bug ①：单文件编译模式互斥（旧静默忽略其中一个）
实测旧行为（`r7.man` 返回 7）：
- `--check --run` → exit 0（**不跑**）；
- `--emit-ir --emit-mir` → 只出 MIR（`--emit-ir` 被吞）；`--emit-ir --emit-asm` → 只出 IR；
- `--run --emit-ir/mir/asm` → 只出 IR/MIR/asm，**不跑**（exit 0 而非 7）；
- `--check --emit-ir` → 两样都不做（exit 0 空输出）；`--check --emit-mir` → 出 MIR（check 被吞）；
- `--hover --hints` → 什么都不出；`--at 5`（无 hover）→ 什么都不做；`--hover`（无 `--at`）→ 只在语义检查后报用法；
- `--check -o x.exe` / `--hints -o x.exe` → `-o` 被静默忽略（不写文件）；`--boot-image --hover` → hover 抢先/冲突未报。
**修**：compile 模式入口统一校验：
- 7 模式（`--check`/`--run`/`--emit-ir`/`--emit-mir`/`--emit-asm`/`--hover`/`--hints`）**互斥** →「错误：`A` 和 `B` 不能一起用（一条命令只做一件事：…）」exit 2；
- `-o` 配 `--check`/`--hover`/`--hints` →「`{m}` 不产出文件，不能和 `-o {o}` 一起用」exit 2；
- `--at` 只配 `--hover` → 明确错误；`--hover` 缺 `--at` 保留原用法错误（不提前，避免掩盖 `--boot-image` 冲突）；
- `--boot-image` 冲突表补 `--hover`/`--hints`；
- 均在**读文件/编译/写产物之前**拒绝；`--help` 增「互斥：…」两行（文档准确性）。

## 2. 真 bug ②：`--run -o <相对文件名>` 运行失败
旧：`lanc --run -o o7.exe r7.man` 已编出 `o7.exe`（111,104 B），却报「错误：跑不了产物：program not found」exit 1——Windows `Command::new("o7.exe")` 不搜 cwd（无 `-o` 时 exe 在临时目录为绝对路径、`-o` 绝对路径均正常）。
**修**：执行前把 `-o` 相对路径转绝对（`current_dir().join`）；无 `-o`/绝对路径不变。

## 3. 新增端到端（`cli` 36→**38**）
- `lanc_compile_mode_conflicts_are_rejected`：14 组冲突 → 均 **exit 2** + 点名两标志 +「不能一起用」/「不产出」/「用法」；无 stdout、无产物（`x.exe`/`r7.s`/`r7.exe` 不存在）；help 含互斥说明；单模式对照：`--check` 0、`--run` 透传 7、`--emit-ir` 出 IR、`--emit-mir` 出 MIR、`--hover --at` 0、`--hints` 0。
- `lanc_run_with_relative_output_path_runs_the_program`：`--run -o o7.exe`（裸相对名）、`-o sub/o8.exe`、`-o <绝对>` → 均透传 **exit 7** 且产物存在。

## 4. 验证（快照 `C:\tmp\man-origin-384` = `5e615ae` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 2/2 FAILED**：mode（`--check --run` 旧 exit 0，0.92s）；run（旧「跑不了产物：program not found」exit 1，0.18s）→ 新代码 **2/2 PASS**。
- 全量 `cli` **36→38（5.60s）**；`bin` 63/63；`checks help` 2/2；fmt/clippy 0；`musl` 跨目标 check 0；清理测试目录。
- 落盘 `d9bcd27`（`main.rs` +68/−1、`cli.rs` +3、`tests/cli.rs` +184；仅 own 3 文件；base=`df7637a`）。

## 5. 主线 / 发布（11:15 认证查询）

- **主线 R6 已落/收口**（门 1559/最终 1566）；**R7 WIP 进行中**（预检/门在跑；`replace_drop.rs` 2 测试；`field_moves.rs`/`box_heap.rs`/`KNOWN_PITFALLS` 等有改动；可能新增诊断码；未触碰；收口由主线）；**Lead 复核**：`5e615ae` 独立实跑 342–382 已修项 **612 passed / 1 ignored / 0 failed**；`df7637a` 复核 383 删除无开放项误删 + 边界注补 `lanc test` 聚合/枚举断言 v1 非目标。
- **dev-latest 一致**（`03:12:26Z`；`SHA256SUMS` 03:12:26、win 03:12:22、linux 03:08:27）= **`72bc00f`（381）release `50572994835` completed `success`**（03:12:31）；`d665a32` success；`4555144`/`4400075` cancelled。
- **计数**：当前 **1566**（R6 最终）；379 `checks` +1、380 `lsp` +1、381 `test_cmd` +1、384 `cli` +2 → **下一门预期 1571**；`dap` 102、`cli` **38**、`lsp` 7、`fmt` 7、`checks` 372/1 ignored、`test_cmd` 25；诊断码 101（R7 可能新增）；**Gate-L 未过、无发布**。
- 下一步（385）：核 R7 收口/门与 dev-latest；继续发现型修复/待修项（修完即删）；每轮原地更新清单状态块。
