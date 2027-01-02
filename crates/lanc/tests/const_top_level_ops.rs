//! 2027-01-02 GL-11a：const 泛型实参顶层（无括号）`==`/`!=`/`&&`/`||`。
//!
//! `<`/`<=`/`>`/`>=`/`>>` 仍须括号（与泛型实参/闭合歧义）；泛型类型实参 `Holder<i64>` 解析不受影响。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-top-level-ops-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-const-top-level-ops-home-{tag}"));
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

const SRC: &str = r#"
const ON: bool = true
const OFF: bool = false
const NA: usize = 3usize
struct Holder<T> { v: T }
fn pick<const B: bool>() i64 {
    if B { return 1i64 }
    return 0i64
}
fn hh<T>() i64 {
    return size_of::<T>() as i64
}
fn is3<const N: usize>() i64 {
    return pick::<N == 3usize>()
}
fn ne4<const N: usize>() i64 {
    return pick::<N != 4usize>()
}
fn logic2<const N: usize>() i64 {
    return pick::<ON && (N == 3usize)>()
}
fn main() i64 {
    if pick::<ON && OFF>() != 0i64 { return 1i64 }
    if pick::<ON || OFF>() != 1i64 { return 2i64 }
    if pick::<true && false>() != 0i64 { return 3i64 }
    if pick::<false || true>() != 1i64 { return 4i64 }
    if pick::<3usize == 3usize>() != 1i64 { return 5i64 }
    if pick::<3usize != 3usize>() != 0i64 { return 6i64 }
    if pick::<NA == 3usize>() != 1i64 { return 7i64 }
    if is3::<3usize>() != 1i64 { return 8i64 }
    if is3::<4usize>() != 0i64 { return 9i64 }
    if ne4::<4usize>() != 0i64 { return 10i64 }
    if ne4::<5usize>() != 1i64 { return 11i64 }
    if logic2::<3usize>() != 1i64 { return 12i64 }
    if hh::<Holder<i64>>() != 8i64 { return 13i64 }
    return 0i64
}
"#;

#[test]
fn const_top_level_logic_and_eq_run() {
    let (c, out, err) = run_args("run", SRC, &["--run"]);
    assert_eq!(
        c,
        Some(0),
        "const 泛型实参顶层 ==/!=/&&/|| 应运行 exit 0：{out}{err}"
    );
}

#[test]
fn const_top_level_generic_type_arg_still_parses() {
    let body = r#"
struct Holder<T> { v: T }
struct Pair<T, U> { a: T, b: U }
fn sz<T>() i64 { return size_of::<T>() as i64 }
fn main() i64 {
    let h: Holder<Pair<i64, u8>> = Holder::<Pair<i64, u8>>(Pair::<i64, u8>(1i64, 2u8))
    if sz::<Holder<Pair<i64, u8>>>() != 16i64 { return 1i64 }
    if h.v.a != 1i64 { return 2i64 }
    return 0i64
}
"#;
    let (c, out, err) = run_args("types", body, &["--run"]);
    assert_eq!(
        c,
        Some(0),
        "泛型类型实参解析不应被 const 运算符影响：{out}{err}"
    );
}
