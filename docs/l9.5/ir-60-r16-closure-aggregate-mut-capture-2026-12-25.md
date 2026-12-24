# B7-R16（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-60 候选**；IR-59 收窄）：闭包 env 复制含 `&mut` 的聚合值（结构体/元组/数组）后原值仍可使用 / 可再次捕获（2026-12-25 早）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-60 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-59 候选（B7-R15）、IR-58 候选（B7-R14）、IR-57 候选（B7-R13）、IR-56 候选（B7-R12）、IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）**待 Lead/independent 登记与复核；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R16 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1817→1818**；`borrow_soundness` 85→**86**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R16 边界探测；R15 `62b16adc` 代码；rustc 1.100.1 闭包捕获 `w`（含 `&mut` 字段）按 `&mut` 借入）
```man
let mut w = WR(&mut z1)                       // WR { r: &mut i64 }（无 drop）
let f = || -> i64 { *w.r = 7i64; return 0i64 } // env 按值复制 w：`_5 = aggregate (WR,) { copy w }`（未 move/未借入事实）
*w.r = 6i64                                    // UA 旧：允许——w 仍可用；env 与 w 各持一份 &mut z1
let a: i64 = f()
```
- **UA** `w` 捕获后、再次调用 f 前写 `*w.r=6`；**UD** 两个闭包都捕获同一 `w` → 旧均 exit 0（FN；env 与 w 各持一份 `&mut`；rustc 闭包按 `&mut` 借入 w：UA 写 w 拒、UD 二次捕获拒）。
- 根因：R15 只覆盖**具名 `&mut` 局部**（env 字段类型 `&mut T`）；含 `&mut` 字段的非 drop 聚合（`WR` 结构体、`(&mut i64, &mut i64)` 元组、`[&mut i64; 2]` 数组）被闭包 env **按值复制**（`_5 = aggregate (WR,) { copy w }`）而非移动/借用 → w 仍可用、可二次捕获。
- **保留（R15/R16 允许）**：捕获后不再用 w（UE：`f()` 两次，w 不再用）；捕获前使用（UF：`*w.r=1` 再捕获）；`Vec<&mut>`/含 drop 容器捕获由 move 检查拒（TC 既有）。

## 2. 修（`crates/l-borrow/src/check.rs`，`check_closure_mut_capture` 扩展）
- env 字段条件（具名局部、无投影、非内部名）由「类型为 `&mut T`」扩展为「类型为 `&mut T` **或** 含 `&mut` 且不含 Vec（`ty_contains_mut_ref && !ty_contains_vec`）」→ `WR`/元组/数组字段进入 `env_of`；
- 消息泛化为「`{name}`（`&mut` 局部或含 `&mut` 的值）已被闭包捕获…」；二次捕获/捕获后使用规则同 R15（环境 capture copy 本身与同块捕获前使用放行）。
**不改**：R1–R15 语义；捕获 owned 值（`closure_owned_capture` 7/7）；`Vec` 捕获 move 语义。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R15 | B7-R16 | rustc |
|---|---|---|---|
| UA `w` 捕获后、再调用 f 前 `*w.r=6` | 允 | **拒**（已被闭包捕获） | 拒（闭包借入 w 仍活） |
| UD 两闭包捕获同一 `w` | 允 | **拒**（不能再次被另一个闭包捕获） | 拒 |
| TB `f(); *w.r=6`（f 最后使用后） | 允 | **拒**（保守；rustc NLL 允） | 允 |
| UB 数组 `sa` 捕获后使用 | 允 | **拒**（保守；rustc NLL 允） | 允 |
| UC 元组 `t` 捕获后使用 | 允 | **拒**（保守；rustc NLL 允） | 允 |
| UE 捕获后不再用 w（f 调两次） | 允 | **允** | 允 |
| UF 捕获前 `*w.r=1` | 允 | **允** | 允 |
| 具名 `&mut` 局部 R15 用例（CL3/CL3b/CL3c/TA 拒；TD/TE/CL3e 允） | 5 拒+4 允 | **保持**（R15 测试 TB 改为 UE 允许式） | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r16.json`；binary sha `AFAD2017…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R27/B7-R1..R15 回归 | 通过 | **通过**（borrow 86/86；closure 7/7；16 套件全绿） | — |

## 4. 测试
- 新增 `closure_aggregate_mut_capture_rejected`（**5 拒 + 2 允**）：UA、TB（保守）、UD、UB（保守）、UC（保守）→ 拒；UE、UF → 允。
- 更新 R15 测试：`b7r15_struct_field_capture_allowed` → `b7r15_struct_field_capture_unused_after_allowed`（UE 允许式；TB 改由 R16 拒）。
- `borrow_soundness` 85→**86**；总测试 1817→**1818**（1822 tests / 6 ignored / 1816 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 86/86；`closure_owned_capture` 7/7；`dyn_storage` 3、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5、`checks vec_` 38 全过；`clippy --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1822/6/1816/1818；`-CheckOnly` OK（B2 86、`checks` 406 同步）；`manifest.tests=1818`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `07:02:48–07:15:28`（760.6s ≈12.7min；exit 0；1818 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `3a42681f`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R16 只跑 CI。
- CI：**`8656d67d` CI run 51684751461 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-60 候选（B7-R16）、IR-59 候选（B7-R15）、IR-58 候选（B7-R14）、IR-57 候选（B7-R13）、IR-56 候选（B7-R12）、IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R16 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 保守：TB/UB/UC（闭包末次使用后再用 w/sa/t；rustc NLL 允许）一律拒；跨块捕获前使用可能误拒（同块放行）。
- 未覆盖/记录：闭包捕获 **`Vec<&mut>`** 由 move 检查拒（captured by move）；`Box` 不支持；`&mut` 投影（`w.r` 直接捕获，非整结构）在 Man 一律整结构捕获；`&&mut` 嵌套语法不支持；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop）。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
