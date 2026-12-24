# B7-R4（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-51 候选**；与 IR-50/49/48 同属聚合/元素借用生命周期族）：嵌套容器/聚合整体替换 与 元素借用互斥（drop 内层 Vec 缓冲区 → q 悬垂）（2026-12-25 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-51 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-50/IR-49/IR-48 候选待 Lead/independent 登记与复核**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1/R2/R3/R4 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1805→1806**；`borrow_soundness` 73→**74**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R4 边界探测；R3 `a7ff0f21` 代码；rustc 1.100.1 拒）
```man
struct Inner { v: Vec<&mut i64>, x: i64 }
struct Outer { i: Inner }
let mut o = Outer(Inner(vec_new(), 0)); vec_push(o.i.v, &mut z1)
let q = &mut *o.i.v[0]
o.i.v = sb.v        // R3 exit 0（FN；drop 内层 Vec 缓冲区 → q 悬垂/UAF；rustc 拒）
*q = 6
```
- **K1** `o.i.v = sb.v`、**K11** `o.i.v = vec_new()`、**K9** `o.i = Inner(..)`（drop 内层 Vec）、**K13** `o = Outer(..)`（drop 外层）、**K12** `o.i.v[0] = &mut y`（嵌套 Vec sibling 写 while q on [1]）→ 旧 exit 0（K13 已被 R3 覆盖；K1/K9/K11/K12 漏）。
- 根因：R3 `container_write` 只认「空 place 或**首字段**为 Vec」——`o.i.v` 首字段 `i` 是 Inner（非 Vec）、`o.i` 目标类型含 Vec 但非首字段 Vec、`o.i.v[0]` Index 前 Vec 字段在第二位 → 均漏。
- **保留（与 rustc 一致/安全）**：K10 `o.i.x = 9`（嵌套标量字段）允；K15 `w.r = &mut y`（引用字段替换；rustc 允）允；K16 `w.b = &mut y`（多字段另一字段；rustc 允）允；q 死后替换允。
- **已知保守差异（非本轮引入）**：K14 `sa.a = [&mut y, &mut w]`（数组字段整体替换 while q）Man 旧拒、rustc 允（R19 聚合字段替换路径的既有 FP；记录待后续）。

## 2. 修（`crates/l-borrow/src/check.rs`）
- 新增 `ty_contains_vec(types, ty, depth)`：递归判断类型是否含 `Vec`（Vec/Box/Array/Tuple/Struct 字段）。
- `container_write` 扩为：`place.projections.is_empty()`（整局部替换）**|| 目标类型递归含 Vec**（`o.i.v=..`、`o.i=Inner(..)`、`o=Outer(..)`、`o.i.v=vec_new()`）**|| Index 前字段含 Vec**（`sv.v[0]=..`、`o.i.v[0]=..`）；
- 其余沿用 R3 的 q 事实识别（holder 引用局部、root≠probe.root、`ancestors.first()==probe.root`）与错误文案；
- 标量字段（`o.i.x`/`s.x`）、数组字段（`sa.a[..]`）不含 Vec → 不触发（保持与 rustc 一致）。
**不改**：R3 顶层容器替换/借用；R2 Vec 变更操作；R1 祖先链保活；R18/R19 字段移动。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R3 | B7-R4 |
|---|---|---|
| K1 `o.i.v=sb.v` / K11 `o.i.v=vec_new()` / K9 `o.i=Inner(..)` / K13 `o=Outer(..)` | K1/K11/K9 exit 0（FN） | **拒** |
| K12 `o.i.v[0]=&mut y` while q on [1] | exit 0（FN） | **拒**（rustc 对 Vec 拒） |
| K10 `o.i.x=9`（嵌套标量） | 允 | **允**（rustc 允） |
| K15 `w.r=&mut y` / K16 `w.b=&mut y` | 允 | **允**（rustc 允） |
| q 死后嵌套替换 | 允 | **允** |
| K14 `sa.a=[&mut y,&mut w]`（数组字段整体替换） | 拒 | 拒（旧有保守差异；rustc 允；记录） |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r4.json`；binary sha `0AB8F823…`） |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） |
| R23–R28/B7-R1/R2/R3 回归 | 通过 | **通过**（borrow 74/74；dyn_storage 3/3；全部套件绿） |

## 4. 测试
- 新增 `nested_container_replace_while_element_borrowed`（**5 拒 + 4 允**）：`o.i.v=sb.v`、`o.i.v=vec_new()`、`o.i=Inner(..)`、`o=Outer(..)`、`o.i.v[0]=&mut y`(q 在 [1]) → 拒；`o.i.x=9`、`w.r=&mut y`、`w.b=&mut y`、q 死后嵌套替换 → 允。
- `borrow_soundness` 73→**74**；总测试 1805→**1806**（1810 tests / 6 ignored / 1804 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 74/74；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过；`clippy --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1810/6/1804/1806；`-CheckOnly` OK（B2 74、`checks` 406 同步）；`manifest.tests=1806`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `23:58:27–00:11:19`（771.9s ≈12.9min；exit 0；1806 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `66956c63`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R4 只跑 CI。
- CI：**`26df52ec` CI run 51622112966 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-51 候选（B7-R4）、IR-50 候选（B7-R3）、IR-49 候选（B7-R2）与 IR-48 候选（B7-R1）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-50（B7-R3）/IR-49（B7-R2）/IR-48（B7-R1）候选**：待 Lead/independent 登记与复核。
- **IR-47**：CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）；IR-46 CLOSED（P25/D182）；IR-43/44/45 CLOSED（D177/v32）。
- **C+4（D178）**：冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED）；暂不做 C+5；**R23–R28/B7-R1/R2/R3/R4 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2。
- **D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变）；更新安装=先卸载再安装（GAP-35 OPEN）。

## 6. 边界（诚实）
- 覆盖：任一层嵌套的结构体/Vec 字段整体替换与 Vec 元素 sibling 写（Index 前 Vec 或目标类型含 Vec）；保留标量/数组字段、引用字段替换、多字段另一字段、q 死后、R18/R19。
- 保守/未覆盖：数组字段整体替换 `sa.a=[..]`（旧有 FP；rustc 允）；枚举载荷整体替换含 Vec（`e = E::A(vec_new())` 目标类型 Enum 不在 `ty_contains_vec` —— place 为空时仍触发！因 `place.projections.is_empty()`；写 `e.v`? 枚举字段无直接投影；OK）；HashMap 整体替换；Box 内含 Vec 整体替换（`b = box_new(...)` place 空 → 触发；`*b = ..` place [Deref] 目标类型含 Vec → 触发）；外部调用逃逸。
- **GAP-03 仍 OPEN**（FnOnce、自定义迭代器、线程/锁/SMP 等）；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
