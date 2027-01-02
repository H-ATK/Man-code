//! 2027-01-02 GL-11a：`const fn` 切片形参 `&[T]`（`&数组` 实参、索引读取、for-each、转传）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn source(tag: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-slice-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join("t.man");
    std::fs::write(&p, text).expect("写源码");
    p
}

fn run(tag: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .env(
            "MAN_HOME",
            std::env::temp_dir().join(format!("lanc-const-slice-home-{tag}")),
        )
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn const_fn_slice_params_run() {
    let text = "#[panic_handler]\nfn on_panic() ! { loop { } }\nconst A: [usize; 3] = [1usize, 2usize, 3usize]\nconst fn sum(s: &[usize]) usize {\n    let mut t: usize = 0usize\n    for x in s {\n        t = t + x\n    }\n    return t\n}\nconst fn first(s: &[usize]) usize {\n    return s[0]\n}\nconst fn again(s: &[usize]) usize {\n    return sum(s)\n}\nconst fn sub(s: &[usize]) usize {\n    let t: &[usize] = s[1..3]\n    return t[0] + t[1]\n}\nconst fn direct_sub(s: &[usize]) usize {\n    let mut t: usize = 0usize\n    for x in s[1..3] {\n        t = t + x\n    }\n    return t\n}\nconst fn local_sub() usize {\n    let a: [usize; 3] = [1usize, 2usize, 3usize]\n    let t = a[0..2]\n    return t[0] + t[1]\n}\nconst V: usize = sum(&A)\nconst W: usize = first(&A)\nconst X: usize = again(&A)\nconst Y: usize = sub(&A)\nconst Q: usize = direct_sub(&A)\nconst Z: usize = local_sub()\nfn main() i64 {\n    if V != 6usize { return 1i64 }\n    if W != 1usize { return 2i64 }\n    if X != 6usize { return 3i64 }\n    if Y != 5usize { return 4i64 }\n    if Q != 5usize { return 5i64 }\n    if Z != 3usize { return 6i64 }\n    return 0i64\n}\n";
    let src = source("run", text);
    let (c, out, err) = run("run", &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "const fn 切片形参应运行成功：{out}{err}");
}

#[test]
fn const_fn_slice_oob_is_rejected() {
    let text = "#[panic_handler]\nfn on_panic() ! { loop { } }\nconst A: [usize; 3] = [1usize, 2usize, 3usize]\nconst fn bad(s: &[usize]) usize {\n    return s[5]\n}\nconst V: usize = bad(&A)\nfn main() i64 {\n    return 0i64\n}\n";
    let src = source("oob", text);
    let (c, out, err) = run("oob", &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "切片常量越界应被拒绝：{out}{err}");
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("下标越界"),
        "应报 E-UNSUPPORTED + 下标越界：{err}"
    );
    let text2 = "#[panic_handler]\nfn on_panic() ! { loop { } }\nconst A: [usize; 3] = [1usize, 2usize, 3usize]\nconst fn bad(s: &[usize]) usize {\n    let t = s[1..9]\n    return t[0]\n}\nconst V: usize = bad(&A)\nfn main() i64 {\n    return 0i64\n}\n";
    let src2 = source("slice_oob", text2);
    let (c2, out2, err2) = run("slice_oob", &["--check", src2.to_str().expect("utf8")]);
    assert_eq!(c2, Some(1), "切片范围越界应被拒绝：{out2}{err2}");
    assert!(
        err2.contains("E-UNSUPPORTED") && err2.contains("切片范围"),
        "应报 E-UNSUPPORTED + 切片范围：{err2}"
    );
}

#[test]
fn const_fn_local_slice_binding_from_array() {
    let text = "#[panic_handler]\nfn on_panic() ! { loop { } }\nconst A: [usize; 3] = [1usize, 2usize, 3usize]\nconst fn local_slice() usize {\n    let a: [usize; 3] = [4usize, 5usize, 6usize]\n    let s: &[usize] = &a\n    let t: &[usize] = &A\n    let mut r: usize = 0usize\n    for x in s {\n        r = r + x\n    }\n    return r + t[0]\n}\nconst V: usize = local_slice()\nfn main() i64 {\n    if V != 16usize { return 1i64 }\n    return 0i64\n}\n";
    let src = source("local_slice", text);
    let (c, out, err) = run("local_slice", &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "const fn 内 &数组 绑定切片局部应成功：{out}{err}"
    );
}
