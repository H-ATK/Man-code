# 12 代码生成、ABI、目标与引导

> 性质：规范正文（后端/ABI/目标/引导规格；实现现状与缺口逐条标注）
> 状态源：status/manifest.json + HANDOFF.md（本文校准 2026-12-14）
> 本次大改：2026-12-14（对齐事实、去自评、去多真源、标 GAP）

> **本章地位**：把「typed MIR」变成「能在目标上跑起来的字节」这一段的完整规格。
> 上游是 09（MIR）、06（类型与布局）、11（失败语义）；下游是 13（运行时符号）、14（CLI）、15（测试门）。
>
> **一句话**：后端的唯一职责是**查表**——类型查 `layout_of`、指令查 MIR 的 `TyId`、目标查 `TargetSpec`。
> 任何"现场推断"都是本章的 P0。

| 项 | 值 |
|---|---|
| 章节状态 | 🟡 规格已定，实现有明确缺口（§12.8）；**GAP-01/02 已关闭（第 133/138 轮）；剩余安全/并发缺口见 GAP-03/07，ABI/FFI 见 GAP-10，CLI/target 见 GAP-16** |
| 事实基线 | 仓库 `C:\Users\20823\Desktop\Man语言开发`；**测试数以 `status/manifest.json` 为准（本文校准 2026-12-14）**；历史：827 条（2026-12-11，`5e7b482`），不是当前值 |
| 主要源码 | `crates/l-codegen-llvm/src/{lib,ty,emit}.rs`、`crates/lanc/src/{main,image}.rs`、`boot/` |
| 主要测试 | `crates/l-codegen-llvm/tests/{ty,emit}.rs`、`crates/lanc/tests/{cli,boot,qemu,interrupts,usermode,checks}.rs` |
| 设计来源 | 原文档 §3.3/§3.4、§4.2、§5.8、§7.6、§8.2、§8.4、§8.5、§13、§17.7；仓库 `docs/l4/llvm-design.md`、`docs/l0/04-target-abi.md`、`docs/l5b/boot-*.md`、`docs/l5b/interrupts-design.md`、`docs/l5c/usermode-design.md`、`docs/l7/release-design.md` |
| 状态标记 | ✅ 已实现且有测试证据 · 🟡 部分实现 · ⬜ 计划 · ⛔ 明确不做 · ⚠️ 未核实/冲突 |

---

## 12.1 范围与目标

### 12.1.1 本章管什么

| # | 管的内容 | 交付形态 |
|---|---|---|
| 1 | 后端形态选择：文本 LLVM IR、结构化生成、迁移到 LLVM-C 的硬门 | 规则 + 迁移判据（§12.3.1） |
| 2 | `TyId` → LLVM 类型映射（**穷尽**，禁 `_ =>`） | 全量表（§12.4.1）+ 契约（§12.3.2） |
| 3 | MIR 每条 `Statement`/`Rvalue`/`Terminator`/`Projection` → IR 形状 | 逐条表（§12.4.2） |
| 4 | 调用约定、结构体按值传递/返回、`extern "C"`、`repr(C)`、函数属性 | ABI 规格（§12.3.4、§12.4.3） |
| 5 | 入口：`_start` 桩、`#[entry]`、`main` 不硬编码、`#[interrupt]` 桩、`#[naked]` | 桩生成规格（§12.3.5） |
| 6 | `asm!`：约束语法、LLVM 映射、`options(...)`、RSP/RBP 硬规则、符号引用 | 约束表（§12.4.5） |
| 7 | 目标：`TargetSpec` 字段、Tier 分级、triple 矩阵、交叉编译现状 | 目标表（§12.4.4） |
| 8 | 引导管线（x86_64 现状写全）：32 位加载器 + 内嵌 64 位 blob、基址单一来源、链接期 ASSERT | 管线 + 命令序列（§12.3.7、§12.4.6） |
| 9 | 失败语义在 codegen 的边界：sema 接受/codegen 拒绝 = P0；`E-NO-PANIC-HANDLER`；未定义符号 | 边界表（§12.5.3） |
| 10 | 调试/优化：DWARF 路线、`-g`、`-O*`、`-mno-sse*`、静态链接、`--loop-vec-width`、LTO/PGO 规划 | 开关表（§12.3.9） |
| 11 | 后端路径上的诊断码（与仓库核对，缺的标 ⬜） | 诊断表（§12.4.9） |

### 12.1.2 本章不管什么

| 不管的内容 | 归哪章 | 理由 |
|---|---|---|
| 类型规则、`layout_of` 算法、`repr` 语义 | 06 | 本章只**消费** `layout_of`，不定义布局 |
| MIR 指令集定义、验证器、Drop/Storage 规则 | 09 | 本章只**消费** MIR；MIR 变体增删必须同步本章表 |
| 失败三分类的完整矩阵、panic 契约 | 11 | 本章只描述检查失败**落到哪条 IR** |
| `lanc` 全部子命令、诊断渲染、JSON 格式 | 14 | 本章只描述与产物相关的开关 |
| `core`/`alloc`/`std` 的具体 API、格式化 sink | 13 | 本章只规定**符号/内建**怎么出现 |
| 基准方法学与性能门阈值 | 15、`docs/l7/release-design.md` | 本章只登记旋钮与实测数字 |
| L8–L10 的 `String`/`Vec`/`dyn`/宏 | 13、17 | 本章只给它们留 ABI/布局位 |

### 12.1.3 读者与前置

- **必读前置**：09（MIR 形状）、06 §3.3（布局）、11 §2（失败三分类）。
- **建议同时打开**：`docs/l4/llvm-design.md`（L4 的原始设计，本章是它的规格化 + 现状核对）。
- **系统实现者**：先读 §12.3.7 引导管线与 §12.5.3 失败边界，再读 13 章。

### 12.1.4 术语（首次出现给英文）

| 术语 | 英文 | 本章含义 |
|---|---|---|
| 地点 | Place | MIR 的可赋值位置：`local + projections`，每层带 `TyId` |
| 右值 | Rvalue | MIR 的"算一个值"的指令 |
| 终结符 | Terminator | 基本块的最后一条（分支/返回/不可达） |
| 类型映射 | type mapping | `TyId` → LLVM 类型文本的**唯一**函数 |
| 自由站立 | freestanding | 不链接 libc/CRT、不假设宿主环境的产物 |
| 目标描述 | `TargetSpec` | triple/data layout/CPU/features/reloc/panic/脚本/入口 |
| 引导桩 | boot stub | 入口 `_start` 的 naked 函数，负责建栈、清 `.bss`、跳真入口 |
| 桩符号 | `_isr` | `#[interrupt(N)]` 生成的 `<name>_isr` naked 桩（**无** `l.` 前缀） |

### 12.1.5 成功判据（本章的 Done 定义）

| # | 判据 | 当前 |
|---|---|---|
| D1 | 每个 `TyData` 变体都有 LLVM 类型或**显式拒绝**（无 `_ =>`） | ✅ `llvm_ty` 穷尽；`Format` 显式 panic（`Str` L8b 起有胖指针类型 `{ i8*, i64 }`） |
| D2 | 每条 MIR 指令/右值/终结符在 §12.4.2 有对应行 | ✅ 表已覆盖 14 + 4 + 4 + 3 |
| D3 | `--emit-ir` 产物过 `llvm-as` | ✅ 测试级（`assert_llvm_as_accepts`）；⬜ 驱动内未跑 |
| D4 | 裸机镜像 QEMU 串口输出 `M`（现为 `BLM`） | ✅ `qemu.rs`/`boot.rs` |
| D5 | 产物无 libc/CRT、无动态段、入口 == `_start` | ✅ `cli.rs` 四条；🟡 未定义符号靠链接器拦（无测试、无码） |
| D6 | `-O0` 与 `-O2` 行为一致 | ✅ `qemu.rs::optimization_levels_behave_the_same` |
| D7 | `TargetSpec` 是一等输入、data layout 来自 LLVM | ⬜ 现为硬编码常量（§12.8 P1-2 / **GAP-16**） |
| D8 | `asm!` 全部约束语义生效 | 🟡 `in`/`out`/固定寄存器 ✅；`clobber("memory")` ✅（第 146 轮，普通 asm 默认 `~{memory}`）；`inout`/`lateout`/其它 `clobber` **显式 `E-UNSUPPORTED`**（P0-12；实现待 L8） |
| D9 | 后端错误全部有诊断码 | ⬜ 现为无码 `eprintln!`（§12.4.9） |
| D10 | `extern "C"`/`#[no_mangle]` 可用 | 🟡 `extern "C"` 定义/只声明/声明块均可用且不 mangle，`#[no_mangle]` 生效；缺 ABI 版本化/双向互测（22 章 GAP-10） |

---

## 12.2 约束与不变量

### 12.2.1 继承的十条不变量在本章的落点

| # | 原文档 §1 不变量 | 本章怎么落实 | 检测点 |
|---|---|---|---|
| 1 | 类型随值走 | codegen 只从 `Place`/`Operand`/`Rvalue.ty` 取 `TyId`；无 `infer_*` | 代码审查 + §12.8 P1-1 的反例清单 |
| 2 | 单一布局源 | GEP 一律字节偏移；`alloca` 的 `align` 取 `layout_of`；不定义第二套尺寸 | `field_access_uses_byte_offsets_and_no_inbounds` |
| 3 | 检查=可降级 | `--check` 停在借用检查之后、codegen 之前；`emit_*` 里没有"检查通过但生成失败"的分支 | `--check` 与全量编译的退出码对照（§12.7.3 ⬜） |
| 4 | 无隐藏成本 | 每条 MIR 指令的 IR 行数可数；聚合搬运不引 `memcpy`；格式化不建中间 `String` | §12.4.2 的"IR 形状"列就是成本表 |
| 5 | 安全分层 | `asm!` 在 user 域被拒（`E-DOMAIN-VIOLATION`）；`unsafe` 只影响裸指针解引用 | `checks.rs` 域测试 |
| 6 | 能力不是布尔 | `Cap<T>` 映射 `ptr`、按指针宽度布局、不模仿 C 结构 | `pointers_are_opaque` |
| 7 | 运行时不是语言 | 失败统一跳 `@l.panic`（用户提供）；不硬编码 `printf`/`stdout` | `division_without_panic_handler_is_rejected` |
| 8 | 目标/入口/ABI 一等 | `#[entry]`/`#[naked]`/`#[interrupt]` 是代码生成属性；入口符号由链接脚本 `ENTRY(_start)` 决定 | `entry_point_is_the_start_symbol` |
| 9 | 静默错值是 P0 | 类型/布局不一致时显式 panic 或报错，绝不发"差不多"的 IR | §12.5.3 |
| 10 | 文档从代码生成 | 本章表格与 `emit.rs`/`ty.rs` 一一对应；诊断码表以 `codes::ALL` 为准 | 契约测试（15 章） |

### 12.2.2 本章新增约束

| 编号 | 约束（必须） | 违反后果 | 检测 |
|---|---|---|---|
| **B-1** | `TyId` → LLVM 类型只经 `llvm_ty`；其他模块不许判断宽度 | 两套宽度规则 → 静默错值 | `grep` 审查 + 类型表测试 |
| **B-2** | 布局数字只来自 `layout_of`/`field_offset`/`enum_payload_field_offset`；codegen 不重算偏移 | 布局漂移 | 字节 GEP + 交叉验证测试 |
| **B-3** | 所有 GEP 是**字节** GEP 且**不加 `inbounds`** | MMIO/越界指针被优化成 UB | `field_access_uses_byte_offsets_and_no_inbounds` |
| **B-4** | 不把窄标量提升到 `i64`；需要更宽时显式 `zext`/`sext` | 宽度到处要记 → Man 的老 bug | `integer_widths_match` |
| **B-5** | 失败路径必须是 **CFG 分支**到 panic 入口，不能是块内断言 | 与 11 章失败模型不一致 | §12.4.2 + `mir_shows_the_division_check` |
| **B-6** | freestanding 产物里不许出现 `memcpy`/`memset`/`memcmp`/`printf` 等库符号 | 裸机链接失败 | 🟡 链接器默认拒绝未定义符号，但无测试、无诊断码（§12.8 P1-3） |
| **B-7** | 不生成 `main`；入口由 `#[entry]` + 链接脚本决定 | 隐式启动代码 → 不确定性 | `mangle` + `entry_point_is_the_start_symbol` |
| **B-8** | `asm!` 模板原样透传；操作数顺序即 `$0..$n`；不解释模板内容 | 语义不可预测 | `asm_input_shows_in_ir` 等 5 条 |
| **B-9** | 目标相关的一切（data layout/triple/CPU/features）来自输入，不写死在 codegen | 换目标静默错 | ⚠️ 现为硬编码（§12.5.3 F-6） |
| **B-10** | 每份 IR 必须能被 `llvm-as` 接受；语法错误算 bug，不许"人工修一下" | 下游工具链行为不可控 | 测试级 ✅ / 驱动内 ⬜ |
| **B-11** | 任何"语义层接受、代码生成拒绝"都是 **P0**，必须改成两边一致 | 规划明令 | 反例台账 §12.8 |
| **B-12** | 符号命名是契约：普通函数 `l.<name>`、panic `l.panic`、入口桩 `_start`、中断桩 `<name>_isr`、全局**不 mangle** | 汇编期 `undefined symbol` 或取错地址 | `interrupts.rs` 的 `leaq <fn>_isr`；⚠️ **当前只有 `l.<name>` 一级前缀，D31 的包前缀/泛型后缀未实现 → GAP-10** |
| **B-13** | 同一函数名不得同时 `declare` 与 `define`（`llvm-as` 判重复定义） | 整份 IR 不合法 | `emit_module_opts` 的注释与实现 |
| **B-14** | 后端不得依赖宿主路径（`boot/` 用 `include_str!` 嵌入） | 装完的编译器找不到源码树 | `image.rs` + `loader_base_comes_from_the_shipped_loader_ld` |

### 12.2.3 现状里已经违反约束的点（先记账，§12.8 给修法）

| 位置 | 现象 | 违反 | 严重度 |
|---|---|---|---|
| `emit.rs:1342` `int_bits` | `_ => 64` 兜底：`Struct/Enum/Tuple/Array` 落到 64 位 | B-1 的精神（禁 `_ =>`） | P1：目前只在 `Cast` 的整数路径调用，非整数 cast 会被 checker 拦 |
| `emit.rs:280` `param_attrs` | `_ => {}`：非引用/非标量参数没有属性 | B-1 精神 | P2：只是少发属性，不产生错值 |
| `emit.rs:1312` `find_ty` | 找不到就返回 `TyId(0)` | B-1/9 | P1：`Bool`/`Char`/`Unit` 常量若类型表为空会拿到错类型 |
| `emit.rs:34` `emit_module_opts` | `llvm.memcpy` 无条件 `declare`，但全文没有调用点 | B-6 的"不留无用声明" | P2：声明本身不产生符号，但会误导 |
| `lanc/src/main.rs:70` `DATALAYOUT` | 常量写死 x86_64 SysV data layout | B-9、`docs/l0/04` §2 硬规则 | P1：交叉目标布局会错 |
| `l-hir/src/resolve.rs:2145-2175` | `inout`/`lateout`/`clobber` **曾静默丢弃**（P0-12 已修：现显式 `E-UNSUPPORTED`） | 原文档 §7.6「不能假装支持」 | ✅ 已关闭（见 §12.8 P0-1） |
| `emit.rs:1141` 枚举 tag | 固定按 `i32` 读偏移 0 | 与 06 的 tag 布局耦合 | 记录：布局改则此处必须改 |
| `lanc/src/main.rs:1006` `find_tool` | 找不到工具时返回裸名字，由 `Command` 报错 | 诊断质量 | P3 |

---

## 12.3 规范正文

> 本节用「必须 / 应当 / 可以」写规则；结构化清单在 §12.4，三分类判定在 §12.5。
> 每条规则后面括号里是**当前实现落点**，没有落点的直接标 ⬜。

### 12.3.1 后端形态：v0 文本 IR，v0.5 迁 LLVM-C

**R-12.3.1-a（必须）后端在本阶段输出文本 LLVM IR。**
理由（原文档 §8.2）：文本 IR 依赖为零、`--emit-ir` 白送、IR 可读可测；代价是属性/元数据手写难维护、每 TU 起进程。**DWARF 行表已用文本 IR 手写 DI\* 实现**（§12.3.9-a），"文本 IR 做不了 DWARF"的旧说法已删除；变量/参数位置表仍未做。
当前实现：`crates/l-codegen-llvm/src/emit.rs::emit_module_opts` 返回 `String`。

**R-12.3.1-b（必须）生成过程必须是"结构化的"，不许把语义信息拼进字符串再拼回来。**
原文档的原话是「**结构化 builder** 生成文本 IR（不是字符串拼接）」。当前实现的真实形态是：

```text
FnCtx { types, f, out: String, next_tmp: u32, slots: Vec<String>, ... }
  ├─ tmp()        → %t0, %t1 … 唯一编号
  ├─ place_addr() → 只经 layout_of 给的 offset/stride 发字节 GEP
  ├─ emit_stmt()/emit_rvalue()/emit_term() 逐条发一行
  └─ 所有类型都经 llvm_ty(types, ty)
```

⚠️**冲突（记 D19+ 待评审）**：这不是 builder——没有 IR 值对象、没有 SSA 名字作用域检查，是**受约束的字符串拼接**。
它满足"语义信息不来自字符串"（类型/偏移都从表里查），但不满足"结构化"的字面要求。
建议（`D19+（待评审）`）：
- 近期：把 `%tN` 包成 `IrValue(&str)` newtype、把行生成收进 `IrWriter`，禁止裸 `push_str` 出现在 `emit_*` 之外；
- v0.5：迁 LLVM-C 后由 `inkwell`/`llvm-sys` 的 builder 承担，文本后端保留为 `--emit-ir` 的调试输出。

**R-12.3.1-c（硬门）出现下列任一需求时，**必须**迁 LLVM-C（不得在文本层硬撑）：**

| 迁移触发条件 | 为什么文本层做不到 | 关联验收 |
|---|---|---|
| 跨模块 LTO | 需要 bitcode 输入与链接期 pass 管理，文本层只能做 `-flto` 的假动作 | §12.3.9 |
| PGO | 需要 profile 元数据 + 二次编译注入 | §12.3.9 ⬜ |
| 需要精确控制属性/元数据（`!range`、`!nonnull`、`llvm.loop.*` 全量） | 元数据编号手工分配（当前 `next_meta = 900000` 起步）易冲突 | `loop_hint_is_emitted_for_simple_loops` |
| 每个 TU 起进程成为瓶颈（大项目编译时间） | 需要进程内模块管理 | 15 章编译时间门 |

> **源码级调试不再是迁移触发条件**：`-g` 的行表已经用文本 IR 手写 DI\* 实现（`emit.rs` 的 `DICompileUnit`/`DISubprogram`/`DILocation`）；只有"变量/参数位置表、内联链"这类更细的元数据可以考虑迁 LLVM-C 后再补。

**R-12.3.1-d（必须）三层验证，缺一不算完成：**

```text
第 1 层  MIR 验证器        crates/l-mir/src/verify.rs（9 项独立检查）
第 2 层  IR 语法           llvm-as 接受（当前是测试级，见 §12.8 P1-3）
第 3 层  行为              clang -O0/-O2 → 宿主运行 / QEMU 串口 / readelf 结构断言
```

**R-12.3.1-e（必须）驱动必须允许"只看中间产物"：** `--emit-mir`、`--emit-ir`、`--emit-asm`、`--check`。
⚠️**冲突**：原文档 §8.5 写的是 `--emit=ir/mir/ast`；实际 CLI 是 `--emit-ir`/`--emit-mir`/`--emit-asm`（连字符、无 `--emit=`、**无 `ast`**）。以仓库为准，14 章统一口径。

### 12.3.2 类型映射规范

**R-12.3.2-a（必须）`TyId → LLVM 类型`只有一个实现点：** `crates/l-codegen-llvm/src/ty.rs::llvm_ty`。
其他任何地方都不许判断宽度/符号性来"顺手选个类型"。§12.4.1 是该函数的对照表，**改一处必须改两处**。

**R-12.3.2-b（必须）`match TyData` 必须穷尽，禁用 `_ =>`。**
实现现状：`llvm_ty` 对 15 个变体逐一列出（✅ 无 `_`），`Format`/`Str` 走 `panic!` 而不是返回假类型。

**R-12.3.2-c（必须）`bool` 映射 `i8` 而不是 `i1`。**
理由：`layout_of(bool) = {size:1, align:1}`；`i1` 的内存占用/对齐在 LLVM 里有额外规则，挡在类型层更安全。
所有比较指令产出 `i1` 后必须 `zext i1 → i8` 再存进 `bool` 槽（§12.4.2 `Binary` 行）。

**R-12.3.2-d（必须）`()`/`!` 没有值：** 返回位置写 `void`，字段位置不占空间，且**不能 `alloca void`**。
实现：`emit_fn` 对 `returns_void` 的 local 跳过 `alloca`（`emit.rs:460`）。

**R-12.3.2-e（必须）`str`/`Format` 没有布局，禁止进入 codegen。**
- `layout_of` 对它们 `panic!`（`l-types/src/lib.rs:339-340`）；
- `llvm_ty` 对它们 `panic!`（`ty.rs:32-33`）；
- 语义层先拦：`let s = "abc"` → `E-UNSUPPORTED`（`lower.rs:711`）；`Format` 当值 → `E-FORMAT-MISUSE`（`lower.rs:719`）。
这三层是**故意的重复**：任何一层漏了都要响，而不是发一个 `ptr` 冒充字符串。

**R-12.3.2-f（必须）名义类型用具名 LLVM struct：** `%struct.<StructId>`、`%enum.<EnumId>`，定义集中在模块头部（`llvm_typedefs`）。
struct 用**字段类型**定义，让 LLVM 自己算布局，再与 `layout_of` 交叉验证（`llvm_width_agrees_with_layout`、`typedefs_pass_llvm_as`）。

**R-12.3.2-g（必须）enum 的 LLVM 类型是 `{ i32, [N x i8] }`：** tag 固定 i32@0，payload 字节数组长度 = `round_up(size-4, align)`。
这与 06 章 `define_enum` 的布局一一对应；`Rvalue::EnumTag` 固定 `load i32, ptr base`，`EnumPayload` 用布局给的 offset。

### 12.3.3 指令降级规范

**R-12.3.3-a（必须）每条 MIR 指令/右值/终结符都有唯一 IR 形状，逐条见 §12.4.2。**
新增 MIR 变体时：① `emit_rvalue`/`emit_stmt`/`emit_term` 的 `match` 因不穷尽而编译失败；② 在 §12.4.2 加行；③ 加 `llvm-as` 测试。

**R-12.3.3-b（必须）失败检查在 MIR 里，codegen 不插检查。**
除零/`MIN / -1`/移位越界/溢出/`f as iN` 的检查全部由 `crates/l-mir/src/lower.rs` 生成 CFG：

| 检查 | MIR 生成函数 | 失败路径 |
|---|---|---|
| 除数 ≠ 0 | `check_nonzero`（`lower.rs:1204`） | `branch_on(ne, trap_block)` |
| `MIN / -1`、`MIN % -1` | `check_min_div`（`lower.rs:1429`） | 同上 |
| 移位量 < 位宽 | `check_shift_range`（`lower.rs:1501`） | 同上 |
| 乘法溢出（debug） | `Rvalue::OverflowFlag`（`llvm.*mul.with.overflow`） | `SwitchInt` 到失败块 |
| 加法/减法溢出（debug） | 符号位技巧：`x1 = l ^ t`、`x2 = t ^ r`，判 `x1`/`x2` 符号（`lower.rs:1320+`） | 同上 |
| `f as iN` 的 NaN/越界 | `check_float_to_int`（`lower.rs:1228`） | 三段检查（非 NaN、≥lo、<hi） |

失败块是**函数级复用**的（`trap_block` 只建一个），块里只有 `Statement::Panic` + `Unreachable`（`lower.rs:1728-1732`）。
codegen 对 `Statement::Panic` 只发 `call void @l.panic()`，对 `Unreachable` 发 `unreachable`。

**R-12.3.3-c（必须）`Rvalue::OverflowFlag`（乘法与 `checked_*`）用 LLVM 溢出内建，不用"算出结果再比"。**
加法/减法的 debug 检查不用 intrinsic，而用符号位技巧（`x1 = l ^ t`、`x2 = t ^ r` 判同号），但**CFG 形状完全一样**（分支到失败块）。

```llvm
%pair = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %l, i64 %r)
%o    = extractvalue { i64, i1 } %pair, 1
%b    = zext i1 %o to i8            ; bool 是 i8
; 随后由 MIR 的 SwitchInt 发 br i1（bool 特例）到失败块
```

符号性由 `types.signedness(ty)` 决定 `s`/`u` 前缀；名字按 `op` 取 `add`/`sub`/`mul`（`emit.rs:779-803`）。
当前实际到达这里的只有**乘法**与 `checked_*`（加法/减法走符号位技巧）。

**R-12.3.3-d（必须）聚合搬运用"整体 load + store"，禁止 `llvm.memcpy`（freestanding 约束）。**
`Rvalue::Aggregate`/`Rvalue::Repeat`/聚合类型的 `Use` 三条分支都必须走整体搬运：

```llvm
%t = load %struct.0, ptr %src
store %struct.0 %t, ptr %dst
```

理由（`emit.rs:664-670` 注释 + AGENTS 记录）：`memcpy` 在 freestanding 下会变成未定义符号 `memcpy`，裸机链接失败。
**历史 P0**：`Repeat`（`[v; N]`）漏了这条分支，掉进 `store ptr` 兜底，把指针写进数组槽 → 通过引用读到垃圾。
回归测试 `repeat_array_literal_is_copied_not_pointer_stored`。

**R-12.3.3-e（必须）`Rvalue::Repeat` 只支持常量初值，且非零初值展开上限 1024。**
零值 → `zeroinitializer`（`zero_repeat_uses_zeroinitializer_not_n_allocas`）；非零 → 常量数组 `[i32 1, i32 1, ...]`；超过 1024 → `panic!`（**当前是宿主编译器 panic，不是诊断码**，见 §12.8 P1-5）。

**R-12.3.3-f（必须）`&mut T` → `noalias`；`&T` → `nonnull` + `dereferenceable(sizeof T)`；标量 → `noundef`；裸指针 `*T` 什么都不发。**
这是"陈述语言层已经保证的事实"，不是给 LLVM 下命令（`docs/l7/release-design.md` §2.13g）。
实现：`param_attrs`（`emit.rs`）；**参数属性自第 134 轮起默认关闭**（`CodegenOptions::param_attrs=false`），`--param-attrs=on` 才发射 `noalias`/`nonnull`/`dereferenceable`（实验性；与 GAP-02 是否关闭无关，等独立复核/基准再谈默认开启）。`noundef` 与借用无关，照发。属性写在**类型之后、名字之前**：`ptr nonnull dereferenceable(8) noalias noundef %p0`。
⚠️**风险（必须与 10 章交叉看）**：这些属性是**优化假设**。**GAP-01/GAP-02 已关闭（第 133/138 轮）**：返回引用由 `E-BORROW-ESCAPE` 保守拒绝；借用检查已迁移到按块数据流 + 投影 provenance-lite；`noalias`/`nonnull`/`dereferenceable` **仍默认不发射**（第 134 轮起 `--param-attrs=on` 显式实验性开启），等独立复核/基准后再谈默认开启；GAP-03/07 等未关闭前仍不得宣称"安全子集无 UB"。

**R-12.3.3-g（必须）比较/除法/右移按**操作数**的符号性选指令，不按结果类型。**
`a < b` 的结果是 `bool`，从结果查符号性会永远得到"无符号"。实现：`operand_ty(lhs)`（`emit.rs:830-833` 注释）。

**R-12.3.3-h（必须）浮点：** `fadd/fsub/fmul/fdiv/frem`；比较用 `fcmp o*`，**`Ne` 用 `une`**（NaN 时也算不等）；浮点除零**不检查**（IEEE：inf/NaN）。

**R-12.3.3-i（必须）`SwitchInt` 的 `bool` 特例必须发 `br i1`，不能 `zext + switch i8`。**
`switch i8` 会挡住 SimplifyCFG/循环规范化 → 除法的窄化与向量化都不发生（实测 `loop_mix` 0.82、`bytescan` 0.81）。
实现：`emit_term` 里 `bool && targets.len()==1 && targets[0].0==0` → `icmp ne i8 %v, 0` + `br i1`（`emit.rs:1250-1275`）。

**R-12.3.3-j（必须）循环向量宽度提示只挂"简单循环"，默认宽度 4（`0` 显式关）。**
条件：`loop_vec_width > 0`、`bu <= bi`（回边）、`(bu+1..=bi)` 内没有 `SwitchInt`。
理由：全局强制会让分支密集循环崩塌（`nested_if` 1.28→0.39）；所以默认取保守宽度 4，`auto` 才按 target 原生位宽推。实现：`emit_term` 的 `Goto` 分支。

### 12.3.4 ABI 规范

**R-12.3.4-a（必须）语言内部 ABI 不对外。** 内部函数用 LLVM 默认调用约定（x86_64 上即 SysV），符号一律 `l.<name>`；
不承诺跨编译器版本的函数符号/传参方式（`docs/l0/04-target-abi.md` §1）。

⚠️**mangling 已知缺口（2026-12-14 校准）**：当前实现**只有** `l.<name>` 一种前缀（`emit.rs:1457-1477`：`_start`/`main` 保留原名；`#[no_mangle]`/`extern "C"` 不加前缀；`#[entry]` 为 `l.<name>`；panic 固定 `l.panic`），**没有** 19 章 D31 设计的包前缀/泛型后缀/转义。后果：来自不同包的两个同名 `fn helper()` 会得到同一个符号 `l.helper` → 跨包撞符号/静默合并。这是 §12.2.2 B-12 契约尚未实现的另一半，登记 22 章 **GAP-10**（与 FFI/ABI 版本化同条）。

**R-12.3.4-b（必须）结构体按值传参/返回交给 LLVM 后端分类，本层不手写 `sret`/`byval`。**
`fn_params` 直接用 `%struct.N` 作参数类型，`fn_ret` 直接用 `%struct.N` 作返回类型；SysV 的"≤16 字节拆两个八字节 / >16 字节走内存"由后端完成。
理由：手写分类就是第二套 ABI；而布局已经由 `layout_of` 与 LLVM typedef 交叉验证过。
⚠️未验证：目前**没有任何测试**用 C 侧（clang 编译的 `.c`）与本产物互调结构体，属 §12.8 ⬜。

**R-12.3.4-c（必须）`extern "C"` 的语义是"按目标 C ABI 声明/定义"，不是"加个字符串"。**
当前实现（2026-12-14 校准）：parser 接受 `extern "C"`（`parser.rs:721-770` 定义/只声明、`:633-698` 声明块），存进 `FnDecl.abi`/`HirFnDecl.abi`；
- **定义**：`extern "C" fn` 带函数体 → 符号**不 mangle**（`emit.rs` 的 `fn_symbol` 走 `is_extern_c` 分支）；
- **只声明**：`extern "C" fn f(…);` 与 `extern "C" { … }` 块 → 产 LLVM `declare`；其它 ABI（`extern "system"` 等）显式 `E-UNSUPPORTED`（`resolve.rs:1283-1294`）；
- **仍缺**：ABI 版本化、版本化结构体、回调 ABI、errno/对齐约定、Man↔C 双向互测 → 22 章 **GAP-10（未关闭）**。`#[no_mangle]`、`#[link_section("…")]` 已生效（facts §7/§12）。
- ⚠️ 旧的"`extern "C"` 解析后没有任何消费者/没有 declare-only"表述已按事实删除。

**R-12.3.4-d（必须）`repr(C)` 是**默认**布局，不是可选属性。**
06 章已定：字段顺序不变、自然对齐、尾部补齐。因此 `#[repr(C)]` 在 struct 上**不改变任何东西**；
当前它落进 `UNSUPPORTED_ATTRS` 报 `E-ATTR-UNSUPPORTED`（`resolve.rs:126`）——这是**属性契约 P0 修复**的副作用：
"认得出但没实现"的属性必须报错，不许静默接受。⚠️这意味着**写 `#[repr(C)]` 反而不通过**，与"默认就是 C 布局"的语义不协调，见 §12.9 OQ-12-03。

**R-12.3.4-e（必须）`#[repr(align(N))]` 只用于 `static`，N 必须是 1..=4096 的 2 的幂。**
参数不合法 → `E-ATTR-VALUE`；`repr(C)`/`repr(packed)` 用在 static 上 → `E-ATTR-UNSUPPORTED`。
实现：`static_align`（`resolve.rs:186-240`），产出 `@NAME = internal global <ty> <init>, align N`。

**R-12.3.4-f（必须）入口符号由链接脚本决定，编译器不生成 `main`。**
`_start` 是 codegen 生成的 naked 桩；`#[entry] fn f()` 的真入口叫 `l.f`；
`mangle` 只对用户显式写的 `_start`/`main` 保留原名（`emit.rs:247`），这是给宿主 exe 路径留的出口，不是语言默认。

**R-12.3.4-g（必须）函数属性只发有语义依据的：** `naked`（`#[naked]`）、`noreturn`（无 handler 时的 `l.panic` 声明）。
`inline`/`cold`/`noinline` 都还没有（`E-ATTR-UNSUPPORTED`）；不许"发个属性看起来更快"。

### 12.3.5 入口、`#[naked]`、`#[interrupt]` 与 `asm!`

**R-12.3.5-a（必须）`_start` 桩的顺序固定：建栈 → 清 `.bss` → 跳真入口。**

```llvm
define void @_start() naked {
  call void asm sideeffect "movq $$__stack_top, %rsp; movq $$__bss_start, %rdi; movq $$__bss_end, %rcx; subq %rdi, %rcx; xorl %eax, %eax; rep stosb; jmp l.<entry>", ""()
  unreachable
}
```

三条理由（`emit.rs:126-152` 注释）：
1. multiboot **不保证 ESP 有效**，而 LLVM 序言（`push %rbp`）一定排在函数体之前 → 栈只能在 naked 桩里建；
2. 规划 §17.8-9 要求"启动清 `.bss`"；blob 不含 NOBITS 段，不能靠 loader 善意；
3. 32/64 位指令不同（`movl %esp` 在长模式下不建栈；`rep stosb` 在 64 位用 `rdi/rcx`），按 `target().pointer_bits` 分支。

⚠️**已知缺陷（实现侧，2026-12-14 校准，不是规范意图）**：
1. **桩在 `rep stosb` 之前没有 `cld`**（`emit.rs:337-341`）：x86 的 `rep stosb` 按 **DF** 方向执行；DF 在进入内核时没有规范保证为 0。DF=1 时 `.bss` 会被从高向低反向清零（甚至越界写），而 C ABI 要求 DF=0。修法：桩开头加 `cld`（并写进规范）。
2. **freestanding/内核链接路径没有 `-mno-red-zone`**（全仓无此 flag）：x86_64 SysV 编译器默认允许叶函数用 128 字节红区；硬件中断会踩掉未保存的红区数据。修法：freestanding 编 `clang` 时加 `-mno-red-zone`（与 `-mno-sse*` 同批）。
3. aarch64/riscv 的桩已生成（`emit.rs:314-331`），但**只保证汇编/链接，未在 QEMU 验启动**（x86_64 之外的启动验证见 12.4.4 目标表）。
→ 登记为 §12.8.4 `P1-11`（缺 `cld`）、`P1-12`（缺 `-mno-red-zone`）；22 章 **GAP-18**（启动/中断上下文契约）归口，**已于第 141 轮关闭**。

**R-12.3.5-b（必须）`#[naked]` 函数不生成序言/尾声，也不许有 `alloca` 之外的隐式入口跳转。**
实现：属性写在参数表之后（`define void @f() naked {`）；若函数既非 entry 又无 local，**不发**入口 `br label %bb0`（否则 `.text` 开头多 2 字节）。
⚠️缺口：没有任何检查保证 `#[naked]` 函数体**只含 `asm!`**（原文档 §7.6 要求）。现在写 `#[naked] fn f() i64 { return 1 }` 也能编过，产生"有 naked 标记但带正常体"的函数。见 §12.8 P1-6。

**R-12.3.5-c（必须）`#[interrupt(N)]` 生成 `<name>_isr` 裸桩，桩的 ABI 固定：**
**目标约束（第 149 轮）**：该桩/保存集是 **x86（x86_64/i386）ABI**；非 x86 目标（aarch64/riscv/thumb/wasm）上 `#[interrupt]` 直接报 `E-ISR-TARGET`（23 章 ISR-5），不再静默发出 x86 asm。

```text
64 位（SysV）:
  push rax rcx rdx rsi rdi rbp r8 r9 r10 r11   （10 个 × 8 = 80 字节）
  mov rsp, rbp ; and rsp, -16
  lea 80(%rbp), %rdi        ; 无错误码：帧指针 = 保存的寄存器之上
  call l.<name>
  mov rbp, rsp ; pop 逆序 ; [addq $8, %rsp]  ; iretq
32 位（cdecl）:
  push eax ecx edx esi edi ebp（6 × 4 = 24）；and esp, -16
  sub $12, %esp ; lea 24(%ebp), %eax ; push %eax      ; 无错误码
  sub $12, %esp ; lea 28(%ebp), %eax ; push %eax      ; 有错误码（+4）
  ... pop 逆序 ; [addl $4, %esp] ; iret
```

✅**已修复（实现侧，2026-12-14 第 140/141 轮）**：64 位桩保存 **11 个通用寄存器**（`rax rcx rdx rsi rdi rbp r8 r9 r10 r11 r12`）+ `fxsave64`；32 位桩保存 **7 个通用寄存器**（`eax ebx ecx edx esi edi ebp`）+ `fxsave`。保存/恢复 x87 与 XMM 的 `fxsave`/`fxrstor` 都指向**同一个 16 字节对齐的 512B 区**（第 141 轮修正了"先记地址再减 512"的错位，当时 `fxrstor` 从保存区末尾读，等于没恢复）。IR 与 QEMU 往返测试见 §12.3.5.1；GAP-18 已关闭。

**R-12.3.5-d（必须）第一参数是异常帧指针，向量号不传。**
`#DE` 帧只压 RIP/CS/RFLAGS 三项；handler 靠 `(*frame).rip` 打印真正的现场（L5b-4 验收）。
不接收参数的 handler 兼容（多余参数被忽略）。

**R-12.3.5-e（必须）带错误码的向量，帧指针 +8、返回前弹掉错误码。**
向量表（Intel SDM）：`#DF(8) #TS(10) #NP(11) #SS(12) #GP(13) #PF(14) #AC(17) #CP(21) #VC(29) #SX(30)`。
实现：`has_error_code`（`emit.rs:503-507`）。**照常 `iretq` 会把返回地址弹成错误码**——这是 L5c-2a 的核心修正。

**R-12.3.5-f（必须）`asm!` 只允许 `in(reg)`/`in("固定寄存器")`/`out(reg)`（单个输出），其余约束**必须显式拒绝**；唯一例外是 `clobber("memory")`（第 146 轮实现，见下）。**
当前实现（2026-12-14 第 146 轮校准）：
- parser 认 `in/out/inout/lateout/clobber` 与 `options(nostack,preserves_flags,nomem,pure,readonly)`；
- **`inout`/`lateout`/其它 `clobber`**：`resolve.rs` 显式报 `E-UNSUPPORTED`（P0-12，不静默丢弃）；
- **内存 clobber（BAR-3，第 146 轮）**：普通 `asm!`（不带 `options(pure)`/`options(nomem)`）在 LLVM 约束里**默认追加 `~{memory}`**——asm 可能是编译器看不见的内存访问（MMIO/指针写），没有它会允许周围读写跨 asm 重排；`pure`/`nomem` 承诺不读写内存 → 不加；`readonly` 仍保守地加（多一道屏障，不会错）。
- **`clobber("memory")`**：接受（幂等，等价于默认行为）；与 `options(pure)`/`options(nomem)` 同时出现 → `E-ASM-OPTION`。
- 测试：`unsupported_asm_operands_are_rejected`（inout/lateout/`clobber("rax")`）、`unknown_asm_option_is_rejected`、`asm_defaults_to_memory_clobber`（默认/`nomem`/`pure`/显式 memory/冲突）、`asm_input_shows_in_ir`/`asm_output_constraint_is_eq_r`（约束含 `~{memory}`）。
- 判定：**P0-12 已关闭**；`inout`/`lateout` 实现仍待 L8（OQ-12-01）；内存 clobber 已落地。
- ⚠️ `asm!` 的 unsafe 门槛也已落地（P0-15）：安全代码里直接 `asm!` → `E-UNSAFE-REQUIRED`（`check.rs:2637-2646`；测试 `asm_outside_unsafe_context_is_rejected`）。

**R-12.3.5-g（必须）RSP/RBP 硬规则：** 普通函数的 `asm!` 禁止修改 RSP/RBP；需要自己摆栈只能写 `#[naked]` 函数，并保证 push/pop 平衡。
`clobber("rsp")` 不是安全机制（LLVM 不接受把 RSP 当普通 clobber）；`options(nostack)` 是**承诺**，不是编译器检查。

**R-12.3.5-h（必须）`asm` 模板里的 `$N` 原样透传，操作数顺序就是 `$0..$n-1`。**
输入约束 `r` 或 `{dx}`；单输出 `=r` 或 `={dx}`；无输出时必须是 `call void asm ...`（LLVM 硬规则）。
`options` 里 `pure`/`nomem` 去掉 `sideeffect`（且不加 `~{memory}`）；其余（`nostack`/`preserves_flags`/`readonly`）**只是接受，没有效果**。
普通 asm（非 `pure`/`nomem`）的约束末尾默认追加 `~{memory}`（第 146 轮；见 R-12.3.5-f）。

**R-12.3.5-i（必须）asm 里的函数符号引用规则：**

| 目标 | 写法 | 符号名 | 谁生成 |
|---|---|---|---|
| 普通函数 | `leaq l.foo(%rip), $0` | `l.foo` | `mangle` |
| 中断桩 | `leaq foo_isr(%rip), $0` | `foo_isr`（**无前缀**） | `#[interrupt]` 桩 |
| panic | 不直接引用 | `l.panic` | `#[panic_handler]` |
| 全局 | `leaq NAME(%rip), $0` / `NAME(%rip)` | 原名（**不 mangle**） | 全局发射 |

写错在**汇编期**报 `undefined symbol`（显式错误，不是静默错值）。v1 没有函数指针，这是取桩地址的唯一路。

#### 12.3.5.1 启动/中断上下文契约（GAP-18，已关闭 2026-12-14 第 141 轮）

> 状态：**已关闭**（22 章 GAP-18）。下面分开写"语言/产物保证"、"启动环境要求"和"明确不保证"，
> 三者都是契约的一部分；不满足环境要求的运行不在契约内。

**已保证（有回归测试）**
- **入口方向标志**：x86 `_start` 先 `cld`，再 `rep stosb` 清 `.bss`（`emit.rs`；回归 `l-codegen-llvm/tests/emit.rs::entry_stub_clears_direction_flag_before_bss`）。
- **red zone**：x86_64 freestanding 的 clang 参数带 `-mno-red-zone`（`main.rs`/`image.rs` 共用 `freestanding_x86_cflags`；回归 `lanc/src/main.rs::freestanding_x86_flags_disable_red_zone_on_64bit`）。
- **符号/动态依赖**：`--freestanding --kernel-only` 的 ELF **无未定义符号、无动态依赖**（`llvm-nm -u` 为空、`llvm-readelf -d` 无 `NEEDED`/`.dynamic`；x86_64 + i386；`crates/lanc/tests/symbols.rs`）。
- **入口偏移**：`--boot-image` 链接脚本 `ASSERT(_start == base)`（M3 起锁死）。
- **中断浮点上下文（第 140/141 轮）**：x86 `_start` 打开 CR4.OSFXSR/OSXMMEXCPT（`or $0x600`）；ISR 桩保存 GP + `r12`/`ebx`，并用 `fxsave`/`fxrstor`（512B，16 对齐）保存/恢复 x87/XMM。
  - **第 141 轮修复的 P0（静默错值级）**：桩原先先 `movq %rsp, %r12` 再 `subq $512`，`fxsave` 写在 `r12-512`、`fxrstor` 却从 `r12` 读——保存与恢复相差 512 字节，**等于完全没恢复**。修复为"先 `subq`/`subl` 再记录区地址"。IR 回归 `l-codegen-llvm/tests/emit.rs::startup_and_isr_stubs_save_fpu_context` 锁"sub → 记地址 → fxsave/fxrstor 同一寄存器"（x86_64 + i386 两条路径）。
  - **QEMU 往返验收**（`crates/lanc/tests/fp_context.rs::isr_restores_xmm_and_x87_state`）：`#DE` handler 把帧 RIP +2 跳过 2 字节的 `divl %ecx`，在 handler 里做 f64（x87）运算并 `pxor %xmm0`；返回后比较被中断代码的 XMM0（全 1）与 x87 ST0（1.0），串口期望 `BLSHOD`；QEMU 不退出。

**启动环境要求（由加载器/机器状态提供；不满足则不在契约内）**

| 项 | 要求 | 来源/现状 |
|---|---|---|
| 进入方式 | multiboot ELF32 → 加载器建页表、切长模式、跳内核 | `boot/loader.s`；入口偏移有 ASSERT |
| A20 | 已开启 | QEMU/GRUB multiboot 行为；内核**不自检** |
| CR0 | `PE=1`、`EM=0`、`TS=0`（否则 x87 指令 `#NM`） | QEMU 现状 `0x11`；内核**不自检** |
| GDT | 0x18 = 64 位代码段、0x20 = 数据段（内核 IDT 门用 0x18） | `boot/loader.s` |
| 页表 | 加载器恒等映射；v1 内核不接管页表 | `boot/loader.s` |
| 中断 | 加载器 `cli`；内核可自行 `sti`（第 148 轮 PIT 异步中断测试） | `loader.s`/`_start`；`tests/isr_async.rs` |

**内核自建（不依赖加载器状态）**
- 自己的栈（链接脚本 `__stack_top`，64 KiB）、清 `.bss`、IDT + `lidt`、`cld`、CR4.OSFXSR/OSXMMEXCPT；
- 不依赖加载器的栈指针、DF、FPU 现场。

**明确不保证（不得当契约）**
- **硬件中断嵌套/优先级**：`#DF` 门仍未装 → handler 内再触发异常仍会 #DF/三重故障；软件 `int` 嵌套已可用（第 148 轮 `isr_async.rs`：`int 0x81` 在 `int 0x80` 的 ISR 内，GP/XMM 现场保持；中断门入口清 IF，嵌套 `int` 不依赖 IF）；**PIC 优先级/可抢占的硬件嵌套**未验证（需要优先级屏蔽与 `sti` 策略）。NMI/未安装门的向量同样危险。
- SMP/AP 启动、A20/CR0 自检、栈 guard 页、用户态 FPU 状态切换（`fxsave` 含 MXCSR，但语言不暴露控制字）。
- 非 x86 目标：`#[interrupt]` **直接 `E-ISR-TARGET`**（第 149 轮；x86 桩/保存集是 x86 ABI，以前会静默发出 `pushq/iretq` 的 x86 asm —— 语义接受/代码生成错，已修）；等未来实现 aarch64/riscv/thumb 自己的 ISR 保存集再放开。

**GAP-18 关闭证据**：22 章 §5 GAP-18；`crates/lanc/tests/fp_context.rs`（QEMU 往返）；`l-codegen-llvm/tests/emit.rs::startup_and_isr_stubs_save_fpu_context`（IR 地址一致 + i386）；`symbols.rs`；21 章 §126。

### 12.3.6 目标与 `TargetSpec`

**R-12.3.6-a（必须）`TargetSpec` 是编译器的**输入**，字段见 §12.4.4。** 目标不是编译期常量。

**R-12.3.6-b（必须）`data layout` 必须来自 LLVM，不许手写。**
⚠️**现状违反**：`lanc/src/main.rs:70` 是一条写死的 x86_64 SysV data layout，被传给所有 `--target`。
后果：交叉目标上指针/对齐/向量宽度都按 x86_64 描述；`usize` 宽度另由 `target_of` 按 triple 前缀猜（`main.rs:72`）。
这正是 `docs/l0/04-target-abi.md` §2 明令禁止的"第二套布局规则"。见 §12.8 P1-2。

**R-12.3.6-c（必须）目标的承诺分级按 Tier：** 见 §12.4.4。Tier 1 才有性能门；Tier 2 只要功能；Tier 3 不承诺。
**没有 QEMU/硬件验证的目标只能算"能编译"，不能算"能用"。**
⚠️**现状（2026-12-14 校准）**：CLI **没有 Tier 表、也没有 triple 白名单**——`--target` 接受任意字符串（实测 `--target bogus-none` 也退出码 0，IR 里原样回显 triple）；`data layout` 硬编码 x86_64（`main.rs:70`）；`lanc target list` 只有 host。Tier 表只是**规范承诺分级**，不是实现校验。→ 22 章 **GAP-16**。

**R-12.3.6-d（必须）`--target` 只影响 triple 与指针宽度，不影响语义。** 语义跨目标一致的清单见 `docs/l0/04` §3.1（整数宽度、内部布局规则、溢出、除零 trap、`bool` 0/1、`char` 4 字节、`&str` 是 ptr+len、边界检查）。

### 12.3.7 引导管线（x86_64 现状，写全）

**R-12.3.7-a（必须）为什么必须是两步：QEMU 的 multiboot 加载器只接受 `ELFCLASS32`。**
实测事实（`docs/l5b/boot-x86_64-design.md` §0）：

| 事实 | 证据 |
|---|---|
| 默认 freestanding 产 ELF64 | `llvm-readelf -h` → `ELF64 / X86-64` |
| QEMU `-kernel` 加载失败 | 退出码 1、串口零字节，报 `Cannot load x86-64 image, give a 32bit one` |
| 加 multiboot2 头也失败 | magic `0xE85250D6`、checksum `0x17ADAF12`，同样零输出 |
| 能启动的只有 ELF32 | 早期 QEMU 测试全部显式 `--target i386-unknown-none` |

结论：**64 位内核必须由 32 位代码接手、自己切长模式**。路径 A（32 位加载器 + 内嵌 64 位 blob）是选定方案；
路径 B（UEFI/OVMF）需要 PE32+ 与 FAT 镜像，成本更大；路径 C（GRUB/ISO）本机无工具，不选。

**R-12.3.7-b（必须）镜像的四段流水线（`crates/lanc/src/image.rs::build`）：**

```text
Man 源码 → IR ──clang -target x86_64-unknown-none -mno-sse* -c──→ kernel.o
        ──ld.lld -T <生成的 kernel.ld> -e _start --build-id=none -z noseparate-code──→ kernel64.elf
        ──llvm-objcopy -O binary──→ kernel64.bin（.bss 是 NOBITS，不进 blob）
loader.s（.incbin "kernel64.bin"）──clang -target i386-unknown-none -mno-sse -c──→ loader.o
        ──ld.lld -T boot/loader.ld──→ 可启动 ELF32（multiboot1 头 + 内嵌 64 位内核）
```

**R-12.3.7-c（必须）内核装载基址只有一个来源：`boot/loader.ld` 里 `.kernel` 之前的 `. = 0x...;`。**
`image.rs::loader_base` 的解析规则：遇到 `.kernel` 行就返回**最近一次** `. = 0x…;`（跳过加载器自己的 `0x100000`）。
当前值 `0x200000`，有单测 `loader_base_comes_from_the_shipped_loader_ld` 与 `loader_base_skips_the_loaders_own_base` 锁定。
两边各写一份就会漂；**差一个字节就是跳进垃圾**（加载器用的是 `jmp *%rax` 绝对跳转，不做重定位）。

**R-12.3.7-d（必须）链接期 `ASSERT` 是契约，不是建议：**

```ld
ASSERT(ADDR(.text) == 0x200000, "镜像的 .text 必须从基址开始：检查是否有孤儿段排在它前面")
ASSERT(!DEFINED(_start) || _start == 0x200000, "入口必须等于镜像基址：有符号排在 _start 前面？")
```

第一条不看符号（任何孤儿段都抓）；第二条只在有 `_start` 时要求（纯数据镜像不该因此链不出来）。
单测：`kernel_script_asserts_entry_at_base`；负例：往脚本里插 `.pad : { LONG(0) }` 后真实流水线当场失败、不产镜像。

**R-12.3.7-e（必须）加载器嵌进编译器：** `include_str!("../../../boot/loader.s"|"loader.ld")`。
装完的 `lanc` 没有源码树，`--boot-image` 不能去磁盘找 `boot/`；`boot/` 里的文件仍是唯一源码，编进二进制的是快照。

**R-12.3.7-f（必须）M5 语义矩阵（这次定死，不许含糊）：**

| 开关 | 产物 | 说明 |
|---|---|---|
| 无 | 宿主机 exe（链接 CRT/libc） | 原有行为；只用于"能跑"验证，**不等于**无 libc |
| `--freestanding`（x86_64） | **可启动镜像** | M5 的默认对齐；旧行为（裸 ELF64）QEMU 起不来，是陷阱 |
| `--freestanding --kernel-only` | 内核 ELF64 | 嵌入/检查/符号表用；不套加载器 |
| `--freestanding --target i386-…` | i386 裸 ELF | 用户自带 multiboot 头的老场景 |
| `--boot-image` | 可启动镜像 | 显式写法，与 `--kernel-only` 互斥 |

显式报错（不静默忽略）的组合：`--image-base` + 可启动镜像、`--run` + 可启动镜像、`--kernel-only` 单独用、
`--kernel-only` + `--boot-image`、`--boot-image` + `--emit-ir/--emit-mir/--emit-asm/--check`、`--boot-image` + 非 x86_64 target、`--boot-image` 缺 `#[entry]`。

**R-12.3.7-g（必须）`.eh_frame` 必须 `/DISCARD/`。**
孤儿段教训（M3）：没写规则的 `.eh_frame` 被 `ld.lld` 插在 `.text` 前面 → `.text` 后移 `0x40` → 入口 `0x200040 ≠ 0x200000`；
加载器跳的是 blob 起点，于是 CPU 把 52 字节 unwind 表当指令执行，**没有任何输出、只是卡住**。
修法两层：源头丢弃 + 链接期 ASSERT（只做一层都还会复发）。
已证伪：`clang -fno-asynchronous-unwind-tables -fno-unwind-tables` 对 `.ll` 输入**无效**（带不带目标文件字节相同），所以没有保留它们。

**R-12.3.7-h（必须）QEMU 测试全部跑 x86_64，不再用 i386 冒充。**
`checks.rs` 的 `boot()` 断言串口**必须以 `BL` 开头**（证明加载器跑到长模式），再把 `serial[2..]` 交给测试做**精确相等**；
`--kernel-only` 只给"要看内核本身"的断言用（符号/布局/大小）。

### 12.3.8 失败语义在 codegen 的边界

**R-12.3.8-a（P0）任何"语义层接受、代码生成拒绝"都是 P0。**
检验方法：把同一份源码分别用 `--check` 与完整编译跑，退出码必须一致；`--check` 通过而完整编译失败的用例要进回归集。
⬜ 该对照测试**尚未自动化**（§12.8 P1-7）。

**R-12.3.8-b（必须）只要存在可达的失败路径，就必须有 `#[panic_handler]`，否则报 `E-NO-PANIC-HANDLER`。**
判定条件是 MIR 里存在 `Statement::Panic`（`main.rs::needs_panic_handler`），而 `Statement::Panic` 只由失败块产生。
因此"没有检查算术就不需要 handler"是**正确**的；"有除零检查却没有 handler"必须编译期报错，不能留未定义符号。
实现：`main.rs:727-736`，帮助文本给出 `#[panic_handler] fn on_panic() { loop { } }`。

**R-12.3.8-c（必须）失败块统一跳 `@l.panic`；用户提供 handler 时它就是**定义**，符号固定 `l.panic`。**
没有 handler 时只发 `declare void @l.panic() noreturn`（`emit.rs:50-54`），此时链接期必然暴露（驱动会先报 E-NO-PANIC-HANDLER，正常到不了链接）。

**R-12.3.8-d（必须）freestanding 禁止一切库符号。** 允许的未定义符号只有 `llvm.*` 内建（由 clang/后端展开）。
禁止清单（不止这些）：`memcpy`/`memset`/`memcmp`/`memmove`/`printf`/`puts`/`malloc`/`free`/`__libc_start_main`/`__stack_chk_fail`。
替代：聚合搬运用整体 load/store；清零用显式循环或 `rep stosb`（桩里已经这么做）；栈保护在 freestanding 下不启用。
**兜底在链接器**：可执行文件里的未定义符号默认是链接错误（`ld.lld: undefined symbol: memcpy`），所以 B-6 事实上被链接器拦住。
缺三件事：① 断言这条行为的测试；② 带码的诊断（现在只有链接器原文）；③ `--emit-ir`/`--kernel-only` 路径不链接，问题只在最终产镜像那步暴露。见 §12.8 P1-3。
⚠️**与 13 章的边界（2026-12-14 校准）**：L8b/L8c 的 `String`/`Vec`/`alloc` 内建会生成引用 `malloc`/`free`/`memcpy` 的 helper（`emit.rs:135-169`、`1096-1129`、`1306+`），而 `malloc`/`free`/`llvm.memcpy` 三条 `declare` 是**无条件**发射的（`emit.rs:135-138`）。因此 freestanding 下用 `String`/`Vec`/`alloc` → 落到链接期未定义符号（显式失败）；`--emit-ir`/`--kernel-only` 不链接，问题只在最终链接暴露。完整边界与 OOM 缺陷见 13 章 §13.3.3-a / §13.3.5。

**R-12.3.8-e（必须）未定义符号诊断必须是**链接器原始输出**，不许吞掉。**
`image.rs::run` 失败时把 stderr 原样带回（"诊断不能吞"）；但**没有诊断码**，见 §12.4.9。

**R-12.3.8-f（必须）`panic` 之后不可达：** 失败块是 `call @l.panic` + `unreachable`。
**已修（第 133 轮）**：handler 若**返回**（`fn on_panic() {}` 而非 `-> !`），执行会落到 `unreachable`（LLVM 语义 = UB）。修复前（2026-12-14 实测）只检查"存在 handler"，不检查返回型；现在 MIR 验证器要求 handler 不可返回（`E-PANIC-HANDLER-RET`）—— `#[panic_handler] fn p() {}` `--check` exit 0，IR 是 `define void @l.panic() { ret void }` + `call void @l.panic()` + `unreachable`。既没有"handler 必须返回 `!`"的检查，也没有"handler 返回后 `ret`/`hlt`"的兜底。关闭记录见 22 章 §5。

### 12.3.9 调试、优化与产物开关

**R-12.3.9-a（🟡 行表已实现，变量表未做）DWARF。** 2026-12-14 校准的事实：
- `-g` / `--debug-info` **已存在**（`main.rs:752`）；IR 里手写 `DICompileUnit`/`DIFile`/`DISubprogram`/`DILocation`（`emit.rs` 的调试信息段，`!dbg` 挂在指令上），再传给 clang `-g` 落成 `.debug_line`/`.debug_info`；`lanc dap` v1 已用这份**语句级行表**做断点/单步。
- **旧说法"文本 IR 做不了 DWARF / IR 无 `!dbg`"已删除**——已用文本 IR 实现。
- 缺口：没有**变量/参数位置表**（`lanc dap` 明确不支持局部变量）、行表是**语句级**不是表达式级、`.eh_frame` 在 freestanding 下被 `/DISCARD/`（异常展开本来就不用）。验收可用 `llvm-dwarfdump` 看行表；变量表要等 L8/L9 或迁 LLVM-C 后补。

**R-12.3.9-b（必须）`-O0/-O1/-O2/-O3/-Os` 原样转给 clang；整数溢出检查与优化级别无关（D70）。**
实现：`main.rs:995` 仍保留 `debug_assertions`（`-O0/-O1`），但溢出检查由 `overflow_checks` 单独控制、默认 `true`（`lower.rs:1801-1812`）：
**所有 `-O` 级别默认都检查**整数 `+ - *` 溢出；`--overflow-checks=off` 是唯一的显式 C-like 回绕逃逸；`unchecked { }` 是性能承诺（假设不溢出，溢出=UB）。
旧 F-4（debug 检查 / `-O2` 起回绕）已撤销，属历史；`lanc --help` 里仍写旧 F-4 语义 → 22 章 GAP-16。
`-O0` 与 `-O2` 行为一致有 QEMU 实测（`optimization_levels_behave_the_same`）。

**R-12.3.9-c（必须）freestanding 必须关 SSE：** `-mno-sse -mno-sse2 -mno-mmx`。
理由：裸机 `CR4.OSFXSR=0`，XMM 指令一执行就 `#UD`；不关的话 clang 会用 `movsd` 做小 memcpy（L4.5 教训）。
落点：`main.rs:875-877`（freestanding 链接路径）与 `image.rs:81`（可启动镜像路径）。
⚠️覆盖不全：宿主路径与 `--emit-asm` 路径**没有**加这三个 flag（前者不需要，后者只出汇编）。测试 `freestanding_ir_avoids_sse` 断言的是 **IR 里没有 `<2 x double>`/`xmm`**，不是最终机器码。

**R-12.3.9-d（必须）静态链接、无 PLT/GOT、无动态段。**
`ld.lld` 直接链接、`--build-id=none`、`-z noseparate-code`（避免把一个页拆成 R/RX 两个 LOAD 段，multiboot 对重叠段处理不一致）。
验收：`freestanding_has_no_dynamic_linking`（`readelf -d` 无动态段）、`freestanding_has_text_section`、`entry_point_is_the_start_symbol`。

**R-12.3.9-e（可以）`--loop-vec-width N|auto` 是平台相关旋钮，默认 `4`（`0` 显式关）。**
只对"回边跨度内无分支"的循环挂 `!llvm.loop.vectorize.width`；`auto` 按 target 原生位宽÷元素宽度推（x86_64/aarch64=128 位，其余不猜）。
实测（历史）：`call_heavy` 0.58→0.81、`matvec` 0.85→1.00，但 `nested_if` 1.28→0.39——所以默认只取保守宽度 **4**，不是全开（`docs/l7/release-design.md` §2.13l/m；facts §CLI）。

**R-12.3.9-f（⬜）LTO/PGO 未做。** 规划：LTO 与 DWARF 同属"迁 LLVM-C"之后；PGO 需要 profile 采集与二次编译，排在 1.0 之后。

### 12.3.10 产物与命令（规范）

**R-12.3.10-a（必须）每种产物只有一个来源命令，且失败要非零退出码。**

| 产物 | 命令 | 现状 |
|---|---|---|
| LLVM IR 文本 | `lanc --emit-ir f.man` | ✅ |
| MIR 文本 | `lanc --emit-mir f.man` | ✅ |
| 汇编 | `lanc --emit-asm -o out f.man` → `out.s` | ✅（L7 性能调查用） |
| 宿主 exe | `lanc -o out.exe f.man` / `lanc --run f.man` | ✅ |
| 内核 ELF64 | `lanc --freestanding --kernel-only -o k.elf f.man` | ✅ |
| 可启动镜像 | `lanc --boot-image -o img.elf f.man`（或 x86_64 上 `--freestanding`） | ✅ |
| 只诊断 | `lanc --check [--diag-format json] f.man` | ✅ |

**R-12.3.10-b（必须）产物路径默认落在源码旁边**（`kernel.man` → `kernel.elf`），不许默认掉进临时目录；
`-o` 给的相对路径必须先 `std::path::absolute`（`image.rs:67`），否则加载器那步在临时目录里跑，产物会静默落进 `%TEMP%`。

---

### 12.3.11 零多余生成（ZRG-01）的后端/链接落点（D170）

- 遵循 01 章 §4.4；**不改 ABI/语言语义**。
- **IR**：全程序 internalize/DCE/ADCE、常量/字符串合并、单态化去重；release 不生成 `!dbg`/调试段；不可达函数/数据/常量不落盘。
- **代码生成**：不引入无用运行时元数据/包装；目标必需 `.pdata`/unwind/入口/对齐保留；边界/溢出检查按语言语义保留，只有语义证明或审计 `unchecked` 才消除；不得以 `-Oz`/布局牺牲热路径（A/B 验证）。
- **链接**：函数/数据分段、`gc-sections`/`/OPT:REF`/ICF、strip、去未引用导入/符号/重复常量；保留 loader/ABI 结构；`/Brepro` 可复现；release 无 PDB/debug。
- **产物**：按 Profile（release/dev/embedded）输出；未引用/未解释块=0；见 15 章审计门；GAP-34 OPEN。
## 12.4 表格与文法

### 12.4.1 `TyId` → LLVM 类型（全量，穷尽）

来源：`crates/l-codegen-llvm/src/ty.rs::llvm_ty`（唯一映射点）。**每一行都必须与 `layout_of` 一致**。

| # | `TyData` 变体 | 条件 | LLVM 类型文本 | `layout_of`（size/align） | 备注 / 测试 |
|---|---|---|---|---|---|
| 1 | `Int { signed, bits }` | 任意宽 | `i<bits>` | `bits/8` / 同 | 不提升，不合并；`integer_widths_match` |
| 2 | `Float { bits }` | `32` | `float` | 4/4 | `floats_map_by_width` |
| 3 | `Float { bits }` | `64` | `double` | 8/8 | 同上 |
| 4 | `Float { bits }` | 其他 | `f<bits>`（病态兜底） | `bits/8` | ⚠️ 只可能有 32/64，见 §12.9 OQ-12-04 |
| 5 | `Bool` | — | `i8`（**不是 i1**） | 1/1 | 内存 1 字节；`bool_is_i8_not_i1` |
| 6 | `Char` | — | `i32` | 4/4 | Unicode 标量；`char_is_i32` |
| 7 | `Never` | 返回位置 | `void` | 0/1（占位） | 不可 `alloca`；`unit_and_never_are_void` |
| 8 | `Unit` | 返回位置 | `void` | 0/1 | 字段位置不占空间；同上 |
| 9 | `Str` | — | **panic** | **panic** | v1 无布局（L8）；`str` 只能被语义层拦下 |
| 10 | `Format` | — | **panic** | **panic** | 编译期描述，不是值 |
| 11 | `Ptr { mutable, inner }` | — | `ptr`（opaque） | `ptr_bytes`/同 | 宽度在 data layout 里；`pointers_are_opaque` |
| 12 | `Ref { mutable, inner }` | — | `ptr`（opaque） | 同上 | 与 Ptr 同映射；非空性靠**参数属性**表达 |
| 13 | `Cap(inner)` | — | `ptr`（opaque） | 同上 | 不可 Copy/不可构造（语义层保证） |
| 14 | `Array { elem, len }` | — | `[<len> x <elem>]` | `round_up(size(elem)*len, align(elem))` / `align(elem)` | `arrays_keep_length_and_element` |
| 15 | `Tuple(items)` | `items` 非空 | `{ T0, T1, … }` | C struct 规则；空元组 0/1 | `tuples_become_literal_structs` |
| 16 | `Tuple([])` | 空 | `{}` | 0/1 | 与 `Unit` 不同文本、同布局 |
| 17 | `Struct(id)` | — | `%struct.<id>` | 定义时算好 | `structs_are_named`、`struct_typedefs_are_emitted` |
| 18 | `Enum(id)` | — | `%enum.<id>` | `{i32 tag, payload}` | `match_generates_a_switch` |

**typedef 发射规则（`llvm_typedefs`）：**

| 名义类型 | 发射的文本 | 说明 |
|---|---|---|
| struct | `%struct.<id> = type { <字段类型…> }` | 用字段类型让 LLVM 自己算布局，再与 `layout_of` 交叉验证 |
| enum | `%enum.<id> = type { i32, [<payload> x i8] }` | `payload = size.saturating_sub(4).div_ceil(align)*align` |

**codegen 内所有 `match TyData` 点（禁 `_` 的审计表）：**

| 函数 | 位置 | 穷尽? | 判定 |
|---|---|---|---|
| `llvm_ty` | `ty.rs:11` | ✅ 18 行分支，无 `_` | 合规 |
| `returns_void` | `ty.rs:56` | `matches!`（只关心 Unit/Never） | 合规（谓词，非映射） |
| `is_aggregate` | `emit.rs:240` | `matches!`（4 类聚合） | 合规（谓词） |
| `param_attrs` | `emit.rs:280` | ❌ `_ => {}` | 🟡 只影响属性，不影响类型（§12.2.3） |
| `int_bits` | `emit.rs:1342` | ❌ `_ => 64` | 🟡 Cast 路径专用，非整数会被 checker 拦（§12.2.3） |
| `find_ty` | `emit.rs:1312` | ❌ 找不到返回 `TyId(0)` | 🟡 只为 `Bool/Char/Unit` 常量找类型（§12.2.3） |

### 12.4.2 MIR → IR 逐条降级表

> 列「IR 形状」是**模式**，不是逐字节输出；`%tN` 由 `FnCtx::tmp()` 递增，`%aN` 是 local 的 alloca（`%a<local>`）。

#### A. `Statement`（4 条）

| `Statement` | IR 形状 | 备注 |
|---|---|---|
| `StorageLive(l)` / `StorageDead(l)` | **不发指令** | 生命周期标记；将来接 Drop 时才用（§12.9 OQ-12-05） |
| `Assign { place, value }` | `place_addr` + 标量 `store`；聚合走整体 load/store | 目标是 `Unit` 时不 `store`：只发右值的副作用（`asm!` 按**语句**形式发，见 §12.8 P0 回归） |
| `Asm { … }` | `call void asm [sideeffect] "…", "约束"(操作数…)` | 单输出时 `call <ty> asm …` 再 `store` 回 place |
| `Panic` | `call void @l.panic()` | 块终结符随后是 `unreachable` |

#### B. `Rvalue`（15 个变体；`Const` 拆成 5 行，共 24 行）

| # | `Rvalue` | IR 形状 | 失败/边界 |
|---|---|---|---|
| 1 | `Use(p)` | `%t = load <ty>, ptr <addr(p)>` | 聚合类型由 `Assign` 走整体搬运分支 |
| 2 | `Const(Int)` | 常量文本（按宽度掩码、补码打印负数） | `i32 -1` 合法、`i32 4294967295` 不合法 |
| 3 | `Const(Float)` | `float`/`double` 字面量；NaN/Inf 用十六进制位型 | 必须带小数点（`2.0e0`），否则被当整数 |
| 4 | `Const(Bool)` | `1`/`0`（`i8`） | — |
| 5 | `Const(Char)` | 码点十进制（`i32`） | — |
| 6 | `Const(Unit)` | `0`（`i8`） | 仅占位，不参与 `store` |
| 7 | `Binary`（整数） | `add/sub/mul/and/or/xor/shl/ashr/lshr/sdiv/udiv/srem/urem` | 符号性看**操作数**类型 |
| 8 | `Binary`（比较） | `icmp <pred> <ty> %l, %r` + `zext i1 → i8` | `eq/ne` 无符号性；`lt/le/gt/ge` 分 `s*`/`u*` |
| 9 | `Binary`（浮点算术） | `fadd/fsub/fmul/fdiv/frem <float ty>` | 浮点除零**不检查**（IEEE） |
| 10 | `Binary`（浮点比较） | `fcmp oeq/une/olt/ole/ogt/oge` + `zext i1 → i8` | `Ne` 用 `une` |
| 11 | `Binary`（Checked*/Wrapping*） | `add/sub/mul`（普通回绕） | 检查由 `OverflowFlag` 单独发，不是这里 |
| 12 | `Unary(Neg)` | 整数：`sub <ty> 0, %v`；浮点：`fneg` | ✅ 浮点 `fneg`（P0-13 已修；旧 `sub double` 已删） |
| 13 | `Unary(Not)` | `xor <ty> %v, 1`（bool）/ `-1`（整数） | bool 用 `-1` 会得到 `0xFF`，被判成真 |
| 14 | `Cast` | 见下方 Cast 矩阵 | — |
| 15 | `PtrOffset { base, index, elem, negate }` | `sext` 到 i64（若需要）+ `sub 0,%i`（若 negate）+ `getelementptr <elem ty>, ptr %b, i64 %n` | 按元素类型 GEP，**不加 inbounds** |
| 16 | `GlobalAddr { name }` | `@<name>`（`ptr`） | 全局名不 mangle |
| 17 | `Repeat { value, count, ty }` | 零值：`alloca <arr>` + `store zeroinitializer`；非零：`alloca` + `store [N x T] [ … ]` | 非零 >1024 → 宿主 panic（P1-5） |
| 18 | `Aggregate { ty, fields }` | `alloca i8, i64 <size>, align <align>` + 每字段字节 GEP + `store` | enum 的 field0 是 tag@0，其余问 `enum_payload_field_offset` |
| 19 | `Ref { place }` | `place_addr(place)`（就是 `ptr`） | 引用不加 `inbounds`/`noalias` 指令 |
| 20 | `OverflowFlag { op, lhs, rhs, ty }` | `call {<ty>, i1} @llvm.s<op>.with.overflow.<ty>(…)` + `extractvalue … , 1` + `zext i1 → i8` | 返回 `i8` 的 bool |
| 21 | `Call { callee, args, ret }` | `call <ret ty> @<name>(<ty> %a, …)` / `call void @…` | `Callee::Lib` → `<lib>.<name>`；无 declare 表 |
| 22 | `Asm { … }` | 转成 `Statement::Asm` 走语句路径；值位置返回 `("0","i32")` 占位 | 只有语句形式的 asm 有真实效果 |
| 23 | `EnumTag { place }` | `%t = load i32, ptr <addr>` | tag 固定在偏移 0 |
| 24 | `EnumPayload { place, offset, ty }` | `getelementptr i8, ptr <base>, i64 <offset>` + `load <ty>` | offset 来自布局层 |

> 表中编号 1–24 对应 `emit_rvalue` 的 `match` 分支（`emit.rs:706-1165`）；`Const` 的 5 个变体被拆成 5 行以便逐条验收。

#### C. `BinOp` → 指令选择（22 个变体）

| `BinOp` | 有符号 | 无符号 | 结果类型 | 备注 |
|---|---|---|---|---|
| `Add` / `CheckedAdd` / `WrappingAdd` | `add` | `add` | 操作数类型 | 检查/回绕由 MIR 决定；⚠️ `checked_*`/`wrapping_*` 目前**无表面语法**（MIR 层保留，v1 不可达） |
| `Sub` / `CheckedSub` / `WrappingSub` | `sub` | `sub` | 同上 | — |
| `Mul` / `CheckedMul` / `WrappingMul` | `mul` | `mul` | 同上 | 乘法溢出曾有 P0 |
| `Div` | `sdiv` | `udiv` | 同上 | 除零/`MIN÷-1` 在 MIR 检查 |
| `Rem` | `srem` | `urem` | 同上 | 同上 |
| `BitAnd` | `and` | `and` | 同上 | `&&` 当前也落到这里（⚠️ 见 09/11 章） |
| `BitOr` | `or` | `or` | 同上 | `\|\|` 同上 |
| `BitXor` | `xor` | `xor` | 同上 | — |
| `Shl` | `shl` | `shl` | 同上 | 移位量越界在 MIR 检查 |
| `Shr` | `ashr` | `lshr` | 同上 | — |
| `Eq`/`Ne` | `icmp eq/ne` | 同 | `i8`（bool） | 无符号性无关 |
| `Lt`/`Le`/`Gt`/`Ge` | `icmp slt/sle/sgt/sge` | `icmp ult/ule/ugt/uge` | `i8` | 符号性取**左操作数**类型 |

#### D. `Cast` 矩阵（`Rvalue::Cast`）

| 源 → 目标 | 指令 | 备注 |
|---|---|---|
| ptr → ptr | `bitcast` | opaque pointer 下实际是空操作，但保留形态 |
| ptr → int | `ptrtoint` | 宽度按目标 int |
| int → ptr | `inttoptr` | — |
| int → int（同宽） | `bitcast` | 例：`i32 as u32` |
| int → int（窄化） | `trunc` | 截断，不饱和（11 章） |
| int → int（拓宽） | `sext`/`zext` | 按**源**符号性 |
| float → float（窄/宽/同） | `fptrunc`/`fpext`/`bitcast` | — |
| float → int | `fptosi`/`fptoui` | **NaN/越界是 UB** → 由 MIR 的 `check_float_to_int` 先查区间 |
| int → float | `sitofp`/`uitofp` | 按源符号性 |
| 其他（含聚合） | ⚠️ 未定义 | checker 应拦；落进 `int_bits` 的 `_ => 64` |

#### E. `Terminator`（4 条）

| `Terminator` | IR 形状 | 边界 |
|---|---|---|
| `Goto { target }` | `br label %bb<t>`（+ 可选 `!llvm.loop !<id>`） | 回边且"简单循环"才挂元数据 |
| `SwitchInt { bool, [(0,bb)] }` | `icmp ne i8 %v, 0` + `br i1 %c, label %otherwise, label %bb0` | **必须**走这条，不能 `switch i8` |
| `SwitchInt { 其他 }` | `switch <ty> %v, label %otherwise [ <ty> v, label %bb… ]` | 判别式类型跟着操作数走 |
| `Return { Some }` | `ret <ty> %v` | 聚合返回由 LLVM 分类 |
| `Return { None }` | `ret void` | `()`/`!` |
| `Unreachable` | `unreachable` | 失败块结尾；被误达 = UB |

#### F. `Projection`（3 条）

| `Projection` | IR 形状 | 依据 |
|---|---|---|
| `Field { offset }` | `getelementptr i8, ptr %base, i64 <offset>` | offset 来自 `layout_of`/`field_offset` |
| `Index { stride, index }` | `load` 下标 → `sext/zext to i64` → `mul i64 %i, <stride>` → `getelementptr i8, ptr %base, i64 %off` | 下标先扩到 i64 再乘步长 |
| `Deref` | `load ptr, ptr %base` | 直接解引用 |

#### G. 常量渲染

| 常量 | 规则 | 例 |
|---|---|---|
| 有符号整数 | 按宽度掩码后，最高位为 1 打印负数 | `i8 -1`（不是 `255`） |
| 无符号整数 | 按宽度掩码后打印非负 | `u8 255` |
| 64 位有符号 | `value as i64` | `i64 -9223372036854775808` |
| 浮点 | 按目标宽度舍入；必须带小数点；NaN/±Inf 用十六进制位型 | `2.0e0`、`0x7FF8000000000000` |

#### H. 聚合搬运（`Assign` 的三条分支）

| 源 `Rvalue` | 条件 | 生成 |
|---|---|---|
| `Aggregate` | 总是 | 先在临时 `alloca i8, size` 里逐字段写，再整体 `load`/`store` |
| `Repeat` | 总是 | 同上（常量数组先物化到临时） |
| `Use(p)` | `is_aggregate(place_ty(p))` | 整体 `load <聚合>`/`store <聚合>` |
| 其他 | — | 标量 `store <ty> %v, ptr %addr` |

**为什么不用 `llvm.memcpy`**：freestanding 下会变成未定义符号 `memcpy`；整体 load/store 由后端展开，不引外部符号（P0 回归 `repeat_array_literal_is_copied_not_pointer_stored`）。

### 12.4.3 ABI 表

#### A. x86_64 SysV（LLVM 默认 C 约定）实际用到的部分

| 项 | 规则 | 本实现 |
|---|---|---|
| 整数/指针参数 | `rdi, rsi, rdx, rcx, r8, r9`，其后走栈 | 由 LLVM 后端分配；本层不写寄存器 |
| 浮点参数 | `xmm0..xmm7`（**即使 `-mno-sse`，ABI 仍规定走 xmm**） | ⚠️ 内核无浮点用例；混合浮点参数的裸机调用未验证 |
| 返回值 | `rax`（整数/指针）/`xmm0`（浮点）；大聚合走隐藏 `sret` 指针 | 由 LLVM 后端分类 |
| 栈对齐 | 调用点 `rsp % 16 == 0` | ISR 桩显式 `and rsp, -16` |
| 红区 | 128 字节，叶函数可用 | ISR 桩/裸机代码**不能依赖**红区（中断会覆盖）→ 目前没有相关检查，见 OQ-12-07 |
| 结构体按值 | ≤16 字节拆两个八字节；>16 字节走内存 | 本层只发 `%struct.N`，分类交给后端 |

#### B. 属性发射表（`param_attrs`）

| 参数类型 | 发的属性 | 依据 | 测试 |
|---|---|---|---|
| `&T` | `nonnull dereferenceable(sizeof T) noundef` | 引用非空、可解引用 | `docs/l7` §2.13g |
| `&mut T` | `nonnull dereferenceable(sizeof T) noalias noundef` | 借用检查保证唯一可变借用 | 同上 |
| `i*`/`u*`/`bool`/`char` | `noundef` | 参数总有定义值 | 同上 |
| `*T`（裸指针） | **无** | 允许为空、允许别名 | 同上 |
| 聚合/`Cap`/`f*` | **无**（当前） | 未论证，宁可不发 | — |

#### C. 符号命名表（契约，改动必须同步本章 + 测试）

| 种类 | 符号 | 例 | 生成点 |
|---|---|---|---|
| 普通函数 | `l.<name>` | `l.uart_put` | `mangle`（`emit.rs:247`） |
| 用户显式 `_start`/`main`（非 entry） | 原名 | `main` | `mangle` 的白名单 |
| `#[entry]` 真入口 | `l.<name>` | `l._start` | `emit_fn` 的 `def_name` |
| 入口桩 | `_start` | `_start` | `emit_module_opts` |
| `#[panic_handler]` | `l.panic` | `l.panic` | `emit_fn` + 失败块 |
| `#[interrupt(N)]` 桩 | `<name>_isr` | `divide_error_isr` | `emit_module_opts` |
| 全局（`static mut`） | 原名，`internal global` | `IDT` | 全局发射 |
| 库函数（`lib::f`，未实现） | `<lib>.<name>` | `uart.putc` | `Callee::Lib` |

⚠️**mangling 已知缺口（22 章 GAP-10，未关闭）**：上表是**当前实现**的符号规则，**只有 `l.<name>` 一级前缀**（`emit.rs:1457-1477`），没有 19 章 D31 设计的"包前缀 + 泛型实参后缀 + 转义"。跨包同名函数会撞到同一个 `l.<name>`。在 GAP-10 关闭前，不得把"符号命名契约"写成已支持包隔离。

#### D. 入口/桩的 ABI 细节

| 桩 | 建立 | 破坏 | 返回 |
|---|---|---|---|
| `_start` | `rsp = __stack_top`；`rdi/rcx` 用于 `rep stosb`（⚠️ 缺 `cld`，见 §12.3.5-a） | 全部 caller-saved（无所谓，进来时不存在调用者） | `jmp l.<entry>`（不返回） |
| `<name>_isr`（64 位，无错误码） | 压 **10 个通用寄存器**、`rbp` 作帧、`and rsp,-16`、`%rdi = rbp+80` | 10 个通用寄存器（**x87/XMM 未保存**，见 §12.3.5-c） | 恢复后 `iretq` |
| `<name>_isr`（64 位，有错误码） | 同上，但 `%rdi = rbp+88`、返回前 `addq $8,%rsp` | 同上 + 错误码出栈 | `iretq` |
| `<name>_isr`（32 位，cdecl） | 压 **6 个通用寄存器**、`ebp` 作帧、`and esp,-16`、`sub $12` 后压帧指针 | 6 个通用寄存器（无 SSE 段；x87 未保存） | 恢复后 `iret` |

**异常帧布局（64 位，#DE 型无错误码）：**

| 相对 `%rdi` | 内容 |
|---|---|
| `+0` | `RIP` |
| `+8` | `CS` |
| `+16` | `RFLAGS` |
| `+24` | `RSP`（仅 CPL 变化时） |
| `+32` | `SS`（仅 CPL 变化时） |

带错误码的向量在 `RIP` **之前**多一个错误码，所以桩把 `%rdi` 设为 `rbp+88` 而不是 `rbp+80`。

### 12.4.4 目标表

#### A. `TargetSpec` 字段（规范）与现状

| 字段 | 类型 | 影响 | 现状 |
|---|---|---|---|
| `triple` | string | 目标三元组 | ✅ `--target` / 默认值；**无白名单**（任意字符串接受，`bogus-none` 也 exit 0 → GAP-16） |
| `data_layout` | string | 指针宽度/字节序/对齐/**来自 LLVM** | 🟡 **硬编码 x86_64 SysV 常量**（`main.rs:70`，GAP-16） |
| `pointer_bits` | u16 | `usize`/指针宽度、布局 | 🟡 由 triple 前缀启发式判断（`main.rs:72`） |
| `cpu` | string | 指令集子集 | ⬜ 未暴露 |
| `features` | set | `+crt-static`、SSE 开关等 | 🟡 只硬编码 `-mno-sse*`（freestanding） |
| `relocation_model` | enum | static/pic | ⬜ 未暴露（依赖 triple 默认） |
| `panic_strategy` | enum | 只有 `abort` | 🟡 隐式（没有 unwind，没有选项） |
| `linker_script` | path/inline | 内存布局 | ✅ `linker_script(base)`；镜像用 `boot/loader.ld` |
| `entry` | symbol | 入口符号 | ✅ `_start`（链接脚本 `ENTRY(_start)`） |
| `stack_size` | u64 | 默认栈大小 | 🟡 链接脚本写死 `0x10000`（64 KiB） |

#### B. Tier 与 triple 矩阵（承诺 + 现状）

| Tier | 目标 | triple | 承诺 | 现状（2026-12-14 校准） |
|---|---|---|---|---|
| 1 | x86_64 裸机 | `x86_64-unknown-none` | 功能 + 性能门 | ✅ QEMU `BLM`；宿主路径可跑 |
| 1 | aarch64 | `aarch64-unknown-none` | 功能 + 性能门 | 🟡 交叉测试/QEMU 实跑已有（`cross_targets_boot_in_qemu` 输出 `A`）；**data layout 仍硬编码 x86_64**（GAP-16），不能算 Tier 1 达标 |
| 1 | riscv64 | `riscv64gc-unknown-none-elf` | 功能 + 性能门 | 🟡 交叉测试/QEMU 实跑已有（输出 `R`）；data layout 同上（GAP-16） |
| 2 | riscv32 | `riscv32imac-unknown-none-elf` | 功能可用 | 🟡 交叉 QEMU 实跑已有（输出 `S`）；无性能门/无完整验收 |
| 2 | thumbv8m | `thumbv8m.main-none-eabi` | 功能可用 | 🟡 编译级：产 `EM_ARM` ELF（`tier2_thumbv8m_and_wasm32_codegen`），**无启动验收** |
| 2 | UEFI | `x86_64-unknown-uefi` | 功能可用 | 🟡 编译/链接级：IR→COFF→PE32+（`tier2_uefi_codegen`/`tier2_uefi_pe_link`），**不启动** |
| 2 | wasm32 | `wasm32-unknown-unknown` | 功能可用 | 🟡 编译级：产 WASM object，无运行验收 |
| — | i386（遗留） | `i386-unknown-none` | 用户自带 multiboot 头 | ✅ 但 QEMU 测试已不再用它 |
| — | 宿主 | `x86_64-pc-windows-msvc` / `x86_64-unknown-linux-gnu` | 只用于"能跑"验证 | ✅ |
| — | **任意字符串**（无白名单） | 例如 `bogus-none` | 规范上应当拒绝 | 🔴 **当前接受**（`--target` 原样透传；`target list` 只有 host）→ **GAP-16** |
| 不支持 | 8/16 位、极小内存、分段/银行切换 | — | 官方不做 | ⛔ |

**规则：没有 QEMU/硬件验证的目标只能算"能编译"，不能算"能用"**（`docs/l0/04` §9）。
**规则（现状必须写）**：CLI **没有 Tier 表/无 triple 白名单**，Tier 矩阵是**规范承诺分级**，不是实现校验；`DATALAYOUT` 硬编码 x86_64（`main.rs:70`）。交叉测试是**代码级证据**（`checks.rs` 的 `cross_targets_*`/`tier2_*`），不等于 Tier 1 性能门通过。→ 22 章 **GAP-16**。

#### C. D94 多架构兼容与可移植执行（2026-12-22 规划；不改变当前 Tier）

> 决策见 19 §4.17 D94。范围 **32/64 位**；8/16 位仍不支持。当前 Tier/现状**不变**；D94 是主线核心完成后、1.0/BOMB-01 前的 1.0 兼容批次（D93），不是 Gate-L 阻塞项，不改语言核心/语法。

| 路径 | 做法 | 适用 | 硬约束 |
|---|---|---|---|
| **原生 AOT（LLVM）** | 保持现有代码生成路径 | 当前 Tier 目标与 LLVM 可支持目标 | 现状不变；data layout/target 校验见 GAP-16 |
| **可移植 AOT（MIR→C）** | MIR 生成 C，再交目标平台 C 编译器/厂商 SDK | 有 C 编译器的冷门/DIY 32/64 CPU（含 Xtensa/ESP32 等） | 目标 profile/BSP 必需；生成 C 必须 UB-free；安全检查必须保留；C 编译器进入 TCB；性能逐目标实测 |
| **可移植 AOT（MIR→LLVM）** | 生成 LLVM IR 后由 LLVM 目标后端 | LLVM 支持的 32/64 目标 | 目标 profile/ABI/BSP；无 LLVM 后端的自定义 ISA 不适用 |
| **胖二进制** | 包内包含多个目标原生镜像 + manifest，loader/安装器选择 | 主流 PC/OS/多目标分发 | 无运行时翻译开销；体积可大；只覆盖包内目标；裸机仍是多镜像包而非单镜像 |
| **可移植字节码/VM/JIT（可选）** | 架构无关字节码 + 运行时解释/JIT | 无 C/LLVM 或需沙箱的应用/插件 | 显式模式；性能/内存/启动/TCB 有代价；不得用于系统级/性能敏感默认路径 |
| **运行时机器码翻译/模拟** | 模拟源 ISA/二进制 | 仅 PC 级/旧二进制兼容 | 不是 D94 默认；不承诺性能/安全不降；不用于系统级；不解决 8/16 |

- **目标识别/解析**：目标 = 板卡/profile（架构、指针宽度、endian、ABI、内存/Flash/RAM、probe/身份、工具链、BSP、支持级别）；仅架构不够。解析顺序见 24 §5.4、14 §3.8.6；未知目标 fail-closed，**禁止静默回退宿主/VM/模拟器**；freestanding/嵌入式不得默认宿主。
- **32/64 位**：按目标指针宽度分别构建；64 位二进制不能当 32 位原生码；胖包可同时含 32/64 变体；8/16 明确不做。
- **性能/安全**：构建期 AOT 运行时无翻译器；所有安全检查/`unsafe`/Cap/域名边界保留；不新增隐藏分配/GC/隐藏控制流；C 编译器/AOT 翻译器进入 TCB，需 conformance、差分、错编译回归与逐目标真实负载证据；无证据不得标 supported。
- **源码**：`compat/portable-aot/`、`compat/fat-binary/`、`compat/portable-vm/`；core 不加设备特判/厂商名；只加通用 TargetSpec/profile/backend 扩展点并配通用测试；系统级 BSP/启动/驱动/ISR/MMIO/DMA 仍由目标平台实现。
- **状态**：⬜ 规划（未实现）；不影响当前 Tier 1/2 结论、Gate-L 或 1.0 语言核心。

### 12.4.5 `asm!` 约束与选项表

#### A. 语法（parser 侧，已实现）

```ebnf
asm-expr     = "asm!" "(" string { "," asm-operand } { "," asm-option } ")" ;
asm-operand  = "in" "(" reg-class ")" expr
             | "out" "(" reg-class ")" place
             | "inout" "(" reg-class ")" place "," expr
             | "lateout" "(" reg-class ")" place
             | "clobber" "(" string ")" ;
reg-class    = "reg" | string ;
asm-option   = "options" "(" ident { "," ident } ")" ;
```

#### B. 约束映射现状（**这张表是 P0 的核心**）

| 语言写法 | parser | HIR | MIR | LLVM 约束 | 判定 |
|---|---|---|---|---|---|
| `in(reg) x` | ✅ | ✅ 保留 | `AsmReg::Any` | `r` | ✅ `asm_input_shows_in_ir` |
| `in("dx") x` | ✅ | ✅ 保留 | `AsmReg::Fixed("dx")` | `{dx}` | ✅ `fixed_register_class_shows_in_ir` |
| `out(reg) y` | ✅ | ✅ 保留 | 单输出 | `=r` | ✅ `asm_output_constraint_is_eq_r` |
| `out("dx") y` | ✅ | ✅ 保留 | 单输出 | `={dx}` | ✅ 可达 |
| `inout(reg) y, x` | ✅ | ✅ 保留，但**显式拒绝** | — | 无 | ✅ `E-UNSUPPORTED`（P0-12 已修，不再静默丢弃） |
| `lateout(reg) y` | ✅ | ✅ 保留，但**显式拒绝** | — | 无 | ✅ `E-UNSUPPORTED`（P0-12） |
| `clobber("memory")` | ✅ | ✅ 保留 | — | 默认 `~{memory}`（`pure`/`nomem` 除外） | ✅ 接受（第 146 轮；与 `pure`/`nomem` 冲突 → `E-ASM-OPTION`）；其它 clobber 仍 `E-UNSUPPORTED` |
| 字面量操作数 `in(reg) 0u8` | — | — | `asm_arg` 返回 None | — | ✅ 显式 `E-UNSUPPORTED` |

#### C. `options(...)` 语义现状

| 选项 | parser | 效果 | 判定 |
|---|---|---|---|
| `pure` | ✅ | 去掉 `sideeffect` | ✅ 有测试 `pure_option_drops_sideeffect` |
| `nomem` | ✅ | 去掉 `sideeffect` | ✅ |
| `nostack` | ✅ | **无效果**（承诺） | 🟡 只是接受 |
| `preserves_flags` | ✅ | **无效果**（承诺） | 🟡 只是接受 |
| `readonly` | ✅ | **无效果** | 🟡 只是接受 |
| 未知选项 | — | `E-ASM-OPTION` | ✅ `unknown_asm_option_is_rejected` |

### 12.4.6 引导管线表

#### A. 文件职责

| 文件 | 职责 | 关键点 |
|---|---|---|
| `boot/loader.s` | 32 位 multiboot 入口 → GDT → 页表 → 长模式 → 打印 `L` → `jmp *_kernel_blob` | `.incbin "kernel64.bin"` 在 `.kernel` 段 |
| `boot/loader.ld` | 加载器 + 内核的布局；**内核基址唯一来源** | `. = 0x200000; .kernel : { *(.kernel) }` |
| `boot/kernel64.man` | Man 内核：`#[entry] fn _start()` + 一次真实调用 + `asm!` 打印 `M` | 故意留调用以证明 64 位栈 |
| `crates/lanc/src/image.rs` | 把上面三步收进一条命令 | `include_str!` 嵌入 + `loader_base` 解析 |
| `crates/lanc/src/main.rs::linker_script` | 内核 ELF 的链接脚本（含两条 ASSERT + `/DISCARD/`） | 基址作为参数传入 |
| `scripts/boot-m3.ps1` | 人用的薄壳：调 `lanc --boot-image` + QEMU + 断言 `BLM` | 与自动化测试同一条路径 |

#### B. 加载器内部顺序（`boot/loader.s`）

| 步 | 动作 | 关键指令/约束 |
|---|---|---|
| 1 | multiboot1 头（`.section .multiboot`） | magic `0x1BADB002`、flags 0、checksum = `-magic`；必须在前 8 KiB 内、4 字节对齐 |
| 2 | `cli`，打印 `B`（32 位） | `movw $0x3F8,%dx; movb $0x42,%al; outb` |
| 3 | `lgdt gdt_ptr` | 5 项 GDT：null / 32 代码 `0x08` / 32 数据 `0x10` / 64 代码 `0x18` / 数据 `0x20` |
| 4 | 建页表：PML4→PDPT→PD，2 MiB 页恒等映射前 1 GiB | PD 项 `0x83`（P\|RW\|PS），每次 `+0x200000` |
| 5 | `cr3 = pml4`；`cr4 \|= PAE(0x20)`；`EFER.LME(bit8)`；`cr0 \|= PG(0x80000000)` | 置 PG 的下一条指令必须已在映射内 |
| 6 | `ljmp $0x18, $long_mode` | 到 64 位代码段 |
| 7 | 64 位：`ds/es/ss/fs/gs = 0x20`；`rsp = stack_top`；打印 `L` | 段基址语义消失，设 0 即可 |
| 8 | `movq $_kernel_blob, %rax; jmp *%rax` | **绝对跳转**，不重定位；偏一个字节就跳飞 |
| 9 | `.incbin "kernel64.bin"`（`.kernel` 段，4096 对齐） | 内核自己 `rep stosb` 清 `.bss` |

#### C. 内核链接脚本（`linker_script(base)`）要点

| 段/符号 | 内容 | 约束 |
|---|---|---|
| `.text` | `*(.text .text.*)` | 必须从 `base` 开始（ASSERT） |
| `/DISCARD/` | `*(.eh_frame .eh_frame.*)` | 孤儿段会挤走入口 |
| `.rodata` / `.data` | 常规 | — |
| `.bss` | `ALIGN(16)` + `__bss_start` + 64 KiB 栈（`__stack_bottom`→`__stack_top`）+ `__bss_end` | 桩用 `__stack_top`/`__bss_start`/`__bss_end` |
| `ENTRY(_start)` | 入口 | 与 ASSERT 一致 |

### 12.4.7 完整命令序列（照抄可跑）

```powershell
# 0) 环境（AGENTS.md §环境）
$env:PATH = "$env:USERPROFILE\llvm\bin;$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\git\cmd;$env:PATH"
cd 'C:\Users\20823\Desktop\Man语言开发'

# 1) 只看 IR / MIR / 汇编
cargo run -p lanc -- --emit-ir  boot\kernel64.man
cargo run -p lanc -- --emit-mir boot\kernel64.man
cargo run -p lanc -- --emit-asm -o out\k boot\kernel64.man      # 产出 out\k.s

# 2) 只产内核 ELF64（看符号/布局/大小）
cargo run -p lanc -- --freestanding --kernel-only -o out\kernel64.elf boot\kernel64.man
llvm-readelf -h out\kernel64.elf
llvm-readelf -S -W out\kernel64.elf | Select-String '\.text|\.bss|\.kernel'
llvm-readelf -s -W out\kernel64.elf | Select-String '_start|l\.'
llvm-size out\kernel64.elf
llvm-objdump -d --no-show-raw-insn out\kernel64.elf | Select-String -Context 0,12 '<_start>'

# 3) 一条命令产可启动镜像（M4/M5）
cargo run -p lanc -- --boot-image -o out\image.elf boot\kernel64.man
#    等价：在 x86_64 上 --freestanding 默认就是它
cargo run -p lanc -- --freestanding -o out\image2.elf boot\kernel64.man
llvm-readelf -h out\image.elf          # 期望 Class: ELF32、Entry point 0x100000
llvm-readelf -S -W out\image.elf | Select-String '\.kernel|\.text'
llvm-objdump -d --no-show-raw-insn out\image.elf | Select-String -Context 0,20 '<_start32>'

# 4) QEMU 实跑（期望串口 BLM）
& "$env:ProgramFiles\qemu\qemu-system-x86_64.exe" `
  -kernel out\image.elf -m 128 -serial file:out\serial.txt -display none -no-reboot
Start-Sleep -Seconds 4
Get-Content out\serial.txt -Raw

# 5) 脚本 / 自动化
scripts\boot-m3.ps1 -Run 4
cargo test -p lanc --test boot
cargo test -p lanc --test qemu
cargo test -p lanc --test interrupts
cargo test -p lanc --test usermode
cargo test -p l-codegen-llvm
```

### 12.4.8 退出码与报错形态（产物相关）

| 情况 | 退出码 | 输出 | 有诊断码? |
|---|---|---|---|
| 前端/语义/MIR/借用错误 | 1 | stderr `error[E-…]` | ✅ |
| `E-NO-PANIC-HANDLER` | 1 | stderr `error[E-NO-PANIC-HANDLER]: …` | ✅ |
| CLI 用法错（互斥开关、坏参数、缺输入） | 2 | stderr `错误：…` | ❌ 无码 |
| 工具失败（clang/ld.lld/objcopy） | 1 | stderr `错误：<工具> 失败：<原始 stderr>` | ❌ 无码 |
| 无 `#[entry]` 却要镜像 | 1 | stderr `错误：--boot-image 需要 #[entry] 函数…` | ❌ 无码 |
| `--run` 的产物退出码 | 透传 | — | — |

### 12.4.9 后端路径诊断码（与仓库核对）

**已存在且会被后端路径触发：**

| 码 | 触发点 | 定义处 | 现状 |
|---|---|---|---|
| `E-NO-PANIC-HANDLER` | 有失败路径、无 handler | `codes.rs:133`；`main.rs:729` | ✅ 有正/负例 |
| `E-UNSUPPORTED` | `str` 当值；asm 操作数无法降级 | `lower.rs:712`、`lower.rs:620` | ✅ |
| `E-FORMAT-MISUSE` | `Format` 当普通值 | `lower.rs:720` | ✅ |
| `E-DOMAIN-VIOLATION` | user 域用 `asm!` / 解引用裸指针 | `check.rs:790-802`、`check.rs:571-586` | ✅ |
| `E-ASM-OPTION` | 未知 asm 选项 | `parser.rs:1499-1509` | ✅ |
| `E-PARSE-ASM-CONSTRAINT` | 约束名非法 | `parser.rs:1470` | ✅ |
| `E-PARSE-ASM-PLACEHOLDER` | 模板占位符非法 | `codes.rs:92` | ✅（码在表中） |
| `E-ATTR-UNSUPPORTED` | `link_section`/`no_mangle`/`repr(C)` 等 | `resolve.rs:163-172` | ✅ |
| `E-PARSE-TOKEN` | `#[link_section(".data")]` 的字符串参数 | `diag.rs:87` | ✅（**隐式**：parser 不支持字符串参数） |
| `E-ATTR-VALUE` | `repr(align(3))` | `resolve.rs:229` | ✅ |

**不存在（必须标 ⬜，不许编造）：**

| 期望的族 | 现状 | 建议（`D19+（待评审）`） |
|---|---|---|
| `E-CODEGEN-*` | **一个都没有**。codegen 内部失败用 `panic!`/无码 `eprintln!` | `E-CODEGEN-NO-TYPE`（`Format`/`Str` 到 codegen）、`E-CODEGEN-REPEAT-TOO-LARGE`（>1024）、`E-CODEGEN-BAD-ASM-OPERAND` |
| `E-ABI-*` | 没有 | `E-ABI-NO-ENTRY`（要镜像但无 `#[entry]`）、`E-ABI-PANIC-NO-RETURN`（handler 不是 `!`）、`E-ABI-EXTERN-NO-DECL` |
| `E-TARGET-*` | 没有 | `E-TARGET-UNKNOWN`（triple 不在白名单）、`E-TARGET-NO-DATALAYOUT`、`E-TARGET-NO-BACKEND` |
| `E-LINK-*` | 没有 | `E-LINK-UNDEFINED`（链接器报 `undefined symbol`）、`E-LINK-SCRIPT-ASSERT`（链接期 ASSERT 失败） |
| `E-ASM-CLOBBER` | 没有（`clobber` 曾静默丢弃，P0-12 后改为显式 `E-UNSUPPORTED`） | `~{memory}` 已实现（第 146 轮默认带）；其它 clobber 仍显式 `E-UNSUPPORTED`（专用码可选，1.0 内（D103）） |

**契约要求**：新增任何后端码必须 ① 加进 `codes::ALL`；② 本章加行；③ 15 章的"诊断码 ↔ 文档双向一致"测试会检查。**同一个码只能在一个地方定义**。

---

## 12.5 语义细则与边界

> 每个构造必须回答：**出错时是【报错】、【有定义】还是【错值】/【UB】**。
> 本章的判据是：**代码生成不得把"语义层已经接受的东西"变成错值或 UB**。

### 12.5.1 逐构造三分类

| # | 构造 | 期望分类 | 当前实现 | 判定 |
|---|---|---|---|---|
| 1 | 类型映射遇到 `Format`（`Str` L8b 起有胖指针类型，不再 panic） | 【报错】 | 语义层先报（`E-FORMAT-MISUSE`）；codegen 再 `panic!` 兜底 | ✅ |
| 2 | 整数溢出（**所有** `-O0..-O3/-Os`，D70） | 【有定义】panic | `llvm.*.with.overflow` / 符号位技巧 → 失败块 → `l.panic` | ✅ `overflow_traps_in_release_builds`、`overflow_checks_follow_opt_level_and_can_be_overridden` |
| 3 | 整数溢出（`--overflow-checks=off`，**显式 C-like 逃逸**） | 【有定义】回绕 | 普通 `add/sub/mul` | ✅ `overflow_wraps_with_explicit_off_in_release`（D70：不是默认行为；旧 F-4 的 `-O2` 起回绕已撤销，属历史） |
| 4 | 除零 / 取余零 | 【有定义】panic（**永远**检查） | `check_nonzero` | ✅ `division_by_zero_calls_the_panic_handler` |
| 5 | `MIN / -1`、`MIN % -1` | 【有定义】panic | `check_min_div` | ✅ `min_divided_by_minus_one_traps` |
| 6 | 移位量 ≥ 位宽 | 【有定义】panic | `check_shift_range` | ✅ `shift_range_check_appears_in_ir` |
| 7 | `f as iN` 的 NaN/越界 | 【有定义】panic | `check_float_to_int` | ✅ `float_to_int_nan_traps_instead_of_being_ub` |
| 8 | 浮点除零 | 【有定义】inf/NaN（**不** trap） | `fdiv`，无检查 | 🟡 无专项测试 |
| 9 | 浮点取负 `-x` | 【有定义】`fneg` | 发 `fneg`（P0-13 已修，旧 `sub double 0, %v` 已删） | ✅ `float_negation_uses_fneg` |
| 10 | 聚合赋值/传参/返回 | 【有定义】值语义 | 整体 load/store | ✅ `array_passed_to_function_keeps_its_elements` |
| 11 | `[v; N]`（N ≤ 1024） | 【有定义】 | `alloca` + 常量数组 store | ✅ `repeat_array_is_indexable_at_runtime` |
| 12 | `[v; N]`（非零、N > 1024） | 【报错】 | 宿主编译器 `panic!`（无码、无 span） | 🟡 P1-5 |
| 13 | 数组下标越界（常量或运行期） | 【报错】/【有定义】 | 常量越界 → `E-INDEX-OOB`（P0-14）；运行期下标插 `index < len` 检查 → trap | ✅ `constant_index_out_of_bounds_is_rejected`、`runtime_index_out_of_bounds_panics`（P0-14；旧"完全不检查"已删除） |
| 14 | `asm! in/out`（reg 与固定寄存器） | 【有定义】 | 约束 `r`/`{dx}`/`=r`/`={dx}` | ✅ 5 条测试 |
| 15 | `asm! inout/lateout/clobber` | 【报错】（未实现） | **显式 `E-UNSUPPORTED`**（P0-12 已修，不再静默丢弃） | ✅ `unsupported_asm_operands_are_rejected` |
| 16 | `asm!` 修改 RSP/RBP | 【报错】或 UB 契约 | 只写在文档里，无检查 | 🟡 P1-10 |
| 17 | `#[naked]` 带正常函数体 | 【报错】 | 无检查 → 带序言的 naked = UB | 🟡 P1-6 |
| 18 | `#[interrupt(N)]` 错误码向量 | 【有定义】 | `has_error_code` + 帧 +8 + 弹错误码 | ✅ `error_code_vectors_have_a_shifted_frame_and_pop_the_error_code` |
| 19 | 有失败路径但无 `#[panic_handler]` | 【报错】 | `E-NO-PANIC-HANDLER` | ✅ `division_without_panic_handler_is_rejected` |
| 20 | `#[panic_handler]` 返回（不是 `!`） | 【报错】 | 报错（`E-PANIC-HANDLER-RET`，第 133 轮） | ✅ **GAP-01 已修** |
| 21 | 结构体按值跨 C 边界 | 【有定义】 | 交给 LLVM 分类；**未与 C 侧对测** | ⚠️ 未验证（GAP-10） |
| 22 | `extern "C"` / `#[no_mangle]` | `#[no_mangle]` 生效；`extern "C"` 定义/只声明/声明块均可用（符号不 mangle） | 缺 ABI 版本化/双向互测 | 🟡 GAP-10 |
| 23 | 要镜像但无 `#[entry]` | 【报错】 | 驱动报错（无码） | ✅ `boot_image_requires_an_entry_function` |
| 24 | 未定义符号 | 【报错】 | 链接器原文（无码） | 🟡 P1-3 |
| 25 | 非 x86_64 目标的 data layout | 【报错】或【有定义】 | 硬编码成 x86_64 → 布局可能错 | 🔴 P1-2 / **GAP-16**（跨目标时升级为错值） |
| 26 | `--run` + 可启动镜像 | 【报错】 | 驱动显式拒绝 | ✅ `boot_image_rejects_flags_that_would_split_the_two_halves` |
| 27 | `-O0` vs `-O2` 行为 | 【有定义】一致 | QEMU 实测 | ✅ `optimization_levels_behave_the_same` |

### 12.5.2 正例 / 反例（必须能失败的测试）

| 规则 | 正例 | 反例（证明测试不是摆设） |
|---|---|---|
| 基址单一来源 | 默认 `0x200000` → `BLM` | 把 `loader.ld` 改成 `0x201000`，`boot.rs` 立刻变 `BL` |
| 入口 == 基址 ASSERT | 正常链接 | 插 `.pad : { LONG(0) }` → `ld.lld` 当场报两条 ASSERT |
| `lidt` 真的装了 | `sidt` 回读 base/limit 通过 | 删掉 `lidt()` → 三重故障、QEMU 自己退出 |
| 聚合搬运 | `[v; N]` 可按下标读回 | 曾经漏 `Repeat` 分支 → 读到指针垃圾（已修，有回归） |
| 循环尾调用 | 循环体里调用真的执行 3 次 | 曾经 `lower_expr(tail)` 丢 `call` → 副作用静默丢失（已修） |
| `E-NO-PANIC-HANDLER` | 有 handler 可编 | 无 handler 编不过且码正确 |

### 12.5.3 边界清单（F 表：现状落在哪个分类）

| 编号 | 现象 | 分类 | 证据 | 结论 |
|---|---|---|---|---|
| F-1 | `inout`/`lateout`/`clobber` 曾被静默丢弃（P0-12 前） | 曾为**错值**（约束不生效） | `resolve.rs:2145-2175` | ✅ **已修（P0-12）**：显式 `E-UNSUPPORTED`，测试 `unsupported_asm_operands_are_rejected`；实现留 L8（OQ-12-01） |
| F-2 | 浮点取负发整数 `sub` | **报错**（下游 llvm-as/clang 拒绝） | `emit.rs` 的 `Unary(Neg)` | ✅ **已修（P0-13）**：改 `fneg`，测试 `float_negation_uses_fneg` |
| F-3 | 数组下标不检查 | **UB**（安全代码里） | `check.rs`、`lower.rs` | ✅ **已修（P0-14）**：常量越界 `E-INDEX-OOB`；运行期插 `index < len` → trap（`runtime_index_out_of_bounds_panics`） |
| F-4 | 非 x86_64 目标用 x86_64 data layout | **错值**（跨目标） | `main.rs:70` | 🔴 P1（**GAP-16**；1.0 前必须换成从 LLVM 取，见 OQ-12-08） |
| F-5 | `repeat > 1024` 走宿主 panic | **报错**（形态差） | `emit.rs:758` | 🟡 改成诊断码 + span |
| F-6 | `find_ty` 找不到返回 `TyId(0)` | **错值**（潜在） | `emit.rs:1316` | 🟡 改成 `Option` 并在缺失时报错 |
| F-7 | `int_bits` 的 `_ => 64` | **错值**（潜在） | `emit.rs:1348` | 🟡 改成穷尽 + 非整数显式报错 |
| F-8 | panic handler 返回后落到 `unreachable` | **UB** | `lower.rs` 失败块、`emit.rs` | ✅ **GAP-01 已修（第 133 轮）**：MIR 验证器拒绝可返回 handler；见 §12.3.8-f |

### 12.5.4 优化一致性边界

- **必须一致**：`-O0` 与 `-O2` 的可观察行为（返回值、串口输出、trap 与否）。已由 `optimization_levels_behave_the_same` 覆盖一条垂直切片，**不是全量矩阵**。
- **允许不同**：代码大小、指令选择、是否内联、循环是否向量化。
- **禁止**：靠优化才正确的语义（例：依赖 `unreachable` 之后不可达来"实现"返回；依赖 `noalias` 来"实现"借用检查）。

### 12.5.5 本章禁止事项（⛔）

| # | 禁止 | 理由 |
|---|---|---|
| 1 | 在 codegen 里"猜"类型/宽度/符号性 | 违反不变量 1，Man 的 7 类静默错值都来自这里 |
| 2 | 用 `_ =>` 兜底 `match TyData` | 新增变体会静默落到错误分支 |
| 3 | 用 `llvm.memcpy`/`memset` 做聚合搬运或清零 | freestanding 下引库符号 |
| 4 | 给指针 GEP 加 `inbounds` | MMIO/越界指针合法 |
| 5 | 把 `print` 写死到 `stdout`/`printf` | 内核不能用；见 13 章 |
| 6 | 硬编码 `main` 作为入口 | 违反不变量 8 |
| 7 | 把"语义层接受、codegen 拒绝"当已知问题留着 | 规划明令 P0 |
| 8 | 把只有行表的 `-g` 说成完整 DWARF（变量/参数位置表未做） | 假承诺；行表已实现（§12.3.9-a），变量表没有 |
| 9 | 在没实现 `clobber` 时静默接受它 | 假内存屏障，比报错危险得多（现状：显式 `E-UNSUPPORTED`，P0-12） |

---

## 12.6 实现落点

### 12.6.1 `crates/l-codegen-llvm/`

| 文件 | 项 | 作用 | 状态 |
|---|---|---|---|
| `src/lib.rs` | `pub mod emit; pub mod ty;` + re-export | 对外只暴露 `emit_module{,_opts}`、`CodegenOptions`、`llvm_ty`、`llvm_typedefs`、`returns_void` | ✅ |
| `src/ty.rs` | `llvm_ty(types, ty) -> String` | **唯一**类型映射（§12.4.1） | ✅ |
| `src/ty.rs` | `returns_void(types, ty)` | `Unit`/`Never` 判定（返回位置写 `void`、字段不 alloca） | ✅ |
| `src/ty.rs` | `llvm_typedefs(types) -> Vec<String>` | 模块头部的 `%struct.*`/`%enum.*` 定义 | ✅ |
| `src/emit.rs` | `CodegenOptions { loop_vec_width: u32 }` | 唯一的代码生成旋钮（**默认 4**；`0` 显式关） | ✅ |
| `src/emit.rs` | `emit_module` / `emit_module_opts` | 模块骨架：datalayout/triple、`llvm.memcpy` 声明、`l.panic` 声明、typedef、全局、`@llvm.used`、`_start` 桩、`<name>_isr` 桩、逐函数 | ✅ |
| `src/emit.rs` | `struct FnCtx<'a>` | 函数级状态：`types`、`f`、`out: String`、`next_tmp`、`slots`、`loop_vec_width`、`meta_defs`、`next_meta` | ✅ |
| `src/emit.rs` | `FnCtx::tmp()` / `place_addr()` / `place_ty()` | SSA 临时名、字节 GEP 链、place 末尾类型 | ✅ |
| `src/emit.rs` | `emit_fn` | `define` 头、`alloca`（含对齐）、参数 store、入口 `br`、逐块发射 | ✅ |
| `src/emit.rs` | `emit_stmt` / `emit_rvalue` / `emit_operand` / `emit_term` | §12.4.2 的三个 `match` | ✅ |
| `src/emit.rs` | `param_attrs` / `fn_params` / `fn_ret` / `mangle` / `is_aggregate` | ABI 与命名（§12.4.3） | ✅ |
| `src/emit.rs` | `has_error_code` / `float_const` / `int_const` / `int_bits` / `find_ty` | 桩/常量/宽度的辅助 | 🟡 见 §12.2.3 |
| `tests/ty.rs` | 14 条 | 类型映射 + 与 `layout_of` 交叉验证 + `llvm-as` | ✅ |
| `tests/emit.rs` | 13 条 | 端到端 IR + `llvm-as` | ✅ |

**未来要加的模块（⬜，对应 §12.9）**：

| 模块 | 职责 | 迁 LLVM-C 时是否保留 |
|---|---|---|
| `target.rs` | `TargetSpec` 结构、triple 白名单、从 LLVM 取 data layout/CPU/features | 保留（只是数据来源变） |
| `abi.rs` | 调用约定选择、`extern "C"`/`repr(C)` 校验、`sret`/`byval` 的显式规则 | 保留 |
| `debug.rs` | `-g` 的 DI 节点生成（**行表现已在 `emit.rs` 内实现**；本模块是拆分建议） | 保留（文本 IR 已能做行表） |
| `verify.rs` | 发 IR 之前的结构自检（每个函数有终结符、每个 `%t` 只定义一次） | 保留 |

### 12.6.2 `crates/lanc/`

| 文件/项 | 作用 | 状态 |
|---|---|---|
| `main.rs::linker_script(base)` | 内核链接脚本：`ENTRY(_start)`、`/DISCARD/ .eh_frame`、`__bss_start/__stack_*/__bss_end`、两条 `ASSERT` | ✅ |
| `main.rs::DATALAYOUT` | 硬编码 x86_64 SysV data layout | 🟡 P1-2 / GAP-16 |
| `main.rs::target_of(triple)` | 按 triple 前缀给 `Target { pointer_bits }` | 🟡 启发式 |
| `main.rs::host_triple()` | 宿主 triple（Windows/macOS/Linux） | ✅ |
| `main.rs::main` | 参数解析、互斥校验、管线编排（parse→resolve→check→lower→verify→borrow→dce→verify→codegen→产物） | ✅ |
| `main.rs::needs_panic_handler(mir)` | 是否存在 `Statement::Panic` | ✅ |
| `main.rs::find_tool(name)` | PATH 查找 + Windows `.exe` | ✅ |
| `image.rs::LOADER_ASM` / `LOADER_LD` | `include_str!` 的引导器与链接脚本 | ✅ |
| `image.rs::loader_base(ld)` | 从 `loader.ld` 读内核基址（`.kernel` 前最近的 `. = 0x…;`） | ✅ + 3 条单测 |
| `image.rs::build(ir, triple, opt, out)` | 四步流水线（§12.3.7-b） | ✅ |
| `image.rs::run(cmd, what)` | 工具执行 + stderr 原样带回 | ✅ |

### 12.6.3 `boot/`

| 文件 | 关键内容 | 状态 |
|---|---|---|
| `boot/loader.s` | multiboot1 头、GDT、页表、长模式、`jmp *_kernel_blob`、`.incbin` | ✅ |
| `boot/loader.ld` | `. = 0x100000`（加载器）→ `. = 0x200000; .kernel` | ✅ 基址唯一来源 |
| `boot/kernel64.man` | `#[entry] fn _start()` + `uart_put()` + `asm!` 写 `M` | ✅ |

### 12.6.4 算法伪代码（发射一个函数）

```text
emit_fn(f):
  head ← "define <ret> @<sym>(<params>)<naked> {"
  for local in f.locals:
      slots[i] ← "%a{i}"
      if not returns_void(local.ty):
          head += "  %a{i} = alloca <llvm_ty>, align <layout_of.align>"
  for p in f.params: head += "  store <ty> %p{i}, ptr %a{i}"
  if f.is_entry or f.locals not empty: head += "  br label %bb0"
  for (bi, block) in f.blocks:
      body += "bb{bi}:"
      for stmt in block.stmts: emit_stmt(stmt)
      emit_term(bi, block.terminator)        # 每个块恰好一个终结符
  return head + body + "}"
```

---

## 12.7 测试与验收

> 后端测试分四层：**IR 形状**（字符串断言）→ **IR 合法**（`llvm-as`）→ **产物结构**（`readelf`/`nm`）→ **真跑**（宿主/QEMU 串口）。
> 只有第 1 层不算完成；**没有 `llvm-as` 通过 + 真跑对，不算做完**（`docs/l4/llvm-design.md` §1）。

### 12.7.1 类型映射测试（`crates/l-codegen-llvm/tests/ty.rs`，14 条）

| 测试 | 断言 |
|---|---|
| `integer_widths_match` | `i8/i16/i32/i64/u8/u32/u64` → 对应 `iN`，**不提升** |
| `bool_is_i8_not_i1` | `bool` → `i8`，且 `layout_of(bool).size == 1` |
| `char_is_i32` | `char` → `i32` |
| `floats_map_by_width` | `f32`→`float`、`f64`→`double` |
| `pointers_are_opaque` | `*T`/`&T`/`Cap<T>` 全是 `ptr` |
| `unit_and_never_are_void` | `()`/`!` → `void` |
| `arrays_keep_length_and_element` | `[u8;16]` → `[16 x i8]` |
| `tuples_become_literal_structs` | `(u8,i64)` → `{ i8, i64 }` |
| `structs_are_named` | `%struct.<id>` |
| `typedefs_are_emitted_for_structs` | 模块头部有定义 |
| `llvm_width_agrees_with_layout` | 标量文本宽度 == `layout_of.size`（**交叉验证**） |
| `typedefs_pass_llvm_as` | 类型定义过 `llvm-as`（没装则跳过） |
| `no_typedefs_when_no_nominal_types` | 空表不产定义 |
| `all_interned_types_map_without_panic` | 遍历 `0..len` 不 panic |

### 12.7.2 端到端 IR 测试（`crates/l-codegen-llvm/tests/emit.rs`，13 条）

| 测试 | 断言 |
|---|---|
| `simple_add_function` | 基本 `define`/`add`/`ret` + `llvm-as` |
| `every_block_gets_a_label_and_terminator` | 每块 `bbN:` 且有终结符 |
| `comparisons_pick_signed_or_unsigned` | `slt` vs `ult` |
| `division_and_shift_pick_by_signedness` | `sdiv/udiv`、`ashr/lshr` |
| `field_access_uses_byte_offsets_and_no_inbounds` | 字节 GEP、**无 `inbounds`** |
| `cast_truncates_and_extends` | `trunc`/`sext`/`zext` |
| `while_loop_generates_a_back_edge` | 回边 `br` |
| `match_generates_a_switch` | `switch` |
| `entry_function_keeps_its_raw_name` | entry 的符号规则 |
| `struct_typedefs_are_emitted` | `%struct.*` 出现 |
| `repeat_array_literal_is_copied_not_pointer_stored` | **P0 回归**：整体 load/store，不是 `store ptr` |
| `loop_hint_is_off_by_default` | 默认不发 `!llvm.loop` |
| `loop_hint_is_emitted_for_simple_loops` | 显式宽度时挂元数据 |

### 12.7.3 驱动/产物测试

**`crates/lanc/tests/cli.rs`（11 条）**：`emit_ir_produces_llvm_ir`、`emit_mir_produces_text`、`program_runs_and_returns_exit_code`、`arithmetic_is_evaluated_at_runtime`、`errors_go_to_stderr_and_exit_nonzero`、`borrow_error_blocks_compilation`、`freestanding_produces_an_executable_elf`、`entry_point_is_the_start_symbol`、`freestanding_has_no_dynamic_linking`、`freestanding_has_text_section`、`inline_asm_reaches_the_binary`。

**`crates/lanc/tests/boot.rs`（9 条）**：`boot_image_runs_the_man_kernel_in_long_mode`（QEMU `BLM`）、`boot_image_is_elf32_with_the_kernel_at_the_loader_base`、`loader_entry_stays_in_the_first_page`、`boot_image_defaults_to_the_source_stem`、`boot_image_requires_an_entry_function`、`boot_image_rejects_flags_that_would_split_the_two_halves`、`emit_modes_are_not_constrained_by_the_image_rules`、`freestanding_defaults_to_a_bootable_image`、`kernel_only_produces_the_raw_kernel_elf`。

**`crates/lanc/tests/qemu.rs`（3 条）**：`qemu_boots_the_slice_and_prints_m`、`a_kernel_that_writes_nothing_prints_only_the_boot_prefix`、`optimization_levels_behave_the_same`。

**`crates/lanc/tests/interrupts.rs`（1 条）**：`divide_error_is_caught_and_prints_the_frame` —— 内核自建 4096 字节 IDT / 256 门、`lidt`、`sidt` 回读、`div` 触发 #DE、handler 打印 `RIP/CS/RFLAGS` 后 halt；断言 QEMU 4 秒后仍活着（不三重故障）。

**`crates/lanc/tests/usermode.rs`（4 条）**：`ring3_is_isolated_by_page_and_the_kernel_restarts_the_user_task`、`error_code_vectors_have_a_shifted_frame_and_pop_the_error_code`、`user_mode_uart_driver_gets_a_port_capability_and_restarts`、`asm_with_output_in_a_block_tail_keeps_its_output_operand`。

**`crates/lanc/tests/checks.rs`（89 条，与本章相关的子集）**：

| 主题 | 测试名 |
|---|---|
| panic handler 契约 | `division_without_panic_handler_is_rejected`、`division_with_panic_handler_compiles` |
| 失败语义 | `mir_shows_the_division_check`、`shift_range_check_appears_in_ir`、`normal_division_takes_the_normal_path`、`division_by_zero_calls_the_panic_handler`、`min_divided_by_minus_one_traps`、`ordinary_negative_divisor_is_fine` |
| 溢出（D70） | `overflow_traps_in_release_builds`、`overflow_wraps_with_explicit_off_in_release`、`overflow_checks_follow_opt_level_and_can_be_overridden`、`multiplication_overflow_traps_in_release`、`unsigned_multiplication_overflow_traps` |
| asm | `asm_input_operand_reaches_the_binary`、`asm_input_shows_in_ir`、`fixed_register_class_reaches_the_binary`、`fixed_register_class_shows_in_ir`、`asm_output_operand_writes_back`、`asm_output_constraint_is_eq_r`、`asm_options_keep_sideeffect_by_default`、`pure_option_drops_sideeffect`、`unknown_asm_option_is_rejected`、`asm_operand_that_cannot_lower_is_reported` |
| 聚合/数组 | `array_literal_and_index_work`、`array_passed_to_function_keeps_its_elements`、`zero_repeat_uses_zeroinitializer_not_n_allocas`、`repeat_array_is_indexable_at_runtime` |
| 全局/对齐 | `static_mut_emits_a_global`、`static_global_lands_in_the_elf_with_its_size`、`static_mut_access_requires_unsafe`、`repr_align_actually_aligns_the_global`、`repr_align_rejects_bad_values`、`repr_c_on_a_static_is_rejected`、`aligned_static_is_aligned_at_runtime` |
| 指针 | `pointer_integer_roundtrip_keeps_the_value`、`pointer_casts_use_ptrtoint_and_inttoptr`、`pointer_write_emits_a_store`、`pointer_write_to_global_roundtrips`、`global_address_is_taken_via_ptr`、`global_address_is_valid_at_runtime`、`pointer_plus_int_uses_element_stride`、`pointer_arith_lands_on_the_right_element`、`pointer_plus_non_integer_is_rejected` |
| 浮点 | `float_literal_defaults_to_f64_and_suffix_overrides`、`float_literal_needs_a_float_context`、`float_arithmetic_comparison_and_casts_work`、`float_to_int_nan_traps_instead_of_being_ub` |
| 无 SSE | `freestanding_ir_avoids_sse`（IR 里无 `<2 x double>`/`xmm`） |
| 栈/存储的 P0 回归 | `write_through_a_deref_of_a_cast_is_a_real_store`、`write_through_a_cast_place_roundtrips_at_runtime`、`call_in_loop_tail_is_emitted`、`call_in_loop_tail_runs_at_runtime` |

### 12.7.4 验收矩阵（判据 → 测试 → 状态）

| 判据 | 测试/证据 | 状态 |
|---|---|---|
| MIR → IR 可读可测 | `lanc --emit-ir`；`emit.rs` 13 条 | ✅ |
| IR 语法合法 | `assert_llvm_as_accepts`（测试内）；`typedefs_pass_llvm_as` | ✅ 测试级；⬜ 驱动内（P1-9） |
| 类型/布局一致 | `llvm_width_agrees_with_layout` + clang 交叉验证（L2 已有 21 条） | ✅ |
| 裸机可启动 | `boot.rs`/`qemu.rs`（`BLM`） | ✅ |
| 无 libc/CRT | `freestanding_has_no_dynamic_linking`、`entry_point_is_the_start_symbol` | 🟡 无"未定义符号"专项 |
| 入口正确 | `entry_point_is_the_start_symbol`、`loader_entry_stays_in_the_first_page` | ✅ |
| `-O0/-O2` 一致 | `optimization_levels_behave_the_same` | ✅（切片级） |
| asm 到达产物 | `inline_asm_reaches_the_binary` + 反汇编 | ✅ |
| naked 无序言 | `#[naked]` 反汇编验证（L4.5） | ✅（文档记录，测试在 checks） |
| 溢出/除零/移位 | 见上表 | ✅ |
| 中断帧 | `interrupts.rs` + `usermode.rs` | ✅ |
| 结构体跨 C ABI | — | ⬜ **无测试** |
| 32 位目标类型映射 | — | ⬜ **无测试**（全部用 `Target::X86_64`） |
| 每个 `Ty` 变体矩阵测试（`Ty::ALL` 驱动） | ✅ `TyData::ALL_KINDS` + `l-types/tests/matrix.rs`（2026-12-14 第 132 轮，25/25；第 152 轮加 `Shared` 后 26/26） | — |
| `--check` 与全量编译退出码一致 | — | ⬜ P1-7 |

### 12.7.5 必跑命令（本章的 DoD）

```powershell
cargo test -p l-codegen-llvm            # 类型映射 + IR 形状 + llvm-as
cargo test -p lanc --test cli           # 产物结构
cargo test -p lanc --test boot          # 可启动镜像（含 QEMU）
cargo test -p lanc --test qemu          # 行为 + -O0/-O2
cargo test -p lanc --test interrupts    # 异常帧
cargo test -p lanc --test usermode      # ring3/错误码/用户态驱动
cargo test -p lanc --test checks        # 失败语义 + asm + 全局 + 指针 + 浮点
scripts\check.cmd                       # 质量门（fmt/clippy/test）
```

---

## 12.8 现状与差距

### 12.8.1 ✅ 已完成（带测试证据）

| 阶段 | 完成项 | 证据 |
|---|---|---|
| L4 | TyId → LLVM 类型（14 条） | `crates/l-codegen-llvm/tests/ty.rs` |
| L4 | MIR → IR，10（现 13）条全过 `llvm-as` | `tests/emit.rs` |
| L4 | 驱动 `lanc`：`--emit-ir`/`--emit-mir`/`-o`/`--run`/`--freestanding` | `cli.rs` 11 条 |
| L4 | freestanding ELF：`ld.lld` + 链接脚本，入口/section/无动态段 | `cli.rs` 四条 |
| L4 | `asm!` 真生成，反汇编验证 `hlt` 在产物里 | `inline_asm_reaches_the_binary` |
| L4 | i386 QEMU 输出 `M`（历史切片） | `qemu.rs`（现已切 x86_64） |
| L4 | `-O0` 与 `-O2` 行为一致 | `optimization_levels_behave_the_same` |
| L4 | 失败语义：除零/取余零/移位越界/`MIN÷-1`/溢出 全走 panic | `checks.rs` 失败语义组 |
| L4.5 | `if/else` 三块 CFG | `if_takes_the_then_branch`/`if_takes_the_else_branch` |
| L4.5 | `#[naked]` → LLVM `naked`，无序言 | 反汇编验证（L4.5 记录） |
| L4.5 | `asm! in(reg)` → `"r"` | `asm_input_shows_in_ir` |
| L4.5 | `[T;N]` + 字面量 + 下标（含传参） | `array_literal_and_index_work`、`array_passed_to_function_keeps_its_elements` |
| L4.5 | `_start` 是 naked 桩：建栈后 `jmp` 真入口 | `emit.rs` + `entry_point_is_the_start_symbol` |
| L4.5 | freestanding 关 SSE | `freestanding_ir_avoids_sse` + `-mno-sse*` |
| L5a | asm 寄存器类/输出/unsafe/.mans 库/UART 驱动 | `fixed_register_class_*`、`asm_output_*`、`mans_library_is_visible_without_import` |
| L5b-1 | 指针 ↔ 整数 `ptrtoint`/`inttoptr` | `pointer_casts_use_ptrtoint_and_inttoptr`、`pointer_integer_roundtrip_keeps_the_value` |
| L5b-2 | `static mut` → `.bss`/`.data`、`#[repr(align(N))]`、`#[used]` → `@llvm.used` | `static_mut_emits_a_global`、`repr_align_actually_aligns_the_global`、`static_global_lands_in_the_elf_with_its_size` |
| L5b-3 | `#[interrupt]` 桩 + IDT/`lidt`/`sidt` | `interrupts.rs` |
| L5b-4 | 异常帧指针作第一参数、打印 RIP/CS/RFLAGS、不三重故障 | `divide_error_is_caught_and_prints_the_frame` |
| L5c-2a | 错误码向量帧 +8、返回前弹错误码 | `error_code_vectors_have_a_shifted_frame_and_pop_the_error_code` |
| L5c-2b/3 | 4KiB 页隔离 + 用户态 UART 驱动 + 崩溃重启 | `usermode.rs` 两条 |
| L7 | `&mut`→`noalias`、`&T`→`nonnull+dereferenceable`、标量→`noundef` | `param_attrs`（基准无变化，合规用途） |
| L7 | `--emit-asm` | `main.rs:831-860` |
| L7 | `--loop-vec-width`（默认 4；`0` 关） | `loop_hint_is_*` 两条 |
| M1–M5 | 32 位加载器 + 内嵌 64 位内核 + 一条命令 + 默认可启动 | `boot.rs` 9 条、`docs/l5b/boot-m3-handoff.md` |

### 12.8.2 🟡 部分实现

| 项 | 缺口 | 严重度 |
|---|---|---|
| `asm!` 约束 | `inout`/`lateout`/`clobber` 已**显式拒绝**（P0-12 已修）；`nostack`/`preserves_flags`/`readonly` 无效果 | P1（实现待 L8） |
| `options` | 只有 `pure`/`nomem` 有真实效果 | P2 |
| `TargetSpec` | 只有 triple + 指针宽度 + 硬编码 data layout；无 CPU/features/reloc/panic 字段；无白名单（GAP-16） | P1 |
| `extern "C"` | 定义/只声明/声明块均可用且不 mangle；缺 ABI 版本化/版本化结构体/双向互测（GAP-10） | P1 |
| `#[naked]` | 无"函数体只许 asm"检查 | P1 |
| `#[panic_handler]` | 无参数（无 `PanicInfo`）、**必须返回 `!`**（返回型报 `E-PANIC-HANDLER-RET`，第 133 轮 GAP-01 关闭） | ✅ 已实现 |
| `asm!` 的 unsafe 门槛 | ✅ 已要求 `unsafe` 上下文（P0-15；`E-UNSAFE-REQUIRED`） | ✅ |
| 调试 | ✅ `-g` + 语句级 DWARF 行表（DI\*）；⬜ 变量/参数位置表、表达式级行表；`.eh_frame` 在 freestanding 下丢弃 | 🟡 |

### 12.8.3 ⬜ 计划（1.0 之前必须做的）

| # | 项 | 所属 | 退出判据 |
|---|---|---|---|
| 1 | ~~把 `inout`/`lateout`/`clobber` 实现或报错~~ | L7 契约 | ✅ 已报错（P0-12，`E-UNSUPPORTED`）；实现 `inout`/`~{memory}` 留 L8 |
| 2 | ~~浮点取负改 `fneg`~~ | L7 契约 | ✅ 已修（P0-13，`float_negation_uses_fneg`） |
| 3 | ~~数组下标边界检查~~ | L2/L3 缺口 | ✅ 已修（P0-14：常量 `E-INDEX-OOB` + 运行期 trap） |
| 4 | `TargetSpec` 结构 + data layout 从 LLVM 取 | L7 | `--target aarch64-*` 的 `--emit-ir` datalayout 与 clang 一致 |
| 5 | 链接诊断码 + 未定义符号测试 | L7 | 引用 `memcpy` 的场景报 `E-LINK-UNDEFINED`（链接器已默认拒绝，缺的是码与测试） |
| 6 | ~~`#[no_mangle]` / `#[link_section("…")]`~~ | L7 契约 | ✅ 均已支持（字符串参数解析已通；facts §7/§12） |
| 7 | `extern "C"` 只声明 + 不 mangle | L7 | 🟡 只声明/声明块/不 mangle 已可用；缺与 C 目标文件互调一个 `add(i32,i32)` 的双向测试（GAP-10） |
| 8 | 结构体按值 ABI 与 C 对测 | L7 | clang 编译的 C 函数接收/返回 Man 的 `repr(C)` 结构 |
| 9 | `Ty::ALL` 矩阵测试 | ✅ 已修（第 132 轮） | `TyData::ALL_KINDS` 穷尽 `kind()` + 每个变体 is_copy/needs_drop/layout 断言 |
| 10 | 32 位目标的类型/布局测试 | L7 | `Target{pointer_bits:32}` 下 `usize`==4、指针==4 |
| 11 | `--check` 与全量编译退出码对照 | L7 | 一组"只剩 codegen 会失败"的用例集 |
| 12 | DWARF 行表 + `-g` | L7/L8 | ✅ 行表已通（DI\*，`llvm-dwarfdump` 可看）；⬜ 变量/参数位置表（属调试完备性，GAP-24） |
| 13 | LLVM-C 迁移 | v0.5 | text 后端保留为 `--emit-ir`，object 由 LLVM-C 出 |
| 14 | LTO / PGO | 1.0 内（D103）| 有 profile 与跨模块内联的度量 |

### 12.8.4 P0/P1 台账（可直接开工）

| ID | 问题 | 位置 | 分类 | 修法 | 验收 |
|---|---|---|---|---|---|
| **P0-1** | `inout`/`lateout`/`clobber` 静默丢弃 | `l-hir/src/resolve.rs:2145-2175` | 错值（约束不生效） | ✅ **已修（P0-12）**：显式 `E-UNSUPPORTED`；实现 `inout`/`~{memory}` 留 L8 | `unsupported_asm_operands_are_rejected` |
| **P0-2** | 浮点取负发整数 `sub` | `emit.rs` 的 `Unary(Neg)` | sema 接受/codegen 产不出 | ✅ **已修（P0-13）**：按 `is_float` 发 `fneg` | `float_negation_uses_fneg` |
| **P0-3** | 数组下标不检查 | `l-hir/src/check.rs`、`lower.rs` | UB | ✅ **已修（P0-14）**：常量越界 `E-INDEX-OOB`；运行期 `i < len` → trap | `constant_index_out_of_bounds_is_rejected`、`runtime_index_out_of_bounds_panics` |
| **P0-4** | `asm!` 不要求 `unsafe` | `l-hir/src/check.rs:2637-2646` | 口径冲突（安全模型） | ✅ **已修（P0-15）**：`asm!` 必须在 `unsafe` 上下文，否则 `E-UNSAFE-REQUIRED` | `asm_outside_unsafe_context_is_rejected`、`asm_inside_unsafe_contexts_is_accepted` |
| **P1-1** | `_ =>` 兜底与 `find_ty` 回退 | `emit.rs:280/1312/1342` | 潜在错值 | 穷尽 + `Option` + 显式报错 | 代码审查 + 单测 |
| **P1-2** | data layout 硬编码 | `lanc/src/main.rs:70` | 跨目标错值 | `TargetSpec.data_layout` 由 LLVM 取 | 见 §12.8.3-4；**GAP-16** |
| **P1-3** | 未定义符号无码无测 | 链接路径 | 诊断质量 | 断言"引用 `memcpy` 时链接失败"的测试 + `E-LINK-UNDEFINED`（链接器本身已拒绝） | 见 §12.8.3-5 |
| **P1-4** | `extern "C"`/`no_mangle`/`link_section` | 属性层 | ✅ `no_mangle`/`link_section` 已生效；`extern "C"` 定义/只声明/声明块可用 | 缺双向互测/ABI 版本化（GAP-10） | 🟡 |
| **P1-5** | `repeat > 1024` 宿主 panic | `emit.rs:758` | 报错形态 | 换成 `E-CODEGEN-REPEAT-TOO-LARGE` + span | 负例 |
| **P1-6** | `#[naked]` 无体检查 | codegen | UB | 检查函数体只含 `asm!`，否则 `E-ABI-NAKED-BODY` | 负例 |
| **P1-7** | 无 `--check` 一致性测试 | 驱动 | P0 风险不可见 | 用例集 + CI | 见 §12.8.3-11 |
| **P1-8** | panic handler 可返回 | `lower.rs` 失败块、`emit.rs` | 原为 UB；**已修（第 133 轮 GAP-01）**：MIR 验证器要求 CFG 不可达 `Return`（`E-PANIC-HANDLER-RET`） | 要求返回 `!`（规范目标 `E-ABI-PANIC-NO-RETURN` 命名待统一） | 负例 `panic_handler_that_returns_is_rejected` |
| **P1-9** | 驱动不跑 `llvm-as` | `main.rs` | 硬门只在测试 | 加 `--verify-ir` 或在 debug 构建里跑 | 见 §12.8.3-4 |
| **P1-10** | asm 改 RSP/RBP 无检查 | — | UB 契约 | 文档 + 可选 `options(nostack)` 强制 | OQ-12-07 |
| **P1-11** | ✅ 引导桩 `rep stosb` 前缺 `cld`（DF 未清） | `emit.rs:337-341` | 启动期 `.bss` 反向清零/越界写（UB） | 桩开头加 `cld`，写进 §12.3.5-a 规范 | 反汇编/单测断言 `cld` 在 `rep stosb` 前；QEMU 回归（第 131 轮修复，GAP-18） |
| **P1-12** | ✅ freestanding 路径缺 `-mno-red-zone` | `main.rs` 的 clang 调用、`image.rs` | 中断踩红区（错值/UB） | freestanding/内核 clang 加 `-mno-red-zone` | IR/汇编无红区依赖 + QEMU 中断回归（第 131 轮修复，GAP-18） |
| **P1-13** | ✅ ISR 只保存 GP 寄存器，x87/XMM 未保存 | `emit.rs` 的 ISR 桩 | 中断破坏浮点/向量上下文（错值） | 保存/恢复 x87+XMM（第 140 轮落地；第 141 轮修 FXSAVE 区错位 + QEMU 往返） | 反汇编断言 + QEMU 往返（`fp_context.rs`，GAP-18 关闭） |

---

## 12.9 开放问题（OQ）

| ID | 问题 | 选项 | 建议 | 影响章 |
|---|---|---|---|---|
| **OQ-12-01** | `inout`/`lateout`/`clobber` 怎么处理？ | A 立即实现（`+r`、`~{memory}`）；B 先显式拒绝 | **部分实现**：`~{memory}`/`clobber("memory")` 第 146 轮落地；`inout`/`lateout`/其它 clobber 仍显式 `E-UNSUPPORTED`（P0-12），等 L8 | 12、13、17 |
| **OQ-12-02** | `#[naked]` 函数体该不该限制为只含 `asm!`？ | A 强制；B 只警告 | A（否则裸机栈/寄存器契约无法保证） | 12、11 |
| **OQ-12-03** | `repr(C)` 在 struct 上是否允许 | **已定案（P0-16）**：struct/enum 上 `#[repr(C)]` **已允许**（等价默认 C 布局）；fn/static 上仍 `E-ATTR-UNSUPPORTED` | 无需再选；见 facts §7 | 03、06、12 |
| **OQ-12-04** | `Float{bits}` 非 32/64 的兜底 `f<bits>` 要不要保留？ | A 删掉、穷尽 32/64；B 保留 | A（`f16`/`f128` 未定语义，不该有兜底） | 06、12 |
| **OQ-12-05** | `StorageLive/Dead` 在 IR 里要不要落成 `llvm.lifetime.start/end`？ | A 落；B 不落 | B 现在（无 Drop、无优化收益），接 Drop 时再评估 | 09、12 |
| **OQ-12-06** | `Unary(Neg)` 浮点语义 | 已定：`fneg`；但 `-0.0` 与 NaN 的符号位要不要保 | 保（`fneg` 天然保） | 12 |
| **OQ-12-07** | 红区（128 字节）在裸机/ISR 下能不能用？ | A 全局 `-mno-red-zone`；B 只在 ISR 里注意 | A；**已落地**：freestanding x86_64 加 `-mno-red-zone`（GAP-18 关闭） | 12、13 |
| **OQ-12-08** | data layout 从哪取？ | A `llvm-config --host-target` / `clang -print-target-triple` + 目标 JSON；B 内置一张表 | A（B 会漂）；现状硬编码 x86_64（GAP-16） | 12、14 |
| **OQ-12-09** | 目标 triple 白名单要不要强制？ | A 只允许 Tier 表里的 triple，其他报 `E-TARGET-UNKNOWN`；B 任意透传 | A；**现状 B（`bogus-none` 也接受）→ GAP-16** | 12、17 |
| **OQ-12-10** | `extern "C"` 的 `declare` 从哪来？ | A 语言内 `extern fn f(…)` 只声明；B 读 C 头（不做） | A —— **已落地**（只声明/声明块可用）；缺双向互测（GAP-10） | 12、13 |
| **OQ-12-11** | `#[link_section]` 先支持字符串参数还是先做 `#[used]`？ | A parser 支持字符串参数（顺带解锁 `link_section`）；B 继续不支持 | **A 已落地**（字符串位置参数/`key="…"` 已支持；facts §7） | 04、12 |
| **OQ-12-12** | `-O1` 是否应算 debug（当前算）？ | A 只有 `-O0` 算 debug；B 保持 `-O0/-O1` | B 保持并在 11 章写清；若要改，属 breaking | 11、12 |
| **OQ-12-13** | `--emit=ir` 旧写法要不要兼容？ | A 加别名；B 只留 `--emit-ir` | B（1.0 前没有用户，别背兼容包袱） | 14 |
| **OQ-12-14** | 中断桩要不要传向量号（第二参数）？ | A 传；B 不传（现状） | B 现状 + 文档；A 留到"统一桩"重构 | 12、13 |

---

## 12.10 交叉引用

### 12.10.1 原文档

| 原文档 | 本章对应 |
|---|---|
| §3.3 布局 | §12.2.1（不变量 2）、§12.4.1 |
| §3.4 泛型与约束 | §12.8.3-13/14（单态化的代码膨胀、LTO） |
| §4.2 MIR | §12.4.2（逐条降级） |
| §5.8 内存管理 | §12.3.3-d（聚合搬运与分配无关）、13 章 |
| §7.6 内联汇编 | §12.3.5、§12.4.5 |
| §7.7/§7.8 格式化 | 13 章（本章只管 `Format` 没有 LLVM 类型） |
| §8.2 后端 | §12.3.1 |
| §8.3 运行时 | 13 章 |
| §8.4 目标与 ABI | §12.3.4、§12.3.6、§12.4.3/4 |
| §8.5 调试与工具 | §12.3.9 |
| §13 可移植性 | §12.3.6、§12.4.4（Tier/交叉编译） |
| §17.2 性能（参数属性） | §12.3.3-f、§12.4.3-B |
| §17.7 1.0 门 | §12.8.3 |
| §17.8 中断硬化清单 | §12.3.5、§12.3.7 |

### 12.10.2 本目录其他章

| 章 | 关系 |
|---|---|
| 01 定位/不变量 | §12.2.1 引用十条不变量、失败三分类 |
| 02 语言总览/执行模型 | 编译管线图、Tier 定义 |
| 03 关键字/属性 | `entry`/`naked`/`interrupt`/`repr`/`used`/`no_mangle` 的属性表 |
| 04 词法 | `.eh_frame`、字符串参数（`link_section("…")`）的语法缺口 |
| 05 语法 | `asm!` 完整文法、`extern "C"` |
| 06 类型/布局 | `layout_of`、enum 布局（本章 §12.4.1 的输入） |
| 08 HIR/类型检查 | `TyId`、`Place`、域检查 |
| 09 MIR/CFG/验证器 | §12.4.2 的输入；`trap_block`/`SwitchInt` |
| 10 借用/能力/域 | `noalias` 的前提、`asm!` 的域限制 |
| 11 失败语义 | 检查算术的语义、panic 契约、`-O0/-O2` |
| 13 运行时/core/std | `l.panic`、`memcpy` 来源、`PanicInfo`、格式化 sink |
| 14 工具链 | `--target`/`--freestanding`/`--boot-image` 的 CLI 归属 |
| 15 测试策略 | 三层验证、`llvm-as` 门、QEMU 矩阵 |
| 17 路线图 | §12.8.3 的 14 项计划排期 |
| 18 附录 | 诊断码总表（`E-LINK-*`/`E-CODEGEN-*`/`E-ABI-*` 待新增） |
| 19 决策 | 已关闭：OQ-12-01/03/10/11；仍开放：14.1-b 文本 builder 化、OQ-12-08/09（GAP-16）；OQ-12-07（red zone）已随 GAP-18 关闭（freestanding 加 `-mno-red-zone`，第 141 轮 GAP-18 关闭） |
| **22 章** | **GAP-01/02（已关闭）**；剩余 **GAP-03/07**（并发/能力）、**GAP-10**（mangling/ABI 版本化/FFI）、**GAP-16**（target 白名单/datalayout/help 旧语义） |

## 决策回写（2026-12-14 校准）

- **D30（已实现，P0-19）**：浮点→整数按**目标类型**选 `fptosi/fptoui`，并在 lowering/MIR 先做 NaN/区间检查再降级。codegen 只负责"已检查后的转换"（`check_float_to_int`）。
- **D31（未实现，缺口）**：符号命名契约 = mangling（包前缀 + 泛型实参后缀 + 转义）；`#[no_mangle]`/`extern "C"` 除外。**当前实现只有 `l.<name>`**，与包前缀设计冲突 → **GAP-10**，泛型落地前冻结。
- **D40（已实现，P0-15）**：`asm!` 要求 unsafe 上下文，RSP/RBP 检查在 HIR asm 语义阶段强制；codegen 只按 `#[naked]`/普通函数假设生成，不再兜底。
- **D70（已实现，P0-26）**：所有 `-O` 级别默认检查整数溢出；`--overflow-checks=off` 才回绕；`unchecked { }` 是性能承诺。旧 F-4 的 `-O2` 回绕已撤销（历史）。
- 实测注记（历史）：21 章 §3 记录浮点取负 IR `sub double` 被 `llvm-as` 拒绝（P0-13，**已修**）——说明文本 IR 也必须过工具链门（`llvm-as` 是硬门，不是建议）。

---

