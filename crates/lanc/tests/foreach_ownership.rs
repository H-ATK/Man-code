//! GL-11a 主线 R15（2026-12-19）：P0 GAP-03 第二刀——for-each 元素所有权收口。
//!
//! 背景（R15 前）：for-each 的语义是**元素复制**、容器不消费（D63）；对 `Copy` 元素正确。
//! 对非 Copy 元素（`String`/`Vec`/含 owned 字段的结构体/枚举）：`Vec<String>` 只读遍历偶然可跑，
//! 但 `let t = s`/`drop(s)` 会因 move_check 的 `<for-elem>` 根标记报 `E-USE-AFTER-MOVE`（误导）；
//! 数组 `[String; 2]` 只读遍历被误报 `E-USE-AFTER-MOVE: tmp`（for-each 把数组拷进临时，再把元素
//! 拷贝当 move 标根）；`&[String]` 切片只读遍历被误报 `E-USE-AFTER-MOVE: <for-iter>`；参数数组
//! `[String;2]` 还出现 `E-DOUBLE-DROP: a` 假阳性；复制所有权本身也不安全。
//!
//! R15：checker 在 `HirStmt::ForEach` 明确拒绝**非 Copy 元素**（`E-UNSUPPORTED`，清晰文案 +
//! 替代方案），不再让下游 move_check 产生假阳性/误导诊断；`Copy` 元素（标量、`&T`/`&str`/
//! `&dyn Trait`、Copy 结构体/数组/元组）的 for-each 全部保留。owned 元素用
//! `for i in 0..len` + `vec_pop`/`vec_remove` 显式处理。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join("lanc-foreach-ownership");
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-foreach-ownership-home-{tag}"));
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

/// Copy 元素：Vec/数组/切片/&[T;N]/Copy 结构体数组/`Vec<&str>`/`Vec<&dyn Trait>` 全部保留。
const COPY_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct P {
    x: i64,
    y: i64,
}

trait Op {
    fn run(&self, x: i64) i64
}

struct Counter {
    v: i64,
}

impl Op for Counter {
    fn run(&self, x: i64) i64 {
        return self.v + x
    }
}

fn sum(xs: &[i64]) i64 {
    let mut s = 0i64
    for x in xs {
        s = s + x
    }
    return s
}

fn main() i64 {
    // Vec<i64>
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 10i64)
    vec_push(v, 20i64)
    let mut n = 0i64
    for x in v {
        n = n + x
    }
    if n != 30i64 { return 1i64 }

    // 数组值 + 切片实参 + &[T;N]
    let a = [1i64, 2i64, 3i64]
    let mut m = 0i64
    for x in a {
        m = m + x
    }
    if m != 6i64 { return 2i64 }
    if sum(&a) != 6i64 { return 3i64 }
    let mut k = 0i64
    for x in &a {
        k = k + x
    }
    if k != 6i64 { return 4i64 }

    // Copy 结构体数组
    let ps = [P(1i64, 2i64), P(3i64, 4i64)]
    let mut q = 0i64
    for p in ps {
        q = q + p.x + p.y
    }
    if q != 10i64 { return 5i64 }

    // Vec<&str>（引用是 Copy）
    let mut vs: Vec<&str> = vec_new()
    vec_push(vs, "ab")
    vec_push(vs, "cde")
    let mut t = 0i64
    for s in vs {
        t = t + s.len as i64
    }
    if t != 5i64 { return 6i64 }

    // Vec<&dyn Trait>（胖引用是 Copy）：只读遍历 + 动态分派
    let c = Counter(5i64)
    let mut vd: Vec<&dyn Op> = vec_new()
    vec_push(vd, &c as &dyn Op)
    vec_push(vd, &c as &dyn Op)
    let mut r = 0i64
    for op in vd {
        r = r + op.run(1i64)
    }
    if r != 12i64 { return 7i64 }
    return 0i64
}
"#;

#[test]
fn copy_element_for_each_forms_run() {
    let src = source("foreach_copy.man", COPY_SRC);
    let home = target_home("copy");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "Copy 元素 for-each 各形态应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn non_copy_element_for_each_is_rejected_cleanly() {
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "vec_string_read.man",
            "fn main() i64 {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_new())\n    let mut n = 0i64\n    for s in v {\n        n = n + string_len(s) as i64\n    }\n    return n\n}\n",
            "`String` 不是 Copy",
        ),
        (
            "array_string_read.man",
            "fn main() i64 {\n    let a = [string_new(), string_new()]\n    let mut n = 0i64\n    for s in a {\n        n = n + string_len(s) as i64\n    }\n    return n\n}\n",
            "`String` 不是 Copy",
        ),
        (
            "slice_string_read.man",
            "fn f(xs: &[String]) i64 {\n    let mut n = 0i64\n    for s in xs {\n        n = n + string_len(s) as i64\n    }\n    return n\n}\nfn main() i64 {\n    let a = [string_new()]\n    return f(&a as &[String])\n}\n",
            "`String` 不是 Copy",
        ),
        (
            "ref_array_string_read.man",
            "fn f(xs: &[String; 2]) i64 {\n    let mut n = 0i64\n    for s in xs {\n        n = n + string_len(s) as i64\n    }\n    return n\n}\nfn main() i64 {\n    let a = [string_new(), string_new()]\n    return f(&a)\n}\n",
            "`String` 不是 Copy",
        ),
        (
            "vec_string_drop.man",
            "fn main() i64 {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_new())\n    for s in v {\n        drop(s)\n    }\n    return 0i64\n}\n",
            "`String` 不是 Copy",
        ),
        (
            "array_string_drop.man",
            "fn main() i64 {\n    let a = [string_new(), string_new()]\n    for s in a {\n        drop(s)\n    }\n    return 0i64\n}\n",
            "`String` 不是 Copy",
        ),
        (
            "vec_of_vec.man",
            "fn main() i64 {\n    let mut v: Vec<Vec<i64>> = vec_new()\n    let mut w: Vec<i64> = vec_new()\n    vec_push(w, 1i64)\n    vec_push(v, w)\n    for x in v {\n    }\n    return 0i64\n}\n",
            "`Vec<i64>` 不是 Copy",
        ),
        (
            "vec_of_enum.man",
            "enum Color { Red, Green }\nfn main() i64 {\n    let mut v: Vec<Color> = vec_new()\n    vec_push(v, Color::Red)\n    for c in v {\n    }\n    return 0i64\n}\n",
            "`Color` 不是 Copy",
        ),
        (
            "vec_of_owned_struct.man",
            "struct Pair { a: String, b: i64 }\nfn main() i64 {\n    let mut v: Vec<Pair> = vec_new()\n    vec_push(v, Pair(string_new(), 1i64))\n    for p in v {\n    }\n    return 0i64\n}\n",
            "`Pair` 不是 Copy",
        ),
    ];
    let home = target_home("neg");
    for (name, body, needle) in cases {
        let src = source(name, body);
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(
            err.contains("E-UNSUPPORTED"),
            "[{name}] 应为 E-UNSUPPORTED：{err}"
        );
        assert!(err.contains(needle), "[{name}] 应含「{needle}」：{err}");
        assert!(
            err.contains("for-each 是元素复制") && err.contains("不是 Copy"),
            "[{name}] 应解释 for-each 元素复制/非 Copy 限制：{err}"
        );
        // R15 前这些形状会落到 move_check 的假阳性：不再出现。
        assert!(
            !err.contains("E-USE-AFTER-MOVE") && !err.contains("E-DOUBLE-DROP"),
            "[{name}] 不应再出现 move_check 假阳性：{err}"
        );
    }
}

/// owned 元素的安全替代：`for i in 0..len` + `vec_pop`/`vec_remove` 显式转移所有权。
const ALT_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from("aa"))
    vec_push(v, string_from("bbb"))
    let n = vec_len(v)
    let mut total = 0i64
    for _i in 0usize..n {
        let s = vec_pop(v)
        total = total + string_len(s) as i64
        drop(s)
    }
    if total != 5i64 { return 1i64 }
    if vec_len(v) != 0usize { return 2i64 }

    // vec_remove 移出指定元素，其余元素保持完好。
    let mut w: Vec<String> = vec_new()
    vec_push(w, string_from("x"))
    vec_push(w, string_from("yy"))
    vec_push(w, string_from("zzz"))
    let got = vec_remove(w, 1usize)
    if string_len(got) as i64 != 2i64 { return 3i64 }
    drop(got)
    if vec_len(w) != 2usize { return 4i64 }
    return 0i64
}
"#;

#[test]
fn owned_element_alternatives_work() {
    let src = source("foreach_alt.man", ALT_SRC);
    let home = target_home("alt");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "owned 元素替代方案（for i + vec_pop/vec_remove）应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}
