# GL-04c M1 spike S1 报告（B14-R5，2026-12-28）——`call_once(&ONCE, init)` 的「直接函数项 vs fn 指针/闭包/extern/间接」HIR 可区分性：**S1 条件通过**（需 HIR 层查 `FnRef(FnId)` + `!is_decl`；非类型层/MIR 层）

> **性质**：**只读 spike 调查**（B14-R5；task-147 的前置 S1；不改核心/不实现 `call_once`/不注册诊断码/不新开 IR/P0）；**不关闭 GL-04c**；**不宣称安全/多核/无数据竞争**；**不预判 v57**；无付费；`docs-only [skip ci]`。
> **状态**：B14 5/40（B14 连续制 D413）；B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）；B10 28/B11 6/B12 1 停；B9 clean 36/40 不变；**GL-04c 🟡 未完成**；**GL-07 CLOSED（F1）**；IR-83 OPEN；Gate-L NOT_PASSED；1.0 未完成；L2；P0 不 waiver；不发布。
> **依据**：`docs/l9.5/gl-04c-minimal-spinlock-once-design-draft-2026-12-27.md` §6（S1 通过标准/失败处理）；binary sha `AADCC60594F1B8FA` 沿用（B13 终稿构建，无核心改动）。

## 1. 问题（S1；23 SS-8）
`call_once(&ONCE, init)` 的 `init` 必须是**直接函数项**；**fn 指针变量、`let f: fn()->T = init`、闭包、`extern` 声明、间接调用** 必须被拒（否则 init 调用图不可分析、ISR/效果契约失效）。S1 问：HIR/类型系统能否区分？

## 2. 结论（S1：**条件通过**）
**能区分，但只能在 HIR 实参表达式层**——必须由 `call_once` 的检查规则检查第 2 个实参的 `HirExprKind`，**不能只看类型，也不能看 MIR**：
- 直接函数项实参 → **`HirExprKind::FnRef(FnId)`**（`crates/l-hir/src/hir.rs:400`；resolve 在 `resolve.rs:3544`/`3977` 产出 `FnRef`）。
- fn 指针变量 / 闭包变量实参 → `HirExprKind::Local(LocalId)`（类型 `TyData::Fn` 或 `TyData::Closure`，见 `l-types/src/lib.rs:204`/`:215`）；闭包字面量实参 → `HirExprKind::Closure { fn_id, env, params, ret }`。
- 间接调用（`f(x)`/闭包调用）在 HIR 里是 `Callee::Indirect { callee }`（`hir.rs:552`），与直接调用 `Callee::Fn(FnId)`（`hir.rs:493`）区分。
- **extern 声明函数也是 `FnRef(FnId)`**（S1f `take_exit(exit)` 编译通过、run 1）→ 还需检查 `HirFn.is_decl == true`（`hir.rs:190`；注释「只声明、没有函数体（extern "C" fn ...）」；另 `abi: Option<String>` 在 `:188`）→ 拒绝 extern。
- **建议实现规则（仅提案；本 spike 未写代码/未注册诊断）**：`call_once` 第 2 实参必须为 `FnRef(fid)`，且 `fns[fid].is_decl == false`（且 `abi.is_none()`）；否则拒绝（诊断名由 task-147/Lead 定；不新开 IR/P0 族）。其余一切（`Local`/`Closure`/`Call`/`MethodCall`/`Lib`/`Indirect`…）拒。`Once<T>`/`SpinLock<T>` 的 T 白名单、`call_once` 参数个数/类型、`once_get` 等按 v2 §4 检查。

## 3. 证据 A：源码表示（l-hir / l-types）
| 项 | 位置 | 事实 |
|---|---|---|
| 直接调用 | `crates/l-hir/src/hir.rs:491-493` | `Callee::Fn(FnId)`（已解析函数） |
| 间接调用 | `crates/l-hir/src/hir.rs:552` | `Callee::Indirect { callee: Box<HirExpr> }`（fn 指针/闭包调用） |
| 函数名当值 | `crates/l-hir/src/hir.rs:400`；`resolve.rs:3544/3977` | `HirExprKind::FnRef(FnId)` |
| 闭包值 | `crates/l-hir/src/hir.rs`（`Closure { fn_id, env, params, ret }`） | 独立 variant |
| extern 声明 | `crates/l-hir/src/hir.rs:187-190` | `is_const`/`abi: Option<String>`/`is_decl: bool`（true=只声明无体） |
| fn 指针类型 | `crates/l-types/src/lib.rs:204` | `TyData::Fn { params, ret }` |
| 闭包类型 | `crates/l-types/src/lib.rs:215` | `TyData::Closure { params, ret, env }`（闭包不可命名） |

## 4. 证据 B：探针（归档 `gl-04c-m1-spike-s1/` S1a–S1g；`--check`/`-O0 --run`/`--emit-mir`；无 `call_once`，用普通 `apply(f: fn(i64) -> i64, x: i64)` 观测现有 HIR 行为）
| 探针 | 写法 | --check | --run 值 | 备注 |
|---|---|---|---|---|
| S1a_direct_item | `apply(add, 3i64)` | OK | **4** | 真直接函数项 |
| S1b_fnptr_var | `let g: fn(i64)->i64 = add; apply(g, 3i64)` | OK | **4** | fn 指针变量（实参 `Local`） |
| S1c_closure_var | `let c = \|x: i64\| -> i64 { return x + 2i64 }; apply(c, 3i64)` | OK | **5** | 闭包可传给 fn 形参（实参 `Local`） |
| S1d_closure_direct | `apply(\|x: i64\| -> i64 { return x + 2i64 }, 3i64)` | OK | **5** | 闭包字面量实参（`Closure`） |
| S1e_extern_fnval | `let e: fn(i32) = exit; take_exit(e)` | OK | **1** | extern 值变量 |
| S1f_extern_direct | `take_exit(exit)` | OK | **1** | extern 直接项也是 `FnRef` → 需 `is_decl` 拒 |
| S1g_closure_call | `let c = ...; c(3i64)` | OK | **5** | 闭包直接调用（`Callee::Indirect`） |

- **MIR 观察（为何不能靠 MIR/类型）**：S1a 与 S1b 的 `apply` 体内均为 `call (copy _0)(copy _1)`（间接调用）；S1a main `call fn#3(copy _2, const 3i64)`、S1b main `call fn#3(copy _1, const 3i64)`——直接项与变量在 MIR 都是 fn 指针值。闭包 S1c/S1d/S1g 也走 `call (copy _…)(…)`。**类型上**：S1a/S1b 实参同为 `fn(i64)->i64`；闭包与 fn 指针在调用点可互操作（S1c/S1d 编译）。→ **只有 HIR 实参表达式 kind 能区分**。
- **闭包语法记录**：闭包字面量需要显式返回类型 `\|x: i64\| -> i64 { ... }`（不带 `->` 报 `E-PARSE-TYPE`/`E-PARSE-TOKEN`）；这影响实现期负例测试写法（闭包负例需用合法闭包语法）。

## 5. 对 S1 通过标准的对照
| 标准 | 结果 |
|---|---|
| 正例（直接函数项）通过 | ✅ S1a 编译/运行（run 4）；`call_once` 实现时可接受 `FnRef(fid)` 且 `!is_decl` |
| 负例 fn 指针 var、`let f: fn()->T = init` | ✅ 可识别（`Local`）；实现时须拒（S1b） |
| 闭包 | ✅ 可识别（闭包 var=`Local`；字面量=`Closure`）；实现时须拒（S1c/S1d） |
| `extern` | ✅ 可识别（`FnRef` + `HirFn.is_decl==true`）；实现时须拒（S1f）；S1e 变量亦拒 |
| 间接 | ✅ `Callee::Indirect`（S1g 等）；实现时须拒 |
| HIR/类型表示证据 | ✅ §3 源码位置 + §4 探针/MIR |
| 测试草案（实现时落） | 见 §6 |

## 6. 实现期测试草案（待 task-147；本 spike 不落测试）
- 允：`call_once(&ONCE, init)`（init 为直接 `fn()->T` 函数项，函数在本地定义、非 extern、非 `#[blocking]`/`#[no_alloc]` 约束按 v2）；`once_get(&ONCE)`；`spin_new`/`spin_lock` 正例（另属 S2/S3）。
- 拒：`let f = init; call_once(&ONCE, f)`；`let f: fn()->u64 = init; call_once(&ONCE, f)`；`call_once(&ONCE, \|x\| ...)`（闭包字面量/闭包变量）；`call_once(&ONCE, exit)`（extern 声明，`is_decl`）；`(f)()` 间接结果；`call_once(&ONCE, lib::fn)`（Lib 若可作值；需实际探针确认）；传非函数/参数个数错/类型错。
- 注：`#[blocking]`/`#[no_alloc]` 对被调 init 的效果（blocking-effect 传播）属 task-147 实现细节；S1 仅证 HIR 可区分。

## 7. 限制 / 未决（交 task-147 / Lead）
- 本 spike **未实现 `call_once`**；未改语言/核心/诊断/CI/门；**未验证**「call_once 实现后的负例诊断」——只证现有 HIR/类型/解析行为可支撑区分。
- `HirExprKind::FnRef` 的产出路径（`resolve.rs:3544/3977`）是否还有非直接函数项来源（如方法名/关联函数值？本 spike 未穷尽）——实现时需逐路径断言；建议在 `call_once` 检查中**白名单** `FnRef(fid)` 且 `!is_decl`，并在测试里覆盖可想到的表达式种类。
- 未执行 S2（static const eval + 隐藏布局）、S3（LLVM CAS 序/payload 非投机读）；任一失败按 v2 §6 停报 Lead，不静默降级。
- 未改 `GL-04c` 状态；不关闭；不新开 IR/P0；不称安全/多核；不预判 v57。
- 计数：**无测试新增**（tests 1967；miscompile 60/60；矩阵 129；borrow 179 均不变）；docs-only `[skip ci]`。

## 8. 下一步
- S2（static const eval + 隐藏布局）→ S3（LLVM CAS/acquire/release/payload 非投机读）→ 通过后 task-147 展开 M1 实现（类型/检查/lowering/测试）；锁窗口补全量门；CI 回填 B14-R2–R4；B14-R6+ 继续。
