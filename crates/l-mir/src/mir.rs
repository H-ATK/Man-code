//! 类型化 MIR（规划 §4）。
//!
//! 形状见 `docs/l2/mir-design.md`。三条硬要求：
//!
//! 1. **每个 place 带 `TyId`**，且 `Field` 带 `offset`、`Index` 带 `stride`
//!    ——都来自 `layout_of`，codegen 不重算。
//! 2. **每个基本块必有终结符**，没有 fallthrough。
//! 3. **失败语义显式**：除零/移位越界插 `Assert`。

use l_frontend::Span;
use l_hir::{FnId, LocalId};
use l_types::TyId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(pub u32);

#[derive(Debug, Default)]
pub struct Mir {
    pub fns: Vec<MirFn>,
    /// 全局数据（`static mut`）
    pub globals: Vec<MirGlobal>,
    /// 字符串字面量的字节表（按首次出现顺序；`Rvalue::StrLit.index` 索引进它）
    pub strings: Vec<String>,
    /// D67：vtable 常量（每个 (trait, 具体类型) 对一份；槽位按 trait 方法声明顺序）
    pub vtables: Vec<MirVtable>,
    /// D67 S3c：`dyn Fn` 的 vtable（按签名一份；槽 0 = 合成 thunk）
    pub dyn_fn_vtables: Vec<MirDynFnVtable>,
}

/// D67 S3c：`dyn Fn` 签名 → 通用 thunk 的映射（codegen 发 `@l.vtable.fn.<ty>`）。
#[derive(Debug, Clone)]
pub struct MirDynFnVtable {
    pub ty: TyId,
    pub thunk: FnId,
}

/// D67：一个 vtable 常量：`[槽位 fn, ...]`，槽位顺序 = trait 方法声明顺序。
#[derive(Debug, Clone)]
pub struct MirVtable {
    pub trait_id: u32,
    /// 具体类型（实现该 trait 的 `self` 类型）
    pub self_ty: TyId,
    /// 槽位 → 实现函数（D65 生成的 `fn(&T, ...)`；ABI 与 `fn(ptr, ...)` 兼容）
    pub slots: Vec<FnId>,
}

/// 全局的初始化器（GL-11a 起支持聚合）。
///
/// `Aggregate` 的字段/元素按**声明顺序**排列；具体类型由 `MirGlobal::ty` 给出，
/// 由 codegen 按类型树展开（数组 → 元素列表，结构体 → 字段列表）。
#[derive(Debug, Clone)]
pub enum GlobalInit {
    /// `[0u8; 2048]`、`0` → `zeroinitializer`（任意类型）
    Zero,
    Int(u64),
    Bool(bool),
    Char(char),
    Float(f64),
    /// 数组元素（按顺序）或结构体字段（按声明顺序）
    Aggregate(Vec<GlobalInit>),
    /// B2-R22（GL-11a/GAP-28）：字符串常量/静态初值（`const S: &str = "…"`、`static S: &str`、
    /// 含 `&str` 的聚合/表）。`String` 是 UTF-8 字节；lower 会把其字节登记进 `Mir.strings`，
    /// codegen 的全局初值发成 `{ ptr @.str.<index>, i64 <len> }`（`&str` 胖指针）。
    /// 枚举载荷里的 `&str` 暂不支持（lower 显式拒绝，避免字节数组初值丢指针）。
    Str(String),
    /// B2-R25（GL-11a/GAP-28）：非零指针静态初值——指向另一个不可变 static 的地址：
    /// `static mut P: *const T = N`（整取）/ `= &(*B)[i]` / `= &(*X).a`（局部字节偏移）。
    /// `name` = 目标 static 符号名；`offset` = 相对其起始的字节偏移（0 → `ptr @N`；
    /// >0 → `ptr getelementptr inbounds (i8, ptr @N, i64 <offset>)`）。
    PtrToGlobal {
        name: String,
        offset: u64,
    },
    /// B2-R26（GL-11a/GAP-28）：函数指针静态初值——`static P: fn(..) -> R = f` 及聚合内
    /// （`[fn() -> i64; 2] = [f, g]`、结构体字段、重复、嵌套）。`fn_id` 索引 `Mir.fns`；
    /// codegen 用 `fn_symbol(&fns[fn_id])` 发 `ptr @l.<name>`（与普通调用同一符号/修饰）。
    FnPtr {
        fn_id: u32,
    },
}

#[derive(Debug, Clone)]
pub struct MirGlobal {
    pub name: String,
    pub ty: TyId,
    pub init: GlobalInit,
    pub mutable: bool,
    /// `#[used]`：发 `@llvm.used`，防止被 DCE（见测试 I-05）
    pub used: bool,
    /// `#[repr(align(N))]`：显式对齐（字节）；`None` = 用类型的自然对齐
    pub align: Option<u64>,
    /// `#[link_section("...")]`：LLVM 全局的 section 名
    pub section: Option<String>,
    /// 声明位置：`-g` 下 `DW_AT_decl_line`/`file` 用（GL-11e/ISS-06；与 `MirFn.span` 同源）。
    pub span: Span,
}

/// 内联汇编的寄存器类
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AsmReg {
    /// `in(reg)`：LLVM 自由分配（约束 `r`）
    Any,
    /// `in("dx")`：指定寄存器（约束 `{dx}`）
    Fixed(String),
}

/// 23 章 SYN-2 / ISR-8（第 151 轮）：`critical_section_enter()` 的机器码模板。
///
/// lowering 发 `Statement::Asm`（保存 RFLAGS 到 `$0`，然后 `cli`）；verify 靠这个**精确模板**
/// 识别"ISR 里创建了 CriticalSection 令牌"（`E-ISR-CS`）。用户手写等价序列同样会被视为
/// 进入临界区——这正是 ISR-8 要拒绝的；改模板必须同时改 `verify.rs` 的检查。
pub const CRITICAL_SECTION_ENTER_ASM: &str = "pushfq\npopq $0\ncli";

#[derive(Debug)]
pub struct MirFn {
    pub name: String,
    /// `#[panic_handler]`：它的 LLVM 符号固定是 `l.panic`
    pub is_panic_handler: bool,
    /// `#[entry]`：裸机入口，需要先建立栈
    pub is_entry: bool,
    /// `#[naked]`：不生成序言/尾声，body 只有 asm
    pub is_naked: bool,
    /// `#[no_mangle]`：符号名不加 `l.` 前缀
    pub no_mangle: bool,
    /// `#[no_alloc]`：这个函数（含间接调用）不许用分配器
    pub no_alloc: bool,
    /// 23 章 ISR-4（第 151 轮）：`#[blocking]` —— 可能阻塞/睡眠；ISR 调用图不得调到它
    pub blocking: bool,
    /// `#[unsafe(reason = "...")]`：函数级 unsafe 理由（`lanc audit unsafe` 用）。
    /// 23 章 ISR-7：直接访问非原子 `static mut` 的函数若带它，视为显式豁免（理由可审计）。
    pub unsafe_reason: bool,
    /// `#[inline]` / `#[cold]`：LLVM 函数属性
    pub inline: bool,
    pub cold: bool,
    /// `#[link_section("...")]`：LLVM 函数的 section 名
    pub section: Option<String>,
    /// `extern "C"`：符号不 mangle（C ABI 定义）
    pub is_extern_c: bool,
    /// 只声明、没有函数体（`extern "C" fn ...`）
    pub is_decl: bool,
    /// `#[interrupt(N)]`：向量号；codegen 生成 `<name>_isr` 裸桩
    pub is_interrupt: Option<u32>,
    pub params: Vec<LocalId>,
    pub ret: TyId,
    pub locals: Vec<Local>,
    pub blocks: Vec<BasicBlock>,
    pub span: Span,
    /// 语句级源码位置：`stmt_spans[block][stmt]`，与 `blocks[block].stmts` 一一对应。
    ///
    /// 调试行表（`-g` / `lanc dap`）靠它把 IR 指令挂到**具体语句**所在行；
    /// 空表示这份 MIR 是手写的（测试）或者由旧路径产生——codegen 会退回函数入口行。
    ///
    /// 不变量：非空时每一块的 `stmt_spans[bi].len() == blocks[bi].stmts.len()`。
    pub stmt_spans: Vec<Vec<Span>>,
}

impl MirFn {
    /// 取第 `block` 块第 `stmt` 条语句的源码位置。
    pub fn span_at(&self, block: usize, stmt: usize) -> Option<Span> {
        self.stmt_spans.get(block)?.get(stmt).copied()
    }
}

#[derive(Debug)]
pub struct Local {
    pub ty: TyId,
    pub name: String,
    pub mutable: bool,
}

#[derive(Debug)]
pub struct BasicBlock {
    pub stmts: Vec<Statement>,
    pub terminator: Terminator,
}

// ----------------------------------------------------------------------
// Place
// ----------------------------------------------------------------------

/// 一个"可以写的位置"。
///
/// `local` 是根，`projections` 是逐层的偏移——**每层都带类型**。
#[derive(Clone, Debug)]
pub struct Place {
    pub local: LocalId,
    pub projections: Vec<Projection>,
}

impl Place {
    pub fn local(local: LocalId) -> Self {
        Self {
            local,
            projections: Vec::new(),
        }
    }

    /// 最内层的类型（没有投影时由调用方提供 local 的类型）。
    pub fn last_ty(&self) -> Option<TyId> {
        match self.projections.last() {
            Some(Projection::Field { ty, .. })
            | Some(Projection::Index { elem: ty, .. })
            | Some(Projection::Deref { ty }) => Some(*ty),
            None => None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Projection {
    /// `p.field`：偏移由 `layout_of` 算好
    Field { name: String, ty: TyId, offset: u64 },
    /// `p[i]`：元素类型 + 步长
    Index {
        elem: TyId,
        stride: u64,
        index: LocalId,
        /// GAP-03 新批 R12：下标是编译期常量时的值（`arr[0]`）；动态下标为 `None`。
        /// 仅用于降级期初始化/移动跟踪（`#i` 路径段）；codegen/verify 仍用 `index` 局部。
        const_index: Option<u64>,
    },
    /// `*p`
    Deref { ty: TyId },
}

// ----------------------------------------------------------------------
// Rvalue / Operand
// ----------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    /// `checked_add` 之类：溢出返回 `None`（对应 `Option`）
    CheckedAdd,
    CheckedSub,
    CheckedMul,
    /// `wrapping_add` 之类：显式回绕
    WrappingAdd,
    WrappingSub,
    WrappingMul,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Not,
    Neg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtomicRmwOp {
    Add,
    Exchange,
}

/// 第 243 轮：切片基地点的种类（决定 codegen 用哪个 helper 读取/校验长度）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliceBase {
    /// `Vec<T>` 结构体（`ptr@0`, `len@8`, `cap@16`）
    Vec,
    /// 数组 `[T; N]`：`vec` 地点即数组首地址，长度 N 为静态常量
    Array(u64),
    /// 切片值 `&[T]`/`&mut [T]`（`{ptr, len}` 胖指针本身；`vec` 地点即胖指针地址）
    Slice,
    /// 第 244 轮：`&str`/`&mut str`（`{ptr, len}` 胖指针；额外查 UTF-8 字符边界）；
    /// 第 250 轮起也用于 `String` 直接切片（`String` 的 ptr@0/len@8 与胖指针前两字段一致）
    Str,
}

/// 第 255 轮：`str_contains`/`str_starts_with`/`str_ends_with` 的判定种类。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrPredOp {
    Contains,
    StartsWith,
    EndsWith,
}

/// L5-format D：格式串的一个片段（编译期已展开，运行期不解析格式串）。
#[derive(Debug, Clone)]
pub enum FormatPart {
    /// 字面量：索引进 `Mir::strings`
    Lit { index: u32 },
    /// 整数（按符号扩展/零扩展成 i64 后格式化；`spec` 为 GL-04f 格式说明符：
    /// `Dec` 十进制（带负号）、`HexLower`/`HexUpper`/`Bin` 按类型位宽输出无符号位模式（负数补码））
    Int {
        value: Operand,
        ty: TyId,
        spec: l_frontend::ast::FormatSpec,
    },
    /// 浮点（`f32` 先 `fpext` 成 `f64`）：十进制，最多 6 位小数、去尾零；
    /// `|x| >= 2^64` 用指数形式（`1e20`）；`NaN` / `inf` / `-inf` 有固定拼写。
    /// `spec`（2027-01-01 GL-04f）：`precision = Some(N)` 固定 N 位小数（half-up、保留尾随零），
    /// `NaN`/`inf` 拼写不变；`|x| >= 2^64` 的指数形式尾数同样按 N 位小数；`width`/`align`/`zero`/`fill`
    /// 由 sink 侧 pad helper 处理（零填充 `-` 后补零；非有限值回退空格并整串前置空格）。
    Float {
        value: Operand,
        ty: TyId,
        spec: l_frontend::ast::FormatSpec,
    },
    /// 布尔 → `true` / `false`；`spec`（GL-04f）：宽度/对齐/填充（`str_pad` 按文本长度补；v1 无零填充/进制/精度）。
    Bool {
        value: Operand,
        spec: l_frontend::ast::FormatSpec,
    },
    /// `&str`（胖指针）；`spec`：宽度按 UTF-8 字节计（对齐/填充，v1 无零填充/进制/精度）。
    Str {
        value: Operand,
        spec: l_frontend::ast::FormatSpec,
    },
    /// 2027-01-01 GL-04f：`String` 值（`{ptr,len,cap}`）直接插值——不消费，读取 ptr/len；
    /// `spec` 同 `&str`（宽度按 UTF-8 字节、对齐/填充；无零填充/进制/精度）。
    String {
        value: Operand,
        spec: l_frontend::ast::FormatSpec,
    },
    /// 2027-01-01 GL-04f：`char`（`i32` 码点）插值——UTF-8 编码输出，宽度按 UTF-8 字节计；
    /// `spec` 同 `&str`（宽度/对齐/填充；无零填充/进制/精度）。
    Char {
        value: Operand,
        spec: l_frontend::ast::FormatSpec,
    },
}

#[derive(Clone, Debug)]
pub enum Rvalue {
    /// 读一个 place
    /// GL-04c M1（task-147）：`spin_lock(&lock)` —— CAS acquire 取锁；结果=guard（锁地址 ptr）
    SpinAcquire {
        ptr: Operand,
        ty: TyId,
    },
    /// GL-04c M1（task-147）：`call_once(&once, init)` —— state acquire → Done? load payload : call init→store payload→release Done；结果 T
    CallOnce {
        once: Operand,
        init: FnId,
        ty: TyId,
    },
    /// GL-04c M1（B14-R33）：`once_get(&once) -> Option<T>`——state acquire load；Done → Some(payload)（标量 atomic load / 聚合 fence+load）；否则 None；结果类型 `ty` = Option<T>
    OnceGet {
        once: Operand,
        ty: TyId,
    },
    /// GL-04c M1（task-147）：隐藏布局构造（SpinLock<T>/Once<T>）——`{ i64 0, payload }`；payload=None → 全零（Once）
    MakeHidden {
        payload: Option<Operand>,
        ty: TyId,
    },
    Use(Place),
    Const(ConstValue),
    Binary {
        op: BinOp,
        lhs: Operand,
        rhs: Operand,
        /// 结果类型：codegen 用它选指令（符号性、宽度）
        ty: TyId,
    },
    /// `unchecked { }` 里的整数 +/-/*：允许 LLVM 假设不溢出（nsw/nuw）。
    /// 溢出 = UB；只有三个算术 op，比较/位运算仍走 `Binary`。
    BinaryUnchecked {
        op: BinOp,
        lhs: Operand,
        rhs: Operand,
        ty: TyId,
    },
    /// 2027-01-01 GL-11a：枚举 `==`（`!=` 由 lower 取反）——仅无载荷/标量载荷枚举（整数/`bool`/`char`）；
    /// `ret` 为 bool 结果类型；codegen 调按枚举类型生成的 `@__man_enum_eq_<ty>`（tag + 字段比较）。
    EnumEq {
        a: Operand,
        b: Operand,
        enum_ty: TyId,
        ret: TyId,
    },
    Unary {
        op: UnOp,
        operand: Operand,
        ty: TyId,
    },
    Cast {
        operand: Operand,
        ty: TyId,
        /// 源类型：`as` 的语义依赖它（浮点转整数要 trap）
        from: TyId,
    },
    /// struct / enum 变体 / 元组 / 数组
    /// 指针偏移：`p + n` / `p - n`，按 `elem` 的大小走
    PtrOffset {
        base: Operand,
        index: Operand,
        elem: TyId,
        /// true 表示减
        negate: bool,
    },
    /// 取全局的地址（`*const T`/`*mut T`）。B2-R27：`offset` = 相对静态起始的字节偏移
    /// （`const P: *const T = &(*B)[i]` 读作运行期指针 → GEP；普通 static 名取址 offset=0）。
    GlobalAddr {
        name: String,
        offset: u64,
    },
    /// B2-R28（GL-11a/GAP-28）：零指针常量读取——`const Z: *const T = 0i64 as *const T` 读作运行期
    /// 空指针（codegen `null`，ptr 类型）。
    NullPtr,
    /// `[v; N]`：重复。v1 只支持常量初值，codegen 按常量数组展开。
    Repeat {
        value: ConstValue,
        count: u64,
        ty: TyId,
    },
    /// L8b-3 原子读：`load atomic`。`order` 是编译期常量
    /// （0=Relaxed 1=Acquire 2=Release 3=AcqRel 4=SeqCst；checker 已按 load 允许集校验）。
    AtomicLoad {
        ptr: Operand,
        ty: TyId,
        order: u64,
    },
    /// L8b-3 原子读改写：`atomicrmw add|xchg`。返回旧值。
    AtomicRmw {
        op: AtomicRmwOp,
        ptr: Operand,
        value: Operand,
        ty: TyId,
        order: u64,
    },
    /// L8b-3 原子比较交换：`cmpxchg`。返回旧值（**旧值 == expected 即成功**）。
    AtomicCmpxchg {
        ptr: Operand,
        expected: Operand,
        new: Operand,
        ty: TyId,
        order: u64,
    },
    /// GAP-03 新批 R10：`mem_replace(&mut place, value)`——旧值**移出到结果**、新值搬入 `place`；
    /// 不析构旧值（所有权交给调用方），不复制新值（`value` move 进 place）。
    /// `place` 是 `&mut T` 操作数的解引用地点（`r.*`/`tmp.*`）。
    MemReplace {
        place: Place,
        value: Operand,
        ty: TyId,
    },
    /// GAP-03 新批 R10：`mem_swap(&mut a, &mut b)`——交换两处值，不析构/不复制；返回 `()`。
    MemSwap {
        a: Place,
        b: Place,
        ty: TyId,
        ret: TyId,
    },
    /// B5-R16：`vec_extend(v, xs)`——把 `&[T]`（`{ptr,len}` 操作数）复制追加到 `Vec<T>`（可能增长/分配；写 `v`）。
    VecExtend {
        vec: Place,
        src: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// L8c `vec_push(&mut Vec<T>, T)`：`vec` 是 `&mut Vec<T>`（指针）。
    VecPush {
        vec: Place,
        value: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// 2027-01-02 GL-11c/GL-08：`vec_try_push(v, x) -> bool`——可失败追加 Copy/纯数据元素；
    /// 溢出/分配失败返回 false 且 Vec 不变（不 panic）。
    VecTryPush {
        vec: Place,
        value: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// L8c `vec_get(v, usize) -> T`：越界 panic。
    VecGet {
        vec: Place,
        index: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// L8c `vec_pop(v) -> T`：空 Vec panic。
    VecPop {
        vec: Place,
        elem: TyId,
        ret: TyId,
    },
    /// L8c `vec_set(v, index, value)`：越界 panic。
    VecSet {
        vec: Place,
        index: Operand,
        value: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// L8c `vec_clear(v)`：逐个析构元素（第 226 轮起 `elem`）后长度归零。
    VecClear {
        vec: Place,
        elem: TyId,
        ret: TyId,
    },
    /// 第 227 轮：`vec_insert(v, index, value)`——`0 <= index <= len`；可能增长（分配）；越界 panic。
    VecInsert {
        vec: Place,
        index: Operand,
        value: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// 第 227 轮：`vec_remove(v, index) -> T`——`index < len`；返回被移除元素；越界 panic。
    VecRemove {
        vec: Place,
        index: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// 2027-01-02 OQ-U-09：`v[i]` owned 元素 move-out（tombstone）——越界/已移出槽位 panic；
    /// 成功把元素移出给调用方并把该槽位标为已移出（Vec 的 len 不变；drop glue 跳过死槽）。
    VecTake {
        vec: Place,
        index: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// 2027-01-02 OQ-U-09：查询 `v[i]` 槽位存活（非墓碑）；越界 panic；非墓碑元素类型恒 true。
    VecAlive {
        vec: Place,
        index: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// 2027-01-02 OQ-U-09：压缩墓碑——存活元素稳定前移、len 改为存活数（消费式 for-each 前调用）。
    VecCompact {
        vec: Place,
        elem: TyId,
        ret: TyId,
    },
    /// 第 258 轮：`vec_reverse(v)`——原地反转（任意 T；不分配）。
    VecReverse {
        vec: Place,
        elem: TyId,
        ret: TyId,
    },
    /// 第 258 轮：`vec_drain(v, start, end)`——移除 `[start, end)`；owned 元素析构、尾部左移；
    /// `0 <= start <= end <= len`，否则 panic；不分配。
    VecDrain {
        vec: Place,
        start: Operand,
        end: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// 第 258 轮：`vec_truncate(v, new_len)`——`new_len < len` 时析构 `[new_len, len)` 并截断；
    /// `new_len >= len` 为 no-op；不分配。
    VecTruncate {
        vec: Place,
        new_len: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// 第 260 轮：`vec_retain(v, pred)`——`pred: fn(T) -> bool`（fn 指针）；保留为真的元素、保持顺序；
    /// 仅 Copy 元素；不分配。
    VecRetain {
        vec: Place,
        pred: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// 第 260 轮：`vec_swap_remove(v, index) -> T`——`index < len`；最后一个元素搬到 index 并返回
    /// 被移除元素；不分配、不析构。
    VecSwapRemove {
        vec: Place,
        index: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// 第 261 轮：`vec_sort(v)`——原地升序（稳定插入排序）；仅整数/`char`/`&str`；不分配。
    VecSort {
        vec: Place,
        elem: TyId,
        ret: TyId,
    },
    /// 第 263 轮：`vec_contains(v, x) -> bool`——线性查找；只读 Vec；元素整数/`bool`/`char`/`&str`。
    VecContains {
        vec: Place,
        value: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// 第 263 轮：`vec_position(v, x) -> i64`——首个匹配下标；未找到 -1；只读 Vec。
    VecPosition {
        vec: Place,
        value: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// B5-R18：`vec_binary_search(v, x) -> i64`——升序 Vec 二分查找；返回下标或 -1；只读、不分配。
    VecBinarySearch {
        vec: Place,
        value: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// 第 234 轮：`vec_capacity(v) -> usize`——读第 3 字段（cap）；不改 Vec。
    VecCapacity {
        value: Operand,
        ret: TyId,
    },
    /// 第 234 轮：`vec_reserve(v, additional)`——`cap >= len + additional`；可能增长/分配；overflow panic。
    VecReserve {
        vec: Place,
        additional: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// 第 245 轮：`vec_try_reserve(v, additional) -> bool`——尝试确保 `cap >= len + additional`；
    /// 溢出/分配失败返回 false（**不 panic**，Vec 不变）；成功 true。
    VecTryReserve {
        vec: Place,
        additional: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// 第 234 轮：`vec_shrink_to_fit(v)`——`cap > len` 时缩到 `cap == len`；`len == 0` 释放缓冲。
    VecShrinkToFit {
        vec: Place,
        elem: TyId,
        ret: TyId,
    },
    /// 第 236 轮：`vec_with_capacity(n) -> Vec<T>`——预分配容量 n（n==0 不分配；OOM/乘法溢出 panic）。
    VecWithCapacity {
        n: Operand,
        elem: TyId,
        ty: TyId,
    },
    /// 2027-01-01 GL-11c：`vec_try_with_capacity(n) -> Option<Vec<T>>`——可失败预分配；
    /// `Some` = `{ptr, 0, n}`（n==0 不分配）；`usize::MAX/size` 溢出/malloc 失败 = `None`（不 panic）。
    /// `ty` 是结果类型 `Option<Vec<T>>`（codegen 按枚举布局写 tag/payload）。
    VecTryWithCapacity {
        n: Operand,
        elem: TyId,
        ty: TyId,
    },
    /// 第 237 轮：`v[a..b]` 切片 → `&[T]`（`{i8*, i64}` 视图；`a <= b <= len`，越界 trap）。
    /// 第 243 轮：基也可以是数组 `[T; N]`、`&[T; N]`、`&[T]`/`&mut [T]`（含引用链）；
    /// `base` 说明基地点指向的是 `Vec` 结构体、数组首地址、还是 `{ptr, len}` 胖指针本身。
    VecSlice {
        vec: Place,
        base: SliceBase,
        start: Operand,
        end: Operand,
        /// 2027-01-01 GL-04f（GAP-33 F8）：`end` 省略（`v[a..]`/`v[..]`）——codegen 从基的 len 取终点，
        /// 此时 `end` 只是占位（不再使用）。
        end_open: bool,
        elem: TyId,
        /// 第 251 轮：`&mut base[a..b]` 产生的可变切片（`ret` 为 `&mut [T]`，独占借用）
        mutable: bool,
        ret: TyId,
    },
    /// L9a：取函数地址（`let f: fn(i64) -> i64 = double`）
    FnAddr {
        fn_id: FnId,
    },
    /// D57：内存屏障（order 0..=4，checker 已校验）
    Fence {
        order: u64,
        ret: TyId,
    },
    /// D57：把值包成 `Volatile<T>`/`Mmio<T>`（布局不变，纯值变换）
    Transparent {
        value: Operand,
        ret: TyId,
    },
    /// L5-format D：`format(...)` —— 编译期展开成写调用
    Format {
        parts: Vec<FormatPart>,
        ret: TyId,
    },
    /// L5-format D：`print(...)` —— 展开成 stdout 写入（不建中间 String）
    Print {
        parts: Vec<FormatPart>,
        ret: TyId,
    },
    /// L5-format D 阶段 B：`format_into(buf, fmt)` —— 写进调用方给的 `&mut [u8]`
    /// （无堆 sink）。结果是 `Result<usize, usize>`：`Ok(写入字节数)` /
    /// `Err(所需字节数)`；容量不足时**不写越界**（`Err` 时缓冲区内容未定义）。
    FormatInto {
        /// `&mut [u8]` 胖指针 `{ptr, len}`
        buf: Operand,
        parts: Vec<FormatPart>,
        /// `Result<usize, usize>`
        ret: TyId,
    },
    /// L5-format D 阶段 C：`kprint(fmt)` —— 写 UART（x86 freestanding），返回 unit
    Kprint {
        parts: Vec<FormatPart>,
        ret: TyId,
    },
    /// L8b：`string_push_str(s, &str)`（追加，倍增增长）
    StringPushStr {
        string: Place,
        s: Operand,
        ret: TyId,
    },
    /// 2027-01-02 GL-11c/GL-08：`string_try_push_str(s, &str) -> bool`——可失败追加字节串；
    /// 溢出/malloc 失败返回 false 且 String 不变（不 panic）。
    StringTryPushStr {
        string: Place,
        s: Operand,
        ret: TyId,
    },
    /// 2027-01-02 GL-11c/GL-08：`string_try_with_capacity(n) -> Option<String>`——可失败预分配；
    /// `Some` = 空串 `{ptr, 0, n}`（n==0 不分配）；malloc 失败 = `None`（不 panic）。
    StringTryWithCapacity {
        n: Operand,
        ty: TyId,
    },
    /// 2027-01-02 GL-11c/GL-08：`string_with_capacity(n) -> String`——预分配 n 字节容量；
    /// n==0 不分配；malloc 失败 panic。
    StringWithCapacity {
        n: Operand,
        ret: TyId,
    },
    /// 第 252 轮：`string_reserve(s, additional)`——保证 `cap >= len + additional`；溢出/失败 panic
    StringReserve {
        string: Place,
        additional: Operand,
        ret: TyId,
    },
    /// 第 252 轮：`string_try_reserve(s, additional) -> bool`——不 panic；失败不改 String
    StringTryReserve {
        string: Place,
        additional: Operand,
        ret: TyId,
    },
    /// 第 252 轮：`string_clear(s)`——置 len=0（保留容量、不分配）
    StringClear {
        string: Place,
        ret: TyId,
    },
    /// 第 252 轮：`string_capacity(s) -> usize`——读 cap 字段（offset 16；只读，不分配）
    StringCapacity {
        value: Operand,
        ret: TyId,
    },
    /// 第 253 轮：`string_push_char(s, ch)`——UTF-8 编码后追加（可能分配）
    StringPushChar {
        string: Place,
        ch: Operand,
        ret: TyId,
    },
    /// 2027-01-02 GL-11c/GL-08：`string_try_push_char(s, ch) -> bool`——可失败追加一个字符；
    /// 溢出/malloc 失败返回 false 且 String 不变（不 panic）。
    StringTryPushChar {
        string: Place,
        ch: Operand,
        ret: TyId,
    },
    /// 第 253 轮：`string_truncate(s, new_len)`——截断（须 <=len 且 UTF-8 字符边界，否则 panic）
    StringTruncate {
        string: Place,
        new_len: Operand,
        ret: TyId,
    },
    /// 2027-01-02 GL-11c/GL-08：`string_try_truncate(s, new_len) -> bool`——可失败截断；
    /// 越界/非字符边界 false 且 String 不变；成功改 len 返回 true；不分配。
    StringTryTruncate {
        string: Place,
        new_len: Operand,
        ret: TyId,
    },
    /// 第 253 轮：`string_shrink_to_fit(s)`——缩容到 len（len==0 释放；可能分配/释放）
    StringShrinkToFit {
        string: Place,
        ret: TyId,
    },
    /// 第 257 轮：`string_pop(s) -> char`——移除并返回最后一个 UTF-8 字符；空串 panic。
    StringPop {
        string: Place,
        ret: TyId,
    },
    /// 第 257 轮：`string_remove(s, byte_idx) -> char`——移除 idx 起一个字符；越界/非边界 panic。
    StringRemove {
        string: Place,
        index: Operand,
        ret: TyId,
    },
    /// 第 257 轮：`string_insert(s, byte_idx, ch)`——idx 处插入字符；越界/非边界 panic；可能分配。
    StringInsert {
        string: Place,
        index: Operand,
        ch: Operand,
        ret: TyId,
    },
    /// L8b：`str_eq(a, b)`（两个 `&str` 按字节比较）
    StrEq {
        a: Operand,
        b: Operand,
        ret: TyId,
    },
    /// 第 246 轮：`&str`/`&mut str` 的 `<`/`<=`/`>`/`>=`（按字节字典序；codegen 调
    /// `@__man_str_cmp` 得 -1/0/1 再与 0 比较，结果 bool）。
    StrCmp {
        a: Operand,
        b: Operand,
        op: BinOp,
        ret: TyId,
    },
    /// 第 255 轮：`str_contains`/`str_starts_with`/`str_ends_with`（按字节子串/前后缀；bool）。
    StrPred {
        a: Operand,
        b: Operand,
        op: StrPredOp,
        ret: TyId,
    },
    /// 2027-01-02 GL-11c/GL-08：`str_is_char_boundary(s, i) -> bool`（UTF-8 字节边界；越界 false）。
    StrIsCharBoundary {
        s: Operand,
        index: Operand,
        ret: TyId,
    },
    /// 2027-01-02 GL-11c/GL-08：`str_get(s, start, end) -> Option<&str>`（不分配；失败 None）。
    StrGet {
        s: Operand,
        start: Operand,
        end: Operand,
        ty: TyId,
    },
    /// 2027-01-02 GL-11c R12：`str_from_utf8(bytes: &[u8]) -> Option<&str>`（不分配）。
    StrFromUtf8 {
        bytes: Operand,
        ty: TyId,
    },
    /// 第 255 轮：`str_find(a, b) -> i64`（首个匹配的字节下标；未找到 -1；空 b 为 0）。
    StrFind {
        a: Operand,
        b: Operand,
        ret: TyId,
    },
    /// 第 259 轮：`str_rfind(a, b) -> i64`（最后一个匹配的字节下标；未找到 -1；空 b 为 `a` 长度）。
    StrRfind {
        a: Operand,
        b: Operand,
        ret: TyId,
    },
    /// 第 259 轮：`str_trim(s) -> &str`（去两端 ASCII 空白；返回原串子视图，不分配）。
    StrTrim {
        s: Operand,
        ret: TyId,
    },
    /// 2027-01-02 GL-11c/GL-08：`str_trim_start(s) -> &str`（去开头 ASCII 空白；原串子视图，不分配）。
    StrTrimStart {
        s: Operand,
        ret: TyId,
    },
    /// 2027-01-02 GL-11c/GL-08：`str_trim_end(s) -> &str`（去结尾 ASCII 空白；原串子视图，不分配）。
    StrTrimEnd {
        s: Operand,
        ret: TyId,
    },
    /// B5-R19：`string_replace(s, from, to) -> String`（按字节全量替换；空 from → 拷贝；分配新 String）。
    StrReplace {
        s: Operand,
        from: Operand,
        to: Operand,
        ret: TyId,
    },
    /// B5-R22：`string_reverse(s) -> String`（按 UTF-8 码位反转；不修改 s；分配新 String）。
    StrReverse {
        s: Operand,
        ret: TyId,
    },
    /// 第 297 轮（294 设计门 A2）：标量元素数组/切片/`Vec` 的断言比较（`assert_eq`/`assert_ne`）。
    /// `a`/`b`：数组值 `[T;N]`、切片 `{ptr,len}` 或 `Vec` `{ptr,len,cap}`；`len=Some(N)`=数组、
    /// `None`+`is_vec`=Vec、`None`+`!is_vec`=切片；`want_eq`：true=assert_eq（不等失败）、
    /// false=assert_ne（相等失败）；返回 `bool`（通过=true）。host 失败消息由
    /// `@__man_assert_seq` 打印（freestanding 不打印）；不 move、不写任何操作数。
    AssertSeq {
        a: Operand,
        b: Operand,
        elem: TyId,
        len: Option<u64>,
        is_vec: bool,
        want_eq: bool,
        msg: Option<Operand>,
        ret: TyId,
    },
    /// L8b：`string_eq(a, b)`（两个 `String` 按字节比较）
    StringEq {
        a: Operand,
        b: Operand,
        ret: TyId,
    },
    /// L8b：`string_eq_str(s, &str)`
    StringEqStr {
        string: Operand,
        s: Operand,
        ret: TyId,
    },
    /// D57：把地址铸成 `Cap<Mmio<T>>`（内核/引导代码，unsafe）
    CapFromRaw {
        addr: Operand,
        ret: TyId,
    },
    /// D57：`Cap<Mmio<T>>` 的 volatile 读（地址 = cap + index*sizeof(T)）
    CapMmioRead {
        cap: Operand,
        index: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// D57：`Cap<Mmio<T>>` 的 volatile 写
    CapMmioWrite {
        cap: Operand,
        index: Operand,
        value: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// OQ-U-10（R34）：`cap_derive(&parent, read, write, off, len)` → 新能力句柄。
    /// `parent` 是 `&Cap`（指向句柄的指针）；`read`/`write` 是 bool（i8）。
    CapDerive {
        parent: Operand,
        read: Operand,
        write: Operand,
        off: Operand,
        len: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// OQ-U-10（R34）：`cap_revoke(cap)` —— 消费句柄，撤销自身+全部派生子树。
    CapRevoke {
        cap: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// OQ-U-10（R34）：`cap_valid(&cap)` —— 安全查询能力是否仍有效。
    CapValid {
        cap: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// D57：volatile load（`ty` 是内层元素类型）
    VolatileRead {
        place: Place,
        ty: TyId,
        ret: TyId,
    },
    /// D57：volatile store
    VolatileWrite {
        place: Place,
        value: Operand,
        ret: TyId,
    },
    /// L8c 空 `Vec<T>`（`{null, 0, 0}`）。
    VecNew {
        ty: TyId,
    },
    /// GL-11c R36：空 `HashMap<i64, i64>`（`{null, 0, 0}`；第一刀仅 i64 键值）。
    HashMapNew {
        ty: TyId,
    },
    /// GL-11c R36：`hashmap_insert(m, key, value)`——写 `m`（可能需要增长/分配）。
    HashMapInsert {
        map: Place,
        key: Operand,
        value: Operand,
        ret: TyId,
    },
    /// 2027-01-02 GL-11c/GL-08：`hashmap_try_insert(m, key, value) -> bool`——可失败插入；
    /// 过大/分配失败 false 且表不变；成功 true。
    HashMapTryInsert {
        map: Place,
        key: Operand,
        value: Operand,
        ret: TyId,
    },
    /// GL-11c R36：`hashmap_get(m, key) -> i64`——只读 `m`；缺键 panic（有定义失败）。
    HashMapGet {
        map: Place,
        key: Operand,
        ret: TyId,
    },
    /// GL-11c R36：`hashmap_contains(m, key) -> bool`——只读 `m`，不 panic。
    HashMapContains {
        map: Place,
        key: Operand,
        ret: TyId,
    },
    /// GL-11c R36：`hashmap_remove(m, key) -> bool`——写 `m`；存在才删。
    HashMapRemove {
        map: Place,
        key: Operand,
        ret: TyId,
    },
    /// GL-11c R36：`hashmap_len(m) -> usize`——只读 `m`。
    HashMapLen {
        map: Place,
        ret: TyId,
    },
    /// GL-11c R36：`hashmap_clear(m)`——清空、保留表缓冲（写 `m`）。
    HashMapClear {
        map: Place,
        ret: TyId,
    },
    /// GL-11c R38：`hashmap_with_capacity(n) -> HashMap<i64,i64>`（预分配；n=0 不分配）。
    HashMapWithCapacity {
        n: Operand,
        ty: TyId,
    },
    /// 2027-01-01 GL-11c：`hashmap_try_with_capacity(n) -> Option<HashMap<i64,i64>>`——可失败预分配；
    /// `Some` = `{ptr, 0, cap}`；过大/表容量溢出/malloc 失败 = `None`（不 panic）。
    /// `ty` 是结果类型 `Option<HashMap<i64,i64>>`（codegen 按枚举布局写 tag/payload）。
    HashMapTryWithCapacity {
        n: Operand,
        ty: TyId,
    },
    /// GL-11c R38：`hashmap_capacity(m) -> usize`（只读）。
    HashMapCapacity {
        map: Place,
        ret: TyId,
    },
    /// GL-11c R38：`hashmap_reserve(m, additional)`（写 `m`；可能增长/分配）。
    HashMapReserve {
        map: Place,
        additional: Operand,
        ret: TyId,
    },
    /// GL-11c R38：`hashmap_keys(m) -> Vec<i64>`（只读快照；分配；owned Vec）。
    HashMapKeys {
        map: Place,
        ret: TyId,
    },
    /// GL-11c R38：`hashmap_values(m) -> Vec<i64>`（只读快照；分配；owned Vec）。
    HashMapValues {
        map: Place,
        ret: TyId,
    },
    /// B5-R15：`hashmap_entries(m) -> Vec<(i64, i64)>`（只读键值对快照；分配；owned Vec；顺序未定义）。
    HashMapEntries {
        map: Place,
        ret: TyId,
    },
    /// B2-R2：`hashmap_get_or_insert(m, key, default) -> i64`（Entry-lite；缺键插入；可能增长/分配）。
    HashMapGetOrInsert {
        map: Place,
        key: Operand,
        default: Operand,
        ret: TyId,
    },
    /// B2-R2：`hashmap_shrink_to_fit(m)`（缩表/释放；可能分配；写 `m`）。
    HashMapShrinkToFit {
        map: Place,
        ret: TyId,
    },
    /// B2-R2：`hashmap_try_reserve(m, additional) -> bool`（不 panic；失败表不变；可能分配）。
    HashMapTryReserve {
        map: Place,
        additional: Operand,
        ret: TyId,
    },
    /// GL-11c 主线 R25：`box_new(x) -> Box<T>`：`malloc(size)` + store `value`；结果是 `Box<T>`（ptr）。
    BoxNew {
        value: Operand,
        elem: TyId,
        ty: TyId,
    },
    /// 2027-01-02 GL-08/GL-11c：`box_try_new(x) -> Option<Box<T>>`；malloc 失败 = None
    /// （已移入的值析构），成功 = Some(ptr)；`ty` 是结果类型 `Option<Box<T>>`。
    BoxTryNew {
        value: Operand,
        elem: TyId,
        ty: TyId,
    },
    /// GL-11c 主线 R26：`box_take(b) -> T`：从堆指针 load `T`（按值移出）→ `free(ptr)`；`b` 被消费。
    BoxTake {
        value: Operand,
        elem: TyId,
        ty: TyId,
    },
    /// GAP-07 主线 R27：`user_ptr_from(addr)` → `inttoptr addr to ptr`；结果是 `UserPtr<T>`（ptr）。
    UserPtrFrom {
        addr: Operand,
        ty: TyId,
    },
    /// GAP-07 主线 R27：`user_ptr_addr(p)` → `ptrtoint ptr p to i64`；结果是 `usize`。
    UserPtrAddr {
        ptr: Operand,
        ret: TyId,
    },
    /// GAP-07 新一批 R13：`user_slice_addr(s)` → 切片 `ptr`（fat 指针字段 0）→ `usize`（ptrtoint）。
    UserSliceAddr {
        slice: Operand,
        ret: TyId,
    },
    /// GAP-07 主线 R27：`user_slice_from(addr, len)` → `{ i8*, i64 }`（UserSlice<T> 胖指针）。
    UserSliceFrom {
        addr: Operand,
        len: Operand,
        ty: TyId,
    },
    /// GAP-07 主线 R28：`user_copy_in(buf_slice, user_slice) -> usize`：把 `min(用户长度, 缓冲长度)`
    /// 个纯数据元素从用户内存拷进内核缓冲（`@__man_user_copy`）；无页表校验，checker 要求 `unsafe`。
    UserCopyIn {
        dst: Operand,
        src: Operand,
        elem: TyId,
        ret: TyId,
        /// GAP-07 R37：`user_copy_in_checked` → 直接返回 i64 状态（-1=算术 EFAULT、>=0=元素数）；
        /// false 时保持 R28/R29 的 `usize` 结果（fail-closed 0）。
        checked: bool,
    },
    /// GAP-07 主线 R28：`user_copy_out(user_slice, src_slice) -> usize`：内核缓冲 → 用户内存；同样 `unsafe`。
    UserCopyOut {
        dst: Operand,
        src: Operand,
        elem: TyId,
        ret: TyId,
        /// 同 `UserCopyIn::checked`（R37）。
        checked: bool,
    },
    /// GAP-07 新一批 R2：checked 单元素用户内存读（0=成功写 out、-1=算术非法/空指针/越界，不触碰内存）。
    UserReadChecked {
        slice: Operand,
        index: Operand,
        out: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// GAP-07 新一批 R2：checked 单元素用户内存写（0=成功、-1=算术非法/空指针/越界，不触碰内存）。
    UserWriteChecked {
        slice: Operand,
        index: Operand,
        value: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// GAP-07 新一批 R14：字节级严格批量 checked 读（`UserSlice<u8>` + offset/len + `&mut [u8]`；0=成功、-1=非法）。
    UserReadBytesChecked {
        slice: Operand,
        offset: Operand,
        len: Operand,
        buf: Operand,
        ret: TyId,
    },
    /// GAP-07 新一批 R14：字节级严格批量 checked 写（`UserSlice<u8>` + offset/len + `&[u8]`；0=成功、-1=非法）。
    UserWriteBytesChecked {
        slice: Operand,
        offset: Operand,
        len: Operand,
        buf: Operand,
        ret: TyId,
    },
    /// GAP-07 主线 R29：`user_ptr_in_range(p) -> bool`：非空且 ≤ 用户半区上限（纯算术，不验证映射）。
    UserPtrInRange {
        ptr: Operand,
        ret: TyId,
    },
    /// GAP-07 主线 R29：`user_slice_in_range(s) -> bool`：`len*size` 不溢出、`addr+bytes` 不回绕、
    /// `end ≤` 用户半区上限；空（len=0）恒真。
    UserSliceInRange {
        slice: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// L8c 取 `Vec<T>` 长度（第 2 字段）。
    VecLen {
        value: Operand,
        ret: TyId,
    },
    /// L8c 释放 `Vec<T>`（第 226 轮起 `elem`：先逐个析构元素，再 free 缓冲区）。
    VecFree {
        value: Operand,
        elem: TyId,
        ret: TyId,
    },
    /// L8b-6 空 `String`（`{null, 0, 0}`）。
    StringNew {
        ty: TyId,
    },
    /// L8b-6 从 `&str` 拷到堆上（codegen 调 `@__man_string_from`）。
    StrToOwned {
        s: Operand,
        ty: TyId,
    },
    /// 2027-01-02 GL-08/GL-11c：`string_try_from(&str) -> Option<String>`（可失败拷贝；
    /// malloc 失败/长度溢出 = `None`，不 panic）。`ty` 是结果类型 `Option<String>`。
    StrTryToOwned {
        s: Operand,
        ty: TyId,
    },
    /// 2027-01-02 GL-11c/GL-08：`string_from_utf8(Vec<u8>) -> Option<String>`——
    /// UTF-8 校验；合法复制为 String 并释放输入 Vec 缓冲；非法/分配失败 None。
    StringFromUtf8 {
        bytes: Operand,
        ty: TyId,
    },
    /// L8b-6 取 `String` 长度（第 2 字段）。
    StringLen {
        value: Operand,
        ret: TyId,
    },
    /// L8b-6 释放 `String`（第 1 字段 → `free`）。
    StringFree {
        value: Operand,
        ret: TyId,
    },
    /// 第 207 轮：`&String`/`&mut String` → `&str`（读 String 的 ptr/len 构造 `{ptr,len}`；不分配）。
    StrFromString {
        string: Operand,
        ret: TyId,
    },
    /// L8b-5 字符串字面量：指向 `Mir.strings[index]` 的字节，值是 `&str`（胖指针）。
    StrLit {
        index: u32,
        ty: TyId,
    },
    /// L8b-4 分配：host 侧映射到 CRT `malloc`；返回 `*mut u8`。
    Alloc {
        size: Operand,
        ret: TyId,
    },
    /// 2027-01-02 GL-08/GL-11c：`alloc_zeroed(size, align)`——零初始化分配；返回 `*mut u8`，OOM panic。
    AllocZeroed {
        size: Operand,
        ret: TyId,
    },
    /// L8b-4 释放：host 侧映射到 CRT `free`；结果是 `()`。
    Free {
        ptr: Operand,
        ret: TyId,
    },
    /// L8b-3 原子写：`store atomic`；结果是 `()`（`ret` 记录单位类型）。
    AtomicStore {
        ptr: Operand,
        value: Operand,
        ty: TyId,
        order: u64,
        ret: TyId,
    },
    Aggregate {
        ty: TyId,
        fields: Vec<Operand>,
    },
    Ref {
        place: Place,
        mutable: bool,
        ty: TyId,
    },
    /// 溢出标志：返回 `bool`，`true` 表示 `lhs op rhs` 溢出了。
    ///
    /// 只用来做**检查**——真正的值由另一条 `Binary` 算出。
    /// 这样检查仍然是 CFG 分支，不是块内断言。
    OverflowFlag {
        op: BinOp,
        lhs: Operand,
        rhs: Operand,
        /// 参与运算的整数类型（决定 intrinsic 的宽度与符号性）
        ty: TyId,
    },
    Call {
        callee: Callee,
        args: Vec<Operand>,
        ret: TyId,
    },
    Asm {
        template: String,
        /// 输入操作数（`in(reg)` / `in("dx")`），按模板里 `$N` 的顺序
        args: Vec<(AsmReg, Operand)>,
        /// 输出操作数（v1 只支持单个）
        outputs: Vec<(AsmReg, Place)>,
        /// `options(...)`；`pure`/`nomem` 会去掉 `sideeffect`
        options: Vec<String>,
    },
    /// 读枚举的 tag
    EnumTag {
        place: Place,
        enum_ty: TyId,
    },
    /// 读枚举某个变体的第 n 个 payload 字段
    EnumPayload {
        place: Place,
        enum_ty: TyId,
        variant: u32,
        index: u32,
        ty: TyId,
        offset: u64,
    },
    /// 2027-01-03 GL-11c R12：取枚举 payload 字段的共享引用（引用 scrutinee 的 owned 载荷绑定；
    /// `ret` 是 `&T` 类型）。只读，不搬 payload。
    EnumPayloadRef {
        place: Place,
        enum_ty: TyId,
        variant: u32,
        index: u32,
        ty: TyId,
        offset: u64,
        ret: TyId,
    },
}

#[derive(Clone, Debug)]
pub enum Operand {
    Copy(Place),
    Move(Place),
    Constant(ConstValue),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConstValue {
    Int {
        value: u64,
        ty: TyId,
    },
    /// 浮点常量（按 f64 存；`ty` 是 f32/f64）
    Float {
        value: f64,
        ty: TyId,
    },
    Bool(bool),
    Char(char),
    Unit,
    /// D67：vtable 地址（`&x as &dyn Trait` 的第二字段）；由 codegen 发成
    /// `@l.vtable.<trait>.<self_ty>` 常量。
    Vtable {
        trait_id: u32,
        /// 具体类型（vtable 属于 `(trait, self_ty)` 对）
        ty: TyId,
    },
    /// D67 S3：捕获闭包的 code 指针（函数符号，装进闭包值第一个字段）
    FnPtr(FnId),
    /// D67 S3c：`dyn Fn` 的 vtable 地址（按签名；槽 0 = 通用 thunk）
    FnVtable {
        ty: TyId,
    },
}

#[derive(Clone, Debug)]
pub enum Callee {
    Fn(FnId),
    Lib {
        lib: String,
        name: String,
    },
    /// L9a：间接调用（ptr 是 `fn(...) -> R` 值）
    Indirect {
        ptr: Operand,
    },
    /// D67：trait object 方法调用 —— 从 vtable 取槽位后间接调用；
    /// `args[0]` 固定是 data 指针（codegen 按 `ptr` 传）。
    Dyn {
        vtable: Operand,
        slot: u32,
    },
    /// D67 S3：直接调用捕获闭包值 —— `args[0]` 是 env 指针（codegen 按 `ptr` 传）
    Closure {
        code: Operand,
    },
}

// ----------------------------------------------------------------------
// 语句与终结符
// ----------------------------------------------------------------------

#[derive(Debug)]
pub enum Statement {
    Assign {
        place: Place,
        value: Rvalue,
    },
    StorageLive(LocalId),
    StorageDead(LocalId),
    /// 无输出的内联汇编：它是**语句**，不产生值
    Asm {
        template: String,
        /// 输入操作数（`in(reg)` / `in("dx")`），按模板里 `$N` 的顺序
        args: Vec<(AsmReg, Operand)>,
        /// 输出操作数（v1 只支持单个）
        outputs: Vec<(AsmReg, Place)>,
        /// `options(...)`；`pure`/`nomem` 会去掉 `sideeffect`
        options: Vec<String>,
    },
    /// 走到这里就是失败：调用 `#[panic_handler]` 后不可达。
    /// 由 lowering 的失败块产生，**不是块中间的断言**。
    Panic,
    /// GL-04a/D68：对 `place` 跑析构（drop glue）。
    ///
    /// 只允许出现在**需要析构**的类型上（`needs_drop`：`String`/`Vec`/含它们的聚合），
    /// 验证器会拒绝 `Copy`/无析构类型的 `Drop`。析构是**副作用**：DCE 不删、
    /// `#[no_alloc]` 函数里用堆类型的 Drop 视为 alloc 效果（free）。
    Drop {
        place: Place,
    },
}

#[derive(Debug)]
pub enum Terminator {
    Goto {
        target: BlockId,
    },
    /// 整数比较跳转；`match` 与 `if` 都降到这里
    SwitchInt {
        discriminant: Operand,
        targets: Vec<(u64, BlockId)>,
        otherwise: BlockId,
    },
    /// 返回：值直接带在终结符上（不引入"返回槽"这种隐含约定）
    Return {
        value: Option<Operand>,
    },
    /// 永不返回
    Unreachable,
}
