# B7-R3（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-50 候选**）：容器整体替换/借用 与 元素借用互斥（drop 旧缓冲区 → q 悬垂）（2026-12-25 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-50 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-49 候选（B7-R2）与 IR-48 候选（B7-R1）待 Lead/independent 登记与复核**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1/R2/R3 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1804→1805**；`borrow_soundness` 72→**73**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R3 边界探测；R2 `152baa88` 代码；rustc 1.100.1 拒）
```man
struct SV { v: Vec<&mut i64> }
let mut z1 = 3; let mut sb = SV(vec_new()); let mut sv = SV(vec_new())
vec_push(sv.v, &mut z1)
let q: &mut i64 = &mut *sv.v[0]
sv.v = sb.v          // R2 exit 0（FN；drop 旧缓冲区 → q 悬垂/UAF；rustc 拒）
*q = 6
```
- **F1** `sv.v = sb.v`、**F2** `sv.v = vec_new()`、**F3** `sv = SV(vec_new())` while q live → 旧 exit 0（整体替换 drop 旧 Vec 缓冲区 → q 悬垂/UAF）；
- **F5** `let r: &SV = &sv`、**F6** `let r: &Vec<&mut i64> = &sv.v` while q live → 旧 exit 0（共享借用容器与 q 的独占元素借用冲突；rustc 拒）；
- **G1** `sv.v[0] = &mut y`（Vec 元素槽写 sibling）while q on `[1]` → 旧 exit 0（rustc 对 Vec 拒；R2 只覆盖 Vec 变更操作，R28 元素槽写未与 q 冲突）；
- 根因：写/借用 `sv`/`sv.v` 的 probe root=sv 不匹配 q 事实（root=z1、ancestors=[sv]）；R20 祖先冲突只覆盖 probe 路径以 Deref 开头；R2 只覆盖 Vec 变更操作；R28 元素槽写只按旧基/映射处理，不检查同聚合 q。
- **保留（与 rustc 一致/安全）**：G2 `sa.a[1] = &mut y`（数组字段 sibling 写）允（rustc 允）；G3 `s.x = 9`（同结构体标量字段写）允（rustc 允）；G4 R18 `sa.v = sb.v` 无 q 允；H1/H2 q 死后再替换/共享借用允；D7 未使用 q 时 push 允；R18/dyn_storage 兼容。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **写容器/整体替换冲突**（`check_write_place` 未命中时）：仅当 `container_write`（目标无投影=整局部替换；或首投影字段类型为 `Vec`：`sv.v = ..`/`sv.v[0] = ..`）；在 state 中找元素 q 事实（holder 为**引用类型局部**、`root != probe.root`、`ancestors.first() == Some(&probe.root)`）→ `无法写入 `sv.v`：它正被 `&mut z1` 借用`；
2. **借用容器冲突**（创建期）：新事实 root 为**非引用容器**（排除 R27 `*r` 条件重借用）且已有元素 q（holder 引用局部、`ancestors.first()==new.root`）→ `无法借用 `sv`：它正被 `&mut z1` 借用`（覆盖 `&sv`/`&sv.v`/`&mut sv`）；
3. 保留 R2 的 `vec_mut_conflict_diag`（Vec 变更操作）与 R1 祖先链保活。
**不改**：标量字段/数组字段 sibling 写；R18 字段移动；q 死后替换/借用；dyn_storage 复制 `&dyn Op`。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R2 | B7-R3 |
|---|---|---|
| F1 `sv.v = sb.v` / F2 `sv.v = vec_new()` / F3 `sv = SV(..)` while q live | exit 0（FN） | **拒** |
| F5 `&sv` / F6 `&sv.v` while q live | exit 0（FN） | **拒** |
| G1 `sv.v[0] = &mut y` while q on [1] | exit 0（FN） | **拒**（rustc 对 Vec 拒） |
| G2 `sa.a[1] = &mut y` while q on [0] | 允 | **允**（rustc 允） |
| G3 `s.x = 9` while q on s.v[0] | 允 | **允**（rustc 允） |
| H1/H2 q 死后再替换/`&sv` | 允 | **允** |
| G4 R18 `sa.v = sb.v`（无 q） | 允 | **允** |
| D7 未使用 q 时 push | 允 | **允** |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r3.json`；binary sha `659779C5…`） |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） |
| R23–R28/B7-R1/R2 回归 | 通过 | **通过**（borrow 73/73；dyn_storage 3/3；全部套件绿） |

## 4. 测试
- 新增 `container_replace_or_borrow_while_element_borrowed`（**6 拒 + 4 允**）：`sv.v=sb.v`、`sv.v=vec_new()`、`sv=SV(..)`、`&sv`、`&sv.v`、`sv.v[0]=&mut y`(q 在 [1]) → 拒；数组字段 sibling 写、标量字段写、q 死后替换、q 死后 `&sv` → 允。
- `borrow_soundness` 72→**73**；总测试 1804→**1805**（1809 tests / 6 ignored / 1803 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 73/73；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过；`clippy --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1809/6/1803/1805；`-CheckOnly` OK（B2 73、`checks` 406 同步）；`manifest.tests=1805`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `23:28:10–23:40:29`（739.3s ≈12.3min；exit 0；1805 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `c336e1af`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R3 只跑 CI。
- CI：**`a7ff0f21` CI run 51617009626 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-50 候选（B7-R3）、IR-49 候选（B7-R2）与 IR-48 候选（B7-R1）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-49 候选（B7-R2）**、**IR-48 候选（B7-R1）**：待 Lead/independent 登记与复核。
- **IR-47**：CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）；IR-46 CLOSED（P25/D182）；IR-43/44/45 CLOSED（D177/v32）。
- **C+4（D178）**：冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED）；暂不做 C+5；**R23–R28/B7-R1/R2/R3 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2。
- **D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变）；更新安装=先卸载再安装（GAP-35 OPEN）。

## 6. 边界（诚实）
- 覆盖：字段 Vec/结构体整体替换 while q live；`&sv`/`&sv.v` 共享借用 while q live；Vec 元素槽 sibling 写 while q live；保留数组/标量字段写、R18、q 死后、dyn_storage、R27 条件重借用。
- 保守/未覆盖：`&mut sv`/`&mut sv.v` 独占借用创建（创建期规则已覆盖均拒绝）；嵌套 `o.i.v` 整体替换/借用（probe root=o，q ancestors.first=o → 覆盖）；`sv.v` 传入函数按值移动（R18/F4 已由移动/冲突检查拒）；`*sv.v[0]` 写（写 referent，走 R28/R2 语义）；HashMap 整体替换；数组字段整体替换 `sa.a = [..]`（`container_write` 首字段为数组非 Vec → 不触发；数组无堆重分配，安全；rustc 是否拒待核）；动态下标元素借用的容器整体替换（D1 等已覆盖 push；替换/借用走同规则，q 祖先链首项为容器根时覆盖）。
- **GAP-03 仍 OPEN**（FnOnce、自定义迭代器、线程/锁/SMP 等）；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
