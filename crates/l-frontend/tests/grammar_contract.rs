//! GAP-25（第 169–170 轮）：机器可读文法 + 唯一判定规则的契约测试。
//!
//! 输入：`docs/spec/man-grammar.ebnf`（EBNF，规则闭包 + 关键字覆盖）与
//! `docs/spec/grammar-decisions.json`（歧义/优先级判定规则，JSON）。
//! 本测试只验证结构契约（规则引用闭合、关键字覆盖、判定表字段/关键优先级），
//! 不代替 parser 的行为测试；语义层/运行级 conformance 仍在 lanc 的测试里。

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

const TERMINALS: &[&str] = &["Ident", "INT", "FLOAT", "STR", "CHAR", "NL", "EOF"];
const CONTEXT_WORDS: &[&str] = &[
    "self",
    "dyn",
    "unchecked",
    "clobber",
    "options",
    "out",
    "inout",
    "lateout",
    // GL-11a R8：布局内建（上下文内建词，不是 lexer 关键字；BI-12/13/14）
    "size_of",
    "align_of",
    "offset_of",
];
const DEAD_KEYWORDS: &[&str] = &["mod"];

fn spec_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("docs")
        .join("spec")
        .join(name)
}

/// 去掉 `(* ... *)` 块注释（本文件注释不嵌套）。
fn strip_comments(src: &str) -> String {
    let mut out = String::new();
    let mut rest = src;
    while let Some(start) = rest.find("(*") {
        out.push_str(&rest[..start]);
        match rest[start + 2..].find("*)") {
            Some(end) => rest = &rest[start + 2 + end + 2..],
            None => panic!("grammar 块注释未闭合"),
        }
    }
    out.push_str(rest);
    out
}

/// 取出所有双引号字符串（不要求转义处理；本文法没有字符串内转义）。
fn quoted_tokens(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = src.chars();
    while let Some(c) = chars.next() {
        if c == '"' {
            let mut token = String::new();
            for c in chars.by_ref() {
                if c == '"' {
                    break;
                }
                token.push(c);
            }
            out.push(token);
        }
    }
    out
}

/// 取 RHS 中裸标识符（跳过双引号）——全是规则引用/终结符；小写裸词视为错误。
fn bare_identifiers(rhs: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let chars: Vec<char> = rhs.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '"' {
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                i += 1;
            }
            i += 1;
            continue;
        }
        if chars[i].is_ascii_alphabetic() || chars[i] == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            assert!(
                word.chars().next().is_some_and(|c| c.is_ascii_uppercase()),
                "文法 RHS 出现小写裸词 `{word}`（关键字必须加引号；规则/终结符应大写）：{rhs}"
            );
            out.insert(word);
            continue;
        }
        i += 1;
    }
    out
}

fn read_grammar() -> (
    BTreeMap<String, String>,
    BTreeSet<String>,
    Vec<String>,
    String,
) {
    let path = spec_path("man-grammar.ebnf");
    let src = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("读不到机器可读文法 {}：{e}", path.display()));
    let stripped = strip_comments(&src);
    let mut rules: BTreeMap<String, String> = BTreeMap::new();
    let mut all_refs: BTreeSet<String> = BTreeSet::new();
    for (no, raw) in stripped.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let eq = line
            .find('=')
            .unwrap_or_else(|| panic!("文法第 {} 行不是 `Name = ... ;`：{line}", no + 1));
        let lhs = line[..eq].trim();
        assert!(
            lhs.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                && lhs.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
            "文法第 {} 行 LHS 不是规则名：{lhs}",
            no + 1
        );
        let rhs = line[eq + 1..].trim();
        assert!(rhs.ends_with(';'), "文法规则 `{lhs}` 未以 `;` 结束：{rhs}");
        let rhs = rhs[..rhs.len() - 1].trim();
        assert!(
            rules.insert(lhs.to_string(), rhs.to_string()).is_none(),
            "规则 `{lhs}` 重复定义"
        );
        all_refs.extend(bare_identifiers(rhs));
    }
    let quoted = quoted_tokens(&stripped);
    (rules, all_refs, quoted, stripped)
}

#[test]
fn grammar_is_closed_and_covers_keywords() {
    let (rules, refs, quoted, _) = read_grammar();
    assert!(!rules.is_empty(), "机器可读文法为空");
    assert!(
        rules.contains_key("CompilationUnit"),
        "缺少根规则 CompilationUnit"
    );

    // 规则引用闭合：每个裸大写标识符要么是终结符，要么是已定义规则。
    for r in &refs {
        if TERMINALS.contains(&r.as_str()) {
            continue;
        }
        assert!(rules.contains_key(r), "文法引用了未定义的非终结符 `{r}`");
    }

    // 关键字覆盖：KEYWORDS 中的保留字都必须在语法中出现（死关键字除外）。
    let keywords: BTreeSet<&str> = l_frontend::token::KEYWORDS
        .iter()
        .map(|(k, _)| *k)
        .collect();
    let used: BTreeSet<&str> = quoted
        .iter()
        .map(|s| s.as_str())
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
        .collect();
    for w in &used {
        assert!(
            keywords.contains(w) || CONTEXT_WORDS.contains(w),
            "文法引号里出现未知小写词 `{w}`（既不是关键字也不是登记上下文词）"
        );
        assert!(
            !DEAD_KEYWORDS.contains(w),
            "死关键字 `{w}` 不应出现在产生式中；当前无产生式"
        );
    }
    let missing: Vec<&&str> = keywords
        .iter()
        .filter(|k| !DEAD_KEYWORDS.contains(k) && !used.contains(*k))
        .collect();
    assert!(
        missing.is_empty(),
        "KEYWORDS 中这些关键字未出现在机器可读文法：{missing:?}"
    );
    assert!(
        keywords
            .iter()
            .all(|k| !DEAD_KEYWORDS.contains(k) || !used.contains(k)),
        "死关键字不应被文法使用"
    );

    println!(
        "GRAMMAR_CONTRACT rules={} refs={} keywords={} quoted={}",
        rules.len(),
        refs.len(),
        keywords.len(),
        quoted.len()
    );
}

#[test]
fn grammar_decisions_and_precedence_are_machine_readable() {
    let path = spec_path("grammar-decisions.json");
    let src = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("读不到判定规则 {}：{e}", path.display()));
    let v: serde_json::Value =
        serde_json::from_str(&src).unwrap_or_else(|e| panic!("判定规则 JSON 解析失败：{e}"));
    assert_eq!(v["schema"], 1, "决策文件 schema 必须为 1");
    assert_eq!(v["grammar"], "docs/spec/man-grammar.ebnf");
    assert!(spec_path("man-grammar.ebnf").is_file());

    let decisions = v["decisions"].as_array().expect("decisions 必须是数组");
    assert!(decisions.len() >= 10, "决策规则太少：{}", decisions.len());
    let mut ids = BTreeSet::new();
    for d in decisions {
        for field in ["id", "topic", "rule", "resolution", "evidence"] {
            let s = d[field].as_str().unwrap_or("");
            assert!(!s.trim().is_empty(), "决策 {d:?} 缺字段 {field}");
        }
        let id = d["id"].as_str().unwrap();
        assert!(ids.insert(id.to_string()), "决策 id 重复：{id}");
    }
    for expected in [
        "D-G-01", "D-G-02", "D-G-03", "D-G-04", "D-G-05", "D-G-06", "D-G-07", "D-G-08", "D-G-09",
        "D-G-10", "D-G-11", "D-G-12",
    ] {
        assert!(ids.contains(expected), "缺少决策 {expected}");
    }

    let prec = v["precedence"].as_array().expect("precedence 必须是数组");
    assert!(prec.len() >= 8, "优先级表条目太少");
    let mut seen_levels = BTreeSet::new();
    let mut levels = Vec::new();
    for p in prec {
        let level = p["level"].as_i64().expect("level 必须是整数");
        assert!(seen_levels.insert(level), "优先级级别重复：{level}");
        levels.push(level);
        assert!(!p["ops"].as_array().expect("ops 必须是数组").is_empty());
        let assoc = p["assoc"].as_str().unwrap_or("");
        assert!(
            assoc == "left" || assoc == "right",
            "assoc 必须是 left/right：{assoc}"
        );
        if p["kind"] == "binary" {
            assert_eq!(assoc, "left", "二元运算必须全部左结合（级别 {level}）");
        }
    }
    let mut sorted = levels.clone();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(levels, sorted, "precedence 必须按级别从紧到松排列");

    let has = |level: i64, op: &str| {
        prec.iter()
            .any(|p| p["level"] == level && p["ops"].as_array().unwrap().iter().any(|o| o == op))
    };
    assert!(has(9, "*") && has(9, "%"), "9 级必须含 * / %");
    assert!(has(5, "^") && has(4, "&"), "必须保留 ^ 比 & 紧（5/4 级）");
    assert!(
        has(3, "|") && has(3, "==") && has(3, ">="),
        "3 级必须为 | 与全部比较同级"
    );
    assert!(
        has(10, "as") && has(11, "!") && has(12, "?"),
        "必须包含 as/前缀/后缀级"
    );
    assert_eq!(
        prec.iter().find(|p| p["level"] == 11).unwrap()["assoc"],
        "right",
        "前缀一元必须右结合"
    );
    assert_eq!(
        prec.iter().find(|p| p["level"] == 10).unwrap()["assoc"],
        "left",
        "as 必须左结合"
    );

    println!(
        "GRAMMAR_DECISIONS decisions={} precedence_levels={}",
        decisions.len(),
        prec.len()
    );
}

/// 代表性样本：把关键产生式映射到实际 `parse()` 行为（接受/拒绝）。
/// 这是样本级证据，不是 parser 与文法的完整等价性证明（见 samples JSON 的 note）。
#[test]
fn grammar_samples_parse_or_reject_as_documented() {
    let (rules, _, _, _) = read_grammar();
    let path = spec_path("grammar-samples.json");
    let src = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("读不到样本 {}：{e}", path.display()));
    let v: serde_json::Value =
        serde_json::from_str(&src).unwrap_or_else(|e| panic!("样本 JSON 解析失败：{e}"));
    assert_eq!(v["schema"], 1, "样本文件 schema 必须为 1");
    let samples = v["samples"].as_array().expect("samples 必须是数组");
    assert!(samples.len() >= 20, "样本太少：{}", samples.len());

    let mut ids = BTreeSet::new();
    let mut accept = 0usize;
    let mut reject = 0usize;
    for s in samples {
        let id = s["id"].as_str().expect("样本缺 id");
        assert!(ids.insert(id.to_string()), "样本 id 重复：{id}");
        let rule = s["rule"].as_str().expect("样本缺 rule");
        assert!(
            rules.contains_key(rule),
            "样本 {id} 引用了未定义规则 `{rule}`"
        );
        let source = s["source"].as_str().expect("样本缺 source");
        let expect = s["expect"].as_str().expect("样本缺 expect");
        let parsed = l_frontend::parse(source);
        let has_errors = !parsed.diags.is_empty();
        match expect {
            "accept" => {
                assert!(
                    !has_errors,
                    "样本 {id}（规则 {rule}）应被 parser 接受，却报错：{:?}",
                    parsed.diags
                );
                accept += 1;
            }
            "reject" => {
                assert!(
                    has_errors,
                    "样本 {id}（规则 {rule}）应被 parser 拒绝，却通过：{source:?}"
                );
                reject += 1;
            }
            other => panic!("样本 {id} 的 expect 只能是 accept/reject，实际 {other}"),
        }
    }
    assert!(accept > 0 && reject > 0, "样本必须同时含接受与拒绝两类");
    println!(
        "GRAMMAR_SAMPLES total={} accept={} reject={}",
        samples.len(),
        accept,
        reject
    );
}

/// R21（GAP-25）：**EBNF 规则覆盖**——`man-grammar.ebnf` 的每条非终结符至少被 `grammar-samples.json` 的一个样本
/// 引用（`rule` 字段）；样本不得引用文法外规则。R170 时是「关键产生式 26 条样本」，R21 起扩到 **65/65 全规则
/// 每规则 ≥1 例**；仍是样本级合同，**不是** parser 与文法的形式化完整等价性证明（未穷举/未证明接受集 == 文法语言）。
#[test]
fn grammar_rules_are_all_covered_by_samples() {
    let (rules, _, _, _) = read_grammar();
    let path = spec_path("grammar-samples.json");
    let src = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("读不到样本 {}：{e}", path.display()));
    let v: serde_json::Value =
        serde_json::from_str(&src).unwrap_or_else(|e| panic!("样本 JSON 解析失败：{e}"));
    let samples = v["samples"].as_array().expect("samples 必须是数组");
    let mut covered: BTreeSet<String> = BTreeSet::new();
    for s in samples {
        let id = s["id"].as_str().expect("样本缺 id");
        let rule = s["rule"].as_str().expect("样本缺 rule");
        covered.insert(rule.to_string());
        let _ = id;
    }
    let missing: Vec<&String> = rules.keys().filter(|k| !covered.contains(*k)).collect();
    assert!(
        missing.is_empty(),
        "以下 EBNF 规则没有任何样本覆盖（{} 条）：{:?}",
        missing.len(),
        missing
    );
    let extra: Vec<&String> = covered.iter().filter(|k| !rules.contains_key(*k)).collect();
    assert!(extra.is_empty(), "样本引用了文法外规则：{:?}", extra);
    assert!(
        samples.len() >= rules.len(),
        "样本数 {} 应 ≥ 规则数 {}（每规则至少 1 例）",
        samples.len(),
        rules.len()
    );
    println!(
        "GRAMMAR_RULE_COVERAGE rules={} samples={} covered={}",
        rules.len(),
        samples.len(),
        covered.len()
    );
}

/// 05 §4.1.1 的完整 EBNF 必须与机器可读文件逐字一致（防阅读版回填后漂移）。
///
/// D508（2027-01-01）：§4.1.1 正文块已归档到 D508 归档副本，05 正文只保留归档指针。
/// 契约含义不变：阅读版 EBNF 块（正文若回填则读正文，否则沿 05 的归档指针读归档副本）
/// 仍须与 `docs/spec/man-grammar.ebnf` 逐字一致；且 05 正文必须保留该归档指针。
#[test]
fn grammar_doc_copy_is_in_sync_with_machine_readable_copy() {
    let grammar = std::fs::read_to_string(spec_path("man-grammar.ebnf"))
        .expect("读不到 docs/spec/man-grammar.ebnf");
    // 2026-12-19：设计文档已迁入项目仓 `设计文档/`（旧 workspace 镜像已删除）；
    // 这里直接读仓内 05 正文（R15 迁移兼容修复）。
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let doc_path = repo_root.join("设计文档").join("05-语法完整文法.md");
    let doc = std::fs::read_to_string(&doc_path)
        .unwrap_or_else(|e| panic!("读不到 05 文档 {}：{e}", doc_path.display()));
    let begin = "(* === BEGIN man-grammar.ebnf === *)";
    let end = "(* === END man-grammar.ebnf === *)";
    // D508：05 正文的 §4.1.1 归档指针必须存在（归档是阅读版 EBNF 的唯一当前载体）。
    let archive_rel = "docs/l9.5/archive/token-slim-2027-01-01/05-语法完整文法.md";
    let in_doc = doc.contains(begin);
    let archive = if in_doc {
        None
    } else {
        assert!(
            doc.contains(archive_rel),
            "05 文档既缺少 §4.1.1 BEGIN 标记，也缺少 D508 归档指针：{archive_rel}"
        );
        let archive_path = repo_root.join(archive_rel);
        Some(
            std::fs::read_to_string(&archive_path)
                .unwrap_or_else(|e| panic!("读不到 D508 归档 {}：{e}", archive_path.display())),
        )
    };
    let (source, source_label) = match archive.as_deref() {
        Some(text) => (text, "D508 归档"),
        None => (doc.as_str(), "05 正文"),
    };
    let start = source
        .find(begin)
        .unwrap_or_else(|| panic!("{source_label}缺少 BEGIN 标记：{begin}"));
    let rest = &source[start + begin.len()..];
    let stop = rest
        .find(end)
        .unwrap_or_else(|| panic!("{source_label}缺少 END 标记：{end}"));
    let embedded = rest[..stop].trim();
    assert_eq!(
        embedded,
        grammar.trim(),
        "{source_label}的 §4.1.1 与 docs/spec/man-grammar.ebnf 不一致；请重新回填阅读版 EBNF 块"
    );
    println!(
        "GRAMMAR_DOC_SYNC bytes={} markers=2 source={source_label}",
        embedded.len()
    );
}
