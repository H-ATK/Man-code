# B7-R25（新发现 P0 候选，暂记 **IR-69 候选**，待 Lead 登记/P30 复核）：枚举 payload 派生的嵌套 `WRV` + `vec_get` 元素引用事实代理（R24 残留 S2b/Q1 修复）（2026-12-25）

> **状态**：实现/测试完成；门/CI 回填 §5；**IR-63/64/65/66/67 → CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-68 候选（R24；待 Lead 登记/P30）**；**IR-69 候选（B7-R25）：`d8245cf9` 提交/门 819.1s/1827/CI `51778422827` success/回填；待 Lead 登记与 P30 复核（不自行定号/不自行关闭；P0 不 waiver；v43 67/OPEN 7；closed 52；FIXED 4/PARTIAL 4；P0 29/26 闭）**；**R25 未 clean/未独立复核**；R26 待；**D206 恢复**（B7 R25–R40；R24–R28 → P30）；D178 C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R25 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1826→1827**；`borrow_soundness` 94→**95**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B7-R25；R24 `b5a4e039` 代码；补齐 R24 残留 **S2b**；rustc 1.100.1 拒）
```man
enum EW3 { A(WRV), B(WRV) }        // WRV { v: Vec<&mut i64> }
let e: EW3 = EW3::A(WRV(v))        // v 已 vec_push(&mut z1), vec_push(&mut z2)
let mut w = match e { EW3::A(w) => w, EW3::B(w) => w }
let q: &mut i64 = &mut *vec_get(w.v, 1usize)   // R24 只把 q 事实 root 改挂 w；元素基未建
z1 = 5i64                          // Q1：q 活（且随后 *q=7）→ rustc E0506；旧 exit 0（FN）
```
- **Q1**（R24 残留 S2b）`q=vec_get(w.v,1); z1=5; *q=7`（写**兄弟根** while q live）→ 旧 exit 0（FN；E0506）。
- **Q2** `q=vec_get(w.v,0); z1=5; *q=7`（写**同元素根** while q live）→ 旧 exit 0（FN；E0506）。
- **Q7** `q=vec_get(w.v,1); z2=5; *q=7`（写**所借元素根** while q live）→ 旧 exit 0（FN；E0506）。
- 根因：`vec_get(w.v,i)` 临时根（`vecget_dyn_origin`）容器=派生聚合 w、扫描快照为空 → R24 只把 q 事实 root 改挂 w（祖先 [w]）；写元素根 z1/z2 时 q 事实 root=w 不命中；w 的根事实（holder=w root z1/z2）在 q 借用期间因 w 不再活跃被 NLL 释放。
- **保持/回归**：Q11 `q=vec_get(w.v,0); vec_push(w.v,&mut y); *q=7` 拒（保持；**额外出现一条 `&mut y` 自冲突诊断**——保守方向；不宣称诊断精简）；Q3 直接 `WRV(v)`、Q5 `O2(WRV(v))` 拒（R24 已拒）；Q4 直接 push 拒。
- **允许（Rust 允；不得误报）**：Q6/Q10 `q=vec_get(w.v,1); *q=7; z1=5`（q 死）；Q9 仅 `*q=7`；S4 `w` 未使用后 `z1=5`；Q13 `q=vec_get(w.v,0); *q=7; z2=5`（q 死、z2 无关）。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. 在 R24 的 `vecget` 后处理处，按容器 w 的当前元素根（`holder==w` 且 `root!=w` 的事实 root；**仅多元素根**）为 q 追加**代理事实**：`root=z1/z2`、`holder=q`、`ancestors` 含 w、`path=[]`，并登记到 q 所在 `stmt_new`（运行期随 q 活跃/结束）。
2. 单元素根（无歧义）不建代理——R23 第二段已把 q 事实 root 从 w 改挂到该根；避免重复事实导致 `&mut y` 多余自冲突（R25 试跑发现并收窄 `rs.len() > 1`）。
**不改**：R1–R24 既有语义；`*q` 仍允（多持有者事实）；`vec_push(w.v)` 仍拒；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R24 | B7-R25 | rustc |
|---|---|---|---|
| Q1 `q=vec_get(w.v,1); z1=5; *q=7`（兄弟根） | 允（FN） | **拒**（无法写入 z1） | E0506 |
| Q2 `q=vec_get(w.v,0); z1=5; *q=7`（同元素根） | 允（FN） | **拒**（无法写入 z1） | E0506 |
| Q7 `q=vec_get(w.v,1); z2=5; *q=7`（所借元素根） | 允（FN） | **拒**（无法写入 z2） | E0506 |
| Q11 `q=vec_get(w.v,0); vec_push(w.v,&mut y)` | 拒 | 拒（保持；含额外 `&mut y` 自冲突诊断） | E0499 |
| Q6/Q10 `*q=7; z1=5`（q 死） | 允 | **允** | 允 |
| Q9 仅 `*q=7`；Q13 `*q=7` 后 z2=5 | 允 | **允** | 允 |
| Q3 直接 `WRV(v)`、Q5 `O2(WRV(v))`、Q4 直接 push | 拒 | 拒（保持） | — |
| S4 `w` 未使用后 `z1=5` | 允 | **允** | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r25.json`；binary sha `7F9F2CD5…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `enum_payload_nested_wrv_vecget_root_write_rejected`（**4 拒 + 4 允**）：Q1/Q2/Q7/Q11 拒；Q9/Q10/S4/Q13 允。
- `borrow_soundness` 94→**95**；总测试 1826→**1827**（1831/6/1825/1827）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 95/95；`checks ref` 32/`vec_` 38；16 套件全绿；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 95/checks 406）。
- 探针：`%TEMP%\b7r25-probe`（Q1–Q13）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `19:18:32–19:32:11`（819.1s ≈13.7min；exit 0；1827 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `d3a95651`；窗内无提交（HEAD 恒定）；B7-R25 只跑 CI。
- CI：**`d8245cf9` CI run `51778422827` = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；**R25 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`；D121–D138 发布冻结）；无发布；P0 不 waiver；L2。
- **IR-63/64/65/66/67 → CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-68 候选（R24）**、**IR-69 候选（R25；`d8245cf9` 门 819.1s/1827/CI `51778422827` success/回填；待 Lead 登记/P30）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **D206 恢复**；**D214** P29 落库；**D178** C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R25 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- R25 只补**枚举 payload 派生 WRV 的多元素根代理**（Q1/Q2/Q7）；R24 残留 S2b 由此修复；直接 WRV/O2 保持 R24 行为；`*q`/q 死/未使用 w 允许与 Rust 一致。
- Q11 仍拒但**多一条 `&mut y` 自冲突诊断**（BTreeMap 排序后可能先显示）；保守方向，记录为提示质量待优化。
- 其它 `vec_get` 元素映射/动态下标/多字段嵌套未全枚举；`match` 臂块/`if` 表达式语法不支持；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2；**R25 未独立复核**。
