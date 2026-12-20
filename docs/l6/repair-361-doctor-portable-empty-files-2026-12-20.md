# 待修专项第 361 轮：D16 空 `files` 清单不得报「便携包完整」（`cli` 30→31）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 361 轮 = 项目 **219/240**（窗口 20/40）。
> 来源：待修 §3.2 打包/验收——360 轮硬化 D16 时留下的边界：`manifest.json` 的 `files` 为**空数组**时，旧 `check_portable` 走 `if bad.is_empty()` → `ok("便携包完整（校验 0 个文件）")`（什么都没校验也报「完整」；exit 0）。空清单不该算通过。
> 范围：`crates/lanc/src/cli.rs`（`check_portable` 空清单检查，+10）、`crates/lanc/tests/cli.rs`（+1 端到端）；提交 `82acbaa`（基于 `d12782d`）。

## 1. 修复（`cli.rs::check_portable`）

`files` 为空 → `fail("D16", "E-DOCTOR-MANIFEST", "manifest 的 `files` 为空（没有可校验的文件）", "重装便携包；如果是自己改的，重跑 `dist/package.ps1` 生成新 manifest")`（exit 1）；非空清单行为不变（缺字段/越界/非法 hex/哈希不符 → 360 已硬化）。

## 2. 新增端到端（`cli` 30→**31**）

`lanc_doctor_portable_manifest_rejects_empty_files`（临时便携布局 `pkg/bin/lanc.exe` + `manifest.json` = `{"schema":1,"files":[]}`，`MAN_HOME` 隔离）：
- `doctor --json` → exit 1；D16 `error` `E-DOCTOR-MANIFEST`；message 含「files` 为空」「没有可校验的文件」；**不含**「便携包完整」；
- 文本 `doctor` → `[FAIL] D16` + `1 errors`、exit 1。

## 3. 验证（快照 `C:\tmp\man-origin-361` = `d12782d` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`空 files 清单应 exit 1`——旧 exit 0、D16 ok（1.02s）→ 新代码 **PASS（1.25s）**。
- 全量 `cargo test -p lanc --test cli` → **30→31（4.05s）**；`bin` 63/63；fmt/clippy 0；清 `lanc-portable-empty-*`；无残留。
- 落盘 `82acbaa`（`cli.rs` +10、`tests/cli.rs` +44；2 文件 +54；仅 own 2 文件；base=`d12782d`）。

## 4. 主线 / CI / 发布（09:54 认证查询）

- **主线 R4 已落**（`122c1c6`+`c747555`；R4 门 1540 @`9f91f29`；最终 1542；诊断码 101）；**R5 WIP 进行中（未提交、无锁）**：`KNOWN_PITFALLS.md`、`l-borrow/src/check.rs`、`l-codegen-llvm/src/emit.rs`、`l-hir/src/check.rs`、`l-mir/src/lower.rs`、`l-types/src/lib.rs`、`mainline-40-rounds`、`三环`、新 `closure_owned_capture.rs`（**未触碰**；无新提交）。
- **dev-latest 中间态需下轮核**：linux/`SHA256SUMS-linux` 已更新 `01:52:34`；windows/`SHA256SUMS` 仍 `01:45:31/27`（= 355 `a1f93bf` release）；**5/5 校验本次为 False**（此前中间态只动 linux 时 windows 集仍自洽；本次可能 358 `4d604d8` release 在 windows 段中断/取消，留下 linux 新、windows 旧的不一致态）→ 下轮第一时间查 release 列表 + `SHA256SUMS` 内容确认；若 358 release 取消导致，如实记为「dev-latest 中间态待重发（mainline/发布流程处理）」。
- CI：359 `ba8314e` release cancelled；358 `4d604d8` release 状态待核；360 `30f629d` release pending；356/357 release cancelled；CI in_progress（windows runner 严重积压）。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:54 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布；当前中间态不完整，按「未发布」口径）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1542**（R4 最终；R4 门 1540 @`9f91f29` + 356 `lsp` 1 + 357 `cli` 1）；358 `cli` +1 + 359 `dap` +1 + 360 `cli` +1 + 361 `cli` +1 → **下一门预期 1546**（=1542+4；主线 R5 另计）；`dap` **101**、`cli` **31**、`lsp` **3**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 边界：D16 仍是「内容没变」校验（不是签名）；空 `files` 已 error（361）；`files` 里有重复条目/顺序不敏感/`bytes` 字段未校验（只查 sha256；`bytes` 是信息字段）；`--version extra`/`--help extra` 仍宽松；`target add` 仍接受未知 triple 字符串；LSP 未做 definition/completion/documentSymbol/rename/formatting；`stepOut` 显式守护仍未加；§18.8 外部开放项不变。
- 下一步（362）：**先核 dev-latest 中间态/358 release**；取锁回填 361+362；继续待修；观察主线 R5 提交/新待修项。
