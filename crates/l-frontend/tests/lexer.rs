//! 词法测试。
//!
//! 重点覆盖 `docs/l1/slice-design.md` §6 里点名的四个歧义点：
//! `#[`、`::`、`!`、`*`，以及切片的全部字面量形式。

use l_frontend::lex;
use l_frontend::TokenKind;

fn kinds(src: &str) -> Vec<TokenKind> {
    let out = lex(src);
    assert!(out.diags.is_empty(), "不该有诊断: {:#?}", out.diags);
    out.tokens.into_iter().map(|t| t.kind).collect()
}

fn codes(src: &str) -> Vec<&'static str> {
    lex(src).diags.iter().map(|d| d.code).collect()
}

// ---------------------------------------------------------------- 切片用到的

#[test]
fn entry_attribute_splits_into_hash_and_bracket() {
    let k = kinds("#[entry]");
    assert_eq!(
        k,
        vec![
            TokenKind::Hash,
            TokenKind::LBracket,
            TokenKind::Ident("entry".into()),
            TokenKind::RBracket,
            TokenKind::Eof,
        ]
    );
}

#[test]
fn fn_with_never_return_type() {
    let k = kinds("fn _start() !");
    assert_eq!(
        k,
        vec![
            TokenKind::Fn,
            TokenKind::Ident("_start".into()),
            TokenKind::LParen,
            TokenKind::RParen,
            TokenKind::Bang,
            TokenKind::Eof,
        ]
    );
}

#[test]
fn double_colon_is_one_token() {
    let k = kinds("use uart::init");
    assert_eq!(
        k,
        vec![
            TokenKind::Use,
            TokenKind::Ident("uart".into()),
            TokenKind::ColonColon,
            TokenKind::Ident("init".into()),
            TokenKind::Eof,
        ]
    );
}

#[test]
fn raw_pointer_star_and_mut() {
    // `*mut u32` 里的 `*` 是类型位；`mut` 是关键字不是标识符
    let k = kinds("*mut u32");
    assert_eq!(
        k,
        vec![
            TokenKind::Star,
            TokenKind::Mut,
            TokenKind::Ident("u32".into()),
            TokenKind::Eof,
        ]
    );
}

#[test]
fn asm_macro_form() {
    let k = kinds(r#"asm!("nop")"#);
    assert_eq!(
        k,
        vec![
            TokenKind::Asm,
            TokenKind::Bang,
            TokenKind::LParen,
            TokenKind::Str("nop".into()),
            TokenKind::RParen,
            TokenKind::Eof,
        ]
    );
}

#[test]
fn char_literal() {
    let k = kinds("put('M')");
    assert_eq!(
        k,
        vec![
            TokenKind::Ident("put".into()),
            TokenKind::LParen,
            TokenKind::Char('M'),
            TokenKind::RParen,
            TokenKind::Eof,
        ]
    );
}

#[test]
fn hex_literal_with_suffix() {
    let k = kinds("0x3F9u16");
    assert_eq!(
        k,
        vec![
            TokenKind::Int {
                value: 0x3F9,
                suffix: Some("u16".into())
            },
            TokenKind::Eof,
        ]
    );
}

#[test]
fn decimal_keeps_all_digits() {
    // 回归：曾把首位数字漏掉（123 → 23），是静默错值
    for (src, want) in [("0", 0u64), ("7", 7), ("123", 123), ("1_000", 1000)] {
        let k = kinds(src);
        assert_eq!(
            k,
            vec![
                TokenKind::Int {
                    value: want,
                    suffix: None
                },
                TokenKind::Eof,
            ],
            "src = {src}"
        );
    }
}

#[test]
fn radix_prefixes() {
    assert_eq!(
        kinds("0x1F")[0],
        TokenKind::Int {
            value: 31,
            suffix: None
        }
    );
    assert_eq!(
        kinds("0b1010")[0],
        TokenKind::Int {
            value: 10,
            suffix: None
        }
    );
    assert_eq!(
        kinds("0o17")[0],
        TokenKind::Int {
            value: 15,
            suffix: None
        }
    );
}

#[test]
fn newline_is_a_token() {
    let k = kinds("a\nb");
    assert_eq!(
        k,
        vec![
            TokenKind::Ident("a".into()),
            TokenKind::Newline,
            TokenKind::Ident("b".into()),
            TokenKind::Eof,
        ]
    );
}

#[test]
fn comments_are_skipped_but_newlines_kept() {
    let k = kinds("a // 注释\nb /* 块 */ c");
    assert_eq!(
        k,
        vec![
            TokenKind::Ident("a".into()),
            TokenKind::Newline,
            TokenKind::Ident("b".into()),
            TokenKind::Ident("c".into()),
            TokenKind::Eof,
        ]
    );
}

#[test]
fn all_keywords_are_recognized() {
    // 规划 §7.2 的 27 个关键字
    let src = "let mut fn return if else while for in loop break continue \
               struct enum match impl trait use mod const static unsafe extern asm as true false";
    let k = kinds(src);
    let idents: Vec<_> = k
        .iter()
        .filter(|t| matches!(t, TokenKind::Ident(_)))
        .collect();
    assert!(idents.is_empty(), "这些都该是关键字，却有: {idents:?}");
}

// ---------------------------------------------------------------- 错误

#[test]
fn unterminated_string_is_reported() {
    assert_eq!(codes("let s = \"abc"), vec!["E-LEX-STR"]);
}

#[test]
fn empty_char_literal_is_reported() {
    assert_eq!(codes("''"), vec!["E-LEX-CHAR-EMPTY"]);
}

#[test]
fn unknown_suffix_is_reported() {
    assert_eq!(codes("1zz"), vec!["E-LEX-NUMBER"]);
}

#[test]
fn float_literal_is_lexed() {
    // L2.5 起支持浮点字面量：`2.75` → Float（默认按 f64 落位），后缀 f32/f64 可选
    let out = lex("2.75");
    assert_eq!(
        out.tokens[0].kind,
        TokenKind::Float {
            value: 2.75,
            suffix: None,
        }
    );
    let out = lex("1.5f32");
    assert_eq!(
        out.tokens[0].kind,
        TokenKind::Float {
            value: 1.5,
            suffix: Some("f32".to_string()),
        }
    );
}

#[test]
fn float_suffix_must_be_known() {
    assert_eq!(codes("1.5f16"), vec!["E-LEX-NUMBER"]);
}

#[test]
fn illegal_character_is_reported() {
    // `$` 不是 Man 的语法（`@` 才是插值标记）
    assert_eq!(codes("a $ b"), vec!["E-LEX-CHAR"]);
}

#[test]
fn unterminated_block_comment_is_reported() {
    assert_eq!(codes("/* 没有结束"), vec!["E-LEX-COMMENT"]);
}

// ---------------------------------------------------------------- 位置

#[test]
fn spans_are_byte_offsets() {
    let out = lex("abc def");
    assert_eq!(out.tokens[0].span.start, 0);
    assert_eq!(out.tokens[0].span.end, 3);
    assert_eq!(out.tokens[1].span.start, 4);
    assert_eq!(out.tokens[1].span.end, 7);
}

#[test]
fn non_ascii_uses_utf8_length() {
    // 中文字符占 3 字节：span 必须是字节偏移，不是字符下标
    let out = lex("\"中\" x");
    assert_eq!(out.tokens[0].span.start, 0);
    assert_eq!(out.tokens[0].span.end, 5); // 1 + 3 + 1
    assert_eq!(out.tokens[1].span.start, 6);
}

/// 第 416 轮：**UTF-8 BOM 跳过扫描，但 token 的字节偏移仍按原始 `src` 计**——旧 `lex` 用 `strip_prefix` 把
/// `src` 换成去 BOM 文本，span 变成「去 BOM 后」偏移；而 `lanc` 的诊断行列 / `--hover --at` / `--hints`
/// 都用原始 `src` 映射字节 → BOM 文件位置全部左移 3。这里直接盯 lexical 层：BOM 版 token 与无 BOM 版同类、
/// 偏移恰好 +3；`&src[span]` 仍切出正确文本；文件中间的 U+FEFF 仍是非法字符。
#[test]
fn bom_is_skipped_but_offsets_stay_in_original_bytes() {
    let plain = "fn x() i64 { return 1 }\n";
    let bom = format!("\u{feff}{plain}");
    let a = lex(plain);
    let b = lex(&bom);
    assert!(
        !a.has_errors() && !b.has_errors(),
        "BOM 不应产生诊断：{:?}",
        b.diags
    );
    assert_eq!(a.tokens.len(), b.tokens.len(), "token 数应一致");
    for (ta, tb) in a.tokens.iter().zip(b.tokens.iter()) {
        assert_eq!(
            ta.kind, tb.kind,
            "同类 token：{:?} vs {:?}",
            ta.kind, tb.kind
        );
        assert_eq!(
            tb.span.start,
            ta.span.start + 3,
            "BOM 版偏移应比无 BOM 版 +3（原始字节偏移）：{:?}",
            ta.kind
        );
        assert_eq!(tb.span.end, ta.span.end + 3, "end 同样 +3：{:?}", ta.kind);
        // `&src[span]` 应切出与无 BOM 版相同的文本
        assert_eq!(
            &bom[tb.span.start..tb.span.end],
            &plain[ta.span.start..ta.span.end],
            "按 span 切原始 src 应得同一文本：{:?}",
            ta.kind
        );
    }
    let last = b.tokens.last().expect("应有 EOF");
    assert_eq!(last.kind, TokenKind::Eof);
    assert_eq!(last.span.start, bom.len(), "EOF 在原始 src 末尾");

    // 文件中间的 U+FEFF 仍是非法字符（只跳过开头那一个 BOM）。
    let mid = lex("fn\u{feff} x");
    assert!(
        mid.diags.iter().any(|d| d.code == "E-LEX-CHAR"),
        "中间 U+FEFF 应报 E-LEX-CHAR：{:?}",
        mid.diags
    );
}

/// B3-R19（GAP-25 P0）：lexer 的 ASCII 字节快路径（`peek`/`bump`/`peek2`）+ 数字字面量免分配/单次解析后，
/// 语义与旧实现一致——① 下划线/十六进制/十进制数字值正确、`0x` 缺数字/整数溢出仍报 `E-LEX-NUMBER`
/// 且回退 `Int{value:0,suffix:None}`；② **非 ASCII**（中文标识符/字符串/注释）仍走 `chars()` 回落，
/// token 文本按原字节 span 切片正确；③ 注释/文档注释/`-->` 等 `peek2` 快路径语义不变。
#[test]
fn lexer_fast_paths_cover_ascii_unicode_and_number_errors() {
    // ① 数字：下划线、十六进制、十进制；值/后缀正确
    let a = lex("1_000 0xff 0b1010 42i64");
    assert!(!a.has_errors(), "数字字面量不应出错：{:?}", a.diags);
    let kinds: Vec<TokenKind> = a.tokens.iter().map(|t| t.kind.clone()).collect();
    assert_eq!(
        kinds,
        vec![
            TokenKind::Int {
                value: 1000,
                suffix: None
            },
            TokenKind::Int {
                value: 255,
                suffix: None
            },
            TokenKind::Int {
                value: 10,
                suffix: None
            },
            TokenKind::Int {
                value: 42,
                suffix: Some("i64".to_string())
            },
            TokenKind::Eof,
        ],
        "数字 token：{kinds:?}"
    );
    // ② 数字错误：`0x` 缺数字、超出 u64 范围 → 仍报 BAD_NUMBER 并回退 Int{0,None}
    let bad_empty = lex("0x");
    assert!(
        bad_empty.diags.iter().any(|d| d.code == "E-LEX-NUMBER"),
        "`0x` 缺数字应报 E-LEX-NUMBER：{:?}",
        bad_empty.diags
    );
    let bad_overflow = lex("99999999999999999999999999");
    assert!(
        bad_overflow.diags.iter().any(|d| d.code == "E-LEX-NUMBER"),
        "超出 u64 应报 E-LEX-NUMBER：{:?}",
        bad_overflow.diags
    );
    assert!(
        bad_overflow.tokens.iter().any(|t| matches!(
            t.kind,
            TokenKind::Int {
                value: 0,
                suffix: None
            }
        )),
        "溢出字面量仍回退 Int{{value:0}}：{:?}",
        bad_overflow.tokens
    );
    // ③ 非 ASCII：中文标识符、字符串、注释——回落 `chars()`，span 切片必须等于原文
    let src = "let 名字: i64 = 1 // 注释\n/// 文档\nlet s = \"你好\"\n";
    let u = lex(src);
    assert!(
        !u.has_errors(),
        "中文标识符/字符串/注释不应出错：{:?}",
        u.diags
    );
    let id = u
        .tokens
        .iter()
        .find(|t| matches!(&t.kind, TokenKind::Ident(n) if n == "名字"))
        .expect("应识别中文标识符 `名字`");
    assert_eq!(
        &src[id.span.start..id.span.end],
        "名字",
        "标识符 span 应按字节切出原文"
    );
    let st = u
        .tokens
        .iter()
        .find(|t| matches!(&t.kind, TokenKind::Str(s) if s == "你好"))
        .expect("应识别中文字符串 `你好`");
    assert_eq!(
        &src[st.span.start..st.span.end],
        "\"你好\"",
        "字符串 span 应含引号原文"
    );
    assert!(
        u.tokens
            .iter()
            .any(|t| matches!(&t.kind, TokenKind::DocComment(d) if d == "文档")),
        "文档注释应保留中文：{:?}",
        u.tokens
    );
    // ④ peek2 快路径：`//` 行注释被跳过、`/* 嵌套 */` 正确配对、`///` 仍为 DocComment
    let p = lex("a // c\nb /* x /* y */ z */ c\n");
    assert!(!p.has_errors(), "注释不应出错：{:?}", p.diags);
    let idents: Vec<String> = p
        .tokens
        .iter()
        .filter_map(|t| match &t.kind {
            TokenKind::Ident(s) => Some(s.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        idents,
        vec!["a", "b", "c"],
        "注释后应只剩标识符 a/b/c：{idents:?}"
    );
    assert!(
        p.tokens
            .iter()
            .all(|t| !matches!(t.kind, TokenKind::DocComment(_))),
        "`//` 行注释不是文档注释"
    );
}
