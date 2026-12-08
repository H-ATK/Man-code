//! 词法器集成测试（任务 2.1 的验收）。
//!
//! 覆盖三块：
//! 1. 语言红线：`@` 出界、`;`、字符串插值切分；
//! 2. 常规词法：数字、运算符、关键字、注释、CRLF；
//! 3. 真实文件：`examples/*.man` 必须零诊断（与阶段二验收标准对齐）。

use std::path::PathBuf;

use man_frontend::{lex, StrPart, TokenKind};

/// 取 token 序列（含末尾 Eof），并断言没有诊断。
fn kinds(src: &str) -> Vec<TokenKind> {
    let r = lex(src);
    assert!(r.diags.is_empty(), "unexpected diagnostics: {:#?}", r.diags);
    r.tokens.into_iter().map(|t| t.kind).collect()
}

fn codes(src: &str) -> Vec<&'static str> {
    lex(src).diags.iter().map(|d| d.code).collect()
}

// ---------------------------------------------------------------- 红线

#[test]
fn hello_world_tokens() {
    assert_eq!(
        kinds("print \"Hello Man\"\n"),
        vec![
            TokenKind::Print,
            TokenKind::Str(vec![StrPart::Text("Hello Man".into())]),
            TokenKind::Newline,
            TokenKind::Eof,
        ]
    );
}

#[test]
fn interpolation_splits_at_ascii_boundary() {
    // 中文紧跟变量名时，变量名只吃 ASCII —— 这是 Man 对中文写法的关键便利
    assert_eq!(
        kinds("\"我在@a家里,@b\""),
        vec![
            TokenKind::Str(vec![
                StrPart::Text("我在".into()),
                StrPart::Interp("a".into()),
                StrPart::Text("家里,".into()),
                StrPart::Interp("b".into()),
            ]),
            TokenKind::Eof,
        ]
    );
}

#[test]
fn double_at_is_literal() {
    assert_eq!(
        kinds("\"@@a\""),
        vec![
            TokenKind::Str(vec![StrPart::Text("@a".into())]),
            TokenKind::Eof
        ]
    );
}

#[test]
fn at_outside_string_is_e0003() {
    let r = lex("print @a\n");
    assert_eq!(
        r.errors().map(|d| d.code).collect::<Vec<_>>(),
        vec!["E0003"]
    );
    // 但恢复得够好：后面的 token 还在
    assert_eq!(r.tokens[0].kind, TokenKind::Print);
    assert_eq!(r.tokens[1].kind, TokenKind::Ident("a".into()));
}

#[test]
fn empty_interpolation_is_e0003() {
    assert_eq!(codes("\"abc@\""), vec!["E0003"]);
    assert_eq!(codes("\"abc@ x\""), vec!["E0003"]);
}

#[test]
fn semicolon_is_e0001_with_help() {
    let r = lex("print 1;\n");
    assert_eq!(r.errors().count(), 1);
    let d = r.errors().next().unwrap();
    assert_eq!(d.code, "E0001");
    assert!(d.message.contains("分号"), "message={}", d.message);
    // help 要给出可行动的做法，而不是复述错误
    assert!(
        d.help.as_deref().unwrap_or_default().contains("换行"),
        "help={:?}",
        d.help
    );
}

// ---------------------------------------------------------------- 常规词法

#[test]
fn keywords_are_not_identifiers() {
    let ks =
        kinds("let mut fn return if else while for in break continue print budget as true false");
    assert_eq!(
        ks,
        vec![
            TokenKind::Let,
            TokenKind::Mut,
            TokenKind::Fn,
            TokenKind::Return,
            TokenKind::If,
            TokenKind::Else,
            TokenKind::While,
            TokenKind::For,
            TokenKind::In,
            TokenKind::Break,
            TokenKind::Continue,
            TokenKind::Print,
            TokenKind::Budget,
            TokenKind::As,
            TokenKind::True,
            TokenKind::False,
            TokenKind::Eof,
        ]
    );
    assert_eq!(
        kinds("printf"),
        vec![TokenKind::Ident("printf".into()), TokenKind::Eof]
    );
}

#[test]
fn integers() {
    assert_eq!(kinds("42"), vec![TokenKind::Int(42), TokenKind::Eof]);
    assert_eq!(kinds("1_000"), vec![TokenKind::Int(1000), TokenKind::Eof]);
    assert_eq!(kinds("0x1F"), vec![TokenKind::Int(31), TokenKind::Eof]);
    assert_eq!(kinds("0b1010"), vec![TokenKind::Int(10), TokenKind::Eof]);
    assert_eq!(
        kinds("0xFF_FF"),
        vec![TokenKind::Int(65535), TokenKind::Eof]
    );
}

#[test]
fn floats() {
    assert_eq!(kinds("1.5"), vec![TokenKind::Float(1.5), TokenKind::Eof]);
    assert_eq!(
        kinds("1.0e-3"),
        vec![TokenKind::Float(1e-3), TokenKind::Eof]
    );
    assert_eq!(kinds("2E10"), vec![TokenKind::Float(2e10), TokenKind::Eof]);
}

#[test]
fn range_is_not_a_float() {
    assert_eq!(
        kinds("0..10"),
        vec![
            TokenKind::Int(0),
            TokenKind::DotDot,
            TokenKind::Int(10),
            TokenKind::Eof
        ]
    );
}

#[test]
fn integer_overflow_is_e0014() {
    assert_eq!(codes("99999999999999999999"), vec!["E0014"]);
    assert_eq!(codes("0x"), vec!["E0014"]);
}

#[test]
fn operators() {
    assert_eq!(
        kinds("-> .. == != <= >= && || << >> += -= *= /= %= : , . ( ) { }"),
        vec![
            TokenKind::Arrow,
            TokenKind::DotDot,
            TokenKind::EqEq,
            TokenKind::NotEq,
            TokenKind::LtEq,
            TokenKind::GtEq,
            TokenKind::AndAnd,
            TokenKind::OrOr,
            TokenKind::Shl,
            TokenKind::Shr,
            TokenKind::PlusEq,
            TokenKind::MinusEq,
            TokenKind::StarEq,
            TokenKind::SlashEq,
            TokenKind::PercentEq,
            TokenKind::Colon,
            TokenKind::Comma,
            TokenKind::Dot,
            TokenKind::LParen,
            TokenKind::RParen,
            TokenKind::LBrace,
            TokenKind::RBrace,
            TokenKind::Eof,
        ]
    );
}

#[test]
fn escapes_are_decoded() {
    assert_eq!(
        kinds("\"a\\tb\\x41\\\"\""),
        vec![
            TokenKind::Str(vec![StrPart::Text("a\tbA\"".into())]),
            TokenKind::Eof
        ]
    );
}

#[test]
fn bad_escape_is_e0003() {
    assert_eq!(codes("\"\\q\""), vec!["E0003"]);
    assert_eq!(codes("\"\\xZZ\""), vec!["E0003"]);
}

#[test]
fn unterminated_string_recovers_at_newline() {
    let r = lex("\"abc\nprint 1\n");
    assert_eq!(
        r.errors().map(|d| d.code).collect::<Vec<_>>(),
        vec!["E0002"]
    );
    let kinds: Vec<_> = r.tokens.iter().map(|t| t.kind.clone()).collect();
    assert_eq!(
        kinds,
        vec![
            TokenKind::Str(vec![StrPart::Text("abc".into())]),
            TokenKind::Newline,
            TokenKind::Print,
            TokenKind::Int(1),
            TokenKind::Newline,
            TokenKind::Eof,
        ]
    );
}

#[test]
fn comments_are_skipped() {
    assert_eq!(
        kinds("# 注释在行首\nprint 1 # 注释在行尾\n"),
        vec![
            TokenKind::Newline,
            TokenKind::Print,
            TokenKind::Int(1),
            TokenKind::Newline,
            TokenKind::Eof,
        ]
    );
}

#[test]
fn crlf_is_one_newline() {
    assert_eq!(
        kinds("a\r\nb"),
        vec![
            TokenKind::Ident("a".into()),
            TokenKind::Newline,
            TokenKind::Ident("b".into()),
            TokenKind::Eof,
        ]
    );
}

#[test]
fn reserved_word_is_e0004_but_still_a_token() {
    let r = lex("device");
    assert_eq!(
        r.errors().map(|d| d.code).collect::<Vec<_>>(),
        vec!["E0004"]
    );
    assert_eq!(r.tokens[0].kind, TokenKind::Reserved("device".into()));
}

#[test]
fn non_ascii_outside_string_is_e0001() {
    let r = lex("你好");
    assert!(r.errors().count() >= 1);
    assert!(r.errors().all(|d| d.code == "E0001"));
}

#[test]
fn spans_slice_the_source() {
    let src = "print 42";
    let r = lex(src);
    assert_eq!(
        &src[r.tokens[0].span.start as usize..r.tokens[0].span.end as usize],
        "print"
    );
    assert_eq!(
        &src[r.tokens[1].span.start as usize..r.tokens[1].span.end as usize],
        "42"
    );
}

#[test]
fn garbage_terminates() {
    // 任何输入都必须收敛，不能死循环
    let r = lex("￥$@;%");
    assert!(r.has_errors());
    assert_eq!(r.tokens.last().unwrap().kind, TokenKind::Eof);
}

// ---------------------------------------------------------------- 真实文件

fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

#[test]
fn all_examples_lex_clean() {
    let dir = examples_dir();
    let mut checked = 0usize;
    let entries =
        std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("读不到 {}: {e}", dir.display()));

    for entry in entries {
        let path = entry.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) != Some("man") {
            continue;
        }
        let src = std::fs::read_to_string(&path).unwrap();
        let r = lex(&src);
        assert!(
            r.diags.is_empty(),
            "{} 应该零诊断，实际：{:#?}",
            path.display(),
            r.diags
        );
        checked += 1;
    }

    assert!(
        checked >= 5,
        "examples/ 下至少该有 5 个 .man 文件，实际 {checked}"
    );
}
