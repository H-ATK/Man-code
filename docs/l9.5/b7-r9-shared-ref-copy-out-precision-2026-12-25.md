# B7-R9（精度轮/FP 修复；**无新 P0**）：共享 `&` 引用从含堆聚合/字段复制出来（修 R7/R8 记录的 GE FP）（2026-12-25 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**无新 P0/IR**（修 R7/R8 记录的 GE 共享 `&` 元素复制 FP → 精度项；归并待 Lead/independent）；**IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与复核**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R9 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1810→1811**；`borrow_soundness` 78→**79**；`checks` 406 不变。

## 1. 缺陷（FP；非 FN；R7/R8 记录；rustc 1.100.1 允）
```man
struct SR { v: Vec<&i64> }
let mut sr = SR(vec_new()); vec_push(sr.v, &z1)
let r: &i64 = sr.v[0]   // 旧：「无法移动 `sr.v.ptr.*[…]`：它正被 `&z1` 借用」（GE；rustc 允：&i64 是 Copy）
```
- 根因：`Rvalue::Use` 的读/移动 kind 用**根局部类型** `needs_drop`（`sr` 含 Vec → true → 当移动 Mut）而非**场所类型**（`sr.v[0]` 是 `&i64`，无需 drop → 应 Shared 拷贝读）；`&z1` 元素事实使「移动」检查报冲突。
- 连带：`g(sr.v[0])` 共享引用传参、`&String` 元素复制、字段共享引用 `w.r` 复制同被误伤（GE 族）；`let r: &mut i64 = sv.v[0]`（&mut 复制）由 R7 复制规则拒（保持）。

## 2. 修（`crates/l-borrow/src/check.rs`，+10/-0）
- `Rvalue::Use(place)` 的 kind 选择：根局部 `needs_drop=true` 时，若**场所类型**（`place_ty_of`）是 `Ref`（`&T`/`&mut T`）→ 按 `Shared` 拷贝读（复制引用不是移动聚合）；否则仍 `Mut`；根无需 drop 仍 `Shared`。
- 效果：共享 `&` 元素/字段复制 → 允许（rustc 允）；复制由既有 `&z1` 事实继续跟踪：`let r = sr.v[0]; z1 = 5; *r` 仍拒（`无法写入 z1：它正被 &z1 借用`）；`&mut` 复制仍被 R7/R8 规则拒。
**不改**：R1–R8 语义；`&mut` 复制；`*s` 解引用读（根 `&String` 非 drop → 仍 Shared）；闭包/Box/`init_flow`。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R8 | B7-R9 | rustc |
|---|---|---|---|
| GA `let r: &i64 = sr.v[0]; *r` | 拒（无法移动，FP） | **允** | 允 |
| 两次共享复制 `r = sr.v[0]; s = sr.v[0]` | 拒（FP） | **允** | 允 |
| `let r: &String = sr.v[0]; string_len(*r)` | 拒（FP） | **允** | 允 |
| `g(sr.v[0])` 共享传参 | 拒（FP） | **允** | 允 |
| `w.r` 字段共享引用复制（`w: WS{v:Vec<i64>, r:&i64}`） | 拒（FP） | **允** | 允 |
| GB `let r = sr.v[0]; z1=5; *r` | 拒 | **拒**（`z1` 被 &z1 借用） | 拒 |
| `let r: &mut i64 = sv.v[0]`（DA/DB 等 R7 用例） | 拒 | 拒（R7） | 拒 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r9b.json`；binary sha `FAD0C5F2…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |
| R23–R28/B7-R1..R8 回归 | 通过 | **通过**（borrow 79/79；closure 7/7；dyn_storage 3/3；全部套件绿） | — |

## 4. 测试
- 新增 `shared_ref_copy_out_allowed`（**6 允 + 1 拒**）：共享元素复制、两次复制、`&String`、共享传参、字段共享引用复制 → 允；复制后写根 z1 → 拒。
- `borrow_soundness` 78→**79**；总测试 1810→**1811**（1815 tests / 6 ignored / 1809 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 79/79；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11（首次并行跑瞬时失败，复跑/单跑 11/11）、`box_field_move` 6、`enum_elements` 3、`hashmap` 5、`checks vec_` 38 全过；`clippy --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1815/6/1809/1811；`-CheckOnly` OK（B2 79、`checks` 406 同步）；`manifest.tests=1811`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试2 `03:03:41–03:15:55`（734.7s ≈12.2min；exit 0；1811 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；**尝试1 失败（330s；`cli::doctor_concurrent_runs_ignore_legacy_shared_probe_churn` — 12 并发 `lanc doctor` 探针 churn 测试 2 个子进程 exit≠0；D2/D9 探针并发假失败；单独重跑 3/3 通过、复跑门尝试2 通过 → 环境/并发瞬时 flake，非本轮改动）**；窗口 `eb437f87`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R9 只跑 CI。
- CI：**`1ead6f05` CI run 51651172315 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **无新 P0/IR**；**R7/R8 记录的 GE 共享 `&` 元素复制 FP 已修（精度项；归并待 Lead/independent）**；**IR-53 候选（B7-R8）、IR-52 候选（B7-R7）、IR-48/49/50/51 候选（B7-R1..R4）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R9 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 安全保守允许（rustc 拒、Man 允；r 指向栈上 z1，不指向缓冲区）：`let r = sr.v[0]; vec_push(sr.v, &mut z2)`（HB）、`let r = sr.v[0]; sr.v = sb.v`（HC）；共享引用不发独占别名，安全。
- 未改：HE `*vec_get(sv.v,0)=6` 临时写 while q（FN 候选）、ID `*vec_get` 同元素读 while q、FB 兄弟元素经引用写仍允、KC 保守拒；`&&i64` 嵌套引用类型语法不支持（HE 探针）。
- 短命 `init_flow` 并行跑瞬时失败（exit 101；复跑 11/11 通过；疑本地并发/链接环境，非本轮改动）；门中复核。
- **GAP-03 仍 OPEN**；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
