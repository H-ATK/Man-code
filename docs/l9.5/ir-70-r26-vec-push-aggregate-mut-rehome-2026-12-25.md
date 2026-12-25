# B7-R26（新发现 P0 候选，暂记 **IR-70 候选**，待 Lead 登记/P30 复核）：`vec_push(p, v)` 把含 `&mut` 的聚合/嵌套 Vec 搬进 Vec p 时元素事实未重挂（2026-12-25）

> **状态**：实现/测试完成；门/CI 回填 §5；**IR-63/64/65/66/67 → CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-68 候选（R24）**、**IR-69 候选（R25）**；**IR-70 候选（B7-R26）：`f2c2bc48` 提交/门 865.8s/1828/CI `51782728167` success/回填；待 Lead 登记与 P30 复核（不自行定号/不自行关闭；P0 不 waiver；v43 67/OPEN 7；closed 52；FIXED 4/PARTIAL 4；P0 29/26 闭）**；**R26 未 clean/未独立复核**；R27 待；**D206 恢复**（B7 R26–R40；R24–R28 → P30）；D178 C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R26 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1827→1828**；`borrow_soundness` 95→**96**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B7-R26；R25 `d8245cf9` 代码；rustc 1.100.1 拒）
```man
struct WRV { v: Vec<&mut i64> }
let mut z1: i64 = 3i64
let mut v: Vec<&mut i64> = vec_new()
vec_push(v, &mut z1)
let mut p: Vec<WRV> = vec_new()
vec_push(p, WRV(v))       // 含 &mut 的聚合搬进 Vec p（C3）；或 Vec<Vec<&mut i64>>（C1）
z1 = 5i64                 // p 之后仍用 → rustc E0506；旧 exit 0（FN）
vec_push(p, WRV(v2))
```
- **C1** `Vec<Vec<&mut i64>>`：`vec_push(v,&mut z1); vec_push(p,v); z1=5; vec_push(p,v2)`（p 之后仍用）→ 旧 exit 0（FN；E0506）。
- **C3** `Vec<WRV>`：`vec_push(p, WRV(v)); z1=5; 再 vec_push(p, WRV(v2))` → 旧 exit 0（FN；E0506）。
- 根因：`vec_push(p, v)` 把含 &mut 的聚合/Vec 搬进 p；元素事实 holder 仍在 `v`（或 `WRV` 临时），移动后随 v 结束，p 未继承（R23/R24 重挂只覆盖 `Use`/`Aggregate`/`EnumPayload`，未覆盖 `Rvalue::VecPush` 的 value 源）。
- **保持**：C4 `Vec<WR>`（`WR{r:&mut i64}`）入 Vec 后 z1=5 while p live 拒（R2 既有元素事实）；B2/B3 `O2(WRV(v))` + `vec_get(o.w.v,..)` 拒（R24/R25 既有）；B9 保持拒。
- **允许（Rust 允；不得误报）**：A2 `Vec<Vec>` p 未使用后 `z1=5`；C7 `Vec<WR>` p 未使用；D1 `Vec<Vec>` p 在 z1 写前已死（两次 push 后）；D2 `Vec<WRV>` p 未使用；A4 `O2(WRV)` 未使用；B7 `EO::A(O2(WRV))` 取 w 未使用后 `z1=5`。
- **不支持（记录）**：C6 `vec_get(p,0)`（`Vec<Vec<&mut>>` 元素非 Copy）→ 报「元素不是 Copy」；非本轮范围。

## 2. 修（`crates/l-borrow/src/check.rs`）
- R23 moved/derived 扫描新增 **`Rvalue::VecPush { vec, value }`**：容器 `vec` 为空投影且为 Vec 时，取 value 源集合（`moved[arg]∪{arg}`；arg 为 `Vec`/含 Vec 聚合局部），把 holder ∈ 源集合的事实改挂到容器 p（`ancestors.push(old)`；`derived.insert(p)`；重算 `holder_base[p]`；`moved[p]` 并入源）。
- p 在写点不再活跃（未使用/已死）→ 事实随 p NLL 释放（A2/C7/D1/D2 允，与 Rust 一致）；`Vec<WR>` 由 R2 既有元素事实保持。
**不改**：R1–R25 既有语义；`Vec<WR>`/`O2(WRV)` 行为；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R25 | B7-R26 | rustc |
|---|---|---|---|
| C1 `Vec<Vec<&mut>>` push；z1=5；p 仍用 | 允（FN） | **拒**（无法写入 z1） | E0506 |
| C3 `Vec<WRV>` push；z1=5；p 仍用 | 允（FN） | **拒**（无法写入 z1） | E0506 |
| C4 `Vec<WR>` push；z1=5；p 仍用 | 拒 | 拒（保持） | E0506 |
| B3 `O2(WRV)` + vec_get q；z1=5 | 拒 | 拒（保持） | E0506 |
| A2 `Vec<Vec>` p 未使用后 z1=5；C7 `Vec<WR>` p 未使用 | 允 | **允** | 允 |
| D1 `Vec<Vec>` p 在 z1 前已死；D2 `Vec<WRV>` p 未使用 | 允 | **允** | 允 |
| A4 `O2(WRV)` 未使用；B7 `EO::A(O2(WRV))` 取 w 未使用 | 允 | **允** | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r26.json`；binary sha `B4A2197B…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `vec_push_aggregate_containing_mut_alias_rejected`（**4 拒 + 4 允**）：C1/C3/C4/B3 拒；A2/C7/D1/D2 允。
- `borrow_soundness` 95→**96**；总测试 1827→**1828**（1832/6/1826/1828）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 96/96；`checks ref` 32/`vec_` 38；16 套件全绿；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 96/checks 406）。
- 探针：`%TEMP%\b7r26-probe`（A1–A7、B1–B9、C1–C7、D1–D2）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `19:54:01–20:08:32`（865.8s ≈14.4min；exit 0；1828 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `599c05a4`；窗内无提交（HEAD 恒定）；B7-R26 只跑 CI。
- CI：**`f2c2bc48` CI run `51782728167` = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；**R26 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`；D121–D138 发布冻结）；无发布；P0 不 waiver；L2。
- **IR-63/64/65/66/67 → CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-68 候选（R24）**、**IR-69 候选（R25）**、**IR-70 候选（R26 收口；verify/P30 待）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **D206 恢复**；**D214** P29 落库；**D178** C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R26 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- R26 只补 **`vec_push` 把含 &mut 的聚合/嵌套 Vec 搬进 Vec**（C1/C3）；`Vec<WR>`/O2 保持既有；直接下标/vec_get 由 R23–R25 既有。
- C6 `vec_get(p,0)` 对 `Vec<Vec<&mut>>` 报元素非 Copy → 不支持；更深嵌套（`Vec<Vec<WRV>>` 等）未枚举；`Vec` 元素为 tuple/array 含 &mut 未逐一探测。
- Q11（R25）多余 `&mut y` 自冲突诊断未改；Q3/Q5 等保持；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2；**R26 未独立复核**。
