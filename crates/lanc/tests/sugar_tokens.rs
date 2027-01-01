//! GL-04f（GAP-19 条件 ⑤）：语法糖的 **token 级** 对照 + `fmt` token 流稳定/幂等。
//!
//! 架构说明：Man 的语法糖在 parser/HIR 级去糖（不是 token 宏展开），因此不存在“去糖后源 token
//! 流”；token 级证据按可验证口径固定为：
//! - 每个糖的源 token 流含可识别的糖 token 形态（如 `if let` = `[If, Let]`、`for` = `[For, In]`、
//!   `?` = `Question`、`xs.len` = `[Dot, Ident("len")]`），而对应显式去糖写法不含该糖形态；
//! - `lanc fmt` 前后 token 流（忽略 Newline/Eof）逐 token 相同、幂等、格式化后 `fmt --check` 通过；
//! - 语义/无隐藏分配由 `sugar_desugar.rs` 的运行结果 + MIR 操作计数 + IR 隐藏调用扫描对照。
//!
//! 覆盖：`if let`、`while let`、`let ... else`、`for i in a..b`、`for (a,b) in arr`、`expr?`、
//! `xs.len`、自动解引用字段访问、`@` 插值。`Ty::new`/`.mans` 根目录/`print` 属调用/名字注入/语法形态，
//! 没有独立“去糖后源 token”对照；记录为边界，不伪造 token 宏对照。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-sugartok-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-sugartok-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

/// 词法 token（忽略 Newline/Eof），用于 token 级对照。
fn token_kinds(src: &str) -> Vec<String> {
    let lexed = l_frontend::lex(src);
    assert!(
        lexed.diags.is_empty(),
        "测试输入不该有词法错误：{:?}",
        lexed.diags
    );
    lexed
        .tokens
        .iter()
        .map(|t| format!("{:?}", t.kind))
        .filter(|k| k != "Newline" && k != "Eof")
        .collect()
}

fn contains_seq(hay: &[String], needle: &[&str]) -> bool {
    needle.len() <= hay.len()
        && hay
            .windows(needle.len())
            .any(|w| w.iter().zip(needle.iter()).all(|(a, b)| a == b))
}

/// 对一份源码：fmt 前后 token 流相同（忽略换行）、幂等、`fmt --check` 通过；返回 token 流。
fn fmt_stable_tokens(tag: &str, src: &str) -> Vec<String> {
    let before = token_kinds(src);
    let p = prepare(tag).join("t.man");
    std::fs::write(&p, src).expect("写源码");
    let home = target_home(tag);
    let out = Command::new(lanc())
        .arg("fmt")
        .arg(&p)
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc fmt");
    assert!(
        out.status.success(),
        "[{tag}] fmt 应成功：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let once = std::fs::read_to_string(&p).expect("读 fmt 结果");
    assert_eq!(
        before,
        token_kinds(&once),
        "[{tag}] fmt 改了 token 流（忽略换行后应逐 token 相同）"
    );
    let out = Command::new(lanc())
        .arg("fmt")
        .arg(&p)
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc fmt 第二次");
    assert!(out.status.success(), "[{tag}] fmt 第二次应成功");
    let twice = std::fs::read_to_string(&p).expect("读 fmt 结果");
    assert_eq!(once, twice, "[{tag}] fmt 不幂等");
    let out = Command::new(lanc())
        .args(["fmt", "--check"])
        .arg(&p)
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc fmt --check");
    assert!(
        out.status.success(),
        "[{tag}] 格式化后 fmt --check 应通过：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    before
}

/// 逐糖对照：糖 token 形态存在、显式去糖写法不含该形态；两版 fmt 前后 token 流稳定。
#[test]
#[allow(clippy::type_complexity)]
fn sugar_token_signatures_and_fmt_stability() {
    let iflet_s = r#"fn main() i64 {
    let o: Option<i64> = Option::Some(40i64)
    if let Option::Some(x) = o {
        return x + 2i64
    } else {
        return 0i64
    }
}
"#;
    let iflet_m = r#"fn main() i64 {
    let o: Option<i64> = Option::Some(40i64)
    let r: i64 = match o {
        Option::Some(x) => x + 2i64,
        Option::None => 0i64,
    }
    return r
}
"#;
    let letelse_s = r#"fn main() i64 {
    let o: Option<i64> = Option::Some(40i64)
    let Option::Some(x) = o else {
        return 0i64
    }
    return x + 2i64
}
"#;
    let letelse_m = r#"fn main() i64 {
    let o: Option<i64> = Option::Some(40i64)
    let r: i64 = match o {
        Option::Some(x) => x + 2i64,
        Option::None => 0i64,
    }
    return r
}
"#;
    let whilelet_s = r#"fn main() i64 {
    let mut x: Option<i64> = Option::Some(3i64)
    let mut sum: i64 = 0i64
    while let Option::Some(v) = x {
        sum = sum + v
        if v > 0i64 {
            x = Option::Some(v - 1i64)
        } else {
            x = Option::None
        }
    }
    return sum
}
"#;
    let whilelet_m = r#"fn main() i64 {
    let mut x: Option<i64> = Option::Some(3i64)
    let mut sum: i64 = 0i64
    loop {
        let Option::Some(v) = x else { break }
        sum = sum + v
        if v > 0i64 {
            x = Option::Some(v - 1i64)
        } else {
            x = Option::None
        }
    }
    return sum
}
"#;
    let forrange_s = r#"fn main() i64 {
    let mut s: i64 = 0i64
    for i in 0i64..10i64 {
        s = s + i
    }
    return s
}
"#;
    let forrange_m = r#"fn main() i64 {
    let mut s: i64 = 0i64
    let mut i: i64 = 0i64
    while i < 10i64 {
        s = s + i
        i = i + 1i64
    }
    return s
}
"#;
    let fortuple_s = r#"fn main() i64 {
    let arr: [(i64, i64); 3] = [(1i64, 2i64), (3i64, 4i64), (5i64, 6i64)]
    let mut s: i64 = 0i64
    for (a, b) in arr {
        s += a + b
    }
    return s
}
"#;
    let fortuple_m = r#"fn main() i64 {
    let arr: [(i64, i64); 3] = [(1i64, 2i64), (3i64, 4i64), (5i64, 6i64)]
    let mut s: i64 = 0i64
    let mut i: usize = 0usize
    while i < 3usize {
        let t: (i64, i64) = arr[i]
        s += t.0 + t.1
        i = i + 1usize
    }
    return s
}
"#;
    let qmark_s = r#"fn one(ok: bool) Result<i64, i64> {
    if ok {
        return Result::Ok(40i64)
    } else {
        return Result::Err(9i64)
    }
}
fn run(ok: bool) Result<i64, i64> {
    let v: i64 = one(ok)?
    return Result::Ok(v + 2i64)
}
fn main() i64 {
    match run(true) {
        Result::Ok(x) => return x,
        Result::Err(e) => return e,
    }
}
"#;
    let qmark_m = r#"fn one(ok: bool) Result<i64, i64> {
    if ok {
        return Result::Ok(40i64)
    } else {
        return Result::Err(9i64)
    }
}
fn run(ok: bool) Result<i64, i64> {
    let v: i64 = match one(ok) {
        Result::Ok(x) => x,
        Result::Err(e) => return Result::Err(e),
    }
    return Result::Ok(v + 2i64)
}
fn main() i64 {
    match run(true) {
        Result::Ok(x) => return x,
        Result::Err(e) => return e,
    }
}
"#;
    let len_s = r#"fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 10i64)
    vec_push(v, 20i64)
    let n: usize = v.len
    return n as i64
}
"#;
    let len_m = r#"fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 10i64)
    vec_push(v, 20i64)
    let n: usize = vec_len(v)
    return n as i64
}
"#;
    let deref_s = r#"struct P {
    x: i64,
}
fn main() i64 {
    let p = P(3i64)
    let r: &P = &p
    return r.x
}
"#;
    let deref_m = r#"struct P {
    x: i64,
}
fn main() i64 {
    let p = P(3i64)
    let r: &P = &p
    return (*r).x
}
"#;
    // (tag, 糖版, 显式版, 糖 token 形态, 显式版应不含的糖形态)
    let cases: &[(&str, &str, &str, &[&str], &[&str])] = &[
        ("iflet", iflet_s, iflet_m, &["If", "Let"], &["If", "Let"]),
        ("letelse", letelse_s, letelse_m, &["Else"], &["Else"]),
        (
            "whilelet",
            whilelet_s,
            whilelet_m,
            &["While", "Let"],
            &["While"],
        ),
        (
            "forrange",
            forrange_s,
            forrange_m,
            &["For", "Ident(\"i\")", "In"],
            &["For"],
        ),
        (
            "fortuple",
            fortuple_s,
            fortuple_m,
            &["For", "LParen"],
            &["For"],
        ),
        ("qmark", qmark_s, qmark_m, &["Question"], &["Question"]),
        (
            "len",
            len_s,
            len_m,
            &["Dot", "Ident(\"len\")"],
            &["Dot", "Ident(\"len\")"],
        ),
        (
            "deref",
            deref_s,
            deref_m,
            &["Ident(\"r\")", "Dot", "Ident(\"x\")"],
            &["Ident(\"r\")", "Dot", "Ident(\"x\")"],
        ),
    ];
    for (tag, sugar, manual, sugar_sig, manual_absent) in cases {
        let st = fmt_stable_tokens(&format!("{tag}_s"), sugar);
        let mt = fmt_stable_tokens(&format!("{tag}_m"), manual);
        assert!(
            contains_seq(&st, sugar_sig),
            "[{tag}] 糖版 token 流应含糖形态 {sugar_sig:?}：{st:?}"
        );
        assert!(
            !contains_seq(&mt, manual_absent),
            "[{tag}] 显式去糖版不应含糖形态 {manual_absent:?}：{mt:?}"
        );
    }
}

/// `@` 插值：`@name`/`@{expr}` 在词法上是**一个 `Str` token**（parser 再切分）；`fmt` 不改它；
/// 两版运行结果一致（与 `at_format.rs`/`at_name_const.rs` 的运行对照互补，这里只钉 token 形态）。
#[test]
fn at_interpolation_token_shape_and_fmt_stability() {
    let name_src = r#"fn main() i64 {
    let x: i64 = 7i64
    print("x=@x\n")
    return 0i64
}
"#;
    let brace_src = r#"fn main() i64 {
    let x: i64 = 7i64
    print("x=@{x}\n")
    return 0i64
}
"#;
    let nt = fmt_stable_tokens("at_name", name_src);
    let bt = fmt_stable_tokens("at_brace", brace_src);
    let str_tokens = |t: &[String]| -> Vec<String> {
        t.iter()
            .filter(|k| k.starts_with("Str("))
            .cloned()
            .collect()
    };
    let ns = str_tokens(&nt);
    let bs = str_tokens(&bt);
    assert_eq!(ns.len(), 1, "`@name` 格式串应是单个 Str token：{nt:?}");
    assert_eq!(bs.len(), 1, "`@{{expr}}` 格式串应是单个 Str token：{bt:?}");
    assert!(
        ns[0].contains("@x") && !ns[0].contains("@{"),
        "`@name` token 内容不对：{ns:?}"
    );
    assert!(bs[0].contains("@{x}"), "`@{{expr}}` token 内容不对：{bs:?}");
}
