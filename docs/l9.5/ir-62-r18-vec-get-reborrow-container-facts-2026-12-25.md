# B7-R18（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-62 候选**；与 IR-48/49/50 同族）：`&mut *vec_get(v,i)` 重借用未挂容器事实 → 容器替换/变更漏报（悬垂/UAF）（2026-12-25 早）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-62 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-61 候选（B7-R17）、IR-60 候选（B7-R16）、IR-59 候选（B7-R15）、IR-58 候选（B7-R14）、IR-57 候选（B7-R13）、IR-56 候选（B7-R12）、IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）**待 Lead/independent 登记与复核；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R18 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1819→1820**；`borrow_soundness` 87→**88**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R18 边界探测；R17 `654dab40` 代码；rustc 1.100.1 元素借用期间替换/变更容器（drop 旧缓冲）→ 拒）
```man
let q: &mut i64 = &mut *vec_get(sv.v, 0usize)   // MIR：`_8 = vec_get(_3.v, 0)`；`_7 = ref mut _8.*`
sv.v = sb.v                                       // XA 旧：允许——替换释放旧 Vec 缓冲 → q 悬垂/UAF
vec_push(sv.v, &mut z2)                           // XB 旧：允许——push 重分配 → q 悬垂
```
- **XA** `&mut *vec_get(sv.v,0)` 后 `sv.v = sb.v` 再 `*q=7`；**XB** 后 `vec_push(sv.v, &mut z2)`；**XAshared** `let s: &i64 = &*vec_get(sv.v,0); sv.v=sb.v; *s`；**XN** 后 `z1=6; *q=7` → 旧均 exit 0（FN；悬垂/UAF/别名根写）。
- 根因：`&mut *vec_get(...)` 的 Ref 重借用的是 **VecGet 临时** `_8`（`_7 = ref mut _8.*`）；事实 root 落临时 `_8`、ancestors 空，未挂元素基/容器 → R1/R2/R3 的「ancestors.first()==容器」规则全部漏掉。
- **保留（允许）**：XL 重借用后正常读写（`*q=7; *q`）；XK `q` 之后不再用、直接 `vec_push`（NLL；q 借用已死）；XM 变更**其它** Vec。XC/XD/XE Box drop/reassign while q 旧已拒；XF 共享重借用后写 r 旧已拒。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **扫描期** `vecget_temp_origin: HashMap<u32, (u32, RefBase)>`：`Rvalue::VecGet` 元素基解析成功时记 `(容器根, 元素基 RefBase)`（同 R11 `scan_vecget_root` 提示；键 `[vec fields..., #i]`）；
2. **事实构建**：`Ref` 重借用 `temp.*`（路径以 Deref 开头且 `temp` 在 `vecget_temp_origin`）→ 改挂元素基 root + 祖先 `[容器]`（同 R1 `&mut *sv.v[0]`）；共享重借用自 `&mut` 基 → soft_shared（XAshared）；其余 R1/R2/R3 既有规则即生效（XA/XB/XN）。
**不改**：R1–R17 语义；`let q=&mut *sv.v[0]` 直接元素借用；`vec_get` 读/写临时（R10/R11）；`&mut *vec_get` 无关容器（XM）。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R17 | B7-R18 | rustc |
|---|---|---|---|
| XA `&mut *vec_get(sv.v,0); sv.v=sb.v; *q=7` | 允 | **拒**（无法写入 `sv.v`） | 拒 |
| XB `...; vec_push(sv.v,&mut z2); *q=7` | 允 | **拒**（`sv.v`） | 拒 |
| XAshared `&*vec_get(...); sv.v=sb.v; *s` | 允 | **拒**（`sv.v`） | 拒 |
| XN `...; z1=6; *q=7` | 允 | **拒**（无法写入 `z1`） | 拒 |
| XL 重借用后 `*q=7; *q` | 允 | **允** | 允 |
| XK `q` 不再用、直接 `vec_push` | 允 | **允**（NLL） | 允 |
| XM 变更其它 Vec | 允 | **允** | 允 |
| XC/XD/XE Box drop/reassign while q | 拒 | 拒（既有） | 拒 |
| XF 共享重借用后写 r | 拒 | 拒（既有） | 拒 |
| WF `for x in &mut sa.a`（&mut 数组迭代） | 拒（既有复制规则） | 拒 | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r18.json`；binary sha `B51EE6AF…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R27/B7-R1..R17 回归 | 通过 | **通过**（borrow 88/88；16 套件全绿；`checks ref` 32/`vec_` 38） | — |

## 4. 测试
- 新增 `vec_get_reborrow_container_mutation_rejected`（**4 拒 + 3 允**）：XA/XB/XAshared/XN → 拒；XL/XK/XM → 允。
- `borrow_soundness` 87→**88**；总测试 1819→**1820**（1824 tests / 6 ignored / 1818 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 88/88；`closure_owned_capture` 7/7；`dyn_storage` 3、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5、`checks vec_` 38、`checks ref` 32 全过；`clippy --all-targets -- -D warnings` 通过（修 1 处 doc 列表续行 clippy）。
- `evidence -Update` → 129/1824/6/1818/1820；`-CheckOnly` OK（B2 88、`checks` 406 同步）；`manifest.tests=1820`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `08:15:20–08:28:27`（786.7s ≈13.1min；exit 0；1820 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `990c0c22`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R18 只跑 CI。
- CI：**`9cc3add2` CI run 51694150486 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-62 候选（B7-R18）、IR-61 候选（B7-R17）、IR-60 候选（B7-R16）、IR-59 候选（B7-R15）、IR-58 候选（B7-R14）、IR-57 候选（B7-R13）、IR-56 候选（B7-R12）、IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R18 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 保守：动态下标 `&mut *vec_get(v, i)`（索引不可常量解析）时无元素基/容器事实 → 仍走旧行为（记录为后续候选）；`for x in &mut sv.v { **x = ... }` 无 q 允许（WH）；有 q 拒绝（WI/WJ 借容器冲突）。
- 已核对（既有规则已覆盖，非本轮）：`vec_len(sv.v)` while q 允许（只读元数据；与 R1 兄弟读语义一致；rustc 拒；记录）；`&mut sv.v` while q 拒（无法借用 sv）；Box drop/reassign while q 拒；共享重借用后写 r 拒；`&mut *vec_get` 后 q 不再用直接 push 允（NLL）。
- 未覆盖/记录：`match` 元组绑定/结构体解构/`if` 表达式/`&&mut` 语法不支持；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop）。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
