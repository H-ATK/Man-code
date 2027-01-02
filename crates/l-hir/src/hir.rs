//! 带类型的 HIR。
//!
//! 与 AST 的区别（规划 §4.1）：
//!
//! | AST | HIR |
//! |---|---|
//! | 名字是字符串 | 名字解析成 `LocalId` / `FnId` / 库路径 |
//! | 类型是语法（`ast::Type`） | 类型是 `TyId`（唯一布局源） |
//! | 可能有多份同名作用域 | 每个绑定有唯一 id |
//!
//! **这一层还没有类型检查**：`HirExpr.tag` 只在"类型必须现在确定"的地方填
//! （字面量后缀、`as` 目标、函数签名）。表达式类型推断是下一步。

use l_frontend::ast::BinOp;
use l_frontend::Span;
use l_types::TyId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LocalId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FnId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ConstId(pub u32);

#[derive(Default)]
pub struct Hir {
    pub fns: Vec<HirFn>,
    pub consts: Vec<HirConst>,
    pub statics: Vec<HirStatic>,
    /// D65：trait 声明（只有方法签名）
    pub traits: Vec<HirTrait>,
    /// D65：impl 表（trait impl；v1 无固有 impl）
    pub impls: Vec<HirImpl>,
    /// D65 S4：固有 impl（`impl Ty { ... }`）；方法调用优先于 trait impl
    pub inherent_impls: Vec<HirInherentImpl>,
    /// D65 S5：关联函数（`Ty::new(...)`）
    pub assoc_fns: Vec<HirAssocFn>,
    /// D67 S3：闭包匿名函数从 `fns[closure_start..]` 开始（checker 先查顶层函数，
    /// 再应用闭包 env/捕获类型，最后检查闭包函数体）。
    pub closure_start: usize,
}

/// `impl Ty { fn new(...) -> Ty }`：关联函数（D65 S5）
#[derive(Clone, Debug)]
pub struct HirAssocFn {
    pub ty_name: String,
    pub method: String,
    pub fn_id: FnId,
    /// 2027-01-03 GL-11c R12/R13：关联函数是否要求 `unsafe fn`（无接收者的 unsafe 关联函数
    /// 调用点也必须处于 unsafe 上下文）。
    pub is_unsafe: bool,
    pub params: Vec<TyId>,
    pub ret: TyId,
}

/// `impl Ty { ... }`（D65 S4：固有方法）
#[derive(Clone, Debug)]
pub struct HirInherentImpl {
    pub self_ty: TyId,
    pub methods: Vec<HirImplMethod>,
}

/// 方法接收者形态（D65；对应 `self` / `&self` / `&mut self`）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HirReceiver {
    Value,
    Ref,
    RefMut,
}

/// 方法调用的分派目标（checker 填好后 MIR 直接调用）
#[derive(Clone, Debug)]
pub enum MethodTarget {
    /// D65：静态分派——直接调用 impl 方法
    Static {
        fn_id: FnId,
        receiver: HirReceiver,
        /// 第一个参数（接收者）的类型：`self` → `Ty`，`&self` → `&Ty`，`&mut self` → `&mut Ty`
        recv_ty: TyId,
    },
    /// D67：trait object 动态分派——从 vtable 槽 `slot` 间接调用
    Dyn { trait_id: u32, slot: u32, ret: TyId },
}

/// trait 里的一条方法签名
#[derive(Clone, Debug)]
pub struct HirTraitMethod {
    pub name: String,
    /// 2027-01-03 GL-11c R12：trait 方法是否要求 `unsafe fn`。
    pub is_unsafe: bool,
    pub receiver: Option<HirReceiver>,
    /// 不含接收者
    pub params: Vec<TyId>,
    pub ret: TyId,
}

/// `trait Name { fn ... }`（D65）
#[derive(Clone, Debug)]
pub struct HirTrait {
    pub name: String,
    pub methods: Vec<HirTraitMethod>,
}

/// impl 里一个已解析的方法
#[derive(Clone, Debug)]
pub struct HirImplMethod {
    pub name: String,
    pub fn_id: FnId,
    pub receiver: Option<HirReceiver>,
    /// 第一个参数（接收者）的类型
    pub recv_ty: TyId,
    /// 不含接收者（接收者已经在对应 `HirFn.params[0]`）
    pub params: Vec<TyId>,
    pub ret: TyId,
}

/// `impl Trait for Ty { ... }`（D65）
#[derive(Clone, Debug)]
pub struct HirImpl {
    pub trait_name: String,
    pub self_ty: TyId,
    pub methods: Vec<HirImplMethod>,
}

/// `static mut NAME: T = init`
#[derive(Debug)]
pub struct HirStatic {
    pub name: String,
    pub ty: TyId,
    pub init: HirExpr,
    pub mutable: bool,
    /// `#[used]`：即使没人引用也要留在产物里（`@llvm.used`，见测试 I-05）
    pub used: bool,
    /// `#[repr(align(N))]`：显式对齐（字节）。`None` 时用类型的自然对齐。
    ///
    /// 为什么需要它：IDT 是 `[u8; 4096]`，自然对齐只有 1；而规划要求
    /// 「IDT 至少 16 字节对齐」。没有这个属性时对齐纯属运气——
    /// 前面恰好没有更小的全局才对齐。
    pub align: Option<u64>,
    /// `#[link_section("...")]`：LLVM 全局的 section 名
    pub section: Option<String>,
    /// GL-11c R12（2027-01-02）：`#[global_allocator]` 标记（lanc 据其生成 malloc/free 转发 shim）。
    pub is_global_allocator: bool,
    /// 声明位置（`Span`）：`-g` 下全局/静态变量的 `DW_AT_decl_line` 用（GL-11e/ISS-06）。
    pub span: Span,
}

/// `Format` 的一段
#[derive(Debug)]
pub enum HirFormatPart {
    Lit(String),
    /// `@name`：解析成局部
    Named(LocalId),
    /// `@{expr}` / `@{expr:spec}`（2027-01-01 GL-04f：`spec` 为 `Dec`/`HexLower`/`HexUpper`/`Bin`）
    Interp {
        expr: HirExpr,
        spec: l_frontend::ast::FormatSpec,
    },
}

/// D67 S3：闭包捕获项——body 里的捕获局部 ← 闭包值的 env 字段 `index`。
#[derive(Clone, Debug)]
pub struct HirCapture {
    pub local: LocalId,
    /// checker 填：捕获项的静态类型（= env tuple 对应字段类型）
    pub ty: TyId,
}

#[derive(Debug)]
pub struct HirFn {
    pub name: String,
    pub attrs: Vec<String>,
    /// `#[no_mangle]`：LLVM 符号就用函数名，不加 `l.` 前缀（FFI/固件入口）
    pub no_mangle: bool,
    /// `#[no_alloc]`：这个函数（含间接调用）不许用分配器（`alloc`/`free`）
    pub no_alloc: bool,
    /// `#[blocking]`（第 151 轮，23 章 ISR-4）：这个函数可能阻塞/睡眠（等 I/O、等锁、轮询）；
    /// ISR 调用图里不得调到它（`E-ISR-BLOCKING`）。只影响静态检查，不改代码生成。
    pub blocking: bool,
    /// `#[inline]`：给 LLVM `inlinehint`
    pub inline: bool,
    /// `#[cold]`：给 LLVM `cold`
    pub cold: bool,
    /// `#[deprecated]`：调用点发 `W-DEPRECATED`；字符串参数是说明
    pub deprecated: Option<String>,
    /// `#[must_use]`：返回值被 `let _ =` 丢弃时发 `W-MUST-USE`
    pub must_use: bool,
    /// `#[link_section("...")]`：LLVM 函数的 section 名
    pub section: Option<String>,
    /// `#[internal]`：只在本包可见，跨包访问报 `E-ITEM-INTERNAL`
    pub internal: bool,
    /// `#[domain(user)]`：只能用安全子集
    pub is_user_domain: bool,
    /// `#[interrupt(N)]`：异常/中断向量号，编译器据此生成 naked 桩
    pub interrupt: Option<u32>,
    pub is_unsafe: bool,
    /// GL-11a 主线 R11（2026-12-19）：`const fn`（常量求值器可展开调用；运行期仍是普通函数）。
    pub is_const: bool,
    pub abi: Option<String>,
    /// 只声明、没有函数体（`extern "C" fn ...`）
    pub is_decl: bool,
    /// D67 S3：捕获闭包的 env 参数（第一个参数，类型 `*const ()`，checker 填）
    pub env_param: Option<LocalId>,
    /// D67 S3：env tuple 类型（checker 填）
    pub env_ty: Option<TyId>,
    /// D67 S3：捕获项（新局部 ← env 字段；顺序 = 首次引用顺序）
    pub captures: Vec<HirCapture>,
    pub params: Vec<HirParam>,
    pub ret: TyId,
    pub body: HirBlock,
    pub span: Span,
}

#[derive(Debug)]
pub struct HirParam {
    pub name: String,
    pub ty: TyId,
    pub local: LocalId,
}

#[derive(Debug)]
pub struct HirConst {
    pub name: String,
    pub ty: TyId,
    pub value: HirExpr,
    pub internal: bool,
}

#[derive(Debug)]
pub struct HirBlock {
    pub stmts: Vec<HirStmt>,
    pub tail: Option<HirExpr>,
}
impl HirBlock {
    pub fn empty() -> Self {
        Self {
            stmts: Vec::new(),
            tail: None,
        }
    }
}

#[derive(Debug)]
pub enum HirStmt {
    Let {
        local: LocalId,
        name: String,
        mutable: bool,
        ty: Option<TyId>,
        init: Option<HirExpr>,
    },
    /// `place = value`
    Assign {
        place: HirExpr,
        value: HirExpr,
    },
    /// `place += value` 等：place 只求值一次
    AssignOp {
        place: HirExpr,
        op: l_frontend::ast::BinOp,
        value: HirExpr,
    },
    /// 调用语句，值被丢弃
    Semi(HirExpr),
    While {
        cond: HirExpr,
        body: HirBlock,
    },
    /// `for <local> in <start>..<end> { ... }`（D21：v1 只支持整数范围）
    For {
        local: LocalId,
        start: HirExpr,
        end: HirExpr,
        body: HirBlock,
    },
    /// `for <local> in <slice> { ... }`（D63：v1 只支持 `&[T]` 切片遍历）
    ForEach {
        local: LocalId,
        iter: HirExpr,
        body: HirBlock,
    },
    /// `unsafe { ... }`：块内跳过域限制
    Unsafe {
        body: HirBlock,
    },
    /// `unchecked { ... }`：块内整数 +/-/* 假设不溢出
    Unchecked {
        body: HirBlock,
    },
    If {
        cond: HirExpr,
        then: HirBlock,
        otherwise: Option<Box<HirStmt>>,
    },
    /// GL-04f：`let <pat> = <scrutinee> else { <发散块> }`（GAP-19 条件 3）。
    /// 成功：绑定进入**当前**作用域；失败：执行 `else_block`（checker 保证发散）。
    LetElse {
        pat: HirArmPat,
        scrutinee: HirExpr,
        /// GL-04f（2027-01-02）：可选守卫；可读模式绑定，false 时执行 `else_block`。
        guard: Option<HirExpr>,
        else_block: HirBlock,
    },
    Loop {
        body: HirBlock,
    },
    Return(Option<HirExpr>),
    Break,
    Continue,
    /// 已经报过错
    Error,
}

#[derive(Debug)]
pub struct HirExpr {
    pub kind: HirExprKind,
    /// 类型检查填上的结果；解析阶段一律 `None`。
    ///
    /// **每个值都带类型**是规划十不变量第 1 条；
    /// `None` 只出现在"还没检查"或"已经报过错"的时候。
    pub ty: Option<TyId>,
    pub span: Span,
}

impl HirExpr {
    pub fn new(kind: HirExprKind, span: Span) -> Self {
        Self {
            kind,
            ty: None,
            span,
        }
    }
}

#[derive(Debug)]
pub enum HirExprKind {
    /// 整数字面量：值 + 可选后缀（落位留到类型检查）
    Int {
        value: u64,
        suffix: Option<String>,
    },
    /// 浮点字面量：值（按 f64 存）+ 可选后缀 `f32`/`f64`
    Float {
        value: f64,
        suffix: Option<String>,
    },
    Char(char),
    Str(String),
    Bool(bool),
    /// 局部变量 / 参数
    Local(LocalId),
    Const(ConstId),
    /// 库常量（`math::PI`）
    LibConst {
        lib: String,
        name: String,
    },
    Call {
        callee: Callee,
        args: Vec<HirExpr>,
    },
    /// GL-11a 主线 R8（2026-12-19）：布局内建（BI-12/13/14）。
    /// `size_of::<T>()` / `align_of::<T>()` / `offset_of(T, field)`；类型由 resolve 定型，
    /// 值在 checker/lower 走 `crates/l-types` 的 `layout_of`/`field_by_name`（唯一来源）。
    Layout {
        kind: l_frontend::ast::LayoutKind,
        ty: TyId,
        field: Option<String>,
    },
    Unary {
        op: UnOp,
        expr: Box<HirExpr>,
    },
    Binary {
        op: BinOp,
        lhs: Box<HirExpr>,
        rhs: Box<HirExpr>,
    },
    Cast {
        expr: Box<HirExpr>,
        ty: TyId,
    },
    Field {
        base: Box<HirExpr>,
        name: String,
    },
    /// `recv.method(args)`（D65 静态分派）：checker 按接收者类型把 `target` 填成 impl 方法；
    /// MIR 降级成**直接调用**（第一个实参是接收者）。
    MethodCall {
        recv: Box<HirExpr>,
        method: String,
        args: Vec<HirExpr>,
        /// 由 checker 填写；错误路径下保持 `None`（有诊断，不会降到 codegen）。
        target: Option<MethodTarget>,
    },
    Index {
        base: Box<HirExpr>,
        index: Box<HirExpr>,
    },
    /// 第 237 轮：`v[a..b]` —— `Vec<T>` 切片（`&[T]` 视图；`a <= b <= len`，越界 trap）。
    /// 2027-01-01 GL-04f（GAP-33 F8）：开区间 `v[a..]`/`v[..b]`/`v[..]`——缺省 start 已在
    /// resolve 去糖为 `0`；缺省 end 为 None，lower 从基的 len 取（不隐藏调用/分配）。
    Slice {
        base: Box<HirExpr>,
        start: Box<HirExpr>,
        end: Option<Box<HirExpr>>,
    },
    Asm {
        template: String,
        /// 输入操作数；`reg` 为空表示 `in(reg)`（LLVM 自由分配）
        inputs: Vec<(String, HirExpr)>,
        /// 输出操作数（v1 只支持单个）；`reg` 同上
        outputs: Vec<(String, HirExpr)>,
        /// `options(...)`：v1 的 `pure`/`nomem` 会去掉 `sideeffect`
        options: Vec<String>,
    },
    Variant {
        enum_ty: TyId,
        index: u32,
    },
    /// L9a：函数名当值（取函数指针）。类型在 checker 里由函数签名得到。
    FnRef(FnId),
    /// D67 S3：捕获闭包值构造 `{ code, env }`；`env` 是捕获项的当前值（按值复制）。
    Closure {
        fn_id: FnId,
        env: Vec<HirExpr>,
        params: Vec<TyId>,
        ret: TyId,
    },
    /// L8c G3：`expr?`（错误提前返回；v1 只支持 `Result`）
    Try {
        expr: Box<HirExpr>,
    },
    /// L8c G3：prelude 无载荷变体的值形式（`Option::None`）；需要期望类型定实例
    PreludeVariant {
        enum_name: String,
        variant: String,
        enum_ty: TyId,
        index: u32,
    },
    /// 普通字符串字面量 → `str`
    StrLit {
        value: String,
    },
    /// 含 `@` 的字面量 → `Format`（编译期格式描述，没有布局）
    Format {
        parts: Vec<HirFormatPart>,
    },
    /// 取全局地址（`IDT` 这个名字出现在表达式里）→ `*mut T`
    GlobalAddr {
        index: u32,
        ty: TyId,
    },
    /// `[v; N]`：重复
    Repeat {
        value: Box<HirExpr>,
        count: u64,
        ty: TyId,
    },
    /// `&[T; N]` → `&[T]` 的 unsizing 强转（**由 checker 插入**，用户语法写不出）。
    /// `array` 是原来的 `&[T; N]` 表达式；`len` 是 N。
    SliceFromArray {
        array: Box<HirExpr>,
        len: u64,
        /// 目标类型 `&[T]`（checker 填好，lowering 不再 intern 类型）
        ty: TyId,
        /// 长度常量的整数类型（通常 usize）
        len_ty: TyId,
    },
    /// B5-R13：`&Vec<T>` → `&[T]` / `&mut Vec<T>` → `&mut [T]` 的 unsizing 强转（**由 checker 插入**，用户语法写不出）。
    /// `vec` 是原 `&Vec<T>`/`&mut Vec<T>` 表达式；lowering 取 `Vec` 的 `{ptr,len}` 构造 `{ptr,len}` 胖指针
    /// （`VecLen` 取 len + `VecSlice` 基 `Vec` 全区间；start=0，end=len，不发生越界）。
    SliceFromVec {
        vec: Box<HirExpr>,
        /// 目标类型 `&[T]`/`&mut [T]`（checker 填好，lowering 不再 intern 类型）
        ty: TyId,
        /// 长度/下标的整数类型（通常 usize）
        len_ty: TyId,
    },
    /// 第 207 轮：`&String` → `&str` 的 unsizing 强转（**由 checker 插入**，用户语法写不出）。
    /// `string` 是原 `&String`/`&mut String` 表达式（指向 String 的 `{ptr,len,cap}`），
    /// lowering 读 ptr/len 构造 `{ptr,len}`（`&str`）。
    StrFromString {
        string: Box<HirExpr>,
        ty: TyId,
    },
    /// `[a, b, c]`
    ArrayLit {
        elems: Vec<HirExpr>,
        ty: TyId,
    },
    /// B2-R5：元组字面量（类型由 checker 填到 `HirExpr.ty`）。
    Tuple {
        elems: Vec<HirExpr>,
    },
    Match {
        scrutinee: Box<HirExpr>,
        arms: Vec<HirArm>,
    },
    /// GL-04f：块表达式（`{ stmts; tail }`）。v1 只由 `if let` 去糖生成（match 的分支体；
    /// 块尾值规则保证其值为 `()`/`!`，结果被丢弃）；不新增源语法。
    Block(Box<HirBlock>),
    /// GL-04f（2027-01-02）：**内部值块**——在独立作用域里执行 `stmts`（绑定/临时局部），
    /// 再把 `tail` 的值作为整个表达式的值返回。只由 `match` 的元组/元组结构体/结构体/Box
    /// 不可反驳解构模式去糖生成（源语法写不出）；不做块尾值规则检查（`tail` 是值位置）。
    /// `guard_retry = true` 表示这是带守卫的分支回落块：绑定值在守卫失败后会被后续分支重读，
    /// 因此 checker 要求块内绑定都是 Copy/纯数据（不移动）。
    LetBlock {
        stmts: Vec<HirStmt>,
        tail: Box<HirExpr>,
        guard_retry: bool,
    },
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Not,
    Neg,
    Deref,
    Ref,
    RefMut,
}

#[derive(Debug)]
pub enum Callee {
    /// 本文件内 / 已解析的函数
    Fn(FnId),
    /// 库函数：`uart::init`
    Lib {
        lib: String,
        name: String,
    },
    /// L8b 原子内建（`atomic_load_u64` 等；没有方法/泛型，用按类型的内建函数）
    Atomic(AtomicBuiltin),
    /// L8b 分配器内建（`alloc`/`free`；host 侧映射到 CRT 的 malloc/free）
    Alloc(AllocBuiltin),
    /// L8b-6 堆上字符串内建（`string_new`/`string_from`/`string_len`/`string_free`）
    String(StringBuiltin),
    /// GL-04a：显式 `drop(v)`（不是关键字；按类型降级为析构语句）
    Drop,
    /// 第 193 轮：`assert(cond)` 内建（不是关键字）；条件为假走到 panic（`#[panic_handler]`）。
    Assert,
    /// 第 203 轮：`assert_eq(a, b)` 内建（不是关键字）；同类型标量不等走到 panic（`#[panic_handler]`）。
    AssertEq,
    /// 第 233 轮：`assert_ne(a, b)` 内建（不是关键字）；同类型标量相等走到 panic（`#[panic_handler]`）。
    AssertNe,
    /// L8c：堆上动态数组内建（`vec_new`/`vec_len`/`vec_free`）
    Vec(VecBuiltin),
    /// GL-11c 主线 R36：`HashMap<i64, i64>` 第一刀内建（键/值仅 i64；其他键值/迭代/Entry 后续轮）
    HashMap(HashMapBuiltin),
    /// GL-11c 主线 R25：`box_new(x) -> Box<T>`（堆上单值；R26 起 T 可含 String/Vec/Box/含堆聚合）。
    BoxNew,
    /// 2027-01-02 GL-08/GL-11c：`box_try_new(x) -> Option<Box<T>>`（可失败装箱；malloc 失败
    /// 返回 `None` 并析构已移入的值，不 panic；`Box::try_new` 同义）。
    BoxTryNew,
    /// GL-11c 主线 R26：`box_take(b) -> T`（把 Box 里的值移出来并释放 Box 外壳）。
    BoxTake,
    /// GAP-07 主线 R27：`UserPtr<T>`/`UserSlice<T>` 构造与取地址（不可直接解引用/索引）。
    UserPtrFrom,
    UserPtrAddr,
    /// GAP-07 新一批 R13：`user_slice_addr(s)`——`UserSlice<T>` 的基址（`ptr` 字段）→ `usize`；安全、纯地址读。
    UserSliceAddr,
    UserSliceFrom,
    /// GAP-07 主线 R28：显式安全拷贝边界（内核缓冲 ↔ 用户内存；无页表校验，必须 `unsafe`）。
    UserCopyIn,
    UserCopyOut,
    /// GAP-07 主线 R37：同理但返回 `i64` 状态：`-1` = 算术范围非法/空指针（EFAULT 语义，不触碰内存）；
    /// `>= 0` = 实际拷贝元素数（0 = 空拷贝成功，与 EFAULT 可区分）；仍无页表/硬件故障校验。
    UserCopyInChecked,
    UserCopyOutChecked,
    /// GAP-07 新一批 R2：checked 单元素用户内存读（`user_read_checked(s, index, out) -> i64`：
    /// `0` = 成功写入 `out`、`-1` = 算术非法/空指针/索引越界，不触碰内存；仍无页表/硬件故障校验）。
    UserReadChecked,
    /// GAP-07 新一批 R14：字节级严格批量 checked 读（`UserSlice<u8>` + offset/len + `&mut [u8]`；0=成功、-1=非法）。
    UserReadBytesChecked,
    /// GAP-07 新一批 R14：字节级严格批量 checked 写（`UserSlice<u8>` + offset/len + `&[u8]`；0=成功、-1=非法）。
    UserWriteBytesChecked,
    /// GAP-07 新一批 R2：checked 单元素用户内存写（`user_write_checked(s, index, value) -> i64`：
    /// `0` = 成功写入用户内存、`-1` = 算术非法/空指针/索引越界，不触碰内存）。
    UserWriteChecked,
    /// GAP-07 主线 R29：用户地址范围算术校验（非空、不溢出、≤ 用户半区上限；不验证映射/权限）。
    UserPtrInRange,
    UserSliceInRange,
    /// GAP-03 新批 R10：`mem_replace(&mut T, T) -> T`——替换 `*r` 并返回旧值（不析构旧值；`*r` 读/移出原语）。
    MemReplace,
    /// GAP-03 新批 R10：`mem_swap(&mut T, &mut T)`——交换两处 `*a`/`*b` 的值（不析构）。
    MemSwap,
    /// 2027-01-03 GL-11c R13：`zeroed() -> T` 编译期零化内建（unsafe；T 由期望类型推断；
    /// 只允许零位模式合法的类型）。lower 复用 `Rvalue::MakeHidden { payload: None }`。
    Zeroed,
    /// L9a：间接调用（callee 表达式的类型必须是 `fn(...) -> R`）
    Indirect {
        callee: Box<HirExpr>,
    },
    /// D57：内存屏障 `fence(order)`（0=Relaxed 1=Acquire 2=Release 3=AcqRel 4=SeqCst）
    Fence,
    /// 23 章 SYN-2（第 150 轮）：`critical_section_enter()` —— 关本核中断并返回
    /// 不可复制 / 非 Send / 非 Sync 的 `CriticalSection` 令牌；令牌析构时恢复先前 IF。
    CriticalSectionEnter,
    /// 23 章 SYN-3（第 152 轮）：`Shared<T>` —— 只能凭 `CriticalSection` 令牌访问。
    /// `shared_new(v)` 构造；`shared_read(shared, &token)` 读（T: Copy）；`shared_write(shared, &token, v)` 写。
    SharedNew,
    /// GL-04c M1：`spin_new(v) -> SpinLock<T>`（隐藏布局常量构造；T 白名单）
    SpinNew,
    /// GL-04c M1：`once_new() -> Once<T>`（隐藏布局零初始化；T 由期望类型定）
    OnceNew,
    /// GL-04c M1：`spin_lock(&lock) -> SpinGuard<T>`（CAS acquire 取锁；guard drop→release）
    SpinLock,
    /// GL-04c M1：`call_once(&once, init) -> T`（init 须直接函数项；S1）
    CallOnce,
    /// GL-04c M1（B14-R33）：`once_get(&once) -> Option<T>`（非阻塞：state acquire → Some(payload) / None；ISR 允许）
    OnceGet,
    SharedRead,
    SharedWrite,
    /// L5-format D：`format(fmt) -> String`（编译期把 Format 展开成写调用）
    Format,
    /// L5-format D：`print(fmt)`（stdout sink；编译期展开，不建中间 String）
    Print,
    /// L5-format D 阶段 B：`format_into(buf, fmt) -> Result<usize, usize>`
    /// （无堆 sink：写进调用方给的 `&mut [u8]`；`Err(需要字节数)` = 容量不足）
    FormatInto {
        result_ty: TyId,
    },
    /// L5-format D 阶段 C：`kprint(fmt)`（UART sink；x86 freestanding 专用）
    Kprint,
    /// D57：`Volatile<T>`/`Mmio<T>` 的构造与访问（volatile load/store）
    Volatile {
        mmio: bool,
        op: VolatileOp,
    },
    /// D57：`Cap<Mmio<T>>` 的授权访问（能力句柄 + volatile 读写）
    CapMmio {
        op: CapMmioOp,
    },
    /// L8c G3：prelude 泛型变体构造（`Result::Ok`/`Option::Some`）；checker 填实例与下标
    PreludeVariant {
        enum_name: String,
        variant: String,
        enum_ty: TyId,
        index: u32,
    },
    /// 结构体构造：`Point(1, 2)`
    Struct(TyId),
    /// D65 S5：关联函数调用 `Ty::new(args)`——checker 查 `assoc_fns` 后改写成 `Fn`
    AssocName {
        ty_name: String,
        method: String,
    },
    /// 枚举变体构造：`Error::Busy(3)`
    Variant {
        enum_ty: TyId,
        index: u32,
    },
}

/// L8b-3 原子内建操作（v1 只有 64 位无符号版本；32 位版本后续加）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtomicBuiltin {
    /// `atomic_load_u{32,64}(ptr, order) -> uN`
    Load {
        bits: u16,
    },
    /// `atomic_store_u{32,64}(ptr, value, order) -> ()`
    Store {
        bits: u16,
    },
    /// `atomic_fetch_add_u{32,64}(ptr, value, order) -> uN`（返回旧值）
    FetchAdd {
        bits: u16,
    },
    /// `atomic_xchg_u{32,64}(ptr, value, order) -> uN`（返回旧值）
    Xchg {
        bits: u16,
    },
    /// `atomic_cmpxchg_u{32,64}(ptr, expected, new, order) -> uN`（返回旧值；
    /// **旧值 == expected 即成功**——v1 没有元组解构，所以不返回 (old, ok)）。
    Cmpxchg {
        bits: u16,
    },
    /// 2027-01-03 GL-11c R13：`AtomicPtr<T>` 指针原子操作（目标指针位宽；值类型 `*mut T`）：
    /// `atomic_load_ptr(ptr, order) -> *mut T`、`atomic_store_ptr(ptr, value, order)`、
    /// `atomic_xchg_ptr(ptr, value, order) -> *mut T`、
    /// `atomic_cmpxchg_ptr(ptr, expected, new, order) -> *mut T`（返回旧值）。
    /// `T` 由期望类型/指针实参在调用点推断（类型层与同宽 AtomicU* 同一）。
    LoadPtr,
    StorePtr,
    XchgPtr,
    CmpxchgPtr,
}

/// `Cap<Mmio<T>>` 的访问方式（D57；R34/OQ-U-10 增派生/撤销/查询）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapMmioOp {
    /// `cap_from_mmio(addr)`：内核/引导代码把 MMIO 窗口铸成能力（unsafe）
    FromRaw,
    /// `cap_mmio_read(cap, index)`：volatile load（地址 = cap + index*sizeof(T)）
    Read,
    /// `cap_mmio_write(cap, index, value)`：volatile store
    Write,
    /// `cap_derive(&parent, read, write, off, len)`：派生能力（权限/范围 ≤ 父；unsafe；
    /// OQ-U-10 最小但完整 Cap 协议）
    Derive,
    /// `cap_revoke(cap)`：显式撤销（消费句柄；自身+全部派生子树失效；unsafe）
    Revoke,
    /// `cap_valid(&cap)`：查询能力是否仍有效（安全；供优雅处理）
    Valid,
}

/// `Volatile<T>`/`Mmio<T>` 的访问方式（D57）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolatileOp {
    /// `volatile_new(v)` / `mmio_new(v)`：把值包成包装类型（布局不变）
    New,
    /// `volatile_read(p)` / `mmio_read(p)`：volatile load
    Read,
    /// `volatile_write(p, v)` / `mmio_write(p, v)`：volatile store
    Write,
}

/// GL-11c 主线 R36（2026-12-19）：`HashMap<i64, i64>` 第一刀内建。
/// 键/值仅 `i64`（其他键值类型、迭代、Entry API 后续轮）；缺键 `get` = 有定义失败（panic）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HashMapBuiltin {
    /// `hashmap_new() -> HashMap<i64, i64>`（空表；类型由期望类型决定）
    New,
    /// `hashmap_insert(m, key, value)`（覆盖已有键；可能分配/增长；`m` 须 `let mut`）
    Insert,
    /// 2027-01-02 GL-11c/GL-08：`hashmap_try_insert(m, key, value) -> bool`——可失败插入；
    /// 过大/分配失败返回 false 且表不变（不 panic）；成功插入/覆盖返回 true。
    TryInsert,
    /// `hashmap_get(m, key) -> i64`（缺键 panic；`m` 只读）
    Get,
    /// `hashmap_contains(m, key) -> bool`（`m` 只读）
    Contains,
    /// `hashmap_remove(m, key) -> bool`（存在才删；返回是否删除；`m` 须 `let mut`）
    Remove,
    /// `hashmap_len(m) -> usize`（`m` 只读）
    Len,
    /// `hashmap_clear(m)`（清空、保留表缓冲；`m` 须 `let mut`）
    Clear,
    /// R38：`hashmap_with_capacity(n) -> HashMap<i64,i64>`（预分配；n=0 不分配）
    WithCapacity,
    /// 2027-01-01 GL-11c：`hashmap_try_with_capacity(n) -> Option<HashMap<i64,i64>>`——可失败预分配；
    /// `Some(m)` 成功（n==0 不分配）；过大/表容量溢出或 malloc 失败 → `None`（**不 panic**）。
    TryWithCapacity,
    /// R38：`hashmap_capacity(m) -> usize`（当前表槽数；只读）
    Capacity,
    /// R38：`hashmap_reserve(m, additional)`（确保容量够 len+additional；可能增长/分配；`let mut`）
    Reserve,
    /// R38：`hashmap_keys(m) -> Vec<i64>`（键快照；顺序未定义；只读；分配；owned Vec）
    Keys,
    /// R38：`hashmap_values(m) -> Vec<i64>`（值快照；只读；分配；owned Vec）
    Values,
    /// B5-R15（GL-11c）：`hashmap_entries(m) -> Vec<(i64, i64)>`（键值对快照；顺序未定义；只读；分配；owned Vec；
    /// 可配 `for (k, v) in hashmap_entries(m)` 迭代；只含 state==1 的活项，跳过空槽与墓碑）
    Entries,
    /// B2-R2（GL-11c 第三刀）：`hashmap_get_or_insert(m, key, default) -> i64`
    /// （Entry-lite：键存在→返回旧值、不覆盖；缺键→插入 default 并返回 default；`let mut`；可能分配）
    GetOrInsert,
    /// B2-R2：`hashmap_shrink_to_fit(m)`（len==0 释放表并 cap=0；否则缩到满足负载因子的最小 2 的幂；`let mut`；可能分配/释放）
    ShrinkToFit,
    /// B2-R2：`hashmap_try_reserve(m, additional) -> bool`（像 reserve 但不 panic：溢出/过大/分配失败 → false，表不变；成功 true；`let mut`）
    TryReserve,
}

/// 堆上动态数组内建（L8c）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VecBuiltin {
    /// `vec_new() -> Vec<T>`（空 Vec；T 由期望类型决定）
    New,
    /// `vec_len(Vec<T>) -> usize`
    Len,
    /// `vec_free(Vec<T>) -> ()`
    Free,
    /// `vec_push(&mut Vec<T>, T) -> ()`（倍增增长）
    Push,
    /// B5-R16（GL-11c）：`vec_extend(v, xs)`——把 `&[T]` 源切片全部复制追加到 `Vec<T>` 末尾（可配 `&Vec`/数组/切片，
    /// 经 `coerce_ref_to_slice` 强转）；`v` 须可变地点；元素须 Copy/纯数据（逐个 `vec_push` 复制）。
    Extend,
    /// `vec_get(&Vec<T>, usize) -> T`（越界 panic）
    Get,
    /// `vec_pop(v) -> T`（空 Vec panic；长度减一）
    Pop,
    /// `vec_set(v, index, value)`（越界 panic）
    Set,
    /// `vec_clear(v)`（长度归零，保留容量）
    Clear,
    /// `vec_insert(v, index, value)`（第 227 轮；`0 <= index <= len`，越界 panic；可能增长）
    Insert,
    /// `vec_remove(v, index) -> T`（第 227 轮；`index < len`，越界 panic；返回被移除元素）
    Remove,
    /// `vec_capacity(v) -> usize`（第 234 轮；返回当前容量，不改变 Vec）
    Capacity,
    /// `vec_reserve(v, additional)`（第 234 轮；确保 `cap >= len + additional`；可能增长/分配；overflow panic）
    Reserve,
    /// `vec_try_reserve(v, additional) -> bool`（第 245 轮；尝试确保容量；溢出/分配失败返回 false，不 panic）
    TryReserve,
    /// 2027-01-02 GL-11c/GL-08：`vec_try_push(v, x) -> bool`——可失败追加 Copy/纯数据元素；
    /// 溢出/分配失败返回 false 且 Vec 不变（不 panic）。
    TryPush,
    /// `vec_shrink_to_fit(v)`（第 234 轮；`len == 0` 时释放缓冲并 cap=0；否则缩到 `cap == len`；可能分配/释放）
    ShrinkToFit,
    /// `vec_with_capacity(n) -> Vec<T>`（第 236 轮；预分配容量 n；T 由期望类型决定；n==0 不分配）
    WithCapacity,
    /// 2027-01-01 GL-11c：`vec_try_with_capacity(n) -> Option<Vec<T>>`——可失败预分配；
    /// `Option::Some(v)` 成功（n==0 时 `{null,0,0}`，不分配）；`usize::MAX/size` 溢出或 malloc
    /// 失败返回 `Option::None`（**不 panic**，不 abort）。T 由 `Option<Vec<T>>` 上下文决定。
    TryWithCapacity,
    /// 第 258 轮：`vec_reverse(v)`——原地反转元素顺序（任意 T；不分配）
    Reverse,
    /// 第 258 轮：`vec_drain(v, start, end)`——移除 `[start, end)`，owned 元素逐个析构，尾部左移；
    /// `0 <= start <= end <= len`，否则 panic；不分配
    Drain,
    /// 第 258 轮：`vec_truncate(v, new_len)`——`new_len < len` 时析构 `[new_len, len)` 并截断；
    /// `new_len >= len` 为 no-op；不分配
    Truncate,
    /// 第 260 轮：`vec_retain(v, pred)`——`pred: fn(T) -> bool`（fn 指针）；保留 pred 为真的元素、
    /// 保持顺序；仅 Copy 元素；不分配
    Retain,
    /// 第 260 轮：`vec_swap_remove(v, index) -> T`——`index < len`；把最后一个元素移到 index 并返回
    /// 被移除元素；不分配、不析构
    SwapRemove,
    /// 第 261 轮：`vec_sort(v)`——原地升序排序（插入排序，稳定）；元素仅支持整数/`char`/`&str`
    ///（`&str` 按内容字节序）；不分配；非 Copy 或其它类型报 `E-UNSUPPORTED`
    Sort,
    /// 第 263 轮：`vec_contains(v, x) -> bool`——线性查找是否存在等于 x 的元素；只读 Vec；
    /// 元素仅支持整数/`bool`/`char`/`&str`（`&str` 按内容）
    Contains,
    /// 第 263 轮：`vec_position(v, x) -> i64`——线性查找首个等于 x 的元素下标；未找到 -1；只读 Vec；
    /// 元素仅支持整数/`bool`/`char`/`&str`（`&str` 按内容）
    Position,
    /// B5-R18（GL-11c）：`vec_binary_search(v, x) -> i64`——在**升序** Vec 上二分查找（`vec_sort` 排序规则：整数按
    /// 符号性、`char` 按码位、`&str` 按字节序）；返回某匹配下标；未找到 -1；只读、O(log n)、不分配；
    /// 元素仅整数/`bool`/`char`/`&str`；未排序/重复元素的命中位置未定义（未排序可能漏找）。
    BinarySearch,
}

/// 堆上字符串内建（L8b-6）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StringBuiltin {
    /// `string_new() -> String`（空串）
    New,
    /// `string_from(&str) -> String`（拷到堆上）
    From,
    /// 2027-01-02 GL-08/GL-11c：`string_try_from(&str) -> Option<String>`（可失败拷贝；
    /// malloc 失败/长度溢出返回 `None`，不 panic；`String::try_from` 同义）。
    TryFrom,
    /// 2027-01-02 GL-11c/GL-08：`string_from_utf8(bytes: Vec<u8>) -> Option<String>`——
    /// 校验 UTF-8；合法则复制为 String（释放输入 Vec 缓冲），非法/分配失败返回 None。
    FromUtf8,
    /// `string_len(String) -> usize`
    Len,
    /// `string_free(String) -> ()`
    Free,
    /// `string_push_str(s, &str)`：追加（倍增增长），位置语义
    PushStr,
    /// 2027-01-02 GL-11c/GL-08：`string_try_push_str(s, &str) -> bool`——可失败追加字节串；
    /// 溢出/malloc 失败返回 false 且 String 不变（不 panic）。
    TryPushStr,
    /// 2027-01-02 GL-11c/GL-08：`string_try_with_capacity(n) -> Option<String>`——可失败预分配；
    /// `Some` 为空串且容量 n（n==0 不分配）；malloc 失败返回 `None`（不 panic）。
    TryWithCapacity,
    /// 2027-01-02 GL-11c/GL-08：`string_with_capacity(n) -> String`——预分配 n 字节容量；
    /// n==0 不分配；malloc 失败 panic（与 `alloc`/`vec_with_capacity` 一致）。
    WithCapacity,
    /// 第 252 轮：`string_reserve(s, additional)`——保证 `cap >= len + additional`；溢出/OOM panic
    Reserve,
    /// 第 252 轮：`string_try_reserve(s, additional) -> bool`——不 panic；溢出/分配失败 false
    TryReserve,
    /// 第 252 轮：`string_clear(s)`——`len = 0`（保留容量）
    Clear,
    /// 第 252 轮：`string_capacity(s) -> usize`——读当前容量（可读不可变 String）
    Capacity,
    /// 第 253 轮：`string_push_char(s, ch)`——追加一个 UTF-8 编码的 `char`（可能分配）
    PushChar,
    /// 2027-01-02 GL-11c/GL-08：`string_try_push_char(s, ch) -> bool`——可失败追加一个 UTF-8
    /// 字符；溢出/malloc 失败返回 false 且 String 不变（不 panic）。
    TryPushChar,
    /// 第 253 轮：`string_truncate(s, new_len)`——截断到 `new_len`（须 `<= len` 且 UTF-8 字符边界，否则 panic）
    Truncate,
    /// 2027-01-02 GL-11c/GL-08：`string_try_truncate(s, new_len) -> bool`——可失败截断；
    /// 越界或非 UTF-8 字符边界返回 false 且 String 不变；成功改 len 返回 true；不分配。
    TryTruncate,
    /// 第 253 轮：`string_shrink_to_fit(s)`——`cap > len` 时缩到 `len`（`len==0` 释放缓冲；失败 panic）
    ShrinkToFit,
    /// 第 257 轮：`string_pop(s) -> char`——移除并返回最后一个 UTF-8 字符；空串 panic；不分配
    Pop,
    /// 第 257 轮：`string_remove(s, byte_idx) -> char`——移除 `byte_idx` 起一个字符并返回；
    /// `byte_idx < len` 且为 UTF-8 字符起始边界，否则 panic；不分配
    Remove,
    /// 第 257 轮：`string_insert(s, byte_idx, ch)`——在 `byte_idx` 处插入一个字符；
    /// `byte_idx <= len` 且为字符边界，否则 panic；可能分配
    Insert,
    /// `string_eq(a, b) -> bool`：按字节比较
    Eq,
    /// `string_eq_str(a, &str) -> bool`
    EqStr,
    /// `str_eq(a, b) -> bool`（两个 `&str` 按字节比较）
    StrEq,
    /// 第 255 轮：`str_contains(a, b) -> bool`（按字节子串；空 b 恒真）
    StrContains,
    /// 第 255 轮：`str_starts_with(a, b) -> bool`（按字节前缀；空 b 恒真）
    StrStartsWith,
    /// 第 255 轮：`str_ends_with(a, b) -> bool`（按字节后缀；空 b 恒真）
    StrEndsWith,
    /// 第 255 轮：`str_find(a, b) -> i64`（首个匹配的字节下标；未找到 -1；空 b 为 0）
    StrFind,
    /// 第 259 轮：`str_rfind(a, b) -> i64`（最后一个匹配的字节下标；未找到 -1；空 b 为 `a` 的长度）
    StrRfind,
    /// 第 259 轮：`str_trim(s) -> &str`（去掉两端 ASCII 空白 ` ` / `\t` / `\r` / `\n`；返回原串的子视图，不分配）
    StrTrim,
    /// 2027-01-02 GL-11c/GL-08：`str_trim_start(s) -> &str`——去掉开头 ASCII 空白
    ///（空格/TAB/LF/CR）；返回原串子视图，不分配。
    StrTrimStart,
    /// 2027-01-02 GL-11c/GL-08：`str_trim_end(s) -> &str`——去掉结尾 ASCII 空白
    ///（空格/TAB/LF/CR）；返回原串子视图，不分配。
    StrTrimEnd,
    /// 2027-01-02 GL-11c/GL-08：`str_is_char_boundary(s, i) -> bool`——`i <= len` 且 `i==len`
    /// 或第 `i` 字节不是 UTF-8 续字节（`0b10xxxxxx`）；越界为 false；不分配。
    StrIsCharBoundary,
    /// 2027-01-02 GL-11c/GL-08：`str_get(s, start, end) -> Option<&str>`——字节范围
    /// `start <= end <= len` 且两端均为字符边界时返回子视图，否则 `None`；不分配。
    StrGet,
    /// 2027-01-02 GL-11c R12：`str_from_utf8(bytes: &[u8]) -> Option<&str>`——严格
    /// UTF-8 校验（不分配）；失败 None，成功返回输入字节上的借用视图。
    StrFromUtf8,
    /// B5-R19（GL-11c）：`string_replace(s, from, to) -> String`——按字节把 `s` 中**所有** `from` 替换为 `to`
    ///（空 `from` → 原样拷贝 `s`；`from`/`to` 为合法 UTF-8 时结果仍是合法 UTF-8；不修改 `s`；分配新 String；
    /// 三参 `&str`/`&mut str`/`&String`/`&mut String`（后两者隐式转 `&str`））。
    Replace,
    /// B5-R22（GL-11c）：`string_reverse(s) -> String`——按 UTF-8 **码位**反转（多字节字符不拆散；ASCII 快；不修改 s；
    /// 分配新 String（长度=字节数同 `s`）；空串 → `{null,0,0}`；malloc 失败 panic；`&str`/`&mut str`/`&String`/`&mut String`）。
    Reverse,
}

/// 分配器内建（v1：host 侧 = malloc/free；freestanding 明确不支持）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AllocBuiltin {
    /// `alloc(size: usize, align: usize) -> *mut u8`
    Alloc,
    /// 2027-01-02 GL-08/GL-11c：`alloc_zeroed(size: usize, align: usize) -> *mut u8`——
    /// 零初始化分配（成功全零；OOM 同 alloc panic）。
    AllocZeroed,
    /// `free(ptr: *mut u8) -> ()`
    Free,
}

/// 原子操作种类（不带位宽：位宽在 `AtomicBuiltin` 里）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtomicOp {
    Load,
    Store,
    FetchAdd,
    Xchg,
    Cmpxchg,
}

impl AtomicBuiltin {
    pub fn op(self) -> AtomicOp {
        match self {
            AtomicBuiltin::Load { .. } => AtomicOp::Load,
            AtomicBuiltin::Store { .. } => AtomicOp::Store,
            AtomicBuiltin::FetchAdd { .. } => AtomicOp::FetchAdd,
            AtomicBuiltin::Xchg { .. } => AtomicOp::Xchg,
            AtomicBuiltin::Cmpxchg { .. } => AtomicOp::Cmpxchg,
            AtomicBuiltin::LoadPtr => AtomicOp::Load,
            AtomicBuiltin::StorePtr => AtomicOp::Store,
            AtomicBuiltin::XchgPtr => AtomicOp::Xchg,
            AtomicBuiltin::CmpxchgPtr => AtomicOp::Cmpxchg,
        }
    }

    pub fn bits(self) -> u16 {
        match self {
            AtomicBuiltin::Load { bits }
            | AtomicBuiltin::Store { bits }
            | AtomicBuiltin::FetchAdd { bits }
            | AtomicBuiltin::Xchg { bits }
            | AtomicBuiltin::Cmpxchg { bits } => bits,
            // 指针原子：目标指针位宽（0 sentinel，同 AtomicUsize）。
            AtomicBuiltin::LoadPtr
            | AtomicBuiltin::StorePtr
            | AtomicBuiltin::XchgPtr
            | AtomicBuiltin::CmpxchgPtr => 0,
        }
    }

    /// 是否为 `AtomicPtr<T>` 指针原子操作（值类型为 `*mut T`，非整数）。
    pub fn is_ptr(self) -> bool {
        matches!(
            self,
            AtomicBuiltin::LoadPtr
                | AtomicBuiltin::StorePtr
                | AtomicBuiltin::XchgPtr
                | AtomicBuiltin::CmpxchgPtr
        )
    }
}

#[derive(Debug)]
pub struct HirArm {
    pub pat: HirArmPat,
    /// GL-04f（2027-01-02）：`match` 分支守卫；`if let` 去糖产生的分支为 `None`。
    pub guard: Option<HirExpr>,
    pub body: HirExpr,
    pub span: Span,
}

#[derive(Debug)]
pub enum HirArmPat {
    /// `_`
    Wild,
    /// 第 256 轮：字面量模式（整数/bool/char）；`check` 校验类型后把 `value` 写成
    /// 与 scrutinee 同宽的位模式（负数按补码），`ty` 写回 scrutinee 类型。
    Lit {
        kind: HirArmLit,
        ty: TyId,
        value: u64,
    },
    /// L8c G3：prelude 变体模式（`Result::Ok(v)`）；checker 按 scrutinee 实例解析
    PreludeVariant {
        enum_name: String,
        variant: String,
        bindings: Vec<Option<LocalId>>,
        enum_ty: TyId,
        index: u32,
    },
    Variant {
        enum_ty: TyId,
        index: u32,
        /// 每个 payload 字段一个绑定；`None` 表示 `_`
        bindings: Vec<Option<LocalId>>,
    },
}

/// 第 256 轮：字面量模式的原始种类（解析后、类型检查前）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HirArmLit {
    Int {
        value: u64,
        suffix: Option<String>,
        negative: bool,
    },
    Bool(bool),
    Char(char),
}

/// 库索引：哪些库里有哪些公开项。
///
/// v0 用内存实现；L2 后期换成读根目录 `.mans` 的签名元数据。
pub trait LibraryIndex {
    /// 库是否存在且有这个函数
    fn has_fn(&self, lib: &str, name: &str) -> bool;
    /// 库是否存在且有这个常量
    fn has_const(&self, lib: &str, name: &str) -> bool;
    /// 已知的全部库名（报错时列出来）
    fn libs(&self) -> Vec<String>;
}

/// 空的库索引：任何库调用都报"库不存在"。
pub struct NoLibraries;

impl LibraryIndex for NoLibraries {
    fn has_fn(&self, _lib: &str, _name: &str) -> bool {
        false
    }
    fn has_const(&self, _lib: &str, _name: &str) -> bool {
        false
    }
    fn libs(&self) -> Vec<String> {
        Vec::new()
    }
}

/// 测试用：`("uart", ["init", "put"])`。
pub struct FakeLibraries {
    entries: Vec<(String, Vec<String>)>,
}

impl FakeLibraries {
    pub fn new(entries: &[(&str, &[&str])]) -> Self {
        Self {
            entries: entries
                .iter()
                .map(|(lib, items)| {
                    (
                        lib.to_string(),
                        items.iter().map(|s| s.to_string()).collect(),
                    )
                })
                .collect(),
        }
    }
}

impl LibraryIndex for FakeLibraries {
    fn has_fn(&self, lib: &str, name: &str) -> bool {
        self.entries
            .iter()
            .any(|(l, items)| l == lib && items.iter().any(|i| i == name))
    }
    fn has_const(&self, lib: &str, name: &str) -> bool {
        self.has_fn(lib, name)
    }
    fn libs(&self) -> Vec<String> {
        self.entries.iter().map(|(l, _)| l.clone()).collect()
    }
}
