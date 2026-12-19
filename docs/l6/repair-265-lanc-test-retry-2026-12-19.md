# 待修专项第 265 轮：`lanc test --retry <N>` 失败重试（2026-12-19）

> 修复 AI 待修专项（用户 2026-12-19：只修待修清单/支线；主线交另一 AI；桌面 `Man双AI协作规则.md` + 待修清单顶部“双 AI 简化规则”）。
> 轮次：第 265 轮 = 项目 **123/130**；目标 **23/30**；剩 7 轮（266–272）。
> 待修来源：`Man语言-待修清单.md` §3.2 “`lanc test` 剩余项：…`--retry <N>`（未做）”。

## 1. 语义（新增选项，不改变默认行为）

`lanc test [--retry <N>]`（`--retry=N` 等价）：
- **`N`：1..=20；默认 1（不重试）**；`--retry 0` / 非数字 / 缺值 / `--retry=` → 用法错误 **exit 2**（错误提到 `--retry`）；`--help` 列出该选项；
- **重试对象**：单个测试的**最终失败**结果——包括编译失败、超时、非 0 退出（如 `FAILED (exit 1)`、断言失败 `FAILED (exit 9)`）；在 worker 内**串行重跑同一测试**（`run_one` 重新写临时源/编译/运行），最多 `N` 次尝试；
- **通过即止**：某次尝试通过则不再重试；未失败的测试只跑 1 次；
- **计数/停止**：只有**最终仍失败**才计失败、才触发 `--fail-fast` 停止标志（重试期间不置位）；`--fail-fast` + `--retry` 语义 = 重试耗尽后仍失败才停；
- **输出**：
  - 默认（无重试）与旧输出逐字节一致：`test name ... ok` / `test name ... FAILED (...)`；
  - 重试后通过：`test name ... ok (after N attempts)`；
  - 重试后仍失败：`test name ... FAILED (...) (after N attempts)`；
  - 摘要仅当发生重试时追加 ` (retried K test(s), M extra attempt(s))`（K = 重试过的测试数，M = 额外尝试次数）；
  - 结果仍按**声明顺序**输出（与 `--jobs` 无关，确定性）；
- **兼容**：`--list`（只列不跑/不重试/无 retried）、`--filter`/`--exact`、`--jobs`（并行下各 worker 内重试）、`--timeout`（每次尝试各自计时）、`--shuffle`（重试同一测试，不改顺序）、`--fail-fast`；
- **不做的**：不重试“通过”的测试；不引入延迟/指数退避（避免隐藏等待）；不做 `--retry` 的测试名过滤等扩展；不改 `lanc test` 断言/宏/参数化设计（仍待修）。

## 2. 实现（改动最小、只碰测试工具链）

- `crates/lanc/src/test_runner.rs`：
  - 模块文档加第 265 轮说明；`run()` 签名注释/用法加 `[--retry <N>]`；
  - 参数解析：`--retry <N>` / `--retry=<N>` → `retry: usize`（默认 1；1..=20 校验，非法 exit 2）；
  - worker：`let mut attempts = 1; let mut outcome = run_one(...); while attempts < retry && !matches!(outcome, Outcome::Passed) { attempts += 1; outcome = run_one(...); }`；`fail_fast` 只在循环结束后按最终结果置位；channel 传 `(idx, outcome, attempts)`；`results: Vec<Option<(Outcome, usize)>>`；
  - 输出/摘要：按 `attempts > 1` 打 `(after N attempts)`；统计 `retried_tests`/`retry_attempts`；摘要 `retry_note` 仅在 K>0 追加（`ok`/`FAILED`/`FAILED … skipped (fail-fast)` 三种行都支持）；
- `crates/lanc/src/cli.rs`（**1 行**）：`--help` 的 `lanc test` 行加 `[--retry <N>]` 与说明（最小必要；与 `--fail-fast` 一致）；
- `crates/lanc/tests/test_cmd.rs`：新回归 `lanc_test_retry_reruns_failed_tests`（见 §3）；
- 文档：本证据 + `Man语言-待修清单.md`（删 `--retry`、加记录）+ 其 `workspace/planning/` 镜像。
- **无新诊断码（99 不变）、无新关键字、无 EBNF 变更、无编译器语义变更**；不碰 `l-hir`/`l-mir`/`l-codegen`/`l-borrow` 等主线热点。

## 3. 回归（`test_cmd` 18→19；全仓 1336→1337）

`crates/lanc/tests/test_cmd.rs::lanc_test_retry_reruns_failed_tests`（a=通过、b=return 1、c=通过）：
1. `--jobs 1 --retry 3`：`a/c ... ok`（无 after，不重试）、`b ... FAILED (exit 1) (after 3 attempts)`、摘要 `FAILED. 2 passed; 1 failed (retried 1 test(s), 2 extra attempt(s))`；
2. `--jobs 1 --retry=3 --filter b`：等价，3 次尝试；
3. `--retry 1` 与默认：无 `after`/无 `retried`（与旧输出一致）；
4. 全通过 + `--retry 3 --filter a`：exit 0、`ok. 1 passed; 0 failed`、无 `retried`；
5. `--jobs 1 --fail-fast --retry 3`：b 重试 3 次最终失败后才停 → c `skipped (fail-fast)`；摘要 `FAILED. 1 passed; 1 failed; 1 skipped (fail-fast) (retried 1 test(s), 2 extra attempt(s))`；
6. `--list --retry 3`：`3 tests`、exit 0、无 `retried`；
7. `--jobs 2 --retry 2`：并行下重试 → `b ... (after 2 attempts)`、摘要 `(retried 1 test(s), 1 extra attempt(s))`；
8. 断言失败（自动注入退出型 handler → `exit 9`）也重试：`boom ... FAILED (exit 9) (after 2 attempts)`；
9. 非法/缺值：`--retry`、`--retry 0`、`--retry 21`、`--retry abc`、`--retry=` → 均 exit 2 且 stderr 提到 `--retry`；
10. `--help` 列出 `--retry`。

既有 `test_cmd` 18 项全过（`--fail-fast`/`--shuffle`/`--timeout` 等输出不受影响，因默认 `retry=1` 不产生后缀）。

## 4. 验证 / 提交 / CI（按双 AI 协作规则：不并发全量门、只 add 自己的文件）

- 定向：`cargo test -p lanc --test test_cmd` → **19 passed; 0 failed**（5.77s）；`cargo fmt --all --check` 0；`cargo clippy -p lanc --all-targets -- -D warnings` 0；
- 手测：`lanc test --retry 3` → `b ... FAILED (exit 1) (after 3 attempts)` + `(retried 1 test(s), 2 extra attempt(s))`；`--retry 1` 与旧一致；`--retry 0` exit 2；
- **未并发跑全量 `scripts\check.cmd`**（协作规则：同一时刻只一个全量门；主线 AI 同时推进 GL-11；本轮改动只影响 `lanc test` 测试运行器 + 1 行 help，定向 + CI 全量覆盖）；全量门与 `HANDOFF`/`manifest`/`21`/`KNOWN_PITFALLS` 由主线/Lead 在收口/合并时更新；
- 提交：仅 `crates/lanc/src/test_runner.rs`、`crates/lanc/src/cli.rs`（1 行 help）、`crates/lanc/tests/test_cmd.rs`、本证据、`workspace/planning/Man语言-待修清单.md`；显式 `git add`（禁用 `add -A`）；push 前 `git fetch` 核对；不跑 `github-sync.ps1`/`sync-workspace.ps1`；
- CI：见收口报告（`cb0adee` 之后的新提交；等 GitHub Actions 结果，如实记录）。

## 5. 仍待修（下一轮起）
- `lanc test`：`String` 值/聚合/枚举/数组/切片断言（需先定设计；OQ-22 聚合 `==` 禁止）、断言宏/格式化消息模板、参数化、跨文件 fixture/import；用户自写 `loop {}` 仅 `--timeout`（已文档化）；
- DAP 剩余边界（CFI/多帧、pause、`*p.f()`、`Vec<*const *const T>`、寄存器、`as`、char 算术、`Vec` 各层 >8、>32 数组后段、payload 多层、词法块隐藏等）；
- rpm、CI arm64/Linux 全量、§18.8、UEFI、性能、签名（D48 1.0 不做）；
- Vec/String/str 小缺口（`vec_iter`/`vec_concat`、`str_split`/`str_replace`、`i as char` 等）。
- **Gate-L 未过、无发布**（主线 AI 推进）；P0 = GAP-03/07/25。
