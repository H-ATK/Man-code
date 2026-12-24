# B7-R13（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-57 候选**；与 IR-52/53/56 同族）：`vec_extend` 复制 `&mut` 引用元素（slice of `&mut`）（2026-12-25 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-57 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-56 候选（B7-R12）、IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）**待 Lead/independent 登记与复核；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R13 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1814→1815**；`borrow_soundness` 82→**83**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R13 边界探测；R12 `36e07f32` 代码；rustc 1.100.1 对 `&mut` 切片 extend 拒）
```man
let mut w: Vec<&mut i64> = vec_new(); vec_push(w, &mut z1)
let mut v: Vec<&mut i64> = vec_new()
vec_extend(v, &w)     // 旧：允许——把切片里的 &mut 引用复制进 Vec（源 w[0] 与 v[0] 成为两个 &mut z1）
*v[0] = 7; *w[0]      // 两个独占别名同时活（NB/NC）
```
- **NA** `vec_extend(v,&w); *w[0]=6`（旧拒但由 `&w` 借用规则；新规则统一先拒）；**NB** `vec_extend(v,&w); *v[0]=7; *w[0]` 读；**NC** `vec_extend(v,&w); *v[0]` 读；**OA** `vec_extend(v, &sa.a)`（`&[&mut i64; 2]`）→ 旧 exit 0（OA/NB/NC；FN；切片 `&mut` 元素复制 → 重复独占别名）。
- 根因：`VecExtend` 未检查元素类型为 `&mut`（R12 只覆盖 VecPush/VecSet/VecInsert 的 value 操作数）。
- **保留**：普通 `i64`/`String`/结构体元素 `vec_extend`（OB/OC 及既有 checks R16 用例）；`vec_push(v, &mut *q)` 重借用（R12 KD 允）。

## 2. 修（`crates/l-borrow/src/check.rs`，`check_mut_ref_copy_out` ①z）
- `Rvalue::VecExtend { elem, .. }` 且 `elem` 为 `&mut T` → 拒「不能用 `vec_extend` 复制 `&mut` 引用元素（`&mut T`）：会得到两个独占别名」；帮助指向逐元素 `&mut *w[i]` 重借用或避免保留源 `&mut`。
- 普通元素 `vec_extend` 不受影响（elem 非 &mut）。
**不改**：R1–R12 语义；普通 vec_extend；`&w` 借用规则；`vec_push` 重借用。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R12 | B7-R13 | rustc |
|---|---|---|---|
| NB `vec_extend(v,&w); *v[0]=7; *w[0]` | 允 | **拒**（vec_extend） | 拒（&mut 切片 extend） |
| NC `vec_extend(v,&w); *v[0]` 读 | 允 | **拒** | 拒 |
| NA `vec_extend(v,&w); *w[0]=6` | 拒（`&w` 借用） | **拒**（vec_extend） | 拒 |
| OA `vec_extend(v,&sa.a)`（数组切片 &mut） | 允 | **拒** | 拒 |
| OB `vec_extend(v,&a)` i64 数组 | 允 | **允** | 允 |
| OC `vec_extend(v,&[1i64,2i64])` | 允 | **允** | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r13.json`；binary sha `C598F3BB…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R27/B7-R1..R12 回归 | 通过 | **通过**（borrow 83/83；16 套件全绿） | — |

## 4. 测试
- 新增 `vec_extend_mut_ref_elements_rejected`（**4 拒 + 2 允**）：NB/NC/NA/OA → 拒（`vec_extend`）；i64 数组/字面量 → 允。
- `borrow_soundness` 82→**83**；总测试 1814→**1815**（1819 tests / 6 ignored / 1813 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 83/83；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5、`checks vec_` 38 全过；`clippy --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1819/6/1813/1815；`-CheckOnly` OK（B2 83、`checks` 406 同步）；`manifest.tests=1815`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `05:19:33–05:31:45`（731.5s ≈12.2min；exit 0；1815 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `1b8f6a4c`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R13 只跑 CI。
- CI：**`4055195d` CI run 51670652446 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-57 候选（B7-R13）、IR-56 候选（B7-R12）、IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R13 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 保守：`vec_extend` 任何 `&mut` 元素一律拒（即使切片为临时字面量 `&[&mut z1]`——按元素类型拒；安全保守）。
- 未覆盖：`vec_extend` 源为 `&mut` 切片 `&mut [&mut T]`（元素仍是 &mut → 同拒）；HashMap/Box 元素引用（API 不支持）；`&&mut` 嵌套语法不支持；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop）。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
