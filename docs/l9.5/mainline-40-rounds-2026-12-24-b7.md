# 主线 B7 批次：40 轮（2026-12-24 21:5x 重启，B6 中止于 R28/40 历史保留）

> **触发（用户 2026-12-24 21:5x）**：「先清除后台准备好的待发送目标轮次。然后重新开40轮并每轮结束后自动继续下一轮。就是说重新从第一轮开始跑。跑40轮。继续」
> **口径**：① 已清除后台待发送目标（scheduled tasks **0 项**；无运行中/待发送后台 job）；**B6 批次中止于 R28/40**（clean 收口：`110b9d2b` + 回填 `2876e8a7`；门 834.9s/1802/0/6/146+QEMU 8/8；CI `51592276033` success；B6 R29–R40 不再继续；B6 台账/提交/证据/IR-47 待复核历史保留；`docs/l9.5/mainline-40-rounds-2026-12-23-b6.md`）；② **新一批 B7 R1–R40**（**B7 新 goal `goal-02990ad0-05e1-4b34-95b7-762e6b2abd6e`（active；roundsStarted=0；maxGoalRounds=40 → B7-R1 = goal round 1/40）**；旧 B6 goal 已归档 complete）；从当前 main HEAD（`87bd1e6b`）起，每轮一个可验证 Gate-L 主线增量 + 测试/证据/文档/状态/交接/提交推送/孤儿清理；每轮结束自动进入下一轮（共 40 轮）；③ 规则不变：不新增 Gate/语法；P0 不 waiver；L2；发布冻结（D121–D138；`release.yml` 已停 `56b9f52b`；无 Release/dev-latest）；C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；D178 暂不做 C+5）；C+3/C+2 未动；R20 HOLD；D179/D180 范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；更新安装=先卸载再安装；GAP-35 OPEN）；D184–D186 白帽工具为 Pure 可选组件（不列入 1.0/BOMB、不阻塞；未实施）；IR-47 [P0] OPEN/v35（R28 修复待 P26/verify 复核；不自行关闭）；④ 只提交自己文件（`git commit --only`）、共享文件写前抢 `ai-write.lock`、同一时间只一个全量门、轮末清孤儿；⑤ 40 轮跑完自停并写摘要。

## 基线（B7-R0；2026-12-24 21:5x）
- B7 goal：`goal-02990ad0-05e1-4b34-95b7-762e6b2abd6e`（active/armed；roundsStarted=0；maxGoalRounds=40）。
- HEAD `4ce4a39e`（B7 启动文档提交；基于 `87bd1e6b`）；B6 收口 `110b9d2b` + 回填 `2876e8a7`。
- 测试：**1802**（`borrow_soundness` 70；snapshot 1806/6/1800/1802）；`checks` 406；bins 129；诊断码 102；证据 TOTAL 34/34。
- 发现：v35 **47 发现 / CLOSED_BY_REVIEW 30 / OPEN 8**（P0 4：IR-01/02/03/47；P2 4：IR-28/29/35/38）；IR-43/44/45/46 CLOSED_BY_REVIEW。
- 开放：GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；C+4 冻结/C+5=A；29FI 28/1；readiness 4/24。
- 未提交/待跟进：IR-47 的 P26/verify 复核；docs 同步；Lead WIP 不碰。

## 轮次表（B7 R1–R40）
| 轮 | 日期 | 增量（Gate-L） | 证据 | 门 | 提交 |
|---|---|---|---|---|---|
| B7-R1 | 2026-12-24 深夜 | **新发现 P0（IR-48 候选，待 Lead/independent 登记）：元素借用保活整个聚合——兄弟元素根写拒**——`vec_push(sv.v,&mut z1); vec_push(sv.v,&mut z2); q=&mut *sv.v[1]; z1=5` 旧 exit 0（FN；rustc 拒）；q 在 [0] 写 z2、共享 q、元素替换后 q(elem1) 写 z1、数组/嵌套/多字段同族；旧 10 个 sibling-allow 测试改 rej；修：祖先链保活（仅活跃命名持有者事实的 ancestors）+ 元素槽按旧基 root 杀旧事实；写兄弟根拒、旧 z 允、读兄弟/q 死后允；`borrow_soundness` 70→**71**（+1 测试 5 拒+2 允）；总测试 1803；**IR-47 CLOSED（P26 80d14220；v36）**；D178 C+4 冻结；D179/D180 范围；B7-R1 不进 C+4；GAP-03 仍 OPEN | 见 `ir-48-r1-sibling-element-borrow-2026-12-24.md`；**全量门尝试1失败（clippy unused `acc`）→ 修复 → 尝试2 通过 `22:09:36–22:23:46`（850.2s；1803/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34）** | ✅ 门绿/CI success（run 51604123743；4 job 全绿；仅 ci）；B7-R1 CI 回填 | `9fd186bf` |
| B7-R2 | 2026-12-25 凌晨 | **新发现 P0（IR-49 候选，待 Lead/independent 登记）：Vec 变更与元素借用互斥**——`vec_push(sv.v,&mut z1); q=&mut *sv.v[0]; vec_push(sv.v,&mut z2)` 旧 exit 0（FN；重分配 → q 悬垂/UAF；rustc E0499）；clear/pop/裸 Vec/共享 q 同族；修：`check_vec_mut` 祖先冲突（holder 引用局部 && `ancestors.first()==容器根`）；push/clear/pop 拒、q 死后/读/其它 Vec/复制引用值（dyn_storage）/R18 字段移动允；`borrow_soundness` 71→**72**（+1 测试 5 拒+2 允）；总测试 1804；**IR-48 候选待 Lead/independent**；**IR-47 CLOSED（P26 80d14220/v36）**；D178 C+4 冻结；D179/D180 范围；B7-R1/R2 不进 C+4；GAP-03 仍 OPEN | 见 `ir-49-r2-vec-mutation-element-borrow-2026-12-25.md`；**全量门尝试1失败（环境瞬时：closure `--run` 链接 a.out permission denied；单独重跑 7/7）→ 尝试2 通过 `22:53:00–23:05:54`（774.3s；1804/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34）** | ✅ 门绿/CI success（run 51611141598；4 job 全绿；仅 ci）；B7-R2 CI 回填 | `152baa88` |
| B7-R3 | 2026-12-25 凌晨 | **新发现 P0（IR-50 候选，待 Lead/independent 登记）：容器整体替换/借用 与 元素借用互斥**——`q=&mut *sv.v[0]` 后 `sv.v=sb.v`/`sv.v=vec_new()`/`sv=SV(..)`/`&sv`/`&sv.v`/`sv.v[0]=&mut y`(Vec sibling) 旧 exit 0（FN；drop 旧缓冲区 → q 悬垂/UAF；rustc 拒）；修：`check_write_place` 容器写冲突（仅整局部/首字段 Vec；标量/数组字段仍允）+ 创建期借用容器冲突（非引用 root）；数组/标量写、R18、q 死后、dyn_storage、R27 允；`borrow_soundness` 72→**73**（+1 测试 6 拒+4 允）；总测试 1805；IR-49/48 候选待登记；IR-47 CLOSED（P26 80d14220/v36）；D178 C+4 冻结；D179/D180 范围；B7-R1/R2/R3 不进 C+4；GAP-03 仍 OPEN | 见 `ir-50-r3-container-replace-borrow-2026-12-25.md`；**全量门尝试1 通过 `23:28:10–23:40:29`（739.3s；1805/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34）** | ✅ 门绿/CI success（run 51617009626；4 job 全绿；仅 ci）；B7-R3 CI 回填 | `a7ff0f21` |
| B7-R4 | 2026-12-25 凌晨 | **新发现 P0（IR-51 候选，待 Lead/independent 登记）：嵌套容器/聚合整体替换 与 元素借用互斥**——`q=&mut *o.i.v[0]` 后 `o.i.v=sb.v`/`o.i.v=vec_new()`/`o.i=Inner(..)`/`o=Outer(..)`/`o.i.v[0]=&mut y`(嵌套 Vec sibling) 旧 exit 0（FN；drop 内层 Vec → q 悬垂/UAF；rustc 拒）；修：`ty_contains_vec` + `container_write` 扩为「空 place/目标类型含 Vec/Index 前字段含 Vec」；嵌套标量/引用字段/多字段另一字段/q 死后允；`borrow_soundness` 73→**74**（+1 测试 5 拒+4 允）；总测试 1806；IR-50/49/48 候选待登记；IR-47 CLOSED（P26 80d14220/v36）；D178 C+4 冻结；D179/D180 范围；B7-R1..R4 不进 C+4；GAP-03 仍 OPEN | 见 `ir-51-r4-nested-container-replace-2026-12-25.md`；**全量门尝试1 通过 `23:58:27–00:11:19`（771.9s；1806/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34）** | ✅ 门绿/CI success（run 51622112966；4 job 全绿；仅 ci）；B7-R4 CI 回填 | `26df52ec` |
| B7-R5 | 2026-12-25 凌晨 | **边界回归固化（非语义变更；无新 IR）**：元素/聚合借用族保守边界与允许口径——锁 6 拒+6 允（数组字段整体替换 while q 保守拒/rustc 允；T1/T2 保守拒；`r.v=sb.v`/`&mut Vec` push/Box 重赋值拒；引用字段替换/多字段另一字段/数组 sibling/标量写/未用 `&mut sv`/`take(sv.v)` 移动容器 允）；`crates/l-borrow` 未改；`borrow_soundness` 74→**75**；总测试 1807；IR-48..51 候选待登记；IR-47 CLOSED（P26 80d14220/v36）；D178 C+4 冻结；D179/D180 范围；B7-R1..R5 不进 C+4；GAP-03 仍 OPEN | 见 `b7-r5-boundary-regression-2026-12-25.md`；**全量门尝试1 通过 `00:34:14–00:47:14`（779.4s；1807/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34）** | ✅ 门绿；B7-R5 CI 待回填 | 本提交 |
| B7-R6–R40 | — | 待续（每轮自动继续） | — | — | — |

## 规则（每轮）
1. 一个可验证 Gate-L 主线增量（P0 优先；或 IR 复核收口/回归）；`crates/l-borrow`/`crates/lanc` 测试；
2. 证据 doc + P-xxx + 21 § + B7 台账 + 17/三环 + HANDOFF + manifest（保留 Lead 字段）；
3. `clippy -D warnings`、全部回归套件、`evidence -Update/-CheckOnly`、全量门（`scripts\check.cmd`；QEMU 8/8）、提交/push、CI（仅 `ci`）等待+回填；
4. 不发布/不改 C+4/C+3/C+2/不恢复优化/不 waive P0；轮末清孤儿、释放锁。

## B7-R1（2026-12-24 深夜）— 新发现 P0（IR-48 候选）：元素借用保活整个聚合——兄弟元素根写拒
- **触发**：B7 首轮边界探测；R28 `110b9d2b` 代码：`vec_push(sv.v,&mut z1); vec_push(sv.v,&mut z2); q=&mut *sv.v[1]; z1=5` exit 0（FN；rustc 拒）；K4/K5/B7/C2、数组/嵌套/多字段同族；旧 10 个 allow 测试（b6r2/5/6/7/8 split_write_other 等）为过宽 FN；IR 编号待 Lead/independent 登记（暂记 IR-48 候选）；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**。
- **修**：① NLL 三处 retain 祖先链保活（`anc_live` = 自身活跃命名持有者事实的 `ancestors`；tmp/pending 不计）；② 扫描期 `slot_old_roots[(bi,si)]` + 运行期槽替换按旧基 root 杀旧事实（旧 z 允；push 事实 holder_path 为空）；③ 10 个 sibling-allow 用例改 rej + R2/R5/R8 文档注记；新测试 5 拒+2 允。
- **验证**：`borrow_soundness` 71/71（70→71）；总测试 1803；R-12 **11/11**（binary sha `6C7C23B0…`）；示例 19 正确；全部回归套件 + `checks vec_` 38 全过；`clippy` 通过；`evidence -Update` 129/1807/6/1801/1803、`-CheckOnly` OK（B2 71/checks 406 同步）。
- **行为变更（诚实）**：R2/R5/R6/R7/R8 的 10 个 sibling-allow 用例由 allow 改 rej（rustc 拒；旧 allow 属过宽 FN）；测试名保留历史并加注；**待 Lead/independent 复核口径**。
- **状态**：**新 P0（IR-48 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；IR-47 CLOSED（P26）；**D178：C+4 冻结留档；暂不做 C+5；R23–R28/B7-R1 不进 C+4**；**D179/D180：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变）；更新安装=先卸载再安装（GAP-35）**；C+3/C+2 未动；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；无发布；L2。
- **文档/证据**：`ir-48-r1-sibling-element-borrow-2026-12-24.md`、P-194、21 §430、B7 台账 R1、17/三环 R1、HANDOFF、manifest、B2 同步。
- **CI**：**`9fd186bf` CI run 51604123743 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；**IR-48 候选待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；D178 C+4 冻结留档/暂不做 C+5；D179/D180 范围；B7-R1 不进 C+4；无发布；P0 不 waiver；L2。

## B7-R2（2026-12-25 凌晨）— 新发现 P0（IR-49 候选）：Vec 变更与元素借用互斥（重分配/搬移 → 元素引用悬垂）
- **触发**：B7 二轮边界探测；R1 `9fd186bf` 代码：`vec_push(sv.v,&mut z1); q=&mut *sv.v[0]; vec_push(sv.v,&mut z2)` exit 0（FN；rustc E0499）；`vec_clear`/`vec_pop`/裸 Vec/共享 q 时 push 同族；IR 编号待 Lead/independent 登记（暂记 IR-49 候选）；**IR-48 候选（B7-R1）待登记/复核**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**。
- **修**：`vec_mut_conflict_diag` + `check_vec_mut`（Vec 变更操作在写冲突未命中时补祖先冲突：holder 引用局部 && `root != 容器根` && `ancestors.first()==Some(容器根)`）；覆盖 push/extend/pop/clear/shrink/reverse/truncate/drain/set/insert/remove/swap_remove/retain/sort/reserve/`&mut slice`；排除 R18 字段移动（holder 结构体/临时）与 `let r=v[0]` 复制引用值（ancestors 首项非容器）。
- **验证**：`borrow_soundness` **72/72**（71→72）；`dyn_storage` 3/3；总测试 **1804**；R-12 **11/11**（binary sha `39CF29BC…`）；示例 19 正确；全部回归套件 + `checks vec_` 38 全过；`clippy` 通过；`evidence -Update` 129/1808/6/1802/1804、`-CheckOnly` OK（B2 72/checks 406 同步）。
- **行为**：push/clear/pop while q live 拒；q 死后 push+写旧根允；读兄弟/读 len 允；向别的 Vec push 允；R18 `sa.v=sb.v` 允；dyn_storage `Vec<&dyn Op>` 元素方法/复制允。
- **状态**：**新 P0（IR-49 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；IR-48 候选待登记；IR-47 CLOSED；**D178：C+4 冻结留档；暂不做 C+5；R23–R28/B7-R1/R2 不进 C+4**；**D179/D180 范围**；C+3/C+2 未动；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；无发布；L2。
- **文档/证据**：`ir-49-r2-vec-mutation-element-borrow-2026-12-25.md`、P-195、21 §431、B7 台账 R2、17/三环 R2、HANDOFF、manifest、B2 同步。
- **CI**：**`152baa88` CI run 51611141598 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；**IR-49 候选（B7-R2）与 IR-48 候选（B7-R1）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；D178 C+4 冻结留档/暂不做 C+5；D179/D180 范围；B7-R1/R2 不进 C+4；无发布；P0 不 waiver；L2。

## B7-R3（2026-12-25 凌晨）— 新发现 P0（IR-50 候选）：容器整体替换/借用 与 元素借用互斥（drop 旧缓冲区 → q 悬垂）
- **触发**：B7 三轮边界探测；R2 `152baa88` 代码：`q=&mut *sv.v[0]` 后 `sv.v=sb.v`/`sv.v=vec_new()`（UAF）/`sv=SV(..)`/`&sv`/`&sv.v`/`sv.v[0]=&mut y`(Vec sibling) 旧 exit 0（FN；rustc 拒）；IR 编号待 Lead/independent 登记（暂记 IR-50 候选）；**IR-49/IR-48 候选待登记/复核**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**。
- **修**：① `check_write_place` 未命中时补容器写冲突（仅 `container_write`：空 place/首字段 Vec；元素 q 事实 holder 引用局部 && root≠probe.root && ancestors.first()==probe.root）；② 创建期：非引用容器 root 且已有元素 q →「无法借用 `sv`」；③ 保留 R2/R1。
- **验证**：`borrow_soundness` **73/73**（72→73）；`dyn_storage` 3/3；总测试 **1805**；R-12 **11/11**（binary sha `659779C5…`）；示例 19 正确；全部回归套件 + `checks vec_` 38 全过；`clippy` 通过；`evidence -Update` 129/1809/6/1803/1805、`-CheckOnly` OK（B2 73/checks 406 同步）。
- **行为**：F1/F2/F3/F5/F6/G1 拒；G2 数组字段 sibling 写、G3 标量字段写、G4 R18（无 q）、H1/H2 q 死后替换/借用、D7 未用 q push、dyn_storage 允。
- **状态**：**新 P0（IR-50 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；IR-49/48 候选待登记；IR-47 CLOSED；**D178：C+4 冻结留档；暂不做 C+5；R23–R28/B7-R1/R2/R3 不进 C+4**；**D179/D180 范围**；C+3/C+2 未动；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；无发布；L2。
- **文档/证据**：`ir-50-r3-container-replace-borrow-2026-12-25.md`、P-196、21 §432、B7 台账 R3、17/三环 R3、HANDOFF、manifest、B2 同步。
- **CI**：**`a7ff0f21` CI run 51617009626 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；**IR-50 候选（B7-R3）、IR-49 候选（B7-R2）与 IR-48 候选（B7-R1）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；D178 C+4 冻结留档/暂不做 C+5；D179/D180 范围；B7-R1/R2/R3 不进 C+4；无发布；P0 不 waiver；L2。

## B7-R4（2026-12-25 凌晨）— 新发现 P0（IR-51 候选）：嵌套容器/聚合整体替换 与 元素借用互斥
- **触发**：B7 四轮边界探测；R3 `a7ff0f21` 代码：`q=&mut *o.i.v[0]` 后 `o.i.v=sb.v`/`o.i.v=vec_new()`/`o.i=Inner(..)`/`o=Outer(..)`/`o.i.v[0]=&mut y`(嵌套 Vec sibling) 旧 exit 0（FN；rustc 拒）；IR 编号待 Lead/independent 登记（暂记 IR-51 候选；与 IR-50/49/48 同族）；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**。
- **修**：`ty_contains_vec` + `container_write` 扩为「空 place/目标类型递归含 Vec/Index 前字段含 Vec」；保留标量/数组字段、引用字段替换、多字段另一字段、q 死后。
- **验证**：`borrow_soundness` **74/74**（73→74）；`dyn_storage` 3/3；总测试 **1806**；R-12 **11/11**（binary sha `0AB8F823…`）；示例 19 正确；全部回归套件 + `checks vec_` 38 全过；`clippy` 通过；`evidence -Update` 129/1810/6/1804/1806、`-CheckOnly` OK（B2 74/checks 406 同步）。
- **行为**：K1/K9/K11/K12/K13 拒；K10 `o.i.x=9`、K15 `w.r=&mut y`、K16 `w.b=&mut y`、q 死后允；K14 `sa.a=[..]` 旧有保守 FP（rustc 允）记录。
- **状态**：**新 P0（IR-51 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；IR-50/49/48 候选待登记；IR-47 CLOSED；**D178：C+4 冻结留档；暂不做 C+5；R23–R28/B7-R1..R4 不进 C+4**；**D179/D180 范围**；C+3/C+2 未动；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；无发布；L2。
- **文档/证据**：`ir-51-r4-nested-container-replace-2026-12-25.md`、P-197、21 §433、B7 台账 R4、17/三环 R4、HANDOFF、manifest、B2 同步。
- **CI**：**`26df52ec` CI run 51622112966 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；**IR-51 候选（B7-R4）、IR-50 候选（B7-R3）、IR-49 候选（B7-R2）与 IR-48 候选（B7-R1）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；D178 C+4 冻结留档/暂不做 C+5；D179/D180 范围；B7-R1..R4 不进 C+4；无发布；P0 不 waiver；L2。

## B7-R5（2026-12-25 凌晨）— 边界回归固化 + 保守口径记录（非语义变更；无新 IR）
- **目的**：B7-R1..R4 修元素/聚合借用族 4 个 P0 候选（IR-48..51）后，把探测中确认的保守拒绝/允许边界锁成回归，防后续精度轮误伤；**不改语义**（`crates/l-borrow` 未改）。
- **测试**：新增 `element_borrow_boundary_conservative_and_allowed`（6 拒+6 允）：保守拒绝——数组字段整体替换 while q（rustc 允/Man 保守拒，静态映射 stale 诊断 `&mut y` 重复，待精度轮）、T1/T2（q 早于替换，写旧/新根）、`r.v=sb.v`、`&mut Vec` 参数 push、Box 重赋值；允许——引用字段替换 `w.r=&mut y`、多字段另一字段 `w.b=&mut y`、数组 sibling 槽写、标量字段写、未用 `&mut sv` 后建 q、`take(sv.v)` 移动容器（rustc 拒 E0505/Man 安全允）。
- **记录**：返回引用 v1 一律拒；循环/条件移动、`&mut` 隐式重借用（`g(r);g(r)` 允）、`&mut` 复制拒；Vec 变更/容器替换/嵌套替换/动态下标/参数引用/数组 of Vec 拒；`Vec<Vec>` 下标语法不支持；S4/T1/T2 静态映射 stale 根因待后续精度轮（需按程序点快照/重建；不可草率改）。
- **验证**：`borrow_soundness` **75/75**（74→75）；`dyn_storage` 3/3；总测试 **1807**；R-12 **11/11**（binary sha `488CBF88…`）；示例 19 正确；全部回归套件 + `checks vec_` 38 全过；`clippy` 通过（修 doc list overindent）；`evidence -Update` 129/1811/6/1805/1807、`-CheckOnly` OK（B2 75/checks 406 同步）。
- **状态**：**无新 P0/IR**；**IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与复核**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7）**；**D178：C+4 冻结留档；暂不做 C+5；R23–R28/B7-R1..R5 不进 C+4**；**D179/D180 范围**；C+3/C+2 未动；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；无发布；L2。
- **文档/证据**：`b7-r5-boundary-regression-2026-12-25.md`、P-198、21 §434、B7 台账 R5、17/三环 R5、HANDOFF、manifest、B2 同步。
- **全量门/CI**：**通过：尝试1 `00:34:14–00:47:14`（779.4s ≈13.0min；exit 0；1807 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `4b596025`（含 Lead/其他线更新）；**committed crates 仅 `tests/borrow_soundness.rs`（`crates/l-borrow` 零改动）**；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R5 只跑 CI。
