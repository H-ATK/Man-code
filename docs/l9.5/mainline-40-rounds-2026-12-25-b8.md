# B8 主线 40 轮台账（2026-12-25 起）：GAP-03 P0 借还/内存继续（B8 R1–R40）

> **用户 2026-12-25 22:4x**：「本轮结束后先暂停」→ R29 收口后暂停；**随后用户指示**（本轮）：「先清除后台准备好的待发送目标轮次。然后重新开40轮并每轮结束后自动继续下一轮。就是说重新从第一轮开始跑。跑40轮。继续」→ **B8 R1–R40 重新从第一轮开始；每轮结束自动继续；清除待发送目标（scheduled tasks 0，已核）**。**B7 归档**：R1–R29 已收口（29/40=72.5%；R30–R40 未跑；R24–R28 批待 P30；IR-68..72 候选保持）。**B8 起始 HEAD `2acacf4b`**（B7-R29 回填；工作树含 B8-R1 改动）。历史台账 `mainline-40-rounds-2026-12-24-b7.md`（B7）、`-2026-12-20-b2.md`（B2–B6）保留。

## 规则（B8）
- 每轮：一个可验证 Gate-L/GAP-03 增量 + 测试/证据/文档/状态/交接/提交推送/CI/回填/孤儿清理；全量门 `scripts\check.cmd`；clippy `-D warnings`；`git commit --only`；锁 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock`；`git push origin HEAD:main`；CI `https://api.github.com/repos/H-ATK/Man-code/actions/runs?head_sha=<sha>`。
- 约束：D121–D138 发布冻结（无 Release/dev-latest/Assets；仅 `ci`；`release.yml` 停 `56b9f52b`）；C+4 冻结/D178；D179/D180；D185/D186；P0 不 waiver；L2；Gate-L 未过不得宣称完成；1.0 未完成；不碰他人 WIP；不代签；新 P0 报候选（不自行关闭）。
- 状态：**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）候选**；R24–R28 批待 P30；不预判 v44；无发布/P0 不 waiver/L2。

## 轮次表
| 轮 | 日期 | 主题/提交 | 门 | CI | 状态 |
|---|---|---|---|---|---|
| B8-R1 | 2026-12-25 | **新 P0 候选 IR-73：`&mut` 引用参数多实参别名未检（R1 `two(a,a)` / P16 `apply_mut` 内 `f(a,a)`）**；早退放宽 + Call 参数 direct/read + 两阶段豁免；R29 残留已收（T1 `sh2(a,*a)` FP 修）；borrow 99→**100**；测试 1832；**门尝试1 通过 `22:49:05–23:04:50`（937.3s；1832/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34；开跑 `d8227738`；窗内无提交）** | 见证据；**门绿/CI success；R1 回填** | ✅ 门绿/CI success | `d8227738` + `99f4a573`（CI 回填） |
| B8-R2 | 2026-12-26 | **新 P0 候选 IR-74：闭包捕获含 `&mut` 聚合（`WR`/`O`/`WR2`）根窗口未检（C1/C2/C4/C7/C12）**；`agg_roots` + env 同根（含聚合）+ q 定义 `Ref|Aggregate`；R28 边界收口；borrow 100→**101**；测试 1833；**门尝试1 通过 `07:53:14–08:06:39`（802.1s；1833/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34；开跑 `b190f221`；门期间无提交）**；**CI `51867036438` success（4/4；仅 ci）** | 见证据；**门绿/CI success；R2 回填** | ✅ 门绿/CI success | `b190f221`（门/CI/回填同提交） |
| B8-R3 | 2026-12-26 | **新 P0 候选 IR-75：重赋值 `&mut` 引用字段后旧根借用未随聚合存活（F1/J1/J4/J7/J8）**；`stale_field_roots` + owner 最后使用窗口；G1/G2 旧 FP 未修（R4 候选）；borrow 101→**102**；测试 1834；**门尝试1 通过 `08:16:56–08:30:13`（794.0s；1834/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34；开跑 `ef06a329`；门期间无提交）**；**CI `51869639375` success（4/4；仅 ci）** | 见证据；**门绿/CI success；R3 回填** | ✅ 门绿/CI success | `ef06a329`（门/CI/回填同提交） |
| B8-R4 | 2026-12-26 | **新 P0 候选 IR-76：`vec_pop`/`vec_remove`/`vec_swap_remove` 取出的 `&mut` 元素未建事实（L1/L5/L7/L9/M1/M3/M5）**；容器元素栈 + pop 事实 + 运行期释放旧事实；聚合 pop 不追（R5 候选）；borrow 102→**103**；测试 1835；**门尝试1 通过 `08:40:12–08:55:09`（893.7s；1835/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34；开跑 `b46e6ca6`；门期间无提交）**；**CI `51872227585` success（4/4；仅 ci）** | 见证据；**门绿/CI success；R4 回填** | ✅ 门绿/CI success | `b46e6ca6`（门/CI/回填同提交） |
| B8-R5 | 2026-12-26 | **新 P0 候选 IR-77：聚合元素（`Vec<WR>`/`Vec<WR2>`）pop/remove 取出的含 &mut 聚合未建事实（P1/P4/P5/P6/P7）**；`agg_roots_scan` + pop 聚合事实 + `agg_pop_base`/holder_base；borrow 103→**104**；测试 1836；**门尝试1 通过 `09:03:37–09:19:12`（931.7s；1836/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34；开跑 `7688170a`；门期间无提交）**；**CI `51874835028` success（4/4；仅 ci）** | 见证据；**门绿/CI success；R5 回填** | ✅ 门绿/CI success | `7688170a`（门/CI/回填同提交） |
| B8-R6 | 2026-12-26 | **R3/R5 边界收口（FP 修复；不新增 IR）：重赋值旧借结束（G1/G2/K8/G2o/T1 允；G1b/G2z/V1/V2 拒）**；`scan_deref_base` + ref-chain 首层快照 + `container_write` Vec-only；borrow 104→**105**；测试 1837；**门尝试1 通过 `09:51:21–10:05:40`（855.9s；1837/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34；开跑 `07cd5366`；门期间无提交）**；**CI `51880049358` success（4/4；仅 ci）** | 见证据；**门绿/CI success；R6 回填** | ✅ 门绿/CI success | `07cd5366`（门/CI/回填同提交） |
| B8-R7 | 2026-12-26 | **R15/R16 边界收口（FP 修复；不新增 IR）：闭包捕获 ③ 窗口化（T1/T4/T9/TA/RA1 允；T2/T3/T5 拒）**；闭包别名链 + 最后使用窗口；borrow 105→**106**；测试 1838；**门尝试1 通过 `10:17:29–10:32:41`（908.0s；1838/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34；开跑 `de7b8ef9`；门期间无提交）**；**CI `51882849733` success（4/4；仅 ci）** | 见证据；**门绿/CI success；R7 回填** | ✅ 门绿/CI success | `de7b8ef9`（门/CI/回填同提交） |
| B8-R8 | 2026-12-26 | **R27/R1 边界收口（FP 修复；不新增 IR）：实参从左到右 NLL（`add2(*q, z1)` 允；N1h/N1e/N1f/N1l 拒）**；`check_reads_in_rvalue` 逐实参 `call_state`；M1 残留（R9）；borrow 106→**107**；测试 1839；**门/CI 待回填** | 见证据；全量门（回填） | ⏳ 门中/待回填 | 待提交 |
| B8-R9–R40 | — | 待续 | — | — | — |

## 接续（B7 尾声 → B8）
- B7-R29 收口：`8275d8d7` + 回填 `2acacf4b`；R29 = R27/IR-71 近似修正（间接/闭包形参种类 FP 修复；不新增 IR）；R30 候选 = R1 `two(a,a)` / P16 `f(a,a)`（`&mut` 引用参数多实参别名 FN）→ **B8-R1 主题**。
- B7-R28 收口：`16162997` + 回填 `5e81e9d2`（IR-72 候选）；R27 `3ac30fc1`（IR-71）；R26 `f2c2bc48`（IR-70）；R25 `d8245cf9`（IR-69）；R24 `b5a4e039`（IR-68）；R24–R28 批已收口待 P30（task-82/83/84）。
- B7 归档状态：R1–R29 收口；R30–R40 未跑；B7 未 clean/未独立复核；R19–R23 已由 P29 收口（IR-63..67 CLOSED_BY_REVIEW）。

## B8-R1（2026-12-25，B8 重启后第一轮）— 新 P0 候选 IR-73：`&mut` 引用参数多实参别名未检（R1 `two(a,a)` / P16 `f(a,a)`）；R29 残留收口
- **重启**：用户 23:0x「先清除后台准备好的待发送目标轮次。然后重新开40轮…重新从第一轮开始跑。跑40轮。继续」→ B7 归档 29/40；B8 R1–R40 从第一轮开始（scheduled tasks 0）；起始 `2acacf4b`。
- **缺陷（FN；rustc E0499）**：R1 `fn g(a:&mut i64){ two(a,a) }`、P16 `apply_mut(f: fn(&mut i64,&mut i64), a:&mut i64){ f(a,a) }` 旧允；根因：引用参数无 holder 事实 + `facts.is_empty()` 早退 + 调用点对无事实 ref 局部跳过；R29 试修回退。
- **修**：① `facts.is_empty()` 早退放宽到无 Ref/Fn/Closure 局部/参数；② Call 实参：无投影 ref 局部优先 holder 事实（param base 标 direct）否则合成 root=局部、kind 按 `&mut`/`&`（仅函数参数 direct）；有投影（`*a`/`a.f`/`o.b`）按根+投影读；③ 两两：direct + 非引用读放行（两阶段；R3/T1 允）；同根两次直接参数（R1）、直接+显式重借用（T2/T3）、局部 r+读（T4）仍拒。
- **验证**：新测试 `ref_param_call_alias_rejected`（4 拒+4 允：R1/T2/T3/P16；R3/T1/R4/P15）；`borrow_soundness` **100/100**（99→100）；method_receiver 9/9；nll_driver 3/3；closure_owned_capture 7/7；`checks` 406/0/1；17 套件全绿；R-12 **11/11**（sha `7928D950…`）；示例 19 正确；总测试 **1832**；checks 406 不变；clippy 通过；evidence OK（B2 100/checks 406）。
- **状态**：**IR-73 候选（B8-R1）待 Lead 登记/P30**；**IR-68/69/70/71/72 候选**；B7 归档 29/40；R24–R28 批待 P30；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；v43 67/OPEN 7（P0 3；P2 4）；closed 52；FIXED 4/PARTIAL 4；P0 29/26 闭**；B8 1/40=2.5%；D178 C+4 冻结；D179/D180；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不预判 v44；无发布；L2；B8-R1 未独立复核。
- **文档/证据**：`ir-73-r1-ref-param-call-alias-2026-12-25.md`、P-224、P-223 交叉、21 §459、B8 台账 R1、17/三环 B8-R1、HANDOFF、manifest、B2 同步；B7-R29 报告改名 `b7-r29-indirect-closure-formal-params-2026-12-25.md`。
- **全量门/CI**：**通过：尝试1 `22:49:05–23:04:50`（937.3s ≈15.6min；exit 0；1832 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `d8227738`；门期间无提交；B8-R1 只跑 CI。
- **CI**：**代码 `d8227738` CI run `51802269662` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；**门/回填提交 `99f4a573` CI run `51804273604` = completed/success（4/4；仅 `ci`）**；release 未触发（D121–D138 发布冻结）；**B8-R1 CI/回填完成**；**B8-R1 未 clean/未独立复核**；R2 待（B8 每轮自动继续）。

## B8-R2（2026-12-26，B8 第二轮）— 新 P0 候选 IR-74：闭包捕获含 `&mut` 的聚合（`WR`/`O`/`WR2`）后，闭包存活期间写/读被借根未检；R28 边界收口
- **触发**：B8-R1 `d8227738` 代码；C1 `w=WR(&mut z1); c=||*w.r=7; z1=5; c(0)`、C2 读闭包、C4 嵌套 `O(WR)`、C7 `z1=5` 在 `w` 定义后捕获前、C12 闭包同时写 z1 与 *w.r（env 同根）旧 exit 0（FN；E0506/E0499）；WR2 多根同理；根因：R28 根窗口只对 `&mut` 引用局部求根，聚合 q 跳过；env 同根只查 ref 局部；q 定义只认 `Ref`。
- **修**：`check_closure_mut_capture` 加 `agg_roots`（含 &mut 非 Vec 聚合根集合；字段 ref 传递 + 内层聚合递归）；env 同根用 roots_of（含聚合）→ C12 拒；捕获聚合 q 根集合=roots_of(q)；q 定义位置 `Ref|Aggregate`（C7）；窗口内任一 root 出现 uses/defs → 拒。
- **验证**：新测试 `closure_captured_aggregate_mut_root_rejected`（4 拒+4 允：C1/C2/C4/C7；C3/A4/A2/A3）；`borrow_soundness` **101/101**（100→101）；method_receiver 9/9；nll_driver 3/3；closure_owned_capture 7/7；`checks` 406/0/1；17 套件全绿；R-12 **11/11**（sha `AA8E7161…`）；示例 19 正确；总测试 **1833**；checks 406 不变；clippy 通过；evidence OK（B2 101/checks 406）。
- **状态**：**IR-74 候选（B8-R2）待 Lead 登记/P30**；**IR-68/69/70/71/72/73 候选**；B7 归档 29/40；B8 2/40=5%；R24–R28 批待 P30；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；v43 67/OPEN 7（P0 3；P2 4）；closed 52；FIXED 4/PARTIAL 4；P0 29/26 闭**；D178 C+4 冻结；B7-R1..R29/B8-R1..R2 不进 C+4；D179/D180；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不预判 v44；无发布；L2；B8-R2 未独立复核。
- **文档/证据**：`ir-74-r2-closure-captured-aggregate-mut-root-2026-12-26.md`、P-225、P-222 交叉、21 §460、B8 台账 R2、17/三环 B8-R2、HANDOFF、manifest、B2 同步。
- **全量门/CI**：**通过：尝试1 `07:53:14–08:06:39`（802.1s ≈13.4min；exit 0；1833 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `b190f221`；门期间无提交（HEAD 恒定）；B8-R2 只跑 CI。
- **CI**：**`b190f221` CI run `51867036438` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R2 CI/回填完成**；**B8-R2 未 clean/未独立复核**；R3 待。

## B8-R3（2026-12-26，B8 第三轮）— 新 P0 候选 IR-75：重赋值 `&mut` 引用字段后，旧根借用未随聚合存活（F1/J1/J4/J7/J8）
- **触发**：B8-R2 `b190f221` 代码；F1 `w=WR(&mut z1); w.r=&mut z2; z1=5; *w.r=7`、J1 `z1=5; let x=*w.r`、J2 `z1=5; let y=&mut *w.r`、J4 嵌套 `o.w.r=&mut z2; z1=5; *o.w.r=7`、J7 `w.r=&mut z2; *w.r=7; z1=5; *w.r=8`、J8 二次重赋值旧根 z2 旧允（FN；E0506/E0499）；根因：字段重赋值杀旧事实（root z1）→ 当成旧借结束；Rust 语义：覆盖 `&mut` 引用字段不结束旧根借用，旧根随聚合存活到最后使用。
- **修**：字段重赋值（全字段投影且 `place_ty_of == &mut 引用`）杀旧前记 `stale_field_roots (owner, old_root, pos)`；运行期循环后求 owner 最后使用 `last`；窗口 `(pos,last]` 内 old_root 出现 uses/defs → 拒；`last==pos` 放行。旧事实仍杀（不干扰 `*w.r`）；聚合/Vec 字段整值替换不记（R12 combo 允）。
- **验证**：新测试 `reassigned_mut_field_old_root_borrow_rejected`（4 拒+4 允：F1/J1/J4/J7；H1/H2/H3/H5）；`borrow_soundness` **102/102**（101→102）；method_receiver 9/9；nll_driver 3/3；closure_owned_capture 7/7；`checks` 406/0/1；17 套件全绿；R-12 **11/11**（sha `207724D7…`）；示例 19 正确；总测试 **1834**；checks 406 不变；clippy 通过；evidence OK（B2 102/checks 406）。
- **状态**：**IR-75 候选（B8-R3）待 Lead 登记/P30**；**IR-68/69/70/71/72/73/74 候选**；B7 归档 29/40；B8 3/40=7.5%；R24–R28 批待 P30；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；v43 67/OPEN 7（P0 3；P2 4）；closed 52；FIXED 4/PARTIAL 4；P0 29/26 闭**；D178 C+4 冻结；B7-R1..R29/B8-R1..R3 不进 C+4；D179/D180；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不预判 v44；无发布；L2；B8-R3 未独立复核；**G1/G2 旧 FP 未修（R4 候选）**。
- **文档/证据**：`ir-75-r3-reassigned-mut-field-old-root-2026-12-26.md`、P-226、21 §461、B8 台账 R3、17/三环 B8-R3、HANDOFF、manifest、B2 同步。
- **全量门/CI**：**通过：尝试1 `08:16:56–08:30:13`（794.0s ≈13.2min；exit 0；1834 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `ef06a329`；门期间无提交（HEAD 恒定）；B8-R3 只跑 CI。
- **CI**：**`ef06a329` CI run `51869639375` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R3 CI/回填完成**；**B8-R3 未 clean/未独立复核**；R4 待。

## B8-R4（2026-12-26，B8 第四轮）— 新 P0 候选 IR-76：`vec_pop`/`vec_remove`/`vec_swap_remove` 取出的 `&mut` 元素未建事实（根写/读未检）
- **触发**：B8-R3 `ef06a329` 代码；L1 `v.push(&mut z1); let q=&mut i64=vec_pop(v); z1=5; *q=7`、L5 两弹旧根 z1、L7 pop 后 push z2 再写 z1、L9 `vec_remove(v,0)` 后写 z1、M1/M3/M5 remove/swap_remove 写所选根旧允（FN；E0506）；根因：VecPop/VecRemove/VecSwapRemove 无事实建置；容器旧元素事实不随弹出释放。
- **修**：扫描期容器元素栈（ref_bases；VecPush 压栈；VecPop 弹栈；VecRemove/SwapRemove 常量下标取元素、动态取全部后清栈；VecClear/Truncate/Drain/Set/Insert/Extend/Sort/Retain/Reverse/ShrinkToFit 清栈；非直线清栈）→ `vec_pop_roots[(bi,si)]`；为 q（&mut ref 局部）建 holder=q 的 Mut 根事实（stmt_new/killed_by）；运行期 VecPop/Remove 先释放容器旧元素事实（holder==容器 && root∈根）再按 q 新事实检查 → z1=5 与 &mut q 冲突；再次 push 同根与 q 冲突（L6/L8 保持拒）。
- **验证**：新测试 `vec_pop_remove_mut_elem_alias_rejected`（4 拒+4 允：L1/L5/L7/L9；L2/L3/L4/M4）；`borrow_soundness` **103/103**（102→103）；method_receiver 9/9；nll_driver 3/3；closure_owned_capture 7/7；`checks` 406/0/1；17 套件全绿；R-12 **11/11**（sha `3ADA9092…`）；示例 19 正确；总测试 **1835**；checks 406 不变；clippy 通过；evidence OK（B2 103/checks 406）。
- **状态**：**IR-76 候选（B8-R4）待 Lead 登记/P30**；**IR-68/69/70/71/72/73/74/75 候选**；B7 归档 29/40；B8 4/40=10%；R24–R28 批待 P30；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；v43 67/OPEN 7（P0 3；P2 4）；closed 52；FIXED 4/PARTIAL 4；P0 29/26 闭**；D178 C+4 冻结；B7-R1..R29/B8-R1..R4 不进 C+4；D179/D180；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不预判 v44；无发布；L2；B8-R4 未独立复核；**聚合 pop 不追（R5 候选）；M2 既有边界**。
- **文档/证据**：`ir-76-r4-vec-pop-remove-mut-elem-2026-12-26.md`、P-227、21 §462、B8 台账 R4、17/三环 B8-R4、HANDOFF、manifest、B2 同步。
- **全量门/CI**：**通过：尝试1 `08:40:12–08:55:09`（893.7s ≈14.9min；exit 0；1835 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `b46e6ca6`；门期间无提交（HEAD 恒定）；B8-R4 只跑 CI。
- **CI**：**`b46e6ca6` CI run `51872227585` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R4 CI/回填完成**；**B8-R4 未 clean/未独立复核**；R5 待。

## B8-R5（2026-12-26，B8 第五轮）— 新 P0 候选 IR-77：聚合元素（`Vec<WR>`/`Vec<WR2>`）pop/remove 取出的含 `&mut` 聚合未建事实
- **触发**：B8-R4 `b46e6ca6` 代码；P1 `v.push(WR(&mut z1)); let w:WR=vec_pop(v); z1=5; *w.r=7`、P4 pop 后 `q=&mut *w.r; z1=5`、P5 `Vec<WR2>` pop 后 z2=5、P6 先存局部 w0 再 push/pop、P7 `vec_remove(v,0)` 取 WR 后 z1=5 旧允（FN；E0506）；根因：R4 只追 `Vec<&mut T>` 引用元素；聚合 push 无 ref_bases → 栈清空；pop 后 w 无根事实；`&mut *w.r` 无 holder_base。
- **修**：`agg_roots_scan`（含 &mut 非 Vec 聚合构造根表；VecPush 聚合值回退）；`q_tracked` 扩到含 &mut 非 Vec 聚合 → `vec_pop_roots`；为 w 建 holder=w 根事实（多根多条）；`holder_base[w]` 单根=基/多根=歧义；`agg_pop_base` 预计算 + R26 重借用解析回退 → `&mut *w.r` 改挂根 z1 + 祖先 [w]（P4 拒）。
- **验证**：新测试 `vec_pop_remove_aggregate_mut_elem_rejected`（4 拒+4 允：P1/P4/P5/P7；A1/A2/A3/P3）；`borrow_soundness` **104/104**（103→104）；method_receiver 9/9；nll_driver 3/3；closure_owned_capture 7/7；`checks` 406/0/1；17 套件全绿；R-12 **11/11**（sha `DECDCF66…`）；示例 19 正确；总测试 **1836**；checks 406 不变；clippy 通过；evidence OK（B2 104/checks 406）。
- **状态**：**IR-77 候选（B8-R5）待 Lead 登记/P30**；**IR-68/69/70/71/72/73/74/75/76 候选**；B7 归档 29/40；B8 5/40=12.5%；R24–R28 批待 P30；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；v43 67/OPEN 7（P0 3；P2 4）；closed 52；FIXED 4/PARTIAL 4；P0 29/26 闭**；D178 C+4 冻结；B7-R1..R29/B8-R1..R5 不进 C+4；D179/D180；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不预判 v44；无发布；L2；B8-R5 未独立复核；**G1/G2 旧 FP 未修（R6 候选）**。
- **文档/证据**：`ir-77-r5-vec-pop-aggregate-mut-elem-2026-12-26.md`、P-228、21 §463、B8 台账 R5、17/三环 B8-R5、HANDOFF、manifest、B2 同步。
- **全量门/CI**：**通过：尝试1 `09:03:37–09:19:12`（931.7s ≈15.5min；exit 0；1836 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `7688170a`；门期间无提交（HEAD 恒定）；B8-R5 只跑 CI。
- **CI**：**`7688170a` CI run `51874835028` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R5 CI/回填完成**；**B8-R5 未 clean/未独立复核**；R6 待。

## B8-R6（2026-12-26，B8 第六轮）— R3/R5 边界收口（FP 修复；不新增 P0/IR）：重赋值旧借结束语义（局部引用重赋值 / 整聚合重赋值）
- **触发**：B8-R5 `7688170a` 代码；R3/R5 边界 G1 `r=&mut z1; q=&mut *r; r=&mut z2; *q=7`、G2 `w=WR(&mut z1); q=&mut *w.r; w=WR(&mut z2); *q=7`、K8 `WR2`、G2o 嵌套 `O(WR)`、T1 元组、G1d `*r=7; *q=8` 旧 exit 1（FP；Rust 允）；根因：`&mut *r` 用最终基 z2；`check_write_place` 祖先回退对空投影无条件生效（本意仅 Vec 容器写）。
- **修**：`scan_deref_base` 顺序扫描引用局部当前基（`r=&mut z1`→z1；`r=&mut r0`→r0 本身保留中间层；`r2=&mut *r` 逐层解；非直线/分支→None）；`&mut *r` 事实首层用快照；`container_write` 仅 Vec 容器写/整体替换（`place 空且局部含 Vec || target_has_vec || Index 前字段含 Vec`）；整聚合（非 Vec）重赋值允；Vec 整体/字段替换仍拒。
- **验证**：新测试 `reassign_old_borrow_ended_allowed`（4 允+4 拒：G1/G1d/G2/K8；G1b/G2z/V1/V2）；`borrow_soundness` **105/105**（104→105）；method_receiver 9/9；nll_driver 3/3；closure_owned_capture 7/7；`checks` 406/0/1；17 套件全绿；R-12 **11/11**（sha `5C5F1285…`）；示例 19 正确；总测试 **1837**；checks 406 不变；clippy 通过；evidence OK（B2 105/checks 406）。
- **状态**：**R6 为 R3/R5 边界收口（FP 修复；不新增 P0/IR）**；**IR-68/69/70/71/72/73/74/75/76/77 候选**；B7 归档 29/40；B8 6/40=15%；R24–R28 批待 P30；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；v43 67/OPEN 7（P0 3；P2 4）；closed 52；FIXED 4/PARTIAL 4；P0 29/26 闭**；D178 C+4 冻结；B7-R1..R29/B8-R1..R6 不进 C+4；D179/D180；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不预判 v44；无发布；L2；B8-R6 未独立复核；**条件/分支重赋值 FP 保留；Vec 重赋值仍拒**。
- **文档/证据**：`b8-r6-reassign-old-borrow-ended-2026-12-26.md`、P-229、P-226 交叉、21 §464、B8 台账 R6、17/三环 B8-R6、HANDOFF、manifest、B2 同步。
- **全量门/CI**：**通过：尝试1 `09:51:21–10:05:40`（855.9s ≈14.3min；exit 0；1837 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `07cd5366`；门期间无提交（HEAD 恒定）；B8-R6 只跑 CI。
- **CI**：**`07cd5366` CI run `51880049358` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R6 CI/回填完成**；**B8-R6 未 clean/未独立复核**；R7 待。

## B8-R7（2026-12-26，B8 第七轮）— R15/R16 边界收口（FP 修复；不新增 P0/IR）：闭包捕获 ③ 窗口化（闭包最后一次使用后/未用闭包后再用捕获局部 → 允）
- **触发**：B8-R6 `07cd5366` 代码；T1 `r=&mut z1; c=||*r=7; c(0); *r=8`、T4 `w=WR(&mut z1); c=||*w.r=7; c(0); *w.r=8`、T9 闭包未用 `*r=8`、TA `f=||*q; f(); *q=6`、RA1 `r=&mut z2` 在闭包存活期间 旧一律拒（FP；rustc 允）；根因：R15 ③ 扫描 q 所有使用未按闭包存活窗口限定。
- **修**：`check_closure_mut_capture` ③ 同 R28 求闭包别名链与最后使用 `last`；仅窗口（捕获后、`last` 前）内 uses 含 q → 拒；`last` 后/闭包未用 → 允；② 重复捕获拒保留；R28/R2 根窗口保留。
- **验证**：新测试 `closure_capture_use_after_last_use_allowed`（5 允+3 拒：T1/T4/T9/TA/RA1；T2/T3/T5）；R15/R16 保守固化用例 CL3/CL3d/TA/TB/UB/UC 改 acc；`borrow_soundness` **106/106**（105→106）；method_receiver 9/9；nll_driver 3/3；closure_owned_capture 7/7；`checks` 406/0/1；17 套件全绿；R-12 **11/11**（sha `4E8FEF7C…`）；示例 19 正确；总测试 **1838**；checks 406 不变；clippy 通过；evidence OK（B2 106/checks 406）。
- **状态**：**R7 为 R15/R16 边界收口（FP 修复；不新增 P0/IR）**；**IR-68/69/70/71/72/73/74/75/76/77 候选**；B7 归档 29/40；B8 7/40=17.5%；R24–R28 批待 P30；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；v43 67/OPEN 7（P0 3；P2 4）；closed 52；FIXED 4/PARTIAL 4；P0 29/26 闭**；D178 C+4 冻结；B7-R1..R29/B8-R1..R7 不进 C+4；D179/D180；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不预判 v44；无发布；L2；B8-R7 未独立复核；**条件/循环窗口按 (bi,si) 线性近似；逃逸窗口按最后使用近似**。
- **文档/证据**：`b8-r7-closure-capture-use-after-last-use-2026-12-26.md`、P-230、P-208/P-209 交叉、21 §465、B8 台账 R7、17/三环 B8-R7、HANDOFF、manifest、B2 同步。
- **全量门/CI**：**通过：尝试1 `10:17:29–10:32:41`（908.0s ≈15.1min；exit 0；1838 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `de7b8ef9`；门期间无提交（HEAD 恒定）；B8-R7 只跑 CI。
- **CI**：**`de7b8ef9` CI run `51882849733` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R7 CI/回填完成**；**B8-R7 未 clean/未独立复核**；R8 待。

## B8-R8（2026-12-26，B8 第八轮）— R27/R1 边界收口（FP 修复；不新增 P0/IR）：实参从左到右 NLL（`add2(*q, z1)`；q 最后使用在较早实参 → 后续读根允）
- **触发**：B8-R7 `de7b8ef9` 代码；N1a `let q=&mut z1; add2(*q, z1)` 旧 exit 1（FP；Rust 允：arg0 `*q` 为 q 最后使用，arg1 读 z1 不再冲突）；根因：Call 臂逐实参用同一全量 state，未按较早实参结束 q 最后使用剥离 q 事实。
- **修**：`check_reads_in_rvalue` 增 `bi,si`；Call 臂逐实参构造 `call_state`：较早实参 aj<ai 为读穿引用 `*h` 且 h 在 `args[ai..]`/后续 stmt 不再用 → 移除 holder==h 事实后再查该实参；两两 arg_entries 检查（R27/R29/R1）不变。
- **验证**：新测试 `call_arg_left_to_right_nll_allowed`（4 允+4 拒：N1a/N1c/N1j/M7；N1h/N1e/N1f/N1l）；`borrow_soundness` **107/107**（106→107）；method_receiver 9/9；nll_driver 3/3；closure_owned_capture 7/7；`checks` 406/0/1；17 套件全绿；R-12 **11/11**（sha `40670739…`）；示例 19 正确；总测试 **1839**；checks 406 不变；clippy 通过；evidence OK（B2 107/checks 406）。
- **状态**：**R8 为 R27/R1 边界收口（FP 修复；不新增 P0/IR）**；**IR-68/69/70/71/72/73/74/75/76/77 候选**；B7 归档 29/40；B8 8/40=20%；R24–R28 批待 P30；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；v43 67/OPEN 7（P0 3；P2 4）；closed 52；FIXED 4/PARTIAL 4；P0 29/26 闭**；D178 C+4 冻结；B7-R1..R29/B8-R1..R8 不进 C+4；D179/D180；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不预判 v44；无发布；L2；B8-R8 未独立复核；**M1 `f2(*q,&mut z1)` 残留 FP（R9 候选）**。
- **文档/证据**：`b8-r8-call-arg-order-nll-2026-12-26.md`、P-231、21 §466、B8 台账 R8、17/三环 B8-R8、HANDOFF、manifest、B2 同步。
- **全量门/CI**：（回填）。
