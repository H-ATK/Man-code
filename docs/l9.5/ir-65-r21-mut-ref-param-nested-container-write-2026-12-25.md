# B7-R21（**IR-65 OPEN（P0；Lead D201；v41 66/CLOSED 46/OPEN 11；P0 7：IR-01/02/03/63/64/65/66；P2 4；P0 28/21 闭；verify task-78 已核）**）：`&mut` 参数字段/嵌套容器写/替换漏挂元素借用事实（2026-12-25）

> **状态**：实现/测试完成；门/CI（回填 §5）；**IR-63 保持 OPEN（P0；P28 `92502d10`/D198；R19 部分修复；R20 补 YD；v40 64/CLOSED 46/OPEN 9；P0 5：IR-01/02/03/63/64；P2 4；P0 26/21 闭；R19/R20 未独立复核；P29 复核通过 R20；R21–R24 待）**；**IR-64 OPEN（P0；Lead D199；R20 修复；v40；P29 复核通过）**；**IR-65 OPEN（B7-R21 `&mut` 参数字段/嵌套容器写）待 Lead 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**R21 未独立复核**；**D197 恢复**；**D200/P29 更正**已对齐（R20 10 拒+5 允；G5 回归；G7 探针）；GAP-03/GL-11c/GAP-07/25 仍 OPEN；**D178** C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R21 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1822→1823**；`borrow_soundness` 90→**91**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B7-R21 边界探测；R20 `e59bfca9` 代码；rustc 1.100.1 拒）
```man
struct Inner { v: Vec<&mut i64>, x: i64 }
struct Outer { i: Inner }
fn f(o: &mut Outer) i64 {
    let q: &mut i64 = &mut *vec_get(o.i.v, 0usize)
    let mut nv: Vec<&mut i64> = vec_new()
    o.i.v = nv                 // N3 旧：允许（替换 Vec 字段释放旧缓冲 → q 悬垂；rustc E0506）
    *q = 7i64
    return 0
}
```
- **N3** `o.i.v = nv`；**M1** `o.i = Inner(nv, 1)`（替换嵌套结构体字段，drop 内 Vec → q 悬垂）；**M4** `*o = Outer(Inner(nv, 1))`（整体替换参数 referent）；**M3** `o.i.v[0] = &mut y`（元素槽写）→ 旧均 exit 0（FN；rustc E0506/E0499）。
- 根因：`check_write_place` 先 `map_read_place(place)`——place 以 `Deref` 开头时只查 `holder_fact(local)`（holder==`o` 的事实）；经 `&mut Outer` 参数元素重借用的事实 root=参数 `o`、holder=`q`，**无 holder==o** → `map_read_place` 返回 `None` → 早退（Box 根除外），**R3 容器写与通用冲突均不执行**。`check_drop` 同路径（M6 字段 drop 语法不支持，对称）。
- **保持/额外修正**：N2 `&mut *o.i.v[0]` + `o.i.v=nv` 保持拒；M8/M9 直接 q 嵌套替换保持拒；N4 双重元素借用 R20/R21 拒；**N5 `vec_pop` R18/R19 允→R20 拒（回归保持）**；**N6 动态 idx + `o.i.v=nv`、N7 `vec_get(sv.v,0)` + `*sv=SV(nv)` R20 允→R21 拒（verify 额外变体；同修，未入测试）**。
- **允许（不得误报）**：M5 只读 `vec_len(o.i.v)` while q；M7 q 死后 `o.i.v=nv`（NLL）；M10 写无关标量字段 `o.i.x`；M11 q 死后 `o.i=Inner(nv,1)`。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. 新增 `alt_deref_param_probe(f, types, place, kind)`：place 首投影为 `Deref` 且 `place.local` 为 ref 局部 → `Borrow::new(local, segs_after_deref, kind, 0, name)`（即 root=参数、path=去掉首 Deref 的剩余路径）；否则 `None`。
2. `check_write_place`：`map_read_place` 为 `None` 且非 Box 根时，若 `alt_deref_param_probe` 存在**且与活跃事实冲突** → 以它为 probe 继续既有通用冲突 + R3 容器写；否则保持 early-return `None`。
3. `check_drop`：`make_probe` 无冲突时回退 `alt_deref_param_probe`（对称完备；`drop` 只支持直接局部，M6 语法不支持）。
**效果**：N3→`无法写入 o.*.i.v`；M1→`无法写入 o.*.i`；M4→`无法写入 o.*`；M3→`无法写入 o.*.i.v.ptr.*[…]`；M5/M7/M10/M11 保持允；N2/M8/M9 保持拒；N4/N5 R20 已拒（保持）；N6/N7 R20 允→R21 拒（verify 额外变体，同修未入测试）；F/G/H（R20）与 XA/YA（R18/R19）不回归。
**不改**：R1–R20 既有语义；非 Deref-ref-root 地点（保持原 early-return）；读路径（`map_read_place` 读仍按原逻辑，M5 允）；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R20 | B7-R21 | rustc |
|---|---|---|---|
| N3 `o.i.v=nv`（`&mut Outer` 参数 + `q=&mut *vec_get(o.i.v,0)`） | 允 | **拒**（无法写入 `o.*.i.v`） | E0506 |
| M1 `o.i=Inner(nv,1)` | 允 | **拒**（无法写入 `o.*.i`） | E0506 |
| M4 `*o=Outer(Inner(nv,1))` | 允 | **拒**（无法写入 `o.*`） | E0506 |
| M3 `o.i.v[0]=&mut y` | 允 | **拒**（无法写入 `o.*.i.v.ptr.*[…]`） | E0499 |
| M5 只读 `vec_len(o.i.v)` while q | 允 | **允** | **E0502**（Man 允读元数据；与 Rust 差异；安全方向） |
| M7 q 死后 `o.i.v=nv`（NLL） | 允 | **允** | 允（需 q 未用；verify 口径） |
| M10 写无关标量 `o.i.x` | 允 | **允** | 允 |
| M11 q 死后 `o.i=Inner(nv,1)` | 允 | **允** | 允 |
| M2 `&o.i.v` while q | 拒 | 拒（保持） | E0502 |
| N2/M8/M9 直接元素 q + 嵌套替换 | 拒 | 拒（保持） | E0506 |
| N4 双重元素借用 | 拒 | 拒（保持） | E0499 |
| N5 `vec_pop` | R18/R19 允；R20 拒 | 拒（回归保持） | E0499 |
| N6 动态 idx + `o.i.v=nv` / N7 `vec_get(sv.v,0)`+`*sv=SV` | **允** | **拒（R21 额外修；未入测试）** | E0506 |
| R20 F/G/H（IR-64 参数容器） | 拒/允 | 保持 | — |
| R18/R19 XA/XB/XAshared/XN/YA/YB/YC/YD | 拒 | 保持 | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r21.json`；binary sha `84897226…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `mut_ref_param_field_container_write_rejected`（**4 拒 + 4 允**）：N3/M1/M4/M3 → 拒；M5/M7/M10/M11 → 允。
- `borrow_soundness` 90→**91**；总测试 1822→**1823**（1827 tests/6 ignored/1821 cargo-passed/+2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 91/91；`checks ref` 32/`vec_` 38；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5 全过；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 91/checks 406）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `12:39:16–12:54:23`（902.3s ≈15.0min；exit 0；1823 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `e32333ac`（Lead docs sync/task-80）；窗内无提交（HEAD 恒定）；B7-R21 只跑 CI。
- CI：**`52274c2c` CI run 51727863991 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；R21 CI/回填完成；无发布；P0 不 waiver；L2。
- **IR-63 保持 OPEN（P0；P28 `92502d10`/D198；R19 部分修复；R20 补 YD；v40 64/CLOSED 46/OPEN 9；P0 5：IR-01/02/03/63/64；P2 4；P0 26/21 闭；R19/R20 未独立复核；R21–R24 待）**；**IR-64 OPEN（P0；Lead D199；R20 修复；P29 复核通过；G5 回归；G7 探针）**；**IR-65 OPEN待 Lead 登记与独立复核**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **D197** 恢复；**D200/P29** 更正已对齐；**D178** C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R21 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- R21 只修「经 `&mut` 参数（ref 局部）字段/嵌套容器写/替换」的早退；非 Deref-ref-root 地点保持既行为；读路径不变（M5 允）。
- M3 报错地点为 `o.*.i.v.ptr.*[…]`（槽写探针经去首 Deref + 剩余路径）；属保守/精确路径表达，行为为拒。
- M6 字段 `drop` 语法不支持（"实参必须是直接局部变量"），非本轮范围；`check_drop` 回退为对称完备。
- 动态元素基快照/嵌套参数容器元素基未知（参数）——经代理事实 root=参数 覆盖；`o.i.x` 无关标量写允。
- GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2；**R21 未独立复核**。
