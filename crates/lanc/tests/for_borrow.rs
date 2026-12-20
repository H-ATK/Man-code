//! GAP-03 新一批 R17（2026-12-20）：for 借用遍历——`for x in &v`/`&mut v`（Vec）、`&arr`/`&mut arr`
//! （数组）、`&[T]`/`&mut [T]`（切片）按**元素引用**遍历；非 Copy 元素（String/Vec/含堆结构体）可读/可改；
//! 循环期间容器被借用（改/移容器 → `E-BORROW-CONFLICT`；`&mut` 借用期间读容器也拒绝）；循环出口释放
//! （循环后可继续用容器）。
//!
//! 规则（check.rs ForEach ↔ lower.rs for_each_mode 一致）：
//! - `&Vec<T>` → x: `&T`；`&mut Vec<T>` → x: `&mut T`（**含 Copy 元素也是引用**——Vec 引用迭代是新形态）；
//! - `&[T;N]`/`&[T]`：Copy 元素保持旧「元素复制」（x: T，兼容既有 `for x in &a { s = s + x }`）；
//!   非 Copy 元素 → x: `&T`；
//! - `&mut [T;N]`/`&mut [T]`：Copy 元素保持旧复制（x: T，兼容既有 `for x in &mut a2 { if x == 2 .. }`）；
//!   非 Copy 元素 → x: `&mut T`；
//! - 值遍历（`v`/`arr`/切片值）仍仅 Copy 元素（元素复制）；非 Copy 明确拒绝并提示改用 `for x in &v`/`&mut v`。
//!
//! 实现要点（P-74）：借用遍历的迭代器临时命名为 `<for-iter>`（**不能叫 `tmp`**：借用检查对 `tmp` 持有者
//! 按语句作用域释放，循环内改/移容器将不被拒绝 → 悬垂）；循环出口 `StorageDead(<for-iter>)` 释放借用；
//! x 是循环体作用域内的 `<for-elem-ref>`（每轮 `x = ref (elem)`），循环体末 StorageDead；`&mut` 下
//! `*x = new` 走既有引用写回/旧值析构路径。
//!
//! 边界（如实）：`&mut` 借用期间**读**容器被拒（如循环内 `vec_len(v)`；Rust 同语义）；Copy 元素的 `&arr`/
//! `&mut arr` 仍是复制（不能经 x 修改数组；沿用旧语义）；`for x in v` 非 Copy 仍不支持（不消费容器）；
//! 不支持边遍历边增删（借用冲突）；非 Copy 元素按引用遍历时的 `x.field = ..`（非 `*x` 整体写）未验证；
//! 动态下标/切片借用别名更广场景仍属 GAP-03 其他项；诊断码仍 102（无新码）、内建名仍 32 行。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) {
    let d = std::env::temp_dir().join("lanc-for-borrow").join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir().join("lanc-for-borrow").join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-for-borrow-home-{tag}"));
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

const POS_SRC: &str = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct P {
    k: i64,
    s: String
}

fn sum_slice(xs: &[String]) i64 {
    let mut t: i64 = 0i64
    for x in xs {
        t = t + string_len(*x) as i64
    }
    return t
}

fn bump_slice(xs: &mut [String]) {
    for x in xs {
        *x = string_from("zzzz")
    }
}

fn main() i64 {
    // 1) &Vec<String>：x: &String（非 Copy 元素共享借用）；循环后可继续改 v（借用已释放）
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from("aa"))
    vec_push(v, string_from("bbb"))
    let mut t: i64 = 0i64
    for x in &v {
        t = t + string_len(*x) as i64
    }
    if t != 5i64 { return 1i64 }
    vec_push(v, string_from("c"))
    if vec_len(v) != 3usize { return 2i64 }

    // 2) &Vec<i64>：x: &i64，*x 读
    let mut vi: Vec<i64> = vec_new()
    vec_push(vi, 1i64)
    vec_push(vi, 2i64)
    let mut s: i64 = 0i64
    for x in &vi {
        s = s + *x
    }
    if s != 3i64 { return 3i64 }

    // 3) &mut Vec<i64>：*x 赋值；continue 跳过
    for x in &mut vi {
        if *x == 2i64 { continue }
        *x = *x * 10i64
    }
    if vi[0] != 10i64 || vi[1] != 2i64 { return 4i64 }

    // 4) &mut Vec<String>：*x = new（析构旧值）；循环后可继续用 v
    let mut t2: i64 = 0i64
    for x in &mut v {
        *x = string_from("cccc")
        t2 = t2 + string_len(*x) as i64
    }
    if t2 != 12i64 { return 5i64 }

    // 5) &arr 非 Copy：x: &String
    let arr: [String; 2] = [string_from("aa"), string_from("bbb")]
    let mut t3: i64 = 0i64
    for x in &arr {
        t3 = t3 + string_len(*x) as i64
    }
    if t3 != 5i64 { return 6i64 }

    // 6) &mut arr 非 Copy：*x = new；循环后可读数组
    let mut arr2: [String; 2] = [string_from("a"), string_from("b")]
    for x in &mut arr2 {
        *x = string_from("qq")
    }
    if string_len(arr2[0]) != 2usize || string_len(arr2[1]) != 2usize { return 7i64 }

    // 7) &[String] / &mut [String] 参数（切片引用元素借用）
    if sum_slice(&arr) != 5i64 { return 8i64 }
    bump_slice(&mut arr2)
    if string_len(arr2[0]) != 4usize { return 9i64 }
    if string_len(arr2[1]) != 4usize { return 10i64 }

    // 8) 元素字段：&Vec<P> → x: &P，x.k / x.s；&mut Vec<P> → *x = P(..)
    let mut vp: Vec<P> = vec_new()
    vec_push(vp, P(7i64, string_from("aa")))
    let mut t4: i64 = 0i64
    for x in &vp {
        t4 = t4 + x.k + string_len(x.s) as i64
    }
    if t4 != 9i64 { return 11i64 }
    for x in &mut vp {
        *x = P(9i64, string_from("bbbb"))
    }
    let mut t5: i64 = 0i64
    for x in &vp {
        t5 = t5 + x.k + string_len(x.s) as i64
    }
    if t5 != 13i64 { return 12i64 }

    // 9) Copy 兼容：&arr / &mut arr 的 Copy 元素仍是复制（x: i64），沿用旧语义
    let mut ca: [i64; 3] = [1i64, 2i64, 3i64]
    let mut c: i64 = 0i64
    for x in &ca {
        c = c + x
    }
    if c != 6i64 { return 13i64 }
    let mut c2: i64 = 0i64
    for x in &mut ca {
        if x == 2i64 { continue }
        c2 = c2 + x
    }
    if c2 != 4i64 { return 14i64 }

    // 10) 嵌套共享借用（&v 里再 &v）；之后仍可改 vi
    let mut t6: i64 = 0i64
    for x in &vi {
        for y in &vi {
            t6 = t6 + *x + *y
        }
    }
    if t6 != 48i64 { return 15i64 }
    vec_push(vi, 5i64)
    if vec_len(vi) != 3usize { return 16i64 }
    return 0i64
}
"#;

#[test]
fn for_borrow_reads_and_mutates_by_element_reference() {
    prepare("pos");
    let src = source("pos", "for_borrow_pos.man", POS_SRC);
    let home = target_home("pos");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "for 借用遍历正例应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn for_borrow_rejects_container_mutation_and_value_non_copy() {
    prepare("neg");
    let home = target_home("neg");
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "shared_vec_push.man",
            r#"fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    let mut t: i64 = 0i64
    for x in &v {
        vec_push(v, 2i64)
        t = t + *x
    }
    return t
}
"#,
            "E-BORROW-CONFLICT",
            "无法写入 `v`：它正被 `&v` 借用",
        ),
        (
            "mut_vec_push.man",
            r#"fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    for x in &mut v {
        *x = 5i64
        vec_push(v, 2i64)
    }
    return 0i64
}
"#,
            "E-BORROW-CONFLICT",
            "无法写入 `v`：它正被 `&mut v` 借用",
        ),
        (
            "mut_vec_read.man",
            r#"fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    for x in &mut v {
        *x = 5i64
        let n: usize = vec_len(v)
        if n == 0usize { return 1i64 }
    }
    return 0i64
}
"#,
            "E-BORROW-CONFLICT",
            "无法读取 `v`：它正被 `&mut v` 借用",
        ),
        (
            "mut_arr_write.man",
            r#"fn main() i64 {
    let mut arr: [String; 2] = [string_from("aa"), string_from("bb")]
    for x in &mut arr {
        *x = string_from("cccc")
        arr[1] = string_from("zz")
    }
    return 0i64
}
"#,
            "E-BORROW-CONFLICT",
            "无法写入 `arr[…]`：它正被 `&mut arr` 借用",
        ),
        (
            "shared_arr_write.man",
            r#"fn main() i64 {
    let mut arr: [String; 2] = [string_from("aa"), string_from("bb")]
    for x in &arr {
        arr[1] = string_from("zz")
        if string_len(*x) == 0usize { return 1i64 }
    }
    return 0i64
}
"#,
            "E-BORROW-CONFLICT",
            "无法写入 `arr[…]`：它正被 `&arr` 借用",
        ),
        (
            "nested_mut_shared.man",
            r#"fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    for x in &mut v {
        for y in &v {
            *x = *x + *y
        }
    }
    return 0i64
}
"#,
            "E-BORROW-CONFLICT",
            "`&mut v` 与 `&v` 冲突",
        ),
        (
            "value_vec_non_copy.man",
            r#"fn main() i64 {
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from("aa"))
    let mut t: i64 = 0i64
    for x in v {
        t = t + string_len(x) as i64
    }
    return t
}
"#,
            "E-UNSUPPORTED",
            "改为借用遍历：`for x in &v`",
        ),
        (
            "value_arr_non_copy.man",
            r#"fn main() i64 {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    let mut t: i64 = 0i64
    for x in a {
        t = t + string_len(x) as i64
    }
    return t
}
"#,
            "E-UNSUPPORTED",
            "改为借用遍历：`for x in &v`",
        ),
    ];
    for (name, body, code, needle) in cases {
        let src = source("neg", name, body);
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
        assert!(err.contains(needle), "[{name}] 应含「{needle}」：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}
