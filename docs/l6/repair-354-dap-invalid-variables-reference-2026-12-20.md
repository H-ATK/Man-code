# 待修专项第 354 轮：无效 `variablesReference` 不得静默回寄存器（`dap` 99→100）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 354 轮 = 项目 **212/240**（窗口 13/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——`scopes` 约定的有效 `variablesReference` 是 `1`=Registers、`2`=当前帧 Locals、`100+N`=调用者帧 N 的 Locals、`≥1000`=聚合子变量；旧 `variables` 把**其余（`0`、`3..99`）走 `else` 分支当寄存器返回**——客户端拿过期/错引用（如 `ref=0`）会得到一堆寄存器（误导）；301 已让 `100+N` 越界报错、`≥1000` 越界返回空（既有边界），但无效引用未校验。
> 范围：`crates/lanc/src/dap.rs`（`variables` 引用校验，+8）、`crates/lanc/tests/dap.rs`（+1 端到端）；提交 `0ce0f58`（基于 `d2f635b`）。

## 1. 修复（`dap.rs::variables`）

- 停住（`self.debugger.is_some()`）时：`reference` 不在有效集合 `{1, 2} ∪ [100, ∞)` → failure「`variables 的 variablesReference={reference} 无效（有效：1=Registers、2=当前帧 Locals、100+N=调用者帧 N 的 Locals、≥1000=聚合子变量）`」；
- `100+N` 越界仍报「越界」（301 既有）；`≥1000` 聚合越界仍返回空（既有边界）；未停止/无 debugger 保持既有「返回空」；`ref=1`（Registers）、`ref=2`（当前帧 Locals）、`100+N`（调用者帧）行为不变。

## 2. 新增端到端（`dap` 99→**100**）

`dap_variables_invalid_reference_errors`（循环体行断点停住）：
- `ref=1` → success + 寄存器列表；`ref=2` → success + Locals 含 `i`；
- `ref=0/3/50/99` → **failure 含「无效」且无 `variables` 列表**（不得静默回寄存器）；
- `ref=100` → failure 含「越界」（301 既有）；
- 清断点后 `continue` → `exited exitCode=0`。

## 3. 验证（快照 `C:\tmp\man-origin-354` = `d2f635b` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`variablesReference=0 应 failure 含「无效」`（旧 `success:true` 返回 rip/rsp/rbp… 寄存器列表；1.81s）→ 新代码 **PASS（0.80s）**。
- 探针插曲：初版测试在循环体 bp 停住后直接 `continue` → 下一轮循环又命中同一 bp（`wait_for exited` 超时），改为先 `setBreakpoints []` 清断点再 `continue`（测试设计修正，非产品问题）。
- 全量 `cargo test -p lanc --test dap` → **99→100（15.50s）**；`bin` 63/63；fmt/clippy 0；无 `vr` 残留与 `man-dap-*` 目录。
- 落盘 `0ce0f58`（`dap.rs` +8、`tests/dap.rs` +132；2 文件 +140；仅 own 2 文件；base=`d2f635b`）。

## 4. 主线 / CI / 发布（09:23 认证查询）

- **主线 R4 进行中**：mainline 09:16:59 取锁（至今 ≥7min，未释放）；WIP：`KNOWN_PITFALLS.md`、`crates/l-borrow/src/move_check.rs`、`crates/l-frontend/src/diag.rs`、`docs/l9.5/mainline-40-rounds-2026-12-20.md`、`规划清单/Man三环Gate清单.md`、`设计文档/08,09,10`、新 `crates/lanc/tests/move_out_of_ref.rs`（**未触碰**）；无新提交。
- **dev-latest**：`01:17:15Z` 中间态（linux 01:17:15 已更新；windows/`SHA256SUMS` 仍 01:08:38/42 = 348 release）→ 下轮核最终（应为 350 `db617e3` release）。
- CI：350 `db617e3` release in_progress；`3138f5b`/`7e79c76` release pending；`e9cdc3a` release cancelled；345–354 CI in_progress（windows runner 慢）→ 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:23 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1533**（R3 最终；R3 门 1531 @`2b04894` + 349 `cli` 1 + 350 `lsp` 1）；351/352/353 各 `cli` +1 + 354 `dap` +1 → **下一门预期 1537**（=1533+4；主线 R4 另计）；`dap` **100**、`cli` **27**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2、`lsp` 1。
- 边界：`variables` 未停止仍返回空（既有）；`ref≥1000` 越界仍空（既有）；`scopes` 未停止仍空；doctor 未知 triple 仍宽松；LSP 未做 definition/completion/documentSymbol/rename/formatting；`stepOut` 显式守护仍未加；多线程/CFI/内联等长期边界；§18.8 外部开放项不变。
- 下一步（355）：核 dev-latest 最终与 CI；**取锁**：回填 353+354+355（若 R4 仍持锁顺延并如实记录）；继续待修；观察主线 R4 提交/新待修项。
