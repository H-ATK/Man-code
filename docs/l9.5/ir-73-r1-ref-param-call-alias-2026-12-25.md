# B8-R1（新发现 P0 候选，暂记 **IR-73**，待 Lead 登记/P30 复核）：`&mut` 引用参数多实参别名未检（`two(a,a)` / `apply_mut` 内 `f(a,a)`）——2026-12-25

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x「重新开40轮」；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）候选**；**IR-73 候选（B8-R1；`d8227738` 提交/门 937.3s/1832/CI `51802269662` success + `99f4a573` 回填 CI `51804273604` success；待 Lead 登记与 P30 复核；不自行定号/不自行关闭；P0 不 waiver）**；**B8-R1 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1831→1832**；`borrow_soundness` 99→**100**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B8-R1；B7-R29 `8275d8d7` 代码；rustc 1.100.1 拒 E0499）
```man
fn g(a: &mut i64) i64 {
    return two(a, a)          // R1：同一个 &mut 参数 a 传两次 → rustc E0499；旧 exit 0（FN）
}
fn apply_mut(f: fn(&mut i64, &mut i64) -> i64, a: &mut i64) i64 {
    return f(a, a)            // P16：fn 指针 &mut 形参 + 同参数两次 → rustc E0499；旧 exit 0（FN）
}
```
- **R1** `fn g(a:&mut i64){ two(a,a) }` → 旧 exit 0（FN；E0499）。
- **P16** `fn apply_mut(f: fn(&mut i64,&mut i64), a:&mut i64){ f(a,a) }` → 旧 exit 0（FN；E0499；R29 记录残留）。
- 根因：引用参数无 holder 事实（`param_base` 只收录被 `&mut *a`/`&mut a.x` 重借用的参数）；且 `facts.is_empty()` 早退使 `g`/`apply_mut` 等无 `Ref` 事实函数根本不跑运行期调用点检查；调用点实参收集对「无事实的 ref 局部」直接跳过 → 无条目、无冲突。
- **B7-R29 试修失败原因**：只给 ref 局部加直接条目、未区分「直接参数」与「局部 r」、未处理 `*a` 读（`take(a,*a)`/`sh2(a,*a)` Rust 两阶段允）、且未放宽 `facts.is_empty()` 早退 → `take(r,*a)` 误放行 / T1 误报 / 多测试回归；本座收口。
- **保持/允许（Rust 允；不得误报）**：R3 `take(a,*a)`；T1 `sh2(a,*a)`（隐式共享重借用 + 读 `*a`）；R4 `sh(a,a)`（`&mut`→`&` 共享重借用两次）；R10 `two(a,b)`（不同参数）；P15 `apply_sh` 内 `f(r,r)`（fn 指针共享形参）。
- **拒（保持/新增）**：R1 `two(a,a)`；T2 `two(a,&mut *a)`；T3 `let r=&mut *a; two(a,r)`；T4 `let r=&mut *a; take(r,*a)`；P16 `apply_mut` 内 `f(a,a)`。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. `facts.is_empty()` 早退放宽：若函数存在 `Ref`/`Fn`/`Closure` 类型局部或参数，则不早退（平凡无引用函数仍走快路径）。
2. Call 实参收集：
   - 无投影且为 ref 局部：优先 holder 事实（含 param base；此时若为函数参数标 `arg_direct`）；无事实时合成 root=该局部、kind 按 `&mut`/`&` 的条目，**仅函数参数**标 `arg_direct`；
   - 有投影（`*a`/`a.f`/`o.b`）：按根+投影读（Shared）——`*a` 读与显式重借用冲突（T4 拒）；非 ref 局部保持原有读/移动条目；
   - `&mut`→`&` 形参共享重借用覆盖（R29/R27 保持；T1/R4/P15）。
3. 两两判定：`arg_direct` 与后续**非引用读**放行（Rust 两阶段；R3/T1 允）；同根两次直接参数（R1）、直接参数 vs 显式重借用（T2/T3）、局部 r vs 读（T4）仍由 `explain` 拒。
**不改**：R1–R29 既有语义；间接/闭包形参种类（R29）；两阶段接收者（`inherent_*`）；R12 等；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B7-R29 | B8-R1 | rustc |
|---|---|---|---|
| R1 `two(a,a)`（a:&mut 参数） | 允（FN） | **拒**（`&mut a` 与 `&mut a`） | E0499 |
| P16 `apply_mut` 内 `f(a,a)` | 允（FN） | **拒** | E0499 |
| T2 `two(a, &mut *a)` | 拒 | 拒（保持） | E0499 |
| T3 `let r=&mut *a; two(a,r)` | 拒 | 拒（保持） | E0499 |
| T4 `let r=&mut *a; take(r,*a)` | 拒 | 拒（保持） | E0503 |
| R3 `take(a,*a)` | 允 | **允** | 允（两阶段） |
| T1 `sh2(a,*a)` | **拒（FP）** | **允** | 允 |
| R4 `sh(a,a)` | 允 | **允** | 允 |
| R10 `two(a,b)` | 允 | **允** | 允 |
| P15 `apply_sh` 内 `f(r,r)` | 允 | **允** | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r1.json`；binary sha `7928D950…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `ref_param_call_alias_rejected`（**4 拒 + 4 允**）：R1/T2/T3/P16 拒；R3/T1/R4/P15 允（T4 由既有+读条目保持拒；R10 由其他套件/探针验证允）。
- `borrow_soundness` 99→**100**；总测试 1831→**1832**（1836/6/1830/1832）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 100/100；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 100/checks 406）。
- 探针：`%TEMP%\b8r1-probe`（R1/R3/R4/R7/R10/T1–T4/P15/P16 及 `A_*` 干净头对照）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `22:49:05–23:04:50`（937.3s ≈15.6min；exit 0；1832 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `d8227738`；窗内无提交（HEAD 恒定）；B8-R1 只跑 CI。
- CI：**代码 `d8227738` CI run `51802269662` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；**门/回填提交 `99f4a573` CI run `51804273604` = completed/success（4/4；仅 `ci`）**；release 未触发（D121–D138 发布冻结）；**B8-R1 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）候选**；**IR-73 候选（B8-R1）待 Lead 登记/P30**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R1 只修 **`&mut` 引用参数多实参别名**（R1/P16）与 T1 `sh2(a,*a)` FP；**豁免仅限函数参数的直接引用**（局部 `r` 不豁免，T4 拒）；非 ref 参数/捕获聚合/闭包捕获仍按 R28 边界；数组元素路径精度既有边界；`facts.is_empty` 快路径对含引用参数函数不再跳过（性能小；平凡无引用仍快）。
- **R29 残留已收**（R1/P16 → 拒）；R29 的间接/闭包形参种类保持（P1/P3/P9/P13/P15 允；P2/P4/P5/P11/P14 拒）。
- 捕获含 &mut 聚合（`w:WR`）根写未追（R28）；闭包逃逸窗口近似；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R1 未独立复核**。
