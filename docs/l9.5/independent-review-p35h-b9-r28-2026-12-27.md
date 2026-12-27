# 独立评审 P35h：B9-R28 复核——**保守部分收口通过（IR-83 [P0] 仍 OPEN；不关闭）**；**`vec_extend` 聚合切片复制出（E0507/E0508）收口**；**闭包整根 env FP（目标+兄弟/arg-move 后读）**；**`vec_extend` 值传递（Vec）保守拒**；无新 FN；**R28 未 clean（门已完；CI/回填待，主线路 §6 ⏳ 至 12:13）**；verify R27/R28 待；B9 27/40；R29 未起；v56（不预判 v57）（2026-12-27 11:4x–12:1x；D293–D305）

> 角色：独立评审 AI `independent-review`（task-106；P35 = B9 R21–R30；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9-R28 `f0c8a803` WIP 提交（11:31:48；`vec_extend` 聚合切片拒 + 闭包边界；门已跑完 [主线路报告 §6 仍 ⏳]；CI/回填待；R28 未 clean；P35h 预报告 `39c9800f`；R29 未起）；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；按 D293 同族残留/FP 直接写 IR-83/台账、不新开 IR、不关闭；不预判 v57；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P35h；IR-83 保持 OPEN）**：
> - **B9-R28 保守部分收口通过**：`f0c8a803`（`l-borrow/src/check.rs`：`VecExtend` 值聚合元素 `is_agg_val` 拒；`lanc/tests/borrow_soundness.rs`；测试 1890；borrow 158）：**`vec_extend` 聚合切片拒**（`vec_extend(v1, &sa.arr)`、`&sw.arr`、本地 `[Wn;2]`、`&v2`（Vec<W2>）R27 0→R28 1；`&sa.arr` 忽略亦拒；Rust 语义：非 Copy 切片不可 `extend_from_slice`/复制 `&mut` 会别名）；标量 `&si.a`/`&[i64;2]`/`&[1,2]` 保持允；`vec_extend(v1, v2)`（Vec 值）保持拒；`Vec<&mut i64>` 既有拒保持。**闭包边界与报告一致**：正常读/其他根允；移出后源读、先捕获后移出、arg-move 后源读拒（Rust E0382/E0505 一致）。R27 gate 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 探针 0 diff；R28 gate 10=4 允+6 拒（4 变化 0→1）；b9r28-probe 12（2 变化）；我的 27+ 例探针与 Rust 对照一致；borrow 158/158；R-12 11/11。
> - **无新残留 FN（P35h 探测）**：`vec_extend` 字段/本地数组/Vec 引用拒、标量/临时标量允、闭包源/捕获拒均与 Rust/语义一致；未发现 R28 新 FN。
> - **FP/保守边界（→R29+）**：
>   - **闭包整根 env FP（报告列目标；本批扩展）**：`sa.arr[0]=sa.w` 后闭包读**目标** `sa.arr[0].inner.r.a` **及兄弟** `sa.arr[1].inner.r.a`、`arg-move` 后读 `sa.arr[1]` R28 均拒（Rust 2021 不相交捕获允）——Man env 复制整根聚合，同属保守 FP 类；`closure_other_root_ok` 允。
>   - **`vec_extend(v1, v2)` 值传递保守拒**：Rust `v1.extend(v2)`（移动元素）允（无关闭问题），Man R27/R28 均拒（`vec_extend` 复制语义，避免别名）——保守边界，R27 已有。
>   - `return t.0`/`return w` 返回引用 GAP；Vec-of-agg 嵌套/`HashMapGet`/复杂重初始化/闭包 env 其余按报告 §4 ack。
> - **状态（诚实）**：**v56 保持**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；**OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 45/41 闭；**B9 27/40**（R28 WIP；未收口）；**R28 未 clean（门已完；CI/回填待；主线路 §6 ⏳ 至 12:13）**；verify R27/R28 待；R29 未起；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D305 仅记录；教程 v0.3.2；verify task-100/101（R27/R28 待）；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。

## 1. 复核证据（R28；截至 12:13）

| 项 | 结果 |
|---|---|
| 范围 | `f0c8a803`：`check.rs`（`VecExtend` 聚合元素拒）+ `borrow_soundness.rs`（新 `aggregate_vec_extend_slice_and_closure_r28` 4 允+6 拒）；测试 1890；borrow 158；报告 §6 门/CI/回填 ⏳；P35h 预报告 `39c9800f` |
| 门/CI/回填 | 门进程 11:31:50–11:46:00 已结束（主线路 §6 未回填；不写未证实数字）；**CI/回填待**；R28 未 clean |
| 测试/borrow | 1890（报告 §5）；borrow 158/158（我复跑 41.00s）；`checks` 406；R-12 11/11（我复跑）；evidence 报告称 1894/6/1888/1890 |
| 探针 | R27 gate 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；R28 gate 10=4 允+6 拒；b9r28-probe 12（2 变化）；我的 vec_extend/闭包 27+ 例与 Rust 对照一致 |
| Rust 对照 | `vec_extend` 聚合切片：`extend_from_slice` 对非 Copy 不适用（E0599）/复制 `&mut` 别名；标量 extend 允；`v1.extend(v2)` 允（移动）；闭包源后移 E0382、先捕获后移 E0505、目标/兄弟/其他根允（2021 不相交） |

## 2. 行为明细（P35h）

- **收口（R27→R28）**：`vec_extend` 字段数组（W2/Wn）/本地数组（Wn）/Vec 引用 → 拒；源不用亦拒；标量字段/本地/临时数组 → 允；`vec_extend(v1,v2)` 保持拒；闭包正常/其他根允；源/捕获/arg-move 后读拒。
- **FP/边界**：闭包整根 env（目标+兄弟+arg-move 后读；Rust 2021 允）；`vec_extend` 值传递拒（Rust `extend` 允）；返回引用 GAP；报告 §4 ack。
- **R28 未收口**：门已结束、CI/回填未回填（主线路 §6 ⏳）；R28 未 clean；verify R27/R28 未出；R29 未起；不代填/不猜数字。

## 3. 判定 / 状态 / 待办

- **B9-R28 保守部分收口通过（截至 12:13）**；**IR-83 保持 OPEN [P0]（不关闭；不新开 IR）**；`vec_extend` 聚合切片收口；闭包边界与报告一致；无新 FN；FP（闭包整根 env：目标+兄弟+arg-move；`vec_extend` 值传递保守拒）/GAP/ack → R29+；**R28 未 clean（CI/回填待）**；verify R27/R28 待；R29 未起。
- v56：83 发现；OPEN 8（P0 4：IR-01/02/03/83；P2 4；P1 0）；closed 67；P0 45/41；B9 27/40；R28 未 clean；R29 未起；B8 归档 29/40；B7 归档 29/40；不预判 v57；C+4 冻结/D178；C+5=A；D193–D305 仅记录；教程 v0.3.2；verify task-100/101（R27/R28 待）；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106 in_progress。
- **待办**：R28 CI/回填到齐后补 2A（门/CI 精确数字、clean 与否）；verify R27/R28 到齐后交叉；R29 收口后 P35i（闭包整根 env FP、`vec_extend` 值传递、返回引用 GAP、HashMap 字段来源、Vec-of-agg、路径敏感、门/CI/回填、R-12/回归）；P35 终稿；不预判 v57；WIP/锁不碰。

## 3A. 补记（D306，2026-12-27 12:1x；R28 停滞根因核实）

- **根因（D306，`b8b8ea4f`；Lead 核实）**：**不是 R28 代码回归**——CI `linux-full` 自 `90c43bc0`（D302 私仓后首次 CI，11:08）起连续失败：`System.IO.IOException: No space left on device`（runner 诊断日志写盘失败）；`actions/caches=0`；Windows/ubuntu-latest/arm job 均绿；R27 CI `52048421279`（`5037e4ca`）此前 success；当前 run `52055348136` 仍跑。
- **影响**：**R28 未 clean；R29 未起；B9 27/40**；R28 门已完（主线路 §6 回填待）；CI 失败属 runner 基础设施（非 R28 回归证据）；**不跳过 CI、不伪造通过**；建议保持私有 + mainline 在 `ci.yml` linux-full 加清盘步骤后重跑；待用户决定。
- **P35h 结论不变**：R28 代码层保守部分复核通过（`vec_extend` 聚合切片收口；闭包边界一致；无新 FN；FP/边界→R29+）；**R28 clean 待 CI 修复 + 回填**；verify **R27 可先做**（门 895.4s/1889、CI `52048421279`、回填 `e91b498e`、P35g `24efdd55` 齐）；**R28 verify 待 CI 修复**；私仓后 CI API 需认证（不得伪造/写通过）。
- **v56 保持**；B9 27/40；R28 未 clean；R29 未起；不预判 v57；IR-83 OPEN；task-106 in_progress。
- **后续（12:2x）**：mainline 已提交清盘修复 `2f97fb82`（`fix(ci)`：释放 .NET/Android/GHC/Boost/apt 缓存；LLVM 解压后删 2.0GB 归档；QEMU 后清 apt；`df -h`）；CI 重跑 12:20 仍 in_progress；**verify R27 已完成**（`da260a35`；28 探针 56/56；Rust 28=10+18；与 P35g 一致）；**R28 仍待 CI success+回填后 verify R28**；R29 未起；不伪造通过。
- **门/CI 回填（12:3x；R28 §6；D308）**：**门尝试1 `11:31:44–11:47:17`（929.2s；1890 passed/0 failed/6 ignored/146 行；QEMU 8/8；contract-all warn=1；HEAD `f0c8a803`；门期间无新提交）PASS**；**CI 清盘修复后成功 head `41b8d0ff`（含 `f0c8a803` R28 代码 + `2f97fb82` ci.yml 清盘 + docs）run `52055687562` = success 4/4**（linux-full 绿、windows/ubuntu/arm 绿；D308）；`2f97fb82` 自身 run `52055653146` linux-full 绿；**失败记录保留**：`f0c8a803` run `52051057658` attempt1（windows DAP 偶发 + linux-full 磁盘满/LLVM 下载）、attempt2（linux-full 卡 LLVM）、attempt3（`No space left on device`；D306 根因=私有 runner 磁盘）；修复 `2f97fb82`（释放缓存/删 LLVM 归档/QEMU 后清 apt/`df -h`）→ 解除（保持私有）；**R28 收口/回填待（§6 回填 `TBD`；R29 12:35 未起；verify R28 待）**；不伪造通过。

## 3B. 补记（2026-12-27 13:4x；verify R28–R29 批次；D313）

- **verify R28–R29 批次（task-107；`verify-b9-r28-r29-*`；`16839a90`；D313）**：**R28 `f0c8a803`/回填 `5ffd80d2`**：门 929.2s/1890 PASS；CI 清盘修复后成功 run `52055687562`（head `41b8d0ff`）4/4；**R28 CI 磁盘满失败保留**（`f0c8a803` run `52051057658` failure att3 linux-full；`39c9800f` run `52053463883` failure linux-full+windows；回填 docs run 失败）；清盘修复 `2f97fb82`（D306/D308）后成功；borrow 158/158 复跑 69.13s；R-12 11/11；`real_bench` 17.13s；**25 探针 × R27/R28 = 50/50**；Rust 25=7 拒+18 允；**`vec_extend` 聚合切片收口 4 例**（`&sa.arr` 忽略/后读、本地 `[W2;1]`/`[Wn;1]`；R27 允→R28 拒；Rust E0507 模拟）；合法保持 9（标量 `vec_extend` 本地/`&si.a`、闭包正常读、标量 push/get、标量 vec_get、`vec_remove` 聚合、C 目标、`vec_push` 字段、sort_heap）；闭包源/捕获保持拒（E0382/E0505）；**FP：移出后闭包读目标/兄弟（R27/R28 拒；Rust 允）→R29+**；R27 保持 2；R21–R27 保持 6；回归 R27 28/R26 30/R25 30/R24 29/R23 28/R22 29/R21 21/R20 19..R1、B8 171、B7 55/54/66 **全 0 diff**；**无新残留 FN**（P35h 一致）。
- **一致**：verify R28 与 P35h 一致；**R28 clean 由 Lead 记（D313）**；R29 由 verify 同批核（P35i 2A）；R30 WIP 未碰；不伪造通过。

## 4. 签署与限制

- 本意见为独立评审 L2 只读复核（P35h；task-106）：B9-R28 保守部分收口通过（截至 12:13）；**IR-83 保持 OPEN [P0]**；`vec_extend` 聚合切片收口；无新 FN；闭包整根 env FP（目标+兄弟+arg-move 后读）、`vec_extend` 值传递保守拒、返回引用 GAP、报告 §4 ack → R29+；**R28 未 clean（CI/回填待）**；verify R27/R28 待；v56 83/OPEN 8；B9 27/40；R29 未起；不预判 v57；C+4 冻结/D178；C+5=A；D193–D305 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs task-105/108/task-109；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/83/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 因 D302 私仓匿名不可读，未查）；R29/WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
