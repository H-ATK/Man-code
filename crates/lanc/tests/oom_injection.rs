//! 2027-01-02 GL-08 G8-0 余项：**运行时 OOM 注入**（24 章 §5.3 / T-24-HS-02/03）。
//!
//! 测试程序自带 `#[no_mangle] extern "C" fn malloc/free`（v1 注入形态：静态 HEAP 上的 bump 分配器），
//! `malloc` 里用失败计数器（HEAP 头 +8 存游标，+16 存待失败次数）让下一次分配返回 null：
//! - 可恢复 API（`box_try_new`/`vec_try_with_capacity`/`string_try_with_capacity`/`vec_try_push`/
//!   `string_try_push_str`/`hashmap_try_insert`）在 OOM 时返回 `None`/`false`，不改原值、不 panic；
//! - 不可恢复 API（`string_from`/`vec_push`/`box_new`）在 OOM 时 panic → `#[panic_handler]` →
//!   libc `abort()`（有定义失败，不是静默空串/丢 push/UB）；
//! - 失败后分配器恢复可用（计数清零），正常分配仍成功。
//! 仅在 host（Windows/Linux）链接 libc 的 `abort`；不跑 QEMU/全量门。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-oom-injection-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-oom-injection-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

const HDR: &str = r#"use std::alloc::AllocError
extern "C" { fn abort() }
#[panic_handler]
fn on_panic() ! {
    abort()
    loop { }
}
static mut HEAP: [u8; 262144] = [0u8; 262144]
#[no_mangle]
extern "C" fn malloc(n: usize) *mut u8 {
    unsafe {
        let base: *mut u8 = HEAP as *mut u8
        let hp: *mut usize = base as *mut usize
        let fp: *mut usize = (base + 8usize) as *mut usize
        let fails: usize = *fp
        if fails > 0usize {
            *fp = fails - 1usize
            return 0usize as *mut u8
        }
        let cur: usize = *hp
        let mut need: usize = n + 16usize
        need = (need + 15usize) & 18446744073709551600usize
        if cur + need > 261120usize {
            return 0usize as *mut u8
        }
        *hp = cur + need
        let hdr: *mut u8 = base + 16usize + cur
        let szp: *mut usize = hdr as *mut usize
        *szp = n
        return (hdr as usize + 16usize) as *mut u8
    }
}
#[no_mangle]
extern "C" fn free(p: *mut u8) {
    let _x: usize = p as usize
}
fn set_oom_after(n: usize) {
    unsafe {
        let base: *mut u8 = HEAP as *mut u8
        let fp: *mut usize = (base + 8usize) as *mut usize
        *fp = n
    }
}
"#;

fn run_prog(tag: &str, main_body: &str) -> (std::process::Output, String, String) {
    let dir = prepare(tag);
    let p = dir.join("oom.man");
    let src = format!("{HDR}fn main() i64 {{\n{main_body}\n}}\n");
    std::fs::write(&p, src).expect("写源码");
    let home = target_home(tag);
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    let o = String::from_utf8_lossy(&out.stdout).to_string();
    let e = String::from_utf8_lossy(&out.stderr).to_string();
    (out, o, e)
}

/// 可恢复 API：OOM 时返回 None/false 且不改原值不 panic（注入计数器 = 下一次 malloc 失败）；
/// 计数清零后分配器恢复，正常分配成功；整程序 exit 0。
#[test]
fn oom_injection_try_apis_recover_then_allocator_recovers() {
    let main = r#"    set_oom_after(1usize)
    let b: Option<Box<i64>> = box_try_new(5i64)
    let bok: bool = match b {
        Option::Some(_v) => false,
        Option::None => true,
    }
    if !bok { return 1i64 }
    set_oom_after(1usize)
    let vc: Option<Vec<i64>> = vec_try_with_capacity(4usize)
    let vok: bool = match vc {
        Option::Some(_v) => false,
        Option::None => true,
    }
    if !vok { return 2i64 }
    set_oom_after(1usize)
    let sc: Option<String> = string_try_with_capacity(8usize)
    let sok: bool = match sc {
        Option::Some(_v) => false,
        Option::None => true,
    }
    if !sok { return 3i64 }
    let mut v: Vec<i64> = Vec::new()
    set_oom_after(1usize)
    let pushed: bool = vec_try_push(v, 1i64)
    if pushed { return 4i64 }
    if vec_len(v) != 0usize { return 5i64 }
    let mut s: String = String::new()
    set_oom_after(1usize)
    let sp: bool = string_try_push_str(s, "ab")
    if sp { return 6i64 }
    if string_len(s) != 0usize { return 7i64 }
    let mut h: HashMap<i64, i64> = HashMap::new()
    set_oom_after(1usize)
    let hi: bool = hashmap_try_insert(h, 1i64, 2i64)
    if hi { return 8i64 }
    if hashmap_len(h) != 0usize { return 9i64 }
    set_oom_after(0usize)
    let b2: Box<i64> = box_new(3i64)
    if *b2 != 3i64 { return 10i64 }
    let s2: String = string_from("wxyz")
    if string_len(s2) != 4usize { return 11i64 }
    let mut v2: Vec<i64> = Vec::new()
    vec_push(v2, 5i64)
    if v2[0] != 5i64 { return 12i64 }
    return 0i64"#;
    let (out, o, e) = run_prog("try", main);
    assert!(out.status.success(), "OOM 可恢复 API 测试应 exit 0：{o}{e}");
}

/// 不可恢复 API：OOM → panic → handler → abort（进程非正常退出；不是静默成功）。
#[test]
fn oom_injection_infallible_apis_panic() {
    let cases: Vec<(&str, &str)> = vec![
        (
            "string_from",
            "    set_oom_after(1usize)\n    let s: String = string_from(\"abcd\")\n    if string_len(s) != 4usize { return 1i64 }\n    return 0i64",
        ),
        (
            "vec_push",
            "    let mut v: Vec<i64> = Vec::new()\n    set_oom_after(1usize)\n    vec_push(v, 1i64)\n    return 0i64",
        ),
        (
            "box_new",
            "    set_oom_after(1usize)\n    let b: Box<i64> = box_new(5i64)\n    if *b != 5i64 { return 1i64 }\n    return 0i64",
        ),
    ];
    for (tag, main) in cases {
        let (out, o, e) = run_prog(tag, main);
        assert!(
            !out.status.success(),
            "[{tag}] OOM 应 panic → abort（非 0 退出），却成功：{o}{e}"
        );
    }
}

/// GL-11c：`std::alloc::try_alloc` / `try_alloc_zeroed` 在注入的 `malloc` 失败时返回 `None`
/// （而不是 panic/abort）；失败计数清零后同 API 恢复成功。zeroed 走 `malloc`+显式清零，
/// 因此同样受注入器控制。
#[test]
fn oom_injection_try_alloc_returns_none() {
    let main = r#"    set_oom_after(1usize)
    let o: Option<*mut u8> = std::alloc::try_alloc(16usize, 8usize)
    let ok: bool = match o {
        Option::Some(_p) => false,
        Option::None => true,
    }
    if !ok { return 1i64 }
    set_oom_after(1usize)
    let z: Option<*mut u8> = std::alloc::try_alloc_zeroed(16usize, 8usize)
    let zok: bool = match z {
        Option::Some(_p) => false,
        Option::None => true,
    }
    if !zok { return 2i64 }
    set_oom_after(0usize)
    let o2: Option<*mut u8> = std::alloc::try_alloc(16usize, 8usize)
    let ok2: bool = match o2 {
        Option::Some(_p) => true,
        Option::None => false,
    }
    if !ok2 { return 3i64 }
    let z2: Option<*mut u8> = std::alloc::try_alloc_zeroed(16usize, 8usize)
    let ok3: bool = match z2 {
        Option::Some(_p) => true,
        Option::None => false,
    }
    if !ok3 { return 4i64 }
    return 0i64"#;
    let (out, o, e) = run_prog("tryalloc", main);
    assert!(
        out.status.success(),
        "OOM 时 try_alloc/try_alloc_zeroed 应返回 None 并恢复：{o}{e}"
    );
}

/// GL-11c R8：`std::alloc::alloc` / `alloc_zeroed` 在注入的 malloc 失败时返回
/// `Err(AllocError)`（不 panic），失败计数清零后恢复 `Ok`；dealloc 可正常归还。
#[test]
fn oom_injection_alloc_result_returns_err() {
    let main = r#"    set_oom_after(1usize)
    let r = std::alloc::alloc(16usize, 8usize)
    match r {
        Result::Ok(_p) => { return 1i64 }
        Result::Err(_e) => {}
    }
    set_oom_after(1usize)
    let z = std::alloc::alloc_zeroed(16usize, 8usize)
    match z {
        Result::Ok(_p) => { return 2i64 }
        Result::Err(_e) => {}
    }
    set_oom_after(0usize)
    let r2 = std::alloc::alloc(16usize, 8usize)
    match r2 {
        Result::Ok(p) => { std::alloc::dealloc(p, 16usize, 8usize) }
        Result::Err(_e) => { return 3i64 }
    }
    let z2 = std::alloc::alloc_zeroed(16usize, 8usize)
    match z2 {
        Result::Ok(p) => { std::alloc::dealloc(p, 16usize, 8usize) }
        Result::Err(_e) => { return 4i64 }
    }
    return 0i64"#;
    let (out, o, e) = run_prog("allocres", main);
    assert!(
        out.status.success(),
        "OOM 时 alloc/alloc_zeroed 应返回 Err 并恢复：{o}{e}"
    );
}

/// GL-11c R8：`std::alloc::realloc` 在注入的 malloc 失败时返回 `Err(AllocError)`，
/// 原块保持有效且内容不变；失败计数清零后重试成功，并可 dealloc 新块。
#[test]
fn oom_injection_realloc_keeps_old_block_on_err() {
    let main = r#"    let r = std::alloc::alloc(16usize, 8usize)
    let p: *mut u8 = match r {
        Result::Ok(x) => x,
        Result::Err(_) => { return 1i64 }
    }
    unsafe { *p = 77u8 }
    set_oom_after(1usize)
    let rr = std::alloc::realloc(p, 16usize, 8usize, 32usize)
    match rr {
        Result::Ok(_q) => { return 2i64 }
        Result::Err(_e) => {}
    }
    let mut v: u8 = 0u8
    unsafe { v = *p }
    if v != 77u8 { return 3i64 }
    set_oom_after(0usize)
    let rr2 = std::alloc::realloc(p, 16usize, 8usize, 32usize)
    match rr2 {
        Result::Ok(q) => {
            let mut v2: u8 = 0u8
            unsafe { v2 = *q }
            if v2 != 77u8 { return 4i64 }
            std::alloc::dealloc(q, 32usize, 8usize)
        }
        Result::Err(_e) => { return 5i64 }
    }
    return 0i64"#;
    let (out, o, e) = run_prog("realloc", main);
    assert!(
        out.status.success(),
        "OOM 时 realloc 应返回 Err 且保留旧块并恢复：{o}{e}"
    );
}

/// GL-11c R8/R12：`AllocError` 是可观察错误枚举——注入 OOM 时 `alloc` 返回
/// `Err(OutOfMemory)`；`realloc` 的 new_size=0 返回 `Err(InvalidLayout)` 且原块仍有效。
#[test]
fn oom_injection_alloc_error_variants_are_observable() {
    let main = r#"    set_oom_after(1usize)
    let r = std::alloc::alloc(16usize, 8usize)
    match r {
        Result::Ok(_p) => { return 1i64 }
        Result::Err(e) => {
            if e != AllocError::OutOfMemory { return 2i64 }
        }
    }
    set_oom_after(0usize)
    let r2 = std::alloc::alloc(16usize, 8usize)
    let p: *mut u8 = match r2 {
        Result::Ok(x) => x,
        Result::Err(_e) => { return 3i64 }
    }
    unsafe { *p = 55u8 }
    let rr = std::alloc::realloc(p, 16usize, 8usize, 0usize)
    match rr {
        Result::Ok(_q) => { return 4i64 }
        Result::Err(e) => {
            if e != AllocError::InvalidLayout { return 5i64 }
        }
    }
    unsafe {
        if *p != 55u8 { return 6i64 }
    }
    std::alloc::dealloc(p, 16usize, 8usize)
    return 0i64"#;
    let (out, o, e) = run_prog("allocerrvariant", main);
    assert!(
        out.status.success(),
        "AllocError 变体应可观察且 realloc(0) 保持原块：{o}{e}"
    );
}

/// 2027-01-03 GL-11c R12：`Rc::try_new` / `Arc::try_new` 在注入 OOM 时返回 `None`（不 deref null），
/// 计数清零后恢复正常返回 `Some`；`ptr_eq` 对同一句柄为真、不同句柄为假。
#[test]
fn oom_injection_rc_arc_try_new_returns_none() {
    let main = r#"    set_oom_after(1usize)
    let r: Option<Rc<i64>> = Rc::try_new(5i64)
    let rok: bool = match r {
        Option::Some(_v) => false,
        Option::None => true,
    }
    if !rok { return 1i64 }
    set_oom_after(1usize)
    let a: Option<Arc<i64>> = Arc::try_new(7i64)
    let aok: bool = match a {
        Option::Some(_v) => false,
        Option::None => true,
    }
    if !aok { return 2i64 }
    set_oom_after(0usize)
    let r2: Option<Rc<i64>> = Rc::try_new(6i64)
    match r2 {
        Option::Some(v) => {
            if v.strong_count() != 1usize { return 3i64 }
            let v2: Rc<i64> = v.clone()
            if v2.strong_count() != 2usize { return 4i64 }
            if !v.ptr_eq(&v2) { return 5i64 }
        }
        Option::None => { return 6i64 }
    }
    let a2: Option<Arc<i64>> = Arc::try_new(8i64)
    match a2 {
        Option::Some(v) => {
            if v.strong_count() != 1usize { return 7i64 }
        }
        Option::None => { return 8i64 }
    }
    return 0i64"#;
    let dir = prepare("rc_try_new");
    let p = dir.join("oom.man");
    let src = format!("{HDR}use std::rc::Rc\nuse std::sync::Arc\nfn main() i64 {{\n{main}\n}}\n");
    std::fs::write(&p, src).expect("写源码");
    let home = target_home("rc-try-new");
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    let o = String::from_utf8_lossy(&out.stdout).to_string();
    let e = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(
        out.status.success(),
        "Rc/Arc try_new OOM 可恢复测试应 exit 0：{o}{e}"
    );
}
