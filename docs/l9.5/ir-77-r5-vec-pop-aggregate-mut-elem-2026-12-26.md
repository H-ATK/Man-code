# B8-R5（新发现 P0 候选，暂记 **IR-77**，待 Lead 登记/P30 复核）：聚合元素（`Vec<WR>`/`Vec<WR2>`）pop/remove 取出的含 `&mut` 聚合未建事实——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）候选**；**IR-77 候选（B8-R5；`7688170a` 提交/门 931.7s/1836/CI `51874835028` success/回填；待 Lead 登记与 P30 复核；不自行定号/不自行关闭；P0 不 waiver）**；**B8-R5 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R5 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1835→1836**；`borrow_soundness` 103→**104**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B8-R5；B8-R4 `b46e6ca6` 代码；rustc 1.100.1 拒 E0506）
```man
let mut v: Vec<WR> = vec_new()
vec_push(v, WR(&mut z1))
let w: WR = vec_pop(v)      // w 取得 WR（内含 &mut z1）；v 不再持有
z1 = 5i64                   // P1：w 仍使用（*w.r=7）→ rustc E0506；旧 exit 0（FN）
*w.r = 7i64
```
- **P1** `Vec<WR>` pop 后 `z1=5; *w.r=7` → 旧 exit 0（FN；E0506）。
- **P4** `w=pop; let q=&mut *w.r; z1=5; *q=7` → 旧 exit 0（FN；E0506）。
- **P5** `Vec<WR2>`（双根）pop 后 `z2=5; *w.r=7` → 旧 exit 0（FN；E0506）。
- **P6** `let w0=WR(&mut z1); push(v,w0); w=pop; z1=5; *w.r=7` → 旧 exit 0（FN；E0506）。
- **P7** `let w:WR=vec_remove(v,0); z1=5; *w.r=7` → 旧 exit 0（FN；E0506）。
- 根因：R4 只追 `Vec<&mut T>` 的 `&mut` 引用元素；`Vec<WR>`/`Vec<WR2>` 聚合元素经 `vec_push` 的聚合值无 `ref_bases` → 栈清空；pop/remove 取出后 w 无根事实；`&mut *w.r` 重借用因无 `holder_base[w]` 无法改挂根 z1。
- **保持/允许（rustc 允；不得误报）**：P2 `*w.r=7; z1=5`；P3 `w=pop; z1=5`（w 未用）；A1 读 `*w.r` 后写根；A2 pop 后 push 其它 WR、用 w；A3 写无关 z2、用 w。
- **边界（诚实）**：`Vec<Vec<&mut>>` 等嵌套容器元素不追；Vec 元素事实「容器未再用即释放」等既有近似（R4）；动态下标 remove 保守多基；非直线/循环清栈。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. `agg_roots_scan`：含 &mut 非 Vec 聚合构造根表（`WR(&mut z1)`→[z1]；`WR2`→[z1,z2]；字段 ref 基 `ref_bases` + 内层聚合递归）；`VecPush` 压栈时聚合值回退到 `agg_roots_scan`。
2. `q_tracked` 扩到「`&mut` 引用 或 含 `&mut` 非 Vec 聚合」→ `vec_pop_roots` 记录；为 w 建 `holder=w` 的根事实（多根 WR2 建多条）；`holder_base[w]` 单根=基/多根=歧义。
3. `agg_pop_base` 预计算并在 R26 重借用解析（`field_base`/`holder_base` 之后）回退 → `&mut *w.r` 改挂根 z1 + 祖先 [w]（P4 拒）；`*w.r` 写按新事实/基（P2 允）。
**不改**：R1–R29/B8-R1..R4 既有语义；`Vec<&mut T>` 引用元素路径（R4）；Vec 元素 NLL 近似；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R4 | B8-R5 | rustc |
|---|---|---|---|
| P1 `Vec<WR>` pop 后 `z1=5; *w.r=7` | 允（FN） | **拒**（`无法写入 z1：它正被 &mut w 借用`） | E0506 |
| P4 pop 后 `q=&mut *w.r; z1=5` | 允（FN） | **拒** | E0506 |
| P5 `Vec<WR2>` pop 后 z2=5 | 允（FN） | **拒** | E0506 |
| P6 局部 w0→push→pop 后 z1=5 | 允（FN） | **拒** | E0506 |
| P7 `vec_remove` 取 WR 后 z1=5 | 允（FN） | **拒** | E0506 |
| P2/P3/A1/A2/A3（用后写根/w 未用/读后写/push 其它/无关根） | 允 | **允** | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r5.json`；binary sha `DECDCF66…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `vec_pop_remove_aggregate_mut_elem_rejected`（**4 拒 + 4 允**）：P1/P4/P5/P7 拒；A1/A2/A3/P3 允（P6 由探针验证拒；P2 探针）。
- `borrow_soundness` 103→**104**；总测试 1835→**1836**（1840/6/1834/1836）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 104/104；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 104/checks 406）。
- 探针：`%TEMP%\b8r5-probe`（P1–P7、A1–A4）；rustc 对照 `%TEMP%\b8r5-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `09:03:37–09:19:12`（931.7s ≈15.5min；exit 0；1836 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `7688170a`；门期间无提交（HEAD 恒定）；B8-R5 只跑 CI。
- CI：**`7688170a` CI run `51874835028` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R5 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）候选**；**IR-77 候选（B8-R5）待 Lead 登记/P30**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R5 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R5 只追 **含 &mut 聚合元素**（`Vec<WR>`/`Vec<WR2>`）的 pop/remove/swap_remove（P1/P4/P5/P6/P7）；`Vec<Vec<&mut>>` 等嵌套容器元素不追；`Vec<&mut T>` 引用元素由 R4 覆盖；Vec 元素「容器未再用即释放」等既有近似；动态下标 remove 保守多基；非直线/循环清栈。
- G1/G2（局部/整聚合重赋值后旧借结束；Rust 允、Man 保守拒）旧 FP 未修（R6 候选）；R3 字段重赋值（IR-75）；R28/R2 闭包边界；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R5 未 clean/未独立复核**。
