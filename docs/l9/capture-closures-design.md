# L9c：捕获闭包——盘点与决策（2026-12-13）

> 前置阅读：`docs/l9/fnptr-closures-plan.md`（L9a 函数指针 / L9b 非捕获闭包，均已实现）。
> 本文回答一个问题：**下一步要不要做"能捕获环境的闭包"？** 结论：**暂时不做**，理由见 §2。
> 决策：19 章 **D64**。

## 1. 现状锚点（实现已经到哪）

| 位置 | 现状 |
|---|---|
| `crates/l-frontend/src/parser.rs` `parse_closure` | 闭包字面量 `|x: T| -> R { ... }` 可解析 |
| `crates/l-hir/src/resolve.rs` 闭包分支 | 生成匿名 `HirFn`，表达式是它的 **函数指针**（`HirExprKind::FnRef`） |
| `crates/l-hir/src/resolve.rs` `closure_floor` | body 里引用更外层局部 = 捕获 → 显式报 `E-UNSUPPORTED`（**不静默**） |
| 类型层 | `TyData::Fn { params, ret }`；闭包值 = 函数指针（1 个字） |
| 调用 | `Callee::Indirect`；LLVM 间接调用 |

所以 L9a/L9b 已经满足 **UI immediate-mode** 的回调需求（`Msg` 枚举 + 函数指针）。

## 2. 为什么"捕获闭包"先不做（核心发现）

Man 目前**没有能命名闭包类型的语法**，也没有 `dyn Fn` / trait bound / 用户泛型：

- 闭包类型只能由编译器在局部变量上推断出来；
- 一旦想把闭包**存进结构体字段**、**当参数传给另一个函数**、**当返回值**，就必须写出它的类型；
- 捕获环境后，每个闭包的 env 类型不同 → 类型不可命名 = **只能在同一函数体内用一次**。

也就是说：v1 的捕获闭包只有"局部可用"的价值，**不能解锁 UI 回调/事件接口**。
真正解锁 UI 的是下面三者之一（按代价排序）：

| 路径 | 内容 | 代价 |
|---|---|---|
| A. 继续用函数指针 | `fn(Msg) -> ()` + `Msg` 枚举 / 命令 ID | **0（已经可用）** |
| B. `dyn Trait`（含 `dyn Fn`） | trait 声明/impl/vtable/对象安全 | 大（trait 系统一整套，L9 主体） |
| C. 捕获闭包 + 泛型 `impl Fn` | 泛型约束 + 单态化 + closure trait | 比 B 还大 |

**决策（D64）**：L9c 捕获闭包**推迟**到 trait 系统（B）落地时一起设计
（到那时闭包可以做成"自动实现 `Fn` trait + vtable"），先不做"只能局部用"的半成品。

## 3. 若将来做（设计草案，供后续轮次参考）

### 3.1 语义（v1 捕获 = 复制）

- 捕获发生在**创建闭包时**：把被捕获局的部值按 `let` 的复制语义拷进 env；
  之后原变量再改，闭包看到的是快照（**闭包捕获的是值，不是引用**）。
- 允许捕获的类型 = `let` 允许复制的类型；`Cap<T>` 不可复制 → 捕获报 `E-CAP-COPY`。
- `Format` 没有布局 → 不可捕获（`E-UNSUPPORTED`）。
- 全局/`static mut` 不需要捕获（直接访问），捕获列表只含局部。
- 嵌套闭包：内层捕获外层闭包的捕获变量（外层 shim 的局部）同样按复制。

### 3.2 表示与 ABI

```text
闭包值 = { code: fn(*mut Env, params...) -> ret, env: Env }   // env 内联，无堆分配
Env     = (T0, T1, ...)                                       // 捕获顺序 = 首次引用顺序
```

- 新类型 `TyData::Closure { params: Vec<TyId>, ret: TyId, env: TyId }`；
  布局 `{ ptr, env }`（env 在前还是 code 在前要跟 `layout_of` 一处决定）。
- 调用：读 `code` 字段 + 取 `env` 字段的**地址**，`call ret (ptr %code)(ptr %env, args...)`。
- MIR：`Callee::Indirect { ptr }` 扩展成 `Callee::Closure { code, env_ptr }`；
  闭包体降成独立 MIR 函数（首参 `env: *mut Env`，序言把 env 各字段 load 到映射局部）。
- 不需要堆分配 → `#[no_alloc]` 里也能建闭包（env 在栈上）。

### 3.3 分阶段（每轮保持 gate 绿、不许"语义接受 codegen 拒绝"）

1. **类型层**：`TyData::Closure` + `layout_of` + `display_type` + 矩阵测试 + codegen 类型映射；
   此时还没有任何语法能产生它（死类型，但布局/矩阵先锁死）。
2. **语义+降级一起**：resolver 收集捕获 + checker 填 env/closure 类型 + MIR 生成 shim 函数
   + codegen 调用约定；一轮内打通，避免中间态。
3. **测试**：值捕获快照、struct/array 捕获、嵌套闭包、Cap 捕获负例、`--emit-ir` 快照。

## 4. 风险（留档）

- **env 内联 vs 堆**：内联让闭包大小依赖捕获集合（两个闭包类型可能大小不同，但类型不同所以没关系）；
  堆分配会引入 free/Drop 与 `#[no_alloc]` 冲突。
- **ABI 一致性**：shim 首参固定 `*mut Env`；跨闭包/函数指针赋值必须编译期拒绝（类型不同）。
- **借用**：捕获是复制，不引入新别名；但捕获 `&mut T` 的复制语义仍受既有词法借用规则约束。
- **`dyn Fn` 后再做会返工**：这也是 D64 把捕获闭包和 trait 系统绑在一起的原因。
