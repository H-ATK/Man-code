# B7-R28（新发现 P0 候选，暂记 **IR-72 候选**，待 Lead 登记/P30 复核）：闭包捕获 `&mut` 引用局部后，闭包存活期间写/读被借根未检（2026-12-25）

> **状态**：实现/测试完成；门/CI 回填 §5；**IR-63/64/65/66/67 → CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）候选**；**IR-72 候选（B7-R28）：`16162997` 提交/门 939.2s/1830/CI `51794124338` success/回填；待 Lead 登记与 P30 复核（不自行定号/不自行关闭；P0 不 waiver；v43 67/OPEN 7；closed 52；FIXED 4/PARTIAL 4；P0 29/26 闭）**；**R28 未 clean/未独立复核**；R29 待；**D206 恢复**（B7 R28–R40；R24–R28 → P30）；D178 C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R28 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1829→1830**；`borrow_soundness` 97→**98**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B7-R28；R27 `3ac30fc1` 代码；rustc 1.100.1 拒）
```man
let mut z1: i64 = 3i64
let r: &mut i64 = &mut z1
let c = |d: i64| -> i64 { *r = 7i64; return d }
z1 = 5i64                      // N1：闭包存活（随后 c(0)）→ rustc E0506；旧 exit 0（FN）
let a = c(0i64)
```
- **N1/M1** `r` 被闭包捕获；`z1=5` 在 `c(0)` 前 → 旧 exit 0（FN；E0506）。
- **N2/M8** 闭包同时捕获 `z1` 与 `r`（body `z1=5; *r=7`；env 两个 `&mut` 同根）→ 旧 exit 0（FN；E0499）。
- **N14** `let r=&mut z1; z1=5; let c=||*r=7; c(0)`（r 定义后、捕获前写根）→ 旧 exit 0（FN；E0506）。
- **N17** 两级引用 `r2=&mut *r`；闭包捕获 r2；`z1=5` → 旧 exit 0（FN；E0506）。
- **N18** 循环内 `z1=5; c(0)` → 旧 exit 0（FN；E0506）。
- 根因：R15 `check_closure_mut_capture` 只检查「捕获的具名 &mut 局部 q 在捕获后是否再被使用」，不追 **q 的根 z1** 在闭包存活窗口内的写/读；也不检查 env 聚合里两个字段是否同根（N2）。
- **保持**：N6（共享 r + 闭包内写 z1）拒；N7（闭包直接捕获 z1 写根）拒；N10（共享 r + 调用前写根）拒；N13（两个闭包捕获同一 &mut）拒。
- **允许（Rust 允；不得误报）**：N5 闭包未使用后写根（rustc 允）；N9/N9b 调用后写根（NLL）；N8 闭包直接捕获、调用后写根；N12 共享捕获调用后写根；root 在 q 定义前写允。

## 2. 修（`crates/l-borrow/src/check.rs`，`check_closure_mut_capture`）
1. `&mut` 引用局部 → 根映射 `ref_root`（`r = &mut z1`；`r2 = &mut *r` 传递解析到最终根）。
2. env 聚合（含 &mut，非闭包/Vec）字段根重复 → 拒（N2：「闭包环境含多个指向同一处的 &mut」）。
3. 对捕获的 `&mut` 引用局部 q：求闭包本地别名链（`Use` 复制/移动）与**闭包最后一次使用**；窗口（q 定义后、最后使用前）内 root 出现在任何 stmt 的 uses/defs → 拒（N1/N14/N17/N18）。q 定义前/闭包最后使用后写根由 NLL 放行（N5/N9）。
**不改**：R1–R27 既有语义；共享捕获/直接捕获既有拒；N5/N9/N8/N12 允；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R27 | B7-R28 | rustc |
|---|---|---|---|
| N1 `r=&mut z1; c=||*r=7; z1=5; c(0)` | 允（FN） | **拒**（闭包捕获 `r`…根 `z1`） | E0506 |
| N2 闭包同时捕获 z1 与 r | 允（FN） | **拒**（env 两个 &mut 同根） | E0499 |
| N14 `r=&mut z1; z1=5; c=||*r=7; c(0)` | 允（FN） | **拒** | E0506 |
| N17 `r2=&mut *r` 两级；`z1=5` | 允（FN） | **拒** | E0506 |
| N18 循环内 `z1=5; c(0)` | 允（FN） | **拒** | E0506 |
| N5 闭包未使用后写根；N9/N9b 调用后写根；N8 直接捕获调用后写；N12 共享调用后写 | 允 | **允** | 允 |
| N6/N7/N10 共享或直接捕获写根；N13 两闭包同 `&mut` | 拒 | 拒（保持） | E0506/E0499/E0524 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r28.json`；binary sha `7122C080…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `closure_captured_mut_ref_root_write_rejected`（**4 拒 + 4 允**）：N1/N2/N14/N17 拒；N5/N9/N8/N12 允。
- `borrow_soundness` 97→**98**；总测试 1829→**1830**（1834/6/1828/1830）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 98/98；`closure_owned_capture` 7/7；`checks` 406/0/1；16 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 98/checks 406）。
- 探针：`%TEMP%\b7r28-probe`（K1–K10、L1–L9、M1–M8、N1–N18）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `21:26:12–21:41:57`（939.2s ≈15.7min；exit 0；1830 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `ca367533`；窗内无提交（HEAD 恒定）；B7-R28 只跑 CI。
- CI：**`16162997` CI run `51794124338` = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；**R28 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`；D121–D138 发布冻结）；无发布；P0 不 waiver；L2。
- **IR-63/64/65/66/67 → CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）；v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28；`16162997` 门 939.2s/1830/CI `51794124338` success/回填；待 Lead 登记/P30）候选**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **D206 恢复**；**D214** P29 落库；**D178** C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R28 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- R28 只追**闭包捕获的 `&mut` 引用局部**的根（N1/N14/N17/N18）与 **env 同根重复**（N2）；捕获**含 &mut 的聚合**（如 `w: WR`）时根写未追（R15 仍拒 w 再用）；闭包经参数/返回逃逸时窗口按本地最后使用近似（可能少报）；间接/闭包调用的共享重借用近似（R27 记录）；数组元素路径精度既有边界；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2；**R28 未独立复核**。
