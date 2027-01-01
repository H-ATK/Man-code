//! GL-11a（2027-01-01）：`const fn` 内 `if let` / `while let` 常量求值。
//!
//! `if let` 去糖为 `match e { P => { then }, _ => { else } }`（两臂 Block）；`while let` 去糖为
//! `loop { if let P = e { body } else { break } }`。常量求值器按语句块求值分支体（尾值丢弃），
//! 命中臂绑定进当前帧、`return`/`break`/`continue` 流照常传播；支持嵌套、`else if let` 链、通配/字面量/变体模式。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-const-fn-iflet-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-fn-iflet-home-{tag}"));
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

/// 正向：`if let`/嵌套/`else`/`else if let`/`while let`（`break`/`continue`）/通配与字面量模式；
/// `const` 初值、`const _: () = assert(...)` 与运行期普通调用结果一致。
#[test]
fn const_fn_if_let_and_while_let_run() {
    let text = r#"#[panic_handler]
fn on_panic() ! { loop { } }

const fn f(o: Option<i64>) i64 {
    if let Option::Some(x) = o {
        let inner: Option<i64> = Option::Some(x + 1i64)
        if let Option::Some(y) = inner {
            return y
        } else {
            return -2i64
        }
    } else {
        return -1i64
    }
}

const fn loop_mix() i64 {
    let mut o: Option<i64> = Option::Some(5i64)
    let mut s = 0i64
    while let Option::Some(x) = o {
        if x == 0i64 {
            break
        }
        if x == 4i64 {
            o = Option::Some(x - 1i64)
            continue
        }
        s += x
        o = Option::Some(x - 1i64)
    }
    return s
}

const fn chain(a: Option<i64>, b: Option<i64>) i64 {
    if let Option::Some(x) = a {
        return x
    } else if let Option::Some(y) = b {
        return y + 10i64
    } else {
        return -1i64
    }
}

const fn wild() i64 {
    let mut n = 1i64
    if let _ = 7i64 {
        n = 4i64
    }
    return n
}

const fn lit(x: i64) i64 {
    if let 3i64 = x {
        return 30i64
    }
    return 0i64
}

const A: i64 = f(Option::Some(4i64))
const B: i64 = f(Option::None)
const C: i64 = loop_mix()
const D: i64 = chain(Option::None, Option::Some(2i64))
const E: i64 = chain(Option::None, Option::None)
const F: i64 = wild()
const G: i64 = lit(3i64)
const H: i64 = lit(4i64)
const _: () = assert(f(Option::Some(1i64)) == 2i64)
const _: () = assert(loop_mix() == 11i64)

fn main() i64 {
    if A != 5i64 { return 1i64 }
    if B != -1i64 { return 2i64 }
    if C != 11i64 { return 3i64 }
    if D != 12i64 { return 4i64 }
    if E != -1i64 { return 5i64 }
    if F != 4i64 { return 6i64 }
    if G != 30i64 { return 7i64 }
    if H != 0i64 { return 8i64 }
    if f(Option::Some(9i64)) != 10i64 { return 9i64 }
    if loop_mix() != 11i64 { return 10i64 }
    return 0i64
}
"#;
    let src = source("const_fn_iflet_pos.man", text);
    let home = target_home("pos");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const fn if let/while let 应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 边界：`if let` 块里的 `break` 在循环外仍拒绝；`while let` 永不退出计入循环 fuel（4096）。
#[test]
fn const_fn_if_let_boundaries() {
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let break_src = format!(
        "{hdr}const fn bad() i64 {{\n    let o: Option<i64> = Option::Some(1i64)\n    if let Option::Some(x) = o {{\n        break\n    }}\n    return 0i64\n}}\nconst X: i64 = bad()\nfn main() i64 {{ return 0i64 }}\n"
    );
    let forever_src = format!(
        "{hdr}const fn spin() i64 {{\n    let o: Option<i64> = Option::Some(1i64)\n    let mut s = 0i64\n    while let Option::Some(x) = o {{\n        s += x\n    }}\n    return s\n}}\nconst X: i64 = spin()\nfn main() i64 {{ return 0i64 }}\n"
    );
    let cases: Vec<(&str, String, &str, &str)> = vec![
        (
            "iflet_break_outside.man",
            break_src,
            "E-UNSUPPORTED",
            "只能出现在循环里",
        ),
        (
            "whilelet_forever.man",
            forever_src,
            "E-UNSUPPORTED",
            "循环迭代预算 4096",
        ),
    ];
    for (name, text, code, needle) in &cases {
        let src = source(name, text);
        let home = target_home("neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错：{err}");
        assert!(err.contains(code), "{name} 应含 {code}：{err}");
        assert!(err.contains(needle), "{name} 应含「{needle}」：{err}");
    }
}
