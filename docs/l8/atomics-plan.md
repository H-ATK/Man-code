# L8b-3 原子操作实施方案（2026-12-12）

> 前置：类型层 `TyData::Atomic{bits}` 与类型名 `AtomicU32/AtomicU64` 已完成（§6.17/§6.18）。
> 本轮盘点"怎么调原子操作"，结论是**需要一层最小内建函数机制**。

## 1. 为什么不能用方法/泛型

- 语言**没有方法语法**（`a.load()` 不存在），也没有 trait/泛型
  → `Atomic<T>::load` 这类写法现在写不出来。
- 也没有"内建函数"注册机制（查过：`resolve` 只认本文件函数 + `.mans` 库函数 +
  `Cap<T>` 特例；旧原型里的 `size_of` 在 `man-*` crate，不在主线）。

## 2. 选定方案：白名单 lib callee + codegen 特判

保持"用户可见语法最小"：

1. **resolve**：函数调用名匹配白名单前缀 `atomic_` 时，不报"函数不存在"，
   生成 `HirCallee::Lib { lib: "atomic", name }`（现有 `Callee::Lib` 形态）。
2. **checker**：给白名单里的名字逐条硬编码签名（无泛型，只能按类型后缀区分）：
   - `atomic_load_u64(p: *const AtomicU64, order: u32) -> u64`
   - `atomic_store_u64(p: *mut AtomicU64, value: u64, order: u32) -> ()`
   - `atomic_fetch_add_u64(p: *mut AtomicU64, value: u64, order: u32) -> u64`
   - `atomic_xchg_u64` / `atomic_cmpxchg_u64(p, expected, new, order) -> (u64, bool)`
   - 同组 `_u32` 版本；
   - 内存序参数必须是**编译期常量** 0=Relaxed 1=Acquire 2=Release 3=AcqRel 4=SeqCst；
     `Consume` **明确拒绝**；其余值编译期报错。
3. **MIR**：新增 `Rvalue::AtomicLoad { ptr, order }`、`Statement::AtomicStore { ptr, value, order }`、
   `Rvalue::AtomicRmw { op, ptr, value, order }`、`Rvalue::AtomicCmpxchg { ... }`（或合并为一个
   `Rvalue::AtomicOp`，看实现时枚举是否更好读）。
4. **codegen**：`load atomic i64, ptr %p <order>` / `store atomic ... <order>` /
   `atomicrmw add i64* %p, i64 %v <order>` / `cmpxchg i64* %p, i64 %expected, i64 %new <order>`；
   `cmpxchg` 的 `{i64,i1}` 结果拆成 (old, ok)。
5. **负例**：原子类型上普通算术/比较 → 编译期 `E-UNSUPPORTED`（不是静默当整数用）。

## 3. 测试计划

- 单线程运行级：`static mut` 原子变量（零初始化）→ `atomic_store_u64(addr, 7, SeqCst)` →
  `atomic_load_u64` 得 7；
- `fetch_add` 三次 → load 得 3；`cmpxchg` 成功/失败两条路径；
- 负例：非法内存序常量、`Consume`、普通 `a + 1`（原子类型）。
- （可选）多线程：需要线程创建（当前语言没有 `thread_spawn`），**不做**，用单线程语义测试 + C11 差分在后续轮次评估。

## 4. 风险

- 内存序在 codegen 里是**指令后缀**（`monotonic`/`acquire`/`release`/`acq_rel`/`seq_cst`），
  映射错会静默降级/升级 → 必须用 IR 字符串断言 + 运行测试双保险。
- `static mut` 的零初始化与 `AtomicU64` 类型是否兼容要单独验（`static` 目前只支持零初始化标量）。

## 5. 与清单的关系

这是 L8b-3 的施工图；下一步按 1→5 顺序做，每步保持 `check.cmd` 绿。
