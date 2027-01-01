//! GL-11c（2027-01-01）：`Box(pat)` 解构模式——`let Box(x) = b` 移动盒内值并释放外壳
//! （resolve 去糖为 `let tmp = b; let inner = box_take(tmp); <绑定>`）：`[mut] x` / `_` / 元组模式 /
//! 嵌套 `Box(...)` / 元组模式元素里的 `Box(...)`（`let (Box(p), q) = ...`）；泛型函数 `fn take<T>(b: Box<T>) T`；
//! 负例：非 `Box` 初值 → `E-TYPE-MISMATCH`（`box_take` 参数诊断）、解构后二次使用 → `E-USE-AFTER-MOVE`、
//! `Box()` 空模式/嵌套前 `mut` → `E-PARSE-TOKEN`；IR 断言 `malloc` + `free`（外壳释放）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-boxpat-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-boxpat-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-boxpat-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_in(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .env("MAN_HOME", home)
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

/// 正例：`let Box(x)`（Copy / 非 Copy `String` 字段）、`mut` 重新赋值、盒内元组、嵌套 `Box(Box(x))`、
/// `Box(_)`、`(Box(p), q)` 元组内含盒、泛型 `take<T>`、循环体内每次 `box_new` + 解构；IR 有 `malloc`+`free`。
#[test]
fn box_pattern_destructures_values_and_frees_shell() {
    prepare("pos");
    let home = target_home("pos");
    let text = format!(
        "{HDR}{}",
        r#"struct P {
    x: i64,
    y: i64,
}

struct S {
    name: String,
    n: i64,
}

fn take<T>(b: Box<T>) T {
    let Box(x) = b
    return x
}

fn main() i64 {
    let b: Box<P> = box_new(P(1i64, 2i64))
    let Box(p) = b
    if p.x != 1i64 { return 1i64 }
    if p.y != 2i64 { return 2i64 }
    let b2: Box<S> = box_new(S(string_from("hi"), 5i64))
    let Box(s) = b2
    if string_len(s.name) != 2usize { return 3i64 }
    if s.n != 5i64 { return 4i64 }
    let Box(mut x) = box_new(9i64)
    x = x + 1i64
    if x != 10i64 { return 5i64 }
    let Box((a, bb)) = box_new((1i64, 2i64))
    if a != 1i64 { return 6i64 }
    if bb != 2i64 { return 7i64 }
    let Box(Box(inner)) = box_new(box_new(9i64))
    if inner != 9i64 { return 8i64 }
    let Box(_) = box_new(string_from("gone"))
    let (Box(p2), q) = (box_new(7i64), 8i64)
    if p2 != 7i64 { return 9i64 }
    if q != 8i64 { return 10i64 }
    if take::<i64>(box_new(42i64)) != 42i64 { return 11i64 }
    let mut sum: i64 = 0i64
    let mut i: i64 = 0i64
    while i < 3i64 {
        let Box(v) = box_new(i)
        sum += v
        i += 1i64
    }
    if sum != 3i64 { return 12i64 }
    return 0i64
}
"#
    );
    let src = source("pos", "box_pattern.man", &text);
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "Box 解构程序应运行返回 0：stdout={out} stderr={err}"
    );
    // IR：每次解构（box_take）释放外壳 → main 内既有 malloc 也有 free。
    let (ic, ir, ierr) = run_in(&home, &["--emit-ir", src.to_str().expect("utf8")]);
    assert_eq!(ic, Some(0), "--emit-ir 应成功：{ierr}");
    let main_start = ir.find("define i64 @main() {").expect("IR 缺 main");
    let body = &ir[main_start..];
    assert!(
        body.contains("call ptr @malloc") && body.contains("call void @free"),
        "Box 解构 IR 应有 malloc + free（外壳释放）：\n{body}"
    );
}

/// 负例：非 Box 初值 / 解构后二次使用 / 空 `Box()` / 嵌套前 `mut` 均显式报错。
#[test]
fn box_pattern_errors_are_explicit() {
    prepare("neg");
    let home = target_home("neg");
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "not_box",
            "E-TYPE-MISMATCH",
            "Box<T>",
            "fn main() i64 {\n    let Box(x) = 5i64\n    return x\n}\n",
        ),
        (
            "use_after_move",
            "E-USE-AFTER-MOVE",
            "已 move",
            "fn main() i64 {\n    let b: Box<i64> = box_new(7i64)\n    let Box(x) = b\n    let y: Box<i64> = b\n    return x + box_take(y)\n}\n",
        ),
        (
            "empty",
            "E-PARSE-TOKEN",
            "`Box(...)` 模式里需要变量名",
            "fn main() i64 {\n    let Box() = box_new(1i64)\n    return 0i64\n}\n",
        ),
        (
            "mut_nested",
            "E-PARSE-TOKEN",
            "嵌套模式前不能写 `mut`",
            "fn main() i64 {\n    let Box(mut (a, b)) = box_new((1i64, 2i64))\n    return a\n}\n",
        ),
    ];
    for (tag, code, msg, body) in cases {
        let text = format!("{HDR}{body}");
        let src = source("neg", &format!("box_pattern_{tag}.man"), &text);
        let (c, _, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应报错：{err}");
        assert!(
            err.contains(code) && err.contains(msg),
            "[{tag}] 应含 `{code}` 与 `{msg}`：{err}"
        );
    }
}
