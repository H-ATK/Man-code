# 待修专项第 369 轮：`lanc new` 脚手架 → `lanc build` → `lanc run` 端到端（`cli` 33→34）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 369 轮 = 项目 **227/240**（窗口 28/40）。
> 来源：待修 §3.2 打包/验收 + CLI——此前只有 `new hello` 生成 `mans.toml` 的内容检查（checks.rs）与 `pkg`/`build` 各自单测；**「`lanc new` 新建项目 → 项目内 `lanc build` 产出 `target/<name>.exe` → 项目内 `lanc run` 透传程序退出码」整条用户旅程未端到端**。
> 范围：`crates/lanc/tests/cli.rs`（+1 端到端；不改产品代码）；提交 `cc8142e`（基于 `6f6cbc4`）。

## 1. 新增端到端（`cli` 33→**34**）

`lanc_new_project_build_run_end_to_end`（临时 cwd + 临时 `MAN_HOME`）：
1. `lanc new demo` → exit 0；`demo/mans.toml`（含 `name`/`demo`/`0.1.0`）、`demo/src/main.man`（`fn main() i64` + `return 0`）；
2. 项目内 `lanc build` → exit 0；产出 **`demo/target/demo.exe`**；输出含「已构建」「demo.exe」；
3. 项目内 `lanc run`（`return 0`）→ **exit 0**；
4. 改 `main.man` 为 `return 7` → `lanc build` 重建 exit 0；`lanc run` → **exit 7**（透传程序退出码）。

## 2. 验证（快照 `C:\tmp\man-origin-369` = `6f6cbc4` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 当前代码 **PASS（2.92s）** → 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**。
- 全量 `cargo test -p lanc --test cli` → **33→34（4.56s）**；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清 `lanc-cli-help-*` 4 个（旧帮助实验遗留）。
- 落盘 `cc8142e`（`tests/cli.rs` +81；仅 own 1 文件；base=`6f6cbc4`）。

## 3. 主线 / CI / 发布（10:20 认证查询）

- **主线 R5 已落/收口**（`043d5fd`+`5347fba`；R5 门 1552 @`6dcdf6f`；最终 1554）；**R6 WIP 已开始（未提交、无锁）**：`crates/l-borrow/src/check.rs`、`crates/l-hir/src/check.rs`（**未触碰**；与我的 1 文件无重叠）；无新主线提交。
- **dev-latest 一致（364 P0 修复版）**：updated `02:14:49Z`；5/5+3/3 True = **`6ad8b2c` release `50568203442` success**（linux 02:09:44、windows 02:14:45）。
- 后续在途：`31108e3`（367 测试）release `50569240336` **in_progress**；`cc327db`（368 测试稳健）release `50569637984` **pending**；`4b4515d`/`91c4ae2`/`bb0e099` cancelled；362/363/364a failure（历史=359 回归）。
- **计数**：**当前 1554**（R5 最终；R5 门 1552 `6dcdf6f` + 365 lsp 1 + 366 cli 1）；367 `dap` +1 + 369 `cli` +1 → **下一门预期 1556**（=1554+2；368 无新测试；主线 R6 另计）；`dap` **102**、`cli` **34**、`lsp` **5**、`fmt` **7**、`closure_owned_capture` **3**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。
- 下一步（370）：核 `31108e3`/`cc327db` release / dev-latest 终态与 R6 动向；取锁回填 369+370；继续待修；观察主线 R6。
