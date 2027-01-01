# 19. 完整清单（源码对照，生成页）

> 状态：🟡 **生成页（2027-01-01；GL-05 未关闭）**。本页由 `scripts/manual-index.ps1 -Sync` 从设计 18/03、源码表与教程附录提取生成；**不要手改本页**，改模板/源后用脚本重生成；`-CheckOnly` 校验漂移。定位：GL-05 判据 2/5 的“完整清单”入口；**不是规范正文**，权威 = 真实行为/实测 > 规范 > 20/21；**不称 clean / Gate 通过 / 1.0 完成**；不把 ⬜/planned 写成可用。
>
> 计数：27 关键字；30 属性行（KNOWN_ATTRS 27 + UNSUPPORTED_ATTRS 字面量 11）；32 BI；104 诊断码；18 §8.1 表 19 行；教程附录 D 23 行

## 0. 来源链与“不手写第二份”

| 内容 | 单一源（权威） | 本页如何得到 | 上游只读契约（GL-07；本页不改 03/18/源码） |
|---|---|---|---|
| 27 关键字 | `crates/l-frontend/src/token.rs::KEYWORDS` | 源码顺序 + 18 §6 类别 + 教程附录 A 解释 | `scripts/contract-keywords.ps1`（源码/18/契约测试） |
| 属性 | `crates/l-hir/src/resolve.rs::KNOWN_ATTRS`/`UNSUPPORTED_ATTRS` | 18 §5 属性总表索引 | `scripts/contract-attrs.ps1` |
| 内建名 BI-01..32 | `设计文档/03` §5（BI 表） | 18 §7 BI-INDEX 生成块（原样抽取） | `scripts/contract-bi.ps1`（单源/漂移/分类） |
| 工具命令 | `lanc --help` + `crates/lanc/src/main.rs` | 18 §8.1/§8.2 表 | `scripts/contract-cli.ps1` |
| 诊断码 104 | `crates/l-frontend/src/diag.rs::codes::ALL` | 18 §3.0 生成表；脚本再把 `codes::ALL` 与表逐码双向对照 | `scripts/gen-diag-list.ps1` + `contract-all.ps1` diagnostics |
| 概念/术语 | 教程 00 附录 D（概念索引）/附录 G（术语表） | 附录 D 表原样抽取；术语表见教程附录 G | 教程片段不变量（`manual-fragments-check.ps1`） |

> 本页只做“可核对索引”：关键字/属性/BI/CLI/诊断码的**数量/名称/顺序/状态**以源与设计 18 为准；触发规则与完整语义看 18 章与各规范章。脚本在每次生成/校验时核对：关键字 27、属性表 30 行（`KNOWN_ATTRS` 27 + `UNSUPPORTED_ATTRS` 字面量 11）、BI 32 条、诊断码 104 且与 `codes::ALL` 集合一致；任何不符直接失败（不写半份清单）。

## 1. 27 关键字（1.0 = 27；源码 `KEYWORDS` 顺序）

> 解释取教程附录 A；类别取 18 §6；“教程/示例位置”只是导航（`00` = 零基础教程；`examples/` = 可运行示例集；`ref` = 参考手册章节）。上下文词 `dyn`/`unchecked` 不在 27；`self`/`Self` 当前是普通标识符（L9 目标，非 1.0 关键字）。`mod` 目前整体未实现（保留关键字）——表中仍列，但示例为 ⬜ 规划，不可当可运行代码。

| # | 关键字 | 类别（18 §6） | 解释（教程附录 A） | 教程/示例位置 |
|---:|---|---|---|---|
| 1 | `let` | 声明 | 声明变量；默认不可变 | 00 2.1; examples/02-vars-types.man |
| 2 | `mut` | 声明 | 可变绑定/`&mut T`/`static mut` | 00 2.1; examples/02-vars-types.man |
| 3 | `fn` | 声明 | 函数声明/函数类型 | 00 5.1; examples/04-functions-recursion.man |
| 4 | `return` | 控制流 | 从函数返回 | 00 5.2; examples/04-functions-recursion.man |
| 5 | `if` | 控制流 | 条件分支 | 00 4.1; examples/03-control-flow.man |
| 6 | `else` | 控制流 | `if` 的否定分支/`else if` | 00 4.1; examples/03-control-flow.man |
| 7 | `while` | 控制流 | 条件循环 | 00 4.2; examples/03-control-flow.man |
| 8 | `for` | 控制流 | 遍历循环 | 00 4.3; examples/03-control-flow.man |
| 9 | `in` | 控制流 | `for` 的迭代源分隔 | 00 4.3; examples/03-control-flow.man |
| 10 | `loop` | 控制流 | 无限循环 | 00 4.4; ref 02 (verified example) |
| 11 | `break` | 控制流 | 跳出循环 | 00 4.4; ref 02 (verified example) |
| 12 | `continue` | 控制流 | 进入下一轮循环 | 00 4.3; ref 02 (verified example) |
| 13 | `struct` | 声明 | 结构体声明 | 00 6.1; examples/05-struct-methods.man |
| 14 | `enum` | 声明 | 枚举/tagged union | 00 6.4; examples/06-enum-match.man |
| 15 | `match` | 控制流 | 模式匹配；必须穷尽 | 00 4.5, 6.4; examples/06-enum-match.man |
| 16 | `impl` | 模块/声明 | 固有方法/trait 实现 | 00 6.2; examples/05-struct-methods.man |
| 17 | `trait` | 模块/声明 | 接口/trait 声明 | 00 8.1; examples/11-trait-dyn-closure.man |
| 18 | `use` | 模块/声明 | 引入常量/模块项 | 00 10.1 (限制见 ref 08) |
| 19 | `mod` | 模块/声明 | 内联模块 | 00 10.1 (⬜ 未实现; 仅目标语法) |
| 20 | `const` | 声明 | 编译期常量 | 00 2.7; examples/15-const-static.man |
| 21 | `static` | 声明 | 全局静态项 | 00 2.7; examples/15-const-static.man |
| 22 | `unsafe` | 安全/ABI | 显式承担不安全证明 | 00 9.1; examples/17-unsafe-pointer.man |
| 23 | `extern` | 安全/ABI | C ABI 外部声明/块 | 00 9.1, 12 (C ABI 子集; ref 06) |
| 24 | `asm` | 安全/ABI | 内联汇编（`asm!` 形式） | 00 9.2, 11.1; examples/qemu/uart.man |
| 25 | `as` | 运算/字面量 | 显式类型转换 | 00 2.5; examples/02-vars-types.man |
| 26 | `true` | 运算/字面量 | 布尔真 | 00 2.1; examples/02-vars-types.man |
| 27 | `false` | 运算/字面量 | 布尔假 | 00 2.1; examples/02-vars-types.man |

## 2. 属性（18 §5 属性总表索引）

> 硬规则：未知属性 → `E-ATTR-UNKNOWN`；认得出但未实现 → `E-ATTR-UNSUPPORTED`（禁止“接受但无效果”）。`#[test]` 已实现（`lanc test` 收集，AT-30）；`#![no_std]` 为规划/未实现（不在 `KNOWN_ATTRS`）；`#[repr(C)]`/`#[repr(packed)]`/`#[repr(align(N))]` 共用 `repr`。

| 编号 | 属性 | 状态 |
|---|---|---|
| AT-01 | `#[repr(C)]` | ✅ struct/enum 允许（P0-16）；fn/static 报 `E-ATTR-UNSUPPORTED` |
| AT-02 | `#[repr(packed)]` | ✅ 仅 struct；enum 拒绝 |
| AT-03 | `#[repr(align(N))]`（static/struct/enum） | ✅；多参数 `#[repr(C, align(16))]` 不支持 |
| AT-04 | `#[entry]` | ✅ |
| AT-05 | `#[interrupt(N)]` | ✅ |
| AT-06 | `#[naked]` | ✅ |
| AT-07 | `#[domain(kernel/user)]` | ✅（函数级；无链接/页表隔离，22 章 GAP-07） |
| AT-08 | `#[link_section("...")]` | ✅（static + 函数） |
| AT-09 | `#[no_mangle]` | ✅（`extern "C"` 定义/声明/块均已支持） |
| AT-10 | `#[no_alloc]` | ✅（MIR 调用图检查；2026-12-12） |
| AT-11 | `#[alloc]` | ⬜（`UNSUPPORTED_ATTRS` 有效未实现 8 项之一） |
| AT-12 | `#[opaque]` | ⬜（有效未实现 8 项） |
| AT-13 | `#[internal]` | 🟡 语义有；跨包 `E-ITEM-INTERNAL` 无发射点 |
| AT-14 | `#[override]` | ✅ |
| AT-15 | `#[unsafe(reason=...)]` | ✅（字符串参数已支持） |
| AT-16 | `#[panic_handler]` | ✅ 存在且必须发散（返回型 → `E-PANIC-HANDLER-RET`；第 133 轮 GAP-01 关闭） |
| AT-17 | `#[global_allocator]` | ⬜（有效未实现 8 项） |
| AT-18 | `#[used]` | ✅ |
| AT-19 | `#[inline]` | ✅（`inlinehint`） |
| AT-20 | `#[cold]` | ✅（`cold`） |
| AT-21 | `#[must_use]` | 🟡 函数已支持（`W-MUST-USE`）；类型未做 |
| AT-22 | `#[deprecated]` | 🟡 函数已支持（`W-DEPRECATED`）；类型/static 未做 |
| AT-23 | `#[cfg(...)]` | ⬜（有效未实现 8 项） |
| AT-24 | `#[derive(...)]` | ⬜（有效未实现 8 项） |
| AT-25 | `#[driver]`（SDK） | ⬜（有效未实现 8 项） |
| AT-26 | `#[task]`（SDK） | ⬜（有效未实现 8 项） |
| AT-27 | `#[fault_handler]`（SDK） | ⬜（有效未实现 8 项） |
| AT-30 | `#[test]` | ✅ 函数级：`lanc test` 收集并运行（`crates/lanc/src/test_runner.rs:86`；示例 `docs/manual/examples/16-tests.man` 实测 2 passed）；普通编译/`--run` 不执行测试入口 |
| AT-31 | `#![no_std]`（规划） | ⬜/⚠️ |
| AT-32 | `#[blocking]`（第 151 轮） | ✅ 函数级；ISR 调用图不得调到（`E-ISR-BLOCKING`，23 章 ISR-4）；只影响静态检查、不改代码生成 |

## 3. 内建名 BI-01..BI-32（18 §7 生成块；BI 是概念索引，不是全量函数清单）

> `contract-bi` 口径：03 §5 是 BI 单一源；BI 是 **32 项概念索引**（类型+函数+形式），不是源码内建函数全量清单（2027-01-01 只读对照：源码内建函数 131 个、内建类型 33 个；`Once`、`SpinLock` 为 source-only types，BI 表未列，contract-bi 记 WARN；本页不扩展 BI、不改 03/18）。9 个 source-missing 名保持 planned/未实现，**不写成已支持**。

| BI | 形式/名称（全部；含 planned） | 类别 | 状态/说明（据 03 §5） |
|---|---|---|---|
| BI-01 | `i16` `i32` `i64` `i8` `isize` | 标量 | ✅ 已实现（详见 03 §5） |
| BI-02 | `u16` `u32` `u64` `u8` `usize` | 标量 | ✅ 已实现（详见 03 §5） |
| BI-03 | `f32` `f64` | 标量 | ✅ 已实现（详见 03 §5） |
| BI-04 | `bool` | 标量 | ✅ 已实现（详见 03 §5） |
| BI-05 | `char` | 标量 | ✅ 已实现（详见 03 §5） |
| BI-06 | `str` | 复合（胖指针 ptr+len） | 🟡 部分可用/有缺口（详见 03 §5） |
| BI-07 | `Format` | 编译器内建格式类型 | ✅ 已实现（详见 03 §5） |
| BI-08 | `Cap` | 能力 | ✅ 已实现（详见 03 §5） |
| BI-09 | `user_ptr_addr` `user_ptr_from` `user_read_bytes_checked` `user_slice_addr` `user_slice_from` `user_write_bytes_checked` `UserPtr` `UserSlice` | 内核用户指针 | 🟡 部分可用/有缺口（详见 03 §5） |
| BI-10 | `!` | 类型 | ✅ 已实现（详见 03 §5） |
| BI-11 | `Arc` `Atomic` `Box` `Cap` `Cell` `CStr` `MaybeUninit` `Mmio` `Option` `Rc` `RefCell` `Result` `Shared` `String` `UserPtr` `Vec` `Volatile` | 库 | 🟡 部分可用/有缺口（详见 03 §5）；**planned/未实现（source-missing）**：`Arc` `Cell` `CStr` `MaybeUninit` `Rc` `RefCell` |
| BI-12 | `size_of` | 编译期常量 | ✅ 已实现（详见 03 §5） |
| BI-13 | `align_of` | 编译期常量 | ✅ 已实现（详见 03 §5） |
| BI-14 | `offset_of` | 编译期常量 | ✅ 已实现（详见 03 §5） |
| BI-15 | asm!(...)（形式名见 03 §5；未计入 85 个可解析名称） | 内建宏形式 | ✅ 已实现（详见 03 §5） |
| BI-16 | `log` `print` | 平台门面 | 🟡 部分可用/有缺口（详见 03 §5）；**planned/未实现（source-missing）**：`log` |
| BI-17 | `format` `format_into` | std/core | 🟡 部分可用/有缺口（详见 03 §5） |
| BI-18 | `fmt::write` | 编译器已知原语 | ⬜ 规划/未实现（详见 03 §5）；**planned/未实现（source-missing）**：`fmt::write` |
| BI-19 | `c-str` | 字面量 | ⬜ 规划/未实现（详见 03 §5）；**planned/未实现（source-missing）**：`c-str` |
| BI-20 | `?` | 后缀运算 | ✅ 已实现（详见 03 §5） |
| BI-21 | `@` | 字符串插值 | ✅ 已实现（详见 03 §5） |
| BI-22 | `critical_section_enter` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-23 | `shared_new` `shared_read` `shared_write` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-24 | `CriticalSection` | 内建类型名 | ✅ 已实现（详见 03 §5） |
| BI-25 | `cap_from_mmio` `cap_mmio_read` `cap_mmio_write` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-26 | `assert` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-27 | `assert_eq` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-28 | `assert_ne` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-29 | `Box` `Box::new` `box_new` `box_take` | 内建类型 + 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-30 | `HashMap` `hashmap_capacity` `hashmap_clear` `hashmap_contains` `hashmap_entries` `hashmap_get` `hashmap_get_or_insert` `hashmap_insert` `hashmap_keys` `hashmap_len` `hashmap_new` `hashmap_remove` `hashmap_reserve` `hashmap_shrink_to_fit` `hashmap_try_reserve` `hashmap_values` `hashmap_with_capacity` | 内建类型 + 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-31 | `mem_replace` | 内建函数 | ✅ 已实现（详见 03 §5） |
| BI-32 | `mem_swap` | 内建函数 | ✅ 已实现（详见 03 §5） |

> **planned/未实现（source-missing；保持 9 名、不补 BI、不写成已支持）**：`Arc` `Cell` `CStr` `c-str` `fmt::write` `log` `MaybeUninit` `Rc` `RefCell`。BI 是 32 项概念索引；源码有 88 个内建函数名不在 BI 表（概念索引 vs 全量函数清单口径差；不因此扩 BI）。

**使用边界**：BI 表未逐条列出的内建函数，不等于不存在（以源码 `crates/l-hir/src/resolve.rs`、`crates/l-frontend/src/parser.rs` 与 `lanc --check` 为准）；反之，BI 表里出现的 planned 名称不等于可用。未实现/受限的常见项：`log`、`fmt::write`、`c"..."`、`Rc`/`Arc`/`Cell`/`RefCell`/`MaybeUninit`/`CStr`。

## 4. 工具命令（18 §8；以 `lanc --help` 为运行时真相）

### 4.1 已实现子命令（15 个）与全局入口

| 命令 | 作用 | 状态 | 测试 |
|---|---|---|---|
| `lanc <file>`（默认） | 编译单文件 → object/image | ✅ | `lanc/tests/cli.rs` |
| `lanc --check <file>` | 只检查到 MIR/借用（不产 object） | ✅ | `checks.rs` |
| `lanc --version` | 版本 / LLVM / host 三行；`commit unknown`（本地构建未注入 `MAN_COMMIT`） | ✅ | `checks.rs` |
| `lanc --help` | 用法（stdout，退出 0） | ✅ | `checks.rs::help_lists_every_shipped_command` |
| `lanc new <名字>` | 生成 `mans.toml` + `src/main.man` | ✅ | `checks.rs::new_generates_a_project_that_checks` |
| `lanc build` | 编当前包 → `target/<name>` | ✅ | `checks.rs::build_*` |
| `lanc run` | 编当前包并执行产物 | ✅ | `checks.rs::run_*` |
| `lanc test [--list] [--filter <子串>] [--exact] [--jobs <N>] [--timeout <秒>] [--retry <N>] [--shuffle[=<种子>]] [--fail-fast] <文件或目录>...` | 跑 `#[test]` 函数（返回 `i64` 0/`()` = 通过；断言 `assert`/`assert_eq`/`assert_ne`；失败 exit 9；目录递归发现；`test --help` 有详细选项） | ✅ | `lanc/tests/test_cmd.rs`；示例 `docs/manual/examples/16-tests.man` |
| `lanc doctor [--json] [--target T]` | 自检 D1–D16 | ✅ | `checks.rs::doctor_*` |
| `lanc env --json` | 10 字段环境 JSON | ✅ | `checks.rs` |
| `lanc target list\|add\|remove`（`add --file <目录\|.tar>` 离线装包） | 交叉目标登记/离线装包（仅本地登记，无 std/sysroot/交叉工具链） | ✅ | `checks.rs::target_*` |
| `lanc pkg lock\|verify [dir]` | 包锁/校验 | ✅ | `pkg.rs` 单元 5 条；⚠️ 无集成 |
| `lanc lsp` | stdio JSON-RPC LSP | ✅ | `lsp.rs` 4 条 + `checks.rs::lsp_publishes_diagnostics_on_did_open` |
| `lanc dap` | stdio DAP（Windows x64；第 162 轮起标量局部变量/参数） | ✅（局部） | `dap.rs` 单元 5 条；`checks.rs::dap_shows_scalar_locals_and_params_at_breakpoint` |
| `lanc doc [--out 目录] [--format html\|md]` | 从 `///` 生成文档 | ✅ | `checks.rs::doc_*` |
| `lanc fmt [--check] <file>` | 只动空白的格式化 | ✅ | `fmt.rs` 6 条 |
| `lanc edit <file> [--script\|--keys]` | TUI 编辑骨架 | ✅ | `checks.rs::edit_*` |
| `lanc audit unsafe <file>` | unsafe 理由审计 | ✅ | `checks.rs::audit_*` |
| `lanc termcheck` | 终端能力探针（内部；**未写进 `--help`/usage**） | ✅（未写 usage） | ⚠️ 无测试 |

> 子命令共 **15 个**：`test`、`lsp`、`termcheck`、`audit unsafe`、`edit`、`pkg`、`fmt`、`env`、`doctor`、`new`、`target`、`build`、`run`、`doc`、`dap`。`R-03` 已由 B10-R13 修复：`termcheck` 已进 `lanc --help` 与 `termcheck --help`；18 §8.1 表内“未写 usage”为历史记录，以本节注与 `--help` 为准。计划命令（未实现 ⬜）：`lanc component install`、`lanc migrate`、`lanc toolchain`/`lancup`。

### 4.2 已实现编译选项

`--boot-image`、`--check`、`--diag-format human|json`、`--emit-asm`、`--emit-ir`、`--emit-mir`、

`--freestanding`、`--image-base`、`--kernel-only`、`--keys`、`--loop-vec-width N|auto`、`--param-attrs=on|off`、`--run`、

`--script`、`--target`、`-g`/`--debug-info`、`--hover`+`--at`、`--hints`、`--overflow-checks=on|off`、

`-o`、`-O0/-O1/-O2/-O3/-Os`、`--version`、`--help`

`lanc test` 选项：`--list`、`--filter <子串>`、`--exact`、`--jobs <N>`、`--timeout <秒>`、`--retry <N>`、`--shuffle[=<种子>]`、`--fail-fast`；

子命令选项：`target add --file <目录|.tar>`、`doc --out/--format`、`edit --script/--keys`、`doctor --json/--target`、`env --json`、`audit unsafe`。

（`lanc --help` + `lanc test --help` 共 **34** 个长选项；`scripts/contract-cli.ps1` 双向对照本节，2026-12-22 对齐后 0 fail。）

> 说明：`--diag-format human|json` 默认 human；`--overflow-checks=on|off` 默认所有 `-O` 级别检查溢出（D70）；未知 flag 报错 exit 2；`--param-attrs=on|off` 默认 off（GAP-02 实验性）；`lanc test --help` 给测试选项（`--list`/`--filter`/`--exact`/`--jobs`/`--timeout`/`--retry`/`--shuffle`/`--fail-fast`）。退出码与诊断格式细节见 18 §8.4；以当前 `lanc --help` 为准。

## 5. 诊断码（104；源码 `crates/l-frontend/src/diag.rs::codes::ALL`）

### 5.1 分类计数（按码前缀）

| 分类（码前缀） | 说明 | 数量 |
|---|---|---:|
| `E-LEX-*` | 词法 | 7 |
| `E-PARSE-*` | 语法 | 7 |
| `E-MIR-*` | MIR 验证 | 10 |
| `E-ISR-*` | 中断/ISR | 10 |
| `E-DOCTOR-*` | 工具自检（doctor） | 11 |
| `W-*` | 警告 | 3 |
| `E-*（其余）` | 类型/解析/借用/能力/格式/其他语义 | 56 |
| **合计** | codes::ALL | **104** |

### 5.2 全量（18 §3.0 生成表，原样抽取）

| # | 码 | 常量 |
|---:|---|---|
| 1 | `E-ASM-OPTION` | `ASM_OPTION` |
| 2 | `E-ASSERT-FAILED` | `ASSERT_FAILED` |
| 3 | `E-ASSIGN-IMMUTABLE` | `ASSIGN_IMMUTABLE` |
| 4 | `E-ATTR-UNKNOWN` | `ATTR_UNKNOWN` |
| 5 | `E-ATTR-UNSUPPORTED` | `ATTR_UNSUPPORTED` |
| 6 | `E-ATTR-VALUE` | `ATTR_VALUE` |
| 7 | `E-BORROW-CONFLICT` | `BORROW_CONFLICT` |
| 8 | `E-BORROW-ESCAPE` | `BORROW_ESCAPE` |
| 9 | `E-CALL-ARITY` | `WRONG_ARITY` |
| 10 | `E-CAP-COPY` | `CAP_COPY` |
| 11 | `E-CAP-FORGE` | `CAP_FORGE` |
| 12 | `E-CAST-INVALID` | `CAST_INVALID` |
| 13 | `E-CS-EFFECT` | `CS_EFFECT` |
| 14 | `E-DOCTOR-CACHE` | `DOCTOR_CACHE` |
| 15 | `E-DOCTOR-CLANG` | `DOCTOR_CLANG` |
| 16 | `E-DOCTOR-HOME` | `DOCTOR_HOME` |
| 17 | `E-DOCTOR-LLD` | `DOCTOR_LLD` |
| 18 | `E-DOCTOR-LLVM` | `DOCTOR_LLVM` |
| 19 | `E-DOCTOR-LSP` | `DOCTOR_LSP` |
| 20 | `E-DOCTOR-MANIFEST` | `DOCTOR_MANIFEST` |
| 21 | `E-DOCTOR-PKG` | `DOCTOR_PKG` |
| 22 | `E-DOCTOR-SELF` | `DOCTOR_SELF` |
| 23 | `E-DOCTOR-SMOKE` | `DOCTOR_SMOKE` |
| 24 | `E-DOCTOR-TARGET` | `DOCTOR_TARGET` |
| 25 | `E-DOMAIN-VIOLATION` | `DOMAIN_VIOLATION` |
| 26 | `E-DOUBLE-DROP` | `DOUBLE_DROP` |
| 27 | `E-DROP-CAP` | `DROP_CAP` |
| 28 | `E-DROP-COPY` | `DROP_COPY` |
| 29 | `E-DROP-REF` | `DROP_REF` |
| 30 | `E-DYN-NOT-OBJECT-SAFE` | `DYN_NOT_OBJECT_SAFE` |
| 31 | `E-FIELD-UNKNOWN` | `FIELD_UNKNOWN` |
| 32 | `E-FORMAT-MISUSE` | `FORMAT_MISUSE` |
| 33 | `E-FORMAT-NEEDS-FORMAT` | `FORMAT_NEEDS_FORMAT` |
| 34 | `E-FORMAT-TYPE` | `FORMAT_TYPE` |
| 35 | `E-INDEX-OOB` | `INDEX_OUT_OF_BOUNDS` |
| 36 | `E-INFER-AMBIGUOUS` | `INFER_AMBIGUOUS` |
| 37 | `E-ISR-ALLOC` | `ISR_ALLOC` |
| 38 | `E-ISR-BLOCKING` | `ISR_BLOCKING` |
| 39 | `E-ISR-CS` | `ISR_CS` |
| 40 | `E-ISR-EXTERN` | `ISR_EXTERN` |
| 41 | `E-ISR-INDIRECT` | `ISR_INDIRECT` |
| 42 | `E-ISR-REASON` | `ISR_REASON` |
| 43 | `E-ISR-REF-SIGNATURE` | `ISR_REF_SIGNATURE` |
| 44 | `E-ISR-RET` | `ISR_RET` |
| 45 | `E-ISR-STATIC-MUT` | `ISR_STATIC_MUT` |
| 46 | `E-ISR-TARGET` | `ISR_TARGET` |
| 47 | `E-ITEM-INTERNAL` | `ITEM_INTERNAL` |
| 48 | `E-LEX-CHAR` | `UNEXPECTED_CHAR` |
| 49 | `E-LEX-CHAR-EMPTY` | `EMPTY_CHAR` |
| 50 | `E-LEX-CHAR-LIT` | `UNTERMINATED_CHAR` |
| 51 | `E-LEX-COMMENT` | `UNTERMINATED_COMMENT` |
| 52 | `E-LEX-ESCAPE` | `BAD_ESCAPE` |
| 53 | `E-LEX-NUMBER` | `BAD_NUMBER` |
| 54 | `E-LEX-STR` | `UNTERMINATED_STR` |
| 55 | `E-LIB-NOT-FOUND` | `LIB_NOT_FOUND` |
| 56 | `E-LIT-RANGE` | `LITERAL_RANGE` |
| 57 | `E-MATCH-NON-EXHAUSTIVE` | `MATCH_NON_EXHAUSTIVE` |
| 58 | `E-METHOD-NOT-FOUND` | `METHOD_NOT_FOUND` |
| 59 | `E-MIR-BLOCK` | `MIR_BAD_BLOCK` |
| 60 | `E-MIR-DEAD-NOT-LIVE` | `MIR_DEAD_NOT_LIVE` |
| 61 | `E-MIR-DOUBLE-LIVE` | `MIR_DOUBLE_LIVE` |
| 62 | `E-MIR-DROP` | `MIR_BAD_DROP` |
| 63 | `E-MIR-DUP-TARGET` | `MIR_DUP_TARGET` |
| 64 | `E-MIR-LOCAL` | `MIR_BAD_LOCAL` |
| 65 | `E-MIR-MISMATCH` | `MIR_TYPE_MISMATCH` |
| 66 | `E-MIR-NOT-LIVE` | `MIR_NOT_LIVE` |
| 67 | `E-MIR-SWITCH-NOT-INT` | `MIR_SWITCH_NOT_INT` |
| 68 | `E-MIR-TYPE` | `MIR_BAD_TYPE` |
| 69 | `E-MISSING-RETURN` | `MISSING_RETURN` |
| 70 | `E-MISSING-TYPE` | `MISSING_TYPE` |
| 71 | `E-MONO-BUDGET` | `MONO_BUDGET` |
| 72 | `E-MOVE-OUT-OF-REF` | `MOVE_OUT_OF_REF` |
| 73 | `E-NEST-DEPTH` | `NEST_DEPTH` |
| 74 | `E-NO-PANIC-HANDLER` | `NO_PANIC_HANDLER` |
| 75 | `E-NOT-A-PLACE` | `NOT_A_PLACE` |
| 76 | `E-OVERRIDE-NO-BASE` | `OVERRIDE_WITHOUT_BASE` |
| 77 | `E-PANIC-HANDLER-RET` | `PANIC_HANDLER_RET` |
| 78 | `E-PARSE-ASM-CONSTRAINT` | `ASM_CONSTRAINT` |
| 79 | `E-PARSE-ASM-PLACEHOLDER` | `ASM_PLACEHOLDER` |
| 80 | `E-PARSE-EXPR` | `EXPECTED_EXPR` |
| 81 | `E-PARSE-ITEM` | `EXPECTED_ITEM` |
| 82 | `E-PARSE-SEMI` | `PARSE_SEMI` |
| 83 | `E-PARSE-TOKEN` | `EXPECTED_TOKEN` |
| 84 | `E-PARSE-TYPE` | `EXPECTED_TYPE` |
| 85 | `E-REF-ARITH` | `REF_ARITH` |
| 86 | `E-RESOLVE-DUPLICATE` | `DUPLICATE_ITEM` |
| 87 | `E-RESOLVE-NOT-CALLABLE` | `NOT_CALLABLE` |
| 88 | `E-RESOLVE-UNDEFINED` | `UNDEFINED_NAME` |
| 89 | `E-RESOLVE-USE` | `BAD_USE_PATH` |
| 90 | `E-SHADOW-WITHOUT-OVERRIDE` | `SHADOW_WITHOUT_OVERRIDE` |
| 91 | `E-STATIC-NOT-SYNC` | `STATIC_NOT_SYNC` |
| 92 | `E-TRAIT-BOUND` | `TRAIT_BOUND` |
| 93 | `E-TRAIT-METHOD-MISSING` | `TRAIT_METHOD_MISSING` |
| 94 | `E-TYPE-MISMATCH` | `TYPE_MISMATCH` |
| 95 | `E-TYPE-UNKNOWN` | `UNKNOWN_TYPE` |
| 96 | `E-UNINIT-USE` | `UNINIT_USE` |
| 97 | `E-UNSAFE-REQUIRED` | `UNSAFE_REQUIRED` |
| 98 | `E-UNSUPPORTED` | `UNSUPPORTED` |
| 99 | `E-UNUSED-RESULT` | `UNUSED_RESULT` |
| 100 | `E-USE-AFTER-MOVE` | `USE_AFTER_MOVE` |
| 101 | `E-VARIANT-UNKNOWN` | `VARIANT_UNKNOWN` |
| 102 | `W-DEPRECATED` | `DEPRECATED` |
| 103 | `W-MUST-USE` | `MUST_USE` |
| 104 | `W-UNUSED-VARIABLE` | `UNUSED_VARIABLE` |

> 边界：本表是**已注册码** `codes::ALL`；已注册但从未发出（如 `E-ITEM-INTERNAL`）、已使用但未注册（工具/审计级）、建议/规划码，见 18 §4（含 18 §4.1–§4.4 的逐项说明）。`contract-all` 2027-01-01 只读复核：`104 codes, 27 extras, 0 missing`。新增码（如 `E-MONO-BUDGET`）由源码 + `gen-diag-list.ps1` + 18 §3.0 同步；本页不追加第二份码表。

## 6. 概念索引（教程附录 D）与术语表

| 概念 | 一句话 | 章节 |
|---|---|---|
| 顶层语句/隐式 main | 旧写法；当前入口为 `fn main() i64`，顶层只能放项 | 1 |
| 类型推断 | 有上下文时省略类型；推不出报 `E-INFER-AMBIGUOUS` | 2 |
| 默认检查 | 越界/溢出/除零等默认失败，不静默错值 | 2/3 |
| `unchecked`/`unsafe` | 显式性能/不安全出口；需理由、审计 | 2/9 |
| 字符串插值 | `@`/`@@` 生成 `Format`，不能直接存 | 3 |
| RAII | 资源随作用域自动析构 | 7 |
| 借用 | 只读/可写借用，不能冲突/悬垂 | 7 |
| move | 所有权转移，旧变量不可用 | 7 |
| NLL | 借用活到持有者的最后一次使用 | 7 |
| `Cap<T>` | 能力令牌，不可伪造/复制；构造点审计 | 9 |
| 域 `#[domain]` | 限定代码可用的危险构造 | 9 |
| ISR | 中断上下文约束；禁止阻塞/分配/间接调用 | 9 |
| `#[no_alloc]` | 编译期禁止分配沿调用链 | 9 |
| `CriticalSection`/`Shared` | 关中断令牌 + 令牌门控共享 | 9 |
| `Volatile`/`Mmio` | 设备内存访问，DCE 不得删除 | 9 |
| C ABI/FFI | `extern "C"`、`repr(C)`、回调；完整 ABI 未完成 | 9/12 |
| 用户泛型 | 实施中（GL-04b）：泛型函数/struct/impl 方法/泛型 enum 与约束 Copy/Send/Sync 已可用（S1–S5）；S6 规范回填已提交（GAP-05 仍 OPEN；收口由 Lead 验收）；推演式/用户 trait bound/coherence/方法级泛型等未落；const 泛型见下 | 8/12 |
| const 泛型 | OQ-U-06 v1 已落地：`const N: usize`（仅 usize；显式实参；`+ - * / %`）；N 参与类型身份（`Buffer<4>`≠`Buffer<8>`；N=0 合法）；限制见 §8.4.1 | 8/12 |
| 位域 | OQ-U-05 S1–S6 已落、未收口（S1 `516ed13f8`、S2 `d26385267`、S3/S4 `7919f8d69`、S5 `b06e31aaa`、S6 `2725a829d` 规范回填 + const 泛型位宽；`bitfields` 14 tests）：布局/常量宽度/读写 RMW/构造/复合赋值/方法/泛型/const 泛型位宽/packed/align 可用；`offset_of`/`&s.f`/`&mut s.f`/`const`·`static` 构造/`Volatile`·`Mmio`·`Cap<Mmio>` 含位域显式 `E-UNSUPPORTED`；`const fn` 位域读写、C 布局交叉验证、真实 MMIO 回归、最终验证/独立复核未做；GAP-28/GL-11a 仍开 | 6/12 |
| B10–B13 | 非 B9：B10 28/40 停、B11 6/40 停、B12 1/40 停、B13 40/40 收口 clean 0/40；逐轮见 §12B/15 §15.8；未重跑/不称 clean；IR-83 OPEN | 12B |
| 系统服务 std/async | Box/HashMap/线程/TLS/事件循环未全部完成 | 6/10/12 |
| SMP/内存模型 | 锁/优先级/弱内存/litmus 未全部完成 | 9/12 |
| 真机/性能/验证 | 真机、SMP、真实负载、独立评审未全部完成 | 11/12 |

> 术语表（给完全零基础）见教程 00 附录 G；每章“概念→例子→预期/错误→常见坑”见教程 §1–§11，以及参考手册 `01`–`13`（`docs/manual/01-*.md` … `13-*.md`）。

## 7. 近期特性状态快照（2027-01-01；手工摘要，非源码枚举；随 B8 同步）

> 本节是**状态快照**（不是源码生成的枚举表；不替代 03/05/06/18/22 与实测）。非枚举部分仍是上文生成表；本节同步截至 2027-01-01（快照 HEAD `2725a829d`，14:36）的 GL-04b S6、OQ-U-06、OQ-U-05 S1–S6、B10–B13 状态；**不写收口/不称 clean**。GL-04b S1–S5 已落地、S6 规范回填 `1042ce592` 已提交（是否收口由 Lead/验收决定）；OQ-U-05 位域 **S1–S6 已落、未收口**（S6 `2725a829d` 规范回填 + const 泛型位宽；`bitfields` 14 tests）；**GAP-28/GL-11a 仍开、GL-05 未关闭、不要把位域写成全部完成**。

| 特性 | 状态（截至 2027-01-01） | 边界/证据 |
|---|---|---|
| GL-04b 用户泛型 | S1–S5 已落地（`af11c4165`→`6bc60d69d`）；S6 规范回填 `1042ce592` 已提交；**是否收口由 Lead/验收决定（本页不写关闭）** | 06 §3.4.5；22 GAP-05 **仍 OPEN**；未落：隐式推断、方法级泛型、泛型 trait 声明、用户 trait bound/coherence、`Vec`/`Map` 级 dogfood、未实例化泛型体检查、LSP 泛型签名展示 |
| OQ-U-06 const 泛型 v1 | **已落地**（`aaae9bd36`） | `const N: usize`（**仅 usize**）；显式实参（整数/顶层 const/当前 `N`/`+ - * / %` 与括号）；`Buffer<const N>`/`Arr<const N>`/`zeros`/`impl<const N>`；`N` 参与类型身份、`N=0` 合法；mangling `k<值>`；`E-MONO-BUDGET`；限制/诊断见教程 §8.4.1、参考手册 09 §9.5.1、GL-04b 计划 §8 |
| OQ-U-05 位域 | **S1–S6 已落、未收口**（S1 `516ed13f8`；S2 `d26385267`；S3/S4 `7919f8d69`；S5 `b06e31aaa`；S6 `2725a829d` 规范回填 + const 泛型位宽；`bitfields` 14 tests；S5 顺带修 `Volatile`/`Mmio` LLVM 类型 ISS-20270101-07，`volatile_field` 2 tests） | 已可用：`field: u8 : N`（基类型仅 u8/u16/u32/u64；宽度 1..=bits、顶层 `const`/算术常量表达式/const 泛型参数 `N`·`8 - N`·`N + 5` 随实例化替换）；同基类型连续 LSB 打包进同一存储单元（换基类型/普通字段/剩余位不足开新单元）、`size_of`/`align_of`、`#[repr(packed)]`/align、泛型 struct/impl（含泛型 impl）、const 泛型位宽实例；构造打包、读 `(U>>off)&mask`、写 RMW 保兄弟位域、截断、复合赋值、方法/嵌套/数组/`&mut` 引用/`&Reg`/`Box`/模式读取。显式拒绝：`offset_of`、`&s.f`/`&mut s.f`、未初始化直接写（`E-UNINIT-USE`）、`const`/`static`/`const fn` 构造、`Volatile`/`Mmio`/`Cap<Mmio>` 含位域（`E-UNSUPPORTED`）。未做/未收口：C 布局交叉验证、真实 MMIO 回归、`const fn` 位域读写、`const`/`static` 位域初始化（v1 显式拒绝）、最终验证/独立复核；**GAP-28/GL-11a 仍开；GL-05 未关闭；不要写成全部位域已完成/已收口**；计划 `docs/l9.5/oq-u-05-bitfields-plan-2027-01-01.md` |
| B10–B13 | 非 B9；B10 **28/40 停**、B11 **6/40 停**、B12 **1/40 停**、B13 **40/40 收口自停**；clean：B10–B12 未 clean、B13 **0/40**；**不称 clean** | 逐轮语义/边界见教程 §12B 与 `15` §15.8；本页未重跑；IR-83 OPEN；GL-04a/04c 未完成；B14+ 不在本页 |
| GL-05 | **未关闭**（GL-05/06/07=1/3，仅 GL-07 CLOSED F1） | 本页为 GL-05 生成对照页；Gate-L NOT_PASSED；1.0 未完成；P0 不 waiver；不称 clean |

> 注：`E-MONO-BUDGET`、`E-TRAIT-BOUND` 均已在 §5 的 104 条 `codes::ALL` 全量表中；GL-04b S5 使码表 103→104。`Once`/`SpinLock` source-only types 仍为 `contract-bi` WARN（见 open-issues ISS-20270101-04；本页不改 03/18）。

## 8. 复现与证据

- 生成（只写本页与证据 JSON）：`powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-index.ps1 -Sync`
- 校验（只读；文件漂移或计数不符 exit 1）：`powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-index.ps1 -CheckOnly`
- 证据：`docs/l9.5/gl-05-manual-index-2027-01-01.json`（md SHA256、各类计数、源 commit、检查结果）。
- 上游契约（只读；GL-07 状态，不由本页关闭/改写）：`scripts\contract-all.ps1 -CheckOnly`、`scripts\contract-bi.ps1 -CheckOnly`。
- 本页是 GL-05 用户文档的**生成对照页**；不构成 GL-05 关闭、Gate-L 通过、1.0 完成、clean 或已发布声明；P0 不 waiver。
