//! 把 Man 的诊断转换成 LSP 的 `Diagnostic`。
//!
//! **这里有个必须踩准的坑**：Man 的 span 是 **UTF-8 字节偏移**，
//! 而 LSP 的 `Position.character` 是 **UTF-16 code unit**。
//!
//! 对 ASCII 两者一样，对中文（1 个字符 = 3 字节 = 1 个 UTF-16 单元）就差 3 倍，
//! 对 emoji（1 个字符 = 4 字节 = 2 个 UTF-16 单元）连“单元数”都不是 1。
//! 转换错了，编辑器的波浪线就会飘到隔壁字符上。

use man_frontend::{Diagnostic, Severity};
use serde_json::{json, Value};

/// 字节偏移 → `(行, UTF-16 列)`，都从 0 开始（LSP 的约定）。
///
/// 偏移落在多字节字符中间时向下取整到字符边界，绝不 panic。
pub fn position_of(text: &str, offset: usize) -> (u32, u32) {
    let offset = floor_boundary(text, offset.min(text.len()));

    let mut line = 0u32;
    let mut line_start = 0usize;
    for (index, byte) in text.as_bytes().iter().enumerate().take(offset) {
        if *byte == b'\n' {
            line += 1;
            line_start = index + 1;
        }
    }

    let character = text[line_start..offset].encode_utf16().count() as u32;
    (line, character)
}

fn floor_boundary(text: &str, mut offset: usize) -> usize {
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// LSP 的 severity：1=Error 2=Warning 3=Information 4=Hint。
fn severity_code(severity: Severity) -> u32 {
    match severity {
        Severity::Error => 1,
        Severity::Warning => 2,
        Severity::Note => 3,
        Severity::Help => 4,
    }
}

/// 单条诊断 → LSP Diagnostic 的 JSON 形态。
pub fn to_lsp_diagnostic(text: &str, diag: &Diagnostic) -> Value {
    let (start_line, start_char) = position_of(text, diag.span.start as usize);
    let (end_line, end_char) = position_of(text, diag.span.end as usize);

    // LSP 没有 help 字段，把建议拼进 message，别让用户丢掉可行动的提示
    let message = match &diag.help {
        Some(help) => format!("{}\n{}", diag.message, help),
        None => diag.message.clone(),
    };

    json!({
        "range": {
            "start": { "line": start_line, "character": start_char },
            "end": { "line": end_line, "character": end_char },
        },
        "severity": severity_code(diag.severity),
        "code": diag.code,
        "source": "man",
        "message": message,
    })
}

pub fn to_lsp_diagnostics(text: &str, diags: &[Diagnostic]) -> Vec<Value> {
    diags
        .iter()
        .map(|diag| to_lsp_diagnostic(text, diag))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use man_frontend::Span;

    #[test]
    fn ascii_positions() {
        let text = "let a = 1\nprint b\n";
        assert_eq!(position_of(text, 0), (0, 0));
        assert_eq!(position_of(text, 6), (0, 6));
        // 第二行开头
        assert_eq!(position_of(text, 10), (1, 0));
        // `b` 的位置
        assert_eq!(position_of(text, 16), (1, 6));
    }

    #[test]
    fn chinese_counts_as_one_utf16_unit() {
        // “中文” = 6 字节，2 个字符 = 2 个 UTF-16 单元
        let text = "\"中文\" x";
        assert_eq!(position_of(text, 0), (0, 0));
        assert_eq!(position_of(text, 1), (0, 1)); // 左引号之后
        assert_eq!(position_of(text, 4), (0, 2)); // “中”之后
        assert_eq!(position_of(text, 7), (0, 3)); // “文”之后
        assert_eq!(position_of(text, 8), (0, 4)); // 右引号之后
    }

    #[test]
    fn emoji_counts_as_two_utf16_units() {
        // 😀 是 4 字节、1 个 char、2 个 UTF-16 单元
        let text = "😀ab";
        assert_eq!(position_of(text, 4), (0, 2));
        assert_eq!(position_of(text, 5), (0, 3));
    }

    #[test]
    fn offset_inside_a_character_is_floored() {
        let text = "中文";
        // 落在“中”的内部字节，应该退到字符起点
        assert_eq!(position_of(text, 1), (0, 0));
        assert_eq!(position_of(text, 2), (0, 0));
    }

    #[test]
    fn out_of_range_offset_is_clamped() {
        let text = "abc";
        assert_eq!(position_of(text, 999), (0, 3));
    }

    #[test]
    fn diagnostic_json_shape() {
        let text = "print nope\n";
        let diag = Diagnostic::error("E0101", Span::new(6, 10), "未定义的标识符 `nope`")
            .with_help("先 let 出来");

        let value = to_lsp_diagnostic(text, &diag);
        assert_eq!(value["severity"], 1);
        assert_eq!(value["code"], "E0101");
        assert_eq!(value["source"], "man");
        assert_eq!(value["range"]["start"]["line"], 0);
        assert_eq!(value["range"]["start"]["character"], 6);
        assert_eq!(value["range"]["end"]["character"], 10);
        assert!(value["message"].as_str().unwrap().contains("先 let 出来"));
    }

    #[test]
    fn warning_severity_is_two() {
        let text = "x";
        let diag = Diagnostic::warning("W0203", Span::new(0, 1), "递归");
        assert_eq!(to_lsp_diagnostic(text, &diag)["severity"], 2);
    }
}
