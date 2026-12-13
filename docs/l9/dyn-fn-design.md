# D67 S3：`dyn Fn` 与捕获闭包（设计，2026-12-13）

> 前置：D67 S1/S2a/S2b 已让 `&dyn Trait` + vtable 动态分派端到端可用；
> D64 把"捕获闭包"推迟到 trait 系统落地——现在落地了，`dyn Fn` 是它的入口。
> 目标：retained UI 的**带状态回调**（`Vec<&dyn Fn(Msg) -> ()>`、事件订阅、插件钩子）不再只能靠
> `Msg` 枚举 + 函数指针手写分派。

## 1. 本轮已落地（S3a：语法层）

- 类型语法：`dyn Fn(A, B) -> R`（可组合成 `&dyn Fn(A) -> R` / `&mut dyn Fn(...)`；`-> ()` 可省略）。
- AST：`Type::DynFn { params, ret }`；dump / `lanc doc` 能打印成 `dyn Fn(i64) -> i64`。
- 语义**显式拒绝**：resolver 的 `lower_type` 遇到 `Type::DynFn` 报 `E-UNSUPPORTED`
  （"语法已落地，可调用 trait object（闭包/thunk 的 vtable）语义按 D67 S3 实现中"），不静默当普通类型。

## 2. 设计：把 `Fn` 当**内建 trait**

- **（第 123 轮 S3c-1）`&dyn Fn` 端到端可用**：
  - vtable **按签名**一份（`@l.vtable.fn.<dyn_ty>`），槽 0 = 合成的**通用 thunk**
    （MIR 里生成为普通 `MirFn`：`thunk(closure_ptr, args...)` → `code = closure[0]`、
    `envp = closure + sizeof(ptr)` → `call code(envp, args...)`；装进 `Mir.dyn_fn_vtables`）。
  - 转型：`&closure as &dyn Fn(A) -> R` —— checker 校验签名一致、env 对齐 ≤ 指针宽度；
    MIR 发 `Aggregate { 闭包值地址, ConstValue::FnVtable { dyn_ty } }`。
  - 调用：callee 类型是 `&dyn Fn(...)` 时，MIR 取胖指针 data/vtable 字段，发
    `Callee::Dyn { slot: 0 }`；codegen 读槽 + `call %thunk(data, args...)`。
  - 负例：`&fn_ptr as &dyn Fn` 显式 `E-UNSUPPORTED`（fn 没有 env）；签名不一致 `E-TYPE-MISMATCH`。
  - 测试：运行级（两个捕获闭包经同一 `&dyn Fn` 参数分派得到 15/110）+ 签名接受 +
    两个负例；原 staged 拒绝测试删除。

- **（第 122 轮 S3c-0）`dyn Fn(A) -> R` 类型层已落地**：`TyData::DynFnObject { params, ret }`，
  胖指针 `{ data, vtable }`（16 字节/8 对齐、可复制；`&dyn Fn` 同样是 16 字节）；
  `display_type`/MIR 打印显示 `dyn Fn(i64) -> i64`；codegen `{ ptr, ptr }`、按聚合传、
  参数属性只发 `noundef`；`Ty::ALL` 矩阵加 `DynFnObject`，layout 测试锁定胖指针尺寸。
  解析 `dyn Fn(...)` 现在返回该类型，但语义仍显式 `E-UNSUPPORTED`（S3c-1 接通 thunk/vtable）。
- **S3c-1 thunk 设计（下轮）**：vtable **按签名**（不是按闭包 body）生成，槽函数是通用 thunk：
  ```text
  thunk(closure_ptr: *mut (), args...) -> R:
      code = load ptr, closure_ptr + 0            // 闭包值第一字段 = code
      envp = closure_ptr + sizeof(ptr)            // 闭包值第二字段 = env（要求 env_align <= ptr）
      call R (code)(envp, args...)
  ```
  `&closure as &dyn Fn(...)` 的 data = 闭包值地址、vtable = `@l.vtable.fn.<signature>`；
  调用 `f(x)` = 读 vtable 槽 + `call %thunk(data, x)`。**限制**：闭包的 env 对齐必须 ≤ 指针宽度
  （普通整数/浮点/指针/tuple 都满足；`repr(align(16))` 类型捕获时显式 `E-UNSUPPORTED`）；
  `&fn_ptr as &dyn Fn` 仍不支持（fn 没有 env，需要另一套 thunk）。

- **（第 120 轮 S3b-0）闭包类型层已落地**：`TyData::Closure { params, ret, env }`；
  布局 = `{ code: ptr, env: Env }`（env 内联在 code 之后、按 env 对齐补齐；`field_offset` 给
  code=0 / env=round_up(ptr, env_align)）；可复制 ⇔ env（捕获项）全部可复制；
  codegen `llvm_ty` = `{ ptr, <env> }`、按聚合传；`Ty::ALL` 矩阵测试加 `Closure` 变体
  （测试：env 是 2×i8 时大小 16 / 对齐 8 / 字段偏移 0 与 8）。**还没有任何语法产生它**——
  捕获收集/闭包值构造/直接调用是 S3b-1。

`Fn(A) -> R` 等价于一条内建 trait：

```text
trait Fn(A) -> R {                    // 编译器内建，用户不用写
    fn call(&self, args...) -> R
}
```

于是可以直接复用 D67 的 trait object 机制：

```text
dyn Fn(A) -> R 值 = { data: *mut (), vtable: *const [call 槽] }   // 与 `dyn Trait` 同构，16 字节
vtable[0] = fn(*mut (), A, ...) -> R                             // 只一个槽
```

- `data` 指向**可调用对象**（闭包值），槽函数（thunk）拿到 data 后自己取 code/env。
- 对象安全天然满足（唯一方法 `call(&self, ...)`，签名不含 `Self`）——`dyn Fn` 不需要额外规则。

## 3. 闭包值的表示（S3b）

- **（第 121 轮 S3b-1）捕获闭包已能跑**：`|x: i64| -> i64 { x + n }` 捕获外层局部，
  值 = `{ code, env }`（env = 捕获项 tuple，**按创建时快照复制**）；直接调用 `f(1)` 走
  `Callee::Closure`（env 指针 + 参数）。
- HIR：闭包 fn 第一个参数是隐藏 env 指针（checker 填类型 `*const ()`）；body 里的捕获变量
  变成新局部，MIR 在闭包 fn 序言里从 env 字段 load 进来（`Deref` + `Field`）。
- 捕获收集：resolver 在发现 `depth < closure_floor` 的引用时收集捕获（首次引用顺序）；
  **多层闭包逐层穿透**（内层捕获外层已捕获的 shadow 局部，外层再捕获更外层）。
- 检查：闭包表达式处 checker 推断 env 表达式类型 → 组 env tuple → `TyData::Closure`；
  env 项必须可复制（`Cap<T>` → `E-CAP-COPY`）；非捕获闭包仍是普通 `fn` 指针（行为不变）。
- 测试：+2 运行级（快照语义：改原变量后闭包看旧值；嵌套闭包穿透捕获），原"捕获闭包拒绝"负例删除。

新类型：`TyData::Closure { params: Vec<TyId>, ret: TyId, env: TyId }`。

```text
闭包值 = { code: ptr, env: Env }        // Env = 捕获项按"首次引用顺序"组成的 tuple
```

- **捕获语义 = 创建时复制**（与 D64 一致）：闭包里看到的是快照，不是引用；
  `Cap<T>` 不可复制 → 捕获报 `E-CAP-COPY`；`Format` 无布局 → `E-UNSUPPORTED`。
- 闭包体降级成独立 MIR 函数：首参数是 `env: *mut Env`（或按值的 Env），
  序言把 env 各字段 load 到映射局部，body 里对捕获变量的引用替换成这些局部。
- 直接调用闭包值：`Callee::Closure { code, env_ptr }` → `call ret %code(ptr %env_ptr, args...)`；
  和 `Callee::Indirect` 的区别只是多传 env。
- **不需要堆分配**：env 内联在闭包值里，栈上就能建 → `#[no_alloc]` 内可用。
- 布局：`{ ptr, env }`（env 是 tuple，按 `layout_of` 规则），env 大小随捕获项变化——
  闭包类型**不可命名**，但值可以局部使用/传给 `&dyn Fn`。

## 4. `&closure as &dyn Fn(A) -> R`（S3c）

- 源类型是 `Ref(Closure{...})`，目标 `Ref(TraitObject{Fn})`：特殊规则（不走 impl 表）：
  该闭包类型自动"实现" `Fn`；对象安全恒成立。
- vtable：每个闭包 **body** 一份 thunk + vtable（thunk 静态知道 Env 布局）：
  `thunk(data, args...) = { c = *(Closure*)data; call ret (c.code)(&c.env /* 或 c.env 地址 */, args...) }`。
- data 传的是**闭包值本身的地址**（`&closure`），thunk 先取 code/env，再转发。
- 非捕获闭包（现在就是函数指针）与普通 `fn` 值：v1 先**不支持** `&fn_ptr as &dyn Fn`
  （需要一层把 fn ptr 装进 env 的 thunk），留 S3d 或按需补；文档写清楚。
- `vtable` 的槽类型与 D67 相同 `fn(*mut (), A, ...) -> R`，LLVM 侧都是 `ptr`，
  `call ret (ptr %slot)(ptr %data, args...)`。

## 5. 分阶段

- **S3a（本轮）**：`dyn Fn(...)` 类型语法 + 显式 `E-UNSUPPORTED`（+ parser/dump/doc 测试）。
- **S3b-0（第 120 轮）**：`TyData::Closure` 类型层：布局矩阵（`{code, env}`）、`field_offset`、
  可复制规则、codegen 类型映射、`Ty::ALL` 矩阵（已做，无语法产生）。
- **S3b-1（下一轮）**：捕获收集（resolver 的 `closure_floor` 拒绝点改成收集；单层捕获，
  嵌套捕获先显式拒绝）+ 闭包值构造（env tuple 快照）+ 闭包函数 env 参数/prologue +
  `Callee::Closure` 直接调用 + 运行级测试（快照语义、`Cap` 捕获负例）。
- **S3c**：`&closure as &dyn Fn` + 每 body 的 thunk/vtable + 运行级测试
  （`&dyn Fn` 参数里调用捕获闭包；两个闭包捕获不同值得到不同结果）。
- **S3d（按需）**：`&fn_ptr as &dyn Fn`、`dyn Fn` 放进 `Vec`（已可用 D67 的 `&dyn` 容器）、
  `FnMut`/`FnOnce`（v1 只做 `Fn`，即 `&self`；UI 回调够用）。

## 6. 风险

- **闭包类型不可命名**：值可以局部用/转 `&dyn Fn`，但不能写进 struct 字段（除非字段类型写 `&dyn Fn`）。
  这是 D64 的核心结论，S3 不改变它——只是把"逃逸"的路径打开为 `&dyn Fn`。
- **env 布局一致性**：构造端（resolver 收集的捕获列表）和 thunk 端（取 env 字段）必须是**同一份顺序**；
  用同一个 `Closure` 类型的 env tuple 做唯一来源，不许两边各算一次。
- **借用**：`&closure as &dyn Fn` 借用闭包值本身（借用检查走既有 `&x` 登记）；
  env 是复制进闭包值的，闭包生命周期内不依赖原变量。
- **捕获 `&T`**：捕获的是引用值（复制的是指针）→ 生命周期可能不够；v1 先拒绝捕获引用
  （或要求 `&'static` 概念，但 Man 没有生命周期语法）——S3b 实现时明确规则并写诊断。
- **`#[no_alloc]`**：闭包构造/调用都不分配，保持。
- **vtable 去重**：per closure body 一份；同一 body 多个闭包实例共享 vtable（env 不同，code 相同）。
