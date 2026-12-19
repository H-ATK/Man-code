# 待修专项第 321 轮：`lanc test` 选项组合校验——`--filter` 空子串 / `--exact` 未配 `--filter` 不再静默（`test_cmd` 22→23）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 321 轮 = 项目 **179/200**（窗口 22/40）。
> 来源：待修 §3.2「`lanc test` 剩余项」——选项组合边界：`--filter ""`/`--filter=` 空子串会 `contains("")` 静默匹配**全部**测试；`--exact` 未配 `--filter` 被静默忽略（照跑全部测试）。其它数值校验（`--jobs`/`--timeout`/`--retry`/`--shuffle=abc`）此前已正确 exit 2，但缺回归覆盖。
> 范围：`crates/lanc/src/test_runner.rs`（校验 + 帮助/注释）、`crates/lanc/tests/test_cmd.rs`（+1 测试、帮助 needles +2）；提交 `1c96cf2`（基于 `e2240f7`）。

## 1. 修复（`test_runner.rs`）

- 在 args 解析后、`paths.is_empty()`/读文件/编译之前新增：
  - `--filter` 为空子串（`--filter ""` 或 `--filter=`）→ `错误：`--filter` 不能为空子串（配 `--exact` 时须给完整测试名）`，exit 2；
  - `--exact` 且无 `--filter` → `错误：`--exact` 需配合 `--filter <子串>` 使用（测试名必须完全相等）`，exit 2；
- 帮助同步：`--filter <子串>`「（配 --exact 为全等；**不能为空**）」；`--exact`「（**单独使用报错**）」；模块头注释补 321 说明。
- 数值校验现状（本轮实测已在，未改）：`--jobs 0/65/abc` → `--jobs` 必须是 1..=64 的整数；`--retry 0/21` → 1..=20；`--timeout abc/3601` → 0..=3600；`--shuffle=abc` → 0..=18446744073709551615；均 exit 2。

## 2. 回归测试（`tests/test_cmd.rs`，`test_cmd` 22→**23**）

`lanc_test_rejects_empty_filter_and_exact_without_filter`：
- 用**含编译错误**的 `bad.man`（`return undefined_symbol`）证明校验发生在编译前：
  - `--filter ""`、`--filter=`、`--list --filter=` → **exit 2**、stderr 含 `` `--filter` 不能为空 ``、stdout 空（不跑/不列/不编译）；
  - `--exact`、`--exact --list` → **exit 2**、stderr 含 `` `--exact` 需配合 `--filter` ``、stdout 空；
- 正例：`--filter adds --exact`、`--filter=adds --exact` → exit 0、只跑 `adds`、不跑 `other`；
- 帮助测试（`lanc_test_help_flag_prints_usage`）+2 needles：`不能为空`、`单独使用报错`。

## 3. 验证（快照 `C:\tmp\man-origin-321` = `e2240f7` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`--filter "" bad.man` 旧行为照编译 → `test bad ... FAILED (编译失败)`（退出码非 2）→ 断言 `应 exit 2` 失败（1.02s）；修复后 1/1（1.26s）。
- `cargo test -p lanc --test test_cmd` → **23 passed / 0 failed（10.78s）**；`cli` 21/21（0.77s）；`bin` 63/63；fmt/clippy 0；
- 落盘 `1c96cf2`（`test_runner.rs` +17/−2、`tests/test_cmd.rs` +106；2 文件 **+123/−2**；仅 own 2 文件；base=`e2240f7`）。

## 4. CI / 发布（01:29 认证查询）

- **318 `68a793a` CI `50516449094` success**；其 release `50516449117` in_progress；319 `b99d067` release `50516838124` **cancelled**（并发取消≠失败）；`9e87a87`/`3d8a26a`/`b99d067`/`b1cc7d7`/`fbd9fba`/`5341c94`/`2a7883e`/`e2240f7` CI 仍在 windows runner 排队/in_progress；320 `5341c94` release pending；321 `1c96cf2` CI 触发。
- **dev-latest 仍 `17:22:35Z` 一致**（5/5+3/3；= 317 `0261d34` release）；318 release 接近完成 → 下轮（322）核最终；`docs/l7/acceptance-18.8.md` §0.4 追加「01:29 复核」（318 CI success/release in_progress、319 release cancelled、dev-latest 仍 317；§1 结论/开放项不变）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321 `test_cmd` +1 → **下一门预期 1502**（=1497+5；主线新轮另计）；`dap` 78、`cli` 21、`test_cmd` **23**、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：`--jobs` 等数值校验仍无独立测试（本轮实测行为正确；可由后续轮补）；`lanc test` 宏/参数化/fixture 仍非目标；DAP `stepIn` 长调用/pause 竞态、静态目录、§18.8 开放项不变。
