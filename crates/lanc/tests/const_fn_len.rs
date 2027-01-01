//! 2027-01-02 GL-11a：普通数组长度/重复次数中的 `const fn` 调用（简单控制流 v1）。
//!
//! 覆盖：结构体字段长度、顶层 const 长度、数组/重复次数、组合表达式、简单 `if`/`else`；
//! 非 const/循环体/arity/未使用参数错误/递归边界显式诊断。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-fn-len-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-const-fn-len-home-{tag}"));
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
fn const_fn_calls_in_length_positions_run() {
    const SRC: &str = r#"
const fn add(a: usize, b: usize) usize {
    let c = a + b
    return c
}
const fn twice(x: usize) usize {
    return x * 2usize
}
const fn maxv(a: usize, b: usize) usize {
    if a > b { return a }
    return b
}
const fn pick(x: usize) usize {
    if x == 0usize {
        return 10usize
    } else if x == 1usize {
        return 20usize
    } else {
        return 30usize
    }
    return 99usize
}
struct Buf { data: [u8; add(2usize, 3usize)] }
struct BufMax { data: [u8; maxv(3usize, 7usize)] }
const N: usize = twice(4usize)
const ARR: [i64; N] = [0i64; N]
fn main() i64 {
    let b: Buf = Buf([0u8; 5])
    if b.data[4] != 0u8 { return 1i64 }
    if N != 8usize { return 2i64 }
    if ARR[0] != 0i64 { return 3i64 }
    let a: [u8; add(1usize, 2usize) + 1usize] = [0u8; 4]
    if a[3] != 0u8 { return 4i64 }
    let r: [i64; twice(2usize)] = [7i64; 4]
    if r[3] != 7i64 { return 5i64 }
    let m: BufMax = BufMax([0u8; 7])
    if m.data[6] != 0u8 { return 6i64 }
    let p: [u8; pick(1usize)] = [0u8; 20]
    if p[19] != 0u8 { return 7i64 }
    let q: [i64; pick(2usize)] = [9i64; 30]
    if q[29] != 9i64 { return 8i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("run", SRC, "--run");
    assert_eq!(
        c,
        Some(0),
        "数组长度/重复次数/const 初始值里的 const fn 调用应 exit 0：{out}{err}"
    );
}

#[test]
fn const_fn_len_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "non_const",
            "fn helper(x: usize) usize { return x }\nfn main() i64 { let a: [u8; helper(2usize)] = [0u8; 2]\n return 0i64 }\n",
            "E-UNSUPPORTED",
            "不是本文件可调用的非泛型 const fn",
        ),
        (
            "loop_body",
            "const fn loop_body(x: usize) usize { loop { return x } }\nfn main() i64 { let a: [u8; loop_body(2usize)] = [0u8; 2]\n return 0i64 }\n",
            "E-UNSUPPORTED",
            "暂只支持",
        ),
        (
            "arity",
            "const fn one(x: usize) usize { return x }\nfn main() i64 { let a: [u8; one()] = [0u8; 1]\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "需要 1 个实参",
        ),
        (
            "unused_arg_error",
            "const fn ignore(x: usize) usize { return 1usize }\nfn main() i64 { let a: [u8; ignore(1usize / 0usize)] = [0u8; 1]\n return 0i64 }\n",
            "E-UNSUPPORTED",
            "除零",
        ),
        (
            "recursion",
            "const fn rec(x: usize) usize { return rec(x) }\nfn main() i64 { let a: [u8; rec(1usize)] = [0u8; 1]\n return 0i64 }\n",
            "E-UNSUPPORTED",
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
