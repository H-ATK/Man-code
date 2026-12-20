# 待修专项第 376 轮：D16 校验 manifest 的 `bytes` 字段（此前只校 sha256）+ 回归（`checks` 369→370）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 376 轮 = 项目 **234/240**（窗口 35/40）。
> 来源：待修 §3.2 打包/验收 + D16——`dist/package.ps1` / `dist/package.sh` 的 `manifest.json` 每条都写 `path`/`bytes`/`sha256`，但 `check_portable`（D16）**只校 sha256**：清单里 `bytes` 写错/陈旧（打包脚本 bug、手工改 manifest）D16 仍 `[ok]`。`bytes` 字段此前完全未校验。
> 范围：`crates/lanc/src/cli.rs`（D16 +27/−1）、`crates/lanc/tests/checks.rs`（+1 端到端，+69）；提交 `17ed65a`（基于 `f9ed172`）。

## 1. 修复（`check_portable`）

- `bytes` **存在时**：必须是非负整数（有限、`fract()==0`）且等于实际文件大小；否则该条 error：
  - 不符 →「`<rel>`（bytes 不符：manifest N vs 实际 M）」；
  - 非整数/字符串/null →「`<rel>`（bytes 字段非法：应为非负整数）」。
- **缺 `bytes`**：仍只校 sha256（兼容手写/旧清单）。
- **与 sha 互不替代**：bytes 不符与 sha256 不符可同时报（各自独立 push）——开发中曾因 bytes 不符提前 `continue` 导致 360 的「哈希不符 → `sha256 不符`」回归，已改为两条都报并复跑 360 测试。
- 说明：D16 早已容忍 `manifest.json` 的 UTF-8 BOM（`cli.rs:898-900`，360 轮起；待修旧注「manifest.json 仍不剥 BOM」已更正）。

## 2. 新增端到端（`checks` 369→**370**）

`doctor_d16_checks_manifest_bytes_when_present`（便携布局 `bin/lanc.exe` + `README.md`="hello" 5 字节；sha 写死 `2cf24dba…9824`；`MAN_HOME` 隔离）：
1. `bytes:6` + sha 正确 → **exit 1** + `E-DOCTOR-MANIFEST` +「bytes 不符」+ `README.md`（旧代码只校 sha → `[ok]` exit 0）；
2. `bytes:5` → D16 `[ok]`「便携包完整」、exit 0；
3. `bytes:"5"`（字符串）→ exit 1 + `E-DOCTOR-MANIFEST` +「bytes 字段非法」；
4. 缺 `bytes`（只 `path`+`sha256`）→ D16 `[ok]` exit 0（旧行为不变）。

## 3. 验证（快照 `C:\tmp\man-origin-376` = `f9ed172`+2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`bytes 不符应 exit 1：[ok] D1 lanc 0.1.0 …`（旧出口 0，1.24s）→ 新代码 **PASS（1.15s）**。
- 回归：`cli` **36/36**（4.68s，含 360 hardening / 361 空 files）；`checks doctor_` 4/4；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `17ed65a`（`cli.rs` +27/−1、`checks.rs` +69；仅 own 2 文件；base=`f9ed172`）。

## 4. 主线 / 发布（10:42 认证查询）

- **dev-latest 一致**（`02:38:04Z`；`SHA256SUMS`/win/linux 02:38:03/02:37:58/02:33:23）= **`0107cd8`（370 修复）release `50570095595` success**；`843ca8d`（374 测试）release `50571171985` **in_progress**；`b9a4158`（375 help）release `50571391048` **pending**；`17ed65a` 将触发；`dfce917`/`09dda89`/`a2164f8` release cancelled；`31108e3` success；362/363/364a failure（历史=359 回归）→ 下轮核终态。
- **主线 D90 已定**（`e878a7d`：1.0/Gate-L 全部功能必须实现、不后置/不省略；完成度约 60–65%）；**R5 已落/收口**（`043d5fd`+`5347fba`；R5 门 1552 @`6dcdf6f`；最终 1554）；**R6 WIP 进行中（未提交、无锁）**：`l-borrow/src/check.rs`、`l-hir/src/check.rs`、`KNOWN_PITFALLS.md`、`mainline-40-rounds`、`设计文档/10`、`17`、`21`、`22`、新 `crates/lanc/tests/ref_container_borrow.rs`（13.4KB）、新 `gap-03-ref-container-borrow` 证据（**未触碰**；无新提交）。
- **计数**：**当前 1554**（R5 最终）；367 `dap` +1 + 369 `cli` +1 + 370 `checks` +1 + 371 `checks` +1 + 372 `checks` +2 + 373 `cli` +1 + 374 `lsp` +1 + 375 `cli` +1 + 376 `checks` +1 → **下一门预期 1564**（=1554+10；368 无新测试；主线 R6 另计）；`dap` **102**、`cli` **36**、`lsp` **6**、`fmt` **7**、`closure_owned_capture` **3**、`checks` **370/1 ignored**、`enum_drop` **3**、`test_cmd` 24、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）；完成度约 60–65%（D90 主线口径）。
- 下一步（377）：核 `843ca8d`/`b9a4158`/`17ed65a` release / dev-latest 终态与 R6 动向；取锁回填 376+377；继续待修；观察主线 R6/D90。
