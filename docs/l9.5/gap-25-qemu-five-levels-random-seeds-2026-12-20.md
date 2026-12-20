# GAP-25 主线新一批 R11/40（2026-12-20）：目标机 QEMU 五档（15 次）+ H2 随机种子常驻差分 + 夜间 H2 随机种子基（+ 修 `fuzz-long.ps1` H2 段脚本损坏）

> 台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md` R11；用户 2026-12-20 08:14「继续。每轮结束后自动下一轮。直接开40轮」；D90 已批（全部功能不后置）。
> 前置：R3（H2 十路 `-O0..-O3/-Os`；`h2_diff_opt_levels=5`）、R33/R35/R39（H2 stdout/退出码/生成式差分 6 seeds、目标机 QEMU 6 次、报告脚本）；`docs/l9.5/gap-25-o1-o3-diff-2026-12-20.md`。
> 诊断码仍 **102**；测试数/门：见 §4`7c4921b`。

## 1. 背景与缺口

- GAP-25 仍缺项（22 章/三环）：H2 全量随机常驻、**QEMU 五档**、独立评审、真机、Linux 宿主原生全量、parser 完整等价性、真实负载基准（GAP-13）。
- 现状：
  - 目标机 QEMU 只跑 `-O0/-O2`（3 裸机 target × 2 = 6 次；`tests/conformance.rs::cross_target_runs_in_qemu_at_two_opt_levels`）；
  - H2 生成式常驻只用 6 个**顺序**小种子（`1/7/42/99/1234/0xBEEF`）；全量 H2（`fuzz_h2`）是 `#[ignore]` 夜间 30/200 例，且种子恒为 `0..cases`（无随机起点）；
  - **实测发现**：`scripts/fuzz-long.ps1` 的 H2 段有脚本损坏——旧 `$h2 = '30'` 被写成 `\ = '30'`（且 `if (\ -ne 0)`），PowerShell 解析错误；**H2 夜间段在此前版本中从未真正执行**（`fuzz-long.ps1` 直接语法失败/H2 段不运行），H2 仅靠 `check.cmd` 的 10 例 smoke 覆盖；H1 段 `MAN_H1_CASES='2000'` 也写死。**这是「夜间 H2 随机常驻」先前落空的直接原因。**

## 2. 本轮改动

1. **目标机 QEMU 五档**（`crates/lanc/tests/conformance.rs`）：
   - `cross_target_runs_in_qemu_at_two_opt_levels` → **`cross_target_runs_in_qemu_at_five_opt_levels`**：3 裸机 target（aarch64-unknown-none / riscv64-unknown-none-elf / riscv32-unknown-none-elf）× **`-O0/-O1/-O2/-O3/-Os`** = **15 次**串口 `n` 断言（`target_runs=15`；缺 QEMU 时如实跳过，断言 `(cases-skipped)*5`）。
   - 仍不是真机；`target_machine_scope` 写明五档 15 次。
2. **H2 随机种子常驻差分**（`conformance.rs` 新测试 `man_vs_c_random_seed_differential_is_resident`）：
   - 4 个**非顺序随机种子** `0x5EED2026 / 0xA5A55A5A / 0x13579BDF / 0xDEADBEEF`；每个用公共生成器 `h2_gen_pair`（与 6 顺序种子同族：乘法/加法/取模分支/位旋转/异或混合，掩码防溢出、无除零、移位合法；确定性 LCG 可复算）生成 Man+C 同参数程序；
   - Man `-O0/-O1/-O2/-O3/-Os` + clang 五档 **十路退出码必须一致**（`h2_assert_ten_way`，与现有生成式测试同规则）；打印 `CONFORMANCE_INVENTORY random_seed_diff=4`；**常驻 `check.cmd`**（不是 `#[ignore]`）。
   - 与 2c 的 6 个顺序种子互补：避免「固定小种子只覆盖特定参数形状」；随机种子直接走 LCG 派生参数。
3. **夜间 H2 随机种子基**（`crates/lanc/tests/fuzz_h2.rs` + `scripts/fuzz-long.ps1`）：
   - `fuzz_h2`：新增 `MAN_H2_SEED_BASE`（默认 0）→ 种子取 `base..base+cases`（`seed = base.wrapping_add(i)`；文件名/错误信息仍按实际 seed）。
   - `scripts/fuzz-long.ps1`：**重写并修损坏**——参数化 `-H1`（默认 2000）/`-H2`（默认 30）/`-H2SeedBase`（默认 **-1 → 随机**：`Unix 秒 % 1e6`；传 `N` 可复现）；H2 段正确设置 `MAN_H2_CASES`/`MAN_H2_SEED_BASE`（旧 `\ = '30'`/`if (\ -ne 0)` 损坏已修）；H1 段 `MAN_H1_CASES = "$H1"`；`finally` 清理 `MAN_H1_CASES`/`MAN_H2_CASES`/`MAN_H2_SEED_BASE`；**UTF-8 BOM**（Windows PowerShell 5 解析中文脚本需要；与 `conformance-report.ps1` 一致）。
   - 小规模自检：`-Frontend 50 -Hir 20 -Mir 10 -H1 20 -H2 2` 通过（H2 seed base 745985，2 例 30.76s）；见 §4。
4. **报告脚本**（`scripts/conformance-report.ps1`）：解析 `random_seed_diff` → `conformance.h2_random_seed_diff_cases`；`target_machine_scope` 改为「× `-O0/-O1/-O2/-O3/-Os`（15 runs）」；重新生成 `docs/l9.5/conformance-report.json`（`target_machine_runs=15`、`tests_passed=15`、`h2_random_seed_diff_cases=4`、`h2_generated_diff_cases=6`、`h2_diff_opt_levels=5`）。
5. 文档：22 GAP-25、17（编译器正确性/稳定性行）、三环 GL-11j、21 §301、P-68、台账。

## 3. 测试/验证`7c4921b`

- 定向：`man_vs_c_random_seed_differential_is_resident` 单跑 **1/1**（`random_seed_diff=4`，59.77s）；`cross_target_runs_in_qemu_at_five_opt_levels` 单跑 **1/1**（`target_runs=15`，回填）。
- `fuzz-long.ps1` 自检：`-Frontend 50 -Hir 20 -Mir 10 -H1 20 -H2 2` → FUZZ SMOKE 50+20+10、H1 20、H2 2（seed base 745985，30.76s）；PowerShell ParseFile 0 错误（旧文件 6 错误）。
- **报告重生成**（2026-12-20 13:54–13:59:50；`scripts/conformance-report.ps1`，exit 0；树含 422 收口 `5b85d68`）：`conformance` **15 passed / 0 failed / 360.02s**（positive 108、negative 118、target_runs **15**、stdout_diff 8、diff_exit 12、generated_diff 6、**random_seed_diff 4**、opt_levels 5；groups total 226/expected 226）；`miscompile_probes` 8/0/4.34s（regression_cases 10）；`grammar_contract` 4/0；`linux_elf_repro` present/equal/smoke；`docs/l9.5/conformance-report.json` 更新（commit `5b85d68`；`target_machine_runs=15`、`h2_random_seed_diff_cases=4`、`target_machine_scope` 五档 15 次）。
- precheck/门/P-51/最终/CI：见 §4。

## 4. 回归、precheck、门、P-51、提交`7c4921b`

- **precheck 1 失败（2026-12-20 14:00:02–14:03:44，开跑 `5b85d68`（422 收口 docs）；窗内 423 落盘）**：musl 0、crates 0、bin 0、lanc 0、clippy 0、**fmt 1**（改 `fuzz_h2.rs` 后未 `cargo fmt`；`cargo fmt --check` 报差异）→ 修：`cargo fmt`（`fmt --check` 0）后重跑 precheck 2。
- **precheck 2（2026-12-20 14:06:14–14:10:49，≈275s；开跑 `5a30904`（423 证据；含 423），结束 `4b521cc`（424 证据；含 424）**：musl 0、crates 0、`--bin lanc` 64、lanc 0、clippy 0、fmt 0 → **65 行 / 920 passed / 0 failed / 1 ignored**（`checks` 382/1 ignored、`cli` 61、`test_cmd` 26、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；修复 AI 423/424 落盘，故 `dap` 不在 precheck 而门里为 106）。
- **门尝试 2 失败（2026-12-20 14:11–14:19，开跑 `4b521cc`（424 证据；含修复 AI 423/424）+R11；窗内 425 落盘 → 门末 `ba1136e`）**：`dap` 套件 `dap_pause_during_step_in_into_long_call_then_continue`（修复 AI 424 新测试）失败——`继续后应停在真实断点（reason=breakpoint），不得假停`，实际 `reason=pause`（`dap.rs:16000`）；**单跑该测试 1.97s 通过** → 负载/并行下竞态（424 的 `stepIn` 长调用 `pause` 竞态在重负载下仍偶发；或与 425 跨命令 TEMP 清扫并发相关）；**非 R11 改动**（R11 仅改 conformance/fuzz_h2/scripts；`cargo fmt` 在 precheck2 前顺带把 423 的 `dap.rs` 归一为已提交格式，最终无该文件改动）。处理：重跑门尝试 3（当前 HEAD `ba1136e`）；如再现则等修复 AI 修 424/425 竞态。
- **门尝试 3 失败（2026-12-20 14:16–14:20，开跑 `ba1136e`（425 证据；含修复 AI 423–425）+R11；窗内 426 落盘）**：`checks` 套件 `no_alloc_rejects_indirect_calls` 失败（`checks.rs:4823`）——期望「间接调用」诊断（`E-UNSUPPORTED … 经函数指针/…间接调用…：g`），实际得到 `error[E-UNSUPPORTED]: #[no_alloc] 函数里不能用分配器（直接或间接调用 alloc/free）：f`（`no_alloc_violations` 报出函数 `f`；`f` 是测试源码里 fn 指针局部名，正常 MIR 不应有名为 `f` 的 `#[no_alloc]` 函数）；**单跑 2/2 通过（0.66s）；`checks` 全套单跑 383 passed / 0 failed / 1 ignored（162.87s）通过** → 门负载/并发下偶发（疑似与修复 AI 并发 `cargo`/测试共用 `target/` 与 `%TEMP%\lanc-checks` 的竞争有关；非 R11 改动，R11 仅 conformance/fuzz_h2/scripts）。处理：重跑门尝试 4。
- **门尝试 4 失败（2026-12-20 14:35–14:45，开跑 `54f39c1`（427 待命巡检；含修复 AI 423–427）+R11；窗内 428/429 落盘 → 门末 `f2042af`）**：`dap` 套件 `dap_pause_during_step_in_into_long_call_then_continue` 失败（`dap.rs:15990`）——期望 stopped 在 `slow` 5/6/7/8 或 while 行，实际停在调用行 13（`reason=pause`）；单跑 1.97s 通过 → **再次**命中修复 AI 424 的 stepIn/pause 竞态（门满载下偶发；尝试 2 同一测试 16000 行失败）；已把「DAP stepIn+pause 门满载偶发停错行」写入 `规划清单\Man语言-待修清单.md` §3.2（需修复项，修复 AI 认领）→ 等修复后重跑门尝试 5。
- **官方门尝试 5 通过（2026-12-20 14:41:04–14:54:35，开跑 HEAD `c998360`（430 fix；含修复 AI 423–430；树含 R11 改动 + 修复 AI WIP）；默认 target、串行；窗内 431（`f009f28`：DAP stepIn+pause 门满载偶发测试按合法竞态硬化；dap 107 不变）+ 432 docs → 门末/最终 `923f79f`（432 待命巡检 docs））**：**exit 0 / 1631 passed / 0 failed / 6 ignored / 132 result 行 / 811.2s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（360.02s：target_runs 15、random_seed_diff 4、positive 108、negative 118）、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；**P-51**：窗内仅 431（`f009f28` 改 `crates/lanc/tests/dap.rs` 断言，无新增测试）→ P-51c 时点 `44b338f`（430/431 证据；432 docs）：先 `cargo build -p lanc` 再 touch `tests/cli.rs`/`tests/checks.rs`/`tests/test_cmd.rs`/`tests/dap.rs` 跑 `--bin lanc` **68/68** + `--test checks` **383/1 ignored** + `--test cli` **64/64** + `--test dap` **107/107** + `--test test_cmd` **26/26**（exit 0；dap 27.28s）；**最终 1631 = 门 1631 + 0**（431 测试硬化 0 增量；432 仅 docs）。
- **P-51**：见上（窗内 431 测试硬化；P-51c `44b338f`：bin 68 + checks 383/1 ignored + cli 64 + dap 107 + test_cmd 26；432 docs）
- 测试总数：**门 1631** → **最终 1631**（= 门 1631 + 0；431 测试硬化 0 增量、432 仅 docs）；诊断码 **102**。
- **CI**：R9 `a46faaa`/`eaf0087` ci success；R10 `9b99434` ci success；修复 AI 423–432 runs 写稿时 in_progress（由其跟踪）；**R11 推送后 pending（R12 回填）**。
- **提交/孤儿**：**`7c4921b`**（8 文件 +285/−36：`conformance.rs`/`fuzz_h2.rs`、`scripts/fuzz-long.ps1`/`conformance-report.ps1`、`conformance-report.json`、证据、21 §301、P-68）+ 状态提交（22/17/三环/HANDOFF/交接/manifest/台账/hash/CI 回填）；**门后孤儿 0**。

## 5. 边界（如实）

- 仍**不是真机**（QEMU 目标机 15 次）；独立评审、Linux 宿主原生全量、parser 完整等价性、真实负载基准（GAP-13）仍未做（D90：全部 1.0 必做）。
- H2 夜间仍 `#[ignore]`（`MAN_H2_CASES` 扩量、`MAN_H2_SEED_BASE` 随机起点；30/200 例成本高，建议夜间跑）；常驻只 6 顺序 + 4 随机种子 × 十路（非穷举随机）。
- H2 生成器仍限定有定义行为子集（掩码防溢出/无除零/移位合法；非全语言随机）。
- `fuzz-long.ps1` 只做了小规模自检（50/20/10/20/2）；2000 例 H1 / 30 例 H2 全量未在本轮重跑（成本；H2 30 例约数分钟）；脚本 H2 段修复本身已实跑验证（2 例随机基）。
- 缺 clang/QEMU 时对应测试如实跳过（`target_runs` 减少但断言按实际 `(cases-skipped)*5`；报告如实）。
- **GAP-25 仍 🟡**；**Gate-L 未过、无发布**；诊断码 **102**。
