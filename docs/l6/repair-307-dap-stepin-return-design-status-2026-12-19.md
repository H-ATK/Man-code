# 待修专项第 307 轮：DAP `stepIn` 在返回行 + 顶层 main 间接返回 `next` 端到端 + OQ-22 断言设计稿状态回填（2026-12-19）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339）。
> 轮次：第 307 轮 = 项目 **165/200**（窗口 8/40）。**待修回填（306+307）因主线 R34 持续持锁暂挂**（见 §4）。
> 来源：待修 §3.2 —— DAP 305 剩余边界「`stepIn` 在 `return g()` 返回行」「顶层 main 间接 `return f()`」；文档修复 —— `docs/l7/lanc-test-assertions-oq22-design.md` 仍写「待实现」与实现草图差异未回填。
> 范围：`crates/lanc/tests/dap.rs`（+2 测试）、`docs/l7/lanc-test-assertions-oq22-design.md`（状态/§6）；提交 `1620f41`（测试）、`0c480bc`（设计稿）；均基于 `ab0c97c`；R34 WIP 未触碰。

## 1. DAP 测试（`tests/dap.rs`，`dap` 72→**74**）

1. **`dap_step_in_at_return_line_enters_callee`**：`g{return 7}` / `outer{let q=2i64; return g()}` / `main{let a=1i64; let r=outer(); return r+a}`；断点 outer 的 `return g()` → `stepIn` → `reason=step`、停在 `g`（fn/`return 7` 行）、`stackTrace` **3 帧**（`l.g`←`l.outer`←`main`）→ `stepOut` → 回 outer 返回行、**2 帧**（`l.outer`←`main`）→ `continue` → `exitCode=8`。
2. **`dap_next_at_indirect_return_in_main_runs_to_exit`**：`double` + `main{ let f: fn(i64)->i64 = double; return f(5i64) }`；断点 `return f(5i64)` → `next` → 读到 `exited` 为止**不得出现 `stopped`** → `exitCode=10`（305 的非 Man 返回分支对间接调用/顶层 main 同样生效）。

验证（快照 `C:\tmp\man-origin-307` = `ab0c97c`+测试）：两新测试 1/1（3.23s / 1.48s）；全量 `dap` **74 passed / 0 failed（11.78s）**；fmt 0；clippy 0。落盘 `1620f41`（`tests/dap.rs` +236；仅 own 1 文件）。

## 2. 设计稿状态回填（`docs/l7/lanc-test-assertions-oq22-design.md`，`0c480bc`）

- 状态行：A1+A2 **已批准并已实现并验证（296/297）**（原写「待实现」）；决策记录/现状补实现；A2 实现约束处补「`&[T;N]` 实际未接受」。
- 新增 **§6 实现状态**：A1（`b99b585`+`44925c3`：仅 `check.rs`，`String` 值改写 `StrFromString(Ref)` 复用 `&str` 路径——非草图说的直接 `@__man_str_eq`；不 move/混用拒；`test_cmd` 20→21、`checks` 适配）；A2（`5d02d93`：`Rvalue::AssertSeq` + host `@__man_assert_seq` helper——非草图说的 emit 内直接比较；元素集/数组/切片/Vec；消息 `left.len()`/`left[i]`、`assert_ne` 相等 `all elements equal`（非草图「截断前 8 元素」）；`&[T;N]` 未接受；`test_cmd` 21→22；freestanding 只比较不打印）；未变非目标（宏/模板/参数化/fixture/深比较/`==`）。
- 验证：仅改文档；`git diff --stat` +20/−3；只 `git add` 自己的 1 文件；push `0c480bc`。

## 3. 计数 / CI / 发布

- **计数**：R33 最终 **1478**；306（`1c88454` dap +1）→ 1479；307（`1620f41` dap +2）→ **下一门预期 1481**；`dap` **74**、`cli` 15、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **CI/发布（22:31，token 认证查询）**：R33 `354a7d6` CI success、release `50497412884` **success**；`2fcd82e`/`bd333f4`/`1c88454` CI success；`ab0c97c` CI in_progress；`1620f41` CI in_progress / release `50499187124` pending；`0c480bc` CI queued；306 `1c88454` release `50497835516` **in_progress** → dev-latest 发布中间态（linux/`SHA256SUMS-linux` 14:31:00 已更新；windows/`SHA256SUMS` 仍 14:24:45；预期）；上轮已核对 R33 轮一致（14:13:12 5/5+3/3）。下轮按最终 run 核对。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 待修回填暂挂（诚实）

- 写待修时锁仍被主线 R34 持有（`owner.txt: mainline R34 22:13:28`；自 22:13 持续至 22:33+，约 20 分钟；期间 R34 在 `l-borrow`/`l-codegen-llvm`/`l-hir`/`l-mir` 等大量 WIP）。按协议**未抢锁/未改锁**；本轮只提交自己的代码/文档文件。
- **待修当前仍停在 305=163/200、最近更新 42**；306/307 的条目（round line→307=165/200、窗口 8/40、upd 43/44、DAP 已修 306/307、计数 1478→1481、dev-latest/CI 状态）**下轮拿到锁后一次性回填**（脚本已备；若 R34 期间改写了待修，需按最新内容重对 anchors）。

## 5. 边界 / 仍未做

- `stepIn` 进入**外部/运行时函数**（非 Man 区）仍停在 `0x...` 原始地址（既有边界）；`stepIn` 在 `return f()` 间接返回行未单独测（直接 `return g()` 已测 307；间接调用 `stepIn` 已测 304）；`stepOut` 从返回行/间接调用返回路径沿用既有逻辑。
- `next`/`stepIn` 其余 DAP 边界不变（`stepIn` 长调用期间 pause 竞态、`disconnect(false)` 运行中/源码启动保留 `lanc-dap` 目录、多线程暂不可测、`pending_reinsert` 竞态、CFI/内联、跨平台/裸机、行表回跳、`jmp`/尾调、词法块启发式、`evaluate` 调用限制、CRT 帧）。
- 静态测试目录 `lanc-tests`/`lanc-checks` 未清；`man_lsp-<pid>` 强杀残留可 dead-PID 清；`lanc-<pid>` 新泄漏已由 300 修复（实测新增 0）。
- R34 的 GAP-07 Cap 协议 WIP 未触碰；若 R34 后续改 `main.rs`/`dap.rs` 需基于最新 HEAD。
