//! B2-R11（GAP-03 字段级混合路径扩展）：**常量下标数组元素**的字段级运行时 drop 标志——
//! `if c { let x = p.arr[0] }` / `if c { let x = a[1] }` / 嵌套 `p.qs[0].s` 在 c=false 路径不再泄漏元素
//! （作用域末/覆盖旧值按 `<fflag:#根:名.#i>` 守卫析构该元素；c=true 由 x 接管、守卫跳过不双 free）；
//! 覆盖 `p.arr[0] = new` / `a[1] = new`、整数组 `p.arr`/`a` 条件 move、条件 move 后读**兄弟元素**（R12 元素级跟踪）均验证；
//! 动态下标 `a[i]`（`i` 非字面量）仍走旧保守路径（move 记整根 → c=false 泄漏、不双 free；之后读仍 `E-USE-AFTER-MOVE`）——边界。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join("lanc-array-elem-flags").join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir().join("lanc-array-elem-flags").join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-array-elem-flags-home-{tag}"));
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

fn prog(parts: &[&str], main_body: &str) -> String {
    format!(
        "{HDR}{}\nfn main() i64 {{\n{main_body}\n}}\n",
        parts.join("\n")
    )
}

/// 正例：结构体数组字段 `p.arr[0]`、根数组 `a[1]`、互斥两元素、嵌套 `p.qs[0].s`、第二元素、整数组字段/根条件 move、
/// 条件 move 后读兄弟元素；两路 `--run` exit 0 + MIR 元素守卫形状。
#[test]
fn const_index_conditional_element_move_uses_drop_flags() {
    prepare("pos");
    let home = target_home("pos");
    let text = prog(
        &[r#"struct P {
    arr: [String; 2],
    n: i64
}
struct Q {
    s: String,
    n: i64
}
struct W {
    qs: [Q; 2],
    k: String
}
fn field(c: bool) i64 {
    let p: P = P([string_from("aa"), string_from("bb")], 1i64)
    if c {
        let x: String = p.arr[0]
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.n
}
fn root(c: bool) i64 {
    let a: [String; 3] = [string_from("aa"), string_from("bb"), string_from("cc")]
    if c {
        let x: String = a[1]
        if string_len(x) != 2usize { return 1i64 }
    }
    return 0i64
}
fn two(c: bool) i64 {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    let mut k: i64 = 0i64
    if c {
        let x: String = a[0]
        k = string_len(x) as i64
    } else {
        let y: String = a[1]
        k = string_len(y) as i64
    }
    return k
}
fn nested(c: bool) i64 {
    let w: W = W([Q(string_from("aa"), 1i64), Q(string_from("bb"), 2i64)], string_from("cc"))
    if c {
        let x: String = w.qs[0].s
        if string_len(x) != 2usize { return 1i64 }
    }
    return w.qs[1].n
}
fn second(c: bool) i64 {
    let p: P = P([string_from("aa"), string_from("bb")], 1i64)
    if c {
        let x: String = p.arr[1]
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.n
}
fn whole_field(c: bool) i64 {
    let p: P = P([string_from("aa"), string_from("bb")], 1i64)
    if c {
        let x: [String; 2] = p.arr
        if string_len(x[0]) != 2usize { return 1i64 }
    }
    return p.n
}
fn whole_root(c: bool) i64 {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    if c {
        let x: [String; 2] = a
        if string_len(x[0]) != 2usize { return 1i64 }
    }
    return 0i64
}
fn sibling(c: bool) i64 {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    if c {
        let x: String = a[0]
        if string_len(x) != 2usize { return 1i64 }
    }
    return string_len(a[1]) as i64
}
"#],
        r#"    if field(false) != 1i64 { return 1i64 }
    if field(true) != 1i64 { return 2i64 }
    if root(false) != 0i64 { return 3i64 }
    if root(true) != 0i64 { return 4i64 }
    if two(false) != 2i64 { return 5i64 }
    if two(true) != 2i64 { return 6i64 }
    if nested(false) != 2i64 { return 7i64 }
    if nested(true) != 2i64 { return 8i64 }
    if second(false) != 1i64 { return 9i64 }
    if second(true) != 1i64 { return 10i64 }
    if whole_field(false) != 1i64 { return 11i64 }
    if whole_field(true) != 1i64 { return 12i64 }
    if whole_root(false) != 0i64 { return 13i64 }
    if whole_root(true) != 0i64 { return 14i64 }
    if sibling(false) != 2i64 { return 15i64 }
    if sibling(true) != 2i64 { return 16i64 }
    return 0i64"#,
    );
    let src = source("pos", "array_elem_flags.man", &text);
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "常量下标元素条件 move 应两路 exit 0：{out}{err}"
    );
    let (c2, mir, e2) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(c2, Some(0), "应能 --emit-mir：{e2}");
    assert!(
        mir.matches(".arr[").count() >= 2 && mir.matches(".qs[").count() >= 1,
        "应有数组元素守卫/静态 drop（.arr[ / .qs[）：{mir}"
    );
    assert!(
        mir.matches("switch copy _").count() >= 12,
        "应有多个元素/整根守卫 switch：{mir}"
    );
    assert!(
        mir.matches("= const false").count() >= 4,
        "元素 move 应清对应 flag（= const false）：{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 续：覆盖 `p.arr[0] = new` / `a[1] = new` / 嵌套 `p.qs[0] = Q(..)` 按 flag 守卫旧元素（防双 free，随后置 true）；
/// 负例：条件 move 后读同元素 / 整数组移出后读元素 / 条件 move 后动态下标读 → `E-USE-AFTER-MOVE`；
/// 边界：动态下标 move `a[i]` 仍旧保守路径（check 0、两路 run 0、不双 free）。
#[test]
fn const_index_conditional_move_overwrite_and_boundaries() {
    prepare("neg");
    let home = target_home("neg");
    let text = prog(
        &[r#"struct P {
    arr: [String; 2],
    n: i64
}
struct Q {
    s: String,
    n: i64
}
struct W {
    qs: [Q; 2],
    k: String
}
fn overwrite_field(c: bool) i64 {
    let mut p: P = P([string_from("aa"), string_from("bb")], 1i64)
    if c {
        let x: String = p.arr[0]
        if string_len(x) != 2usize { return 1i64 }
    }
    p.arr[0] = string_from("zzz")
    if string_len(p.arr[0]) != 3usize { return 2i64 }
    return string_len(p.arr[1]) as i64
}
fn overwrite_root(c: bool) i64 {
    let mut a: [String; 2] = [string_from("aa"), string_from("bb")]
    if c {
        let x: String = a[1]
        if string_len(x) != 2usize { return 1i64 }
    }
    a[1] = string_from("zzz")
    if string_len(a[1]) != 3usize { return 2i64 }
    return string_len(a[0]) as i64
}
fn nested_assign(c: bool) i64 {
    let mut w: W = W([Q(string_from("aa"), 1i64), Q(string_from("bb"), 2i64)], string_from("cc"))
    if c {
        let x: String = w.qs[0].s
        if string_len(x) != 2usize { return 1i64 }
    }
    w.qs[0] = Q(string_from("zzz"), 9i64)
    if string_len(w.qs[0].s) != 3usize { return 2i64 }
    return w.qs[1].n
}
"#],
        r#"    if overwrite_field(false) != 2i64 { return 1i64 }
    if overwrite_field(true) != 2i64 { return 2i64 }
    if overwrite_root(false) != 2i64 { return 3i64 }
    if overwrite_root(true) != 2i64 { return 4i64 }
    if nested_assign(false) != 2i64 { return 5i64 }
    if nested_assign(true) != 2i64 { return 6i64 }
    return 0i64"#,
    );
    let src = source("neg", "array_elem_overwrite.man", &text);
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "元素覆盖旧值应两路 exit 0：{out}{err}");

    let cases = [
        (
            "use_same.man",
            r#"struct P { arr: [String; 2], n: i64 }
fn main() i64 {
    let p: P = P([string_from("aa"), string_from("bb")], 1i64)
    let c: bool = false
    if c { let x: String = p.arr[0] }
    return string_len(p.arr[0]) as i64
}
"#,
            "E-USE-AFTER-MOVE",
        ),
        (
            "use_whole.man",
            r#"fn main() i64 {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    let c: bool = false
    if c { let x: [String; 2] = a }
    return string_len(a[1]) as i64
}
"#,
            "E-USE-AFTER-MOVE",
        ),
        (
            "use_dynamic.man",
            r#"fn main() i64 {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    let c: bool = false
    if c { let x: String = a[0] }
    let i: usize = 1usize
    return string_len(a[i]) as i64
}
"#,
            "E-USE-AFTER-MOVE",
        ),
    ];
    for (name, body, code) in cases {
        let s = source("neg", name, body);
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
    }

    // 边界：动态下标 move（`a[i]`，i 非字面量）仍走旧保守路径（move 记整根；不装元素 flag）——两路 run 0、不双 free；
    // 泄漏仍在（c=false 整数组跳过；c=true 其余元素跳过）——如实登记，动态下标元素级 flag 未做。
    let dyn_prog = format!(
        "{HDR}fn run_dyn(c: bool, i: usize) i64 {{\n    let a: [String; 3] = [string_from(\"aa\"), string_from(\"bb\"), string_from(\"cc\")]\n    if c {{\n        let x: String = a[i]\n        if string_len(x) != 2usize {{ return 1i64 }}\n    }}\n    return 0i64\n}}\nfn main() i64 {{\n    if run_dyn(false, 0usize) != 0i64 {{ return 1i64 }}\n    if run_dyn(true, 1usize) != 0i64 {{ return 2i64 }}\n    return 0i64\n}}\n"
    );
    let dsrc = source("neg", "dynamic_boundary.man", &dyn_prog);
    let (dc, dout, derr) = run_in(&home, &["--run", dsrc.to_str().expect("utf8")]);
    assert_eq!(
        dc,
        Some(0),
        "动态下标 move 边界应两路 run 0（旧保守路径；不双 free）：{dout}{derr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}
