# D65：trait/impl v1 —— 语法 + 静态分派（设计，2026-12-13）

> 现状：`trait`/`impl`/`self`/`Self` 关键字早已在词法里（D19），但**没有任何产生式**，
> 用户写 `impl` 只得到 `E-PARSE-ITEM`（help 还是过时的"L1 只实现了切片的语法子集"）。
> 本轮（§1）先把**语法层**落地；语义/代码生成按 §3 分阶段，**每阶段独立验收、不许跳**。

## 1. 已落地（第 110 轮）

- **（第 115 轮 S5）关联函数已支持**：`impl Ty { fn new(...) -> Ty }`（无接收者）可用
  `Ty::new(args)` 调用；`Self` 可用；关联函数之间可互调（`Point::origin` 里调 `Point::new`）。
  HIR 节点是 `Callee::AssocName { ty_name, method }`，checker 查 `Hir.assoc_fns` 表后改写成
  `Callee::Fn` 直接调用（MIR 零新增路径）。**限制**：v1 只支持**结构体**的关联函数；
  枚举类型上的关联函数暂不支持（`Enum::f()` 会被当变体构造报错，S6 再放开）。

- **（第 114 轮 S4）固有 impl 已支持**：`impl Ty { fn m(&self) ... }`（方法体与 trait impl 同一套解析；
  方法符号 `inherent_<Ty>_<method>`）。方法调用**固有 impl 优先**，没有再找 trait impl；
  同名时固有方法胜出。v1 固有方法必须有接收者（关联函数 `Ty::new()` 仍显式 `E-UNSUPPORTED`）。

- **（第 112 轮 S2b）trait impl 语义 + 静态分派已打通**：
  - resolver：`trait` 方法签名落 `HirTrait`；`impl Trait for Ty` 校验 trait 存在/不重复、
    每个方法**注入接收者参数**（`self: Ty` / `&self: &Ty` / `&mut self: &mut Ty`）、
    `Self` 在 impl 内展开成具体类型；漏实现 → `E-TRAIT-METHOD-MISSING`、
    签名不一致 → `E-TYPE-MISMATCH`、trait 外多写方法 → `E-METHOD-NOT-FOUND`。
  - impl 方法符号带类型/ trait 前缀（`impl_<Trait>_<Ty>_<method>`），两个类型实现同名方法不再撞符号。
  - checker：`recv.m(args)` 按**接收者具体类型**找 impl 方法，填 `MethodTarget`
    （`FnId` + 接收者形态 + 接收者参数类型）；找不到 → `E-METHOD-NOT-FOUND`（help 列出可用方法）；
    `&mut self` 要求接收者是可变地点。
  - MIR：降级成 **直接调用** `Callee::Fn(impl_fn)`，第一个实参是接收者
    （`&self`/`&mut self` 生成 `Rvalue::Ref` 临时，**语句结束就 `StorageDead`**）。
  - 借用检查：`Borrow` 增加 `holder`（存放引用的局部）；`StorageDead(holder)` 也释放借用
    ——`c.bump(); c.bump()` 不再被词法借用误判冲突（temp 借用按语句结束）。
  - **（第 113 轮 S3）自动解引用**：`p.x`（`p: &T`/`&mut T`）等价 `(*p).x`（读和写都支持）；
    方法调用接收者也会剥一层引用（`self.area()` 在 `&self` 方法里、`self.bump()` 在
    `&mut self` 方法里都能直接调）；`&T` 调 `&mut self` 方法显式拒绝。所以方法体里可以直接写
    `self.r` / `self.r = ...`，不再需要 `(*self)`。
  - **v1 已知限制**：裸指针（`*T`/`*mut T`）不做隐式解引用；固有 impl（`impl Ty`）、
    trait 签名里的 `Self`、泛型 impl 仍显式拒绝/未支持。

- **（第 111 轮补 S2a）方法调用语法**：`recv.m(args)` 解析成 `Expr::MethodCall`（不带括号的 `recv.m`
  仍是字段），HIR 是 `HirExprKind::MethodCall { recv, method, args, target: None }`
  （`target` 留给 checker 填静态分派目标）；checker/MIR 对语义未接通的调用**显式报**
  `E-UNSUPPORTED`（"静态分派语义按 D65 S2 实现中"），不会静默当字段或普通函数调用。

- AST：`Item::Trait(TraitDecl)`、`Item::Impl(ImplDecl)`、`FnDecl.receiver: Option<Receiver>`、
  `Receiver::{Value, Ref, RefMut}`。
- parser：
  - `trait Name { fn m(&self, x: i64) -> R ... }`（方法签名，**无函数体**）；
  - `impl Trait for Ty { fn m(&self) ... { ... } }` 与 `impl Ty { ... }`（固有 impl）；
  - 参数表认接收者 `self` / `&self` / `&mut self`（只允许第一个位置；重复/无名引用参数报错）。
- `lanc doc` 会列出 trait/impl 及其方法签名；`lanc` dump 能打印。
- **语义层显式拒绝**：resolver 对 `Item::Trait` / `Item::Impl` 报 `E-UNSUPPORTED`
  （"语法已落地，语义按 D65 分阶段实现"）——**解析了不生效 = 最严重的坑**，所以现在宁可报错。
- 顶层 `fn f(&self)` 报 `E-UNSUPPORTED`（接收者只属于 impl 方法）。

## 2. v1 范围（不做的东西先写死，避免返工）

| 做 | 不做 |
|---|---|
| `trait` 只有方法签名 | 默认方法实现、关联类型、关联常量、泛型参数、supertrait |
| `impl Trait for 具体类型`（含固有 `impl Ty`） | blanket impl `impl<T> Trait for T`、泛型 impl、孤儿规则之外的跨 crate impl |
| 静态分派：方法调用编译期解析成**直接调用** | `dyn Trait` / vtable / trait object（D64 已把捕获闭包也押在这里） |
| `Self` 只在 impl 内可用，展开成该 impl 的 self 类型 | `impl Trait` 返回位置隐式类型、`where` 子句 |
| 方法接收者 `self` / `&self` / `&mut self` | 关联函数以类型名点调用（`Ty::new()`）——下一阶段 |

理由：静态分派是规划 KP-17 的 v1 目标（"静态单态化"）；`dyn` 需要 vtable/对象安全一整套，
单独一轮（D67），且 UI immediate-mode 用 `Msg` + 函数指针已经够用（见 D64 盘点）。

## 3. 分阶段计划（S2–S4，每轮 gate 绿）

### S2：HIR 语义 + 静态分派（最大的一轮）

1. HIR 表：`traits: Vec<HirTrait { name, methods: Vec<(name, Receiver, params: Vec<TyId>, ret: TyId)> }>`、
   `impls: Vec<HirImpl { trait_name, self_ty: TyId, methods: Vec<(trait_method_idx, FnId)> }>`。
2. resolver：
   - 先登记 trait 名（重名报 `E-DUPLICATE-ITEM`）、impl 的 self 类型；
   - impl 里的方法当普通 `HirFn` 解析，但**首参注入接收者**：`self` → `Ty`、`&self` → `&Ty`、`&mut self` → `&mut Ty`；
   - 校验：trait 里每个方法在 impl 里**恰好实现一次**、签名（含接收者形态/参数/返回）一致 →
     `E-IMPL-MISSING-METHOD` / `E-METHOD-SIG-MISMATCH`；
   - `Self` 在 impl 内 lower_type 时替换成 self 类型；impl 外出现 `Self` → `E-SELF-OUTSIDE-IMPL`。
3. checker：方法调用 `recv.m(args)` 解析顺序 = 内置（`slice.len`、Vec/String 内建）→
   固有 impl 方法 → trait impl 方法（按 recv 的具体类型找唯一 impl）；找不到 `E-NO-METHOD`，
   多个候选 `E-METHOD-AMBIGUOUS`；实参个数/类型错误复用现有 call 诊断。
4. MIR：方法调用 = **直接调用** `Callee::Fn(impl_fn)`，第一个实参是接收者：
   - `&self` / `&mut self`：对 recv place 取 `&`/`&mut`（借用登记走现有借用检查；`&mut self`
     要求 recv 是可变异地点，否则 `E-BORROW-*`）；
   - `self`：值传递（复制语义，和普通调用一致）。
   codegen **零改动**（复用直接调用）。
5. 测试（运行级）：`trait Area { fn area(&self) i64 }` + `struct Circle`/`struct Rect` 两种 impl，
   同一函数里分别调用 → 结果正确（静态分派：两条直接调用）；
   `&mut self` 方法改字段；负例：漏实现方法、签名不一致、impl 重复、无方法、`Self` 外用。

### S3：打磨

- `lanc hover`/inlay/`lanc audit` 认识方法；`lanc doc` 把 impl 方法挂到 trait 下；
- 错误信息带"候选方法列表"；`#[derive]` 仍不做（OQ-14）。

### S4（D67，单独决策）：`dyn Trait` / vtable / 对象安全
- 前置：`TyData::TraitObject { trait_id }`、vtable 布局、方法槽位、对象安全规则、`dyn` 语法；
- 与 D64 捕获闭包（`Fn` trait + vtable）绑定设计。

## 4. 关键设计决定（写死在 v1）

1. **方法调用点不自动跨 impl 转换**：recv 类型必须**恰好**有该 trait 的 impl（无子类型/无自动解引用）。
2. **`Self` 不是新 `TyData`**：resolver 在 impl 上下文里把 `Type::Named("Self")` 展开成 self 类型
   （避免 `Ty` 变体矩阵翻倍；`dyn` 时再评估）。
3. **方法符号命名**：`<trait>_<method>_<type>` 的 mangle 由 codegen 现有 `l.` 规则统一处理，
   不新开命名空间（MIR 层已有 `FnId`）。
4. **不收 `&self` 的生命周期**：v1 和普通 `&T` 参数同规则（词法借用），不加 `'a`。
5. **不隐式实现**：没有 `#[derive]`、没有 blanket impl；用户必须手写 impl（OQ-14 维持）。

## 5. 风险

- **方法 vs 字段**：`x.f` 现有语义是字段/内建（`xs.len`）；`x.f(args)` 是调用。解析顺序必须
  先判"带括号 + 类型有方法"，不能把 `x.len` 变成方法调用（回归测试锁住）。
- **自动取地址 vs 借用检查**：`&mut self` 方法与已有借用规则交互最容易出 P0（静默错值/未登记借用），
  S2 必须加"借用冲突"负例（同时持有 `&x` 再调 `&mut self` 方法 → 报错）。
- **泛型/单态化**：v1 不做泛型 impl，所以实现是"每个具体类型一份直接调用"，不引入单态化。
- **`impl Trait for Ty` 与 `impl Ty` 同名方法冲突**：v1 规定固有 impl 优先；冲突时报
  `E-METHOD-AMBIGUOUS` 而不是静默挑一个。
