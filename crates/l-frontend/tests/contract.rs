//! 契约测试：诊断码表 ↔ 文档表格必须**双向一致**。
//!
//! 从 Man 继承的做法（L0 测试策略 §5）。为什么需要：
//! 文档和代码漂移是最常见的"慢性病"——加了码忘写文档，
//! 或者文档写了却从没实现。

use std::collections::BTreeSet;

use l_frontend::codes;

/// 从 `docs/l*/diagnostics.md` 里抽表格第一列的码。
///
/// 码表随阶段增加（L1 词法/语法、L2 名字解析……），
/// 所以扫描"所有阶段的诊断文档"，不是只看一个文件。
fn documented_codes() -> BTreeSet<String> {
    let docs = [
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/l1/diagnostics.md"),
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/l2/diagnostics.md"),
        // L7p：lanc doctor 的工具级码（14 章 §3.9.9）
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/l6/diagnostics.md"),
    ];

    let mut found = BTreeSet::new();
    for path in docs {
        let text = std::fs::read_to_string(path).expect("读不到诊断文档");
        for line in text.lines() {
            let trimmed = line.trim();
            // `E-` 是错误，`W-` 是警告（L2.5 起：W-UNUSED-VARIABLE）
            if !trimmed.starts_with("| E-") && !trimmed.starts_with("| W-") {
                continue;
            }
            let Some(cell) = trimmed.trim_start_matches('|').split('|').next() else {
                continue;
            };
            let code = cell.trim();
            if code.starts_with("E-") || code.starts_with("W-") {
                found.insert(code.to_string());
            }
        }
    }
    found
}

#[test]
fn the_doc_actually_has_a_table() {
    let doc = documented_codes();
    assert!(
        doc.len() >= 10,
        "只抽到 {} 个码，提取逻辑可能坏了",
        doc.len()
    );
}

#[test]
fn every_implemented_code_is_documented() {
    let doc = documented_codes();
    let mut missing: Vec<&str> = Vec::new();
    for code in codes::ALL {
        if !doc.contains(*code) {
            missing.push(code);
        }
    }
    assert!(
        missing.is_empty(),
        "这些码实现了但没写进 docs/l1/diagnostics.md: {missing:?}"
    );
}

#[test]
fn every_documented_code_is_implemented() {
    let doc = documented_codes();
    let implemented: BTreeSet<String> = codes::ALL.iter().map(|c| c.to_string()).collect();
    let extra: Vec<&String> = doc.difference(&implemented).collect();
    assert!(extra.is_empty(), "这些码写进了文档但代码里没有: {extra:?}");
}

#[test]
fn no_duplicate_codes() {
    let mut seen = BTreeSet::new();
    for code in codes::ALL {
        assert!(seen.insert(*code), "诊断码重复: {code}");
    }
}

#[test]
fn keywords_match_the_spec_count() {
    // 规划 §7.2：关键字 ≤40；**已实现 27**（KP-01..27）。
    // 03 章还列了 `self`/`Self`（KP-28/29，D19 待评审），它们**尚未进 lexer**。
    use l_frontend::token::KEYWORDS;
    assert_eq!(KEYWORDS.len(), 27, "已实现关键字数量变了，要同步 03/18 章");
    assert!(KEYWORDS.len() <= 40, "超出关键字预算");
}

/// 关键字**不只是数量**：27 个名字与顺序必须是 03 章 KP-01..27。
/// `self`/`Self` 是 D19 的计划关键字（29 条口径），在 D19 落地前不许进 lexer。
#[test]
fn implemented_keywords_match_kp01_to_kp27() {
    use l_frontend::token::KEYWORDS;
    let expected = [
        "let", "mut", "fn", "return", "if", "else", "while", "for", "in", "loop", "break",
        "continue", "struct", "enum", "match", "impl", "trait", "use", "mod", "const", "static",
        "unsafe", "extern", "asm", "as", "true", "false",
    ];
    let actual: Vec<&str> = KEYWORDS.iter().map(|(name, _)| *name).collect();
    assert_eq!(actual, expected, "关键字表与 03 章 KP-01..27 不一致");
    assert!(
        !actual.contains(&"self"),
        "D19 未落地前 `self` 不能进 lexer"
    );
    assert!(
        !actual.contains(&"Self"),
        "D19 未落地前 `Self` 不能进 lexer"
    );
    assert_eq!(actual.len() + 2, 29, "03 章口径：27 已实现 + 2 计划 = 29");
}
