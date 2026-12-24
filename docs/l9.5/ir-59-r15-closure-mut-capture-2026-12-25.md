# B7-R15（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-59 候选**；与 IR-52/53/56 同族）：闭包 env 捕获具名 `&mut` 局部后原局部仍可用 / 可再次捕获（与 env 别名）（2026-12-25 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-59 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-58 候选（B7-R14）、IR-57 候选（B7-R13）、IR-56 候选（B7-R12）、IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）**待 Lead/independent 登记与复核；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R15 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1816→1817**；`borrow_soundness` 84→**85**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R15 边界探测；R14 `0506c5f5` 代码；rustc 1.100.1 闭包捕获 `&mut` 局部后为 move/借入，之后再写 `*q` 或二次捕获均拒）
```man
let q: &mut i64 = &mut z1
let f = || -> i64 { *q = 7i64; return 0i64 }   // env 复制一份 &mut（`_4 = aggregate (&mut i64,){copy q}`）
let a: i64 = f()
*q = 6i64                                      // CL3 旧：允许——q 未移动/无事实；q 与 env 的 &mut 同时活
```
- **CL3** 捕获 q → 调用 f() → 再写 `*q=6`；**CL3b** 捕获 q → 写 `*q=6` → 再调用 f()；**CL3c** 两个闭包都捕获同一 q；**TA** 只读闭包 `||{return *q}` 后 `*q=6` → 旧均 exit 0（FN；与 env 中的 `&mut` 同时活）。
- 根因：闭包捕获在 MIR 是把具名 `&mut` 局部 copy 进 env 内层聚合（`_4 = aggregate (&mut i64,) { copy q }`；P6 因目标内部名/闭包 env 豁免跳过）；捕获后未移动 q、未建借用事实。
- **保留**：捕获前使用（TD：`*q=1; let f=||{*q=7}; f()`）；捕获后不再用 q（TE；f 可多次调用）；不同 `&mut` 局部各被一个闭包捕获（CL3e）；~~整结构/字段捕获 `w`（TB）~~ → **B7-R16 收窄**：含 `&mut` 聚合捕获后使用/二次捕获拒（TB 改拒；UE/UF 允）。

## 2. 修（`crates/l-borrow/src/check.rs`，新增 `check_closure_mut_capture`，独立于 facts、放在 `facts.is_empty()` 早退前）
1. **env 内层聚合识别**：`Assign { place: 内部临时, value: Aggregate { ty, fields } }`，`ty` 含 `&mut` 且非 `Closure`，字段为**具名 `&mut` 局部**（无投影、非内部名）→ `env_of[temp] = [(q, "q")]`、记 env 语句位置；`ty = Closure` 的外层 `aggregate closure { code, env }` 关联；
2. **① 二次捕获**：同一具名 `&mut` 局部已被捕获后又出现在另一闭包 env → 拒「`&mut` 局部 `q` 已被闭包捕获；不能再次被另一个闭包捕获——两个 env 各持一份 `&mut`，会得到两个独占别名」；
3. **② 捕获后使用**：捕获后任何 `stmt_use_def` 用到 q 的语句（`*q` 写/读、传参等；env 捕获 copy 本身与同块捕获前的使用放行）→ 拒「`&mut` 局部 `q` 已被闭包捕获（env 复制了一份 `&mut`）：之后再使用它（如写 `q.*`）会与闭包 env 中的 `&mut` 形成两个独占别名」。
**不改**：R1–R14 语义；P6 具名←具名；闭包捕获 owned 值（`closure_owned_capture` 7/7）；`&mut *q` 重借用；~~字段/整结构捕获（TB 不在此规则）~~ → **B7-R16 扩展**：含 `&mut` 聚合值（WR/元组/数组）捕获后使用/二次捕获拒（TB/UB/UC 保守拒；UE/UF 允）。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R14 | B7-R15 | rustc |
|---|---|---|---|
| CL3 捕获 q → f() → `*q=6` | 允 | **拒**（已被闭包捕获） | 拒（q 已 move/借入） |
| CL3b 捕获 q → `*q=6` → f() | 允 | **拒** | 拒 |
| CL3c 两闭包捕获同一 q | 允 | **拒**（不能再次被另一个闭包捕获） | 拒 |
| CL3d 闭包创建后未用 → `*q=6` | 允 | **拒**（保守；rustc NLL 允） | 允 |
| TA 只读闭包捕获 q → f() → `*q=6` | 允 | **拒** | 拒（同 move/借入） |
| TD `*q=1` 在捕获前 | 允 | **允** | 允 |
| TE 捕获后不再用 q；f 调两次 | 允 | **允** | 允 |
| CL3e 两个不同 q 各一闭包 | 允 | **允** | 允 |
| TB 整结构 `w`（含 `&mut` 字段）捕获后 `*w.r=6` | 允 | **拒**（B7-R16 收窄；保守；rustc NLL 允） | 允（f 最后使用后借用结束） |
| TC `sv`（Vec 含 &mut）闭包捕获 → 再用 `sv` | 拒（move） | 拒（move） | 拒 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r15.json`；binary sha `B928F51E…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R27/B7-R1..R14 回归 | 通过 | **通过**（borrow 85/85；closure 7/7；16 套件全绿） | — |

## 4. 测试
- 新增 `closure_mut_capture_alias_rejected`（**5 拒 + 4 允**）：CL3/CL3b/CL3d/TA → 拒（已被闭包捕获）；CL3c → 拒（不能再次被另一个闭包捕获）；TD/TE/CL3e → 允；TB → **B7-R16 改为 UE 允许式**（`b7r15_struct_field_capture_unused_after_allowed`）。
- `borrow_soundness` 84→**85**；总测试 1816→**1817**（1821 tests / 6 ignored / 1815 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 85/85；`closure_owned_capture` 7/7；`dyn_storage` 3、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5、`checks vec_` 38、`checks closure` 3 全过；`clippy --all-targets -- -D warnings` 通过（含类型别名化简）。
- `evidence -Update` → 129/1821/6/1815/1817；`-CheckOnly` OK（B2 85、`checks` 406 同步）；`manifest.tests=1817`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `06:28:46–06:41:04`（738.3s ≈12.3min；exit 0；1817 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `2793295d`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R15 只跑 CI。
- CI：**`62b16adc` CI run 51680155981 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-59 候选（B7-R15）、IR-58 候选（B7-R14）、IR-57 候选（B7-R13）、IR-56 候选（B7-R12）、IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R15 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 保守：CL3/CL3d（闭包最后一次使用后/未用后再用 q；rustc NLL 允许）一律拒；跨块捕获前使用可能误拒（同块放行）。
- 未覆盖/记录：~~字段/整结构捕获（TB `w.r`/`sv.v[0]`）不在此规则~~（**B7-R16 已覆盖**：含 &mut 聚合捕获后用/二次捕获拒；`Vec<&mut>` 仍由 move 检查拒）；捕获 `&mut` 投影进闭包；`&&mut` 嵌套语法不支持；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop）。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
