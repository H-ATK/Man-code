# B8-R10（R27/R1 边界收口——**FN 修复；不新增 P0/IR**）：实参临时 `&mut` 借用活到调用（元素借用的后续实参读取/别名）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §5；**B8 R1–R40 重启（用户 2026-12-25 23:0x；B7 归档 29/40；R24–R28 批待 P30）**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6/R7/R8/R9 为边界收口（FP 修复）；R10 为 R27/R1 边界收口（FN 修复；均不新增 P0/IR）；`4e49337a` 提交/门 943.8s/1841/CI `51893191027` success/回填；B8-R10 未 clean/未独立复核**；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R10 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1840→1841**；`borrow_soundness` 108→**109**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R10；B8-R9 `74af7799` 代码；rustc 1.100.1 对照）
调用实参临时 `&mut` 的借用活到调用返回；`take(&mut a[0], a[0])`（H9）：arg0 临时 `ref mut a[0]` 的事实旧在 tmp 语句末即释放，arg1 读 `a[0]`（或续实参求值语句）看不到借用 → 旧 allow（FN；rustc E0503）。数组/Vec 下标按整容器借用（`&mut a[0]` 与读 `a[1]`、`&mut *vec_get(v,0)` 与读 `*vec_get(v,1)` 均拒；rustc 同）：
```man
let mut a: [i64; 2] = [1i64, 2i64]
let r: i64 = take(&mut a[0], a[0])   // N1：arg0 &mut a[0] 活到调用；arg1 读 a[0] → rustc E0503；旧 allow（FN）
```
- **FN（旧 allow；rustc 拒）**：N1 `take(&mut a[0], a[0])`；N2 `take(&mut a[0], a[1])`；N3 `take(&mut s.a[0], s.a[0])`；N5 `take(&mut a[0], a[0]+a[1])`（add 溢出检查把 call 放后续块）；N6 `take(&mut *vec_get(sv.v,0), *vec_get(sv.v,0))`；N7 `take(&mut *vec_get(v,0), *vec_get(v,1))`。
- **已拒（保持；rustc 拒）**：N4 `two(&mut a[0],&mut a[1])`（E0499）；N8 `two(&mut *vec_get(v,0),&mut *vec_get(v,1))`（E0499）。
- **允许（保持/确认；rustc 允）**：A1 `let q=&mut a[0]; let x=*q; *q=7`（经 q）；A2 `take(&mut s.a, s.b)`（不同字段）；A3 不同根；A4 `two(&mut s.a,&mut s.b)`；R8 N1a/N1c/N1j/M7；R9 M1/M1b/M1g/C3；`p.bump(p.b)`；`take(a,*a)`（直接参数）；`f(r,r)` 共享重借用两次（P1/P15）；`f(r,*r)`。
- 根因：① tmp 引用事实按语句作用域释放 → 后续实参求值看不到；② 实参两两/逐实参检查未按「更后实参 / 两阶段接收者 / 直接参数 / 共享重借用」次序排除临时事实；③ `中间引用` 检查对兼容共享重借用过严（`f(r,r)` 内 `&*r` 两次）。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **预扫描**：`tmp = ref ...`（holder 名 `tmp`）跨块按块序首次使用为 `Call` 的 arg j → 该 tmp 事实保留到调用语句末（`arg_tmp_keep`/`call_arg_tmps`）；tmp 语句末不释放，调用语句末释放。后续实参求值语句即可见借用（N1/N2/N3/N5/N6/N7）。
2. **Call 臂逐实参 `call_state`**：排除「更后实参」的临时事实（`taj > ai`）；方法接收者 arg0 对后续非引用读（`p.bump(p.b)`）；直接引用参数（`take(a,*a)`）；共享重借用临时 + 非引用读（`f(r,*r)`/`f(r,r)`）；独占临时不豁免。
3. **`中间引用` 检查**：兼容共享重借用可共存（`f(r,r)` 内 `&*r` 两次 / `apply_sh` 参数 r 临时借 root=r）；独占重借用（`&mut *r0` twice / 与共享冲突）仍拒。
**不改**：R1–R29/B8-R1..R9 既有语义；R8 读穿引用剥离；R9 新事实 defer；R28/R2 闭包；R6 重赋值；R3/R4/R5 容器；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R9 | B8-R10 | rustc |
|---|---|---|---|
| N1 `take(&mut a[0], a[0])` | 允（FN） | **拒** | E0503 |
| N2 `take(&mut a[0], a[1])` | 允（FN） | **拒** | E0503 |
| N3 `take(&mut s.a[0], s.a[0])` | 允（FN） | **拒** | E0503 |
| N5 `take(&mut a[0], a[0]+a[1])` | 允（FN） | **拒** | E0503 |
| N6 `take(&mut *vec_get(sv.v,0), *vec_get(sv.v,0))` | 允（FN） | **拒** | E0502 |
| N7 `take(&mut *vec_get(v,0), *vec_get(v,1))` | 允（FN） | **拒** | E0502 |
| N4/N8 两 mut 兄弟元素 | 拒 | 拒（保持） | E0499 |
| A1 经 q 读写；A2 不同字段；A3 不同根；A4 两 mut 不同字段 | 允 | **允**（确认） | 允 |
| R8/R9 全部用例；`p.bump(p.b)`；`take(a,*a)`；`f(r,r)`；`f(r,*r)` | 允/拒 | 保持 | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r10.json`；binary sha `959BBDD2…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `call_arg_element_borrow_alias_rejected`（**4 允 + 6 拒**）：A1–A4 允；N1/N2/N4/N5/N6/N8 拒。
- `borrow_soundness` 108→**109**；总测试 1840→**1841**（1845/6/1839/1841）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 109/109；`method_receiver` 9/9；`nll_driver` 3/3；`closure_owned_capture` 7/7；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 109/checks 406）。
- 探针：`%TEMP%\b8r10-probe`（N1–N9、A1–A4、reborrow2/3、fnptr1/2/rr）；rustc 对照 `%TEMP%\b8r10-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `11:54:07–12:09:54`（943.8s ≈15.7min；exit 0；1841 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `4e49337a`；门期间无提交（HEAD 恒定）；B8-R10 只跑 CI。
- CI：**`4e49337a` CI run `51893191027` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R10 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D212/D214）**；**IR-68（R24）/IR-69（R25）/IR-70（R26）/IR-71（R27）/IR-72（R28）/IR-73（B8-R1）/IR-74（B8-R2）/IR-75（B8-R3）/IR-76（B8-R4）/IR-77（B8-R5）候选**；**R6/R7/R8/R9/R10 为边界收口（不新增 P0/IR）**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **B8 R1–R40 重启**（用户 2026-12-25 23:0x；scheduled tasks 0；B7 归档 29/40；R24–R28 批待 P30）；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R10 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R10 修 **实参临时 `&mut` 借用活到调用** 的 N1/N2/N3/N5/N6/N7 FN（数组/Vec 元素借用 + 后续实参读/别名；rustc 拒）；数组/Vec 下标按整容器借用（与 rustc 同）；A1–A4 允；N4/N8 保持拒；`p.bump(p.b)`、`take(a,*a)`、`f(r,r)`、`f(r,*r)` 保持允；仅 tmp 引用临时作实参时保留到调用；临时经非 Call 先用/逃逸 → 不保留（保守）；跨块按块序首次使用近似；循环/分支内实参求值保守；R8/R9 语义保持；R28/R2 闭包边界；R6 重赋值；R3/R4/R5 容器；R1 数组元素路径精度；含 &mut 的 Vec 聚合/共享聚合等既有边界不变；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R10 未 clean/未独立复核**。
