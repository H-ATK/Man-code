//! GL-11a 主线 R17（2026-12-19）：P0 GAP-03 第四刀——纯数据枚举/结构体的元素复制语义。
//!
//! 背景：R15 起 for-each、`v[i]`、`vec_get` 只允许 `Copy` 元素（B5-R6 起 `v[a..b]`/数组/切片**视图**放开非 Copy；
//! 仍按值搬出/值遍历拒绝）；纯数据枚举
//! （`Color`/`Msg`/`Option<i64>`）与含纯数据枚举的结构体虽无堆所有权，却因 `is_copy(Enum)=false`
//! 被一律拒绝。R17 把「元素复制」判据放宽为**可复制纯数据**：`Copy` 类型，或无所有权的纯数据
//! 聚合（枚举/结构体/数组/元组逐字段递归；`String`/`Vec`/`Shared`/`Cap`/`Atomic`/令牌等仍拒）。
//! 复制此类元素不会多出第二个所有者；含所有权的元素仍拒绝（`E-UNSUPPORTED`）。
//!
//! 验证：for-each（Vec/数组/切片/`v[a..b]`）、`v[i]` 读写、`vec_get`、`vec_retain`（R18）、
//! 纯数据结构体数组/Vec；运行结果；负例（String/Vec/含 String 结构体/含 String 枚举/数组）；
//! 枚举/纯结构体仍非 Copy（`vec_sort`/`vec_contains` 白名单不扩）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-enum-elements-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-enum-elements-home-{tag}"));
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

/// 纯数据枚举/结构体：Vec/数组/&[T]/切片下标读写、for-each、vec_get、纯数据结构体全部可用。
const POSITIVE_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

enum Color {
    Red,
    Green
}

enum Msg {
    Idle,
    Move(i64),
    Pair(i64, i64)
}

struct Wrap {
    m: Msg,
    k: [i64; 2]
}

fn color_n(c: Color) i64 {
    return match c {
        Color::Red => 1i64,
        Color::Green => 2i64
    }
}

fn msg_n(m: Msg) i64 {
    return match m {
        Msg::Idle => 0i64,
        Msg::Move(x) => x,
        Msg::Pair(a, b) => a + b
    }
}

fn is_green(c: Color) bool {
    return match c {
        Color::Red => false,
        Color::Green => true
    }
}

fn keep_w(w: Wrap) bool {
    return match w.m {
        Msg::Idle => false,
        Msg::Move(x) => x > 0i64,
        Msg::Pair(a, b) => a + b > 100i64
    }
}

fn main() i64 {
    // Vec<Color>：下标读/写 + vec_get + 切片 + for-each(Vec/切片)
    let mut v: Vec<Color> = vec_new()
    vec_push(v, Color::Red)
    vec_push(v, Color::Green)
    if color_n(v[0]) != 1i64 { return 1i64 }
    v[0] = Color::Green
    if color_n(v[0]) != 2i64 { return 2i64 }
    let g = vec_get(v, 1)
    if color_n(g) != 2i64 { return 3i64 }
    let s = v[0..2]
    if color_n(s[0]) != 2i64 { return 4i64 }
    let mut n = 0i64
    for c in v {
        n = n + color_n(c)
    }
    if n != 4i64 { return 5i64 }
    let mut m = 0i64
    for c in v[0..2] {
        m = m + color_n(c)
    }
    if m != 4i64 { return 6i64 }

    // 数组 [Color; 2]：下标读/写 / for-each / 切片
    let mut a = [Color::Red, Color::Green]
    a[1] = Color::Red
    if color_n(a[0]) != 1i64 || color_n(a[1]) != 1i64 { return 7i64 }
    let mut an = 0i64
    for c in a {
        an = an + color_n(c)
    }
    if an != 2i64 { return 8i64 }
    let asl = a[0..2]
    if color_n(asl[1]) != 1i64 { return 9i64 }

    // Vec<Msg>（带载荷枚举）：下标、切片、for-each
    let mut vm: Vec<Msg> = vec_new()
    vec_push(vm, Msg::Move(9i64))
    vec_push(vm, Msg::Pair(3i64, 4i64))
    if msg_n(vm[0]) != 9i64 || msg_n(vm[1]) != 7i64 { return 10i64 }
    let mut mn = 0i64
    for x in vm {
        mn = mn + msg_n(x)
    }
    if mn != 16i64 { return 11i64 }

    // Vec<Option<i64>>（prelude 枚举）
    let mut vo: Vec<Option<i64>> = vec_new()
    vec_push(vo, Option::Some(3i64))
    vec_push(vo, Option::None)
    let mut on = 0i64
    for o in vo {
        on = on + match o {
            Option::Some(x) => x,
            Option::None => 0i64
        }
    }
    if on != 3i64 { return 12i64 }

    // 纯数据结构体 Wrap（枚举 + 数组）的数组/Vec/切片
    let ws = [Wrap(Msg::Move(5i64), [1i64, 2i64]), Wrap(Msg::Pair(1i64, 2i64), [3i64, 4i64])]
    let w0 = ws[0]
    if msg_n(w0.m) != 5i64 || w0.k[1] != 2i64 { return 13i64 }
    let mut wn = 0i64
    for w in ws {
        wn = wn + msg_n(w.m) + w.k[0]
    }
    if wn != 5i64 + 1i64 + 3i64 + 3i64 { return 14i64 }
    let mut wv: Vec<Wrap> = vec_new()
    vec_push(wv, Wrap(Msg::Move(2i64), [7i64, 8i64]))
    let gather = vec_get(wv, 0)
    if msg_n(gather.m) != 2i64 || gather.k[0] != 7i64 { return 15i64 }
    let mut wvn = 0i64
    for w in wv {
        wvn = wvn + msg_n(w.m) + w.k[1]
    }
    if wvn != 10i64 { return 16i64 }

    // for-each 绑定是只读拷贝：`let t = s`（纯数据位拷贝）可读；改写仍被拒（见负例）
    let ca = [Color::Red, Color::Green]
    let mut t = 0i64
    for c in ca {
        let d = c
        t = t + color_n(d)
    }
    if t != 3i64 { return 17i64 }

    // R18：`vec_retain` 也放行纯数据元素（谓词 `fn(T) -> bool`）
    let mut rc: Vec<Color> = vec_new()
    vec_push(rc, Color::Red)
    vec_push(rc, Color::Green)
    vec_push(rc, Color::Red)
    vec_retain(rc, is_green)
    if vec_len(rc) != 1usize { return 18i64 }
    if color_n(rc[0]) != 2i64 { return 19i64 }

    let mut rw: Vec<Wrap> = vec_new()
    vec_push(rw, Wrap(Msg::Move(5i64), [1i64, 2i64]))
    vec_push(rw, Wrap(Msg::Pair(3i64, 4i64), [1i64, 2i64]))
    vec_push(rw, Wrap(Msg::Idle, [1i64, 2i64]))
    vec_retain(rw, keep_w)
    if vec_len(rw) != 1usize { return 20i64 }
    if msg_n(rw[0].m) != 5i64 || rw[0].k[0] != 1i64 { return 21i64 }

    return 0i64
}
"#;

#[test]
fn pure_data_elements_for_each_index_slice_and_vec_get_run() {
    let src = source("enum_elements_pos.man", POSITIVE_SRC);
    let home = target_home("pos");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "纯数据枚举/结构体元素操作应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R6（GAP-03）：`v[a..b]`/数组/切片**视图**已放开非 Copy 元素（不搬元素；见 `checks.rs::noncopy_slice_views_run_and_borrow`）；
/// 旧负例 `slice_vec_string` 移除。仍拒绝：非 Copy 的 `v[i]` **值**读取/`for x in v` 值遍历/`vec_get`/`vec_retain` 等。

#[test]
fn owned_elements_are_still_rejected() {
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "for_each_vec_string.man",
            "fn main() i64 {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_new())\n    for s in v {\n        let n = string_len(s)\n    }\n    return 0i64\n}\n",
            "`String` 不是 Copy",
        ),
        (
            "for_each_enum_with_string.man",
            "enum Bad {\n    A,\n    B(String)\n}\nfn main() i64 {\n    let a = [Bad::A, Bad::A]\n    for b in a {\n    }\n    return 0i64\n}\n",
            "`Bad` 不是 Copy",
        ),
        (
            "index_vec_string.man",
            "fn main() i64 {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_new())\n    let x = v[0]\n    return 0i64\n}\n",
            "`Vec<String>` 的元素不是 Copy",
        ),
        (
            "index_vec_bad_enum.man",
            "enum Bad {\n    A,\n    B(String)\n}\nfn main() i64 {\n    let mut v: Vec<Bad> = vec_new()\n    vec_push(v, Bad::A)\n    let x = v[0]\n    return 0i64\n}\n",
            "`Vec<Bad>` 的元素不是 Copy",
        ),
        (
            "vec_get_struct_string.man",
            "struct Pair {\n    a: String,\n    b: i64\n}\nfn main() i64 {\n    let mut v: Vec<Pair> = vec_new()\n    vec_push(v, Pair(string_new(), 1i64))\n    let p = vec_get(v, 0)\n    return 0i64\n}\n",
            "`Vec<Pair>` 的元素不是 Copy",
        ),
        (
            "index_vec_vec.man",
            "fn main() i64 {\n    let mut v: Vec<Vec<i64>> = vec_new()\n    let mut w: Vec<i64> = vec_new()\n    vec_push(w, 1i64)\n    vec_push(v, w)\n    let x = v[0]\n    return 0i64\n}\n",
            "`Vec<Vec<i64>>` 的元素不是 Copy",
        ),
        (
            "retain_enum_with_string.man",
            "enum Bad {\n    A,\n    B(String)\n}\nfn keep(b: Bad) bool {\n    return true\n}\nfn main() i64 {\n    let mut v: Vec<Bad> = vec_new()\n    vec_push(v, Bad::A)\n    vec_retain(v, keep)\n    return 0i64\n}\n",
            "`Vec<Bad>` 的元素不是 Copy",
        ),
    ];
    for (name, body, needle) in cases {
        let src = source(name, body);
        let (exit, _out, err) = run_in(
            &target_home("neg"),
            &["--check", src.to_str().expect("utf8")],
        );
        assert_eq!(exit, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(
            err.contains("E-UNSUPPORTED"),
            "[{name}] 应为 E-UNSUPPORTED：{err}"
        );
        assert!(
            err.contains("不是 Copy") && err.contains(needle),
            "[{name}] 应含「{needle}」：{err}"
        );
    }
}

/// 纯数据枚举/结构体仍非 Copy：for-each 中 `let d = c` 是位拷贝可读；`vec_sort`/`vec_contains`
/// 白名单仍不扩（无比较/排序语义，E-UNSUPPORTED）；`vec_retain` 自 R18 起放行纯数据元素（见正例）。
#[test]
fn pure_data_elements_keep_existing_type_boundaries() {
    // 改写 for-each 绑定仍 E-ASSIGN-IMMUTABLE
    let mutate = source(
        "enum_for_mutate.man",
        "enum Color {\n    Red,\n    Green\n}\nfn main() i64 {\n    let a = [Color::Red, Color::Green]\n    for c in a {\n        c = Color::Green\n    }\n    return 0i64\n}\n",
    );
    let (exit, _out, err) = run_in(
        &target_home("mut"),
        &["--check", mutate.to_str().expect("utf8")],
    );
    assert_eq!(exit, Some(1), "改写 for-each 绑定必须报错");
    assert!(err.contains("E-ASSIGN-IMMUTABLE"), "诊断码不对：{err}");

    // vec_sort/vec_contains 的元素白名单未扩展：Vec<Color> 仍 E-UNSUPPORTED
    let sort = source(
        "enum_sort.man",
        "enum Color {\n    Red,\n    Green\n}\nfn main() i64 {\n    let mut v: Vec<Color> = vec_new()\n    vec_push(v, Color::Red)\n    vec_sort(v)\n    return 0i64\n}\n",
    );
    let (exit, _out, err) = run_in(
        &target_home("sort"),
        &["--check", sort.to_str().expect("utf8")],
    );
    assert_eq!(exit, Some(1), "vec_sort(Vec<Color>) 仍应拒绝");
    assert!(err.contains("E-UNSUPPORTED"), "诊断码不对：{err}");
}
