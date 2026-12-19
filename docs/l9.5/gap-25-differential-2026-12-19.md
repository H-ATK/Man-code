# GAP-25 主线 R33（2026-12-19）：H2 Man↔C stdout 差分常驻扩量 2→8（循环/分支/数组/位运算/嵌套循环/gcd/除法取余/递归）+ 报告字段

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R33/40**（P0 GAP-25 编译器正确性）。R32 收 GAP-07 审计账本/撤销设计后，R33 回到 **P0 GAP-25**：把常驻 conformance 的 **Man↔C stdout 差分**从 2 个打印程序扩到 **8 个**（四路：Man `-O0`/`-O2` 与 clang `-O0`/`-O2` 的 stdout + 退出码一致，并等于手算期望），把差分数写进 `scripts/conformance-report.ps1`/`docs/l9.5/conformance-report.json`，作为 GL-09/GAP-25 证据链的可复算增量。**Gate-L 未过、无发布；GAP-25 仍 🟡**。

## 1. 问题（R33 前）

- `tests/conformance.rs` 常驻：语义 conformance **108 正 × 5 档 + 118 负** + 退出码差分 6 例 + **stdout 差分仅 2 例**（`sum_loop_stdout`、`recursion_stdout`）+ IR/MIR 确定性 + 可复现 + QEMU 目标机 6 次 + 回归归档 10 例 + 文法/样本；H2 全量随机差分（`fuzz_h2.rs`）是 `#[ignore]` 夜间跑（30 例，约 6 分钟/例）。
- stdout 是"静默错值"最容易漏的出口（退出码可能仍 0）：2 个例（循环求和、递归取模）覆盖太窄——缺分支/数组/位运算/嵌套循环/gcd(除法取余)/多变量输出。

## 2. R33 交付（如实边界）

- **`crates/lanc/tests/conformance.rs` 的 `man_vs_c_stdout_differential_smoke` 扩到 8 个程序**（每例：Man 源码 + C 源码 + 手算期望；Man `-O0/-O2` `--run` 与 clang `-O0/-O2` 构建运行，四路 **stdout 完全一致 + 退出码 0 + 等于期望**）：

| 用例 | 覆盖 | 期望 stdout |
|---|---|---|
| `sum_loop_stdout`（既有） | for 求和 + `%` + 比较插值 | `sum=4950 mod=1 ok=true` |
| `recursion_stdout`（既有） | 递归阶乘 + `&` 掩码 + while | `fact_sum=873 ok=true` |
| `branches_stdout`（新） | 三个 `if`/取模分支计数与累加（0..60） | `a=20 b=12 c=252` |
| `array_loop_stdout`（新） | `[i64; 8]` 数组字面量/读写/循环 + `&` 掩码 + `as usize` | `sum=90` |
| `bit_ops_stdout`（新） | 左/右移、异或、与、`i*7` 混合 30 轮 | `x=233` |
| `nested_loop_stdout`（新） | 双重 `for` + 条件 `(i+j)%3` + 乘加 | `s=684` |
| `gcd_stdout`（新） | 欧几里得 gcd（while + `%` + 交换）+ 调用 | `gcd_sum=241` |
| `division_stdout`（新） | `/` 与 `%` 多轮累加（非负、无除零/无溢出） | `q=837 r=269` |

- **入账**：测试打印 `CONFORMANCE_INVENTORY stdout_diff=8`；`scripts/conformance-report.ps1` 增 `$stdoutDiff = Get-InventorySum ... 'stdout_diff'` 与 `conformance.h2_stdout_diff_cases = $stdoutDiff`、汇总打印 `stdout_diff=8`；重生成 `docs/l9.5/conformance-report.json`（`h2_stdout_diff_cases: 8`；`conformance`/`groups`/`probes`/`grammar` 其余计数不变）；报告头注释同步。
- **测试**：`man_vs_c_stdout_differential_smoke` **1 项 / 8 例**（`--nocapture` 约 31.59s，含 8 次 Man 编译运行 + 8 次 clang 编译运行）；`conformance` 测试函数仍 13 项；总测试数 **1467 不变**（扩的是既有测试内用例，不是新测试函数）；`CONFORMANCE_INVENTORY positive=108 negative=118` 等不变。
- **实现落点**：仅 `crates/lanc/tests/conformance.rs`（6 个用例 + 文档注释 + inventory 打印）、`scripts/conformance-report.ps1`（stdout_diff 字段/打印）、`docs/l9.5/conformance-report.json`（脚本重生成）；**编译器源码未改**；无新诊断码（100）/关键字/EBNF（65）/样本；无 std crate。
- **仍缺（GAP-25 🟡，如实）**：H2 全量随机差分仍只夜间 `#[ignore]`（30 例，不进 gate）；stdout 差分是**手写确定性**程序（非随机生成），覆盖 8 例；退出码差分 6 例未扩；parser 与文法完整等价性（26 条代表样本非证明）；Linux 宿主原生全量构建/测试；真机；**证据进 CI**（报告脚本/JSON 仍靠本地跑，CI 只跑 `cargo test`）；独立评审；真实负载基准（GAP-13 另项）。

## 3. 测试与门

- 定向：`cargo test -p lanc --test conformance man_vs_c_stdout -- --nocapture` → **1 passed / 0 failed**（31.59s；`CONFORMANCE_INVENTORY stdout_diff=8`）；`cargo fmt -p lanc` 0。
- 全量：`conformance` 套件（13 项，含 5 档语义、100 正/111 负、退出码差分 6、stdout 差分 8、QEMU 6 次、确定性/可复现、回归归档）由官方门覆盖。
- **precheck**（2026-12-19 21:43–21:46，95.9s；树 `e84e54c`（修复 AI 299：DAP/镜像临时目录回收 + dap TempDir 守卫；已 touch 其 3 文件防 P-48）+ R33）：`cargo test -p lanc --test conformance --test dap` → `conformance` **13/13**（79.01s）、`dap` **65/65**（8.00s）→ **78 passed / 0 failed / 0 ignored**；`cargo clippy -p lanc --all-targets -- -D warnings` **0**；`cargo fmt --check` **0**。
- **官方门（第 3 次，2026-12-19 22:04–22:11；开跑 HEAD `c0ab0e6` + R33；树含 300 `a39c73c`（cli +4）与 302 `606a862`/303 `27dd2f1`（dap +3））**：**exit 0 / 1475 passed / 0 failed / 6 ignored / 120 result 行 / 408.0s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（2.02s）；**门后孤儿 0**。
  - **并发/窗口如实（P-51）**：修复 AI 300–339 窗口快速连续提交——第 1 门（21:46 启动于 `01c7182`）期间 300 `a39c73c`（`main.rs`+`tests/cli.rs`，cli 11→15）落盘 → 门 1468 不含 300；第 2 门（21:55 启动于 `f7f5034`）期间 302 `606a862`（dap +2）、303 `27dd2f1`（dap +1）落盘 → 门 1472 不含 302/303；第 3 门（22:04 启动于 `c0ab0e6`）期间 304 `f91a1f2`（dap +1、`lsp.rs`/`cli.rs` 卫生）、305 `c5684d4`（dap +2）落盘 → 门 **1475** 不含 304/305。按 P-51：门 = 开跑快照 `c0ab0e6`+R33 的完整结果（R33 自身 delta：conformance 测试/脚本/报告**已在门内**覆盖；304/305 未触碰 conformance）；门末 `touch` 304/305 文件后在最终 HEAD `bd333f4` 定向复跑 **`cargo test -p lanc --bin lanc --test dap --test cli` → bin 63/63、cli 15/15、dap 71/71**（`lsp.rs` 属 bin，bin 63 覆盖；305 的 2 个 dap 测试覆盖）。**最终测试数 1478**（= 门 1475 + 304 dap 1 + 305 dap 2；与 305 收尾“下一门 1478 预期”一致）；**不宣称“门 = 最终 HEAD”**；下一轮/稳定树再跑全量门回填。
- **CI**：R11–R32、280–299 success；**300–305 以 GitHub 为准**（`a39c73c`/`606a862`/`27dd2f1`/`f91a1f2`/`c5684d4` 及其收尾；R32 `18a75ca` ci/release 待核对回填）；**R33 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R34 核对回填）。
- **提交/孤儿**：**门后孤儿 0**；提交 **`5a0f4e7`**（feature/tests/evidence：`conformance.rs` 6 例 + 注释 + inventory、`scripts/conformance-report.ps1`、`docs/l9.5/conformance-report.json` 重生成、`docs/l9.5/gap-25-differential-2026-12-19.md`、`KNOWN_PITFALLS` P-50/P-51）；状态提交（17/21/台账/HANDOFF/manifest/交接 + hash 回填；22/三环 R33 行已随 Lead `f7f5034` 落盘）见 `git log`。

## 4. GAP-25 现状与下一步

- R33 后：常驻差分 = 退出码 6 例 + **stdout 8 例**；报告字段 `h2_stdout_diff_cases=8`；conformance **108 正/118 负**、10 例回归归档、**9 组/226 例**、QEMU 目标机 6 次、可复现、文法 **65 规则/38 样本**；报告重生成（`commit=18a75ca`+R33 测试/Script 工作树；`wall_seconds=92.17`；`conformance` 13/13、`groups ok=true`、`probes` 8/8、`grammar_contract` 4/4）。
- **R34 候选**：**GAP-25 下一刀**——退出码差分 6→12 + H2 生成式差分进常驻（小规模、确定性种子，如 6–8 例 × 四路）；或 **GAP-07 第五刀**（`user_validate`/EFAULT；或等 OQ-U-10 裁决）；或 **GL-11c 剩余**（HashMap 评估/第一刀、async/事件循环、TLS/threads）；或 **GAP-03 细化**（多 owned 字段部分绑定）；或 GL-11a 剩余。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-28/29/30 均 🟡。
- 文档：本文件、22 GAP-25、17 编译器正确性/稳定性行、三环 GL-09/GL-11j、21 §283、`KNOWN_PITFALLS` P-50、台账、HANDOFF、manifest、交接。
