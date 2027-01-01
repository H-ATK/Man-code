# GL-04b 用户泛型 —— S0 规范与切片计划（D514 清单优先；2027-01-01）

> **状态**：S0 计划（纯 docs；D514：计划压缩到最小必要，提交后直接进入 S1，不等 Lead）。**未实现 = 未收口**；不关 GL/Gate/IR；不称 clean。
> **权威**：`设计文档/17` §3.7.2、`规划清单/Man三环Gate清单.md` GL-04b、`设计文档/06` §3.4、`22` GAP-05、`19` D26/D31/D90/§4.13、`05` §3.7/§4.4、`08`/`09`/`12` 相关；执行方式以 `19` D514 为准（轻量自检、问题入 `docs/l9.5/open-issues-2027-01-01.md` 交 fixer；最终验证后置）。

## 1. 现状盘点（2026-12 现状；文件/行号 = 提交 `8cebf263f` 基线）

| 项 | 现状 | 证据 |
|---|---|---|
| struct/enum 类型参数语法 | 语法已收 `<T, U>`（只收集名字，无约束/无 const 参数） | `crates/l-frontend/src/parser.rs:347-374,380,457`；`ast.rs:129-147`（`type_params: Vec<String>`） |
| fn 泛型语法 | **未接受**：`parse_fn` 在函数名后直接读参数表，不调 `parse_type_params`；`FnDecl` 无 type_params | `parser.rs:775-844`；`ast.rs:67-84` |
| impl/trait 泛型 | **未接受**：`impl` 后只读一个标识符；`TraitDecl`/`ImplDecl` 无 type_params | `parser.rs:935-1049`；`ast.rs:101-127` |
| 泛型类型应用 | `Name<A,B>` → `Type::Generic`（嵌套 `>>` 已用 `pending_gt` 拆；B2-R14） | `parser.rs:1156-1188`；`ast.rs:282-285` |
| 调用侧类型实参 | 仅 `size_of::<T>()`/`align_of::<T>()` 内建 turbofish；普通调用无 `::<...>` | `parser.rs:2188-2216` |
| resolve：内建泛型 | 只为白名单内建实例化：`Result/Option/Vec/Box/HashMap/UserPtr/UserSlice/Volatile/Mmio/Shared/SpinLock/Once`；`generic_cache` 去重 | `crates/l-hir/src/resolve.rs:1441-1466,1539-1569`（`generic_cache` 定义 `:496`） |
| resolve：用户泛型 | struct/enum 带 `type_params` → `E-UNSUPPORTED`「用户自定义泛型还没实现」；`Foo<T>`（非内建名）→ `E-UNSUPPORTED` | `resolve.rs:2787-2800,2838-2851`（声明）；`:1455-1465`（应用） |
| 类型表 | `TyData` 无类型参数/实例化元数据；`TyKind::ALL` 有全矩阵覆盖断言（新增变体必须同步矩阵） | `crates/l-types/src/lib.rs:136-247`；`is_copy` `:436`、`is_send` `:487`、`is_sync` `:494` |
| 单态化/去重 | **无通用单态化**（全树无 instantiate/mono 实现；内建泛型在 resolve 期定型）；06 §3.4.3 只给出设计 | 仅见 `resolve.rs` 的 `generic_cache`；`l-mir/src/lower.rs` 无泛型分支 |
| 预算 / `E-MONO-BUDGET` | **无**；`codes::ALL` 无该码；06 §3.4.3 只有建议数值（4096 实例/8MiB IR/256 每函数） | `crates/l-frontend/src/diag.rs:248-352`（ALL，无 MONO）；06 §3.4.3 |
| mangling | 普通函数 `l.<name>`；`#[interrupt]` `<name>_isr`；`static` 原名；`#[no_mangle]`/`extern "C"` 原名；**无包前缀、无实参后缀/转义** | `crates/l-codegen-llvm/src/emit.rs:6649-6669`；06 §3.4.4；D31（19） |
| 约束 / Send / Sync | `Copy`/`Send`/`Sync` 是类型表谓词（非 trait）；用户 `trait`/`impl` 静态分派已可用（D65）；泛型 impl、trait 里 `Self`、coherence 未做；`E-TRAIT-BOUND` 未注册 | `l-types/src/lib.rs:436,487,494`；`resolve.rs:1094-1160,1186-1392`；06 §3.4.2；22 GAP-05 |
| 编译流程 | `parse → [待增 mono] → resolve_with_libs → check → lower → emit`；库项在前、用户项在后拼成一个 `Program` | `crates/lanc/src/main.rs:1185-1312`；另有 `--check` 等共用此路径；`audit` 路径 `:664-668` 仅审计 |
| 既有测试/探针 | tests 2917、miscompile 991/991、探针 730 目录/6570 `.man`（B39 停于 R10）；**保留不删** | `status/manifest.json`；`docs/l9.5/gl-04b-user-generics-plan-2027-01-01.md` 本文件 |

**结论**：语法入口在 struct/enum 半开、fn/impl 未开；语义端在 resolve 显式拒绝；类型/MIR/codegen 全部假设已定型具体类型（`layout_of` 只接受定型 `TyId`，06 §3.4.1）。因此 v1 采用 **AST 级单态化前置 pass**（见 §3），不改 `TyData`/MIR 指令/codegen 主结构。

## 2. v1 范围与非目标（最小但完整；逐片落地）

**本期（GL-04b）必须做出**
1. **泛型函数**：`fn id<T>(x: T) T`；类型参数可出现在参数/返回/局部/嵌套类型；调用侧显式 turbofish `id::<i64>(x)`；去重（同 `(fn, args)` 共享实例）；预算。
2. **泛型 struct/enum**：`struct Pair<T, U> { a: T, b: U }`、元组结构体、`enum Maybe<T> { Some(T), None }`；类型应用 `Pair<i64, u8>` / `Maybe<i64>`；构造 `Pair::<i64, u8>(1, 2u8)`、`Maybe::<i64>::Some(5)`、`Maybe::<i64>::None`；模式 `match` 用 `Maybe::<i64>::Some(v)`（v1 显式实参）。
3. **泛型 impl / 方法**：`impl<T> Pair<T, T> { fn sum(&self) T }`、`impl<T> Trait for Pair<T>`（静态分派）；按结构体/枚举实参实例化生成具体 impl 方法（`inherent_<Spec>_<m>` / `impl_<Trait>_<Spec>_<m>` 由既有 naming 自动唯一）。
4. **去重/预算/mangling**：
   - 去重键 = `(generic_id, 规范化实参类型串)`（`TyId` 等价的 AST 规范化）；同键只生成一份；
   - 预算：每 crate 实例上限默认 **4096**、单泛型上限默认 **256**、每 crate 单态化 IR 体量上限默认 **8 MiB**（06 §3.4.3；可用环境变量覆盖，默认值写死并测试）；超限报 **`E-MONO-BUDGET`**（注册进 `codes::ALL` + 18 §3.0；help 指出最占空间的泛型/实参）；
   - mangling：`<fn>` 实例名 = `<base>$<ty_suffix>`，现有 `mangle()` 得 `l.<base>$<suffix>`（其中 `l.` 即当前单包前缀；D31 的包前缀随 GL-04e 包体系补 `l.<pkg>.<fn>`，本期先落地后缀+转义：整型 `i8/i16/i32/i64/u8/...`、`bool`→`b`、`char`→`c`、`*mut T`→`Pm<T>`、`&T`→`r<T>`、`&mut T`→`R<T>`、数组 `a<N>_<T>`、元组 `t<T...>`、用户类型用声明名（专名已含实例后缀）；`$` 非 Man 标识符字符，不冲突）。
5. **约束最小集**：类型参数可写 `T: Copy` / `T: Send` / `T: Sync`（以及组合 `+`）；实例化时用 `is_copy/is_send/is_sync` 校验，失败报 `E-TRAIT-BOUND`（新码，注册 18）；未知约束/用户 trait 约束 v1 报 `E-UNSUPPORTED`（v2 再做用户 trait bound 求解；coherence 单列）。
6. **生命周期/`'static` 最小集**：v1 不引入生命周期参数语法；类型参数只代具体类型（含引用 `&T`/`&mut T`）——引用生命周期仍由既有借用检查器处理；`'static` 约束不进 v1（OQ-U-07 在其后续切片，见 §4 衔接）。
7. **dogfood 目标**：新增定向测试覆盖 `Pair<T,U>`/`Maybe<T>`/泛型方法/嵌套实例化/去重/预算负例；至少 1 个非平凡程序（如泛型 `Pair` 栈/队列容器 + 多个类型参数组合）在 `lanc --run` 通过。

**非目标（本期不做；不删除/不后置出 1.0）**
- HKT、特化、trait 对象默认、运算符重载、继承、泛型关联类型、默认实现、const 泛型（`Buffer<const N: usize>`，OQ-U-06 在 GL-04b 后立即做，26 章/05 §3.12；与 GL-04c 的衔接见 §5）、非 `'static` 生命周期参数、用户 trait bound 求解/coherence、跨包 mangling 前缀（GL-04e）、推演式泛型调用（v1 显式 turbofish；推断后续片）。
- 不改 `TyData` 主结构（避免 `TyKind::ALL` 矩阵与全链大改）；不改 MIR/codegen 主结构。

## 3. 单态化/去重/预算/mangling 方案与落点

**落点**：新增 `crates/l-hir/src/mono.rs`（`pub fn monomorphize(program: &ast::Program) -> (ast::Program, Vec<Diagnostic>)`），在主仓编译路径 `main.rs:1266-1303` 拼好库项+用户项之后、`resolve_with_libs` 之前调用；`--check`/`--run`/`--emit-*` 同一入口自动生效；`audit` 等只读路径可后续接。**不改** MIR/codegen/checker 主体：单态化后的 AST 只含具体类型与具体名称，走既有解析/检查/降级/发射。

**流程**
1. 收集模板：`generic_fns/generic_structs/generic_enums/generic_impls`（`type_params` 非空）；非泛型项照常保留。
2. 扫描非泛型项（含 `impl` 方法体、`const/static` 初值、`use` 之外）出现的：类型应用 `Name<args>`（用户泛型）、调用/构造 `Name::<args>`、`Name::<args>::Variant`、turbofish 函数调用 → 加入实例化工作列表。
3. 逐个实例化（去重缓存 `(generic, 规范化参数串) → 实例名`）：
   - 生成具体声明：substitute 所有类型/表达式/模式/语句中的类型参数；struct/enum 实例名 `Name$<suffix>`；泛型 impl 在其实参类型被实例化时同步生成（`impl<T> Pair<T>` → `impl Pair$i64`）；方法体内的泛型调用/类型按 mapping 递归实例化。
   - 泛型函数体中的所有类型参数替换后，体内 `Type::Generic{Name,args}`/`GenericPath` 按具体实参重写为实例；`Variant` 路径 `Maybe::Some` 在泛型模板内若 `Maybe` 是用户泛型枚举且能由 mapping 唯一确定（形参即其实参）则重写为 `Maybe$<suffix>::Some`；非模板代码必须显式 `Maybe::<args>::Some`。
   - 预算检查：`instances_total`/每泛型计数/累计 IR 体量（按实例化 AST 的函数体+类型声明大小累计估算；>8MiB 报 `E-MONO-BUDGET`）；超限报诊断并停止继续实例化（避免爆内存），保留已生成实例用于后续诊断/输出。
   - 未使用/未实例化的泛型声明：不生成实例（v1 限制：未实例化泛型体不检查；计划 S5 补"实例化前轻量检查/明确诊断"）。
4. 输出新 `Program`：非泛型项（重写后的）+ 所有实例化项（顺序稳定：struct/enum 在前、impl/fn 在后；函数实例追加在原有函数之后，避免名字/编号冲突；`FnId` 由 resolve 按遍历顺序分配）。
5. 诊断：`E-MONO-BUDGET`（超限）；`E-TRAIT-BOUND`（约束不满足）；arity/未知泛型/缺参 → `E-TYPE-MISMATCH`/`E-UNSUPPORTED`（复用既有码；help 指明 `Name::<...>` 写法）。所有诊断带 span（模板 span 或调用点 span）。

**与内建泛型/独立函数的关系**：内建泛型（`Result/Option/Vec/...`）继续走 resolve 的 `generic_cache`，mono 不改其名（`Vec<i64>` 等仍由 resolve 定型；只有用户泛型名进入 mono）。mono 生成的是普通函数/类型/impl，与手写独立函数走同一 resolve/check/MIR/codegen 路径；`#[no_mangle]`/`#[entry]`/`#[interrupt]` 等属性只作用于原声明（泛型函数不做入口/中断/no_mangle；报 `E-ATTR-UNSUPPORTED`）。

**预算数值可配置**：默认 4096/256/8MiB；环境变量 `MAN_MONO_MAX_INSTANCES`、`MAN_MONO_MAX_PER_FN`、`MAN_MONO_MAX_BYTES` 覆盖（测试用；不写入产物/不改变默认）。诊断 help 列出实例数最多/体量最大的泛型与实参。

## 4. 切片 S1..Sn（每片独立可验证；D514：只跑编译+fmt+定向测试+diff 自审）

| 片 | 改动范围 | 正例 | 负例/回归 | 验收命令 |
|---|---|---|---|---|
| **S1 泛型函数** | AST/parser：`FnDecl.type_params`、`parse_type_params` 支持 fn、`Expr::GenericPath`（`f::<T>`）；`mono.rs` 函数实例化/去重/预算/命名/`E-MONO-BUDGET` 注册；main 接入 | `fn id<T>(x: T) T` 调 `id::<i64>`/`id::<u8>`；`fn add<T>(a: T, b: T) T`；嵌套 `Vec<T>`/`&T`；泛型调泛型；多参数 `<T,U>`；多类型实参；`l.<fn>$i64` 去重（`--emit-ir`/`--emit-mir` 断言只 1 份） | 缺/多类型实参；未实例化泛型不生成；超预算（小阈值 env）报 `E-MONO-BUDGET`；入口属性拒绝 | `cargo test -p l-frontend --lib`；`cargo test -p lanc --test generics`；`cargo fmt --all -- --check` |
| **S2 泛型 struct** | `StructDecl` 已收类型参数；mono 实例化 struct（命名/元组）；`Type::Generic`→`Named(实例名)`；构造 `Name::<args>(...)`；`size_of/align_of` 对实例（走既有 layout） | `struct Pair<T,U>{a:T,b:U}`、`struct Wrap<T>(T)`；构造/字段读写/嵌套 `Pair<Vec<i64>,u8>`；多实例 | arity 错；未带实参 `Pair` 报错；类型参数不同不混用 | 同 S1 + `cargo test -p lanc --test generics`（互操作回归：既有 tuple_struct/const_layout 定向） |
| **S3 泛型 impl/方法** | `ImplDecl.type_params` + `impl<T> Name<T>`/`impl<T> Trait for Name<T>`；mono 在实例化类型时生成具体 impl 与方法（含 `Self`=实例）；关联函数 | `impl<T> Pair<T,T>{fn sum(&self) T}`；`impl<T> Show for Maybe<T>`（用户 trait 静态分派）；`Pair::<i64,i64>::new(1,2)`；方法/字段/借用 | 方法签名不匹配；`Self` 误用；重复 impl | 同 S1 + `cargo test -p lanc --test checks` 定向过滤 `trait`/`impl` |
| **S4 泛型 enum/构造/模式** | mono 实例化 enum；`Name::<args>::Variant` 构造/匹配；`MatchPat` 显式实参；泛型模板内 variant 重写 | `enum Maybe<T>{Some(T),None}`；`Maybe::<i64>::Some(5)`；`match` 两分支；嵌套 `Maybe<Pair<i64,i64>>`；泛型函数返回泛型枚举 | 缺实参/错变体；non-exhaustive 仍由既有检查 | 同 S1 + `cargo test -p lanc --test checks` 定向 |
| **S5 约束与预算完善** | `T: Copy/Send/Sync` 语法+实例校验（`E-TRAIT-BOUND` 注册）；预算 256/8MiB 全启用；诊断 help 列最大实例；去重规范化（引用/数组/元组/用户类型）；未使用泛型轻量检查/明确诊断 | `fn dup<T: Copy>(x:T) T` 对 `i64`/`Pair<i64,i64>`；`Send`/`Sync` 正例；`T: Copy` 对 `String` 负例 | 约束不满足报 `E-TRAIT-BOUND`；未知约束 `E-UNSUPPORTED`；预算负例 | 同 S1 + `cargo test -p lanc --test generics` |
| **S6 规范回填/收口** | 05 §3.7/§4.4/§3.12、06 §3.4、22 GAP-05、18 码表、21/summary 证据；dogfood 示例（泛型容器程序）；GL-04b 证据（不写 closed 由 Lead/验收） | 文档/证据与实现一致；`Vec`/`Map` 级 dogfood（至少泛型 `Pair`/`Maybe` 栈） | —（文档一致性检查） | 文档 diff 自审；`cargo test -p lanc --test generics`；不跑全量门（D514） |

> 每片：`cargo fmt --all` → `cargo check -p lanc`/`cargo test -p lanc --test generics`（定向）→ 读 diff 自审 → 单提交+push（code 不 skip）；发现既有问题/超范围 bug 写 `docs/l9.5/open-issues-2027-01-01.md` 后继续。全量门/完整 conformance/QEMU/CI/性能留到 D514 最终验证阶段。

## 5. 风险 / 未决 / 需 Lead 决策

1. **AST 级单态化的取舍**：优点是复用既有 check/MIR/codegen/borrow，风险是（a）实例化后函数名 `l.foo$i64` 与 LSP hover/错误信息中的名字可能显示实例名（v1 限制：LSP 显示/跳转仍按 FnId；源码名映射可留 S6）；（b）未实例化泛型体不检查（S5 补轻量检查/说明）；（c）源级 `#[cfg]`/闭包/闭包内泛型调用需遍历完整（本文按 AST 全遍历设计）。
2. **调用侧语法**：v1 用显式 turbofish（`f::<i64>(x)`、`Maybe::<i64>::Some(x)`、`Pair::<i64,u8>(a,b)`）；推演式（`id(x)`、按 `let v: Maybe<i64> = Maybe::Some(x)` 推断）后续片/后续项，不做半吊子推断。若 Lead 认为必须首片即推演，请指示（会增加一次类型检查前向推断）。
3. **约束**：v1 只做 `Copy/Send/Sync` 内建谓词；用户 trait bound（`T: Ord`）与 coherence 是 GAP-05 剩余，需独立切片（可能触及 trait 求解器）——是否允许在 GL-04b 后续片扩展，或留到 GL-04c/GL-04e 后，请 Lead 在评审时定。
4. **OQ-U-06 const 泛型与 GL-04c 衔接**：GL-04b 的类型参数框架完成后，`const N: usize` 作为第二类泛型参数（进入类型身份/单态化键；`[u8;4]`≠`[u8;8]`；N=0）；与 GL-04c 的 `SpinLock<T>`/线程/`'static` 关系见 19 §4.10/§4.13。**不阻塞 GL-04b v1**；在 S6 后作为下一项（或按 Lead 顺序）做。
5. **`Send`/`Sync`/`Sync` 安全**：泛型实例的 auto-trait 结论按实例后具体类型由既有 `is_send/is_sync` 决定；`T: Send` 约束必须在实例化时对具体实参求值（fail-closed：未知/未满足 → `E-TRAIT-BOUND`）。
6. **预算默认值**：采用 06 §3.4.3 建议 4096/256/8MiB；如需改值请 Lead 定（改常量即可）。
7. **已有缺陷（非本项引入）**：22 GAP-05/06 §3.4.2 提到 `Result<Vec<Vec<u8>>, u8>` 嵌套在非最后实参 `>>` 后逗号的已知 bug；parser `pending_gt`（B2-R14）可能已修，需独立复现→写 `open-issues` 交 fixer，不在 GL-04b 内顺手改（除非直接影响泛型实现）。

## 6. 附：与清单/验收的映射（不提前收口）
- GL-04b 关闭条件（Gate 清单）：单态化、mangling、预算、去重 + 至少 Vec/Map 级 dogfood；本计划 S1–S5 覆盖机制，S6 出证据；**是否 closed 由 Lead/验收决定，本文不写 closed**。
- 兼容：现有 tests/探针/证据全部保留；不删失败测试、不 waiver、不关 IR-83/GL/Gate；不写编辑器/UI/驱动/Pure；不发布；无付费；不称 clean。

## 7. 落地状态（2027-01-01；S1–S5 已提交；S6 文档回填本提交）

| 片 | 状态 | 提交 | 证据 |
|---|---|---|---|
| S1 泛型函数 | ✅ 已落地 | `af11c4165` | `fn f<T>` + `f::<T>(...)`；去重/预算/`E-MONO-BUDGET`/mangling；`generics` 3 tests（当时） |
| S2 泛型 struct | ✅ 已落地 | `910e46061` | `Pair<T,U>`/`Wrap<T>`/嵌套/`Name::<T>(...)`/`size_of`；去重+预算；`generics` 5 tests |
| S3 泛型 impl/方法 | ✅ 已落地 | `b746f7f52` | `impl<T> Pair<T,T>` 固有+关联函数；`impl<T> Trait for Wrap<T>` 静态分派；模式 `impl<T> Pair<T,i64>`；`generics` 6 tests |
| S4 泛型 enum | ✅ 已落地 | `db5f56283` | `Maybe<T>`/`Either<A,B>`；`Name::<T>::Variant` 构造；`match` 显式实参模式；泛型 enum impl；`generics` 7 tests |
| S5 约束/预算 | ✅ 已落地 | `6bc60d69d` | `Copy/Send/Sync` 内建谓词 + `E-TRAIT-BOUND`（码表 103→104；18/l1 同步）；未知约束 `E-UNSUPPORTED`；8MiB 体量预算；泛型 impl 约束；`generics` 8 tests |
| S6 规范回填 | ✅ 本提交 | （见本提交） | 06 §3.4.5 实现状态；22 GAP-05 现状（仍 OPEN）；05 注；S0 计划状态；`ISS-20270101-01`（既有 `grammar_contract` 与 D508 瘦身漂移，交 fixer） |

**未完成/后续（GL-04b 不写 closed；GAP-05 仍 OPEN）**：隐式实参推断；方法级泛型参数（现明确 `E-UNSUPPORTED`）；泛型 trait 声明（`E-UNSUPPORTED`）；用户 trait bound 求解/coherence；const 泛型 OQ-U-06（GL-04b 后立即做）；`Vec`/`Map` 级泛型容器 dogfood（依赖 trait bound/coherence）；未实例化泛型体的语义检查；LSP 泛型签名展示。**定向验证**：`cargo test -p lanc --test generics` 8/8；`cargo test -p l-frontend --test parser --test dump` 通过；`l-frontend contract` 6/6；既有 `checks::generic_types_are_rejected_explicitly_until_implemented` 已更新为 S2 语义并通过；`cargo fmt --all -- --check` 通过；`scripts/doc_budget.py` 通过。**未跑**：全量 `scripts\check.cmd`/完整 conformance/QEMU/CI 等待（按 D514 留到最终验证阶段）。

## 8. OQ-U-06 const 泛型 v1（2027-01-01；GL-11a 后继项，已落地）

- **范围**：`const N: usize`（仅 usize）；`struct Buffer<const N: usize> { data: [u8; N] }`、`enum Arr<const N: usize> { Data([u8; N]), Empty }`、`fn zeros<const N: usize>() [u8; N]`、`impl<const N: usize> Buffer<N>`；`N` 参与类型身份（`Buffer<4>` ≠ `Buffer<8>`；`Buffer<0>` 合法，size_of==0）；const 实参 = 整数 / 顶层 `const` 名 / 当前 `N` / `+ - * / %` 表达式；`Buffer<2 + 2>`、`zeros::<LEN>`、`sum_buf::<4>(&b)`、`Arr::<2>::Data(...)`、`size_of::<Buffer<4>>()` 通过；mangling `Buffer$k4`/`zeros$k3`；去重/预算沿用 GL-04b（4096/256/8MiB）。
- **诊断**：非 const 实参 `Buffer<i64>`、运行时值 `Buffer<n>`、`4 / 0`、类型位置写 const `id::<4>`、arity 错、`Buffer<4>` vs `Buffer<8>` 类型身份不匹配 → `E-TYPE-MISMATCH`（带具体消息）；非 usize const 参数 `<const N: i64>` → `E-UNSUPPORTED`。
- **测试**：`crates/lanc/tests/const_generics.rs` 3/3（正例 `Buffer<4>/<0>/<2+2>/LEN`、负例 7 类、去重/预算）；`generics` 8/8 回归通过（arity 文案随“类型+const 实参”更新）；l-frontend parser/dump/contract 通过；fmt 通过。
- **已知限制（未做）**：const 参数仅 `usize`；const 表达式仅 `+ - * / %` 与括号（不支持比较/位运算/类型转换/函数调用）；无 const 泛型默认值；const 泛型与用户 trait bound/coherence 交互未做；无隐式 const 推断（实参必须显式）。
- **GL-04b 已知缺口（记录待办，不写 closed；GAP-05 仍 OPEN）**：隐式泛型实参推断；方法级泛型参数（`E-UNSUPPORTED`）；泛型 trait 声明（`E-UNSUPPORTED`）；用户 trait bound 求解与 coherence；`Vec`/`Map` 级泛型容器 dogfood；未实例化泛型体的语义检查；LSP 泛型签名展示。
