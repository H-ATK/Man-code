# B7-R10（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-54 候选**；与 IR-52/53 同族）：经元素引用/`vec_get` 临时写 Vec 元素 while 容器有活跃元素借用（2026-12-25 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-54 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与复核**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R10 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1811→1812**；`borrow_soundness` 79→**80**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R10 边界探测；R9 `1ead6f05` 代码；rustc 1.100.1 拒 IndexMut/借写）
```man
let q = &mut *sv.v[0]
*vec_get(sv.v, 0) = 6    // HE 旧：允许——vec_get 返回 &mut 临时与 q 别名，写 z1（rustc IndexMut 拒）
*sv.v[1] = 6             // IC 旧：允许——经元素引用写兄弟元素（q on [0]；R1「兄弟根写拒」的经元素引用变体）
```
- **HE** `*vec_get(sv.v,0)=6` while q on [0]；**HC** `*vec_get(sv.v,1)=6` while q on [0] → 旧 exit 0；
- **FB** `*sv.v[0]=6` while q on [1]；**IC** `*sv.v[1]=6` while q on [0] → 旧 exit 0（R1 已拒 `z1=5` 兄弟**根**写，但经元素引用写旧允）；
- **FA** `*sv.v[0]=6` while q on [0] 旧已拒（move 检查/既有），保持；
- 根因：① `vec_get` 临时 `&mut` 无 provenance，写 `tmp.*` 不查容器 q；② 经元素引用写 `sv.v[...].*` 的 `map_read_place` 排除自身槽事实、不查容器其他元素 q 事实。
- **保留（与 rustc 一致）**：数组 sibling 元素写 `*sa.a[0]=6` while q on `sa.a[1]` → 允（rustc 数组 disjoint 允）；q 死后写；兄弟读 `*sv.v[1]`（R1 语义）；无 q 时 `*vec_get` 写；`*vec_get` 读（ID 仍允，记录边界）。

## 2. 修（`crates/l-borrow/src/check.rs`，+114/-?）
1. **`vec_elem_temps: HashMap<temp, container_root>`**（运行期）：赋值目标为临时 `&mut` 且 RHS 为 `Rvalue::VecGet`（容器根=vec.local）或 `Rvalue::Use(投影)` 且首个 Index 前有 Vec 字段（`sv.v[...]`/`o.i.v[...]`/`t.0[...]`；数组字段 `sa.a[...]` 不记）→ 记容器根；随后经该临时写（`tmp.* = ..`，场所含 Deref）时，若容器有活跃 q（holder 引用局部、root≠容器根、`ancestors.first()==容器根`）→ 拒「不能通过元素临时 `&mut` 写元素（…）：容器正被 … 借用；改用 `&mut *v[i]` 重借用（受借用检查）」（HE/HC）；
2. **`check_write_place` 经元素引用写 fallback**：写场所含 `Deref` 且首个 Index 前有 Vec 字段 → 容器有活跃 q → 冲突（`无法写入 `sv.v.ptr.*[…].*`：它正被 `&mut z2` 借用`；FB/IC）；
3. 数组字段不记（`sa.a[...]`）→ 保持允许；q 死后 q 事实不在 state → 允许；读路径不变。
**不改**：R1–R9 语义；数组元素 disjoint；读路径；`*vec_get` 读；`*q` 写。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R9 | B7-R10 | rustc |
|---|---|---|---|
| HE `*vec_get(sv.v,0)=6` while q on [0] | 允 | **拒**（临时写） | 拒（IndexMut） |
| HC `*vec_get(sv.v,1)=6` while q on [0] | 允 | **拒**（临时写） | 拒 |
| FB `*sv.v[0]=6` while q on [1] | 允 | **拒**（`无法写入`） | 拒 |
| IC `*sv.v[1]=6` while q on [0] | 允 | **拒**（`无法写入`） | 拒 |
| FA `*sv.v[0]=6` while q on [0] | 拒 | 拒 | 拒 |
| GB `*sa.a[0]=6` while q on `sa.a[1]`（数组 sibling） | 允 | **允** | 允 |
| `*sv.v[0]=6` / `*vec_get(sv.v,0)=6` q 死后 | 允 | **允** | 允 |
| 兄弟读 `*sv.v[1]` while q on [0]（EA） | 允 | **允** | —（Man 兄弟读语义） |
| `*vec_get(sv.v,0)=6` 无 q（HD） | 允 | **允** | — |
| ID `*vec_get(sv.v,0)` 同元素读 while q | 允 | 允（边界；记录） | 拒 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r10b.json`；binary sha `44FF1149…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R28/B7-R1..R9 回归 | 通过 | **通过**（borrow 80/80；closure 7/7；dyn_storage 3/3；16 套件全绿） | — |

## 4. 测试
- 新增 `vec_elem_write_through_ref_while_borrowed`（**5 拒 + 5 允**）：HE/HC（`不能通过元素临时`）、FB/IC/FA（`无法写入`）→ 拒；数组 sibling 写、q 死后经元素/`vec_get` 写、兄弟读、无 q 时 `vec_get` 写 → 允。
- `borrow_soundness` 79→**80**；总测试 1811→**1812**（1816 tests / 6 ignored / 1810 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 80/80；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5、`checks vec_` 38 全过（完整捕获批跑全绿；此前 `init_flow` 偶发 101 系 PowerShell 管道提前关闭截断输出，非测试失败）；`clippy --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1816/6/1810/1812；`-CheckOnly` OK（B2 80、`checks` 406 同步）；`manifest.tests=1812`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `03:39:33–03:51:40`（726.6s ≈12.1min；exit 0；1812 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `e6c67a7e`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R10 只跑 CI。
- CI：**`83930562` CI run 51656394224 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R10 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 未改：~~ID `*vec_get(sv.v,0)` 同元素**读** while q 仍允~~（已由 **B7-R11** 修复：同元素常量读/动态下标读拒；见 `ir-55-r11-vec-get-read-conflict-2026-12-25.md`）；`*vec_get(v,i)` 无 q 写允（顺序安全）；数组 sibling 元素写允（rustc 允）。
- 保守：FB/IC（Vec sibling 元素写 while q）现拒（rustc 亦拒）；`*sv.v[0]=6` q 死后允（rustc 亦允）。
- 未覆盖：HashMap/Box 元素引用（无此类 API/Box<&mut> 不支持）；`&&mut` 嵌套语法不支持；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop）。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
