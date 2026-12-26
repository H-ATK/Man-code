# B8-R2（新发现 P0 候选，暂记 **IR-74**，待 Lead 登记/P30 复核）：闭包捕获含 `&mut` 的聚合（`WR`/`O`/`WR2`）后，闭包存活期间写/读被借根未检（2026-12-26）

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）候选**；**IR-74 候选（B8-R2；`b190f221` 提交/门 802.1s/1833/CI `51867036438` success/回填；待 Lead 登记与 P30 复核；不自行定号/不自行关闭；P0 不 waiver）**；**B8-R2 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R2 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1832→1833**；`borrow_soundness` 100→**101**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B8-R2；B8-R1 `d8227738` 代码；rustc 1.100.1 拒 E0506/E0499）
```man
let mut w: WR = WR(&mut z1)
let c = |d: i64| -> i64 { *w.r = 7i64; return d }
z1 = 5i64                 // C1：闭包存活（随后 c(0)）→ rustc E0506；旧 exit 0（FN）
let a = c(0i64)
```
- **C1** `w=WR(&mut z1); c=||*w.r=7; z1=5; c(0)` → 旧 exit 0（FN；E0506）。
- **C2** `w=WR(&mut z1); c=||{ let x=*w.r; x+d }; z1=5; c(0)` → 旧 exit 0（FN；E0506）。
- **C4** 嵌套聚合 `o=O(WR(&mut z1)); c=||*o.w.r=7; z1=5; c(0)` → 旧 exit 0（FN；E0506）。
- **C7** `w=WR(&mut z1); z1=5; c=||*w.r=7; c(0)`（捕获前、聚合定义后写根）→ 旧 exit 0（FN；E0506）。
- **C12** `w=WR(&mut z1); c=||{ z1=5; *w.r=7 }; c(0)`（env 同根：`z1` + `w`）→ 旧 exit 0（FN；E0499）。
- **WR2 多根**：`w=WR2(&mut z1,&mut z2); c=||*w.r=7; z2=5; c(0)` → 旧 exit 0（FN；E0506）；B8-R2 追根集合。
- 根因：R28 的根窗口只对 `&mut` **引用局部** q 求根（`ref_root`）；闭包捕获**含 &mut 的聚合**（`w:WR`/`o:O`/`WR2`）时 `q` 不在 `ref_root` → 直接跳过；env 同根也只查 ref 局部 → C12 漏；q 定义位置只认 `Ref` 语句 → C7 的窗口起点错。
- **保持/允许（Rust 允；不得误报）**：C3 `c(0); z1=5`（调用后写根，NLL）；A4 读闭包调用后写根；A2 `z1=5` 在 `w` 定义前；A3 `w` 未被闭包捕获、调用后写根；C8/C11（捕获后再用 `w`）既有拒保持。
- **拒（新/保持）**：C1/C2/C4/C7/C12；WR2 任一被借根在窗口内写；C8/C11 保持。

## 2. 修（`crates/l-borrow/src/check.rs`，`check_closure_mut_capture`）
1. 聚合根表 `agg_roots: HashMap<u32, Vec<u32>>`：对 `place = Aggregate{ty 含 &mut 且非 Vec}` 收集各字段根（`ref_root` 传递解析 + 内层 `agg_roots` 递归）→ 去重根集合；`WR`/`O`/`WR2` 归一化。
2. env 字段根重复改用 `roots_of`（含聚合）→ 拒（C12：「闭包环境含多个指向同一处的 &mut」）。
3. 捕获的聚合 q：根集合 = `roots_of(q)`；q 定义位置改为 `Ref | Aggregate` 定义语句（C7）；窗口（q 定义后、闭包最后一次使用前）内任一 root 出现在 uses/defs → 拒（C1/C2/C4/C7；WR2 任一）。
**不改**：R1–R29/B8-R1 既有语义；R28 引用局部窗口；R29 间接/闭包形参；两阶段；R12 等；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R1 | B8-R2 | rustc |
|---|---|---|---|
| C1 `w=WR(&mut z1); c=||*w.r=7; z1=5; c(0)` | 允（FN） | **拒** | E0506 |
| C2 `w=WR(&mut z1); c=||读*w.r; z1=5; c(0)` | 允（FN） | **拒** | E0506 |
| C4 `o=O(WR(&mut z1)); c=||*o.w.r=7; z1=5; c(0)` | 允（FN） | **拒** | E0506 |
| C7 `w=WR(&mut z1); z1=5; c=||*w.r=7; c(0)` | 允（FN） | **拒** | E0506 |
| C12 `w=WR(&mut z1); c=||{ z1=5; *w.r=7 }; c(0)` | 允（FN） | **拒**（env 同根） | E0499 |
| WR2 `z2=5` 在闭包存活期 | 允（FN） | **拒**（根 `z1`、`z2`） | E0506 |
| C3 调用后写根；A4 读闭包调用后写；A2 定义前写根；A3 w 未捕获调用后写 | 允 | **允** | 允 |
| C8 `*w.r=8` 在捕获后；C11 `f(w:&mut WR)` 内同样 | 拒 | 拒（保持） | E0499/E0506 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r2.json`；binary sha `AA8E7161…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `closure_captured_aggregate_mut_root_rejected`（**4 拒 + 4 允**）：C1/C2/C4/C7 拒；C3/A4/A2/A3 允（C12、WR2 由探针验证拒）。
- `borrow_soundness` 100→**101**；总测试 1832→**1833**（1837/6/1831/1833）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 101/101；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 101/checks 406）。
- 探针：`%TEMP%\b8r2-probe`（C1–C12、A2–A5）；rustc 对照 `%TEMP%\b8r2-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `07:53:14–08:06:39`（802.1s ≈13.4min；exit 0；1833 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `b190f221`；门期间无提交（HEAD 恒定）；B8-R2 只跑 CI。
- CI：**`b190f221` CI run `51867036438` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R2 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）候选**；**IR-74 候选（B8-R2）待 Lead 登记/P30**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R2 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R2 只追**闭包捕获的含 &mut 聚合**（`WR`/`O`/`WR2` 等非 Vec）根窗口与 env 同根；**含 &mut 的 `Vec<&mut T>` 聚合仍按 R15 排除**（不追根）；**共享聚合**（`&i64` 字段）根写未追；捕获后 `w` 再用由 R15 ③ 既有拒（C8/C11）；闭包逃逸窗口近似（按本地最后使用）；数组元素路径精度既有边界。
- R28 引用局部窗口/R1 边界保持；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）+ 含 &mut 的 Vec 聚合/共享聚合仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R2 未 clean/未独立复核**。
