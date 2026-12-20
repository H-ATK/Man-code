# 待修专项第 362 轮：LSP `hover` 的「没有可 hover」路径与编辑后新鲜度（`lsp` 3→4）+ dev-latest 中间态核清（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 362 轮 = 项目 **220/240**（窗口 21/40）。
> 来源：待修 §3.2 支线（LSP）——350 只测过 `hover` 命中符号；「没有可 hover」路径（关键词/越界行/未打开文件 → `result:null`）与 `didChange` 后 hover 是否反映**新文本**未覆盖；`W-*` 警告的 LSP `severity=2` 映射也未覆盖。
> 范围：`crates/lanc/tests/lsp.rs`（+1 端到端；不改产品代码）；提交 `d211c84`（基于 `ab1b0a1`）。

## 1. 新增端到端（`lsp` 3→**4**）

`lsp_hover_null_paths_and_reflects_did_change`：
1. `didOpen` 好源码 → 空诊断；hover `let y` 的 `y`（行 2、列 8）→ `i64`；
2. 关键词处（`fn`，line 0 char 0）→ **`result:null`**；
3. 越界行（line 999）→ **`result:null`**（不崩/不挂起）；
4. 未打开过的 URI → **`result:null`**；
5. `didChange` 为 `let y = true` → 推 `W-UNUSED-VARIABLE` 警告（**`"severity":2`**，顺带覆盖 warning 诊断映射）；hover `y` → **`bool`** 且不再含陈旧 `i64`（证明 hover 读的是当前缓冲区文本）。

## 2. 验证（快照 `C:\tmp\man-origin-362` = `ab1b0a1` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 当前代码 **PASS（0.11s）** → 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**。
- 探针插曲：初版把 `didChange` 后的诊断断言为「空」——实际 `let y = true` 未使用 → `W-UNUSED-VARIABLE` 警告（`severity:2`）；行为正确，改为断言警告（顺带覆盖 warning 映射），非产品问题。
- `lsp` **3→4（0.13s）**；`cli` 31/31（3.18s）；`bin` 63/63；fmt/clippy 0；无残留。
- 落盘 `d211c84`（`tests/lsp.rs` +88；仅 own 1 文件；base=`ab1b0a1`）。

## 3. dev-latest 中间态核清（本轮首要；更正 361 的「疑中断」）

- 361 轮见 5/5 校验 False、疑 358 release 中断；本轮查 release 列表与 `SHA256SUMS` 内容：
  - **358 `4d604d8` release `50566539021` 仍 `in_progress`**（created 01:44:43、updated 01:52:40；windows runner 严重积压）；**并未中断/取消**。
  - dev-latest 资产：linux `deb`/`rpm`/`tar.gz` 与 `SHA256SUMS-linux` 已更新到 **01:52:29–34**（358 的 linux 段）；windows 两个 zip、`ManLang-Setup`、`SHA256SUMS` 仍 **01:45:25–31**（355 的 windows 段）。
  - **5/5 为 False 的原因**：旧 `SHA256SUMS`（01:45:31，355 的）里同时列了 linux `deb`/`rpm` 的**旧哈希**，而 linux 资产已被 358 替换 → 旧清单对不上新 linux 资产；`SHA256SUMS-linux`（01:52:34）对新 linux 三件 **3/3 一致** ✓。属**发布在途的正常中间态**（此前几次 5/5 True 是恰好看到 windows 段也更新完后的终态）。
  - 结论：**不是 release 失败**；dev-latest 待 358 release 完成 windows 段（或后续 release 成功）后自然一致；当前按「中间态/未发布」口径记录，下轮复核终态。
- 其他 release：R4 `c747555` cancelled；356 `1153631` cancelled；357 `cbbe128` cancelled；359 `ba8314e` cancelled；360 `30f629d` cancelled；361 `82acbaa` release `50567430376` pending；362 `d211c84` CI 触发。

## 4. 主线 / 状态（09:55 认证查询）

- **主线 R4 已落**（`122c1c6`+`c747555`；R4 门 1540 @`9f91f29` 494.5s；最终 1542；诊断码 101）；**R5 WIP 进行中（未提交、无锁）**：`KNOWN_PITFALLS.md`、`l-borrow/src/check.rs`、`l-codegen-llvm/src/emit.rs`、`l-hir/src/check.rs`、`l-mir/src/lower.rs`、`l-types/src/lib.rs`、`mainline-40-rounds`、`三环`、新 `closure_owned_capture.rs`（**未触碰**；与我的 1 文件无重叠）；无新提交。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布；当前在途中间态）。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:56 复核」；§1 结论/开放项不变。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1542**（R4 最终；R4 门 1540 @`9f91f29` + 356 `lsp` 1 + 357 `cli` 1）；358 `cli` +1 + 359 `dap` +1 + 360 `cli` +1 + 361 `cli` +1 + 362 `lsp` +1 → **下一门预期 1547**（=1542+5；主线 R5 另计）；`dap` **101**、`cli` **31**、`lsp` **4**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 边界：LSP 未做 definition/completion/documentSymbol/rename/formatting；hover 越界/未打开已补覆盖（362）；`inlayHint` 缺 range 仍不过滤；`didClose` 已支持（356）；`setBreakpoints` 只支持主源（359）；`stepOut` 显式守护仍未加；§18.8 外部开放项不变。
- 下一步（363）：核 dev-latest 终态（358 release 是否完成）；取锁回填 362+363；继续待修；观察主线 R5 提交/新待修项。
