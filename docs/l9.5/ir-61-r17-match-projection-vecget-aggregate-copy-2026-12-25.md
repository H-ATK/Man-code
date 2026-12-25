# B7-R17（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-61 候选**；IR-58/59/60 同族）：`match` 分支的投影/`vec_get`/聚合并发复制 `&mut`（RB/RC/RF/AG_nested）（2026-12-25 早）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-61 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-60 候选（B7-R16）、IR-59 候选（B7-R15）、IR-58 候选（B7-R14）、IR-57 候选（B7-R13）、IR-56 候选（B7-R12）、IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）**待 Lead/independent 登记与复核；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R17 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1818→1819**；`borrow_soundness` 86→**87**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R17 边界探测；R16 `8656d67d` 代码；rustc 1.100.1 拒 E0507/E0382/E0502 类）
```man
let mut w = WR(&mut z1); let q: &mut i64 = &mut *w.r
let r: &mut i64 = match k { 0i64 => w.r, _ => &mut y }   // RB 旧：允许——分支经字段投影复制 &mut 到临时
let r2: &mut i64 = match k { 0i64 => vec_get(sv.v, 0usize), _ => &mut y }  // RC 旧：允许
let t: (&mut i64, i64) = match k { 0i64 => (q, 1i64), _ => (&mut y, 2i64) } // RF 旧：允许
let n = ((q, 1i64), 2i64)                                 // AG_nested 旧：允许（嵌套聚合临时 `_4 = aggregate (&mut i64,i64){copy q}`）
```
- **RB** match 分支取字段投影 `w.r`；**RC** match 分支取 `vec_get(sv.v,0)`；**RF** match 分支元组 `(q,1)`；**AG_nested** 嵌套聚合 `((q,1),2)` → 旧均 exit 0（FN；q 与 r/t 别名；rustc 移动 q 后 `*q` 拒 / E0507 类）。
- 根因：R14 只覆盖「match 分支具名 `&mut` 局部 → 内部临时」；P6/R7 只覆盖具名目标/投影字段；内部临时目标（match 结果 `_7`、嵌套聚合 `_4`）与 `vec_get` 临时复制被跳过。
- **保留（允许）**：普通元组临时 `(&mut y, 1)`；match 两分支字面量 `&mut y`/`&mut z2`；match 两分支元组字面量；match 分支 `&mut *q` 重借用（既有重借用跟踪）；R10/R11 `vec_get` 读/写临时（`_t.*` 目标非 `&mut`）；闭包 env 的 `&mut` 捕获仍由 `check_closure_mut_capture` 跟踪（`is_closure_env_temp` 排除）。

## 2. 修（`crates/l-borrow/src/check.rs`，`check_mut_ref_copy_out` + helper `is_closure_env_temp`/`is_vecget_temp`）
1. **内部临时 `&mut` 目标 ← `Use(投影 &mut)`** → 拒「不能复制 `&mut` 引用（`w.r`）到临时：`match` 分支/临时传递…」（RB）；
2. **内部临时聚合（非闭包 env）字段为具名 `&mut` 局部** → 拒「不能把 `&mut` 引用（`q`）放进聚合/临时（`match` 分支/嵌套聚合）…」（RF/AG_nested；`is_closure_env_temp` 排除闭包 env 内层聚合 `(&mut i64,){copy q}`）；
3. **具名 `&mut` 目标 ← `Use(vec_get 临时)`**（`_7 = vec_get(...)`；`r = _7`）→ 拒「不能把 `Vec<&mut T>` 的元素复制出来（`vec_get` 到 `match` 分支/临时）」（RC；`is_vecget_temp` 识别；读/写 `_t.*` 目标非 `&mut` 不受影响）。
**不改**：R1–R16 语义；具名←具名（P6）；`vec_get` 读/写（R10/R11）；闭包 env 捕获（R15/R16）；普通元组/字面量/重借用。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R16 | B7-R17 | rustc |
|---|---|---|---|
| RB `match { 0 => w.r, .. }` | 允 | **拒**（到临时） | 拒（E0507 类） |
| RC `match { 0 => vec_get(...), .. }` | 允 | **拒**（`Vec<&mut T>`） | 拒（元素借用期间复制） |
| RF `match { 0 => (q, 1), .. }` | 允 | **拒**（放进聚合/临时） | 拒（移动 q 后 `*q`） |
| AG_nested `((q,1),2)` | 允 | **拒**（放进聚合/临时） | 拒 |
| 普通元组 `(&mut y, 1)` | 允 | **允** | 允 |
| match 两分支 `&mut y`/`&mut z2` | 允 | **允** | 允 |
| match 两分支元组字面量 | 允 | **允** | 允 |
| match 分支 `&mut *q` 重借用（q 之后用） | 允 | **允** | 允 |
| R10/R11 `vec_get` 写/读临时（`*vec_get(...)=6`、`*vec_get(...)` 读） | 保持 | **保持**（Q3 回归：`q.*` 写/读均不受 R17 规则影响） | — |
| R15/R16 闭包捕获用例 | 5 拒+2 允 / 5 拒+4 允 | **保持** | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r17.json`；binary sha `6145A868…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R27/B7-R1..R16 回归 | 通过 | **通过**（borrow 87/87；16 套件全绿；`checks ref` 32/32；`checks vec_` 38） | — |

## 4. 测试
- 新增 `match_arm_aggregate_projection_copy_rejected`（**4 拒 + 4 允**）：RB/RC/RF/AG_nested → 拒；普通元组/match 两分支字面量/match 两分支元组字面量/match 分支重借用 → 允。
- `borrow_soundness` 86→**87**；总测试 1818→**1819**（1823 tests / 6 ignored / 1817 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 87/87；`closure_owned_capture` 7/7；`dyn_storage` 3、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5、`checks vec_` 38、`checks ref` 32 全过；`clippy --all-targets -- -D warnings` 通过（修 3 处 clippy：doc 注释空行/单臂 match→if let/doc 列表续行）。
- `evidence -Update` → 129/1823/6/1817/1819；`-CheckOnly` OK（B2 87、`checks` 406 同步）；`manifest.tests=1819`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `07:39:08–07:51:58`（769.2s ≈12.8min；exit 0；1819 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `a5992e36`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R17 只跑 CI。
- CI：**`654dab40` CI run 51689466158 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-61 候选（B7-R17）、IR-60 候选（B7-R16）、IR-59 候选（B7-R15）、IR-58 候选（B7-R14）、IR-57 候选（B7-R13）、IR-56 候选（B7-R12）、IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R17 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 允许/保持：普通元组/数组字面量 `&mut` 临时、match 两分支字面量/元组字面量、`&mut *q` 重借用、`vec_get` 读/写临时；闭包 env 捕获（R15/R16）不放宽。
- 未覆盖/记录：`match` 绑定元组模式语法不支持（VD/VE parse error）；结构体解构 `let WR{r}=w` 语法不支持（VB）；`if` 表达式语法不支持；`&&mut` 嵌套语法不支持；`Vec<&mut>` 按值 for-each 循环变量由既有规则拒；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop）。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
