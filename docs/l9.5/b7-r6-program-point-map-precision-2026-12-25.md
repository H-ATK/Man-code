# B7-R6（精度轮；**无新 P0**）：数组字段替换 × 元素借用——扫描期程序点映射（修 R5 记录的 S4 保守 FP）（2026-12-25 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**无新 P0/IR**（修 R5 记录的保守 FP S4/K14 → 精度项；可归入 IR-50/51 族或 P2 精度候选，归并待 Lead/independent）；**IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R6 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`（R5 测试更新 + R6 新测试）；无诊断码/语法/其它 crates；测试 **1807→1808**；`borrow_soundness` 75→**76**；`checks` 406 不变。

## 1. 缺陷（R5 记录的保守 FP；非 FN）
```man
struct SA { a: [&mut i64; 2] }
let mut sa = SA([&mut z1, &mut z2])
let q = &mut *sa.a[0]      // q 真正别名 z1
sa.a = [&mut y, &mut w]    // rustc 允（数组字段整体替换；旧 &mut z1 被 drop，q 仍指向栈上 z1）
*q = 6                     // R5：Man 拒「`&mut y` 与 `&mut y` 冲突」（S4/K14 FP）
```
- 根因：**创建期静态映射 stale**——q 的 Ref 在创建期用**最终** `field_base` 解析（R5 时最终映射已被 `sa.a=[&mut y,&mut w]` 改为 y），q 事实被错挂 `root=y`；替换语句又新建 `root=y` 事实 → `explain` 报两 `&mut y` 冲突 → 拒合法代码。
- 连带：T1/T2（q 早于替换 + 替换后写旧根 z1/新根 y；rustc 拒）虽也拒，但诊断错误地落在替换语句（`&mut y` 重复），而非真正的 `z1`/`y` 写入。

## 2. 修（`crates/l-borrow/src/check.rs`，+43）
- **扫描期按程序点记录**：`scan_ref_base: HashMap<(bi,si), (root, RefBase)>`——扫描循环（本身按程序顺序维护 `field_base`）遇到 `Rvalue::Ref { place: rp }` 且投影含 `Deref`（`dpos>0`）时，用**当时**的 `field_base` 按 `key_from_projections(&rp.projections[..dpos])` 解析基并记录；
- **创建期优先提示**：R1 重借用解析 `hb` 改为 `scan_ref_base[(bi,si)]`（root 匹配）→ 回退原 `field_base` → `holder_base`；
- 其余逻辑不变（R3/R4 容器写冲突、R2 Vec 变更、R1 祖先保活、R18/R19/R28）。
- 效果：q 早于替换 → q 挂旧根 z1（程序点正确）；S4 允许（与 rustc 一致）；T1/T2 拒且诊断正确（`z1`/`y`）；Vec 容器替换/元素替换仍拒（rustc 拒）；数组同槽/兄弟槽替换允（rustc 允）。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R5 | B7-R6 | rustc |
|---|---|---|---|
| S4 `q=&mut *sa.a[0]; sa.a=[&mut y,&mut w]; *q=6` | 拒（FP） | **允** | 允 |
| T1 同上 + 替换后 `z1=7` | 拒（错误诊断） | **拒**（`无法写入 z1`） | 拒 |
| T2 同上 + 替换后 `y=7` | 拒（错误诊断） | **拒**（`无法写入 y`） | 拒 |
| T3 q 后建 + `y=7` | 拒 | 拒（`y`） | 拒 |
| T4 q 后建 + `z1=7` | 允 | 允（安全保守差异） | 拒（E0506） |
| Z7 `sa.a[0]=&mut y` while q on [0] | 允 | 允（数组同槽替换） | 允（K8 族） |
| Z8 `sa.a[1]=&mut y` while q on [0] | 允 | 允（数组 sibling 槽） | 允 |
| AA/AB Vec 元素槽替换 while q | 拒 | **拒**（`sv.v.ptr.*[…]`） | 拒 |
| Z6 Vec 字段整体替换 while q | 拒 | **拒**（`sv.v`） | 拒 |
| Z9 结构体整体替换（含 Vec）while q | 拒 | **拒**（`sv`） | 拒 |
| AC 裸数组同槽替换 while q | 允 | 允 | —（安全） |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r6.json`；binary sha `A6991821…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R28/B7-R1..R5 回归 | 通过 | **通过**（borrow 76/76；dyn_storage 3/3；全部套件绿） | — |

## 4. 测试
- 新增 `array_field_replace_element_borrow_order_precision`（**4 拒 + 4 允**）：T1/T2 拒（needle `z1`/`y`）；S4 允、T4 允、数组同槽替换允、数组 sibling 槽允；Vec 元素槽替换/字段整体替换仍拒。
- 更新 R5 测试 `element_borrow_boundary_conservative_and_allowed`：`b7r5_array_whole_replace_conservative`（拒）→ `b7r5_array_whole_replace_allowed`（允；B7-R6 起与 rustc 一致）；T1/T2 仍拒；**5 拒 + 7 允**。
- `borrow_soundness` 75→**76**；总测试 1807→**1808**（1812 tests / 6 ignored / 1806 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 76/76；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过；`clippy --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1812/6/1806/1808；`-CheckOnly` OK（B2 76、`checks` 406 同步）；`manifest.tests=1808`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `01:11:15–01:23:21`（725.6s ≈12.1min；exit 0；1808 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `c07aac4d`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R6 只跑 CI。
- CI：**`e4f34957` CI run 51633834686 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **无新 P0/IR**；**R5 记录的 S4 保守 FP 已修（精度项；归并待 Lead/independent）**；**IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R6 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 修法是**扫描期程序点提示**（仅 `Rvalue::Ref` 且含 `Deref` 的创建点）；未做全量「每语句映射快照/重建」；对更复杂 stale（如经引用局部链创建后再替换、跨块多轮映射）仍按原保守路径；未观测到新 FN。
- T4（q 后建、写旧根 z1）Man 允、rustc 拒（E0506，疑 rustc 对旧数组槽贷款保守）——安全保守差异，记录不改。
- 未穷举：HashMap/Box 整体替换、闭包捕获 + 容器替换、`Vec<Vec>`、线程/锁/SMP（GAP-03 余项）、ISR/SYN/条件 drop。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
