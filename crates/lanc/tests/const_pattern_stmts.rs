//! 2027-01-02 GL-11a：聚合返回 const fn 符号求值支持 `if let` / `while let` / `let ... else`
//! （枚举变体/载荷绑定/标量字面量模式 + 可选守卫）。
//!
//! 覆盖 const 泛型实参（mono）与数组长度（resolve）两条聚合返回符号求值路径。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-pattern-stmts-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_args(tag: &str, body: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-const-pattern-stmts-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args(args)
        .arg(p.to_str().expect("utf8"))
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

const DEFS: &str = r#"
enum Kind {
    A,
    B(usize)
}
struct Pair {
    a: usize,
    b: usize
}
const fn kind_val(i: usize) Kind {
    if i < 3usize { return Kind::B(i + 1usize) }
    return Kind::A
}
const fn mk_iflet(x: usize) Pair {
    let k = Kind::B(x)
    let mut r = 0usize
    if let Kind::B(v) = k {
        r = v + 1usize
    } else {
        r = 9usize
    }
    return Pair(r, x)
}
const PIL: Pair = mk_iflet(4usize)
const fn mk_iflet_else(x: usize) Pair {
    let k = Kind::A
    let mut r = 0usize
    if let Kind::B(v) = k {
        r = v + 1usize
    } else {
        r = 9usize
    }
    return Pair(r, x)
}
const PILE: Pair = mk_iflet_else(4usize)
const fn mk_iflet_guard(x: usize) Pair {
    let k = Kind::B(x)
    let mut r = 0usize
    if let Kind::B(v) = k if v > 3usize {
        r = v
    } else {
        r = 7usize
    }
    return Pair(r, x)
}
const PILG1: Pair = mk_iflet_guard(5usize)
const PILG2: Pair = mk_iflet_guard(2usize)
const fn mk_letelse(x: usize) Pair {
    let k = Kind::B(x)
    let Kind::B(v) = k else { return Pair(1usize, 2usize) }
    return Pair(v, v + 1usize)
}
const PLE: Pair = mk_letelse(4usize)
const fn mk_letelse_else(x: usize) Pair {
    let k = Kind::A
    let Kind::B(v) = k else { return Pair(8usize, 9usize) }
    return Pair(v, v + 1usize)
}
const PLEE: Pair = mk_letelse_else(4usize)
const fn mk_letelse_guard(x: usize) Pair {
    let k = Kind::B(x)
    let Kind::B(v) = k if v > 3usize else { return Pair(6usize, 7usize) }
    return Pair(v, x)
}
const PLEG1: Pair = mk_letelse_guard(5usize)
const PLEG2: Pair = mk_letelse_guard(2usize)
const fn mk_whilelet(n: usize) Pair {
    let mut i = 0usize
    let mut s = 0usize
    while let Kind::B(v) = kind_val(i) {
        if v >= n { break }
        s += v
        i += 1usize
    }
    return Pair(s, i)
}
const PWL: Pair = mk_whilelet(10usize)
const PWL2: Pair = mk_whilelet(2usize)
const fn pick_iflet(x: usize) usize {
    let mut r = 0usize
    if let 2usize = x {
        r = 10usize
    } else {
        r = 20usize
    }
    return r
}
const fn pick_letelse(x: usize) usize {
    let 2usize = x else { return 7usize }
    return x + 1usize
}
const fn pick_iflet_bool(flag: bool) usize {
    let mut r = 0usize
    if let true = flag {
        r = 1usize
    }
    return r + 1usize
}
const fn pick_iflet_char(c: char) usize {
    let mut r = 0usize
    if let 'k' = c {
        r = 5usize
    }
    return r + 2usize
}
const fn sum_whilelet(n: usize) usize {
    let mut i = 0usize
    let mut s = 0usize
    while let 1usize = 1usize {
        if i >= n { break }
        s += i
        i += 1usize
    }
    return s
}
"#;

const MAIN_GENERIC: &str = r#"
fn f<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    if f::<PIL.a>([0u8; 5]) != 5i64 { return 1i64 }
    if f::<PIL.b>([0u8; 4]) != 4i64 { return 2i64 }
    if f::<PILE.a>([0u8; 9]) != 9i64 { return 3i64 }
    if f::<PILE.b>([0u8; 4]) != 4i64 { return 4i64 }
    if f::<PILG1.a>([0u8; 5]) != 5i64 { return 5i64 }
    if f::<PILG1.b>([0u8; 5]) != 5i64 { return 6i64 }
    if f::<PILG2.a>([0u8; 7]) != 7i64 { return 7i64 }
    if f::<PILG2.b>([0u8; 2]) != 2i64 { return 8i64 }
    if f::<PLE.a>([0u8; 4]) != 4i64 { return 9i64 }
    if f::<PLE.b>([0u8; 5]) != 5i64 { return 10i64 }
    if f::<PLEE.a>([0u8; 8]) != 8i64 { return 11i64 }
    if f::<PLEE.b>([0u8; 9]) != 9i64 { return 12i64 }
    if f::<PLEG1.a>([0u8; 5]) != 5i64 { return 13i64 }
    if f::<PLEG1.b>([0u8; 5]) != 5i64 { return 14i64 }
    if f::<PLEG2.a>([0u8; 6]) != 6i64 { return 15i64 }
    if f::<PLEG2.b>([0u8; 7]) != 7i64 { return 16i64 }
    if f::<PWL.a>([0u8; 6]) != 6i64 { return 17i64 }
    if f::<PWL.b>([0u8; 3]) != 3i64 { return 18i64 }
    if f::<PWL2.a>([0u8; 1]) != 1i64 { return 19i64 }
    if f::<PWL2.b>([0u8; 1]) != 1i64 { return 20i64 }
    if f::<pick_iflet(2usize)>([0u8; 10]) != 10i64 { return 21i64 }
    if f::<pick_iflet(3usize)>([0u8; 20]) != 20i64 { return 22i64 }
    if f::<pick_letelse(2usize)>([0u8; 3]) != 3i64 { return 23i64 }
    if f::<pick_letelse(3usize)>([0u8; 7]) != 7i64 { return 24i64 }
    if f::<pick_iflet_bool(true)>([0u8; 2]) != 2i64 { return 25i64 }
    if f::<pick_iflet_bool(false)>([0u8; 1]) != 1i64 { return 26i64 }
    if f::<pick_iflet_char('k')>([0u8; 7]) != 7i64 { return 27i64 }
    if f::<pick_iflet_char('z')>([0u8; 2]) != 2i64 { return 28i64 }
    if f::<sum_whilelet(4usize)>([0u8; 6]) != 6i64 { return 29i64 }
    return 0i64
}
"#;

const MAIN_LEN: &str = r#"
fn main() i64 {
    let a1: [u8; PIL.a] = [0u8; 5]
    if a1[4] != 0u8 { return 1i64 }
    let a2: [u8; PIL.b] = [0u8; 4]
    if a2[3] != 0u8 { return 2i64 }
    let a3: [u8; PILE.a] = [0u8; 9]
    if a3[8] != 0u8 { return 3i64 }
    let a4: [u8; PILE.b] = [0u8; 4]
    if a4[3] != 0u8 { return 4i64 }
    let a5: [u8; PILG1.a] = [0u8; 5]
    if a5[4] != 0u8 { return 5i64 }
    let a6: [u8; PILG1.b] = [0u8; 5]
    if a6[4] != 0u8 { return 6i64 }
    let a7: [u8; PILG2.a] = [0u8; 7]
    if a7[6] != 0u8 { return 7i64 }
    let a8: [u8; PILG2.b] = [0u8; 2]
    if a8[1] != 0u8 { return 8i64 }
    let a9: [u8; PLE.a] = [0u8; 4]
    if a9[3] != 0u8 { return 9i64 }
    let a10: [u8; PLE.b] = [0u8; 5]
    if a10[4] != 0u8 { return 10i64 }
    let a11: [u8; PLEE.a] = [0u8; 8]
    if a11[7] != 0u8 { return 11i64 }
    let a12: [u8; PLEE.b] = [0u8; 9]
    if a12[8] != 0u8 { return 12i64 }
    let a13: [u8; PLEG1.a] = [0u8; 5]
    if a13[4] != 0u8 { return 13i64 }
    let a14: [u8; PLEG1.b] = [0u8; 5]
    if a14[4] != 0u8 { return 14i64 }
    let a15: [u8; PLEG2.a] = [0u8; 6]
    if a15[5] != 0u8 { return 15i64 }
    let a16: [u8; PLEG2.b] = [0u8; 7]
    if a16[6] != 0u8 { return 16i64 }
    let a17: [u8; PWL.a] = [0u8; 6]
    if a17[5] != 0u8 { return 17i64 }
    let a18: [u8; PWL.b] = [0u8; 3]
    if a18[2] != 0u8 { return 18i64 }
    let a19: [u8; PWL2.a] = [0u8; 1]
    if a19[0] != 0u8 { return 19i64 }
    let a20: [u8; PWL2.b] = [0u8; 1]
    if a20[0] != 0u8 { return 20i64 }
    let b1: [u8; pick_iflet(2usize)] = [0u8; 10]
    if b1[9] != 0u8 { return 21i64 }
    let b2: [u8; pick_iflet(3usize)] = [0u8; 20]
    if b2[19] != 0u8 { return 22i64 }
    let b3: [u8; pick_letelse(2usize)] = [0u8; 3]
    if b3[2] != 0u8 { return 23i64 }
    let b4: [u8; pick_letelse(3usize)] = [0u8; 7]
    if b4[6] != 0u8 { return 24i64 }
    let b5: [u8; pick_iflet_bool(true)] = [0u8; 2]
    if b5[1] != 0u8 { return 25i64 }
    let b6: [u8; pick_iflet_bool(false)] = [0u8; 1]
    if b6[0] != 0u8 { return 26i64 }
    let b7: [u8; pick_iflet_char('k')] = [0u8; 7]
    if b7[6] != 0u8 { return 27i64 }
    let b8: [u8; pick_iflet_char('z')] = [0u8; 2]
    if b8[1] != 0u8 { return 28i64 }
    let b9: [u8; sum_whilelet(4usize)] = [0u8; 6]
    if b9[5] != 0u8 { return 29i64 }
    return 0i64
}
"#;

#[test]
fn const_pattern_stmts_const_generic_run() {
    let src = format!("{DEFS}{MAIN_GENERIC}");
    let (c, out, err) = run_args("generic", &src, &["--run"]);
    assert_eq!(
        c,
        Some(0),
        "聚合返回 const fn 的 if let/while let/let else 应运行 exit 0：{out}{err}"
    );
}

#[test]
fn const_pattern_stmts_array_len_run() {
    let src = format!("{DEFS}{MAIN_LEN}");
    let (c, out, err) = run_args("len", &src, &["--run"]);
    assert_eq!(
        c,
        Some(0),
        "数组长度路径的 if let/while let/let else 应运行 exit 0：{out}{err}"
    );
}

#[test]
fn const_pattern_stmts_generic_enum_run() {
    let src = format!(
        r#"{defs}
enum Maybe<T> {{
    None,
    Some(T)
}}
const fn mk_gen_enum(x: usize) Pair {{
    let m = Maybe::<usize>::Some(x)
    return match m {{
        Maybe::<usize>::None => Pair(1usize, 2usize),
        Maybe::<usize>::Some(v) => Pair(v, v + 1usize)
    }}
}}
const fn mk_gen_iflet(x: usize) Pair {{
    let m = Maybe::<usize>::Some(x)
    let mut r = 0usize
    if let Maybe::<usize>::Some(v) = m {{
        r = v + 2usize
    }} else {{
        r = 9usize
    }}
    return Pair(r, x)
}}
fn f<const N: usize>(x: [u8; N]) i64 {{ return N as i64 }}
fn main() i64 {{
    if f::<mk_gen_enum(5usize).a>([0u8; 5]) != 5i64 {{ return 1i64 }}
    if f::<mk_gen_enum(5usize).b>([0u8; 6]) != 6i64 {{ return 2i64 }}
    if f::<mk_gen_iflet(5usize).a>([0u8; 7]) != 7i64 {{ return 3i64 }}
    if f::<mk_gen_iflet(5usize).b>([0u8; 5]) != 5i64 {{ return 4i64 }}
    return 0i64
}}
"#,
        defs = DEFS
    );
    let (c, out, err) = run_args("generic-enum", &src, &["--run"]);
    assert_eq!(
        c,
        Some(0),
        "泛型枚举模式应经 mono 重写后在聚合返回符号求值可用：{out}{err}"
    );
    let src_len = format!(
        r#"{defs}
enum Maybe<T> {{
    None,
    Some(T)
}}
const fn mk_gen_enum(x: usize) Pair {{
    let m = Maybe::<usize>::Some(x)
    return match m {{
        Maybe::<usize>::None => Pair(1usize, 2usize),
        Maybe::<usize>::Some(v) => Pair(v, v + 1usize)
    }}
}}
const PGE: Pair = mk_gen_enum(5usize)
fn main() i64 {{
    let a1: [u8; PGE.a] = [0u8; 5]
    if a1[4] != 0u8 {{ return 1i64 }}
    let a2: [u8; PGE.b] = [0u8; 6]
    if a2[5] != 0u8 {{ return 2i64 }}
    return 0i64
}}
"#,
        defs = DEFS
    );
    let (c2, out2, err2) = run_args("generic-enum-len", &src_len, &["--run"]);
    assert_eq!(
        c2,
        Some(0),
        "泛型枚举模式在数组长度聚合路径应可用：{out2}{err2}"
    );
}
