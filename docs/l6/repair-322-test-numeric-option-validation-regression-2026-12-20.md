# 待修专项第 322 轮：`lanc test` 数值/取值选项校验回归补覆盖（`test_cmd` 23→24）+ 陈旧测试目录清理（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 322 轮 = 项目 **180/200**（窗口 23/40）。
> 来源：待修 §3.2「`lanc test` 剩余项」——321 实测 `--jobs`/`--timeout`/`--retry`/`--shuffle`/缺值/未知选项行为已正确但**无回归覆盖**（321 证据「数值校验缺独立测试」）。本轮补覆盖；不改产品代码。
> 范围：`crates/lanc/tests/test_cmd.rs`（+1 测试；`test_cmd` 23→24）；提交 `a31b77d`（基于 `ddac1fa`）。

## 1. 新回归（`test_cmd` 23→**24**）

`lanc_test_rejects_invalid_numeric_options_and_missing_values`（用含编译错误的 `bad.man` 证明校验在读文件/编译前）：
- **缺值**（选项作末参数）：`--jobs` → `需要一个正整数`；`--timeout` → `需要秒数`；`--retry` → `需要一个正整数`；`--filter` → `需要一个子串`；`--list --jobs` 同样；均 exit 2 + stderr 点名 + stdout 空；
- **取值非法**（追加 `bad.man`）：`--jobs 0/65/abc`、`--jobs=0`、`--jobs=` → `1..=64`；`--timeout abc/3601`、`--timeout=abc`、`--timeout=` → `0..=3600`；`--retry 0/21/abc`、`--retry=0`、`--retry=` → `1..=20`；`--shuffle=abc/=/ -1` → `0..=18446744073709551615`；未知 `-x`/`--nope` → `暂不支持选项`；均 exit 2 + stderr 点名 + stdout 空（不编译/不运行/不列表）；
- **边界正例**：`--jobs 64 --timeout 3600 --retry 20 --shuffle=0` 与 `--jobs=1 --timeout=0 --retry=1 --shuffle`（随机种子）→ `--list` 列出两个测试、exit 0。
- 旧代码同样通过（行为自始正确；本轮**纯补覆盖**，不声称旧代码 FAILED）。

## 2. 清理

- 陈旧 `man-lanc-test-*` 测试目录 4 个（`auto-ph-17884` 12:56、`jobs-7604` 20:32、`opt-filter-19212`=321 旧代码失败实验、`timeout-38552` 21:37）已删；`man-lanc-test-*` 现 0。
- `lanc-*`/`man-dap-*`/`man_lsp-*`/`lanc-doctor*`/`lanc-boot-image-*` 均 0；无我的孤儿进程。

## 3. 验证（快照 `C:\tmp\man-origin-322` = `ddac1fa` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 新测试 **PASS（1.11s）**；`cargo test -p lanc --test test_cmd` → **24 passed / 0 failed（9.25s）**；`cli` 21/21（0.75s）；`bin` 63/63；fmt/clippy 0；
- 落盘 `a31b77d`（`tests/test_cmd.rs` +157；仅 own 1 文件；base=`ddac1fa`）。

## 4. CI / 发布（01:34 认证查询）

- 320 `5341c94` release `50517143553` **cancelled**；319 `b99d067` release cancelled（此前）；318 `68a793a` CI success、release 进行中；windows runner 仍在消化 318–322 CI backlog（`9e87a87`/`3d8a26a`/`b99d067`/`b1cc7d7`/`fbd9fba`/`5341c94`/`2a7883e`/`e2240f7`/`1c96cf2`/`d1abdf9`/`ddac1fa` in_progress）；321 `1c96cf2` release pending；322 `a31b77d` CI 触发。
- **dev-latest 01:34 中间态**：updated `17:29:22Z`（318 release：linux/`SHA256SUMS-linux` 17:29:19/21 已更新 3/3 OK；windows/`SHA256SUMS` 仍 17:22:31/35 = 317）→ **下轮（323）核最终 5/5、3/3**；`docs/l7/acceptance-18.8.md` §0.4 追加「01:34 复核」。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1 → **下一门预期 1503**（=1497+6；主线新轮另计）；`dap` 78、`cli` 21、`test_cmd` **24**、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：`lanc test` 选项校验现覆盖数值/缺值/未知选项/组合（321+322）；其余 `lanc test` 小项、DAP `stepIn`/pause 竞态、静态 `lanc-tests`/`lanc-checks` 目录、§18.8 开放项不变。
