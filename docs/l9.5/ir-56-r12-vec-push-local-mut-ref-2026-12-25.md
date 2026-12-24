# B7-R12（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-56 候选**；与 IR-52/53 同族）：`vec_push/vec_set/vec_insert` 把局部/投影 `&mut` 按值放进 Vec（与 q 别名）（2026-12-25 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-56 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-55 候选（B7-R11）、IR-54 候选（B7-R10）**、**IR-53 候选（B7-R8）**、**IR-52 候选（B7-R7）**、**IR-48/49/50/51 候选（B7-R1..R4）**待 Lead/independent 登记与复核；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R12 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1813→1814**；`borrow_soundness` 81→**82**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R12 边界探测；R11 `692dcd02` 代码；rustc 1.100.1 移动 q 后 `*q` E0382 拒）
```man
let mut v: Vec<&mut i64> = vec_new()
let q: &mut i64 = &mut z1
vec_push(v, q)      // JD 旧：允许——把局部 &mut 按值放进 Vec（未移动 q、未建借用事实）
*q = 7; *v[0] = 6   // q 与 Vec 元素同别名 z1（两个 &mut 同时活）
```
- **JD** `vec_push(v,q); *q=7; *v[0]=6`；**KF** `vec_push(v,q); *q=7; *v[0]` 读；**KB** `vec_set(v,0,q)`；**KC** `vec_insert(v,0,q)`；**KE** `vec_push(v,q)` 且 q 之后不用；**LA** `vec_push(v, sv.v[0])`（元素复制）；**LB** `vec_push(v, w.r)`（字段复制）→ 旧均 exit 0（FN；Vec 元素与 q 别名）。
- 根因：`check_mut_ref_copy_out` 仅覆盖 Call 实参/Aggregate 字段；`VecPush/VecSet/VecInsert` 的 `value` 操作数未查；局部 q 无投影被 `continue` 跳过。
- **旧已拒（保持）**：struct/tuple/array 字面量 `WR(q)`/`(q,..)`/`[q,..]`（JA/JB/JC/JE/JF）由既有「&mut 不能直接复制」拒；显式重借用 `vec_push(v,&mut *q)` 已跟踪（KA：`*q=7` 拒；KD：q 不再用 → 允，rustc 允）。

## 2. 修（`crates/l-borrow/src/check.rs`，+?)
- `check_mut_ref_copy_out` 新增 **①a**：`Rvalue::VecPush { value }` / `VecSet { value }` / `VecInsert { value }` 的 value 操作数：
  - 类型 `&mut` 且**非编译期重借用临时**（`&mut *q`/`&mut y` 落 temp，`name == "tmp"` 且无投影）→ 拒「不能把 `&mut` 引用（`{src}`）按值放进 Vec（`vec_push`/`vec_set`/`vec_insert`）：会得到两个独占别名」；
  - 投影 `&mut`（元素/字段复制）同样拒；编译期临时保持（KD 允）；`g(q)` 调用实参不受 ①a 影响（LC 允）；`vec_push(v,&mut z)` 正常（LD 允）。
**不改**：R1–R11 语义；`g(q)` 调用/重借用语义；struct/tuple/array 旧拒。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R11 | B7-R12 | rustc |
|---|---|---|---|
| JD `vec_push(v,q); *q=7; *v[0]=6` | 允 | **拒**（按值放进 Vec） | 拒（E0382） |
| KF `vec_push(v,q); *q=7; *v[0]` 读 | 允 | **拒** | 拒 |
| KB `vec_set(v,0,q)` / KC `vec_insert(v,0,q)` | 允 | **拒** | 拒（E0382） |
| KE `vec_push(v,q)` 且 q 不再用 | 允 | **拒**（保守；rustc 移动允） | 允 |
| LA `vec_push(v, sv.v[0])` / LB `vec_push(v, w.r)` | 允 | **拒** | 拒（E0507） |
| KA `vec_push(v,&mut *q); *q=7` | 拒 | 拒（既有） | 拒（E0506 类） |
| KD `vec_push(v,&mut *q); *v[0]=6`（q 不再用） | 允 | **允** | 允 |
| LD `vec_push(v,&mut z1)` | 允 | **允** | 允 |
| LC `g(q); g(q); *q=7` | 允 | **允** | 允（隐式重借用） |
| JA/JB/JC `WR(q)`/`(q,..)`/`[q,..]` | 拒 | 拒（既有） | 拒 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r12.json`；binary sha `6579B54E…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R28/B7-R1..R11 回归 | 通过 | **通过**（borrow 82/82；16 套件全绿） | — |

## 4. 测试
- 新增 `mut_ref_pushed_into_vec_rejected`（**7 拒 + 3 允**）：JD、KF、KB、KC、KE、LA、LB → 拒（`按值放进 Vec`）；KD、LD、LC → 允。
- `borrow_soundness` 81→**82**；总测试 1813→**1814**（1818 tests / 6 ignored / 1812 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 82/82；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 3、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5、`checks vec_` 38 全过；`clippy --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1818/6/1812/1814；`-CheckOnly` OK（B2 82、`checks` 406 同步）；`manifest.tests=1814`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `04:46:46–04:59:04`（737.8s ≈12.3min；exit 0；1814 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `58e81805`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R12 只跑 CI。
- CI：**`36e07f32` CI run 51666004106 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-56 候选（B7-R12）、IR-55 候选（B7-R11）、IR-54 候选（B7-R10）、IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R12 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 保守：`vec_push(v, q)` 且 q 之后不用（KE；rustc 移动允）一律拒；可用 `&mut *q` 重借用（KD 允）。
- 未改/未覆盖：`vec_extend`（源为 Vec 非 &mut）、`box_new(q)`（Box<&mut> 不支持）、`hashmap_insert`（值 i64）；struct/tuple/array 字面量旧拒；`&&mut` 嵌套语法不支持；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop）。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
