# GL-04c M1 spike S1 探针（B14-R5）：直接函数项 vs fn 指针 var vs 闭包 vs extern 的 HIR 可区分性

> 只读调查；不改核心/不实现 call_once；B14-R5（2026-12-28）；Binary `AADCC60594F1B8FA`（B13 终稿）沿用；无付费；不称安全。

| 文件 | 内容 | --check | --run |
|---|---|---|---|
| S1a_direct_item.man | `apply(add, 3)` 直接函数项 | OK | 4 |
| S1b_fnptr_var.man | `let g: fn(i64)->i64 = add; apply(g, 3)` | OK | 4 |
| S1c_closure_var.man | `let c = |x: i64| -> i64 { return x + 2i64 }`; `apply(c, 3)` | OK | 5 |
| S1d_closure_direct.man | `apply(|x: i64| -> i64 { return x + 2i64 }, 3)` | OK | 5 |
| S1e_extern_fnval.man | `let e: fn(i32) = exit`; `take_exit(e)` | OK | 1 |
| S1f_extern_direct.man | `take_exit(exit)`（extern 声明函数项） | OK | 1 |
| S1g_closure_call.man | `let c = ...; c(3)`（闭包直接调用） | OK | 5 |

## 关键点
- 直接函数项与 fn 指针变量在**类型上相同**（fn 指针类型），MIR 里 apply 内部一律 `call (copy _0)(copy _1)`（都是间接 MIR）；**可区分性只在 HIR 实参表达式层**：直接函数项 → `HirExprKind::FnRef(FnId)`；fn 指针 var / 闭包 var → `Local`；闭包字面量 → `Closure {..}`；间接调用 → `Callee::Indirect{callee}`。
- extern 声明函数传给 fn 参数也可编译（S1e/S1f）→ 若 `call_once` 只查 `FnRef` 还不够，需同时按 `HirFn.is_decl == true`（+ abi）拒绝 extern 声明。
- 闭包字面量语法需显式返回类型 `|x: i64| -> i64 { ... }`（否则 E-PARSE-TYPE / E-PARSE-TOKEN）；闭包可传给 `fn(i64) -> i64` 形参（S1c/S1d 均 run 5）。
- 结论见 `docs/l9.5/gl-04c-m1-spike-s1-fn-item-2026-12-28.md`：**S1 条件通过**（需 HIR 层检查 `FnRef(FnId)` + `!is_decl`；非类型层/非 MIR 层）。
