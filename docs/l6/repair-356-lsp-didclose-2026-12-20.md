# 待修专项第 356 轮：支持 `textDocument/didClose`（清该文件诊断 + 释放映射；`lsp` 2→3）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 356 轮 = 项目 **214/240**（窗口 15/40）。
> 来源：待修 §3.2 支线（LSP）——`lsp --help` 列出的已实现方法里**没有 `textDocument/didClose`**；旧实现把 didClose 通知落到 `_` 分支忽略：编辑器关闭文件后**旧诊断不被清**、`st.files` 映射残留（hover 仍对已关文件回旧内容）。LSP 约定文件关闭时服务端应清该文件诊断。
> 范围：`crates/lanc/src/lsp.rs`（didClose 分支，+15）、`crates/lanc/src/cli.rs`（lsp 帮助同步）、`crates/lanc/tests/lsp.rs`（+1）、`crates/lanc/tests/cli.rs`（帮助 needle）；提交 `1153631`（基于 `e9cf812`）。

## 1. 修复（`lsp.rs`）

- 新增 `"textDocument/didClose"` 分支：取 `params.textDocument.uri` → `st.files.remove(&uri)`（释放映射，之后 hover→null / inlayHint→[]）；`publish(&mut out, &uri, Vec::new())`（推空诊断清编辑器）；重新 `didOpen` 会重建映射并推新诊断（同名重开坏源码 → 新诊断）。
- `lsp --help` 同步：`…textDocument/didChange、textDocument/didClose（清该文件诊断）、…`。

## 2. 新增端到端（`lsp` 2→**3**）

`lsp_did_close_clears_diagnostics_and_state`：
1. 好源码 `didOpen` → 空诊断；hover `y` → `i64`；
2. `didClose` → **推 `publishDiagnostics` 空数组**；紧随 hover → **`result: null`**（映射已释放）；
3. 同名重新 `didOpen` 坏源码 → 非空诊断含 `E-TYPE`（映射重建）；
4. 再次 `didClose` → 再推空诊断；`shutdown` → `result:null`；`exit` → exit 0。

## 3. 验证（快照 `C:\tmp\man-origin-356` = `e9cf812` + 4 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`didClose 应推空诊断清编辑器`——旧首帧是 hover 响应 `{"id":3,"result":{"contents":{"value":"局部 \`x\`: i64"}}}`（didClose 被忽略、映射残留；1.31s）；旧帮助缺 `didClose` → FAILED。
- 新代码 **PASS（1.12s）**；`cargo test -p lanc --test lsp` **2→3（1.21s）**；`--test cli` 27/27（1.64s）；`bin` 63/63；fmt/clippy 0；无残留。
- 落盘 `1153631`（`lsp.rs` +15、`cli.rs` +1/−1、`tests/lsp.rs` +80、`tests/cli.rs` +1；4 文件 +97/−1；仅 own 4 文件；base=`e9cf812`）。

## 4. 主线 / CI / 发布（09:33 认证查询）

- **主线 R4 进行中**：mainline 09:16:59 取锁（至今 ≥17min，未释放）；WIP：`KNOWN_PITFALLS.md`、`crates/l-borrow/src/move_check.rs`、`crates/l-frontend/src/diag.rs`、`docs/l2/diagnostics.md`、`docs/l9.5/mainline-40-rounds-2026-12-20.md`、`规划清单/Man三环Gate清单.md`、`设计文档/08,09,10,17,18`、新 `crates/lanc/tests/move_out_of_ref.rs`（**未触碰**；与我的 4 文件无重叠）；无新提交。
- **dev-latest 发布中间态**（updated `01:29:33Z`：linux/`SHA256SUMS-linux` 已更新 01:29:33；windows/`SHA256SUMS` 仍 01:22:09/13 = **350 `db617e3` release success**（updated 01:22:18））→ 应为 **353 `5d5ded1` release** 正在更新 → 下轮核最终。
- CI：`5d5ded1`（353）release in_progress；`0ce0f58`（354）release **cancelled**；`a1f93bf`（355）release pending；`7e79c76` release cancelled；CI in_progress（windows runner 慢）→ 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:33 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1533**（R3 最终；R3 门 1531 @`2b04894` + 349 `cli` 1 + 350 `lsp` 1）；351/352/353 各 `cli` +1 + 354 `dap` +1 + 355/356 `lsp` 各 +1 → **下一门预期 1539**（=1533+6；主线 R4 另计）；`dap` **100**、`cli` **27**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2、**`lsp` 3**。
- 边界：didClose 仅清诊断+释放映射（不删临时文件；进程退出时回收目录）；重开同名文件会覆盖同一临时文件；LSP 未做 definition/completion/documentSymbol/rename/formatting；`inlayHint` 缺 range 仍不过滤；`variables` 无效引用已报错（354）；`stepOut` 显式守护仍未加；§18.8 外部开放项不变。
- 下一步（357）：核 dev-latest 终态与 CI；**取锁**：回填 353+354+355+356+357（若 R4 仍持锁顺延并如实记录）；继续待修；观察主线 R4 提交/新待修项。
