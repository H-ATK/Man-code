# B7-R24（新发现 P0 候选，暂记 **IR-68 候选**，待 Lead 登记/P30 复核）：聚合构造搬入 &mut 别名（`O(w)`/`(w,1)`）与嵌套 `WRV` 的 `vec_get` 元素借用事实丢失（2026-12-25）

> **状态**：实现/测试完成；门/CI 回填 §5；**IR-63/64/65/66/67 → CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-68 候选（B7-R24 聚合构造搬入 + 嵌套 WRV vec_get）：`b5a4e039` 提交/门 982.7s/1826/CI `51773760666` success/回填；待 Lead 登记与 P30 复核（不自行定号/不自行关闭；P0 不 waiver；v43 67/OPEN 7；closed 52；FIXED 4/PARTIAL 4；P0 29/26 闭）**；**R24 未 clean/未独立复核**；R25 待；**D206 恢复**（B7 R24–R40；R24–R28 → P30）；D178 C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R24 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1825→1826**；`borrow_soundness` 93→**94**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B7-R24 边界探测；R23 `2f5aae87` 代码；rustc 1.100.1 拒）
```man
struct WR { r: &mut i64 }
struct O { w: WR }
enum EW { A(WR), B(WR) }
let e: EW = EW::A(WR(&mut z1))
let w = match e { EW::A(w) => w, EW::B(w) => w }
let o = O(w)                     // 聚合构造搬入（S6）；或 let t=(w,1i64)（S6d）
z1 = 5i64                        // o 仍持有 &mut z1 → rustc E0506；旧 exit 0（FN）
*o.w.r = 7i64
```
- **S6** `O(w)` 搬入后 `z1=5` while o live（且 `*o.w.r=7`）→ 旧 exit 0（FN；rustc E0506）。
- **S6c** `O(w)` 后 `q=&mut *o.w.r; z1=5; *q=7` → 旧 exit 0（FN；E0506）。
- **S6d** 元组 `let t=(w,1i64); z1=5; *t.0.r=7` → 旧 exit 0（FN；E0506）。
- **S3b** `enum EW3{A(WRV),B(WRV)}`（`WRV{v:Vec<&mut i64>}`）；取 w 后 `q=&mut *vec_get(w.v,0); vec_push(w.v,&mut y); *q=7` → 旧 exit 0（FN；rustc E0499：`w.v` 被 q 借用期间再 push）。
- **根因**：① R23 重挂只覆盖 `EnumPayload` 目标与 `Use` 移动链；**`Aggregate` 构造（`O(w)`/`(w,1)`）** 把 w 搬入 o 后事实 holder=w 随 w 结束，o 未继承；② `vec_get(w.v,i)` 的临时根（`vecget_dyn_origin`）容器是派生聚合 w、嵌套 `w.v` 元素基快照为空 → 引用事实 root=临时（未挂 w），`vec_push(w.v)` 不命中。
- **保持/回归**：S6f 直接 `O(WR(&mut z1)); z1=5; *o.w.r=7` 拒（旧拒；R18/pass_edges 保持）；S6g 直接 O 后 `*o.w.r=7; z1=5` 允；S2c `&mut *w.v[1]; z1=5` 拒（R23 直接下标保持）；S1 WR2 两字段、S5 元组 payload 拒（R23 保持）；S7 `w2=w` 拒（R18 保持）；S8 `EW::B` 写无关 z1 允；S4 `WRV` 取 w 未使用后 `z1=5` 允（与 Rust 一致：w 未被借用到写点）；S6b `O(w)` 后 o 未使用 `z1=5` 允（Rust 允）。
- **残留 FN（R25 已修）**：**S2b** `let mut w=match...; q=&mut *vec_get(w.v,1); z1=5; *q=7` 在 R24 仍允（rustc E0506）——`vec_get` 临时事实在 NLL 下未保活 w 的根事实；**R25 以 q 代理事实修复（Q1/Q2/Q7 拒；IR-69 候选）**；R24 测试仍不纳入 S2b（保持当轮范围）。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **Aggregate 构造重挂**：R23 的 moved/derived 扫描扩展到 `Rvalue::Aggregate` 聚合目标（`local_is_aggregate`）——把 holder ∈ sources（字段操作数及其 moved 源）的事实改挂到目标 `o`（`ancestors.push(old)`；重算 `holder_base`；`derived.insert(o)`）；`O(w)`/`(w,1)` 后 o 继承 &mut 根事实（S6/S6c/S6d；o 未使用/死后按 NLL 放行 S6b/S6e）。
2. **嵌套 vec_get 动态根**：`vec_get(w.v,i)` 的临时根（`vecget_dyn_origin` 键）且容器为派生聚合、扫描快照为空时，引用事实 root=容器 w + 祖先 [w]；`vec_push(w.v,..)` 经容器根/祖先命中 q（S3b 拒）；`*q` 仍允（自身持有者排除）。
**不改**：R1–R23 既有语义；ref 型 payload（R22）；R23 聚合 payload（保持）；`&mut *w.v[i]` 直接下标（S2c 保持拒）；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R23 | B7-R24 | rustc |
|---|---|---|---|
| S6 `let o=O(w); z1=5; *o.w.r=7` | 允（FN） | **拒**（无法写入 z1） | E0506 |
| S6c `O(w); q=&mut *o.w.r; z1=5; *q=7` | 允（FN） | **拒**（无法写入 z1） | E0506 |
| S6d `let t=(w,1); z1=5; *t.0.r=7` | 允（FN） | **拒**（无法写入 z1） | E0506 |
| S3b `WRV` 取 w；q=vec_get(w.v,0)；push(w.v) while q | 允（FN） | **拒**（无法写入 `w.v`） | E0499 |
| S2b `WRV` 取 w；q=vec_get(w.v,1)；z1=5 while q | 允（FN） | **仍允（残留 FN）** | E0506 |
| S6f 直接 `O(WR(&mut z1)); z1=5; *o.w.r=7` | 拒 | 拒（保持） | E0506 |
| S6b `O(w); z1=5`（o 未使用）；S6e `*o.w.r=7` 后 z1=5；S6g 直接 O 后写 | 允 | **允** | 允 |
| S4 `WRV` 取 w 未使用后 z1=5；S8 `EW::B` 无关 z1 | 允 | **允** | 允 |
| S1 WR2 两字段 / S5 元组 payload / S7 `w2=w` / S2c 直接下标 | 拒 | 拒（保持） | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r24.json`；binary sha `F16E4FB5…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `aggregate_construction_move_mut_alias_rejected`（**4 拒 + 4 允**）：S6/S6c/S6d/S3b 拒；S6b/S6e/S6g/S4 允；残留 S2b 不纳入（诚实边界，R25）。
- `borrow_soundness` 93→**94**；总测试 1825→**1826**（1830/6/1824/1826）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 94/94；`checks ref` 32/`vec_` 38；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5 全过；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 94/checks 406）。
- 探针：`%TEMP%\b7r24-probe`（S1–S9、S2b/S2c/S3b、S6b–S6g、D1–D4）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `18:37:52–18:54:20`（982.7s ≈16.4min；exit 0；1826 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `b21d2a90`；窗内无提交（HEAD 恒定）；B7-R24 只跑 CI。
- CI：**`b5a4e039` CI run `51773760666` = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；**R24 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`；D121–D138 发布冻结）；无发布；P0 不 waiver；L2。
- **IR-63/64/65/66/67 → CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214；task-77 完成）；v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-68 候选（R24 收口；verify/P30 待）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **D206 恢复**（B7 R24–R40；R24–R28 → P30 task-82/83/84）；**D214** P29 落库；**D178** C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R24 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- R24 补**聚合构造搬入**（O/tuple 等）与**嵌套 Vec 字段 vec_get 引用**；ref 型 payload 由 R22；聚合 payload 由 R23；直接下标 `w.v[i]` 由既有 R23/索引映射（S2c 拒）。
- **残留 FN S2b**（vec_get 元素借用 + 写兄弟根）未修；R25 候选。R24 新 FN 待 verify 复核：S6/S6c/S6d/S3b；S6f/S6g 保持；S4/S6b/S6e/S8 与 Rust 一致允许。
- `match` 臂块 `=> { .. }`/`if` 表达式语法不支持；动态 `vec_get` 未知下标对嵌套 WRV 的保守映射仍有限。
- GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop/drop-liveness 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2；**R24 未独立复核**。
