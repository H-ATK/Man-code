//! 契约测试：**代码里的诊断码** 与 **规范文档 §9.1 的表格** 必须双向一致。
//!
//! 为什么需要这条：诊断码是对外 API。加了新码忘了写文档，
//! 用户在文档里查不到；文档里写了却没实现，用户按文档排查会扑空。
//! 自举时这套码会被抄进 Man 实现，所以现在就要钉死。

use std::collections::BTreeSet;

use man_frontend::codes;

/// 从规范文档的诊断码表里抽出所有码（只认 `| E... |` / `| W... |` 开头的表格行）。
///
/// 文档从 v0.2 起分散在多个文件：主规范 + 各特性草案。
/// 任何一个文件里出现过的码都算「已文档化」。
fn documented_codes() -> BTreeSet<String> {
    let docs = [
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/spec/syntax-v0.1.md"
        ),
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/spec/pointers-v0.2-draft.md"
        ),
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/spec/structs-v0.3-draft.md"
        ),
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/spec/volatile-v0.5-draft.md"
        ),
    ];

    let mut found = BTreeSet::new();

    for path in docs {
        let text = std::fs::read_to_string(path).expect("读不到规范文档");
        for line in text.lines() {
            let trimmed = line.trim();
            if !trimmed.starts_with("| E") && !trimmed.starts_with("| W") {
                continue;
            }
            let Some(cell) = trimmed.trim_start_matches('|').split('|').next() else {
                continue;
            };
            let code = cell.trim();
            if code.len() == 5 && (code.starts_with('E') || code.starts_with('W')) {
                found.insert(code.to_string());
            }
        }
    }

    found
}

#[test]
fn the_spec_actually_has_a_code_table() {
    // 防止提取逻辑静默失效：表格至少有十几个码
    let doc = documented_codes();
    assert!(doc.len() >= 15, "只从文档里抽到 {} 个码", doc.len());
}

#[test]
fn every_implemented_code_is_documented() {
    let doc = documented_codes();
    for code in codes::ALL {
        assert!(
            doc.contains(*code),
            "诊断码 `{code}` 已经实现，但没写进规范 §9.1"
        );
    }
}

#[test]
fn every_documented_code_is_implemented_or_planned() {
    let doc = documented_codes();
    let implemented: BTreeSet<&str> = codes::ALL.iter().copied().collect();
    let planned: BTreeSet<&str> = codes::PLANNED.iter().copied().collect();

    for code in &doc {
        assert!(
            implemented.contains(code.as_str()) || planned.contains(code.as_str()),
            "文档里有 `{code}`，但既没实现、也没登记进 PLANNED"
        );
    }
}

#[test]
fn code_registry_is_well_formed() {
    let all: BTreeSet<&str> = codes::ALL.iter().copied().collect();
    assert_eq!(all.len(), codes::ALL.len(), "ALL 里有重复的码");

    for code in codes::PLANNED {
        assert!(!all.contains(code), "`{code}` 既在 ALL 又在 PLANNED");
    }

    for code in codes::ALL.iter().chain(codes::PLANNED.iter()) {
        assert_eq!(code.len(), 5, "诊断码必须是 5 个字符：`{code}`");
        assert!(
            code.starts_with('E') || code.starts_with('W'),
            "诊断码必须以 E 或 W 开头：`{code}`"
        );
    }
}
