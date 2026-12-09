# L0 —— 语言地基文档（第一阶段）

> 依据：`C:\Users\20823\Desktop\新语言设计路径.md`
> 阶段目标：**每条规则都能回答「报错 / 错值 / UB」**。
> L0 不写编译器代码。文档没定清楚就动手，等于把 Man 的坑重挖一遍。

---

## 为什么要先写这五份

现有 Man（v0.1–v0.5）的教训只有一句：

> **不是功能少，是语义层缺位。**

七个静默错值 bug，全部来自"codegen 现场猜类型/对齐/符号性/宽度"。
而这些问题的根源不在代码生成，在**没有一份文档说清楚"这个构造的正确性由谁保证"**。

所以 L0 的五份文档不是形式，是给后面所有代码写"验收标准"。

---

## 五份文档

| # | 文档 | 要回答的问题 | 状态 |
|---|---|---|---|
| 1 | [失败模型](01-failure-model.md) | 每个构造出错时是**报错 / 错值 / UB**？ | ✅ 已冻结（§5） |
| 2 | [内存模型](02-memory-model.md) | 所有权、移动、`Drop`、未初始化、别名 | ✅ 已完成 |
| 3 | [类型系统](03-type-system.md) | 宽度、符号性、布局、泛型、trait、能力 | ✅ 已完成 |
| 4 | [目标与 ABI](04-target-abi.md) | `TargetSpec`、`#[entry]`、`repr(C)`、链接脚本 | ✅ 已完成 |
| 5 | [测试策略](05-test-strategy.md) | 矩阵、差分、优化存活、契约生成 | ✅ 已完成 |

---

## 已冻结的前置决策（D1–D12）

来自规划 §0.2，L0 期间不再讨论：

| # | 决策 |
|---|---|
| D1 | `Cap<T>` 是编译器内建不透明类型；用户资源用 `#[opaque]`；普通 struct 字段公开 |
| D2 | `mod` 只允许 inline；`mod foo;` v1 报错；跨文件只走 `.mans` |
| D3 | 局部覆写必须写 `#[override]`，否则 `E-SHADOW-WITHOUT-OVERRIDE` |
| D4 | 路径统一 `::`；`.` 只做函数调用糖 |
| D5 | `.mans` 只索引项目根目录；子目录不加载；未知库 `E-LIB-NOT-FOUND` |
| D6 | 核心属性进 §7.4；SDK 属性标注；`#[unsafe(reason)]` 统一 |
| D7 | 语言名 Man；L 是设计期代号 |
| D8 | `mans.toml` + `mans.lock`；编译速度基线 vs rustc |
| D9 | `#[internal]`（默认公开、显式内部）+ 包/工作区；`#[opaque]` 保护字段 |
| D10 | 字段级借用拆分；1.x 显式生命周期；v1 UI 用 `Msg` 枚举/函数指针 |
| D11 | Tier 1/2/3；8/16 位、极小内存、银行切换不支持 |
| D12 | 不做 C 源码兼容/C++ ABI；C ABI 只做最小互操作 |

---

## 十条不变量（写进每一份文档）

1. **类型随值走** —— 每个值/place 带 `TyId`；codegen 禁止 `infer_*`
2. **单一布局源** —— `layout_of(TyId)` 唯一实现；与 LLVM 交叉验证
3. **检查=可降级** —— `--check` 跑到 MIR；CI 断言与真实编译退出码一致
4. **无隐藏成本** —— 每个构造写清降级成本；禁止隐藏分配/格式化/锁
5. **安全分层** —— 安全子集 + `unsafe` 核心 + 能力；按域限制
6. **能力不是布尔** —— `Cap<T>`/`UserPtr<T>` 进类型系统
7. **运行时不是语言** —— `core` 无 I/O；print/alloc/panic 可替换
8. **目标/入口/ABI 一等** —— `TargetSpec`、`#[entry]`、`repr(C)`
9. **静默错值是 P0** —— 矩阵测试 + 解释器差分 + 优化存活
10. **文档从代码生成** —— 诊断/关键字/语法表单一源；CI diff

---

## 阶段顺序（不许跳）

```text
L0 文档 → L1 lexer/parser → L2 typed HIR/MIR → L3 借用/能力
→ L4 LLVM/freestanding → L5 驱动 SDK → L6 工具 → L7 1.0
```

**L4 是拐点**：不链接 libc、不依赖宿主 CRT、能产裸机镜像。
到不了 L4，不要谈 OS。

## 第一刀：垂直切片（写内核前必须过）

```text
#[entry]
fn _start() ! {
    uart_init();
    uart_put('M');
    loop {}
}
```

验收：`--emit=ir` 过 `llvm-as`；QEMU 启动输出 `M`；无 libc/CRT；
`readelf` 入口是 `_start`；O0/O2 都过；IR 里有 `asm`/`naked`。

---

## 与现有实现的关系

`crates/` 下的 v0.1–v0.5 实现**保留为原型参照**，不再作为主线：
它的架构（AST 直出 IR、codegen 猜类型）被规划明确否定。

可复用的经验：诊断码契约测试、三层验证、风险台账、LLVM 交叉验证。
不可复用：codegen 的 `infer_*` 系列、`Kind` 枚举猜类型、`print` 语句。

新实现从 L1 起重开一套 crate，架构见规划 §8.1：
`lexer → parser → AST → HIR(TyId) → MIR(CFG) → 借用/能力 → 单态化 → LLVM IR`
