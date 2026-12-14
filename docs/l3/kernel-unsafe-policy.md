# 内核 `unsafe` 策略

> 规划 §0.6 第 7 项：「kernel 域 `unsafe` 的放开规则、契约账本、审计工具」。
> 这是规划点名的缺口——`unsafe {}` 语法和 `#[domain(user)]` 都早就有了，
> 但**内核侧一直没有成文的放开规则**。本文补上，并配套 `lanc audit unsafe`。

## 1. 问题是什么

L3 的三件套（借用 / 能力 / 域）保证了：

- 裸指针解引用和 `asm!` 在 `#[domain(user)]` 里**编译期禁止**
- 越界、悬垂在借用检查里**编译期报错**

但内核/驱动必须做这些事：写 MMIO、装 IDT、执行 `lidt`/`iretq`、读 CR3。

矛盾点在于：**如果 `unsafe` 可以随便写，那 L3 的保证就白做了**。
所以放开必须有形状——不是「允许不安全」，而是「不安全必须**留痕**」。

## 2. 规则

### 2.1 唯一硬规则

> **含 `unsafe` 块的函数，必须带 `#[unsafe(reason = "...")]`。**
> 没有理由的 `unsafe`，`lanc audit unsafe` 直接失败。

```man
// ❌ 审计失败
fn poke() {
    unsafe { *p = 1u8 }
}

// ✅ 通过
#[unsafe(reason = "写 MMIO：0xFEE00000 是 APIC 的固定寄存器地址")]
fn poke() {
    unsafe { *p = 1u8 }
}
```

### 2.2 为什么挂在函数上，不是块上

理想形态是块级：`#[unsafe(reason = "...")] unsafe { ... }`。

但 **AST 的 `Stmt` 还没有块级属性**（这是个已知缺口，见台账 I-04）。
与其等这个特性，不如先用函数级——而且「这个函数为什么需要 unsafe」
本来就是函数级问题，块级只是更细。

迁移路径清楚：块级属性落地后，把这条规则收紧到块级即可，
审计工具改一遍遍历就行（它已经能数出每个块的个数）。

### 2.3 `unsafe` 允许出现在哪些域

| 域 | `unsafe` | 由谁保证 |
|---|---|---|
| `#[domain(user)]` | **禁止** | 类型检查（L3，已实现） |
| 默认（kernel/driver） | 允许，**但要理由** | 本策略 + `lanc audit unsafe` |

用户域是硬禁止（编译不过）；内核域不是禁止，而是**必须交代清楚**。

## 3. 契约账本

「账本」的意思是：每一条 `unsafe` 都要能被追问，且答得出来。

| 项 | 要求 |
|---|---|
| 理由文本 | 说明**为什么**需要（不是"这里不安全"这种废话） |
| 范围 | 块内只做该理由覆盖的事，不夹带 |
| 撤销条件 | 如果将来有了安全抽象，这条 `unsafe` 应该能被替换掉 |

反例（这些理由**不合格**）：

```man
#[unsafe(reason = "需要")]            // 等于没写
#[unsafe(reason = "unsafe 操作")]     // 同义反复
#[unsafe(reason = "TODO")]            // 欠账不是理由
```

正例：

```man
#[unsafe(reason = "IDT 门必须写物理地址，硬件只认 8/16 字节布局，没有类型可表达")]
#[unsafe(reason = "用户态指针来自系统调用参数，已在内核侧校验范围后再解引用")]
```

## 4. 审计工具

```powershell
lanc audit unsafe <文件.man>
```

输出（第 157 轮起同时统计 `unsafe fn` 与 **Cap 构造点** `cap_from_mmio`）：

```text
unsafe 审计：a.man
  no_reason                unsafe 块  1  Cap 构造  0   [缺理由]
  with_reason              unsafe 块  1  Cap 构造  0   [OK]
  forge                    unsafe 块  0  Cap 构造  1  unsafe fn [OK]
共 3 个函数含 unsafe / 能力构造，1 个缺 `#[unsafe(reason = "...")]`
error[E-UNSAFE-REASON]: 有 unsafe 块 / unsafe fn / Cap 构造没写理由，审计不通过
```

- 有缺理由 → 退出码 **1**（可进 CI 当门）
- 全都有理由 → 退出码 0
- 没有 `unsafe` / `unsafe fn` / `cap_from_mmio` → 明确打印「没有函数使用 unsafe / 构造能力」
- **审计范围（第 157 轮，GAP-07）**：`unsafe {}` 块、`unsafe fn`（函数体即 unsafe 上下文）、
  `cap_from_mmio(..)` 构造点（`Cap<Mmio<T>>` 的 v1 唯一构造点）——任何一处所在函数都必须带
  `#[unsafe(reason = "...")]`；旧行为只数 `unsafe` 块，会漏掉 `unsafe fn` 里铸能力。

### 4.1 实现要点

- 走**纯 HIR**（`crates/lanc/src/audit.rs`），不碰 MIR/代码生成——审计只关心源码语义
- `unsafe` 块计数**含嵌套**；`unsafe fn` 单独标记；`cap_from_mmio` 在表达式遍历里计数
  （数组/聚合/`match`/`asm` 操作数/闭包 env/`format` 插值都走到底）
- `match` 的 arm 体是**表达式**，必须单独走（否则漏报）——这是实现时踩到的

### 4.2 已知限制

- 只检查**有没有**理由，不检查理由质量。质量靠 code review。
- 块级属性还没有，所以粒度是函数。
- 只统计 `cap_from_mmio` 构造点；`Cap::new`/`Cap::grant` 等计划构造点尚未实现（GAP-07）。
- 不统计 `unsafe fn`（那种是"调用者必须 unsafe"，和块内 `unsafe` 不是一回事），
  将来需要单独的口径。

## 5. 与规划的关系

| 规划条目 | 本文 |
|---|---|
| §0.6 第 7 项「内核 unsafe 策略」 | §2 规则、§3 账本、§4 工具 |
| §4.3 硬规则 6「静默错值是 P0」 | `unsafe` 不写理由 = 审计失败，不静默放行 |
| L3 域检查 | 用户域硬禁（已有），内核域留痕（本文） |
