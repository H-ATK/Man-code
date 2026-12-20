# 待修专项第 372 轮：UTF-8 BOM 容忍（`mans.toml` / `mans.lock` / `target.toml`）+ 端到端（`checks` 367→369）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 372 轮 = 项目 **230/240**（窗口 31/40）。
> 来源：待修 §3.2 打包/文档修复 + Windows 健壮性——Windows 记事本 / PowerShell 5 `Set-Content -Encoding UTF8` 保存的 TOML 常带 **UTF-8 BOM（EF BB BF）**；`fmt` 早已有 BOM 测试（容忍），但 **TOML 入口未处理**：
> - 带 BOM 的 `mans.toml` → `lanc build`「错误：第 1 行：键值对必须写在某个表里」exit 2；`lanc pkg lock` → `E-PKG-TOML` exit 1；
> - 带 BOM 的 `mans.lock` → `lanc pkg verify` 误报不一致；
> - 带 BOM 的 `target.toml` → `target add --file`「target.toml 第 1 行：不是 key = value」exit 2。
> 范围：`crates/lanc/src/pkg.rs`（+4）、`crates/lanc/src/targets.rs`（+3）、`crates/lanc/src/main.rs`（+3）、`crates/lanc/tests/checks.rs`（+2 端到端，+109）；提交 `09dda89`（基于 `e878a7d`）。

## 1. 修复

- `pkg::parse_manifest`：入口 `text.strip_prefix('\u{feff}')`（只剥开头一次）→ 覆盖 `mans.toml`（build/run/pkg/doctor D12 等所有 `load_manifest` 路径）。
- `targets::parse`：入口同样剥 BOM → 覆盖 `target.toml`（`target list`/`target add --file` 目录与 tar 形态）。
- `main::run_pkg` 的 `verify`：读出的 `mans.lock` 比较前剥开头 BOM（工具写出的 lock 无 BOM；**真实内容不一致仍照常 `E-PKG-LOCK` exit 1**）。

## 2. 新增端到端（`checks` 367→**369**，+2）

- `bom_in_mans_toml_lock_and_build_is_tolerated`：
  1. BOM `mans.toml` → `lanc build` exit 0 且产出 `target/demo.exe`；`lanc pkg lock` exit 0 且写出 `mans.lock`（断言 lock 不带 BOM）；
  2. 给 `mans.lock` 前加 BOM → `lanc pkg verify` **exit 0**（不误报）；
  3. 篡改 lock 内容（带 BOM）→ `pkg verify` **exit 1 + E-PKG-LOCK**（容忍不掩盖真错误）。
- `bom_in_target_toml_is_tolerated`：BOM `target.toml` → `target add --file <目录>` exit 0、装到 `targets/bom-unknown-none/`、`target list` 可见、`target remove` 成功。

## 3. 验证（快照 `C:\tmp\man-origin-372` = `23dde8e`+4 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 2/2 FAILED**（1.19s）：`BOM target.toml 的 target add --file 应 exit 0：错误：target.toml 第 1 行：不是 key = value`；`BOM mans.toml 的 lanc build 应 exit 0：错误：第 1 行：键值对必须写在某个表里`。
- 新代码 **2/2 PASS（1.16s）**；`target_add_file` 2/2；`package_` 3/3；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `09dda89`（`pkg.rs` +4、`targets.rs` +3、`main.rs` +3、`checks.rs` +109；4 文件 +119；仅 own 4 文件；base=`e878a7d`）。

## 4. 主线 / 决策 / 发布（10:29 认证查询）

- **主线新决策 `e878a7d`（D90）**：1.0/Gate-L **功能完整性裁决**——全部功能必须实现、不后置/不省略（OQ-U-05/06/07/08/09、GL-04b、UEFI、GL-11、GL-08/09/10、手册/dogfood/契约/COMMON-01）；**完成度下调至约 60–65%**（主线共享文档，本 AI 未触碰；待修同步口径）。
- **主线 R5 已落/收口**（`043d5fd`+`5347fba`；R5 门 1552 @`6dcdf6f`；最终 1554）；**R6 WIP 进行中（未提交、无锁）**：`crates/l-borrow/src/check.rs`、`crates/l-hir/src/check.rs`、`KNOWN_PITFALLS.md`、`docs/l9.5/mainline-40-rounds-2026-12-20.md`、`设计文档/10`、`17`、`21`、`22`、新 `crates/lanc/tests/ref_container_borrow.rs`（13.4KB）、新 `docs/l9.5/gap-03-ref-container-borrow-2026-12-20.md`（**未触碰**；无新提交）。
- **dev-latest 一致**（`02:25:53Z`；5/5+3/3=True）= **`31108e3` release `50569240336` success**（R5 代码 + 367 测试构建）；后续：`0107cd8` release `50570095595` **in_progress**；`a2164f8` release `50570358510` pending；`09dda89` 将触发；`cc8142e`/`cc327db` release cancelled；362/363/364a failure（历史=359 回归）。
- **计数**：**当前 1554**（R5 最终）；367 `dap` +1 + 369 `cli` +1 + 370 `checks` +1 + 371 `checks` +1 + 372 `checks` +2 → **下一门预期 1560**（=1554+6；368 无新测试；主线 R6 另计）；`dap` **102**、`cli` **34**、`lsp` **5**、`fmt` **7**、`closure_owned_capture` **3**、`checks` **369/1 ignored**、`enum_drop` **3**、`test_cmd` 24、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）；D90 后完成度约 60–65%（主线口径）。
- 下一步（373）：核 `0107cd8`/`a2164f8`/`09dda89` release / dev-latest 终态与 R6 动向；取锁回填 372+373；继续待修；观察主线 R6/D90 落地。
