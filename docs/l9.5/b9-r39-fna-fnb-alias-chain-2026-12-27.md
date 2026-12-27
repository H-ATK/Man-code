# B9-R39（P36c）——D344/D345 残留 FN 修复（FnA 内层闭包两次；FnB 别名链后嵌套；闭包体内可消费 cap 使用计数 + 别名/嵌套合并不动点）；FN-OPEN 0（待 verify）——2026-12-27

> **状态（R39，2026-12-27 16:5x）**：D320 三波（P36a=R31–R32；P36b=R33–R36；P36c=R37–R40）；**D344/D345（矩阵 2F `814ea1de`）**：R38 仍残留 FN（A43 同族；IR-83 同族；真实运行时别名）——**FnA**：外层闭包内调用同一可消费内层闭包两次；**FnB**：闭包别名链后嵌套（`let g=|| f(); let x=g; let h=|| x(); h(); h()`）；`--run` `a0=33 a1=33 b1=99`；Rust E0382；预存 R37–R38；**不新开 IR/P0 族；IR-83 OPEN；P0 不 waiver；R39/R40 必修**；**R38 声明「FN-OPEN 0」更正为 FN-OPEN≥2**；**R39 修复**；**R39 未 clean（CI 账单阻塞 D321；波内）**；**P36b 不 clean**；**D340 矩阵 2E `907f0b9e`**（A40 族保守 FP 冻结）；**D342 verify R37 `014574e8`**（28/28）；**D339 R37 收口**；**D321/D324：CI 账单阻塞（最后成功 R31）；R32 未 clean；P36a 阻塞**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 38/40 → R39 收口后 39/40（最后 1 轮：R40 final）**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. R39 修复（`crates/l-borrow/src/check.rs` R39）
- **FnA（D344；R38 允/Rust E0382；真实运行时别名）**：`let f = || take_w2(sa.w); let g = || { let a = f(); let b = f(); a+b }; g()`（`vec_push(vv, sa.w)` 版同，`--run` `a0=33 a1=33 b1=99`）；外层闭包体调用同一可消费内层闭包两次；此前 g 只按“体使用 cap”记为可消费（用于外层使用计数），但**体内部**对 cap 闭包的使用未计数；g 只调用一次 → 允。
- **FnB（D344）**：`let f = || take_w2(sa.w); let g = || f(); let x = g; let h = || x(); h(); h()`；三层别名链同；`h(); x()`（x 已移入 h 后调用，Rust E0382）；R38 别名传播在嵌套不动点**之前**执行：`let x=g` 时 g 尚未因“调用 f”变可消费 → x 未传播 → h 未可消费 → h 两次允。
- **修**：
  1. **闭包体内捕获闭包**：`f.name.starts_with("__closure")` 时，env cap 载入（`_1 = _0.*.capK`）且局部类型为 Closure 的局部（及其 `let x=f` 别名）→ 加入可消费候选；使用 >1 次或循环块 → 拒（E-BORROW-CONFLICT）。循环块按“块可回到自身”判定：`while i<1 { return f() }` 的 return 块无回边 → 非循环块（P4 允）。
  2. **别名传播与嵌套不动点合并迭代**：`while changed` 循环内先做 `_g=copy _f` 别名传播，再做 cinfo（env 字段源为可消费闭包 ⇒ 外层可消费）；直至不动点。`let x=g` 的 g 本轮才可消费 → x → h 可消费 → h 两次拒。
- **验证（R39 构建；binary mtime 16:40；sha `38F9CDF4C3E88A87`）**：
  - **拒**：FnA（take_w2/vec_push 版）；FnB（两次/三层）；`h(); x()`；P1 内层 f 循环；P2 内层 f 两次；P5 h 内 g 两次；P6 `let x=f; x(); x()`；M8 `mut f` 两次；M7 `if c { return f() } return f()`（A40 族保守 FP）；M5 重赋值（两闭包同字段）。
  - **允**：chain2_once；chain3_once；P3 内层单次；P4 `while i<1 { return f() }`；P8 只读内层单次+外层两次；P9 `let x=f; x()` 一次。
  - **语言层/非 FN**：M1/M2 `&dyn Fn`（闭包→dyn 不支持）；M3/M4 借用闭包调用（间接调用非 fn 指针）；M6 元组调用（E-RESOLVE-NOT-CALLABLE）。
  - **保守 FP（A47；非 FN）**：`let f=|| sa.w.inner.r.a; let g=|| { let a=f(); let b=f(); a+b }; g()` → 只读内层闭包两次（Rust 允）被拒；与 A40 族同类冻结候选/记录。
  - **Rust 对照**：FnA/FnB/`h();x()` E0382；chain2/chain3 once OK。
- **回归测试**：新增 `fn_once_nested_inner_and_alias_chain_r39`（**6 允 + 8 拒**）；`borrow_soundness` 167→**168**；总测试 **1900**。

## 2. 矩阵更新（R39 版；`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 109 行：`CLOSED 80 / FP 11 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 8`；**FN-OPEN 0（待 R40/P36 终稿 verify）**。
- A45=FnA FIXED R39；A46=FnB FIXED R39；A47=只读内层两次 FP（保守；A40 族）；A48=合法保持 CLOSED R39；A43=FIXED R38；A34/A35/A39=FIXED R37；A29/A26=FIXED；A40 族=保守 FP 冻结（D340）；C23/C23b/A32=FN-DIFF；C12 对齐；HashMap B18/B19=N/A。
- **更正**：R38 报告/矩阵「FN-OPEN 0」不成立（FnA/FnB 残留真实别名，D344）→ R39 修复；R39 起 FN-OPEN 0（待 verify）。
- 探针存档：`docs/l9.5/p36-rust-diff-probes/r39/`（FnA/FnB、P1–P9、M1–M8 + Rust 对照 + README）。

## 3. 验证/证据
- 定向预检（R39 构建；sha `38F9CDF4C3E88A87`）：`borrow_soundness` **168/168**；`closure_owned_capture` 7/7；`checks ref` 32/0；R-12 **11/11**；示例 19 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`）；`real_bench` 通过；17 套件无失败；`l-borrow` 6/6；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1904/6/1898/1900）+ `-CheckOnly` OK（B2 168/checks 406）。
- 计数：总测试 1900；`borrow_soundness` 168；`checks` 406；bins 129；诊断码 102。
- 全量门/CI：D320 波次制——P36c（R37–R40）合 1 波，波末（R40）一次全量门+CI；**CI 仍受 D321 账单阻塞**（最后成功 R31；R32 未 clean）；不跳 CI/不 waiver；R39 未 clean（波内）；**FnA/FnB 修复待 verify 独立复核**；**P36b 不 clean**。

## 4. 边界（诚实）
- **R39**：FnA/FnB 修复 + 回归（6 允+8 拒）；Rust 对照；A47 保守 FP 记录；**R38「FN-OPEN 0」更正为 R39 修复后 FN-OPEN 0（待 verify）**；无其它运行时改动；**冻结 FP 不含 FN**；A16/D10 冻结待 Lead。
- **保守 FP（记录；非 FN）**：A40 族（if/else 各一次、提前返回）；**A47** 只读内层闭包两次；形参闭包/跨函数/更复杂嵌套未覆盖（→R40+ 保守）。
- **IR-83 保持 OPEN（不关闭/不新开）**；**V56 不变**；不预判 v57；不宣称 Rust 等价；**P36a 阻塞**；**P36b 不 clean**；**P36c 进行中（R37–R40；R40 final）**；**Gate-L NOT PASSED；1.0 未完成**；无发布；P0 不 waiver；L2；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不代签/不发布。
