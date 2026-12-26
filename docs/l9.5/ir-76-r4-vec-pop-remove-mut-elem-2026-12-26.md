# B8-R4（新发现 P0 候选，暂记 **IR-76**，待 Lead 登记/P30 复核）：`vec_pop`/`vec_remove`/`vec_swap_remove` 取出的 `&mut` 元素未建事实（根写/读未检）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）候选**；**IR-76 候选（B8-R4；`b46e6ca6` 提交/门 893.7s/1835/CI `51872227585` success/回填；待 Lead 登记与 P30 复核；不自行定号/不自行关闭；P0 不 waiver）**；**B8-R4 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R4 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1834→1835**；`borrow_soundness` 102→**103**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B8-R4；B8-R3 `ef06a329` 代码；rustc 1.100.1 拒 E0506）
```man
let mut v: Vec<&mut i64> = vec_new()
vec_push(v, &mut z1)
let q: &mut i64 = vec_pop(v)   // q 取得 &mut z1（v 不再持有）
z1 = 5i64                      // L1：q 存活（随后 *q=7）→ rustc E0506；旧 exit 0（FN）
*q = 7i64
```
- **L1** `q=vec_pop(v); z1=5; *q=7` → 旧 exit 0（FN；E0506）。
- **L5** 两弹：`push z1; push z2; q=pop; r=pop; z1=5; *r=7`（r=z1）→ 旧 exit 0（FN；E0506）。
- **L7** `q=pop(z1); push z2; z1=5; *q=7` → 旧 exit 0（FN；E0506）。
- **L9** `q=vec_remove(v,0); z1=5; *q=7` → 旧 exit 0（FN；E0506）。
- **M1/M3/M5** `vec_remove(v,0)` 写 z1、`vec_remove(v,1)` 写 z2、`vec_swap_remove(v,0)` 写 z1 → 旧 exit 0（FN；E0506）。
- 根因：`Rvalue::VecPop`/`VecRemove`/`VecSwapRemove` 无事实建置（R24/R25/R26 只覆盖 `vec_get`/`vec_push`）；q 的根不追、容器旧元素事实也不随弹出释放。
- **保持/允许（rustc 允；不得误报）**：L2 `q=pop; *q=7; z1=5`（用后写根）；L3 `q=pop; z1=5`（q 未用）；L4 `q=pop(z1); push z2; *q=7`；M4 `q=remove(0); *q=7; z1=5`；L6/L8 再次 push 同根保持拒（q 与 `&mut z1` 冲突）。
- **边界（诚实）**：聚合元素（`Vec<WR>` pop 出含 `&mut` 聚合）暂不追（R5 候选）；**容器未再用即释放元素事实**是 Man 既有模型近似（M2 `v.remove(0); z2=5` Rust 因 `Vec` drop 仍 E0506，Man 允——既有边界，不在 R4 改）；动态下标 `vec_remove` 取全部元素基（保守多基）；非直线/循环不建（清栈）。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. 扫描期容器元素栈 `vec_stack: (容器, 前缀) → Vec<元素基组>`（直线/入口块）：`VecPush` 压入 `ref_bases` 基（无基 → 清栈）；`VecPop` 弹栈取被弹基；`VecRemove/SwapRemove` 常量下标取该元素基、动态下标取全部基，之后清栈；`VecClear/Truncate/Drain/Set/Insert/Extend/Sort/Retain/Reverse/ShrinkToFit` 清栈；非直线块清栈。
2. 直线记录 `vec_pop_roots[(bi,si)] = (容器, 基列表)`；为 `q`（`&mut` ref 局部）建 `holder=q` 的 Mut 根事实（`root=元素根`；`stmt_new` 登记、`killed_by` 登记）。
3. 运行期：`VecPop/Remove` 语句先释放容器对弹/删元素的旧事实（`holder==容器 && root∈弹/删根`），再按 q 新事实检查 → `z1=5` 与 `&mut q` 冲突；再次 push 同根与 q 冲突（L6/L8 保持拒）。
**不改**：R1–R29/B8-R1..R3 既有语义；`vec_get`/`vec_push` 既有路径；Vec 元素事实 NLL 近似；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R3 | B8-R4 | rustc |
|---|---|---|---|
| L1 `q=pop; z1=5; *q=7` | 允（FN） | **拒**（`无法写入 z1：它正被 &mut q 借用`） | E0506 |
| L5 两弹旧根 z1 | 允（FN） | **拒** | E0506 |
| L7 `q=pop; push z2; z1=5; *q=7` | 允（FN） | **拒** | E0506 |
| L9 `q=vec_remove(v,0); z1=5; *q=7` | 允（FN） | **拒** | E0506 |
| M1/M3/M5 remove/swap_remove 写所选根 | 允（FN） | **拒** | E0506 |
| L2/L3/L4/M4（用后写根/q 未用/push 其它/remove 后先 *q） | 允 | **允** | 允 |
| L6/L8 再次 push 同根 | 拒 | 拒（保持） | E0499 |
| M2 `remove(0); z2=5`（容器仍持 z2） | 允 | 允（**Man 模型近似；Rust E0506 因 Vec drop——既有边界**） | E0506 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r4.json`；binary sha `3ADA9092…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `vec_pop_remove_mut_elem_alias_rejected`（**4 拒 + 4 允**）：L1/L5/L7/L9 拒；L2/L3/L4/M4 允（M1/M3/M5/L6/L8 由探针验证；L6/L8 既有拒）。
- `borrow_soundness` 102→**103**；总测试 1834→**1835**（1839/6/1833/1835）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 103/103；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 103/checks 406）。
- 探针：`%TEMP%\b8r4-probe`（K1–K8、L1–L9、M1–M5）；rustc 对照 `%TEMP%\b8r4-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `08:40:12–08:55:09`（893.7s ≈14.9min；exit 0；1835 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `b46e6ca6`；门期间无提交（HEAD 恒定）；B8-R4 只跑 CI。
- CI：**`b46e6ca6` CI run `51872227585` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R4 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）候选**；**IR-76 候选（B8-R4）待 Lead 登记/P30**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R4 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R4 只追 **`&mut` 引用元素** 的 pop/remove/swap_remove（L1/L5/L7/L9/M1/M3/M5）；聚合元素 `Vec<WR>`（含 &mut 聚合）pop 不追（R5 候选）；共享元素/`Vec<&i64>` 不追；**容器未再用即释放元素事实**（M2）为既有模型近似；动态下标 remove 保守多基；非直线/循环清栈（不建）。
- R28/R2 闭包边界、R3 字段重赋值（G1/G2 旧 FP 未修，R5 候选）、R1 数组元素路径精度、含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R4 未 clean/未独立复核**。
