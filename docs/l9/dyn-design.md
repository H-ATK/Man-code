# D67：`dyn Trait` / vtable / 对象安全（设计，2026-12-13）

> 前置：D65 静态分派 trait 已落地（trait impl / 固有 impl / 关联函数 / 自动解引用）。
> 目标：让 UI retained 模式、异构列表（`Vec<&dyn Widget>`）、回调集合真正可用。
> D64 的捕获闭包也**押在这里**（`Fn` trait + vtable 一起做）。

## 1. 本轮已落地（D67 S1：语法层）

- **（第 117 轮 S2a）类型层 + 对象安全检查**：
  - `TyData::TraitObject { trait_id }`：布局 = `{ data ptr, vtable ptr }`（16 字节/align 8）、
    `is_copy = true`；`display_type`/MIR 打印显示 `dyn Trait`（trait 名字存在 `TypeTable` 的旁表里）；
    codegen `llvm_ty` = `{ ptr, ptr }`、`is_aggregate = true`；`Ty::ALL` 矩阵测试同步（新增 `TraitObject`）。
  - resolver：`dyn Trait` 现在会**查 trait 是否存在**（不存在 → `E-TYPE-UNKNOWN`）、
    跑**对象安全检查**（所有方法必须带 `&self`/`&mut self`；否则 `E-DYN-NOT-OBJECT-SAFE` 并列出违规方法），
    通过后仍显式 `E-UNSUPPORTED`（S2b 才真正接通 vtable/调用，避免"语义接受 codegen 拒绝"）。
  - trait 签名解析提前到**函数体解析之前**（`lower_type` 的 `Dyn` 分支要查 trait）。
- **（第 118 轮 S2b）`dyn Trait` 端到端可用**：
  - 布局/ABI：`&dyn Trait` / `&mut dyn Trait` = 胖指针 `{ data, vtable }`（16 字节，align 8），
    LLVM 类型 `{ ptr, ptr }`；`field_offset` 支持 `TraitObject` 与 `Ref{TraitObject}` 两字段；
    `param_attrs` 对胖引用不发 `nonnull/dereferenceable`（否则 llvm-as 报错）。
  - 转型：`&x as &dyn Trait` / `&mut x as &mut dyn Trait`（checker 的 `cast_allowed` 要求
    `T` 有对应 `impl Trait for T`，否则 `E-CAST-INVALID`）；MIR 生成 `Rvalue::Aggregate{data, vtable}`，
    vtable 字段是 `ConstValue::Vtable { trait_id, ty }`。
  - vtable：MIR 新增 `Mir.vtables`（每个 `(trait, 具体类型)` 一份，槽位 = trait 方法声明顺序）；
    codegen 发 `@l.vtable.<trait_id>.<self_ty>` 内部常量 `[N x ptr]`，槽位放 D65 生成的 impl 函数符号。
  - 调用：checker 对 `recv: &dyn Trait` 查 trait 方法表，记 `MethodTarget::Dyn { trait_id, slot, ret }`；
    MIR 从胖指针取 `data`（字段 0）+ `vtable`（字段 1），发 `Callee::Dyn { vtable, slot }`；
    codegen 读槽位 + 间接调用（args[0] = data）。`&dyn` 调 `&mut self` 方法报 `E-TYPE-MISMATCH`。
  - 借用：转换处的 `&x` 本身走既有借用登记（`Rvalue::Ref`），没有绕过借用检查。
  - 测试：运行级 2 条（两类型同 trait 经 `&dyn` 分派 9/16；`&mut dyn` 两次 bump 得到 42）、
    负例 2 条（未实现 trait 的 cast、`&dyn` 调 `&mut self`）。

- 类型语法：`dyn Trait`（可组合成 `&dyn Trait` / `&mut dyn Trait`；`*const dyn Trait` 语法也认）。
- AST：`Type::Dyn { trait_name }`；dump/doc 能打印成 `dyn Trait`。
- **语义显式拒绝**：resolver 的 `lower_type` 遇到 `Type::Dyn` 报
  `E-UNSUPPORTED`（"`dyn Trait` 语法已落地，但 trait object（vtable/对象安全）语义按 D67 S2 实现中"），
  不静默当别的类型（硬规则：解析了不生效 = 最严重的坑）。

## 2. v1 范围（先写死，避免返工）

| 做 | 不做（1.0 前） |
|---|---|
| `&dyn Trait` / `&mut dyn Trait`（**借用型 trait object**，16 字节胖指针） | owned `Box<dyn Trait>`（没有 `Box`；`String`/`Vec` 是内建堆容器） |
| 显式转换 `&x as &dyn Trait`（`as` 白名单扩展；S2） | 隐式 unsizing（函数实参自动强转，可后补） |
| trait 方法经 vtable 间接调用（`&self`/`&mut self`） | 泛型方法、`Self` 出现在参数/返回（对象不安全） |
| 每个 (trait, 具体类型) 一对 vtable 常量 | trait object 作为结构体字段（可以，但需要先有 `dyn` 类型布局） |
| 对象安全：`&self`/`&mut self` 方法 + 返回 `()`/具体类型（非 `Self`） | 关联函数、关联类型、supertrait（v1 trait 本来就没有） |

## 3. 表示与 ABI

```text
dyn Trait 值 = { data: *mut (), vtable: *const VTable }     // 16 字节，align 8
VTable      = [ fn(*mut (), params...) -> ret; 方法槽数 ]  // 槽位 = trait 方法声明顺序
```

- `&dyn Trait` 就是上述胖指针的引用；`&mut dyn Trait` 同理（`data` 指针按可变使用）。
- 方法调用：`(x as &dyn Trait).area()` → 读 `x.vtable[slot]` → `call ret (ptr)(x.data, args...)`。
- 具体类型的实现函数本身是 `fn(&T, args...) -> ret`（D65 生成，参数就是指针）→ 与 vtable 槽
  `fn(*mut (), args...)` **ABI 兼容**，vtable 常量里放同一函数地址（可能需 LLVM 侧 `bitcast` 成统一函数指针类型）。
- 符号：`l.vtable.<Trait>.<Type>`，同一对 (trait, type) 只发一份。
- 布局：`TyData::TraitObject { trait_id }` → `{ size: 2*ptr, align: ptr }`；`is_copy = true`（胖指针可复制，
  但**不延长** data 的借用——借用检查仍按 `&x` 的借用处理）。

## 4. 对象安全规则（v1，写进诊断 `E-DYN-NOT-OBJECT-SAFE`）

trait 能被 `dyn` 使用，当且仅当：

1. 所有方法都有接收者（`&self`/`&mut self`；v1 **不接受** `self` 按值——按值接收者要求 Sized）；
2. 方法签名里没有 `Self`（接收者位置除外）；返回类型不能是 `Self`；
3. 没有泛型方法 / 关联函数 / 关联类型（v1 trait 语法本来也没有，留规则文档化）。

不满足时：`dyn Trait` 报 `E-DYN-NOT-OBJECT-SAFE`，help 指出哪个方法违规 + 「改用函数指针或枚举分派」。

## 5. 分阶段计划

- **S1（本轮）**：`dyn Trait` 类型语法 + 显式 `E-UNSUPPORTED`（+ parser/dump/doc 测试）。
- **S2（下一轮，最大一块）**：
  - `TyData::TraitObject { trait_id }` + `layout_of` + `display_type` + `Ty::ALL` 矩阵测试 + codegen 类型映射
    （`{ ptr, ptr }`）；
  - 对象安全检查（`E-DYN-NOT-OBJECT-SAFE`）；
  - `as` 转型：`&x as &dyn Trait` / `&mut x as &mut dyn Trait`；
  - MIR：`Rvalue::DynCoerce { value, vtable }` 或等价；codegen 发 vtable 常量；
  - 调用：`MethodTarget` 增加 `Dyn { trait_id, slot }` 分支 → 读 vtable + 间接调用；
  - 运行级测试：两个类型实现同一 trait，`&dyn` 参数里分别调用得到不同结果；`&mut dyn` 改状态；
    负例：对象不安全 trait、错误 cast。
- **S3**：`dyn Fn` 与捕获闭包（D64）一起做——闭包自动生成 `Fn` trait impl + vtable。

## 6. 风险

- **vtable 槽顺序**：必须和 trait 声明顺序严格一致；加方法只能加在**末尾**（1.0 内不改 trait 布局）。
- **函数指针类型统一**：`fn(&T)` 与 `fn(*mut ())` 在 LLVM 里都是 `ptr`（opaque），但 `call` 的
  参数类型必须一致——codegen 里 vtable 槽统一 `call ret (ptr, ty...)`，实现函数地址 bitcast 成同一类型。
- **借用检查**：`&dyn` 的 data 指针是裸指针，**借用登记必须发生在 `&x as &dyn` 这一步**（登记 `&x`），
  之后按 `&x` 的生命周期释放；否则会绕过借用检查（P0 风险）。
- **`dyn Trait` 类型不可命名冲突**：v1 trait 没有泛型参数，所以 `dyn Trait` 类型由 trait 唯一确定。
- **对象安全与 `Self`**：trait 签名里的 `Self` 本来就没实现（D65 显式拒绝），S2 要先补 `Self` 展开或
  继续禁止——`dyn` 与 `Self` 的交互留 S2 决定。
