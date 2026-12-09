//! 诊断：前端产出的唯一「错误表示」。
//!
//! 三条出口（终端 / `--json` / LSP）共用这一份结构，谁都不许自己拼字符串。

use crate::span::Span;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Severity {
    Error,
    Warning,
    Note,
    Help,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Note => "note",
            Severity::Help => "help",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// 稳定编码，如 `"E0003"`。**这是对外契约**，改动等于破坏性变更。
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    pub span: Span,
    /// 可行动的修复建议。
    pub help: Option<String>,
}

impl Diagnostic {
    pub fn error(code: &'static str, span: Span, message: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Error,
            message: message.into(),
            span,
            help: None,
        }
    }

    pub fn warning(code: &'static str, span: Span, message: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Warning,
            message: message.into(),
            span,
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

/// 诊断编码表，与 `docs/spec/syntax-v0.1.md` §9.1 一一对应。
pub mod codes {
    /// 非法字符
    pub const ILLEGAL_CHAR: &str = "E0001";
    /// 字符串未闭合
    pub const UNTERMINATED_STRING: &str = "E0002";
    /// `@` 出现在字符串之外 / 非法转义
    pub const AT_OUTSIDE_STRING: &str = "E0003";
    /// 使用了保留字
    pub const RESERVED_WORD: &str = "E0004";
    /// 数值字面量非法（溢出、缺数字）
    pub const BAD_NUMBER: &str = "E0014";
    /// 内存预算写法非法（缺单位、未知单位、溢出）
    pub const BAD_BUDGET: &str = "E0015";
    /// 未预期的 token
    pub const UNEXPECTED_TOKEN: &str = "E0010";
    /// 缺少闭合符号（`)` / `{` / `}`）
    pub const MISSING_DELIMITER: &str = "E0011";
    /// 缺少换行（Man 用换行分隔语句）
    pub const MISSING_NEWLINE: &str = "E0012";
    /// 未知的类型名
    pub const UNKNOWN_TYPE: &str = "E0109";
    /// 未定义的标识符 / 函数
    pub const UNDEFINED: &str = "E0101";
    /// 类型不匹配
    pub const TYPE_MISMATCH: &str = "E0102";
    /// 对不可变变量赋值
    pub const NOT_MUTABLE: &str = "E0103";
    /// 实参个数与函数签名不符
    pub const ARITY: &str = "E0104";
    /// 同一作用域重复定义
    pub const DUPLICATE_DEF: &str = "E0105";
    /// `@` 插值变量未定义
    pub const INTERP_UNDEFINED: &str = "E0107";
    /// 峰值内存已达到预算的 80%
    pub const MEM_NEAR_BUDGET: &str = "W0201";
    /// 峰值内存超出预算
    pub const MEM_OVER_BUDGET: &str = "W0202";
    /// 递归导致峰值无法静态界定
    pub const MEM_UNBOUNDED: &str = "W0203";
    /// 代码生成尚未支持这个构造
    pub const CODEGEN_UNSUPPORTED: &str = "E0300";
    /// `budget` 重复声明
    pub const DUPLICATE_BUDGET: &str = "E0108";
    /// `budget` 位置非法（必须在所有 fn 和语句之前）
    pub const BUDGET_POSITION: &str = "E0112";
    /// 函数缺少 return
    pub const MISSING_RETURN: &str = "E0106";
    /// 有 `fn main` 时又出现了顶层语句
    pub const TOP_LEVEL_STMT: &str = "E0110";
    /// `break` / `continue` 不在循环里
    pub const LOOP_CONTROL_OUTSIDE: &str = "E0113";
    /// `fn main` 的签名非法
    pub const BAD_MAIN: &str = "E0114";
    /// 危险操作必须在 `unsafe` 块内
    pub const POINTER_NOT_SAFE: &str = "E0401";
    /// 高危指针操作必须写在最外层 `unsafe`
    pub const HIGH_RISK_OUTER: &str = "E0402";
    /// 不能取临时值的地址
    pub const NOT_ADDRESSABLE: &str = "E0403";
    /// `null` 只能用在指针上下文
    pub const NULL_CONTEXT: &str = "E0404";
    /// 对 `*void` 解引用
    pub const VOID_DEREF: &str = "E0405";
    /// 非法的指针运算
    pub const BAD_PTR_ARITH: &str = "E0406";
    /// v0.2 只支持单层指针
    pub const MULTI_LEVEL_PTR: &str = "E0407";
    /// 结构体字段重复
    pub const DUPLICATE_FIELD: &str = "E0501";
    /// 结构体递归包含自己
    pub const RECURSIVE_STRUCT: &str = "E0502";
    /// 结构体名与已有名字冲突
    pub const DUPLICATE_STRUCT: &str = "E0503";
    /// 构造时实参个数不对
    pub const STRUCT_ARITY: &str = "E0504";
    /// 字段不存在
    pub const NO_SUCH_FIELD: &str = "E0505";
    /// 对非结构体取字段
    pub const NOT_A_STRUCT: &str = "E0506";
    /// `volatile` 块必须写在 unsafe 内
    pub const VOLATILE_NOT_SAFE: &str = "E0601";
    /// `volatile` 块里没有任何指针访问（空转提醒）
    pub const VOLATILE_IDLE: &str = "E0602";

    /// **所有已实现的诊断码**。
    ///
    /// 这张表是契约的一部分：`tests/contract.rs` 会拿它和
    /// `docs/spec/syntax-v0.1.md` §9.1 的表格做双向比对——
    /// 少登记一个码、或者文档里写了但没实现，测试都会失败。
    pub const ALL: &[&str] = &[
        ILLEGAL_CHAR,
        UNTERMINATED_STRING,
        AT_OUTSIDE_STRING,
        RESERVED_WORD,
        UNEXPECTED_TOKEN,
        MISSING_DELIMITER,
        MISSING_NEWLINE,
        BAD_NUMBER,
        BAD_BUDGET,
        UNDEFINED,
        TYPE_MISMATCH,
        NOT_MUTABLE,
        ARITY,
        DUPLICATE_DEF,
        MISSING_RETURN,
        INTERP_UNDEFINED,
        DUPLICATE_BUDGET,
        BUDGET_POSITION,
        UNKNOWN_TYPE,
        TOP_LEVEL_STMT,
        LOOP_CONTROL_OUTSIDE,
        BAD_MAIN,
        MEM_NEAR_BUDGET,
        MEM_OVER_BUDGET,
        MEM_UNBOUNDED,
        CODEGEN_UNSUPPORTED,
        MULTI_LEVEL_PTR,
        DUPLICATE_FIELD,
        DUPLICATE_STRUCT,
        VOLATILE_NOT_SAFE,
    ];

    /// 文档里写了、但**还没实现**的码。这是有意的空白，不是遗漏。
    pub const PLANNED: &[&str] = &[
        "E0201", // --strict-budget 下的硬错误（CLI 开关还没做）
        "W0301", // 未使用的变量
        "W0302", // print(...) 建议去掉括号
        POINTER_NOT_SAFE,
        HIGH_RISK_OUTER,
        NOT_ADDRESSABLE,
        NULL_CONTEXT,
        VOID_DEREF,
        BAD_PTR_ARITH,
        RECURSIVE_STRUCT,
        STRUCT_ARITY,
        NO_SUCH_FIELD,
        NOT_A_STRUCT,
        VOLATILE_IDLE,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_chains() {
        let d =
            Diagnostic::error(codes::ILLEGAL_CHAR, Span::new(0, 1), "坏字符").with_help("删掉它");
        assert!(d.is_error());
        assert_eq!(d.help.as_deref(), Some("删掉它"));
        assert_eq!(severity_text(&d), "error");
    }

    fn severity_text(d: &Diagnostic) -> &'static str {
        d.severity.as_str()
    }
}
