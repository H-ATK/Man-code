# B7-R8（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-53 候选**；与 IR-52 同族）：`&mut` 按值赋给字段/元素 未建立移动/重借用跟踪（重复独占别名）（2026-12-25 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-53 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-52 候选（B7-R7）与 IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与复核**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R8 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1809→1810**；`borrow_soundness` 77→**78**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R8 边界探测；R7 `663c0efa` 代码；rustc 1.100.1 对 HB/HA/IA 视为移动/重借用并跟踪）
```man
let q: &mut i64 = &mut *sv.v[0]
let mut w = WR(&mut y)
w.r = q            // 旧：允许——既未移动 q，也未建重借用事实（rustc 重借用/移动并跟踪）
*w.r = 6; *q = 7   // 两个 &mut 别名同时活（KD：*q 先写、w 仍活）
```
- **HB** `w.r = q; *w.r=6; *q=7` → 旧 exit 0；
- **KD** `w.r = q; *q=7; *w.r=6` → 旧 exit 0（w 仍活时写 `*q`；rustc 拒 E0506 类）；
- **HA** `w.r = sv.v[0]; *w.r=6; z1=7` → 旧 exit 0（元素 &mut 复制进字段；`z1` 写与 w 活重叠）；
- **IA** `sv.v[0] = q; *sv.v[0]=6; *q=7` → 旧 exit 0（元素槽赋 &mut 局部；q 未失效）。
- 根因：Man 只跟踪显式重借用 `w.r = &mut *q`（KA 已拒：`*q=7; *w.r=6`；JC 允：`*w.r=6; *q=7`，rustc 亦允）；对 `Rvalue::Use(&mut)` 赋给**字段/元素**（源为局部 q 或投影元素/字段）既未按移动处理（q 仍可用），也未建借用事实（w 活时不冲突）→ 重复独占别名。
- **允许（保持）**：显式重借用 `w.r = &mut *q`（KA 拒/JC 允）、`w.r = &mut y`、局部重借用 `let r = &mut *q`（JA 允）、`&mut` 局部直接复制仍由既有规则拒（P6）。

## 2. 修（`crates/l-borrow/src/check.rs`，R7 辅助函数扩展）
- `check_mut_ref_copy_out` 目标由「具名 `&mut` 局部」扩为**任意 `&mut` 场所**（`place_ty_of` 为 `&mut T`）：
  - 字段/元素目标（`!place.projections.is_empty()`）+ `Rvalue::Use(src)`（源类型 `&mut`、源非编译期临时 `name != "tmp"`）→ `不能把 &mut 引用（…）按值赋给字段/元素（…）：不会建立移动/重借用跟踪，会得到两个独占别名`；
  - 字段/元素目标 + `Rvalue::VecGet` → `不能把 Vec<&mut T> 的元素复制进字段/元素（…）`；
  - 编译期临时源（`w.r = &mut y` / `w.r = &mut *q` 落 temp）保持允许（既有重借用/字段借用规则已跟踪：KA 拒/JC 允/K4 允）；
  - 局部目标规则同 R7（`let r = q`/`r = q` 仍由既有「&mut 不能直接复制」处理）；闭包 env 排除保持。
**不改**：R1–R7 语义；显式重借用；`&mut` 局部传递；共享引用；闭包 env。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R7 | B7-R8 | rustc |
|---|---|---|---|
| HB `w.r = q; *w.r=6; *q=7` | 允 | **拒**（按值赋给字段/元素） | 允（重借用；w 先死） |
| KD `w.r = q; *q=7; *w.r=6` | 允 | **拒** | 拒（E0506 类） |
| HA `w.r = sv.v[0]; *w.r=6; z1=7` | 允 | **拒** | 允（重借用；w 先死） |
| IA `sv.v[0] = q; *sv.v[0]=6; *q=7` | 允 | **拒** | 允（重借用；槽先死） |
| KA `w.r=&mut *q; *q=7; *w.r=6` | 拒 | 拒（既有） | 拒（E0506） |
| JC `w.r=&mut *q; *w.r=6; *q=7` | 允 | **允** | 允 |
| JA `let r=&mut *q; *r=1; *q=2` | 允 | **允** | 允 |
| `w.r = &mut y` 基线（R5 K4） | 允 | **允** | 允 |
| KC `sv.v[0]=&mut *q; *sv.v[0]=6; *q=7` | 拒 | 拒（保守；rustc 或允） | — |
| HE `*vec_get(sv.v,0)=6` while q / ID `*vec_get` 同元素读 | 允 | 允（已知边界，未改） | 拒（IndexMut） |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r8.json`；binary sha `10739A36…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R28/B7-R1..R7 回归 | 通过 | **通过**（borrow 78/78；closure 7/7；dyn_storage 3/3；全部套件绿） | — |

## 4. 测试
- 新增 `mut_ref_assign_to_field_or_elem_rejected`（**5 拒 + 3 允**）：HB、KD、HA、IA → 拒（`按值赋给字段/元素`）；KA → 拒（`q.*`）；JC、`w.r = &mut y` 基线、JA → 允。
- `borrow_soundness` 77→**78**；总测试 1809→**1810**（1814 tests / 6 ignored / 1808 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 78/78；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5、`checks vec_` 38 全过；`clippy --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1814/6/1808/1810；`-CheckOnly` OK（B2 78、`checks` 406 同步）；`manifest.tests=1810`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `02:23:19–02:35:37`（737.1s ≈12.3min；exit 0；1810 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `75e136df`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R8 只跑 CI。
- CI：**`e77d3390` CI run 51645109168 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R8 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 保守：HB/HA/IA（rustc 视为重借用并允许 w 先死）现一律拒——不建精确移动/重借用跟踪；可用显式 `&mut *q` 重借用（KA 拒/JC 允）替代。KC `sv.v[0]=&mut *q; *sv.v[0]=6; *q=7` 仍保守拒。
- 未改/未覆盖：~~HE `*vec_get(sv.v,0)=6` 临时写 while q；FB 兄弟元素经引用写~~（已由 **B7-R10** 修复）；ID `*vec_get` 同元素读 while q（与 `*sv.v[0]` 同元素读被拒不一致；读路径未改）；~~GE 共享 `&` 元素复制旧 FP~~（已由 **B7-R9** 修复）；`*p`（`&mut &mut`）取 `&mut` 赋值（IE 方言/探针误用，实际被 `*p` 复制规则覆盖路径待后续验证）；Box/HashMap 元素引用 API 不支持/不适用。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
