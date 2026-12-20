# 待修专项第 377 轮：空/过短 `.tar` 不再误报「缺 target.toml」+ `--file` 负路径闭环（`checks` 370→371）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 377 轮 = 项目 **235/240**（窗口 36/40）。
> 来源：待修 §3.2 打包/验收——① **空/过短 `.tar` 诊断误导**：`read_tar` 对 <512 字节垃圾（如 `not a tar at all` 14 字节）或只有目录条目的 tar 循环一次不进 → 返回空表 → `add_from_file` 报「目标包缺 `target.toml`」exit 2（用户以为 tar 有效、只是没清单）；② `target add --file` 的负路径（不存在/普通文件/.tar.gz/缺 target.toml/triple 含路径分隔符/重复安装）未覆盖。
> 范围：`crates/lanc/src/targets.rs`（`read_tar` +6）、`crates/lanc/tests/checks.rs`（+1 端到端，+138）；提交 `b245b9a`（基于 `cbf1b10`）。

## 1. 修复（`read_tar`）

- 解析结束若 `out.is_empty()` → `Err("不是有效 tar（没有可读条目）")` → `add_from_file` 报「错误：解析 tar 失败：不是有效 tar（没有可读条目）」**exit 1**（不再误报「缺 target.toml」exit 2）。
- 说明：≥512 字节的垃圾 tar 走既有 header/size 解析错误路径（「不是八进制」/「越界」）→ 同样「解析 tar 失败」exit 1。

## 2. 新增端到端（`checks` 370→**371**）

`target_add_file_error_paths`（`target_home("fileerr")` + 临时包目录）7 组：
1. 路径不存在 → exit 2 +「不存在」；
2. 普通文件 → exit 2 +「既不是目录也不是 .tar」；
3. `.tar.gz` → exit 2 +「是压缩包」「不支持」「先解压」；
4. 目录缺 `target.toml` → exit 2 +「缺 `target.toml`」；
5. **垃圾 `.tar`** → exit 1 +「解析 tar 失败」「不是有效 tar」，且**不**误报「缺 `target.toml`」（旧：exit 2 + 缺 target.toml）；
6. `target.toml` 的 `triple = "../evil-triple"` → exit 2 +「路径分隔符」「拒绝安装」；不建 `home/evil-triple`/`targets/evil-triple`；
7. 正路径：安装 exit 0 → 重复安装 exit 1 +「已经装过了…remove」→ `remove` 后重装 exit 0。

## 3. 验证（快照 `C:\tmp\man-origin-377` = `cbf1b10`+2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`垃圾 tar 应 exit 1（解析失败）：错误：目标包缺 target.toml…`（旧 exit 2，1.05s）→ 新代码 **PASS（1.10s）**。
- 回归：`checks target_` 定向 **8/8**（1.74s）；`cli` 36/36（3.85s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `b245b9a`（`targets.rs` +6、`checks.rs` +138；仅 own 2 文件；base=`cbf1b10`）。

## 4. 主线 / 发布（10:44 认证查询）

- **dev-latest 一致**（`02:38:04Z`；`SHA256SUMS`/win/linux 02:38:03/02:37:58/02:33:23）= `0107cd8`（370 修复）release `50570095595` success；`843ca8d`（374 测试）release `50571171985` **in_progress**；`17ed65a`（376 D16）release `50571715576` **pending**；`b245b9a` release `50571943915` **queued**；`b9a4158`（375 help）release cancelled（新推送 supersede）；`dfce917`/`09dda89`/`a2164f8` cancelled；`31108e3` success；362/363/364a failure（历史=359 回归）→ 下轮核终态。
- **主线 D90 已定**（`e878a7d`：1.0/Gate-L 全部功能必须实现、不后置/不省略；完成度约 60–65%）；**R5 已落/收口**（`043d5fd`+`5347fba`；R5 门 1552 @`6dcdf6f`；最终 1554）；**R6 WIP 进行中（未提交、无锁）**：`l-borrow/src/check.rs`、`l-hir/src/check.rs`、`KNOWN_PITFALLS.md`、`mainline-40-rounds`、`设计文档/10`、`17`、`21`、`22`、新 `crates/lanc/tests/ref_container_borrow.rs`（13.4KB）、新 `gap-03-ref-container-borrow` 证据（**未触碰**；无新提交）。
- **计数**：**当前 1554**（R5 最终）；367 `dap` +1 + 369 `cli` +1 + 370 `checks` +1 + 371 `checks` +1 + 372 `checks` +2 + 373 `cli` +1 + 374 `lsp` +1 + 375 `cli` +1 + 376 `checks` +1 + 377 `checks` +1 → **下一门预期 1565**（=1554+11；368 无新测试；主线 R6 另计）；`dap` **102**、`cli` **36**、`lsp` **6**、`fmt` **7**、`closure_owned_capture` **3**、`checks` **371/1 ignored**、`enum_drop` **3**、`test_cmd` 24、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）；完成度约 60–65%（D90 主线口径）。
- 下一步（378）：核 `843ca8d`/`17ed65a`/`b245b9a` release / dev-latest 终态与 R6 动向；取锁回填 377+378；继续待修；观察主线 R6/D90。
