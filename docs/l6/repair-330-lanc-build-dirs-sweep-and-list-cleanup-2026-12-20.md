# 待修专项第 330 轮：`lanc-<pid>` 旧构建目录清扫（checks 首次使用；实测 15→0）+ 待修清单清理（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 330 轮 = 项目 **188/200**（窗口 31/40）。
> 来源：待修 §3.2「临时目录卫生」——`checks` 里不少测试跑 `lanc --emit-ir`（无 `-o`）：按 300 的「无 `-o` 且不 `--run` 默认产物留在 `%TEMP%\lanc-<pid>`」设计，每次全量 checks 会累积十余个 `lanc-<pid>` 目录（实测 **15 个**，`a.out`/`out.ll`/`link.ld`/`out.o`，01:41–01:46）；另发现 3 个陈旧 `lanc-cli-help-*`（旧代码实验遗留）。
> 范围：`crates/lanc/tests/checks.rs`（`sweep_stale_lanc_build_dirs` + `dir()` 首次触发 + 1 测试）、`规划清单/Man语言-待修清单.md`（清单清理：过期边界/计数）；提交 `a8f70ed`（基于 `0e33dcd`）。

## 1. 改动（`tests/checks.rs`）

- `dir()` 的 `OnceLock` 首次触发里，除 325 的 `sweep_stale(&d)`（`lanc-checks`/`lanc-tests` 静态目录 >15min）外，新增 **`sweep_stale_lanc_build_dirs()`**：
  - 遍历 `%TEMP%`，只匹配名字严格为 `lanc-<数字>` 的目录；取**目录内文件最新 mtime**（无文件退回目录 mtime）；最新 < now-15min → `remove_dir_all`；
  - 正在构建/并发 run 的目录有新文件 → 保留；非 `lanc-<数字>`（如 `lanc-cli-help-*`、`lanc-checks`）不碰；幂等。
- 阈值依据同 325：单次 `lanc` 编译/emit <1min；>15min 无任何文件更新的 `lanc-<pid>` 只可能是崩溃/历史遗留；`--emit-asm` 无 `-o` 打印的 `a.out.s` 路径属「>15min 后可能被清」的既有临时语义（边界）。
- 回归测试 `stale_lanc_build_dirs_are_swept`（`checks` 364→**365**）：造旧文件（mtime 30min）的 `lanc-<假pid>` 目录 + 新鲜目录 + 非 `lanc-<数字>` 目录 → 旧删/新鲜留/其它不碰/幂等。

## 2. 验证（快照 `C:\tmp\man-origin-330` = `0e33dcd` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **实测清理**：跑新测试/清扫前 `lanc-*` **15 个**（01:41–01:46，>15min）→ 清除为 **0**；随后全量 `checks` 新产生 **8 个**本轮新鲜目录（`lanc-14604`/`9654` 等，2–4 文件）→ 按设计保留（下一轮 >15min 后自动清）；另清 3 个陈旧 `lanc-cli-help-*`（18744/35672/35832）。
- 全量 `cargo test -p lanc --test checks` → **365 passed / 0 failed / 1 ignored（160.71s）**；`cli` 22/22（0.82s）；`bin` 63/63；fmt/clippy 0；`lanc-checks` 853 文件/0.66MB、`lanc-tests` 22 文件/0.13MB（325 清扫后稳定）。
- 落盘 `a8f70ed`（`tests/checks.rs` +99/−1；仅 own 1 文件；base=`0e33dcd`）。

## 3. 待修清单清理（同一轮锁内）

- **`lanc dap` 项**：标题计数 `dap` 61/61、bin 单测 62 → **`dap` 85/85、bin 单测 63（2026-12-20 修复 AI 复核）**；`仍未做` 中过期句「运行中其它请求排队，`terminate`/`disconnect` 永不停止时需等停止」→ 改为「运行中其它请求（`setBreakpoints`/`threads`/`stackTrace`/`evaluate` 等）仍排队到下次停下（**329 已把 `terminate`/`disconnect` 改为立即处理**：kill / 保活脱离）」；`已修` 追加 329 事实。
- **临时目录卫生项**：标题补 `+316+317+325+330`；`仍未做/边界` 中过期句「`lanc-tests` … 与 `lanc-checks` … 未清」→ 改为「**325 已加静态目录 >15min 陈旧清扫**（`lanc-checks` 18.37MB→0.66MB；本 run/并发 run 保留）；**330 起 checks 首次使用也清 >15min 的 `lanc-<pid>` 旧构建目录**（15→0；本轮 8 个新鲜保留）」；追加 330 事实。
- （事实均以本轮/前几轮实测与提交为准；不改任何未验证结论。）

## 4. CI / 发布（02:10 认证查询）

- **dev-latest 一致**（updated `18:09:41Z`）：`SHA256SUMS` 5/5 **OK**、`SHA256SUMS-linux` 3/3 **OK**；= **326 `3c63efe` release success**（deb 172,603,230 B @18:05:10Z；linux sums @18:05:13Z；windows full 153,196,315 B @18:09:37Z；`SHA256SUMS` @18:09:41Z）；327 `c366899` release pending；328 `f0c8904` release cancelled（并发）；329 `68b7dbc` release in_progress；330 `a8f70ed` CI 触发 → 下轮（331）核 327/329 release 最终。
- `docs/l7/acceptance-18.8.md` §0.4 追加「02:10 最终核对」；§1 结论/开放项不变（326–330 为 DAP 支线/测试/临时目录卫生，不改安装判据/产品版本）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks`/`cli` 各 +1、326 `dap` +1、327 `dap` +2、328 `dap` +2、329 `dap` +2、330 `checks` +1 → **下一门预期 1513**（=1497+16；主线新轮另计）；`dap` **85**、`cli` 22、`test_cmd` 24、`checks` **365**/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：`--emit-ir`/`--emit-mir`/`--check` 无 `-o` 仍按 300 保留 `%TEMP%\lanc-<pid>` 默认产物（本轮只清 >15min 旧目录，不改 300 语义）；`--emit-asm` 无 `-o` 的 `a.out.s` 路径 >15min 后可能被清；`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等不变；§18.8 开放项不变。
