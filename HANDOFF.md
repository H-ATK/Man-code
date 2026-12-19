# Man 语言开发 · 交接文档（新窗口第一读）

> 更新：**2026-12-19**（双 AI；同仓库同路径、不拆 worktree；**主线 40 轮进行中：R11/40**）  
> 本文件只写**当前**；旧版本（387 行，含多段旧“当前”与历史状态）已由主线归档到 `C:\Users\20823\Desktop\Man本地文件\HANDOFF-archive-20261219.md`。历史实测见 `workspace/design/language/21-实测记录（第5轮）.md` 与 Git 历史，不再把旧“当前”段落留在这里。  
> 数字/门禁的最终真源：`status/manifest.json`；本文件与其冲突时，先核对 CI/实测再改。

## 0. 一句话

**语言 Gate-L 未过、无发布；GL-11a 刚完成首刀；目前两个 AI 并行（主线推 Gate-L，修复 AI 清待修清单）。**  
剩余 P0 仍是 **GAP-03 / GAP-07 / GAP-25**；GL-11a 仅 🟡 部分；**不写编辑器/Pure 代码（D72）**。

## 1. 当前基线（2026-12-19）

- **仓库**：`C:\Users\20823\Desktop\Man语言开发`（`main`，已 push；无 worktree、无 `feature/gate-l` 分支）。修复 AI **266 `94f56a6`**、**267 `d1e5128`**、**268 `da28892`**、**269 `b345a57`**、**270 `f82045f`**、**271 `e695469`**、**272 `19f95f7`（收口；130/130 用过）**、**273 `6b914b1`（DAP `next` 越过调用；`dap 41→42`、`bin 59→60`）**、**274 `0cdb580`（`-g` 调试类型：fn 指针/指向数组的引用·指针；`dap 42→44`、`bin 60→61`；+3）**、**275 `060b2d6`（`-g` 调试类型：闭包/`&dyn Trait`/`&dyn Fn`/指向胖引用；`dap 44→45`，+1）**、**276 `44480ab`（仅测试：`&closure`/`&&dyn Fn`/`*const &dyn` 引用验证 + `next` 在 return/行内多调用回归；`dap 45→47`，+2；无生产代码改动）**、**277 `23d1f0f`（仅测试：枚举 payload 类型边界收窄 + `&dyn Trait`/`&dyn Fn` 调试回归；`dap 47→49`，+2；无生产代码改动；新发现 3 个编译器核心缺口写入待修交主线）** 已提交（用户续期 130→160 窗口）；**主线 40 轮台账** `docs/l9.5/mainline-40-rounds-2026-12-19.md`（当前 **R6/40**；本轮提交/门/CI 见 §3/台账）。
- **HEAD**：**`368bd21`**（R11 feature/docs；状态提交紧随；上一基线 `23d1f0f` 修复 AI 277；R10 `30fc699`/`bbcf4a5`）。
- **代码基线**：主线 `0695dfe` + `c0b6087`（R1）+ `3f99c52`（R2）+ `60c7b78`（R3）+ `777f7e1`（R4）+ `ee0d528`（R5）+ `f5412d3`（R6）+ `89e044a`（R7）+ `32a4d77`（R8）+ `74c5935`（R9）+ `30fc699`（R10）+ `368bd21`（R11 `const fn` 最小可用 + fuel）；修复 `cb0adee`（264）+ `9f90d78`（265）+ `94f56a6`（266）+ `d1e5128`（267）+ `da28892`（268）+ `b345a57`（269）+ `f82045f`（270）+ `e695469`（271）+ `19f95f7`（272）+ `6b914b1`（273）+ `0cdb580`（274）+ `060b2d6`（275）+ `44480ab`（276）+ `23d1f0f`（277，续期窗口）。
- **文档合并/状态**：`091962b`、`d1c2f3d`、`0fbf140`、`562e96c`、`c0b6087`/`491e95c`（R1）、`3f99c52`/`c5a0ba8`（R2）、`60c7b78`/`644eca7`（R3）、`777f7e1`/`2da8e12`（R4）、`ee0d528`/`d636412`（R5）、`f5412d3`/`364dc48`（R6）、`89e044a`/`9aa15f9`（R7）、`32a4d77`/`2cf5b8a`（R8）、`74c5935`/`73d135a`（R9）、`30fc699`/`bbcf4a5`（R10）、`368bd21`（R11；状态提交紧随）。
- **诊断码**：**100**（`E-*` 97 + `W-*` 3；R7 新增 `E-ASSERT-FAILED`；18 章 §3.0 由 `scripts/gen-diag-list.ps1` 重生成）。
- **桌面滚动交接**：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`）。
- **桌面工作文件**：`Man交接清单.md`、`Man三环Gate清单.md`、`Man语言ui库-开发规划清单.md`、`Man语言暴力测试规划.md`、`Man语言-待修清单.md`、`Man语言-零基础教程.html`、`猫猫-配置备忘-勿外传.txt`。重复文档已归档到 `Man本地文件\desktop-merged-20261219\`。
- **协作规则**：见 `AGENTS.md` 的“🤝 双 AI 协作” + `Man语言-待修清单.md` 顶部“双 AI 简化规则”。原 `Man双AI协作规则.md` 已删除，不要引用。

## 2. 最近完成

- **主线 GL-11a 首刀（`0695dfe`）**：
  - `const` 标量/单层聚合读；`static`/`static mut` 聚合初始化（数组/结构体/嵌套/`const` 引用/零值）；`static` 初值类型检查。
  - 新 `crates/lanc/tests/const_static.rs` **6 项**；诊断码 **99** 不变；无新关键字/属性/BI/EBNF。
  - 证据：`docs/l9.5/gl-11a-const-static-2026-12-19.md`（§5 验证、§6.2 主线继续项、§6 需修复项）；`21-实测记录` §250。
  - **主线继续项**不要搬进待修清单：算术/位运算/负号/类型转换/比较常量表达式、const 数组长度、嵌套聚合读、枚举/字符串/非零指针/函数指针初值、`LibConst`、`const fn`/fuel/常量折叠/const 泛型/位域/编译期断言/受限编译期代码生成等（详见 evidence §6.2）。
- **主线 40 轮 · R11/40（2026-12-19）**：GL-11a **`const fn` 最小可用 + fuel**——语法 `const fn name(params) [-> Ret] { body }`（`const` 后紧跟 `fn`；`const NAME: T = ...` 不变；EBNF `FnItem` 加 `[ "const" ]`、规则数仍 65；样本 G-S-36..38；dump 打印 `const fn`）；常量求值器**展开调用**：参数绑定、`let`（不可变、须初值）、`return`、`if`/`else`、`assert(cond)` 语句、嵌套/多级调用、读 `const`、既有常量表达式方言；可用于 `const`/`static` 初值、`const _: () = assert(...)`；**运行期仍是普通函数**（循环/赋值等运行期用法不受限；codegen/checker 未改）。边界：非 `const fn` 调用 → `E-UNSUPPORTED`「函数调用不是常量（`x` 不是 `const fn`）」（保留旧子串）；递归 →「递归调用暂不支持」；嵌套 >32 层 →「嵌套过深（上限 32 层）」；fuel=1024 次调用 →「超出 fuel 上限」（测试 2047 次满二叉树触发）；循环 →「暂不支持循环」；赋值 →「暂不支持赋值」；`unsafe`/`unchecked`/`break`/`continue` 常量求值显式报错；`const fn` 内 `assert` 假 → `E-ASSERT-FAILED`；**`const fn` 结果暂不能用于数组长度/重复次数**（resolve 未接）。新 `crates/lanc/tests/const_fn.rs` **3 项**（基本 const/static/断言/运行期；嵌套 bool/浮点/读 const；9 边界负例含动态 40 层深度链与 2047 次调用 fuel 树）；`l-frontend` 66（grammar_contract 4/4 含 G-S-36..38、contract 6/6）；`checks`+const/layout 系 402/1 ignored；clippy 0（首跑 3 个 `too_many_arguments` → 加 allow，R6 先例）；**官方门 exit 0 / 1404 / 675.4s / 门后孤儿 0**（277 于门中提交：仅测试 dap 49 含其 +2、bin 61 不变 → 门树=最终树；1404 = 1399 + R11 3 + 277 2）；CI 见 §3；证据 `docs/l9.5/gl-11a-const-fn-2026-12-19.md`、21 §261、P-27。
- **主线 40 轮 · R10/40（2026-12-19）**：GL-11a **布局内建泛型收口 + GAP-28 对照审计**——修 R9 缺口：`Option<T>`/`Result<T,E>` 是内建泛型枚举实例（不在 `type_names`、布局实例化时缓存），`ensure_nominal_ready` 现在把访问到的内建泛型实例记入 `refresh_ids` 与用户名义类型一起 refresh 到稳定（正在填仍 →「无法确定」）；可用：`size_of::<Option<i64>>()`=16、`Result<i64,u8>`=16、`Option<After>`/`Result<After,u8>`=16（前向）、`Option<[After;2]>`=24、`Option<Vec<u8>>`=32、`Option<Option<i64>>`=24、`Option<Regs>`/`Result<Regs,u8>`=24；枚举载荷长度（`enum E { A([u8; size_of::<After>()]), B(u64) }` 前向）=16/8；重复次数 `[0u8; size_of::<Regs>()]`/`[1u8; align_of]`/`[7u8; offset_of]`；`const N = size_of::<Option<After>>()` 作字段长度（前向）；`FwdOpt`/`FwdResult`/`FwdArrOpt`、`Buf`=64、`ConstOptBuf`=24；边界：`Option<SelfRef>`/`Result<SelfRef,u8>`/枚举自引用 → `E-UNSUPPORTED`「无法确定」、`Option<Missing>` → `E-TYPE-UNKNOWN`、`offset_of(Option<i64>,…)` → `E-UNSUPPORTED`。**GAP-28 逐项审计**（R10 证据 §2）：const 读取/运算/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局 ✅；剩余 **位域**（设计缺口 → 19 §4.10 **OQ-U-05**）、**const 泛型**（设计/前置缺口 → **OQ-U-06**，依赖 GL-04b）、**`const fn`/fuel**（R11）、字符串/非零指针初值、长度位置比较/逻辑/浮点求值；**GAP-28 仍 🟡 未关闭**。新 `crates/lanc/tests/layout_generic_len.rs` **3 项**（内建泛型/前向/枚举载荷/重复/const 前向；5 边界负例）；`layout_in_len`/`layout_builtins` 各 3 项回归；`l-frontend` 66、`checks`+const/layout 系 399/1 ignored、clippy 0；**官方门 exit 0 / 1399 / 649.1s / 门后孤儿 0**（276 于门中提交：仅测试 dap 47 含其 +2、bin 61 不变 → 门树=最终树；1399 = 1394 + R10 3 + 276 2）；CI 见 §3；证据 `docs/l9.5/gl-11a-layout-generic-2026-12-19.md`、21 §260、P-26、19 §4.10。
- **主线 40 轮 · R9/40（2026-12-19）**：GL-11a **布局内建进数组长度/长度上下文 + 寄存器布局证据**（`74c5935`）——`[u8; size_of::<S>()]`、`[u8; align_of::<S>()]`、`[u8; offset_of(S, f)]`、`[u8; size_of::<S>() + 1]`、`const N: usize = size_of::<S>(); [u8; N]`、`[u8; N + 1]` 可用（结构体字段/static/参数/局部/const 数组）；resolve 按需先填目标（含按值包含的 struct/enum）并刷新布局 → **前向引用可用**（`Fwd` 写在 `After` 前）；**自引用/互相依赖 → `E-UNSUPPORTED`「无法确定」**（绝不返回未填完的 0 布局）；值来源仍只走 `layout_of`/`field_by_name`；`offset_of` 非结构体/未知字段在长度上下文 → `E-UNSUPPORTED`；未知类型/`Format` → `E-TYPE-UNKNOWN`；寄存器布局证据：`#[repr(C)]` 寄存器块/packed/align16/组合结构 26 个 const 断言（偏移 0/4/8/16、size 12/24/5/16/40/88、`offset_of(regs)=size_of::<RegFile>()`）；**无新诊断码（100 不变）/关键字/BI 编号/EBNF 规则（仍 65）**；样本 G-S-35。新 `crates/lanc/tests/layout_in_len.rs` **3 项**（数组长度/前向引用/const 长度/static/参数/局部；寄存器布局 26 断言；6 负例）；`layout_builtins.rs` 2 个旧负例迁正（剩 9 边界）；`l-frontend` 66、`checks`+const/layout 系 396/1 ignored、clippy 0；`grammar_contract` 4/4、`contract` 6/6；**官方门 exit 0 / 1394 / 425.8s / 门后孤儿 0**（275 于门中提交：dap 45 含其 +1、bin 61 不变 → 门树=最终树；1394 = 1390 + R9 3 + 275 1）；CI 见 §3；证据 `docs/l9.5/gl-11a-layout-in-length-2026-12-19.md`、21 §259、P-25。
- **主线 40 轮 · R8/40（2026-12-19）**：GL-11a **布局内建 `size_of::<T>()` / `align_of::<T>()` / `offset_of(T, field)`**（BI-12/13/14；06 §3.3.6；EBNF 第 65 条 `LayoutExpr`；上下文内建词，非关键字/非新 BI 编号）——`usize` 编译期常量，值**只走** `layout_of`/`field_by_name`；`const`/`static`/`assert`/运行期表达式可用；`const _: () = assert(size_of::<Point>() == 16)`（R7 目标形态）可写；`#[repr(packed)]`/`#[repr(align(N))]`/数组/指针/枚举/`Option` 同源；`offset_of` 仅结构体直接字段（非结构体 `E-TYPE-MISMATCH`、未知字段 `E-FIELD-UNKNOWN`）；`Format` 不可命名+守卫；未知类型 `E-TYPE-UNKNOWN`；**数组长度/长度上下文暂不支持 → `E-UNSUPPORTED`（R9）**；无新诊断码（100 不变）。新 `crates/lanc/tests/layout_builtins.rs` **3 项**（24 断言 + 运行期/static + 11 负例）；`l-frontend` 66、`grammar_contract` 4/4、`contract` 6/6；`checks`+const/layout 系 393/1 ignored；clippy 0；**官方门 exit 0 / 1389 / 438.5s / 门后孤儿 0**（274 于门中提交：dap +2 入、bin +1 未入；最终树 1390，CI 验证）；证据 `docs/l9.5/gl-11a-layout-builtins-2026-12-19.md`、21 §258、P-24。
- **主线 40 轮 · R7/40（2026-12-19）**：GL-11a **编译期断言 `const _: () = assert(cond)`**（06 §方法 C 形态；不造语法/不新增关键字/BI/EBNF）——`const _` 匿名常量（可重复、不进名字表、不可读、不生成运行期代码；resolve 跳过 `consts`/`const_asts` 登记与重复检查）；`assert(cond)` 在 `const`/`static` 初值里编译期判定（条件必须 bool；方言 = 现有常量表达式：整数/浮点/char/bool 运算与比较、`const` 引用、`as`）；真 → 通过；假 → **`E-ASSERT-FAILED`（新诊断码 100）**；非 bool → `E-TYPE-MISMATCH`；消息参数/函数调用/除零 → `E-UNSUPPORTED`；命名常量重复仍 `E-RESOLVE-DUPLICATE`；`size_of`/`align_of`/`offset_of` **未做**（布局断言仍靠测试）。新 `crates/lanc/tests/const_assert.rs` **3 项**（14 真/4 失败/7 边界）；`l-frontend` 66 passed（contract 码表 ↔ docs、关键字 27）；`checks`+const 系 390 passed/1 ignored；clippy 0；18 章/`docs/l2/diagnostics.md`/AGENTS/`diag_codes=100` 同步；**官方门 exit 0 / 1384 / 611.3s / 门后孤儿 0**；证据 `docs/l9.5/gl-11a-const-assert-2026-12-19.md`、21 §257、P-23。
- **主线 40 轮 · R6/40（2026-12-19）**：GL-11a **枚举值作 `const`/`static` 初值与读取**——unit 变体（`Color::Red`）、带载荷（`Msg::Move(9)`/`Pair(3,4)`；载荷为标量/结构体/数组/嵌套枚举）、prelude `Option`/`Result`；`const` 引用链/含枚举数组·结构体/`[v; N]` 重复；读取/传参/`match` 常量·静态/数组结构体里的枚举；`static mut` 读用 `*S`/`(*S_ARR)[i]`。初值 `GlobalInit::Aggregate([Int(tag), payload…])`；读取 `Rvalue::Aggregate([tag, payload…])`（与直接构造同 MIR）；**修枚举 LLVM 类型与 `layout_of` 不一致（P-22：`%enum = { i32, [size-4 x i8], [0 x i64/i128] }`；全局初值 tag+payload 字节+对齐标记；`init_const_bytes` 小端编码）**。边界：字符串/调用载荷 → `E-UNSUPPORTED`（常量原因）；指针载荷 `const` 读 → `E-UNSUPPORTED`（读取边界）；错误枚举/类型 → `E-TYPE-MISMATCH`。新 `crates/lanc/tests/const_enum.rs` **3 项**（含 5 负例与重复枚举）；定向 `const_enum` 3/3、`l-types`+`l-codegen-llvm` 89、`checks`+const 系 476/1 ignored、clippy 0；**官方门 exit 0 / 1379 / 482.4s / 门后孤儿 0**；证据 `docs/l9.5/gl-11a-const-enum-2026-12-19.md`、21 §256、P-22。
- **主线 40 轮 · R5/40（2026-12-19）**：GL-11a **嵌套聚合 `const` 读取**——`const` 读递归支持数组/结构体任意嵌套（`[[i64; 2]; 2]`、`[[u8; 2]; 2]` 零初始化、`[Pair; 2]`、`[[Pair; 2]; 2]`、`Block { tag, xs, pair }`、`Holder { items, nested }`、`const COPY = NESTED` 引用链）；内层聚合降成临时局部（`new_live_temp`+`Assign`+`Operand::Copy`，同嵌套字面量模式），外层 `Aggregate`；直接 `NESTED[1][0]`/`PAIR.y`/`PAIRS[1].x`、传参、返回、`static` 初值引用均可用；指针/含指针聚合/枚举/元组读仍 `E-UNSUPPORTED`（不静默）。新 `crates/lanc/tests/const_nested_read.rs` **3 项**；`const_static.rs` 嵌套旧负例→指针读负例；定向 9/9；`clippy -p l-mir` 0；`P-21`。定向回归/官方门/CI 见 §3；证据 `docs/l9.5/gl-11a-const-nested-read-2026-12-19.md`、21 §255、台账。
- **主线 40 轮 · R4/40（2026-12-19）**：GL-11a **长度位置常量表达式**——`[T; Expr]`/`[v; Expr]` 直接解析表达式；resolve 提前类型推断+求值（整数/bool/char 字面量、常量引用链、一元 `-`/`!`、整数算术/位/移位、`as` 到整数含 bool/char→整数；**无后缀整数在长度上下文默认 i64**、二元从已知整数侧传播；混合类型/非整数/负值 → `E-TYPE-MISMATCH`；未定义 → `E-RESOLVE-UNDEFINED`；溢出/除零/移位/循环/比较·浮点·调用 → `E-UNSUPPORTED`）；比较/逻辑/浮点常量求值暂不支持；不完整表达式 parser 报错；结构体字段/静态/参数/返回/嵌套数组可用。新 `crates/lanc/tests/const_len_expr.rs` **3 项**（22 负例）；R3 `const_array_len.rs` 消息/边界更新；EBNF/样本 G-S-27..30/05 §4.1.1 同步；`P-20` 更新。定向回归 **386 passed / 1 ignored**；**官方门 exit 0 / 1369 / 486.1s / 门后孤儿 0**；证据 `docs/l9.5/gl-11a-const-len-expr-2026-12-19.md`、21 §254、台账。
- **主线 40 轮 · R3/40（2026-12-19）**：GL-11a **`const` 作数组长度 `[T; N]` 与重复次数 `[v; N]`**——长度/次数位置接受整数字面量或**顶层 `const` 名**；覆盖局部/参数/返回/结构体字段/嵌套数组/`static`；const 初值在 **resolve 提前求值**（整数常量表达式：常量引用链/一元 `-`/`!`/`+ - * / % & | ^ << >>`/`as` 整数与 bool·char→整数；与 l-mir 共用 `l_types::const_eval` 同一整数语义）；未定义/非整数/负值/循环/溢出/除零/移位越界在编译期报错；结构体字段前向引用 const 可用；长度位置表达式（`[u8; N+1]`）留 R4。新 `crates/lanc/tests/const_array_len.rs` **3 项**（17 负例）；`l-types::const_eval` 单测；EBNF/样本（G-S-27..29）/05 §4.1.1 同步；`P-20`。定向回归 **383 passed / 1 ignored** + `grammar_contract` 4/4；**官方门 exit 0 / 1365 / 522.3s / 门后孤儿 0**（首跑因 269 WIP 失败后重跑绿）；证据 `docs/l9.5/gl-11a-const-array-len-2026-12-19.md`、21 §253、台账。
- **修复 AI 待修专项 277（`23d1f0f`，续期窗口；仅测试）**：枚举 payload 类型边界收窄（`&str`/`[T;N]`/`fn`/`Option`/`Vec`/`&dyn Fn`/`&[T]`/`*const &[T]` 全可显示/路径/子 ref）+ `&dyn Trait` 形参/局部/`Option`/`&dyn Fn` 字段调试回归；无生产代码改动；`dap 47→49`；**新发现 3 个编译器核心缺口写入待修交主线**：`&dyn Trait` 字段/payload `E-TYPE-UNKNOWN`；`Vec<&dyn Trait>` `v[0].run` 误报 `E-DOUBLE-DROP`；`&dyn Fn` 字段/Vec 元素调用限制（→ 主线后续轮处理；`*p.f()`/函数调用归明确不做）。
- **修复 AI 待修专项 276（`44480ab`，续期窗口；仅测试）**：`&closure`/`&&dyn Fn`/`*const &dyn` 引用验证（实际使用后进 DWARF）+ `next` 语义回归（同一行多调用一次越过；return 行停在调用者调用行；`-g/-O0` 无尾调 `jmp`）；无生产代码改动；新端到端 `dap_closure_refs_and_dyn_ptr`、`dap_next_at_return_and_multicall`；`dap 45→47`；更正待修三处表述。
- **修复 AI 待修专项 275（`060b2d6`，续期窗口）**：`-g` 调试类型补齐——闭包（`closure fn(...)->... {code, env:(T...)}`）+ `&dyn Trait`/`&dyn Fn`（`{data,vtable}` 16B）+ 指向胖引用（`&[T] *`/`&str *`/`&dyn Fn(...) *`）；仅 `debug_*` 发射、不改语义/IR；新端到端 `dap_closure_dyn_and_fat_refs`（exit 37）；`dap 44→45`。
- **修复 AI 待修专项 274（`0cdb580`，续期窗口）**：`-g` 调试类型补齐——fn 指针（`fn(...) -> ...` 8 字节地址；`&fn = fn(...) *`；`Vec<fn>`/payload 地址）+ 指向数组的引用/指针（`&[T;N]`/`*const [T;N]` = `[T;N] *`；`*r`/`r[i]`/`(*r)[i]`/`pr[i]`）；仅 `debug_*` 类型发射、不改语义/IR；DAP `is_fn_ptr_type`/自动解一层；`dap 42→44`、`bin 60→61`。
- **修复 AI 待修专项 273（`6b914b1`，续期窗口首轮）**：DAP `next` 越过调用（call 指令识别 E8/FF /2 含 REX/66/67/段前缀、SIB/disp → 返回地址临时断点；单步到 call 不再 stepIn；同一行续步到行变化）；新单测+端到端 `dap_next_steps_over_indirect_calls`；`dap 41→42`、`bin 59→60`；新发现 LLVM 常量物化行表回跳（记待修，非 DAP）。
- **修复 AI 待修专项 272（`19f95f7`，收口）**：DAP 切片/载荷边界验证（`Vec<&[i64]>`/`Weird::Slice` 可展开+下标；fn 指针元素按 DWARF 类型名显示并明确报错）；新 `dap_edge_element_types_verified`；`dap 40→41`；待修清单 ⑦–⑩ 归位、`lanc test` 设计门/非 v1 清理；收口审计 `docs/l6/repair-final-audit-2026-12-19.md`；**130/130 额度用尽**。
- **修复 AI 待修专项 271（`e695469`）**：DAP `evaluate` 位运算 `& | ^ << >>`（整数；优先级与 Man parser 一致；移位 0..=127；`1<<63`→u64；非整数/越界/`~` 报错；char 算术按 Man 仍拒绝需 `as`）+ Vec 指针元素/嵌套 payload 深路径验证；`dap 38→40`、`bin 58→59`；`1369→1372`（R5 前）。
- **修复 AI 待修专项 270（`f82045f`）**：DAP `Vec`/`&[T]` 展开上限 8→32（`[0]..[min(len,32)-1]`；超 32 `... (N total)`；嵌套各层同规则；摘要仍前 8；下标求值不变）；`dap 37→38`；`1365→1366`（R4 前）。
- **修复 AI 待修专项 269（`b345a57`）**：DAP 固定数组 >32 字段/下标（`evaluate a[idx]` 任意合法下标；展开补 32+ 至 128，超 128 `... (N total)`）；`dap 36→37`、`bin 单测 57→58`；`1358→1360`。
- **主线 40 轮 · R2/40（2026-12-19）**：GL-11a **浮点常量运算 + 常量 `as` 转换**——浮点 `+ - * / %`/比较（NaN/±inf/`-0.0` IEEE；f32 按 f32、f64 按 f64）/一元 `-`；`as`：int↔int、int→float（单次舍入）、float↔float、float→int 截断（NaN/无穷/越界报错）、bool/char→int、整数 0→指针；**修 `float_const` NaN/±inf 非法 IR（P-19）**。新 `crates/lanc/tests/const_eval_float_cast.rs` **3 项**；`const_eval_ops.rs`/`const_static.rs` 旧边界更新；定向 **17/17**；证据 `docs/l9.5/gl-11a-const-eval-float-cast-2026-12-19.md`、21 §252、台账。**下一轮 R3：`const` 作数组长度**。
- **修复 AI 待修专项 268（`da28892`）**：DAP `evaluate` 寄存器求值（`$rax`/`$rip`/`$rsp`/`$r8` 等 17 个通用寄存器；表达式内参与运算/`as`；未知/缺名/非法目标报错）；`dap 35→36`、`bin 单测 56→57`；`1353→1355`。
- **主线 40 轮 · R1/40（2026-12-19）**：GL-11a **常量表达式运算**——整数 `+ - * / % & | ^ << >>` 与比较、一元 `-`（按位宽回绕）；`bool` `&&`/`||` 短路、`!`、`==`/`!=`；`char` 码点比较；溢出/下溢/除零/`MIN÷-1`/移位越界 → 编译期 `E-UNSUPPORTED`；常量运算用于 `const`/`static`/数组/结构体/重复初值、`const` 引用链与读取。新 `crates/lanc/tests/const_eval_ops.rs` **3 项**；`const_static.rs` 6 与 `const_static_repair.rs` 5 的边界更新；定向 **14/14**；证据 `docs/l9.5/gl-11a-const-eval-ops-2026-12-19.md`、21 §251、台账。**浮点常量运算/`as` 留 R2**。
- **修复 AI 待修专项 264（`cb0adee`）**：旧 `manc` 测试稳健化（静默空输出重试；P-18 缓解）；`cargo test -p manc` 58 项；证据 `docs/l6/repair-264-manc-ci-flaky-and-list-cleanup-2026-12-19.md`。
- **修复 AI 待修专项 265（`9f90d78`）**：`lanc test --retry <N>`（1..=20；失败重跑；`test_cmd` 18→19）；证据 `docs/l6/repair-265-lanc-test-retry-2026-12-19.md`。
- **修复 AI 待修专项 266（`94f56a6`）**：GL-11a 首刀遗留 3 项（二元/一元纯字面量期望类型传播；`static`/`const` 初值 `infer None` 兜底 `E-TYPE-MISMATCH`；未读 `const` 声明处常量性校验 + 读取去重）；新 `const_static_repair.rs` 5 项；`1343→1348`；证据 `docs/l6/repair-266-gl11a-const-static-leftovers-2026-12-19.md`。
- **修复 AI 待修专项 267（`d1e5128`）**：DAP `evaluate` 的 `as` 转换（整数截断/符号扩展、整数↔浮点、bool/char→整数；`as char`/`as bool`/指针等拒绝）；`dap 34→35`、`bin 单测 55→56`；`1348→1350`；证据 `docs/l6/repair-267-*.md`。
- **合并/清理**：`feature/gate-l` 已合并回 `main`，`Man语言开发-mainline` worktree 已删除；原目录继续。`main` 上无冲突标记；旧稿归档见文首。
- **待修清单交接**：GL-11a 首刀遗留的“需修复项”已直接写入 `Man语言-待修清单.md` §3.2（3 项，修复 AI 可认领）；主线继续项留在 evidence §6.2。
- **HANDOFF 重写（2026-12-19）**：本文件按新稿覆盖，只保留当前；旧稿（387 行）归档 `Man本地文件\HANDOFF-archive-20261219.md`。

## 3. 验证状态（2026-12-19 10:2x 核对；不要把“预期”写成“已通过”）

- **主线 R11 官方本地全量门**（2026-12-19 12:54–13:05；main `bbcf4a5` + R11 改动；默认 target、串行）：**exit 0 / 1404 passed / 0 failed / 6 ignored / 106 result 行 / 675.4s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**；R11 定向 `const_fn` 3/3；`l-frontend` 66（grammar_contract 4/4 含 G-S-36..38、contract 6/6）；`checks`+const/layout 系 402/1 ignored；clippy 0（首跑 3 个 `too_many_arguments` → 加 allow，R6 先例）。
- **R11 并发窗口如实记录**：修复 AI 277 在 12:51 提交 `23d1f0f`（仅测试：枚举 payload 类型边界 + `&dyn Trait`/`&dyn Fn` 调试回归；**无生产代码**；`dap 47→49`，+2；`bin` 仍 61）；门内晚编译的 `dap` 测试为 **49**（编入 277 的 +2）→ **门树 = `23d1f0f` + R11 `368bd21` = 最终树**；**1404 = 1399 + R11 3 + 277 2**。R11 提交只加自己的 17 个文件；**278 WIP（`emit.rs`/`dap.rs`/`tests/dap.rs`）未入 R11 提交**，由修复 AI 另行提交。
- **主线 R11 CI**：推送后触发（**pending**；R12 核对回填）。
- **当前全仓测试**：**1404**（确认：R10 1399 + R11 3 + 修复 AI 277 2；官方门 1404）；诊断码仍 **100**。
- **主线 R10 官方本地全量门**（2026-12-19 12:31–12:42；main `73d135a` + R10 改动；默认 target、串行）：**exit 0 / 1399 passed / 0 failed / 6 ignored / 105 result 行 / 649.1s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**；R10 定向 `layout_generic_len` 3/3 + `layout_in_len` 3/3 + `layout_builtins` 3/3；`l-frontend` 66；`checks`+const/layout 系 399/1 ignored；clippy 0。
- **R10 并发窗口如实记录**：门 12:31 启动；修复 AI 276 在 12:36 提交 `44480ab`（仅测试 `tests/dap.rs` +365 行；无生产代码改动；`dap 45→47`，+2；`bin` 仍 61）；门内晚编译的 `dap` 测试为 **47**（编入 276 的 +2）→ **门树 = `44480ab` + R10 `30fc699` = 最终树**；**1399 = 1394 + R10 3 + 276 2**。
- **主线 R10 CI**：推送后触发（**pending**；R11 核对回填）。
- **当前全仓测试**：**1399**（确认：R9 1394 + R10 3 + 修复 AI 276 2；官方门 1399）；诊断码仍 **100**。
- **主线 R9 官方本地全量门**（2026-12-19 12:16–12:23；main `2cf5b8a` + R9 改动；默认 target、串行）：**exit 0 / 1394 passed / 0 failed / 6 ignored / 104 result 行 / 425.8s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**；R9 定向 `layout_in_len` 3/3 + `layout_builtins` 3/3；`l-frontend` 66（grammar_contract 4/4 含 G-S-35、contract 6/6）；`checks`+const/layout 系 396/1 ignored；clippy 0。
- **R9 并发窗口如实记录**：门 12:16 启动；修复 AI 275 在 12:20 提交 `060b2d6`（`-g` 调试类型：闭包/`&dyn Trait`/`&dyn Fn`/指向胖引用；`emit.rs` debug；`dap 44→45`，+1；`bin` 仍 61）；门内晚编译的 `dap` 测试为 **45**（编入 275 的 +1 与 `emit.rs` 改动）→ **门树 = `060b2d6` + R9 `74c5935` = 最终树**；**1394 = 1390 + R9 3 + 275 1**。
- **主线 R9 CI**：run `50443119209`（写稿时 in_progress；R11 核对回填）；release `50443119190`；**R8 CI** `50441624129` **success**；**275 CI** `50442736254` **success**；**276 CI** `50444146625` **success**；**277 CI** `50445599110` **success**；**R10 CI** `50444866797` **success**。
- **当前全仓测试**：**1394**（确认：R8 1390 + R9 3 + 修复 AI 275 1；官方门 1394）；诊断码仍 **100**。
- **主线 R8 官方本地全量门**（2026-12-19 12:00–12:08；main `9aa15f9` + R8 改动；默认 target、串行）：**exit 0 / 1389 passed / 0 failed / 6 ignored / 103 result 行 / 438.5s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**；R8 定向 `layout_builtins` 3/3；`l-frontend` 66（grammar_contract 4/4、contract 6/6）；`checks`+const/layout 系 393/1 ignored；clippy 0。
- **R8 并发窗口如实记录**：门 12:00 启动；修复 AI 274 在 12:05 提交 `0cdb580`（`-g` 调试类型；`dap 42→44`、`bin 60→61`、`emit.rs` debug 发射）；门内晚编译的 `dap` 测试编入其 +2（42→44）→ **1389 = 1387 + 2**；其 `bin` +1 未入（bin 早期已编译为 60）。**最终树 = `0cdb580` + R8 `32a4d77`，全仓 1390 = 1387 + 274 3**；最终树由 R8 CI 验证（R9 可复跑门复核）。
- **主线 R8 CI**：run `50441624129`（写稿时 in_progress；R10 核对回填）；release `50441624150`；修复 AI 274 CI `50441258349` **success**；275 CI 推送后触发（待核对）。
- **当前全仓测试**：**1390 预期**（R7 1384 + R8 3 + 修复 AI 274 3；官方门 1389 见上）；诊断码仍 **100**。
- **主线 R7 官方本地全量门**（2026-12-19 11:40–11:50；main `6b914b1`（修复 AI 续期 273）+ R7 改动；默认 target、串行）：**exit 0 / 1384 passed / 0 failed / 6 ignored / 102 result 行 / 611.3s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**；R7 定向 `const_assert` 3/3；`l-frontend` 66 passed（含 contract/grammar_contract）；`checks` 363+1 ignored + const 系 = **390 passed / 1 ignored**；clippy 0。
- **R7 并发窗口如实记录**：门启动时修复 AI 273 为 WIP（`dap.rs`/`tests/dap.rs` 11:34 写完未提交）；门编译含其 `dap 41→42`/`bin 59→60`；门运行中 273 提交 `6b914b1`；核对提交前后 dap 文件 SHA-256 未变（`99FA801C…`/`CCB256F5…`）→ 门编译内容 = 273 提交内容；R7 提交 `89e044a` 在其之上，最终树 = 门树。**1384 = 1379 + 273 2 + R7 3**。
- **主线 R7 CI**：run `50440025701` **completed/success**（release `50440025722` success）。
- **诊断码**：**100**（`E-*` 97 + `W-*` 3；R7 新增 `E-ASSERT-FAILED`；已同步 18 章/`docs/l2/diagnostics.md`/AGENTS/`codes::ALL`）。
- **当前全仓测试**：**1384**（确认：R6 1379 + 修复 AI 273 `dap 41→42`/`bin 59→60` +2 + R7 3；官方门 1384 passed）。
- **主线 R6 官方本地全量门**（2026-12-19 11:20–11:29；main `d70abe2`（Lead 文档；含修复 AI 272 `19f95f7`）+ R6 改动；默认 target、串行）：**exit 0 / 1379 passed / 0 failed / 6 ignored / 101 result 行 / 482.4s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**；R6 定向 `const_enum` 3/3、`l-types`+`l-codegen-llvm` 89、`checks` 363+1 ignored + const 系 = 476 passed/1 ignored、clippy 0。
- **主线 R6 CI**：run `50438014326` **completed/success**。
- **当前全仓测试**：**1379**（确认：R5 1375 + 修复 AI 272 `dap 40→41` +1 + R6 3；官方门 1379 passed）。
- **主线 R5 官方本地全量门**（复跑 2026-12-19 11:01–11:10；main `ee0d528`（R5 提交，含 271 `e695469`）+ 干净工作树；默认 target、串行）：**exit 0 / 1375 passed / 0 failed / 6 ignored / 100 result 行 / 516.4s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**；R5 定向 `const_nested_read` 3 + `const_static` 6 = 9/9；`clippy -p l-mir` 0。
- **R5 首跑如实记录**：10:50–11:01 首跑（581.9s，exit 0，**1374 passed / 100 行 / `QUALITY GATE PASSED`**）发生在修复 AI 271 提交窗口：编译含其 `dap` +2（`running 40 tests`），未含其 `bin` +1（271 在门编译后提交）；R5 自身 3 项与既有/const/checks 全过。为得到与提交树一致的门数，11:01–11:10 在 `ee0d528` 干净树复跑：**1375 / `QUALITY GATE PASSED`**。
- **主线 R5 CI**：run `50436053284` **completed/success**。
- **当前全仓测试**：**1375**（确认：R4 1369 + 修复 AI 271 `dap 38→40`/`bin 58→59` 共 3 + R5 3；复跑门 1375 passed）。
- **主线 R4 官方本地全量门**（2026-12-19 10:38–10:47；main `f82045f` + R4 改动；默认 target、串行）：**exit 0 / 1369 passed / 0 failed / 6 ignored / 99 result 行 / 486.1s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**；R4 定向回归 **386 passed / 0 failed / 1 ignored**（`checks` 363+1 ignored + `const_eval_ops` 3 + `const_eval_float_cast` 3 + `const_static` 6 + `const_static_repair` 5 + `const_array_len` 3 + `const_len_expr` 3）；`grammar_contract` 4/4；`clippy`（changed crates）0。
- **主线 R4 CI**：run `50433842462` **completed/success**（release `50433842428` success）。
- **当前全仓测试**：**1369**（确认：1365 + 修复 AI 270 dap +1 + R4 3；官方门 1369 passed）。
- **主线 R3 官方本地全量门**（2026-12-19 10:15–10:24；main `b345a57` + R3 改动；默认 target、串行）：**exit 0 / 1365 passed / 0 failed / 6 ignored / 98 result 行 / 522.3s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**；R3 定向回归 **383 passed / 0 failed / 1 ignored**；`grammar_contract` 4/4；`l-types` 2 单测；`clippy`（changed crates）0。
- **主线 R3 CI**：run `50431475477` **completed/success**（2026-12-19 10:3x 核对）。
- **R3 首跑失败如实记录**：10:12 首跑（22.9s，exit 1）失败在 `cargo clippy`/`cargo test`——修复 AI 269 WIP `dap.rs` 测试编译错（`invalid format string`），非 R3；269 提交 `b345a57` 后 10:15–10:24 重跑全绿。
- **主线 R3 CI**：推送后触发（**pending**；R4 核对回填；GitHub API 10:11 起一度限流）。
- **当前全仓测试**：**1365**（确认：1358 + 修复 AI 269 dap/bin +2 + R3 3 + `l-types::const_eval` 2 单测；官方门 1365 passed）。
- **主线 R2 官方本地全量门**（2026-12-19 09:52–10:00；main `da28892` + R2 改动；默认 target、串行）：**exit 0 / 1358 passed / 0 failed / 6 ignored / 97 result 行 / 521.6s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**；R2 定向 17/17。
- **主线 R2 CI**：run `50429056611` **completed/success**、release `50429056642` success。
- **主线 R1 官方本地全量门**（2026-12-19 09:37–09:46；main `d1e5128` + R1 改动；默认 target、串行）：**首跑 1351 passed / 0 failed（96 行）但 `cargo clippy` 失败**（`eval_const_binary` 8 参数 > 7；修复：去掉 `expected`）→ **重跑 exit 0 / 1353 passed / 0 failed / 6 ignored / 96 result 行 / 503.8s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**。R1 定向 14/14；**R1 CI**：run `50427510466` **completed/success**、release `50427510496` success。
- **当前全仓测试**：**1358**（确认：1353 + 修复 AI 268 的 dap/bin +2 + R2 3；官方门 1358 passed）。
- **合并前官方本地全量门**（`feature/gate-l`，base `0695dfe+cb0adee`，隔离 target/TEMP、串行）：**exit 0 / 1342 passed / 0 failed / 6 ignored / 94 result 行 / 414.1s / 门后孤儿 0**。
- **合并 265 后本地**只跑定向：`test_cmd` **19/19**、`const_static` **6/6**、`cargo fmt --all -- --check` 0；**本地合并后全量门未重跑**。
- **合并后全量 1343 通过（已确认）**：合并提交 `d1c2f3d` 的 Windows CI `Tests` step **success**（`01:11:27Z→01:17:12Z`，job overall success；Ubuntu success；run `50423102495` **completed/success**）。1343 = 合并前官方门 1342 + 修复 265 新增 `test_cmd` 1 项（本地 `test_cmd` 19/19 已验）；`status/manifest.json` 的 `tests: 1343` 现为已确认值（不是预期）。
- **CI**：
  - `0695dfe` CI `50421074068` success；release `50421074010` success；
  - `cb0adee` CI `50421194701` success；`9f90d78` CI `50422706050` success；release `50422706154` success；
  - **合并提交 `d1c2f3d`** CI `50423102495`：**completed/success**（Windows Tests success + Ubuntu success）→ **合并后全量 1343 通过**；
  - 审计文档提交 `0fbf140` CI `50423489862`：Ubuntu success、Windows `Tests` **success**（整 run 收尾中；纯文档）。
- Gate-L 未过；无发布版本；P0 = GAP-03/07/25；GL-11a 🟡 部分；其余 GL/GL-08/09/10 未完成。

## 4. 下一步

- **主线 AI（自动下一轮）**：**R12/40**——GL-11a 收口审计/GAP-28 复核：`const fn` 扩展（循环/赋值 + fuel 续接、长度位置接 resolve；或 OQ-U-05 位域/OQ-U-06 const 泛型设计稿）；之后 P0 GAP-03/07/25 → GL-11b → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账 `docs/l9.5/mainline-40-rounds-2026-12-19.md` 推进。
- **修复 AI**：272（收口）`19f95f7`；**用户续期 130→160**；续期窗口 273 `6b914b1`（DAP `next` 越过调用；`dap 41→42`、`bin 59→60`）、274 `0cdb580`（`-g` 调试类型 fn 指针/数组引用·指针；`dap 42→44`、`bin 60→61`，+3）、275 `060b2d6`（闭包/`&dyn`/胖引用调试类型；`dap 44→45`，+1）、276 `44480ab`（仅测试：`&closure`/`&&dyn` 引用 + `next` 回归；`dap 45→47`，+2）、277 `23d1f0f`（仅测试：枚举 payload 类型边界 + `&dyn Trait`/`&dyn Fn` 调试回归；`dap 47→49`，+2；3 个核心缺口交主线）已提交；**278 WIP（`emit.rs`/`dap.rs`/`tests/dap.rs`，R11 提交时未入）由修复 AI 另行提交**；续期窗口 30 轮继续待修清单（DAP 剩余、LLVM 常量物化行表回跳新发现等）；只修支线，不碰主线 core。Lead 另有文档提交（UI 拆分/工作区，`135624a`/`d70abe2` 等），不要覆盖。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。

## 5. 双 AI 固定规则（简版）

- **同仓库同路径**：都在 `C:\Users\20823\Desktop\Man语言开发`；**不拆 worktree、不新建交接文件**。
- **分工**：主线 = Gate-L 大题；修复 = 待修清单/支线。**主线把需要修的功能直接写 `Man语言-待修清单.md` 原位置**；修复 AI 直接读、认领、修复、删除；主线自己继续的留 evidence。
- **写前排队**：抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读最新 → 改 → 原子写 → 释放；同一时间只一个 AI 写共享文件/提交/跑全量门。
- **提交**：只 `git add` 自己的文件；禁止 `git add -A`/`git add .`；WIP 未清零禁止 `github-sync.ps1`；禁止 `reset --hard`/`checkout -- .`/`clean`/`force push`/改 remote。
- **共享文件**：主线维护 `AGENTS.md`、`KNOWN_PITFALLS.md`、`HANDOFF.md`、`status/manifest.json`、`21-实测记录`、`workspace/`、三环、交接；`Man语言-待修清单.md` 两 AI 共用。修复 AI 的改动摘要交主线合并。
- **验收**：同一时间只一个全量门；轮末只清自己的测试孤儿（`a.out`/`lanc`/QEMU 等）；合并后由 Lead 跑全量门。
- **文档纪律**：当前值只引用 `status/manifest.json`；历史写入 `21-实测记录`；不要在新 HANDOFF 里保留旧“当前”段落。

## 6. 开工阅读顺序

1. 本文件（当前真相）
2. `status/manifest.json`（数字/门禁/阶段）
3. `AGENTS.md`（规则/边界/双 AI/孤儿清理）
4. `KNOWN_PITFALLS.md`（尤其 P-18）
5. 桌面 `Man语言-待修清单.md`（顶部规则 + §3.2）
6. 桌面 `Man三环Gate清单.md`
7. 规范：`C:\Users\20823\Desktop\Man语言设计文档\README.md` + 对应章；历史：`workspace/design/language/21-实测记录（第5轮）.md`

## 7. 关键路径

- 状态/门禁：`status/manifest.json`、`HANDOFF.md`、`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`（镜像 `workspace/planning/Man语言-待修清单.md`）
- 主线 40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`
- GL-11a 证据：`docs/l9.5/gl-11a-const-static-2026-12-19.md`、`docs/l9.5/gl-11a-const-eval-ops-2026-12-19.md`（R1）、`docs/l9.5/gl-11a-const-eval-float-cast-2026-12-19.md`（R2）、`docs/l9.5/gl-11a-const-array-len-2026-12-19.md`（R3）、`docs/l9.5/gl-11a-const-len-expr-2026-12-19.md`（R4）、`docs/l9.5/gl-11a-const-nested-read-2026-12-19.md`（R5）、`docs/l9.5/gl-11a-const-enum-2026-12-19.md`（R6）、`docs/l9.5/gl-11a-const-assert-2026-12-19.md`（R7）、`docs/l9.5/gl-11a-layout-builtins-2026-12-19.md`（R8）、`docs/l9.5/gl-11a-layout-in-length-2026-12-19.md`（R9）、`docs/l9.5/gl-11a-layout-generic-2026-12-19.md`（R10；含 GAP-28 审计；19 §4.10 OQ-U-05/06）、`docs/l9.5/gl-11a-const-fn-2026-12-19.md`（R11；`const fn` 最小可用 + fuel；P-27）
- 修复证据：`docs/l6/repair-264-*.md`、`docs/l6/repair-265-*.md`、`docs/l6/repair-266-gl11a-const-static-leftovers-2026-12-19.md`、`docs/l6/repair-267-*.md`、`docs/l6/repair-269-dap-large-arrays-2026-12-19.md`、`docs/l6/repair-270-dap-vec-expansion-32-2026-12-19.md`、`docs/l6/repair-271-*.md`、`docs/l6/repair-272-*.md`、`docs/l6/repair-final-audit-2026-12-19.md`、`docs/l6/repair-273-dap-next-over-calls-2026-12-19.md`、`docs/l6/repair-274-dwarf-fnptr-arrayptr-2026-12-19.md`、`docs/l6/repair-275-dwarf-closure-dyn-fatptr-2026-12-19.md`、`docs/l6/repair-276-dap-refs-and-return-call-2026-12-19.md`、`docs/l6/repair-277-enum-payload-and-dyn-boundaries-2026-12-19.md`
- 历史：`workspace/design/language/21-实测记录（第5轮）.md`、`docs/l9.5/final-audit-2026-12-18-100.md`
- 桌面归档：`Man本地文件\desktop-merged-20261219\`；旧 HANDOFF 归档：`Man本地文件\HANDOFF-archive-20261219.md`
