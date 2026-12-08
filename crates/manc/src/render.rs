//! 诊断与报告的文本渲染。
//!
//! 只做「把结构变成字符串」，不做任何语义判断——判断在 sema，这里只负责好看且可读。

use man_frontend::{Diagnostic, SourceFile};
use man_sema::mem::MemReport;

/// 渲染一条诊断，带源码上下文与 caret 定位。
///
/// ```text
/// examples/x.man:3:11: error[E0101]: 未定义的标识符 `naem`
///    |
///  3 |     print "hi, @naem"
///    |               ^^^^^^
///    = help: 检查拼写
/// ```
pub fn diagnostic(source: &SourceFile, diag: &Diagnostic) -> String {
    let (line, col) = source.line_col(diag.span.start);
    let mut out = String::new();

    out.push_str(&format!(
        "{}:{}:{}: {}[{}]: {}\n",
        source.name,
        line,
        col,
        diag.severity.as_str(),
        diag.code,
        diag.message
    ));

    let text = source.line_text(line);
    if !text.is_empty() {
        let line_start = source.line_start_offset(line).unwrap_or(0) as usize;
        let line_end = line_start + text.len();

        // 跨行的 span 只画第一行，别把整块源码都铺出来
        let span_start = (diag.span.start as usize).clamp(line_start, line_end);
        let span_end = (diag.span.end as usize).clamp(span_start, line_end);
        let caret_len = source.text[span_start..span_end].chars().count().max(1);

        let gutter = format!("{line:>3}");
        let pad = " ".repeat((col as usize).saturating_sub(1));

        out.push_str("   |\n");
        out.push_str(&format!("{gutter} | {text}\n"));
        out.push_str(&format!("   | {pad}{}\n", "^".repeat(caret_len)));
    }

    if let Some(help) = &diag.help {
        out.push_str(&format!("   = help: {help}\n"));
    }

    out
}

/// 收尾摘要。
pub fn summary(errors: usize, warnings: usize) -> String {
    if errors > 0 {
        format!("error: {errors} 个错误，{warnings} 个警告")
    } else {
        format!("warning: {warnings} 个警告")
    }
}

/// 渲染 `--mem-report` 的表格（写 stderr）。
pub fn mem_report(report: &MemReport) -> String {
    let mut rows: Vec<[String; 5]> = Vec::new();
    for f in &report.functions {
        rows.push([
            f.name.clone(),
            format!("{}B", f.frame),
            if f.peak.is_some() {
                f.depth.to_string()
            } else {
                "-".to_string()
            },
            f.peak
                .map(|p| format!("{p}B"))
                .unwrap_or_else(|| "unbounded".to_string()),
            if f.callees.is_empty() {
                "-".to_string()
            } else {
                f.callees.join(", ")
            },
        ]);
    }

    let headers = ["function", "frame", "depth", "peak", "calls"];
    let mut widths = [0usize; 5];
    for (i, h) in headers.iter().enumerate() {
        widths[i] = h.len();
    }
    for row in &rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(cell.chars().count());
        }
    }

    let mut out = String::new();
    out.push_str(&format!(
        "{:<w0$}  {:>w1$}  {:>w2$}  {:>w3$}  {}\n",
        headers[0],
        headers[1],
        headers[2],
        headers[3],
        headers[4],
        w0 = widths[0],
        w1 = widths[1],
        w2 = widths[2],
        w3 = widths[3],
    ));

    for row in &rows {
        out.push_str(&format!(
            "{:<w0$}  {:>w1$}  {:>w2$}  {:>w3$}  {}\n",
            row[0],
            row[1],
            row[2],
            row[3],
            row[4],
            w0 = widths[0],
            w1 = widths[1],
            w2 = widths[2],
            w3 = widths[3],
        ));
    }

    out.push_str(&"─".repeat(widths.iter().sum::<usize>() + 8));
    out.push('\n');

    let peak_text = match report.peak {
        Some(p) => format!("{p}B"),
        None => "unbounded".to_string(),
    };
    let budget_text = match report.budget {
        Some(b) => format!("budget {}", human_bytes(b)),
        None => "no budget".to_string(),
    };
    let percent = match (report.peak, report.budget) {
        (Some(p), Some(b)) if b > 0 => format!("({:.1}%)", p as f64 * 100.0 / b as f64),
        _ => String::new(),
    };

    out.push_str(&format!(
        "peak stack   {peak_text}  /  {budget_text}  {percent}\n"
    ));
    out.push_str(&format!(
        "static data  {}B  (rodata)\n",
        report.static_bytes
    ));

    let unbounded = report.unbounded();
    out.push_str(&format!(
        "recursive    {}\n",
        if unbounded.is_empty() {
            "none".to_string()
        } else {
            unbounded.join(", ")
        }
    ));
    out.push_str(&format!("verdict      {}\n", report.verdict.as_str()));

    out
}

/// 8000 → `8KB`；8192 → `8KiB`；其他按字节显示。
fn human_bytes(bytes: u64) -> String {
    if bytes >= 1024 && bytes % 1024 == 0 {
        format!("{}KiB", bytes / 1024)
    } else if bytes >= 1000 && bytes % 1000 == 0 {
        format!("{}KB", bytes / 1000)
    } else {
        format!("{bytes}B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_bytes_prefers_exact_units() {
        assert_eq!(human_bytes(8000), "8KB");
        assert_eq!(human_bytes(8192), "8KiB");
        assert_eq!(human_bytes(1000), "1KB");
        assert_eq!(human_bytes(999), "999B");
    }

    #[test]
    fn summary_counts() {
        assert_eq!(summary(2, 1), "error: 2 个错误，1 个警告");
        assert_eq!(summary(0, 3), "warning: 3 个警告");
    }

    #[test]
    fn diagnostic_has_caret() {
        use man_frontend::Diagnostic;
        let source = SourceFile::new("t.man", "print nope\n");
        let diag = Diagnostic::error(
            "E0101",
            man_frontend::Span::new(6, 10),
            "未定义的标识符 `nope`",
        );
        let text = diagnostic(&source, &diag);

        assert!(text.contains("t.man:1:7: error[E0101]"));
        assert!(text.contains(" 1 | print nope"));
        assert!(text.contains("^^^^"));
    }
}
