# B7-R7（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-52 候选**）：`&mut` 引用从容器元素/字段/下标按值复制出来（重复独占别名）（2026-12-25 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-52 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与复核**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R7 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1808→1809**；`borrow_soundness` 76→**77**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R7 边界探测；R6 `e4f34957` 代码；rustc 1.100.1 拒 E0507/E0499/E0506）
```man
let q = &mut *sv.v[0]          // q 独占 z1
let r: &mut i64 = sv.v[0]      // 旧：允许——把元素里的 &mut 复制出来（rustc E0507）
let r2: &mut i64 = sv.v[0]     // 旧：允许——第二个 &mut z1（DB）
*r = 6; *r2 = 7                // 两个 &mut 别名同时活
```
- **DB** `let r = sv.v[0]; let s = sv.v[0]; *r=6; *s=7`（两次复制）→ 旧 exit 0；
- **DC** `let r = sv.v[0]; z1=5; *r=7`（复制后写根）→ 旧 exit 0；
- **EC** `let r: &mut i64 = w.r`（字段复制）→ 旧 exit 0；
- **EB** `g(sv.v[0])`（把元素 &mut 按值传给函数；q 仍活）→ 旧 exit 0；
- **DE** `let r: &mut i64 = vec_get(sv.v, 0usize)`（vec_get 复制 &mut 元素）→ 旧 exit 0；
- **BI/BJ/CC/CD** `for x in <Vec<&mut>>`（按值 for-each 循环变量是元素引用复制；q 活时 x 与 q 同元素别名）→ 旧 exit 0；
- **BL** `for x in <[&mut;2]>`（数组按值 for-each 同样复制 &mut）→ 旧 exit 0。
- 根因：引用被按值复制（`Rvalue::Use` 投影场所 / 实参 / `VecGet`）时未视为「复制 &mut 产生独占别名」；Man 的 Vec 不消费元素（D63），按值 for-each 循环变量是复制元素引用。R1/R2/R3 只覆盖写/变更/替换/借用，不覆盖「复制出 &mut」。
- **允许（保持）**：显式重借用 `&mut *place`（`g(&mut *sv.v[0])`、循环内 `let x = &mut *v[i]`）；`for x in &v` 借用遍历；`*sv.v[1]`/`*vec_get(v,i)` 编译期临时复制后立即解引用读；`&mut` 局部传递；共享 `&`/`&dyn` 复制（dyn_storage）；闭包 env 内部 `__env.*.capN`（FnMut 自动改写）。

## 2. 修（`crates/l-borrow/src/check.rs`，+103）
- 新增 `check_mut_ref_copy_out(f, types, place, value)`，在运行期 `Statement::Assign` 开头调用：
  1. **实参/聚合字段**：`Rvalue::Call` 实参或 `Rvalue::Aggregate` 字段为投影场所且其类型是 `&mut T` → `不能把 &mut 引用（…）按值复制出来：会得到两个独占别名`（EB、`(sv.v[0], ..)`、`[w.r, ..]`）；
  2. **具名 `&mut` 局部**（`lt.name != "tmp"`）：`Rvalue::Use(src)` 且 `src` 有投影、`place_ty_of(src)` 为 `&mut` → `不能复制 &mut 引用（…）`（DB/DC/EC、数组 for-each 循环变量 BL）；`Rvalue::VecGet` → `不能把 Vec<&mut T> 的元素复制出来（vec_get / 按值 for-each 循环变量 …）`（DE、Vec for-each BI/BJ/CC/CD）；
  3. **闭包 env 排除**：源根局部类型为 `Ptr`（`*const ()`）或名以 `__env` 开头 → 跳过（FnMut env 的 `&mut` 捕获字段是其唯一贷款，复制是编译器内部合法访问）。
- 帮助文案指向 `&mut *place` 重借用、`for x in &v` 借用遍历、共享 `&`/`&dyn` 可复制。
**不改**：R1–R6 语义；`VecGet` 临时读；`&mut` 重借用；共享引用；闭包 env。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R6 | B7-R7 | rustc |
|---|---|---|---|
| DB 两次复制 `sv.v[0]` | 允 | **拒**（不能复制） | 拒 |
| DC 复制 + 写根 z1 | 允 | **拒** | 拒（E0506） |
| EC 字段复制 `w.r` | 允 | **拒** | 拒（E0507） |
| EB `g(sv.v[0])` | 允 | **拒**（按值复制出来） | 拒（E0499） |
| DE `vec_get` 复制 &mut 元素 | 允 | **拒** | —（Man vec_get；应拒） |
| BI/BJ/CC/CD Vec<&mut> 按值 for-each（q 活） | 允 | **拒** | 拒（E0505，消费式 for） |
| BL 数组 [&mut] 按值 for-each（q 活） | 允 | **拒** | 拒（E0505） |
| DD Vec<&mut> 按值 for-each（无 q） | 允 | **拒**（保守） | 允（消费式 for） |
| CE q 死后再按值 for-each | 允 | **拒**（保守） | 允 |
| EA `*sv.v[1]` 兄弟读 / FC `*vec_get(v,1)` 读 | 允 | **允** | —（Man 兄弟读语义） |
| `g(&mut *sv.v[0])` 重借用 / 重借用循环 / `for x in &v` 借用遍历 | 允 | **允** | 允 |
| 闭包 FnMut/owned capture（closure_owned_capture 7/7） | 通过 | **通过** | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r7b.json`；binary sha `6DD69567…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R28/B7-R1..R6 回归 | 通过 | **通过**（borrow 77/77；dyn_storage 3/3；全部套件绿） | — |

## 4. 测试
- 新增 `mut_ref_copy_out_of_container_rejected`（**9 拒 + 5 允**）：DB、DC、EC、EB、DE、BI、BL、DD、CE → 拒（needle `不能复制`/`按值复制出来`/`不能把 Vec<&mut T>`）；重借用传参、重借用循环、借用遍历 `for x in &sv.v`、兄弟读 `*sv.v[1]`、`*vec_get` 读 → 允。
- `borrow_soundness` 76→**77**；总测试 1808→**1809**（1813 tests / 6 ignored / 1807 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 77/77；`dyn_storage` 3、`closure_owned_capture` 7（修 env 误报后）、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5、`checks vec_` 38 全过；`clippy --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1813/6/1807/1809；`-CheckOnly` OK（B2 77、`checks` 406 同步）；`manifest.tests=1809`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `01:49:14–02:01:30`（735.8s ≈12.3min；exit 0；1809 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `dde31af5`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R7 只跑 CI。
- CI：**`663c0efa` CI run 51639778644 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R7 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 保守：按值 for-each over `Vec<&mut T>`/`[&mut T; N]` 一律拒（DD/CE；rustc 消费式 for 允）——Man 的 for-each 非消费复制（D63）；建议 `for x in &v` 或 `for i in 0..vec_len(v) { let x = &mut *v[i] ... }`。
- 未覆盖/未改：共享 `&`/`&dyn` 元素复制 `let r: &i64 = sr.v[0]` 旧 FP（GE）已由 **B7-R9** 修复（`b7-r9-shared-ref-copy-out-precision-2026-12-25.md`）；`*sv.v[0]=6` 兄弟元素经元素引用写（FB）仍允（安全但比 R1 根写拒宽松）；`&mut` 经 `Box`/HashMap 元素复制（Box<&mut> 不支持；HashMap 无元素引用 API）；`*vec_get(v,i)` 直接写（临时复制）未拒。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
