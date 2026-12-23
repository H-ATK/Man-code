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
//!
//! B2-R24（2026-12-20/21，GL-11c）：**Box 链自动解引用 for-each**——`for x in b`（b: `Box<Vec<T>>`/
//! `Box<[T;N]>`/`Box<Box<...>>`，元素复制，仅 Copy，**不消费 Box**）、`for x in &b`/`&mut b`
//! （Ref 内 Box 链：`&Box<Vec<T>>` → x: `&T`/`&mut T`；`&Box<[T;N]>` Copy → 复制（兼容），非 Copy → `&T`/`&mut T`）；
//! `for (a, b) in b` 元组解构同样适用；循环内写 `*b`/移 `b` → `E-BORROW-CONFLICT`；循环出口释放借用；
//! 值遍历后 b 可继续用（与 `Vec` 值遍历「不消费」一致）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) {
    let d = std::env::temp_dir()
        .join(format!("lanc-for-borrow-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-for-borrow-{}", std::process::id()))
        .join(tag);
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

/// B2-R24（GL-11c）：Box 链自动解引用 for-each——`Box<Vec<i64>>`/`Box<Box<Vec<i64>>>`/`Box<[i64;3]>`/
/// `Box<Vec<(i64,i64)>>` 值遍历（不消费 Box；循环后可再 push/移）；`Box<Vec<String>>`/`Box<Box<Vec<String>>>`/
/// `Box<[String;2]>` 的 `&b`/`&mut b` 借用遍历（读/写 `*x`）；`for (a,c) in b` 元组解构；两路 `--run` exit 0 + MIR 形状。
#[test]
fn box_chain_for_each_value_and_borrow() {
    prepare("box_pos");
    let home = target_home("box_pos");
    let src = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn sum_box_vec() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 3i64)
    vec_push(v, 4i64)
    let mut b: Box<Vec<i64>> = box_new(v)
    let mut n: i64 = 0i64
    for x in b { n = n + x }
    let m: i64 = vec_len(*b) as i64
    vec_push(*b, 5i64)
    for x in &b { n = n + *x }
    let c: Box<Vec<i64>> = b
    let k: i64 = vec_len(*c) as i64
    return n + m + k - 24i64
}

fn mut_box_vec() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    let mut b: Box<Vec<i64>> = box_new(v)
    for x in &mut b { *x = 9i64 }
    let mut n: i64 = 0i64
    for x in &b { n = n + *x }
    return n - 9i64
}

fn box_arr_value() i64 {
    let a: [i64; 3] = [1i64, 2i64, 3i64]
    let b: Box<[i64; 3]> = box_new(a)
    let mut n: i64 = 0i64
    for x in b { n = n + x }
    return n - 6i64
}

fn box_tuple_value() i64 {
    let mut v: Vec<(i64, i64)> = vec_new()
    vec_push(v, (1i64, 2i64))
    vec_push(v, (3i64, 4i64))
    let b: Box<Vec<(i64, i64)>> = box_new(v)
    let mut n: i64 = 0i64
    for (a, c) in b { n = n + a + c }
    return n - 10i64
}

fn box_box_vec_value() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 3i64)
    let b: Box<Vec<i64>> = box_new(v)
    let bb: Box<Box<Vec<i64>>> = box_new(b)
    let mut n: i64 = 0i64
    for x in bb { n = n + x }
    return n - 3i64
}

fn string_boxes() i64 {
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from("ab"))
    vec_push(v, string_from("cde"))
    let mut b: Box<Vec<String>> = box_new(v)
    let mut t: i64 = 0i64
    for x in &b { t = t + string_len(*x) as i64 }
    for x in &mut b { *x = string_from("zz") }
    let mut u: i64 = 0i64
    for x in &b { u = u + string_len(*x) as i64 }
    let b2: Box<Box<Vec<String>>> = box_new(b)
    let mut w: i64 = 0i64
    for x in &b2 { w = w + string_len(*x) as i64 }
    return t + u + w - 13i64
}

fn string_arr_box() i64 {
    let a: [String; 2] = [string_from("a"), string_from("bb")]
    let mut b: Box<[String; 2]> = box_new(a)
    for x in &mut b { *x = string_from("zz") }
    let mut t: i64 = 0i64
    for x in &b { t = t + string_len(*x) as i64 }
    return t - 4i64
}

fn main() i64 {
    if sum_box_vec() != 0i64 { return 1i64 }
    if mut_box_vec() != 0i64 { return 2i64 }
    if box_arr_value() != 0i64 { return 3i64 }
    if box_tuple_value() != 0i64 { return 4i64 }
    if box_box_vec_value() != 0i64 { return 5i64 }
    if string_boxes() != 0i64 { return 6i64 }
    if string_arr_box() != 0i64 { return 7i64 }
    return 0i64
}
"#;
    let f = source("box_pos", "box_foreach_pos.man", src);
    let (c, _o, err) = run_in(&home, &["--check", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应过：{err}");
    let (c, _o, err) = run_in(&home, &["--run", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{err}");
    let (c, mir, err) = run_in(&home, &["--emit-mir", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-mir 应过：{err}");
    assert!(
        mir.matches("ptr.*[").count() >= 4,
        "Box 链 Vec 借用元素地点应沿 Box Deref → Vec ptr → Deref → Index（ptr.*[ ≥4）：\n{mir}"
    );
    assert!(
        mir.matches("ref mut ").count() >= 2,
        "`&mut b`/`&mut Box<[String;2]>` 应产生可变元素引用（ref mut ≥2）：\n{mir}"
    );
    assert!(
        mir.contains("vec_len(copy "),
        "`Box<Vec>` 值遍历/后续 len 应经 Deref 后读 VecLen：\n{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R24 续（边界/负例）：Box 值遍历非 Copy 元素拒绝（提示 `&b`/`&mut b`）；`&b`/`&mut b` 期间写 `*b`
/// 或移 `b` → `E-BORROW-CONFLICT`；`Box<String>` 不可遍历；`for x in *b`（显式解引用值遍历）非 Copy 仍拒。
#[test]
fn box_chain_for_each_boundaries() {
    prepare("box_neg");
    let home = target_home("box_neg");
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let mut cases: Vec<(&str, String, &str)> = Vec::new();
    let box_vec_str = "let mut v: Vec<String> = vec_new()\n    vec_push(v, string_from(\"ab\"))\n    let b: Box<Vec<String>> = box_new(v)\n";
    let box_vec_i64 = "let mut v: Vec<i64> = vec_new()\n    vec_push(v, 3i64)\n    let mut b: Box<Vec<i64>> = box_new(v)\n";
    cases.push((
        "n1_value_box_vec_noncopy.man",
        format!("fn main() i64 {{\n    {box_vec_str}    for x in b {{ let n: i64 = string_len(*x) as i64 }}\n    return 0i64\n}}\n"),
        "值遍历是元素复制",
    ));
    cases.push((
        "n2_value_box_arr_noncopy.man",
        "fn main() i64 {\n    let a: [String; 2] = [string_from(\"a\"), string_from(\"bb\")]\n    let b: Box<[String; 2]> = box_new(a)\n    for x in b { let n: i64 = string_len(*x) as i64 }\n    return 0i64\n}\n".to_string(),
        "值遍历是元素复制",
    ));
    cases.push((
        "n3_value_box_box_noncopy.man",
        format!("fn main() i64 {{\n    {box_vec_str}    let bb: Box<Box<Vec<String>>> = box_new(b)\n    for x in bb {{ let n: i64 = string_len(*x) as i64 }}\n    return 0i64\n}}\n"),
        "值遍历是元素复制",
    ));
    cases.push((
        "n4_box_string.man",
        "fn main() i64 {\n    let b: Box<String> = box_new(string_from(\"ab\"))\n    for x in b { let n: i64 = string_len(*x) as i64 }\n    return 0i64\n}\n".to_string(),
        "只能遍历切片、数组或 `Vec<T>`",
    ));
    cases.push((
        "n5_move_while_shared_borrow.man",
        format!("fn main() i64 {{\n    {box_vec_i64}    let mut n: i64 = 0i64\n    for x in &b {{\n        let c: Box<Vec<i64>> = b\n        n = n + *x\n    }}\n    return n\n}}\n"),
        "E-BORROW-CONFLICT",
    ));
    cases.push((
        "n6_push_while_shared_borrow.man",
        format!("fn main() i64 {{\n    {box_vec_i64}    let mut n: i64 = 0i64\n    for x in &b {{\n        vec_push(*b, 5i64)\n        n = n + *x\n    }}\n    return n - 3i64\n}}\n"),
        "E-BORROW-CONFLICT",
    ));
    cases.push((
        "n7_push_while_mut_borrow.man",
        format!("fn main() i64 {{\n    {box_vec_i64}    for x in &mut b {{\n        vec_push(*b, 5i64)\n        *x = 9i64\n    }}\n    return 0i64\n}}\n"),
        "E-BORROW-CONFLICT",
    ));
    cases.push((
        "n8_deref_value_noncopy.man",
        format!("fn main() i64 {{\n    {box_vec_str}    for x in *b {{ let n: i64 = string_len(*x) as i64 }}\n    return 0i64\n}}\n"),
        "值遍历是元素复制",
    ));
    for (name, body, code) in cases {
        let s = source("box_neg", name, &format!("{hdr}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}
