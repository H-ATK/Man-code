# B7-R14（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-58 候选**；与 IR-52/53/56 同族）：`match` 分支把具名 `&mut` 局部/参数按值复制到内部临时（与 q 别名）（2026-12-25 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-58 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-57 候选（B7-R13）、IR-56 候选（B7-R12）、IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）**待 Lead/independent 登记与复核；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R14 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1815→1816**；`borrow_soundness` 83→**84**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R14 边界探测；R13 `4055195d` 代码；rustc 1.100.1 移动 q 后 `*q` E0382 拒）
```man
let q: &mut i64 = &mut z1
let r: &mut i64 = match k { 0i64 => q, _ => &mut y }   // QA 旧：允许——匹配 lowering 把 q 复制到内部临时 `_7 = _4`
*q = 7; *r = 6                                          // q 与 r 同别名 z1（两个 &mut 同时活）
```
- **QA** match 分支取 q（第一分支）；**QA2** q 在第二分支；**QA5** 函数参数 q 作分支值 → 旧均 exit 0（FN；`_7 = _4` 内部临时复制；P6「具名→具名」只查 `let b = a`/`b = a`，内部名目标被跳过 → q 未移动、无借用事实）。
- 根因：P6 复制规则跳过内部名目标；`match` 分支复制恰走「具名 `&mut` 局部 → 内部临时」。
- **保留**：`&mut *q` 显式重借用（QA3：`*q` 先写 → 拒；QA4：`*r` 先写后 `*q` → 允、rustc 允）；两分支字面量/重借用（允）；具名←具名由 P6 报既有消息（QB `r = q` 仍「&mut 引用不能直接复制」）。
- **保守**：QA7（match 取 q 且 q 之后不用；rustc 移动允）现拒。

## 2. 修（`crates/l-borrow/src/check.rs`，`check_mut_ref_copy_out`）
- 目标为**内部临时** `&mut`（`place` 无投影、`name == "tmp"` 或非用户可见）且 `Rvalue::Use(src)` 源为**具名 `&mut` 局部/参数**（无投影、非内部名、非 env 根、类型 `&mut`）→ 拒「不能复制 `&mut` 引用（`{src}`）到临时：`match` 分支/临时传递会得到两个独占别名」；帮助指向 `&mut *q` 显式重借用。
- 具名←具名仍在 P6（不改消息）；`&mut *q` 走 `Rvalue::Ref` 不受影响；聚合/闭包 env（Aggregate 目标/字段）路径不变。
**不改**：R1–R13 语义；P6 消息；`&mut *q` 重借用；`g(q)` 调用；闭包 env。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R13 | B7-R14 | rustc |
|---|---|---|---|
| QA match 分支 q（第一） | 允 | **拒**（到临时） | 拒（E0382） |
| QA2 match 分支 q（第二） | 允 | **拒** | 拒 |
| QA5 参数 q 作分支值 | 允 | **拒** | 拒 |
| QA7 match 取 q 且 q 不再用 | 允 | **拒**（保守；rustc 移动允） | 允 |
| QA3 `match { _ => &mut *q }` 后 `*q` 先写 | 拒 | 拒（`q.*`） | 拒 |
| QA4 `match { _ => &mut *q }` 后 `*r` 先写、`*q` 后写 | 允 | **允** | 允 |
| QB `r = q`（具名←具名） | 拒（P6） | 拒（P6 既有消息） | 拒（E0382） |
| 两分支 `&mut y`/`&mut z`、两分支 `&mut *q1`/`&mut *q2` | 允 | **允** | 允 |
| QC/QD `sa.a[0] = &mut *q`（数组元素重借用） | 拒（保守） | 拒（保守；rustc 或允；记录） | — |
| QE `t.0 = &mut *q` 后 `*t.0` 先写 | 允 | 允 | 允 |
| QF `w.r=&mut *q; z1=7; *w.r=6` | 拒 | 拒 | 拒 |
| QG `sa.a[0] = q` | 拒（R8） | 拒（R8） | 拒 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r14.json`；binary sha `4F26C17A…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R27/B7-R1..R13 回归 | 通过 | **通过**（borrow 84/84；16 套件全绿） | — |

## 4. 测试
- 新增 `match_arm_mut_ref_copy_rejected`（**5 拒 + 3 允**）：QA/QA2/QA5/QA7 → 拒（到临时）；QA3 → 拒（`q.*`）；QA4、两分支字面量、两分支重借用 → 允。
- `borrow_soundness` 83→**84**；总测试 1815→**1816**（1820 tests / 6 ignored / 1814 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 84/84；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5、`checks vec_` 38 全过；`clippy --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1820/6/1814/1816；`-CheckOnly` OK（B2 84、`checks` 406 同步）；`manifest.tests=1816`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `05:52:35–06:04:43`（727.8s ≈12.1min；exit 0；1816 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `b087ec50`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R14 只跑 CI。
- CI：**`0506c5f5` CI run 51675203575 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-58 候选（B7-R14）、IR-57 候选（B7-R13）、IR-56 候选（B7-R12）、IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R14 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 保守：QA7（match 取 q 且 q 不再用；rustc 移动允）拒；QC/QD（数组元素 `sa.a[0] = &mut *q` 重借用）拒（rustc 或允；记录）。
- 未覆盖：`if` 表达式语法不支持（MD 探针）；`&&mut`/`&&i64` 嵌套引用语法不支持；HashMap/Box 元素引用 API 不支持；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop）。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
