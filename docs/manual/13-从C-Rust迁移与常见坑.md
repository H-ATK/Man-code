# 13. 从 C / Rust 迁移与常见坑

> 状态：🟡 **参考手册草稿 v0.1（2027-01-01；GL-05 未关闭）**。✅/🟡/⬜ 同 `01` 章。教程：§13（FAQ）、§14.5（示例集踩到的语法事实）、§12（未完成能力）；14 §14.9；`15`；18 §6/§8。
> 先记住：Man 是**内核/驱动/裸机能力安全语言**（不是“更好的 Rust/通用语言”）；语法与 Rust 相似但**有意的差异和大量未完成子集**；迁移时按本页核对，不要凭 C/Rust 直觉补全。

## 13.1 从 C 迁过来：最容易踩的 15 条

| C 习惯 | Man 当前做法 |
|---|---|
| `#include` / 头文件 | **没有** include；`mod` 未实现；函数/常量同文件直接用（`08` 章）；无预处理器 |
| `#define` / 宏 | **没有用户宏**（v1）；`asm!` 是内建形式；常量用 `const`；`#[cfg]`/`#[derive]` 未实现 |
| `#` 注释 | `#` 是属性开头；注释用 `//`（`///` 文档注释） |
| `int x;` 默认未初始化 | 绑定必须初始化；`let mut x: T` 后读/借用 → `E-UNINIT-USE` |
| 隐式整数/浮点转换 | **没有隐式转换**；显式 `as`；不匹配 → `E-TYPE-MISMATCH` |
| 分号结束语句 | **没有分号**；写 `;` → `E-PARSE-SEMI` |
| `int f(int x)` / `->` | `fn f(x: i64) i64`；返回类型在参数列表后，不写 `->` |
| `for (i=0; i<n; i++)` | `for i in 0i64..n { ... }`（左闭右开）；`while`；`loop`；没有 C 式 for |
| `switch` + fallthrough | `match` 必须穷尽、无 fallthrough；模式子集（字面量/枚举绑定/`_`；无区间/守卫/`|`/嵌套） |
| `struct S s = {1, 2};` | `let s = S(1, 2)` 按字段顺序；字段默认公开；无指定初始化器 |
| 裸指针 `*p` 随便用 | `&T`/`&mut T` 安全引用；裸指针 `*const T`/`*mut T` 只在 `unsafe` 解引用；违规是 UB |
| `malloc`/`free` | `Box`/`Vec`/`String` 自动析构；显式 `alloc`/`free`/`string_free`/`vec_free` 是过渡/不安全接口；无完整 allocator/OOM（GAP-17） |
| `NULL`/返回 `-1` 表示失败 | `Option<T>`/`Result<T,E>` + `match`/`?`；不要用 0/空值冒充失败 |
| `static int x;` 直接读写 | 读 `static` 得 `*const T`（`unsafe` 解引用）；`static mut` 需 `unsafe` + 并发/ISR 规则；共享用原子/`Shared`+CS |
| UB“能跑就行” | 安全子集默认检查；越界/溢出/未初始化等编译错或有定义失败；只有 `unsafe`/`unchecked` 才 UB，且要审计 |
| 变参函数/位域/`goto`/联合体 | 变参函数/`goto`/`union` 未实现（`12` 章）；用 `match`/显式结构；`#[repr(C)]` 结构体字段与 `size_of`/`offset_of` 断言；位域（OQ-U-05）**S1–S6 已落、未收口**（S6 `2725a829d` 规范回填 + const 泛型位宽；布局/读写 RMW/构造/复合赋值/方法/泛型/packed/align 可用）；`offset_of`/取址/`const`·`static` 构造/`Volatile`·`Mmio` 含位域显式 `E-UNSUPPORTED`；GAP-28/GL-11a 仍开，**不要当全部完成** |
| 手动长度/`strlen` | `&str`/`&[T]` 胖指针（ptr+len）；切片 `s[0..5]`；越界/切在 UTF-8 中间 → panic（有定义失败） |
| `printf`/格式串 | `print("...@x...")` 必须带 `@`；`format` 返回 `String`；无 `printf`；`@` 只在字符串里 |
| C ABI/动态库 | 仅 `extern "C"`/`#[no_mangle]`/`#[repr(C)]` 基础子集；完整 FFI/回调/版本化结构体 GAP-10；无 `.so`/JNI |
| `fopen`/线程/进程/时钟 | host std 运行时未完成（GL-08）；当前不能写 `std::fs`/线程；内建 std core/alloc 面（`std::str/String/Vec/HashMap/Box/mem`）2027-01-02 起可用；host std 运行时首切片（64 位有 OS）：`std::env::var`/`set_var`/`remove_var`/`current_dir`/`set_current_dir`/`vars`、`std::fs::read_to_string`/`read`/`write_string`/`write`/`append_string`/`exists`/`create_dir`/`remove_dir`/`remove`/`rename`/`open`/`create`/`read_some`/`write_some`/`flush_file`/`close_file`、`std::time::unix_seconds`/`unix_millis`/`sleep_ms`、`std::process::exit`/`args`、`std::env::args`（别名）、`std::io::print`/`eprint`/`flush`/`stdout`/`stderr`/`write_all`/`flush_file`；见 `12` 章 |

## 13.2 从 Rust 迁过来：与 Rust 不同 / 未实现的地方

| Rust | Man 当前 |
|---|---|
| 函数返回 `-> T` | **不写 `->`**：`fn f() i64`；闭包仍写 `|x: i64| -> i64 { ... }` |
| 分号/`let` 表达式/块尾值 | 无分号；本手册/示例统一显式 `return`；**v1 块尾表达式必须为 `()` 或 `!`，否则 `E-BLOCK-TAIL`**；`if` 只作语句、不是表达式 |
| `mod`/`use crate::`/`pub` | `mod` 未实现；`pub` 非关键字；`use` 子集；单文件/单包组织（`08` 章） |
| 生命周期 `'a`、返回引用 | **无生命周期语法**；返回引用多被 `E-BORROW-ESCAPE` 保守拒绝（GAP） |
| `Drop` trait、`?` 清理、panic unwind | 无用户 Drop trait；仅内建析构/显式 `drop`；panic 清理/abort 规则未完成（GL-04a）；不要依赖 |
| `Rc`/`Arc`/`Cell`/`RefCell`/`MaybeUninit`/`CStr` | **未实现**（BI source-missing 9 名；`19` §3）；共享用 `Shared<T>`+CS 或原子；用户内存用 `UserPtr` |
| `String`/`Vec`/`HashMap` 标准 API | 内建子集 + `string_*`/`vec_*`/`hashmap_*` 函数；不是方法 API；`HashMap` 仅 `<i64,i64>`；`Vec` 下标限 Copy/纯数据；缺 Entry/迭代 |
| `format!`/`println!`/`Display`/`Debug` | 无宏/无 trait 格式化；`print`/`format`/`format_into` + `@` 插值（类型子集：整数/浮点/`bool`/`str`/`&str`/`&mut str`/`String`/`char`/裸指针（`0x` 十六进制、纯 `@p`）；2027-01-01 起 `String`/`char`/裸指针值可直接插值，`&String`/其他安全引用/聚合仍拒绝；`Display` 未实现） |
| `#[derive(Clone, Copy, Debug, ...)]` | **未实现**（`E-ATTR-UNSUPPORTED`）；手动实现或内建类型 |
| `#[cfg]`/`macro_rules!` | 未实现；无宏系统（`asm!` 内建）；v1 无 `async`/`await` |
| 泛型/trait bound/`where` | 用户泛型实施中：GL-04b S1–S5 已落地（函数/struct/impl/enum/约束 `Copy`·`Send`·`Sync`；显式 turbofish `f::<T>`）；**const 泛型 v1 已落地（OQ-U-06；`const N: usize`，仅 usize/显式实参/`+ - * / %`）**；无 `where`/用户 trait bound/默认方法/关联类型/coherence/生命周期泛型（const 泛型默认值与类型参数默认值 `T = i64`/`U = T` 已支持；impl 类型参数默认值不支持（函数类型参数默认值 2027-01-01 已支持：裸调用 `f(...)` 按默认值实例化）；`09` §9.5/§9.5.1、`12` 章） |
| `Self`/`self` | `self`/`Self` 不是关键字（L9 目标；方法 `self` 按接收者处理）；无 `Self` 类型别名 |
| `if let`/`while let`/`let ... else` | **2027-01-01 起可用**（模式子集同 `match`：字面量/枚举变体绑定/`_`；`let ... else` 的 else 必须发散）；择一或模式/区间模式/`Some(Some(x))` 嵌套变体模式仍不支持；守卫与不可反驳解构模式（元组/元组结构体/结构体/Box，`match`/`if let`/`while let`）2027-01-02 起支持（见 05 §3.10）；`let (a,b)` 元组解构/`for (a,b)` 可用；枚举 `match` 须写显式泛型实参（S4） |
| `..=`/`for` 迭代器/`Iterator` | 仅 `a..b` 范围/数组/切片/`Vec`（元素 Copy/纯数据）；无 `Iterator` trait/适配器；owned 元素用索引+`vec_pop` |
| `&mut` 借用规则 | 有 NLL，但部分 Rust 可过写法被保守拒（`&mut` 嵌套聚合按值复制、`vec_get` 值聚合等）；也有 Man 允而 Rust 保守（C23/H7/H8）；见 `12A`/`14` §14.9/`15` §15.6；IR-83 OPEN |
| `unwrap`/`expect`/`?` | 仅 `Result`/`Option` 的 `?`；示例用 `match`；完整方法未承诺 |
| `static` 直接当值 | 读 `static` 得 `*const T`，需 `unsafe { *S }`；`static mut` 需 `unsafe`；并发约束 |
| `#[test]`/`cargo test` | `#[test]` + `lanc test`（返回 `i64` 0/`()`；`assert*`；失败 exit 9）；无 `cargo`/crate 生态；`mod` 未实现 |
| `std`/`alloc`/`no_std` | 无完整 std（2027-01-02 起内建 std core/alloc 面 `std::str/String/Vec/HashMap/Box/mem` 可用；fs/process/env/thread/time/io 运行时未接入）；`#![no_std]` 未实现；`no_alloc` 是函数属性（调用链禁分配）；freestanding 模式 + `#[entry]`/`#[panic_handler]`；无 OS 目标 `use std` → `E-PLATFORM-STD-UNAVAILABLE`；无分配器目标（freestanding/裸机、wasm32、thumbv8m）`alloc`/`free` 内建与分配 API（`format`/`String`/`Vec`/`HashMap` 分配方法/`Box::new`）→ `E-PLATFORM-NO-ALLOC`（host/UEFI 放行；v1 注入：顶层 `#[no_mangle] extern "C" fn malloc/free` 两者都定义） |
| 错误处理 `Box<dyn Error>`/`anyhow` | 无；用 `Result<T,E>`（错误类型自定，如 `i64`/枚举）；`?` 只做传播；不要用 0 冒充 |

## 13.3 迁移检查单（按顺序）

1. **工程**：单文件或 `lanc new` 工程；不写 `mod`/`pub`；命令先 `lanc --check`。
2. **入口**：`fn main() i64`（宿主）或 `#[entry] fn _start() !`（freestanding）；当前 host 运行要发散 `#[panic_handler]`。
3. **类型**：所有整数/浮点显式类型/后缀；无隐式转换；`Result::Err(1i64)`；类型标注消除 `E-INFER-AMBIGUOUS`。
4. **控制流**：`for i in 0i64..n`；`match` 穷尽+`_`；可用 `if let`/`while let`/`let ... else`（模式子集同 `match`，else 必须发散）；不用 `|` 或/区间/守卫/`..=`；不写 `;`/`->`（闭包除外）。
5. **所有权**：`String`/`Vec`/`Box` move 后不再用；借用缩短到 NLL 最后使用；不复制 `&mut` 聚合；对照 `12A` 边界。
6. **错误**：`Result`/`Option` + `match`/`?`；panic 只用于有定义失败；`assert*` 检查不变量；不要依赖 panic 清理。
7. **unsafe**：能不用就不用；必须用时写 `#[unsafe(reason="...")]` 并 `lanc audit unsafe`；裸指针/asm/static mut/Cap 构造/用户拷贝逐项证明。
8. **系统**：`#[no_alloc]`/ISR/域/临界区规则；能力/用户内存仅用已实现子集；不把 Cap/域当页表隔离。
9. **工具**：`lanc --check`/`--run`/`lanc test`/`fmt`/`audit`/`doc`；DAP/LSP 是子集；无发布/安装包；QEMU 仅 x86_64（`11` 章）。
10. **验证**：用 `14` 示例集/`15` 不变量/`12A` 边界自查；遇到看起来该过被拒 → 先拆小/缩作用域，再对照 FP/GAP/未覆盖；不要断言“Man 保证所有 Rust 模式”。

```man
#[panic_handler]
fn on_panic() ! { loop { } }

struct Point {
    x: i64,
    y: i64,
}

fn main() i64 {
    let pts: [Point; 2] = [Point(1i64, 2i64), Point(3i64, 4i64)]
    let mut sum: i64 = 0
    for p in pts {
        sum += p.x + p.y
    }
    print("sum=@sum\n")
    return 0
}
```

**预期输出**：`sum=10`（C/Rust 风格“结构体数组 + for 累加”的当前写法；`Point` 为纯数据 Copy 聚合，`for` 可遍历）。

## 13.4 常见坑（迁移版）

| 现象 | 原因 | 改法 |
|---|---|---|
| `E-PARSE-TOKEN`/`E-PARSE-SEMI` | C/Rust 的 `;`/`->`/`print "..."`/`for(;;)` | 去分号；返回类型写参数后；`print("...")`；`for i in 0i64..n` |
| `E-TYPE-MISMATCH` | 隐式转换/整数默认 `i32` | 显式 `as`/统一类型/`1i64` |
| `E-BORROW-CONFLICT` | 借用期间写/再借；`&mut` 别名；Rust 借用模式不适用 | 缩短借用/拆函数/字段；查 `12A` |
| `E-USE-AFTER-MOVE` | `String`/`Vec` 移动后用旧变量 | 用新变量/借用/返回所有权 |
| `E-UNSUPPORTED` | `Rc`/`Cell`/`log`/`c"..."`/`mod` 等规划特性，或泛型未落形态 | 查 `12` 章/`19` §3；用已实现子集 |
| `E-ATTR-UNSUPPORTED` | `#[derive]`/`#[cfg]`/`#[global_allocator]` 等未实现 | 删除/手写；不要写“接受但忽略”的属性 |
| `E-NO-PANIC-HANDLER`/`l.panic` | 缺发散 handler | 加 `#[panic_handler]`（教程附录 H） |
| 泛型/约束/闭包迁移报错 | 用户泛型仅 S1–S5；无用户 trait bound/推演式；闭包子集 | 显式 turbofish/约束；拆具体类型；查 `09` 章、`14` §14.9 |
| 以为 `#[test]` 像 `cargo test` 自动发现 | 需 `lanc test` 指定文件/目录；测试返回 `i64`/`()` | `lanc test`；`#[test]` 函数按当前口径；无 `mod` 多文件测试布局 |
| 以为 QEMU 过=真机过 | 仅 x86_64 TCG 目标机 | 真机/arm64/干净 VM 未做；如实标注 |

## 13.5 延伸

- 教程 §13（FAQ）、§14.5（示例集语法事实）、§12（未完成能力）；示例 `14`、`18-vec-sort-search.man`、`19-gap03-move-rehome.man`；`12A`/`14` §14.9/`15` §15.6；`03`/`04`/`09`/`10`/`12` 章；18 §5/§6/§8；`19` 完整清单。
