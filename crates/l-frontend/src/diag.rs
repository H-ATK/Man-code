//! 诊断：级别、码、消息、位置。
//!
//! **单一源**（L0 测试策略 §5）：码表在 `codes` 里，
//! 契约测试会检查「代码里用到的码」与「文档里的表格」双向一致。

use crate::span::Span;
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: &'static str,
    pub span: Span,
    pub message: String,
    pub help: Option<String>,
}

impl Diagnostic {
    pub fn error(code: &'static str, span: Span, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            code,
            span,
            message: message.into(),
            help: None,
        }
    }

    pub fn warning(code: &'static str, span: Span, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            code,
            span,
            message: message.into(),
            help: None,
        }
    }

    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let level = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        write!(f, "{level}[{}]: {}", self.code, self.message)?;
        if let Some(help) = &self.help {
            write!(f, "\n  = help: {help}")?;
        }
        Ok(())
    }
}

/// 诊断码表。
///
/// 命名规则：
/// - `E-LEX-*` 词法
/// - `E-PARSE-*` 语法
/// - `E-TYPE-*` 类型
/// - `W-*` 警告
pub mod codes {
    // ---- 词法 ----
    pub const UNEXPECTED_CHAR: &str = "E-LEX-CHAR";
    pub const UNTERMINATED_STR: &str = "E-LEX-STR";
    pub const UNTERMINATED_CHAR: &str = "E-LEX-CHAR-LIT";
    pub const BAD_ESCAPE: &str = "E-LEX-ESCAPE";
    pub const BAD_NUMBER: &str = "E-LEX-NUMBER";
    pub const EMPTY_CHAR: &str = "E-LEX-CHAR-EMPTY";
    pub const UNTERMINATED_COMMENT: &str = "E-LEX-COMMENT";

    // ---- 语法 ----
    pub const EXPECTED_TOKEN: &str = "E-PARSE-TOKEN";
    pub const EXPECTED_ITEM: &str = "E-PARSE-ITEM";
    pub const EXPECTED_TYPE: &str = "E-PARSE-TYPE";
    pub const EXPECTED_EXPR: &str = "E-PARSE-EXPR";
    pub const ASM_CONSTRAINT: &str = "E-PARSE-ASM-CONSTRAINT";
    pub const ASM_PLACEHOLDER: &str = "E-PARSE-ASM-PLACEHOLDER";
    /// 规划 D38：Man 不用分号，出现 `;` 必须报错（不许 parser 静默吞掉）
    pub const PARSE_SEMI: &str = "E-PARSE-SEMI";
    /// D66 H3：嵌套深度超过上限（防止递归下降把进程栈打爆；报错而不是崩溃）
    pub const NEST_DEPTH: &str = "E-NEST-DEPTH";
    /// 数组下标越界（常量下标编译期查，非恒定下标运行期 panic）
    pub const INDEX_OUT_OF_BOUNDS: &str = "E-INDEX-OOB";

    // ---- 名字解析（L2）----
    pub const DUPLICATE_ITEM: &str = "E-RESOLVE-DUPLICATE";
    pub const BAD_USE_PATH: &str = "E-RESOLVE-USE";
    pub const LIB_NOT_FOUND: &str = "E-LIB-NOT-FOUND";
    pub const UNKNOWN_TYPE: &str = "E-TYPE-UNKNOWN";
    pub const UNDEFINED_NAME: &str = "E-RESOLVE-UNDEFINED";
    pub const NOT_CALLABLE: &str = "E-RESOLVE-NOT-CALLABLE";

    // ---- 类型检查（L2）----
    pub const TYPE_MISMATCH: &str = "E-TYPE-MISMATCH";
    pub const LITERAL_RANGE: &str = "E-LIT-RANGE";
    /// 推断不出绑定类型（初始值没有类型，也没有注解）——按规划 §3.8：**不猜**
    pub const INFER_AMBIGUOUS: &str = "E-INFER-AMBIGUOUS";
    pub const WRONG_ARITY: &str = "E-CALL-ARITY";
    pub const MISSING_RETURN: &str = "E-MISSING-RETURN";
    pub const MISSING_TYPE: &str = "E-MISSING-TYPE";
    pub const UNUSED_RESULT: &str = "E-UNUSED-RESULT";
    pub const UNSUPPORTED: &str = "E-UNSUPPORTED";
    /// D65：impl 里少了 trait 要求的方法
    pub const TRAIT_METHOD_MISSING: &str = "E-TRAIT-METHOD-MISSING";
    /// D65：方法调用找不到匹配的实现（trait impl）
    pub const METHOD_NOT_FOUND: &str = "E-METHOD-NOT-FOUND";
    /// D67：trait 不能被 `dyn` 使用（对象安全规则不满足）
    pub const DYN_NOT_OBJECT_SAFE: &str = "E-DYN-NOT-OBJECT-SAFE";
    pub const FIELD_UNKNOWN: &str = "E-FIELD-UNKNOWN";
    pub const ASSIGN_IMMUTABLE: &str = "E-ASSIGN-IMMUTABLE";
    pub const NOT_A_PLACE: &str = "E-NOT-A-PLACE";
    pub const VARIANT_UNKNOWN: &str = "E-VARIANT-UNKNOWN";
    pub const MATCH_NON_EXHAUSTIVE: &str = "E-MATCH-NON-EXHAUSTIVE";

    // ---- 属性与可见性（L2）----
    pub const ATTR_UNKNOWN: &str = "E-ATTR-UNKNOWN";
    /// 属性参数值不合法（如 `repr(align(3))`：不是 2 的幂）
    pub const ATTR_VALUE: &str = "E-ATTR-VALUE";
    /// 该在 `unsafe` 里做的事没在 `unsafe` 里做（L5b-2：`static mut` 的访问）
    pub const UNSAFE_REQUIRED: &str = "E-UNSAFE-REQUIRED";
    pub const SHADOW_WITHOUT_OVERRIDE: &str = "E-SHADOW-WITHOUT-OVERRIDE";
    pub const OVERRIDE_WITHOUT_BASE: &str = "E-OVERRIDE-NO-BASE";
    pub const ITEM_INTERNAL: &str = "E-ITEM-INTERNAL";

    // ---- 借用（L3）----
    pub const BORROW_CONFLICT: &str = "E-BORROW-CONFLICT";
    /// GAP-01：函数返回引用（v1 无生命周期；保守拒绝，1.x 再放开"参数派生"）
    pub const BORROW_ESCAPE: &str = "E-BORROW-ESCAPE";
    /// GAP-03 新批 R7（GL-04a/GL-11c）：使用未初始化的局部——`let mut x: T` 未赋值就 `&x`/`&mut x`
    /// 借用或 `*p` 解引用：`&mut` 后 `*r = new` 会析构未初始化旧值；读/解引用未初始化是静默垃圾/UB。
    pub const UNINIT_USE: &str = "E-UNINIT-USE";
    pub const CAP_FORGE: &str = "E-CAP-FORGE";
    pub const CAP_COPY: &str = "E-CAP-COPY";
    /// 规划 D29：`as` 的源/目标不在白名单里
    pub const CAST_INVALID: &str = "E-CAST-INVALID";
    pub const DOMAIN_VIOLATION: &str = "E-DOMAIN-VIOLATION";
    pub const NO_PANIC_HANDLER: &str = "E-NO-PANIC-HANDLER";
    /// GAP-01：`&T ± int` 曾静默读栈邻居；引用不支持算术，先 `as` 成指针（unsafe/`usize`）
    pub const REF_ARITH: &str = "E-REF-ARITH";
    /// GAP-01：`#[panic_handler]` 必须发散（返回 `!`），否则溢出路径的 `unreachable` 是 UB
    pub const PANIC_HANDLER_RET: &str = "E-PANIC-HANDLER-RET";
    /// 23 章 ISR-6：`#[interrupt]` handler 只能返回 `()` 或 `!`（返回值没有接收者）
    pub const ISR_RET: &str = "E-ISR-RET";
    /// 23 章 ISR-1/ISR-2：ISR 签名不得含引用/切片（stub 只传异常帧指针）
    pub const ISR_REF_SIGNATURE: &str = "E-ISR-REF-SIGNATURE";
    /// 23 章 ISR-3：ISR 调用图内不得分配（alloc/free/Drop）
    pub const ISR_ALLOC: &str = "E-ISR-ALLOC";
    /// 23 章 ISR-7：ISR（及其调用图）不得访问非原子 `static mut`（共享状态必须原子或临界区）
    pub const ISR_STATIC_MUT: &str = "E-ISR-STATIC-MUT";
    /// 23 章 SS-1/§5.2：不可变 `static` 的类型必须 `Sync`（会被所有上下文共享）
    pub const STATIC_NOT_SYNC: &str = "E-STATIC-NOT-SYNC";
    /// 23 章 ISR-9：ISR 调用图访问/修改静态状态时，handler 必须声明 `#[unsafe(reason = "...")]`
    pub const ISR_REASON: &str = "E-ISR-REASON";
    /// 23 章 ISR-5 / 12 §12.3.5-c：`#[interrupt]` 目前只支持 x86 目标（桩/保存集是 x86 ABI）
    pub const ISR_TARGET: &str = "E-ISR-TARGET";
    /// 23 章 ISR-4（第 151 轮）：ISR 调用图不得调到 `#[blocking]` 函数（可能阻塞/睡眠）
    pub const ISR_BLOCKING: &str = "E-ISR-BLOCKING";
    /// 23 章 ISR-8（第 151 轮）：ISR 调用图内不得创建 `CriticalSection` 令牌（不嵌套同 CS）
    pub const ISR_CS: &str = "E-ISR-CS";
    /// 23 章 ISR-4/ISR-8（第 154 轮）：ISR 调用图内不得有经函数指针/`dyn`/闭包的间接调用
    /// （静态检查无法证明它不分配/不阻塞/不建令牌/不碰非原子 static）
    pub const ISR_INDIRECT: &str = "E-ISR-INDIRECT";
    /// 23 章 ISR-3/4/7/8/9（第 158 轮）：ISR 调用图内不得调静态不可分析的外部调用
    /// （库函数 `Callee::Lib` / 无函数体 `extern "C"` 声明；无函数体就无法证明不分配/不阻塞/不碰静态状态）
    pub const ISR_EXTERN: &str = "E-ISR-EXTERN";
    /// 23 章 SYN-2（第 156 轮）：`CriticalSection` 临界区内（令牌持有期间）禁止
    /// 分配/释放、可能阻塞的 I/O、`#[blocking]` 调用（含经调用链）与未知外部/间接调用
    pub const CS_EFFECT: &str = "E-CS-EFFECT";
    pub const ASM_OPTION: &str = "E-ASM-OPTION";
    pub const ATTR_UNSUPPORTED: &str = "E-ATTR-UNSUPPORTED";
    /// GL-11a 主线 R7（2026-12-19）：编译期断言失败（`const _: () = assert(cond)` 条件为假）。
    pub const ASSERT_FAILED: &str = "E-ASSERT-FAILED";
    /// 警告（`W-`）：语义没问题，但代码多半写错了
    pub const UNUSED_VARIABLE: &str = "W-UNUSED-VARIABLE";
    /// `#[deprecated]` 函数被调用（警告）
    pub const DEPRECATED: &str = "W-DEPRECATED";
    /// `#[must_use]` 返回值被 `let _ =` 丢弃（警告）
    pub const MUST_USE: &str = "W-MUST-USE";
    pub const FORMAT_TYPE: &str = "E-FORMAT-TYPE";

    /// GL-08 G8-5a：目标没有 OS（`PlatformSpec.has_os=false`）时 `use std`（24 章 §4.7 R-24.7-d）。
    /// 其余 `E-PLATFORM-NO-*` / `ALLOC-NOT-INJECTED` / `SPEC-CONFLICT` / `DEP-DIRECTION` 仍为计划码，
    /// **未**进本表（各自发射点落地时再加；不登记未发射的码）。
    pub const PLATFORM_STD_UNAVAILABLE: &str = "E-PLATFORM-STD-UNAVAILABLE";

    /// GL-08 G8-0（24 章 §4.7 R-24.7-d）：目标没有分配器（`PlatformSpec.has_alloc=false`；freestanding/
    /// wasm32/thumbv8m 无注入）时用 `alloc`/`free` 内建 → 编译错误（不等到链接期 undefined symbol）。
    /// 其余 `E-PLATFORM-*` 计划码仍未注册（各自发射点落地时再加；不登记未发射的码）。
    pub const PLATFORM_NO_ALLOC: &str = "E-PLATFORM-NO-ALLOC";

    /// GL-08（2027-01-01）：目标没有标准输出（`PlatformSpec.has_stdio=false`；freestanding/wasm32/
    /// thumbv8m）时用 `print` → 编译错误（不等到链接期 undefined `stdout`/`fwrite`）；`kprint`/
    /// `format_into` 不依赖 stdio；`format` 另受 has_alloc 门约束。其余 `E-PLATFORM-*` 仍为计划码。
    pub const PLATFORM_NO_STDIO: &str = "E-PLATFORM-NO-STDIO";

    /// GL-08（2027-01-02）：目标没有线程（`PlatformSpec.has_threads=false`；freestanding/wasm32/
    /// thumbv8m/UEFI）时用 `std::thread::*`（全限定调用形式）→ 编译错误（24 章 §4.7 R-24.7-d）。
    pub const PLATFORM_NO_THREADS: &str = "E-PLATFORM-NO-THREADS";

    /// GL-08（2027-01-02）：目标没有文件系统（`PlatformSpec.has_fs=false`；freestanding/wasm32/
    /// thumbv8m）时用 `std::fs::*`（全限定调用形式）→ 编译错误（24 章 §4.7 R-24.7-d）。
    pub const PLATFORM_NO_FS: &str = "E-PLATFORM-NO-FS";

    /// GL-08（2027-01-02）：目标没有时间能力（`PlatformSpec.has_time=false`；freestanding/wasm32/
    /// thumbv8m）时用 `std::time::*`（全限定调用形式）→ 编译错误（24 章 §4.7 R-24.7-d）。
    pub const PLATFORM_NO_TIME: &str = "E-PLATFORM-NO-TIME";

    /// GL-08（2027-01-02）：target 包能力声明比 triple 基底更宽（24 章 R-24.7-b；target.toml 只能
    /// 提供更窄声明）→ 编译错误（`lanc` 读取 `MAN_HOME/targets/<triple>/target.toml` 的 `has_*` 键）。
    pub const PLATFORM_SPEC_CONFLICT: &str = "E-PLATFORM-SPEC-CONFLICT";

    /// GL-04f（GAP-19 条件 2）：块尾表达式的值被丢弃——v1 所有块都是语句位（函数/闭包显式
    /// `return`；`if` 只能作语句），块尾非 `()`/`!` 视为静默丢弃值 → 报错。
    pub const BLOCK_TAIL: &str = "E-BLOCK-TAIL";
    pub const FORMAT_NEEDS_FORMAT: &str = "E-FORMAT-NEEDS-FORMAT";
    pub const FORMAT_MISUSE: &str = "E-FORMAT-MISUSE";
    /// `lanc doctor` 的检查码（L7p，14 章 §3.9.9）
    pub const DOCTOR_SELF: &str = "E-DOCTOR-SELF";
    /// `lanc doctor` 的检查码（L7p，14 章 §3.9.9）
    pub const DOCTOR_HOME: &str = "E-DOCTOR-HOME";
    /// `lanc doctor` 的检查码（L7p，14 章 §3.9.9）
    pub const DOCTOR_LLVM: &str = "E-DOCTOR-LLVM";
    /// `lanc doctor` 的检查码（L7p，14 章 §3.9.9）
    pub const DOCTOR_LLD: &str = "E-DOCTOR-LLD";
    /// `lanc doctor` 的检查码（L7p，14 章 §3.9.9）
    pub const DOCTOR_CLANG: &str = "E-DOCTOR-CLANG";
    /// `lanc doctor` 的检查码（L7p，14 章 §3.9.9）
    pub const DOCTOR_TARGET: &str = "E-DOCTOR-TARGET";
    /// `lanc doctor` 的检查码（L7p，14 章 §3.9.9）
    pub const DOCTOR_CACHE: &str = "E-DOCTOR-CACHE";
    /// `lanc doctor` 的检查码（L7p，14 章 §3.9.9）
    pub const DOCTOR_LSP: &str = "E-DOCTOR-LSP";
    /// `lanc doctor` 的检查码（L7p，14 章 §3.9.9）
    pub const DOCTOR_SMOKE: &str = "E-DOCTOR-SMOKE";
    /// `lanc doctor` 的检查码（L7p，14 章 §3.9.9）
    pub const DOCTOR_PKG: &str = "E-DOCTOR-PKG";
    /// 便携包的 manifest.json 与内容不一致（D16）
    pub const DOCTOR_MANIFEST: &str = "E-DOCTOR-MANIFEST";

    // ---- MIR 验证（L2）----
    pub const MIR_BAD_BLOCK: &str = "E-MIR-BLOCK";
    pub const MIR_BAD_LOCAL: &str = "E-MIR-LOCAL";
    pub const MIR_BAD_TYPE: &str = "E-MIR-TYPE";
    pub const MIR_TYPE_MISMATCH: &str = "E-MIR-MISMATCH";
    pub const MIR_NOT_LIVE: &str = "E-MIR-NOT-LIVE";
    pub const MIR_DUP_TARGET: &str = "E-MIR-DUP-TARGET";
    pub const MIR_SWITCH_NOT_INT: &str = "E-MIR-SWITCH-NOT-INT";
    pub const MIR_DOUBLE_LIVE: &str = "E-MIR-DOUBLE-LIVE";
    pub const MIR_DEAD_NOT_LIVE: &str = "E-MIR-DEAD-NOT-LIVE";
    /// GL-04a：`Statement::Drop` 的目标类型不需要析构（`Copy`/无堆资源）
    pub const MIR_BAD_DROP: &str = "E-MIR-DROP";
    /// GL-04a：`drop(v)` 的实参类型不允许析构（Copy/无堆资源）
    pub const DROP_COPY: &str = "E-DROP-COPY";
    /// GL-04a：`drop(v)` 需要 owned 局部，不能 drop 引用/临时
    pub const DROP_REF: &str = "E-DROP-REF";
    /// GL-04a：`Cap`/MMIO 不能按值析构
    pub const DROP_CAP: &str = "E-DROP-CAP";
    /// GL-04a：drop 后使用
    pub const USE_AFTER_MOVE: &str = "E-USE-AFTER-MOVE";
    /// GL-04a：重复 drop
    pub const DOUBLE_DROP: &str = "E-DOUBLE-DROP";
    /// GAP-03 新批 R4（2026-12-20）：从引用/解引用后移出（或释放）owned 值（`*r`、`h.s` 经 `&H`/`&mut H`、
    /// `match *e`、`vec_push(v, r.s)`、`string_free(r.s)`、`vec_free(r.v)`、`box_take(r.b)`、`*p` 裸指针）——
    /// 引用/裸指针/`Box` 解引用不拥有该值；搬走/释放会让所有者与接收方重复析构（Rust E0507 语义；旧代码 `--run` 实测 exit 116）。
    pub const MOVE_OUT_OF_REF: &str = "E-MOVE-OUT-OF-REF";

    /// GL-04b：单态化预算超限（每 crate 实例数/单泛型实例数/IR 体量；06 §3.4.3、D26）。
    pub const MONO_BUDGET: &str = "E-MONO-BUDGET";
    /// GL-04b：类型实参不满足泛型约束（v1 内建 Copy/Send/Sync；06 §3.4.3/23 章）。
    pub const TRAIT_BOUND: &str = "E-TRAIT-BOUND";

    /// 已实现的全部码（契约测试用）。
    pub const ALL: &[&str] = &[
        UNEXPECTED_CHAR,
        UNTERMINATED_STR,
        UNTERMINATED_CHAR,
        BAD_ESCAPE,
        BAD_NUMBER,
        EMPTY_CHAR,
        UNTERMINATED_COMMENT,
        EXPECTED_TOKEN,
        EXPECTED_ITEM,
        EXPECTED_TYPE,
        EXPECTED_EXPR,
        ASM_CONSTRAINT,
        ASM_PLACEHOLDER,
        PARSE_SEMI,
        NEST_DEPTH,
        INDEX_OUT_OF_BOUNDS,
        DUPLICATE_ITEM,
        BAD_USE_PATH,
        LIB_NOT_FOUND,
        UNKNOWN_TYPE,
        UNDEFINED_NAME,
        NOT_CALLABLE,
        TYPE_MISMATCH,
        LITERAL_RANGE,
        INFER_AMBIGUOUS,
        WRONG_ARITY,
        MISSING_RETURN,
        MISSING_TYPE,
        UNUSED_RESULT,
        UNSUPPORTED,
        TRAIT_METHOD_MISSING,
        METHOD_NOT_FOUND,
        DYN_NOT_OBJECT_SAFE,
        FIELD_UNKNOWN,
        ASSIGN_IMMUTABLE,
        NOT_A_PLACE,
        VARIANT_UNKNOWN,
        MATCH_NON_EXHAUSTIVE,
        MIR_BAD_BLOCK,
        MIR_BAD_LOCAL,
        MIR_BAD_TYPE,
        MIR_TYPE_MISMATCH,
        MIR_NOT_LIVE,
        MIR_DUP_TARGET,
        MIR_SWITCH_NOT_INT,
        MIR_DOUBLE_LIVE,
        MIR_DEAD_NOT_LIVE,
        MIR_BAD_DROP,
        DROP_COPY,
        DROP_REF,
        DROP_CAP,
        USE_AFTER_MOVE,
        DOUBLE_DROP,
        MOVE_OUT_OF_REF,
        MONO_BUDGET,
        TRAIT_BOUND,
        ATTR_UNKNOWN,
        ATTR_VALUE,
        UNSAFE_REQUIRED,
        SHADOW_WITHOUT_OVERRIDE,
        OVERRIDE_WITHOUT_BASE,
        ITEM_INTERNAL,
        BORROW_CONFLICT,
        BORROW_ESCAPE,
        UNINIT_USE,
        CAP_FORGE,
        CAP_COPY,
        CAST_INVALID,
        DOMAIN_VIOLATION,
        NO_PANIC_HANDLER,
        REF_ARITH,
        PANIC_HANDLER_RET,
        ISR_RET,
        ISR_REF_SIGNATURE,
        ISR_ALLOC,
        ISR_STATIC_MUT,
        STATIC_NOT_SYNC,
        ISR_REASON,
        ISR_TARGET,
        ISR_BLOCKING,
        ISR_CS,
        ISR_INDIRECT,
        ISR_EXTERN,
        CS_EFFECT,
        ASM_OPTION,
        ATTR_UNSUPPORTED,
        ASSERT_FAILED,
        UNUSED_VARIABLE,
        DEPRECATED,
        MUST_USE,
        FORMAT_TYPE,
        FORMAT_NEEDS_FORMAT,
        FORMAT_MISUSE,
        // L7p：`lanc doctor` 的工具级码（14 章 §3.9.9）
        DOCTOR_SELF,
        DOCTOR_HOME,
        DOCTOR_LLVM,
        DOCTOR_LLD,
        DOCTOR_CLANG,
        DOCTOR_TARGET,
        DOCTOR_CACHE,
        DOCTOR_LSP,
        DOCTOR_SMOKE,
        DOCTOR_PKG,
        DOCTOR_MANIFEST,
        PLATFORM_STD_UNAVAILABLE,
        PLATFORM_NO_ALLOC,
        PLATFORM_NO_STDIO,
        PLATFORM_NO_THREADS,
        PLATFORM_NO_FS,
        PLATFORM_NO_TIME,
        PLATFORM_SPEC_CONFLICT,
        BLOCK_TAIL,
    ];
}
