//! GL-04a 前端切片：`drop(v)` + move 后使用/重复 drop。
//!
//! 这不是完整 D68；只验证当前显式切片：
//! - `drop(String/Vec)` 接受；
//! - drop 后使用 → E-USE-AFTER-MOVE；
//! - 重复 drop → E-DOUBLE-DROP；
//! - Copy 类型 → E-DROP-COPY；
//! - 临时/非局部 → E-DROP-REF。

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn source(name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-drop-frontend-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text.trim_start()).expect("写源码");
    p
}

fn check(text: &str) -> (bool, String) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let p = source(&format!("case-{n}.man"), text);
    let out = Command::new(lanc())
        .args(["--check", p.to_str().expect("utf8")])
        .stdout(Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn drop_string_is_accepted() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let s = string_from("hi")
    drop(s)
    return 0i64
}
"#,
    );
    assert!(ok, "{err}");
}

#[test]
fn use_after_drop_is_rejected() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let s = string_from("hi")
    drop(s)
    let n = string_len(s)
    return 0i64
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-USE-AFTER-MOVE"), "{err}");
}

#[test]
fn double_drop_is_rejected() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let s = string_from("hi")
    drop(s)
    drop(s)
    return 0i64
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-DOUBLE-DROP"), "{err}");
}

#[test]
fn drop_copy_is_rejected() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let x = 1i64
    drop(x)
    return 0i64
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-DROP-COPY"), "{err}");
}

#[test]
fn drop_temporary_is_rejected() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    drop(string_from("hi"))
    return 0i64
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-DROP-REF"), "{err}");
}

#[test]
fn string_free_then_use_is_rejected() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let s = string_from("hi")
    unsafe { string_free(s) }
    let n = string_len(s)
    return 0i64
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-USE-AFTER-MOVE"), "{err}");
}

#[test]
fn assignment_moves_owned_value() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let s = string_from("hi")
    let t = s
    let n = string_len(s)
    return 0i64
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-USE-AFTER-MOVE"), "{err}");
}

#[test]
fn move_then_use_new_local_is_accepted() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let s = string_from("hi")
    let t = s
    let n = string_len(t)
    return 0i64
}
"#,
    );
    assert!(ok, "{err}");
}
#[test]
fn function_call_moves_owned_argument() {
    let (ok, err) = check(
        r#"
#[panic_handler]
fn p() ! {
    loop { }
}

fn consume(s: String) i64 {
    return 0i64
}

fn main() i64 {
    let s = string_from("hi")
    let r = consume(s)
    let n = string_len(s)
    return r
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-USE-AFTER-MOVE"), "{err}");
}
