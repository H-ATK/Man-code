# 待修专项第 363 轮：doctor warning 状态契约（360 词表更正的 warning 场景闭环；`cli` 31→32）+ dev-latest 358 release 终核（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 363 轮 = 项目 **221/240**（窗口 22/40）。
> 来源：待修 §3.2 CLI/文档——360 更正 doctor 状态词表（JSON `ok/warning/error/skip` ↔ 文本 `[ok]/[warn]/[FAIL]/[skip]`）后：**error** 场景已在 360 便携包测试闭环（`[FAIL]`/`1 errors`）、**warning** 场景仍无覆盖（351 契约测试默认环境 0 warning/0 error）；若原 351 词表错误未改，warning 场景会直接暴露（`"status":"warn"` 永不命中、`[warn]` 计数错位）。
> 范围：`crates/lanc/tests/cli.rs`（+1 端到端；不改产品代码）；提交 `706d965`（基于 `47b37a8`）。

## 1. 新增端到端（`cli` 31→**32**）

`lanc_doctor_warning_status_contract`（`--target i686-unknown-linux-gnu` 让 D8 产生 1 条 warning）：
- JSON：exit 0；D8 `"status":"warning"` + `"code":"E-DOCTOR-TARGET"`；整体有 warning 状态；
- 文本：exit 0；`[warn] D8`；`0 errors, 1 warnings`；
- **一致性**：JSON 各状态计数 vs 文本 `[ok]/[warn]/[FAIL]/[skip]` 行数逐项相等、总 16；本场景 **warning 恰 1、error 恰 0**；
- 对照：`--target <host>`（host 取自 `env --json`）→ 0 warning（D8 变 ok）。

## 2. 验证（快照 `C:\tmp\man-origin-363` = `47b37a8` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 当前代码 **PASS（1.59s）** → 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**（性质：把 360 更正的词表在 warning 场景闭环；旧 351 词表错误若未更正会在此暴露）。
- 全量 `cargo test -p lanc --test cli` → **31→32（3.33s）**；`bin` 63/63；fmt/clippy 0；无残留。
- 落盘 `706d965`（`tests/cli.rs` +82；仅 own 1 文件；base=`47b37a8`）。

## 3. 主线 / CI / 发布（09:59 认证查询）

- **dev-latest 终核：358 `4d604d8` release `50566539021` completed `success`**（updated 01:57:32）→ dev-latest 一致：updated `01:57:27Z`；**5/5=True**（`SHA256SUMS` 01:57:27）；**3/3=True**（`SHA256SUMS-linux` 01:52:34）；linux 01:52:34、windows 01:57:23 → **362 轮「在途中间态」判断成立**（358 完成 windows 段后自然一致）。
- 后续：362 `d211c84` release `50567626406` in_progress（created 01:57:00；将再次进入「linux 先换、windows 后换」中间态）；361 `82acbaa` release cancelled；360/359 cancelled；363 `706d965` release `50567788129` pending + CI queued。
- CI：windows runner 严重积压（`47b37a8`/`c1fabfd`/`d211c84`/`ab1b0a1`/`0e449c6`/`82acbaa`/`d12782d`/`cfbbe33`/`30f629d`/`76565ae`/`f2f0e8b`/`ba8314e` 等 CI 仍 in_progress；`706d965` queued）→ 下轮核。
- **主线 R4 已落**（`122c1c6`+`c747555`；R4 门 1540 @`9f91f29`；最终 1542；诊断码 101）；**R5 WIP 进行中（未提交、无锁）**：`KNOWN_PITFALLS.md`、`l-borrow/src/check.rs`、`l-codegen-llvm/src/emit.rs`、`l-hir/src/check.rs`、`l-mir/src/lower.rs`、`l-types/src/lib.rs`、`mainline-40-rounds`、`三环`、新 `closure_owned_capture.rs`（**未触碰**；无新提交）。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:59 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 边界 / 下一步

- **计数**：**当前 1542**（R4 最终；R4 门 1540 @`9f91f29` + 356 `lsp` 1 + 357 `cli` 1）；358 `cli` +1 + 359 `dap` +1 + 360 `cli` +1 + 361 `cli` +1 + 362 `lsp` +1 + 363 `cli` +1 → **下一门预期 1548**（=1542+6；主线 R5 另计）；`dap` **101**、`cli` **32**、`lsp` **4**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 边界：doctor warning 场景已闭环（363）；error 场景 360 闭环；D16 空清单/畸形/越界已硬化（360/361）；LSP 未做 definition/completion/documentSymbol/rename/formatting；`inlayHint` 缺 range 仍不过滤；`setBreakpoints` 只支持主源（359）；`stepOut` 显式守护仍未加；§18.8 外部开放项不变。
- 下一步（364）：核 dev-latest（362 release `d211c84` 是否完成；注意再次进入中间态）；取锁回填 363+364；继续待修；观察主线 R5 提交/新待修项。
