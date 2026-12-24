# B7-R11（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-55 候选**；IR-54 读侧）：`*vec_get(v, idx)` 临时读与元素借用互斥（2026-12-25 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-55 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与复核**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R11 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1812→1813**；`borrow_soundness` 80→**81**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R11 边界探测；R10 `83930562` 代码；rustc 1.100.1 拒 IndexMut/别名读）
```man
let q = &mut *sv.v[0]
let t: i64 = *vec_get(sv.v, 0)   // ID 旧：允许——vec_get 临时 &mut 与 q 别名读 z1（*sv.v[0] 同元素读 HF 旧已拒 → 不一致）
let t2: i64 = *vec_get(sv.v, idx) // ID4 旧：允许——动态下标读 while 容器有 q（下标未知，可能命中被借元素）
```
- **ID** `let t = *vec_get(sv.v, 0)` while q on [0] → 旧 exit 0（FN；经 `vec_get` 复制的 `&mut` 临时与 q 别名读）；
- **ID4** 动态下标（条件赋值 `idx`）`*vec_get(sv.v, idx)` while q on [0] → 旧 exit 0（FN 候选；保守）；
- 根因：`vec_get` 临时无 provenance，读 `tmp.*` 不查容器 q；动态下标无法确定元素。
- **保留（R1/EA/FC 语义）**：兄弟元素**常量**读（q on [0] 读 [1]、q on [1] 读 [0]）、q 死后读、其它容器读、`*sv.v[1]` 兄弟读。

## 2. 修（`crates/l-borrow/src/check.rs`，+?）
1. **扫描期** `scan_vecget_root[(bi,si)] = (容器根, 元素基 root)`：`Rvalue::VecGet { vec, index }` 且 `vec` 全 Field 投影、下标可解析为常量（`Operand::Constant`/`const_local_value`）→ 按 `field_base[(vec.local, [vec fields..., #i])]` 解析元素基；
2. **运行期** `vecget_container: HashMap<temp, 容器根>` / `vecget_elem: HashMap<temp, 元素基 root>`（`vec_get` 临时）；
3. **读检查**：`Rvalue::Use(src)` 且 `src` 为临时 `vec_get` 的 Deref（`tmp.*`）——
   - 同元素 q（`fd.root == 元素基`）→ 拒「不能经 `vec_get` 临时读被借用的同一元素（…）：它正被 … 借用」；
   - 动态下标（无元素基解析）且容器有任意 q → 拒「不能经 `vec_get` 动态下标临时读（下标未知）…」；
   - 兄弟常量（root 不同）→ 允。
**不改**：R1–R10 语义；写路径（R10）；兄弟读；`*sv.v[1]`；`*q`。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R10 | B7-R11 | rustc |
|---|---|---|---|
| ID `*vec_get(sv.v,0)` 读 while q on [0] | 允 | **拒**（同一元素） | 拒（IndexMut/别名读） |
| ID4 动态下标 `*vec_get(sv.v, idx)` while q 活 | 允 | **拒**（动态下标） | 拒 |
| ID2 `*vec_get(sv.v,1)` 读 while q on [0] | 允 | **允**（兄弟常量） | —（保守差异；R1 兄弟读语义） |
| ID7 `*vec_get(sv.v,0)` 读 while q on [1] | 允 | **允**（兄弟常量） | — |
| ID5 q 死后同元素读 | 允 | **允** | 允 |
| ID6 其它容器读 | 允 | **允** | 允 |
| HE/HC/FB/IC（R10 写） | 拒 | 拒（R10） | 拒 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r11.json`；binary sha `1611BD99…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R28/B7-R1..R10 回归 | 通过 | **通过**（borrow 81/81；16 套件全绿） | — |

## 4. 测试
- 新增 `vec_get_read_element_borrow_conflict`（**2 拒 + 4 允**）：ID（`被借用的同一元素`）、ID4（`动态下标临时读`）→ 拒；兄弟常量读（两方向）、q 死后读、其它容器读 → 允。
- `borrow_soundness` 80→**81**；总测试 1812→**1813**（1817 tests / 6 ignored / 1811 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 81/81；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5、`checks vec_` 38 全过；`clippy --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1817/6/1811/1813；`-CheckOnly` OK（B2 81、`checks` 406 同步）；`manifest.tests=1813`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `04:13:43–04:26:07`（744.4s ≈12.4min；exit 0；1813 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `3dcccc78`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R11 只跑 CI。
- CI：**`692dcd02` CI run 51661399329 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R11 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 保守：动态下标读 while 容器有 q 一律拒（即使实际为兄弟元素；下标未知；rustc IndexMut 亦拒）；兄弟常量读允（Man R1 语义；rustc IndexMut 拒——安全保守差异）。
- 未覆盖：`g(*vec_get(sv.v,0))` 直接作实参读（非 `let t=*vec_get` 形式）未走读检查——探针/记录待后续；`*vec_get` 临时写（R10 已按容器 q 拒）；HashMap/Box 元素引用（无 API/Box<&mut> 不支持）；`&&mut` 嵌套语法不支持。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
