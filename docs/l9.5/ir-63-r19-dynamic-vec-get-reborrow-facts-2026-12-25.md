# B7-R19（**IR-63 OPEN（P0；Lead D191；v39；P28 `92502d10`/D198：R19 部分修复、YD 残留 FN；不给 v40；R20 已补 YD**）**；IR-62 动态下标残留；R19 未独立复核）：动态下标 `&mut *vec_get(v, i)` 重借用未挂容器事实 → 容器替换/变更/根写漏报（悬垂/UAF）（2026-12-25 早）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**IR-48..62 已复核 CLOSED_BY_REVIEW（P27 `b4dd78e5`；Lead D190；v38 62/CLOSED 46/OPEN 7；P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P0 总 24/21 闭；B7 R1–R18 收口）**；**IR-63 保持 OPEN（P0；P28 `92502d10`/D198：R19 部分修复；YD 残留 FN → R20 已补；不给 v40；v39 63/CLOSED 46/OPEN 8；P0 4：IR-01/02/03/63；P2 4；P0 25/21 闭；R19/R20 待 P29/verify 复核）**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R19 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**用户 2026-12-25 要求「本轮结束后先暂停」**：B7-R19 收口后暂停（不自动进入 R20；恢复待用户指令）。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1820→1821**；`borrow_soundness` 88→**89**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R19 边界探测；R18 `9cc3add2` 代码；rustc 1.100.1：动态下标元素借用期间替换/变更容器/写被借根 → 拒）
```man
let mut idx: usize = 0usize       // 条件赋值；push 在 if 之后（非直线块）
if flag { idx = 1usize }
let mut sv = SV(vec_new()); vec_push(sv.v, &mut z1); vec_push(sv.v, &mut z2)
let q: &mut i64 = &mut *vec_get(sv.v, idx)   // 动态下标：`_t = vec_get(_sv.v, copy _idx)`；`_q = ref mut _t.*`
z2 = 6i64                                     // YC 旧：允许——q 可能指向 z2（别名根写）
```
- **YA** 动态下标 q 后 `sv.v = nv`（替换释放旧缓冲 → 悬垂）；**YB** 后 `vec_push(sv.v, &mut z2)`（重分配 → 悬垂）；**YC** 动态 q（idx 可能 1）后写 `z2=6`；**YD**（idx 条件恒 0、写兄弟根 z2）：R19 旧允——**P28 `92502d10`/D198 更正为残留 FN**（与 R1 K4 直接 `&mut *sv.v[0]`/Rust E0506/YC 不一致）；**R20（`ir-64`）起三形态拒**；→ YA/YB/YC 旧均 exit 0（FN）。
- 根因：R18 只覆盖**常量下标** `&mut *vec_get(sv.v, 0)`（`vecget_temp_origin` 常量解析 + 扫描期 field_base 精确元素映射）；动态下标 `const_local_value` 解析失败，或常量解析成功但扫描期无精确映射（如 `if` 之后非直线块 push）→ origin 未命中；事实 root 落 VecGet 临时、ancestors 空，R1/R2/R3 全漏。
- **保留（允许）**：YL 正常读写（`*q=7; *q`）；YM 变更其它 Vec；YN `q` 之后不再用、直接 push（NLL）；YD 旧“安全顺序写”不成立（P28/D198）→ R20 起拒（不属允许）。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **扫描期动态 origin + 元素基快照**：`vecget_dyn_origin: HashMap<u32, (容器根, Vec 前缀, Vec<RefBase>)>`——`Rvalue::VecGet` 常量解析失败**或**常量解析成功但 `field_base` 无精确映射（非直线块 push）时，记 `(容器, 前缀, 当前元素基快照)`；快照 = `field_base` 中该容器前缀下 `#i` 元素基 ∪ `vec_candidates[(容器,前缀)]`（R23 非直线块 push 候选）；**必须扫描期取快照**：之后 `sv.v = nv` 会清映射（YA2 旧漏）。
2. **事实构建**：`Ref` 重借用 `temp.*` 命中 `vecget_dyn_origin` → 走 R14 动态多基：`dyn_whole = Some(前缀)`、`dyn_elem_bases = 快照`，`b.root = 容器`，`b.path = 前缀 + [Deref, Index]`——R14 代理事实（root=容器、祖先 `[容器, q]`）+ 逐元素基事实（root=z1/z2、祖先 `[容器]`）即生效。
3. 常量下标且精确映射命中的 R18 路径保持不变（XA/XB…）。
**不改**：R1–R18 语义；常量下标 `&mut *vec_get`；`vec_get` 读/写临时（R10/R11）；`*q` 正常读写；`q` 死后 NLL。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R18 | B7-R19 | rustc |
|---|---|---|---|
| YA 动态 q + `sv.v = nv`（非直线块 push） | 允 | **拒**（无法写入 `sv.v`） | 拒 |
| YB 动态 q + `vec_push(sv.v, &mut z2)` | 允 | **拒**（无法写入 `sv.v`） | 拒 |
| YC 动态 q（idx 条件 0/1）+ `z2=6` | 允 | **拒**（无法写入 `z2`） | 拒（q 可能指 z2） |
| YD 动态 q（idx 恒 0）+ `z2=6` | 允 | 允（**残留 FN；P28/D198 更正**） | **E0506** → R20 修 |
| YL 动态 q 正常读写 `*q=7; *q` | 允 | **允** | 允 |
| YM 变更其它 Vec | 允 | **允** | 允 |
| YN `q` 不再用后直接 `vec_push`（NLL） | 允 | **允** | 允 |
| XA/XB/XAshared/XN（R18 常量下标） | 拒 | 拒（保持） | 拒 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r19.json`；binary sha `2E0DC7C3…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R27/B7-R1..R18 回归 | 通过 | **通过**（borrow 89/89；16 套件全绿；`checks ref` 32/`vec_` 38） | — |

## 4. 测试
- 新增 `dynamic_vec_get_reborrow_container_mutation_rejected`（**3 拒 + 3 允**）：YA/YB/YC → 拒（`sv.v`/`z2`）；YL/YM/YN → 允。
- `borrow_soundness` 88→**89**；总测试 1820→**1821**（1825 tests / 6 ignored / 1819 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 89/89；`closure_owned_capture` 7/7；`dyn_storage` 3、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5、`checks vec_` 38、`checks ref` 32 全过；`clippy --all-targets -- -D warnings` 通过（修 doc 列表续行）。
- `evidence -Update` → 129/1825/6/1819/1821；`-CheckOnly` OK（B2 89、`checks` 406 同步）；`manifest.tests=1821`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `08:54:09–09:13:13`（1144.4s ≈19.1min；exit 0；1821 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口含 Lead D190/token-slim 提交（`b4dd78e5`/`74551ea8`/`e4b5273b`/`84b7e6e7`）与并行 docs WIP（非静默窗口；仅记录）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R19 只跑 CI。
- CI：**`aa2cdc55` CI run 51700005618 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **D191 暂停令（用户 2026-12-25 09:10）：其他所有 AI 本轮结束后暂停；B7 R20–R40 暂停；恢复待用户明确指令**。
- **IR-48..62 已复核 CLOSED_BY_REVIEW（P27 `b4dd78e5`；Lead D190；v38 62/CLOSED 46/OPEN 7；P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P0 总 24/21 闭；B7 R1–R18 收口）**；**IR-63 OPEN（P0；Lead D191 登记；v39 63/CLOSED 46/OPEN 8；P0 4：IR-01/02/03/63；P2 4；P0 25/21 闭；R19 未独立复核；P28/verify 待恢复）**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36）**；P0 不 waiver。
- **IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R19 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 保守：YC（idx 条件 0/1）写任一元素根均拒；元素基快照为扫描期（后续 push 的新元素不回溯；保守方向由后续 push 时 q 事实触发 R2 拒）。
- 已核对（既有规则覆盖，非本轮）：`for x in &mut sv.v { **x = ... }` 无 q 允（WH）；有 q 拒（WI/WJ 借容器冲突）；`vec_len(sv.v)` while q 允（只读元数据）；`&mut sv.v` while q 拒；Box drop/reassign while q 拒；共享重借用后写 r 拒；`&mut *vec_get` 后 q 不再用直接 push 允（NLL）。
- 未覆盖/记录：`match` 元组绑定/结构体解构/`if` 表达式/`&&mut` 语法不支持；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop）。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
