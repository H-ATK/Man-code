# B7-R20（**IR-64 OPEN（P0；Lead D199；v40 64/CLOSED 46/OPEN 9；P0 5；真新 FN=F1/F3/F4/G4/G6/G7/G8；G5 回归）**；+ **D198 必做 YD 残留修复（IR-63）**）：`&mut` 容器参数上元素借用漏挂容器事实 + `vec_get` 常量下标兄弟根写漏报（2026-12-25）

> **状态**：实现/测试完成；门/CI（回填 §5）；**IR-63 保持 OPEN（P0；P28 `92502d10`/D198：R19 部分修复；YD 残留 FN；不给 v40；v39 63/CLOSED 46/OPEN 8；P0 4：IR-01/02/03/63；P2 4；P0 25/21 闭）**；**IR-64 OPEN（P0；Lead D199；v40 64/CLOSED 46/OPEN 9；P0 5：IR-01/02/03/63/64；P2 4；P0 26/21 闭；P29 复核通过：G5 回归非新 FN、真新 FN 7 类、G7 探针；R20 未独立复核/backfill 完成；R21–R24 待；P29 未 commit）**；**R20 已补 YD**（D198 必做；常量/动态/非直线块；与 R1 K4/Rust E0506/YC 对齐；YD 旧“安全顺序写”不成立 → 本文件更正）；P28/verify 已记录 R19（YB 拒/YD 更正）；P29 R20–R24 待派；GAP-03/GL-11c/GAP-07/25 仍 OPEN；**D178**：C+4 冻结留档/暂不做 C+5；R23–R28/B7-R1..R20 不进 C+4；**D179/D180**；**D197 恢复**；**R19 部分修复（不关闭）；R20 未独立复核**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1821→1822**；`borrow_soundness` 89→**90**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B7-R20 边界探测；R19 `aa2cdc55` 代码；rustc 1.100.1 拒）
### 1.1 IR-64（真新 FN = F1/F3/F4/G4/G6/G7/G8；G5 为回归测试——R19 已拒，非新 FN）：`&mut` 容器参数上的元素借用未挂容器事实
```man
fn f(v: &mut Vec<&mut i64>) i64 {          // 参数容器（无 field_base 元素映射）
    let q: &mut i64 = &mut *vec_get(v, 0usize)
    let nv: Vec<&mut i64> = vec_new()
    *v = nv                                 // F1 旧：允许（替换释放旧缓冲 → q 悬垂；rustc E0506）
    *q = 7i64
    return 0
}
fn f(sv: &mut SV) i64 {                      // F3 旧：允许（vec_push 重分配 → q 悬垂；rustc E0499）
    let mut y: i64 = 5i64
    let q: &mut i64 = &mut *sv.v[0]
    vec_push(sv.v, &mut y)
    *q = 7i64
    return 0
}
```
- **真新 FN（7）**：F1 `*v=nv`（`&mut Vec` 替换）；F3 `&mut SV` 内 `vec_push(sv.v,..)`；F4 `&mut Vec` 内 `vec_push(*v,..)`；G8 `vec_set(*v,0,..)`；G4 共享 `&*vec_get(v,0)` + `*v=nv`；G6 `vec_get(sv.v,idx)` 动态下标 + push；G7 `&mut *sv.v[idx]` + push → 旧均 exit 0（FN；rustc 拒）。**G5 `*sv=SV(nv)`：R19 已拒（回归保持；非新 FN；P29/D200 更正）**。
- 根因：① 扫描期 VecGet 只处理字段投影地点（`[Field...]`），`vec_get(v,i)`/`vec_get(sv.v,i)` 的参数地点 `[Deref]/[Deref,Field]` 被跳过；`vecget_dyn_origin` 快照为空且要求非空 → 不建事实；② `&mut *sv.v[0]` 经 `&mut SV` 参数重借用时事实 root=参数、祖先 [参数]，R2/R3 旧要求 `root != 容器` → 漏。
### 1.2 YD 残留（IR-63；D198/P28 必做；R19 旧允为 FN）
- `idx` 条件恒 0（非直线块）/ 常量 0（直线/非直线）→ `let q=&mut *vec_get(sv.v, idx)` 后写兄弟根 `z2=6`：R18/R19 允；**rustc E0506；R1 K4（直接 `&mut *sv.v[0]` 写 z2）R18/R19 均拒；R19 YC（idx=1）拒** → YD 不一致 FN（R19 报告“安全顺序写”不成立，P28 `92502d10`/D198 更正）。
- 根因：R18 常量下标只挂被索引元素 z1（无兄弟元素）；R19 动态路径在 `idx` 可常量解析（恒 0）时仍走 const 精确路径。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **扫描期 VecGet 支持 `&mut` 容器参数**：`deref_param_fields` = 投影 `[Deref]`/`[Deref, Field...]` 且 `vec.local` 类型为 `&mut ...` → 记 `vecget_dyn_origin = (容器根, 前缀, 空快照)`。
2. **YD：`vec_get` 重借用统一走动态多基**：扫描期**所有** `vec_get`（含常量下标）都记动态 origin + 扫描期元素基快照（`field_base` ∪ `vec_candidates`）；事实构建先走 R14 动态多基（代理 root=容器 + 逐元素基，**含兄弟元素**）；R18 常量精确路径保留为回退 → 写兄弟根 z2 拒（与 K4 一致）。
3. **参数容器事实**：动态 origin 的容器为 ref 局部（`&mut SV`/`&mut Vec`）时即使空快照也启用动态多基；R14 代理事实对「非多候选 + ref 容器」祖先取 holders（不放容器，避免“中间引用”误报 L3645）；`&mut *sv.v[0]` 直达元素事实 root=参数、祖先 [参数]。
4. **R2/R3 识别参数容器**：`vec_mut_conflict_diag` 与 `check_write_place` 容器写在既有「祖先首=容器」外，放行「容器为 ref 局部 && 事实 root=容器 && `ancestors.first()==holder`」——排除 `let rr=&mut r` 纯重借用链事实（H1 不误报）；R14 去容器祖先仅 `!has_multi_ref`（R27 多候选引用局部保持原链，H3 不误报）。
**不改**：R1–R19 既有语义（除 YD 更正）；R18 常量下标既有测试；R27 多候选引用；R-12；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R19 | B7-R20 | rustc |
|---|---|---|---|
| F1 `&mut Vec` 参数 `vec_get` q + `*v=nv` | 允 | **拒**（无法析构 `v.*`） | E0506 |
| F3 `&mut SV` 参数 `&mut *sv.v[0]` q + `vec_push(sv.v,..)` | 允 | **拒**（无法写入 `sv.*.v`） | E0499 |
| F4 `&mut Vec` 参数 `vec_get` q + `vec_push(*v,..)` | 允 | **拒**（无法写入 `v.*`） | E0499 |
| G8 `vec_set(*v,0,..)` while q live | 允 | **拒**（无法写入 `v.*`） | E0499 |
| G4 共享 `&*vec_get(v,0)` + `*v=nv` | 允 | **拒**（无法析构 `v.*`） | E0506 |
| G5 `*sv=SV(nv)` while q live | 拒 | 拒（保持） | E0506 |
| G6/G7 动态下标（`vec_get(sv.v,idx)`/`&mut *sv.v[idx]`）+ push | 允 | **拒**（无法写入 `sv.*.v`） | E0499/E0506 |
| **YD** idx 条件恒 0 / 常量 0（直线/非直线）+ 写 z2 | 允（FN） | **拒**（无法写入 `z2`） | **E0506** |
| YD K4 直接 `&mut *sv.v[0]` + 写 z2 | 拒 | 拒（保持） | E0506 |
| YL/XL `vec_get` q 正常读写 `*q` | 允 | **允** | 允 |
| G1 参数容器 q 正常读写 | 允 | **允** | 允 |
| G2 变更其它 Vec（`*w`） | 允 | **允** | 允 |
| G3 q 死后 push（NLL） | 允 | **允** | 允 |
| H1 `rr=&mut r` 重借用链 / H2 `vec_push(r,..)` | 允 | **允** | 允 |
| H3 条件引用 `r` + `*q` 只写 / H4 `&mut Box<Vec>` | 允 | **允** | 允 |
| XA/XB/XAshared/XN（R18 常量）/YA/YB/YC（R19 动态） | 拒 | 拒（保持） | 拒 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r20.json`；binary sha `C01D2380…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `mut_ref_param_container_element_borrow_rejected`（**10 拒 + 5 允**；P29/D200 更正：此前写 9+5 有误）：F1/F3/F4/G8/G4/G5/G6 + YD×3 → 拒（G5 回归；G7 另探针拒）；G1/G2/G3/H1/H3 → 允。
- `borrow_soundness` 89→**90**；总测试 1821→**1822**（1826/6/1820/1822）；`checks` 406；bins 129；诊断码 102。
- 回归：`borrow_soundness` 90/90；`checks ref` 32/`vec_` 38；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5 全过；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 90/checks 406）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `11:59:31–12:16:03`（991.7s ≈16.5min；exit 0；1822 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `973ad6cb`（Lead docs sync/task-76）；窗内无提交（HEAD 恒定）；B7-R20 只跑 CI。
- CI：**`e59bfca9` CI run 51723172241 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；R20 CI/回填完成；无发布；P0 不 waiver；L2。
- **IR-63 保持 OPEN（P0；P28 `92502d10`/D198：R19 部分修复；R20 已补 YD；v40 64/CLOSED 46/OPEN 9；P0 5；P0 26/21 闭；R19/R20 未独立复核；P29/verify 待）**；**IR-64 OPEN（P0；Lead D199；v40 64/CLOSED 46/OPEN 9；P0 5：IR-01/02/03/63/64；P2 4；P0 26/21 闭；P29 复核通过/G5 回归/G7 探针；R20 未独立复核；R21–R24 待；P29 未 commit）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **D197**：暂停令解除；B7 R20–R40 恢复；**D199**：IR-64 OPEN/v40；**D200**：P29 更正（10+5；G5 回归；G7 探针）；P29 未 commit；R20 CI/backfill 完成；R21–R24 待；**D178** C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R20 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **R19 报告更正**：YD“安全顺序写/允许”不成立 → 已按 D198/P28 更正；R20 起 YD 三形态拒；`*q` 读写仍允（XL/G1）。**R20 报告更正（D200）**：测试 10 拒+5 允（非 9+5）；G5 为回归（R19 已拒；非新 FN）；IR-64 真新 FN=F1/F3/F4/G4/G6/G7/G8；G7 探针拒（未落测试文件）；P29 未 commit；R21–R24 待。
- YD 修复统一走动态多基：常量下标 q 也挂兄弟元素 → 兄弟根写拒（与 R1 K4/Rust/YC 一致）；`vec_len(sv.v)` while q 允（只读）；`*q=..; *q` 允。
- 参数容器 q 可正常读写/其它 Vec 变更/q 死后 push（NLL）允；`rr`/`&mut Box` 重借用链允；YC 保守拒；动态元素基快照为扫描期。
- GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2；**R20 未独立复核**。
