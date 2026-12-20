# 待修专项第 355 轮：`textDocument/inlayHint` 按请求 `range` 过滤（`lsp` 1→2）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 355 轮 = 项目 **213/240**（窗口 14/40）。
> 来源：待修 §3.2 支线（LSP）——`lsp --help` 声明 `textDocument/inlayHint` 已实现，但旧实现**忽略请求里的 `range`**，编辑器只请求可视区时也返回整文件全部提示（越界提示/浪费；LSP 规范要求只返回 range 内提示）。350 轮加的端到端已固定 `inlayHint` 协议形状，本轮补 range 语义。
> 范围：`crates/lanc/src/lsp.rs`（handler 解析 range + `inlay_hints` 过滤，+44/−2 左右）、`crates/lanc/src/cli.rs`（lsp 帮助同步「按请求 range 过滤」）、`crates/lanc/tests/lsp.rs`（+1）、`crates/lanc/tests/cli.rs`（帮助 needle）；提交 `a1f93bf`（基于 `afb7488`）。

## 1. 修复（`lsp.rs`）

- `textDocument/inlayHint` handler 解析 `params.range`：`start.line/character`、`end.line/character`（缺 `range`/缺 `line` 字段 → 不过滤，保持既有行为）；
- `inlay_hints(uri, files, range: Option<(f64,f64,f64,f64)>)`：LSP 约定 **start 含、end 排他**，行内比 `character`：`(l > sl || (l == sl && c >= sc)) && (l < el || (l == el && c < ec))`；范围外的 hint 跳过；
- `lsp --help` 同步：`textDocument/inlayHint（按请求 range 过滤）`。

## 2. 新增端到端（`lsp` 1→**2**）

`lsp_inlay_hint_honors_range`（源码：行 1 显式 `let x: i64`；行 2 `let y = x + 2i64`、行 3 `let z = y + 3i64` 两处推断）：
1. `range 0..2`（行 0 起、行 2 字符 0 止，end 排他）→ **`result: []`**（0 条；行 2 的提示在边界外）；
2. `range 2..3` → 恰 1 条、`line: 2`、`: i64`、**不含 `line: 3`**；
3. `range 2..4` → 2 条（行 2、行 3）；
4. 不带 `range` → 2 条（既有行为不变）。

## 3. 验证（快照 `C:\tmp\man-origin-355` = `afb7488` + 4 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`range 0..2 内不应有 inlayHint`，旧返回 `[{"position":{"line":2,...},"label":": i64","kind":2},{"line":3,...}]`（完全忽略 range；1.07s）；旧帮助缺「按请求 range 过滤」→ FAILED。
- 新代码 **PASS（1.08s）**；`cargo test -p lanc --test lsp` **1→2（1.09s）**；`--test cli` **27/27（1.68s）**；`bin` 63/63；fmt/clippy 0；无残留。
- 落盘 `a1f93bf`（`lsp.rs` +44/−2、`cli.rs` +1/−1、`tests/lsp.rs` +95、`tests/cli.rs` +1；4 文件 +138/−4；仅 own 4 文件；base=`afb7488`）。

## 4. 主线 / CI / 发布（09:29 认证查询）

- **主线 R4 进行中**：mainline 09:16:59 取锁（至今 ≥12min，未释放）；WIP：`KNOWN_PITFALLS.md`、`crates/l-borrow/src/move_check.rs`、`crates/l-frontend/src/diag.rs`、`docs/l9.5/mainline-40-rounds-2026-12-20.md`、`规划清单/Man三环Gate清单.md`、`设计文档/08,09,10,17,18`、新 `crates/lanc/tests/move_out_of_ref.rs`（**未触碰**；与我的 4 文件无重叠）；无新提交。
- **dev-latest 一致**（updated `01:22:13Z`：windows 01:22:09、`SHA256SUMS` 01:22:13、linux 01:17:15）→ 应为 **350 `db617e3` release success**（linux 01:17:15 起更新）→ 下轮终核。
- CI：`5d5ded1`（353）release in_progress；`0ce0f58`（354）release pending；`7e79c76` release cancelled；CI in_progress（windows runner 慢）→ 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:29 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1533**（R3 最终；R3 门 1531 @`2b04894` + 349 `cli` 1 + 350 `lsp` 1）；351/352/353 各 `cli` +1 + 354 `dap` +1 + 355 `lsp` +1 → **下一门预期 1538**（=1533+5；主线 R4 另计）；`dap` **100**、`cli` **27**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2、**`lsp` 2**。
- 边界：`inlayHint` 缺 range/缺字段仍不过滤；`didClose` 未处理（通知忽略，既有）；LSP 未做 definition/completion/documentSymbol/rename/formatting；`variables` 无效引用已报错（354）；`stepOut` 显式守护仍未加；§18.8 外部开放项不变。
- 下一步（356）：核 dev-latest 终态与 CI；**取锁**：回填 353+354+355+356（若 R4 仍持锁顺延并如实记录）；继续待修；观察主线 R4 提交/新待修项。
