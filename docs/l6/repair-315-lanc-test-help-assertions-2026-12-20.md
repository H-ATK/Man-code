# 待修专项第 315 轮：`lanc test --help` 断言/规则/退出码说明补全（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 315 轮 = 项目 **173/200**（窗口 16/40）。
> 来源：待修 §3.2「`lanc test` 剩余项」——296/297 实现 A1（String 值）/A2（标量元素序列）断言后，`--help` 只写「返回 i64」「断言 assert/assert_eq/assert_ne（标量、&str/String 内容、标量元素数组/切片/Vec）」：未提 `()` 返回、禁止 `fn main`、断言失败 exit 9、`--retry` 覆盖范围、`--list` 不编译、A2 失败消息/`&[T;N]` 边界、断言不扩展 `==`（OQ-22）。（文档/帮助补全；不改测试框架行为。）
> 范围：`crates/lanc/src/test_runner.rs`（`--help` 说明）、`crates/lanc/tests/test_cmd.rs`（扩展现有 help 测试）；提交 `8e20dff`（基于 `51685da`；R40 WIP 未触碰）。

## 1. 改动

`test_runner.rs` 的 `--help`「说明」由 1 行扩为 5 行（全部与实际行为一致、已由现有测试/实测佐证）：
- `#[test]` 函数返回 **i64 或 ()**（i64 0 / () = 通过；非 0 = 失败）；**不能定义 `fn main`**（自动生成入口）；无 `#[panic_handler]` 时自动注入退出型 handler；
- 失败时显示 stdout/stderr；**断言失败 exit 9**；`--retry` 对**编译失败/超时/非 0 退出/断言失败**都重试；**`--list` 不编译**；
- 断言 `assert(cond[, msg])` / `assert_eq(a, b[, msg])` / `assert_ne(a, b[, msg])`：标量、`&str`/`&String`/`String` 值（按内容、引号打印）；
- 标量元素（整数/bool/char）的 `[T;N]` 值、`&[T]`/`&mut [T]`、`Vec<T>`（逐元素：`left.len()`/`left[i]`；`assert_ne` 相等时 `left.len() = N, all elements equal`；`&[T;N]`/浮点/引用/聚合/String 元素不支持）；
- 断言内建**不扩展 `==`**（OQ-22）。

## 2. 回归测试（扩展现有 `lanc_test_help_flag_prints_usage`；`test_cmd` 22 不变）

- 新增 8 个 needles：`返回 i64 或 ()`、`fn main`、`exit 9`、`String`、`all elements equal`、`&[T;N]`、`不扩展`、`` `--list` 不编译 ``；
- **旧代码实测 FAILED**：`lanc test --help 帮助应含 '返回 i64 或 ()'`（0.93s）；
- **修复后**：1 passed（0.86s）；帮助输出见证据末尾/实测。
- 过程：首版 needle 写 `--list 不编译` 与帮助里的反引号格式不匹配 → 测试 FAILED → 改为 `` `--list` 不编译 `` 后通过（说明测试确实在检查新文本）。

## 3. 验证汇总（快照 `C:\tmp\man-origin-315` = `51685da` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- `cargo test -p lanc --test test_cmd` → **22 passed / 0 failed（6.55s）**；
- `cargo test -p lanc --test cli` → **21 passed**；`cargo test -p lanc --bin lanc` → **63 passed**；
- `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0；
- 落盘 `8e20dff`（`test_runner.rs` +9/−1、`tests/test_cmd.rs` +12；2 文件 **+21/−1**）；提交前 2 文件在 repo clean；base=`51685da`；只 `git add` 自己的 2 文件；R40 WIP（`docs/l9.5/mainline-40-rounds-final-audit-2026-12-20.md` 未跟踪）未触碰。

## 4. 计数 / 主线 / CI / 发布

- **计数**：**当前 1497**（R39 官方门 `26ff805`+R39：1497 / 0 failed / 6 ignored / 426.6s = R38 1496 + **314 cli 1**）；315 不增测试（扩展现有 help 测试）→ **下一门预期 1497**（R40 另计）；`dap` 74、`cli` **21**、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **R39 已收口**（`ec7a730`+`a95207f`+`353afe9`；门 1497）；**R40 进行中**（主线窗口最后一轮；WIP：`docs/l9.5/mainline-40-rounds-final-audit-2026-12-20.md`；锁 00:36:00 起；未触碰）。
- **CI/发布（00:38 认证查询）**：`e7a2495`（314）CI success / release `50510086889` in_progress；`26ff805` CI success；`a95207f`（R39 收口）CI in_progress / release `50511910185` **cancelled**（并发取消）；`353afe9`/`51685da` CI in_progress；`8e20dff`（315）CI `50512192186` queued / release pending；dev-latest 00:38 中间态（updated 16:34:04Z：linux/`SHA256SUMS-linux` 16:34:02/04 已更新；windows 16:27:19、`SHA256SUMS` 16:27:23）→ **下轮按最终核对 5/5、3/3**（上轮已核 313 `46812ea` 16:15:56Z 一致）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 边界 / 仍未做

- 帮助只说"断言内建不扩展 `==`（OQ-22）"；断言宏/参数化/跨文件 fixture 仍为 v1 非目标（OQ-22 裁决）。
- `test_cmd` 22 不变；`cli` 21、`dap` 74；`lanc-tests`/`lanc-checks` 静态目录未清；dead-PID 收尾；§18.8 开放项不变（`acceptance-18.8` §0.4 可在最终 dev-latest 核对后追加 R39/R40 事实）。
- R40 收口后主线窗口（R40/40）结束；修复 AI 窗口继续（315/40，剩 23 轮 316–339）；不越界。
