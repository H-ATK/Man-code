# 待修专项第 366 轮：doctor D12 包内自检正/负路径（`cli` 32→33）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 366 轮 = 项目 **224/240**（窗口 25/40）。
> 来源：待修 §3.2 打包/验收 + doctor——D12（cwd 有 `mans.toml` 时跑 `pkg verify`）此前只有默认环境（包外）的 `[skip]` 覆盖；**包内正路径**（ok「mans.toml / mans.lock 一致」）与**负路径**（lock 不一致 → error `E-DOCTOR-PKG`、exit 1）未测。
> 范围：`crates/lanc/tests/cli.rs`（+1 端到端；不改产品代码）；提交 `4b4515d`（基于 `32d6dd5`）。

## 1. 新增端到端（`cli` 32→**33**）

`lanc_doctor_package_check_d12_ok_and_fail`（临时包目录 + 临时 `MAN_HOME`）：
1. 写 `mans.toml`（`[package] name="demo" version="0.1.0"`）→ `pkg lock` exit 0 并生成 `mans.lock`；
2. **包内 doctor**：`doctor --json` exit 0；D12 `"status":"ok"` +「mans.toml / mans.lock 一致」；文本 `[ok]   D12`；
3. **篡改 `mans.lock`**（`# tampered`）→ `doctor --json` exit 1；D12 `"status":"error"` + `"code":"E-DOCTOR-PKG"` + message 含 `pkg verify`；文本 `[FAIL] D12` + `1 errors`。

## 2. 验证（快照 `C:\tmp\man-origin-366` = `32d6dd5` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 当前代码 **PASS（1.56s）** → 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**。
- 全量 `cargo test -p lanc --test cli` → **32→33（3.66s）**；`bin` 63/63；fmt/clippy 0；`cargo check --target x86_64-unknown-linux-musl -p lanc` 0；无残留。
- 落盘 `4b4515d`（`tests/cli.rs` +66；仅 own 1 文件；base=`32d6dd5`）。

## 3. 主线 / CI / 发布（10:11 认证查询）

- **主线 R4 已落**（`122c1c6`+`c747555`；R4 门 1540 @`9f91f29`；最终 1542；诊断码 101）；**R5 WIP 进行中（未提交、无锁）**：`KNOWN_PITFALLS.md`、`l-borrow/src/check.rs`、`l-codegen-llvm/src/emit.rs`、`l-hir/src/check.rs`、`l-mir/src/lower.rs`、`l-types/src/lib.rs`、`mainline-40-rounds`、`三环`、新 `closure_owned_capture.rs`（**未触碰**；无新提交）。
- **发布（仍在途）**：`6ad8b2c`（364 P0 修）release `50568203442` **in_progress**（linux 段 success 并在 02:09:44 上传；windows 段排队）；`bb0e099` release cancelled（被新推送 supersede）；`91c4ae2`（365 flake 修）release `50568797084` pending；366 `4b4515d` release 将触发。
- **dev-latest 中间态**（`02:09:44Z`）：linux/`SHA256SUMS-linux` = `6ad8b2c` 构建；windows/`SHA256SUMS` 仍 `01:57:27/23`=358 `4d604d8`；3/3=True；5/5 False（同 362/365 型）→ 待某次 release 完成 windows 段后自然一致（并发取消使“谁先完成”不可控；当前无新失败）。
- **计数**：**当前 1542**（R4 最终）；358 `cli` 1 + 359 `dap` 1 + 360 `cli` 1 + 361 `cli` 1 + 362 `lsp` 1 + 363 `cli` 1 + 364 `fmt` 1 + 365 `lsp` 1 + 366 `cli` 1 → **下一门预期 1551**；`dap` **101**、`cli` **33**、`lsp` **5**、`fmt` **7**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布；当前 linux 已换 364 修复版、windows 待换）。
- 下一步（367）：核 release/dev-latest 终态；取锁回填 366+367；继续待修；观察 R5。
