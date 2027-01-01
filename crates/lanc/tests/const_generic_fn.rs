//! 2027-01-02 GL-11a：const 泛型实参/默认值中的 `const fn` 调用（线性函数体 v1）。
//!
//! 支持本文件非泛型 const fn：参数绑定、简单 `let x = ...`、`return ...`/尾表达式；
//! 递归有界；实参/默认值/布局数组长度内均可用。分支/循环/赋值/普通函数/泛型函数/方法仍显式拒绝。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-generic-fn-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run(tag: &str, body: &str, mode: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-const-generic-fn-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args([mode, p.to_str().expect("utf8")])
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

#[test]
fn const_generic_fn_calls_run() {
    const SRC: &str = r#"
const fn add(a: usize, b: usize) usize {
    let c = a + b
    return c
}
const fn twice(x: usize) usize {
    return x * 2usize
}
const fn yes(flag: bool) bool {
    return flag
}
fn f<const N: usize = twice(3usize)>(x: [u8; N]) i64 {
    return N as i64
}
fn pick<const B: bool>() i64 {
    if B { return 1i64 }
    return 0i64
}
fn main() i64 {
    if f::<add(2usize, 3usize)>([0u8; 5]) != 5i64 { return 1i64 }
    if f::<twice(4usize)>([0u8; 8]) != 8i64 { return 2i64 }
    if f([0u8; 6]) != 6i64 { return 3i64 }
    if pick::<yes(true)>() != 1i64 { return 4i64 }
    if pick::<yes(false)>() != 0i64 { return 5i64 }
    if f::<size_of::<[u8; twice(2usize)]>()>([0u8; 4]) != 4i64 { return 6i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("run", SRC, "--run");
    assert_eq!(
        c,
        Some(0),
        "const fn 作 const 泛型实参/默认值应运行 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "non_const",
            "fn helper(x: usize) usize { return x }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<helper(2usize)>() }\n",
            "E-TYPE-MISMATCH",
            "不是本文件可调用的非泛型 const fn",
        ),
        (
            "branch_body",
            "const fn pick(flag: bool) usize { if flag { return 1usize } return 2usize }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<pick(true)>() }\n",
            "E-TYPE-MISMATCH",
            "暂只支持线性函数体",
        ),
        (
            "arity",
            "const fn one(x: usize) usize { return x }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<one()>() }\n",
            "E-TYPE-MISMATCH",
            "需要 1 个实参",
        ),
        (
            "recursion",
            "const fn rec(x: usize) usize { return rec(x) }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<rec(1usize)>() }\n",
            "E-TYPE-MISMATCH",
            "嵌套过深/存在循环",
        ),
    ];
    for (tag, body, code, needle) in cases {
        let (c, _out, err) = run(tag, body, "--check");
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "[{tag}] 应含 {code} +「{needle}」：{err}"
        );
    }
}
