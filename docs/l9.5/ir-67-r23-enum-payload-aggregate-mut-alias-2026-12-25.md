# B7-R23（**IR-67 OPEN（P0；Lead D208；v42 67/CLOSED 46/OPEN 12；P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P0 29/21 闭；verify task-78 `ab50b797` 已核）**）：枚举 payload 聚合（含 `&mut` 的 struct / `Vec<&mut>`）经 `match` 取出后别名事实丢失 → 写被借根漏报（2026-12-25）

> **状态**：实现/测试完成；门/CI（回填 §5）；**IR-63/64/65/66 保持 OPEN；v41 66/CLOSED 46/OPEN 11（P0 7：IR-01/02/03/63/64/65/66；P2 4；P0 28/21 闭）**；**IR-67 OPEN（P0；Lead D208；v42 67/CLOSED 46/OPEN 12；P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P0 29/21 闭；R23 `2f5aae87` 提交/门 969.2s/1825/CI `51768314744` success/回填；verify task-78 `ab50b797` 已核；R23 未 clean/未独立复核；R24 待）**；**R23 未独立复核**；**D206 恢复**（B7 R23–R40）；**D201/D202** 对齐（R21/R22 OPEN；IR-65/66 修正）；GAP-03/GL-11c/GAP-07/25 仍 OPEN；**D178** C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R23 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1824→1825**；`borrow_soundness` 92→**93**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B7-R23 边界探测；R22 `f5dea3b0` 代码；rustc 1.100.1 拒）
```man
struct WR { r: &mut i64 }
enum EW { A(WR), B(WR) }
enum EVV { A(Vec<&mut i64>), B(Vec<&mut i64>) }
let e: EW = EW::A(WR(&mut z1))
let w = match e { EW::A(w) => w, EW::B(w) => w }   // payload 聚合（WR）移动取出
z1 = 5i64                                          // R1f：w 仍持有 &mut z1 → rustc E0506；旧 exit 0（FN）
*w.r = 7i64
```
- **R1f** `EW::A(WR(&mut z1))` 取 w；`z1=5` while w live → 旧 exit 0（FN；rustc E0506）；**R1** 同。
- **R2c** `EVV::A(v)`（v 已 `vec_push(v,&mut z1)`）取 `w: Vec<&mut i64>`；`let q=&mut *w[0]; z1=5; *q=7` → 旧 exit 0（FN；E0506）。
- **R2d** 同 R2c 但 `z1=5` 在 `q` 之前（w 持有 &mut z1）→ 旧 exit 0（FN；E0506）。
- 根因：R22 只处理 **ref 型 payload**（`EV{A(&mut i64)}` 具名 mut-ref 目标）；聚合 payload 的 `EnumPayload` 目标（WR/Vec 临时）**未重挂 holder**——构造期事实 holder 仍在被搬进枚举的源（`&mut` 临时 / `v`），`match` 移动 `e` 后事实随源结束，`w` 未继承；`Use` 聚合/Vec 移动链（`_8=_9`、`_6=_8`）也未把事实带到 `w`；且 `q=&mut *w[0]` 的引用事实 root=`w`（`holder_base[w]` 在事实构建期尚未建立）写 `z1` 不命中。
- **保持/回归（D210）**：**R2b 取 w 后 q live + `vec_push(w,..)` 拒（回归；非新 FN）**；**R9 `let w=o.w` 字段移动拒（R18）**；**R10 臂内 `w.r` 拒（Man 保守；Rust rc0 隐式重借用）**；R3/R5/R6（R22）拒；R1/R2 其它。**真新 FN=R1f/R2c/R2d（3）**；Rust 5 拒+5 允。
- **允许（不得误报）**：R1b `*w.r=7` 后 `z1=5`（w 死/NLL）；R2e `*q=7` 后 `z1=5`；R2f 仅 `*q=7`；R7 `EVB::B` 单臂 `r=&mut z2; z1=5; *r=7`。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **moved 集合**：事实构建后顺序扫描赋值，维护 `moved[局部]` = 已搬入该局部的源局部集合（`Aggregate` 字段、`Use` 聚合/Vec 移动、`EnumPayload` 传播）；`derived` = payload 聚合目标及其 `Use` 聚合/Vec 移动链。
2. **EnumPayload 聚合重挂**：在 `EnumPayload → 聚合/Vec 目标` 处，把 holder ∈ `moved[枚举源]∪{源}` 的事实改挂到目标（`ancestors.push(old)`；重算 `holder_base[目标]`）；`EV{A(&mut i64)}` 等 ref 目标仍由 R22 处理（避免 R3 早写误报）。
3. **派生链预重挂**：`derived` 源经 `Use` 聚合/Vec 移动 → 预重挂 holder 到目标并更新 `holder_base`（与 R18 后置重挂一致；避免后置顺序使 q 事实 root=w）。
4. **后处理 root 改挂**：对派生局部 h（`holder_base[h]` 唯一基 root≠h），把 `root==h` 且 `holder!=Some(h)` 的引用事实改挂基 root + 拼 path + 祖先 [h]（R2c：`q=&mut *w[0]` 事实 root w → 改挂 z1，写 z1 命中）。
**不改**：R1–R22 既有语义；ref 型 payload（R22）；`&mut *w[0]` 正常读写/`*q`；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R22 | B7-R23 | rustc |
|---|---|---|---|
| R1f/R1 `EW::A(WR(&mut z1))` 取 w；`z1=5` while w live | 允（FN） | **拒**（无法写入 `z1`） | E0506 |
| R2c `EVV::A(v)` 取 w；`q=&mut *w[0]`；`z1=5` while q live | 允（FN） | **拒**（无法写入 `z1`） | E0506 |
| R2d `EVV::A(v)` 取 w；`z1=5`（q 前） | 允（FN） | **拒**（无法写入 `z1`） | E0506 |
| R2b 取 w；q live + `vec_push(w,..)` | 拒 | 拒（保持） | E0499 |
| R1b `*w.r=7` 后 `z1=5`（w 死） | 允 | **允** | 允 |
| R2e `*q=7` 后 `z1=5`；R2f 仅 `*q=7` | 允 | **允** | 允 |
| R7 `EVB::B` 单臂 `r=&mut z2`；`z1=5` | 允 | **允** | 允（z1 未被借） |
| R9 `let w=o.w` 字段移动；`z1=5` | 拒 | 拒（保持） | E0506 |
| R10 臂内 `w.r`（`EW::A(w) => w.r`） | 拒 | 拒（保持；Man 保守） | rc0（隐式重借用；verify 更正） |
| R3/R5/R6（R22 Q2g 族）/R20/R21 | 拒 | 保持 | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r23.json`；binary sha `09EF91BB…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `enum_payload_aggregate_extract_mut_alias_rejected`（**4 拒 + 4 允**）：R1f/R2c/R2d/R2b 拒；R1b/R2e/R2f/R7 允；D210：真新 FN=R1f/R2c/R2d；R2b 回归；R10 Rust rc0/Man 保守。
- `borrow_soundness` 92→**93**；总测试 1824→**1825**（1829/6/1823/1825）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 93/93；`checks ref` 32/`vec_` 38；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5 全过；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 93/checks 406）。
- 探针：`%TEMP%\b7r23-probe`（R1/R1b/R1f/R2b–R2f/R3/R5/R6/R7/R9/R10）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `17:53:45–18:09:59`（969.2s ≈16.2min；exit 0；1825 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `b05cb096`（docs sync/task-81）；窗内无提交（HEAD 恒定）；B7-R23 只跑 CI。
- **`2f5aae87` CI run `51768314744` = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发）**；**R23 CI/回填完成**；**D210/verify**：真新 FN=R1f/R2c/R2d（3）；R2b 回归；R9/R10 保持拒（R10 Rust rc0 隐式重借用/Man 保守）；Rust 5 拒+5 允；矩阵 330/330；**R23 未 clean/未独立复核**。
- CI：**`2f5aae87` CI run `51768314744` = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；**R23 CI/回填完成**；无发布；P0 不 waiver；L2。
- **IR-63/64/65/66 保持 OPEN；v41 66/CLOSED 46/OPEN 11（P0 7：IR-01/02/03/63/64/65/66；P2 4；P0 28/21 闭）**；**IR-67 OPEN（P0；Lead D208；v42 67/CLOSED 46/OPEN 12；P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P0 29/21 闭；R23 `2f5aae87` 提交/门 969.2s/1825/CI `51768314744` success/回填；verify task-78 `ab50b797` 已核；R23 未 clean/未独立复核；R24 待）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **D206 恢复**（B7 R23–R40）；**D201/D202** 对齐；**D178** C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R23 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **D210/verify 更正**：真新 FN=R1f/R2c/R2d（3）；R2b 回归；R9/R10 保持拒（R10 Rust rc0 隐式重借用/Man 保守）；矩阵 55×R18–R23=330/330；R23 未 clean/未独立复核。
- R23 只补**聚合 payload**（struct/Vec 等含 &mut）取出链；ref 型 payload 由 R22；嵌套枚举 payload（`E::A(Inner)` 内层字段）沿用 B6-R8 既有字段基；未新增语法。
- R7 `EVB::B` 单臂允许（z1 未被枚举借；Rust 同）；R10 臂内 `w.r` Man 保守拒（**Rust rc0 隐式重借用**；verify D210 更正）。
- `match` 臂块 `=> { .. }` 语法不支持（Q2l/Q2m）；`if` 表达式不支持（Q4/Q6）——非本轮范围。
- 动态元素基/`holder_base` 为扫描期/事实构建后补；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2；**R23 未独立复核**。
