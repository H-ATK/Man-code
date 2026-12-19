# 待修专项第 325 轮：静态测试目录 `lanc-checks`/`lanc-tests` 陈旧清理（>15min 文件自动清扫；实测 18.37MB→0.66MB）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 325 轮 = 项目 **183/200**（窗口 26/40）。
> 来源：待修 §3.2「临时目录卫生」——`lanc-checks`（`tests/checks.rs` 静态 `%TEMP%\lanc-checks`）与 `lanc-tests`（`tests/cli.rs` 静态 `%TEMP%\lanc-tests`）跨轮复用、**从不清理**（前几轮一直记为「静态目录未清」边界）：实测 `lanc-checks` **874 文件 / 18.37 MB**，其中 **21 个陈旧大产物**（最早 12-13 16:11）占 ~17.7MB，且退役/改名测试留下的文件会永久遗留。
> 范围：`crates/lanc/tests/checks.rs`（`sweep_tree`/`sweep_stale` + `dir()` 首次清扫 + 1 测试）、`crates/lanc/tests/cli.rs`（`sweep_stale_tests_dir` + `temp_source` 首次清扫 + 1 测试）；不改产品代码；提交 `faf98f7`（基于 `5c55236`）。

## 1. 方案（安全阈值）

- **每次测试二进制首次使用静态目录时**（`OnceLock`），递归清理 **mtime 超过 15 分钟**的旧文件；顺手删除**空子目录**；新鲜文件保留。
- 阈值依据：`checks` 全量 ≈160s、门内 `checks` ≈2.7min、`cli` ≈2s → **本 run 与并发 run 正在使用的文件都 <15min**，不会被误删；>15min 的只可能是往轮遗留（测试每次 `source()`/`create_dir_all` 重建所需内容：`mansproj`/`libspan`/`libdbg` 均由测试自建，已核对）。
- 仅测试代码；不依赖外部工具；`set_modified` 造旧文件用于单测。

## 2. 回归测试（各 +1：`checks` 363→**364**、`cli` 21→**22**）

- `checks.rs::stale_static_check_dir_entries_are_swept`：造 30min 旧文件 + 新鲜文件 + 子目录（混旧/新、纯旧）→ `sweep_stale` 后：旧文件清、新鲜留、含新文件的子目录留、只剩旧文件的子目录删；再 sweep 幂等不误删新鲜。
- `cli.rs::stale_static_test_dir_entries_are_swept`：`lanc-tests` 同语义（旧清/新留/幂等）。
- 旧代码无此清扫（新功能，无「旧代码 FAILED」；旧代码下旧文件不会被删——实测数据见下）。

## 3. 验证（快照 `C:\tmp\man-origin-325` = `5c55236` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **实测清理效果**：`lanc-checks` **874 文件 / 18.37 MB / older15min=21** → 清扫后 **853 文件 / 0.66 MB / older15min=0**（**21 个陈旧大产物清掉 ≈17.7 MB**；其中最早 12-13 16:11）；`lanc-tests` 22 文件 / 0.13 MB 无陈旧（不变）。清扫后跑全量 checks，目录稳定 853 文件 / 0.66 MB。
- 清扫后全量：`cargo test -p lanc --test checks` → **364 passed / 0 failed / 1 ignored（159.36s）**；`--test cli` → **22 passed（1.86s）**；`--bin lanc` → 63/63；fmt/clippy 0。
- 落盘 `faf98f7`（`tests/checks.rs` +75、`tests/cli.rs` +39；2 文件 +114；仅 own 2 文件；base=`5c55236`）。

## 4. CI / 发布（01:47 认证查询）

- **dev-latest 一致**（updated `17:44:36Z`）：`SHA256SUMS` 5/5 **OK**、`SHA256SUMS-linux` 3/3 **OK**；= **322 `a31b77d` release success**（linux/deb 17:39:46；windows/`SHA256SUMS` 17:44:36）。
- 323 `0b73a78` CI success / release cancelled（并发）；324 `b2571cd` release `50518895434` in_progress；325 `faf98f7` CI 触发；`5e773b8`/`fe69fea`/`b2571cd`/`5c55236` CI 仍在 windows runner 排队 → 下轮（326）核 324/325 CI 与 release 后 dev-latest。
- `docs/l7/acceptance-18.8.md` §0.4 追加「01:47 最终核对」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：**当前 1497**（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks` +1 与 `cli` +1（323/324 不增）→ **下一门预期 1505**（=1497+8；主线新轮另计）；`dap` 78、`cli` **22**、`test_cmd` 24、`checks` **364**/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：15min 阈值下，**超过 15min 仍在运行的极端长跑测试**（不存在于当前套件；最慢 QEMU/checks ≤ ~3min）才会被并发清扫误伤；`lanc-checks` 大小仍随本轮测试名数量波动（~0.7MB 常态；若产生大 ELF 会保留至下轮清扫前）；`lanc-tests` 极小；DAP/`lanc test`/§18.8 开放项不变。
