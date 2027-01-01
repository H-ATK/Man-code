//! GL-11c（GAP-30）：`HashMap<i64, i64>` 直接 `for` 迭代——`for (k, v) in m` / `&m` / `&mut m` /
//! `Box<HashMap<i64, i64>>` 链；**快照式**（先 `hashmap_entries(m)` 复制 `(i64, i64)` 键值对，顺序未定义；
//! 循环体内改 `m` 不影响本轮迭代）；`for x in m` 单变量得 `(i64, i64)`。
//!
//! 覆盖：值/引用遍历求和、循环后容器仍可用、单变量元组字段、快照+循环内改表、空表、
//! `Box<HashMap>` 遍历后仍可取回、非 i64 键/值与非容器源的诊断边界。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-hmfe-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_prog(tag: &str, body: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-hmfe-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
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

fn run_ok(tag: &str, body: &str) {
    let (c, out, err) = run_prog(tag, body);
    assert_eq!(c, Some(0), "[{tag}] 运行应成功：{out}{err}");
}

fn check_bad(tag: &str, body: &str, want_code: &str, want_msg: &str) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-hmfe-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args(["--check", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --check");
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(!out.status.success(), "[{tag}] 应报 {want_code}：{err}");
    assert!(
        err.contains(want_code) && err.contains(want_msg),
        "[{tag}] 应含 `{want_code}` 与 `{want_msg}`：{err}"
    );
}

/// 值 / `&m` / `&mut m` 三种遍历求和；循环后 `m` 仍可用（不消费）；`for x in m` 单变量取 `x.0`/`x.1`。
#[test]
fn hashmap_for_each_value_and_refs() {
    let body = r#"
fn main() i64 {
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, 1i64, 10i64)
    hashmap_insert(m, 2i64, 20i64)
    hashmap_insert(m, 3i64, 30i64)
    let mut sum_k: i64 = 0
    let mut sum_v: i64 = 0
    let mut cnt: i64 = 0
    for (k, v) in m {
        sum_k += k
        sum_v += v
        cnt += 1i64
    }
    if sum_k != 6i64 || sum_v != 60i64 || cnt != 3i64 { return 1i64 }
    let mut n: i64 = 0
    for (k, v) in &m {
        n += k * v
    }
    if n != 140i64 { return 2i64 }
    let mut c: i64 = 0
    for (k, v) in &mut m {
        c += 1i64
    }
    if c != 3i64 { return 3i64 }
    let mut t: i64 = 0
    for x in m {
        t += x.0 + x.1
    }
    if t != 66i64 { return 4i64 }
    if hashmap_len(m) != 3usize { return 5i64 }
    return 0i64
}
"#;
    run_ok("value", body);
}

/// 快照语义：循环体内 insert/remove 不影响本轮迭代（仍是开始时的 3 项）；循环后表状态为新值。
#[test]
fn hashmap_for_each_snapshot_and_mutation() {
    let body = r#"
fn main() i64 {
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, 1i64, 10i64)
    hashmap_insert(m, 2i64, 20i64)
    hashmap_insert(m, 3i64, 30i64)
    let mut total: i64 = 0
    let mut iters: i64 = 0
    for (k, v) in m {
        if k == 1i64 {
            hashmap_insert(m, 4i64, 40i64)
            let _ = hashmap_remove(m, 2i64)
        }
        total += v
        iters += 1i64
    }
    if total != 60i64 { return 1i64 }
    if iters != 3i64 { return 2i64 }
    if hashmap_len(m) != 3usize { return 3i64 }
    if hashmap_get(m, 4i64) != 40i64 { return 4i64 }
    if hashmap_contains(m, 2i64) { return 5i64 }
    return 0i64
}
"#;
    run_ok("snapshot", body);
}

/// 空表零次迭代；`Box<HashMap>` 链遍历（不消费 Box，循环后可 `box_take` 取回）；`break`/`continue` 生效。
#[test]
fn hashmap_for_each_empty_box_and_control_flow() {
    let body = r#"
fn main() i64 {
    let empty: HashMap<i64, i64> = hashmap_new()
    let mut ec: i64 = 0
    for (k, v) in empty {
        ec += 1i64
    }
    if ec != 0i64 { return 1i64 }
    let mut m2: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m2, 5i64, 50i64)
    let b: Box<HashMap<i64, i64>> = box_new(m2)
    let mut bsum: i64 = 0
    for (k, v) in b {
        bsum += k + v
    }
    if bsum != 55i64 { return 2i64 }
    let back: HashMap<i64, i64> = box_take(b)
    if hashmap_len(back) != 1usize { return 3i64 }
    if hashmap_get(back, 5i64) != 50i64 { return 4i64 }
    let mut m3: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m3, 1i64, 10i64)
    hashmap_insert(m3, 2i64, 20i64)
    hashmap_insert(m3, 3i64, 30i64)
    let mut kept: i64 = 0
    for (k, v) in m3 {
        if k == 2i64 { continue }
        kept += 1i64
    }
    if kept != 2i64 { return 5i64 }
    let mut m4: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m4, 7i64, 70i64)
    let mut brk: i64 = 0
    for (k, v) in m4 {
        if k == 7i64 { break }
        brk += v
    }
    if brk != 0i64 { return 6i64 }
    return 0i64
}
"#;
    run_ok("misc", body);
}

/// 边界：非 i64 键/值 HashMap → `E-UNSUPPORTED`（第一刀）；非容器源仍 `E-UNSUPPORTED` 且提示含 HashMap。
#[test]
fn hashmap_for_each_boundaries() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "badkv",
            "fn f() {\n    let mut m: HashMap<u64, i64> = hashmap_new()\n    for (k, v) in m {\n    }\n}\n",
            "E-UNSUPPORTED",
            "HashMap 第一刀",
        ),
        (
            "badsrc",
            "fn f() {\n    for x in 5i64 {\n    }\n}\n",
            "E-UNSUPPORTED",
            "只能遍历切片",
        ),
    ];
    for (tag, body, code, msg) in cases {
        check_bad(tag, body, code, msg);
    }
}
