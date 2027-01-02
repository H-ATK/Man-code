//! GL-08 G8-5a：`PlatformSpec` 能力投影 + `use std` 编译期能力门（24 章 §4.7/§5.2；GAP-20）。
//!
//! 规则（有界 v1）：`PlatformSpec` 由「有效目标 triple + `--freestanding`」决定（源码不得覆盖）。
//! `has_os=false` 的目标（freestanding/裸机、wasm32、thumbv8m、UEFI）`use std[::...]`
//! → `E-PLATFORM-STD-UNAVAILABLE`。host 目标**不**报这个码：`std` 尚未实现，仍走既有
//! `E-LIB-NOT-FOUND`（不假称 `std` 已可用）。
//! 2027-01-01 GL-08：`print` 在 `has_stdio=false` 目标（freestanding/wasm32/thumbv8m）→
//! `E-PLATFORM-NO-STDIO`（编译期；不等到链接期 undefined `stdout`/`fwrite`）；host/UEFI 放行。
//! 其余 `E-PLATFORM-NO-*`（THREADS/FS/TIME 等，依赖 std 模块）/`ALLOC-NOT-INJECTED`/
//! `SPEC-CONFLICT`/`DEP-DIRECTION` 仍为计划码（未注册、未发射；GL-08 未关闭）。
use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-platform-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-platform-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_env(home: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .env("MAN_HOME", home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn write_src(tag: &str, name: &str, body: &str) -> PathBuf {
    let dir = prepare(tag);
    let p = dir.join(name);
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    p
}

/// 负例：裸机目标（`--freestanding`）`use std::fs::read` → `E-PLATFORM-STD-UNAVAILABLE`
/// （不是 `E-LIB-NOT-FOUND`，也不是静默通过）。
#[test]
fn none_target_use_std_rejected() {
    let p = write_src(
        "none_use",
        "use_std.man",
        "use std::fs::read\nfn main() i64 { return 0i64 }\n",
    );
    let home = target_home("none_use");
    let (c, _, err) = run_env(
        &home,
        &["--check", "--freestanding", p.to_str().expect("utf8")],
    );
    assert_eq!(c, Some(1), "裸机 `use std` 应编译失败：{err}");
    assert!(
        err.contains("E-PLATFORM-STD-UNAVAILABLE"),
        "应报 E-PLATFORM-STD-UNAVAILABLE：{err}"
    );
    assert!(
        !err.contains("E-LIB-NOT-FOUND"),
        "能力门应先于库查找（不报 E-LIB-NOT-FOUND）：{err}"
    );
}

/// 负例：`use std`（裸形式，无 `::`）在裸机目标 → 同一能力码（不落 `E-RESOLVE-USE`）。
#[test]
fn none_target_bare_use_std_rejected() {
    let p = write_src(
        "none_bare",
        "use_std_bare.man",
        "use std\nfn main() i64 { return 0i64 }\n",
    );
    let home = target_home("none_bare");
    let (c, _, err) = run_env(
        &home,
        &["--check", "--freestanding", p.to_str().expect("utf8")],
    );
    assert_eq!(c, Some(1), "裸机 `use std` 应编译失败：{err}");
    assert!(
        err.contains("E-PLATFORM-STD-UNAVAILABLE"),
        "应报 E-PLATFORM-STD-UNAVAILABLE：{err}"
    );
}

/// 负例：显式裸机 triple（不带 `--freestanding` 标志）同样按目标判 `has_os=false`。
#[test]
fn bare_triple_use_std_rejected_without_freestanding_flag() {
    let p = write_src(
        "bare_triple",
        "use_std_triple.man",
        "use std::env::var\nfn main() i64 { return 0i64 }\n",
    );
    let home = target_home("bare_triple");
    let (c, _, err) = run_env(
        &home,
        &[
            "--check",
            "--target",
            "x86_64-unknown-none",
            p.to_str().expect("utf8"),
        ],
    );
    assert_eq!(c, Some(1), "裸机 triple `use std` 应编译失败：{err}");
    assert!(
        err.contains("E-PLATFORM-STD-UNAVAILABLE"),
        "应报 E-PLATFORM-STD-UNAVAILABLE：{err}"
    );
}

/// 负例：wasm32 目标无 OS → `use std` 被拒。
#[test]
fn wasm_target_use_std_rejected() {
    let p = write_src(
        "wasm",
        "use_std_wasm.man",
        "use std::io::stdout\nfn main() i64 { return 0i64 }\n",
    );
    let home = target_home("wasm");
    let (c, _, err) = run_env(
        &home,
        &[
            "--check",
            "--target",
            "wasm32-unknown-unknown",
            p.to_str().expect("utf8"),
        ],
    );
    assert_eq!(c, Some(1), "wasm32 `use std` 应编译失败：{err}");
    assert!(
        err.contains("E-PLATFORM-STD-UNAVAILABLE"),
        "应报 E-PLATFORM-STD-UNAVAILABLE：{err}"
    );
}

/// 负例：UEFI 虽按矩阵 fs/alloc/stdio/time 为真，但 `has_os=false` → v1 `use std` 仍不可用。
#[test]
fn uefi_target_use_std_rejected() {
    let p = write_src(
        "uefi",
        "use_std_uefi.man",
        "use std::fs::read\nfn main() i64 { return 0i64 }\n",
    );
    let home = target_home("uefi");
    let (c, _, err) = run_env(
        &home,
        &[
            "--check",
            "--target",
            "x86_64-unknown-uefi",
            p.to_str().expect("utf8"),
        ],
    );
    assert_eq!(c, Some(1), "UEFI `use std` 应编译失败：{err}");
    assert!(
        err.contains("E-PLATFORM-STD-UNAVAILABLE"),
        "应报 E-PLATFORM-STD-UNAVAILABLE：{err}"
    );
}

/// 对照（不假称 std 已全量可用）：host 目标 `use std::fs::set_permissions`（未接入成员）仍报
/// `E-LIB-NOT-FOUND`（该成员尚未接入运行时），**不是** `E-PLATFORM-STD-UNAVAILABLE`。
#[test]
fn host_use_std_unsupported_member_reports_lib_not_found() {
    let p = write_src(
        "host_std",
        "use_std_host.man",
        "use std::fs::set_permissions\nfn main() i64 { return 0i64 }\n",
    );
    let home = target_home("host_std");
    let (c, _, err) = run_env(&home, &["--check", p.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "host 未接入的 std 成员应失败：{err}");
    assert!(
        err.contains("E-LIB-NOT-FOUND"),
        "host 仍应报 E-LIB-NOT-FOUND：{err}"
    );
    assert!(
        !err.contains("E-PLATFORM-STD-UNAVAILABLE"),
        "host 不应报能力码：{err}"
    );
}

/// 能力门只针对 `std` 库名：裸机目标 `use stdf::x` 仍走普通库查找错误。
#[test]
fn gate_applies_only_to_std_lib() {
    let p = write_src(
        "other_lib",
        "use_other.man",
        "use stdf::x\nfn main() i64 { return 0i64 }\n",
    );
    let home = target_home("other_lib");
    let (c, _, err) = run_env(
        &home,
        &["--check", "--freestanding", p.to_str().expect("utf8")],
    );
    assert_eq!(c, Some(1), "未知库应失败：{err}");
    assert!(
        err.contains("E-LIB-NOT-FOUND"),
        "非 std 库名仍报 E-LIB-NOT-FOUND：{err}"
    );
    assert!(
        !err.contains("E-PLATFORM-STD-UNAVAILABLE"),
        "不应误报能力码：{err}"
    );
}

/// 回归：不用 `std` 的裸机程序 `--check --freestanding` 仍通过（能力门不误伤正常程序）。
#[test]
fn freestanding_program_without_std_still_checks() {
    let p = write_src(
        "none_ok",
        "plain.man",
        "fn main() i64 {\n    let x: i64 = 40i64 + 2i64\n    return x\n}\n",
    );
    let home = target_home("none_ok");
    let (c, _, err) = run_env(
        &home,
        &["--check", "--freestanding", p.to_str().expect("utf8")],
    );
    assert_eq!(c, Some(0), "无 std 的裸机程序应通过 --check：{err}");
}

// ---------------------------------------------------------------------------- GL-08 G8-0：分配能力门

/// `has_alloc=false` 目标（freestanding）用 `alloc`/`free` 内建 → `E-PLATFORM-NO-ALLOC`
/// （编译期拒绝，不等到链接期 undefined symbol）。
#[test]
fn freestanding_alloc_and_free_are_rejected_with_no_alloc() {
    let p = write_src(
        "noalloc_fs",
        "alloc.man",
        "fn main() i64 {\n    let p: *mut u8 = alloc(8usize, 8usize)\n    unsafe { free(p) }\n    return 0i64\n}\n",
    );
    let home = target_home("noalloc_fs");
    let (c, _, err) = run_env(
        &home,
        &["--check", "--freestanding", p.to_str().expect("utf8")],
    );
    assert_eq!(c, Some(1), "freestanding alloc/free 应编译失败：{err}");
    assert!(
        err.contains("E-PLATFORM-NO-ALLOC"),
        "应报 E-PLATFORM-NO-ALLOC：{err}"
    );
    assert!(
        err.contains("`alloc`") && err.contains("`free`"),
        "alloc/free 都应点名：{err}"
    );
}

/// wasm32（`has_alloc=false`）同样拒绝 `alloc`。
#[test]
fn wasm_target_alloc_is_rejected_with_no_alloc() {
    let p = write_src(
        "noalloc_wasm",
        "alloc.man",
        "fn main() i64 {\n    let p: *mut u8 = alloc(8usize, 8usize)\n    unsafe { free(p) }\n    return 0i64\n}\n",
    );
    let home = target_home("noalloc_wasm");
    let (c, _, err) = run_env(
        &home,
        &[
            "--check",
            "--target",
            "wasm32-unknown-unknown",
            p.to_str().expect("utf8"),
        ],
    );
    assert_eq!(c, Some(1), "wasm32 alloc/free 应编译失败：{err}");
    assert!(
        err.contains("E-PLATFORM-NO-ALLOC"),
        "应报 E-PLATFORM-NO-ALLOC：{err}"
    );
}

/// 对照：UEFI 按 24 章 §5.2 `has_alloc=true`（分配器目标能力）→ `alloc`/`free` 不被分配能力门拦；
/// host（有分配器）同样放行（原有 alloc/free 测试覆盖运行期）。
#[test]
fn uefi_and_host_alloc_are_not_blocked_by_no_alloc() {
    let p = write_src(
        "alloc_ok",
        "alloc.man",
        "fn main() i64 {\n    let p: *mut u8 = alloc(8usize, 8usize)\n    unsafe { free(p) }\n    return 0i64\n}\n",
    );
    let home = target_home("alloc_ok");
    let (c_uefi, _, err_uefi) = run_env(
        &home,
        &[
            "--check",
            "--target",
            "x86_64-unknown-uefi",
            p.to_str().expect("utf8"),
        ],
    );
    assert_eq!(
        c_uefi,
        Some(0),
        "UEFI 的 alloc/free 不应被 NO-ALLOC 拦：{err_uefi}"
    );
    assert!(
        !err_uefi.contains("E-PLATFORM-NO-ALLOC"),
        "UEFI 不应报 NO-ALLOC：{err_uefi}"
    );
    let (c_host, _, err_host) = run_env(&home, &["--check", p.to_str().expect("utf8")]);
    assert_eq!(
        c_host,
        Some(0),
        "host 的 alloc/free 应通过 --check：{err_host}"
    );
    assert!(
        !err_host.contains("E-PLATFORM-NO-ALLOC"),
        "host 不应报 NO-ALLOC：{err_host}"
    );
}

// ---------------------------------------------------------------------------- GL-08 G8-5b：分配 API 全覆盖 + 注入

/// 分配 API（`String`/`Vec`/`HashMap`/`Box`/`format`）在 `has_alloc=false` 且未注入分配器时
/// 都要报 `E-PLATFORM-NO-ALLOC`（不只 `alloc`/`free` 内建）；不分配的内建不在此列。
#[test]
fn freestanding_allocating_apis_rejected_without_allocator() {
    let p = write_src(
        "alloc_apis_fs",
        "alloc_apis.man",
        r#"fn main() i64 {
    let x: i64 = 1i64
    let f: String = format("x=@{x}")
    let mut s: String = string_from("a")
    string_push_str(s, "b")
    let mut v: Vec<i64> = vec_with_capacity(4usize)
    vec_push(v, 1i64)
    let mut m: HashMap<i64, i64> = hashmap_with_capacity(4usize)
    hashmap_insert(m, 1i64, 2i64)
    let ks: Vec<i64> = hashmap_keys(m)
    let b: Box<i64> = Box::new(7i64)
    let r: String = string_replace("a", "a", "b")
    return 0i64
}
"#,
    );
    let home = target_home("alloc_apis_fs");
    let (c, _, err) = run_env(
        &home,
        &["--check", "--freestanding", p.to_str().expect("utf8")],
    );
    assert_eq!(c, Some(1), "freestanding 分配 API 应编译失败：{err}");
    assert_eq!(
        err.matches("E-PLATFORM-NO-ALLOC").count(),
        10,
        "应报 10 条分配能力错误（format/string_from/string_push_str/vec_with_capacity/vec_push/hashmap_with_capacity/hashmap_insert/hashmap_keys/Box::new/string_replace）：{err}"
    );
    for name in [
        "`format`",
        "`string_from`",
        "`string_push_str`",
        "`vec_with_capacity`",
        "`vec_push`",
        "`hashmap_with_capacity`",
        "`hashmap_insert`",
        "`hashmap_keys`",
        "`Box::new/box_new`",
        "`string_replace`",
    ] {
        assert!(err.contains(name), "应点名 {name}：{err}");
    }
    assert!(
        err.contains("未注入用户分配器") && err.contains("extern \"C\" fn malloc/free"),
        "诊断应说明未注入与 v1 注入形态：{err}"
    );
}

/// 不分配的内建放行：`string_new`/`vec_new`/`hashmap_new`/`format_into`/len/capacity；
/// 只有真正会分配的操作才需要分配器。`print` 不分配但消费 stdio，另受 stdio 门约束
/// （freestanding → `E-PLATFORM-NO-STDIO`；见 `no_stdio_target_print_rejected`）。
#[test]
fn freestanding_non_allocating_apis_are_allowed() {
    let p = write_src(
        "nonalloc_ok_fs",
        "nonalloc.man",
        r#"fn main() i64 {
    let s: String = string_new()
    let v: Vec<i64> = vec_new()
    let m: HashMap<i64, i64> = hashmap_new()
    let mut buf: [u8; 16] = [0u8; 16]
    let r: Result<usize, usize> = format_into(&mut buf, "x=@{s}")
    let n = string_len(s)
    let k = vec_len(v)
    let l = hashmap_len(m)
    let e = string_capacity(s)
    let _ = n
    let _ = k
    let _ = l
    let _ = e
    return 0i64
}
"#,
    );
    let home = target_home("nonalloc_ok_fs");
    let (c, _, err) = run_env(
        &home,
        &["--check", "--freestanding", p.to_str().expect("utf8")],
    );
    assert_eq!(c, Some(0), "不分配的内建在 freestanding 应通过：{err}");
    assert!(
        !err.contains("E-PLATFORM-NO-ALLOC"),
        "不分配的内建不应报 NO-ALLOC：{err}"
    );
}

/// 注入 v1 分配器（顶层 `#[no_mangle] extern "C" fn malloc/free` 定义）后，freestanding
/// 分配 API 放行；`alloc`/`free` 内建也放行（24 章 §4.4-c）。
#[test]
fn freestanding_injected_allocator_allows_alloc_apis() {
    let p = write_src(
        "alloc_injected_fs",
        "alloc_injected.man",
        r#"#[no_mangle]
extern "C" fn malloc(n: usize) *mut u8 {
    return 0usize as *mut u8
}

#[no_mangle]
extern "C" fn free(p: *mut u8) {
}

fn main() i64 {
    let x: i64 = 1i64
    let f: String = format("x=@{x}")
    let mut s: String = string_from("a")
    string_push_str(s, "b")
    let mut v: Vec<i64> = vec_with_capacity(4usize)
    vec_push(v, 1i64)
    let mut m: HashMap<i64, i64> = hashmap_with_capacity(4usize)
    hashmap_insert(m, 1i64, 2i64)
    let b: Box<i64> = Box::new(7i64)
    let p: *mut u8 = alloc(8usize, 8usize)
    unsafe { free(p) }
    return 0i64
}
"#,
    );
    let home = target_home("alloc_injected_fs");
    let (c, _, err) = run_env(
        &home,
        &["--check", "--freestanding", p.to_str().expect("utf8")],
    );
    assert_eq!(
        c,
        Some(0),
        "注入 malloc/free 后 freestanding 分配 API 应通过：{err}"
    );
    assert!(
        !err.contains("E-PLATFORM-NO-ALLOC"),
        "注入后不应报 NO-ALLOC：{err}"
    );
}

/// 注入判定要求同时定义 `malloc` 与 `free`（`#[no_mangle] extern "C"` 且有函数体）；
/// 只给 `malloc` 仍是未注入 → 分配 API 报 `E-PLATFORM-NO-ALLOC`。
#[test]
fn partial_allocator_injection_does_not_count() {
    let p = write_src(
        "alloc_partial_fs",
        "alloc_partial.man",
        r#"#[no_mangle]
extern "C" fn malloc(n: usize) *mut u8 {
    return 0usize as *mut u8
}

fn main() i64 {
    let x: i64 = 1i64
    let f: String = format("x=@{x}")
    return 0i64
}
"#,
    );
    let home = target_home("alloc_partial_fs");
    let (c, _, err) = run_env(
        &home,
        &["--check", "--freestanding", p.to_str().expect("utf8")],
    );
    assert_eq!(c, Some(1), "只注入 malloc 仍应被分配能力门拦：{err}");
    assert!(
        err.contains("E-PLATFORM-NO-ALLOC") && err.contains("`format`"),
        "应报 format 的 NO-ALLOC：{err}"
    );
}

/// 能力门按**目标**判定（不是只认 `--freestanding`）：wasm32（`has_alloc=false`）同样拦
/// `format`/`String::from` 等分配 API。
#[test]
fn wasm_target_allocating_apis_rejected_without_allocator() {
    let p = write_src(
        "alloc_apis_wasm",
        "alloc_apis_wasm.man",
        r#"fn main() i64 {
    let x: i64 = 1i64
    let f: String = format("x=@{x}")
    return 0i64
}
"#,
    );
    let home = target_home("alloc_apis_wasm");
    let (c, _, err) = run_env(
        &home,
        &[
            "--check",
            "--target",
            "wasm32-unknown-unknown",
            p.to_str().expect("utf8"),
        ],
    );
    assert_eq!(c, Some(1), "wasm32 分配 API 应编译失败：{err}");
    assert!(
        err.contains("E-PLATFORM-NO-ALLOC") && err.contains("`format`"),
        "wasm32 应报 format 的 NO-ALLOC：{err}"
    );
}

/// 对照：`has_alloc=true` 的目标（UEFI 按 §5.2；host）不拦分配 API（`format`/`String::from`/`Box::new`）。
#[test]
fn uefi_and_host_allocating_apis_are_not_blocked_by_no_alloc() {
    let p = write_src(
        "alloc_apis_ok",
        "alloc_apis_ok.man",
        r#"fn main() i64 {
    let x: i64 = 1i64
    let f: String = format("x=@{x}")
    let s: String = string_from("a")
    let b: Box<i64> = Box::new(7i64)
    return 0i64
}
"#,
    );
    let home = target_home("alloc_apis_ok");
    let (c_uefi, _, err_uefi) = run_env(
        &home,
        &[
            "--check",
            "--target",
            "x86_64-unknown-uefi",
            p.to_str().expect("utf8"),
        ],
    );
    assert_eq!(
        c_uefi,
        Some(0),
        "UEFI 的分配 API 不应被 NO-ALLOC 拦：{err_uefi}"
    );
    assert!(
        !err_uefi.contains("E-PLATFORM-NO-ALLOC"),
        "UEFI 不应报 NO-ALLOC：{err_uefi}"
    );
    let (c_host, _, err_host) = run_env(&home, &["--check", p.to_str().expect("utf8")]);
    assert_eq!(
        c_host,
        Some(0),
        "host 的分配 API 应通过 --check：{err_host}"
    );
    assert!(
        !err_host.contains("E-PLATFORM-NO-ALLOC"),
        "host 不应报 NO-ALLOC：{err_host}"
    );
}

/// GL-08（2027-01-01）：`print` 需要 stdio——`has_stdio=false` 目标（freestanding/wasm32/thumbv8m）
/// 编译期 `E-PLATFORM-NO-STDIO`（不等到链接期 undefined `stdout`/`fwrite`）；host/UEFI 不拦。
#[test]
fn no_stdio_target_print_rejected() {
    let p = write_src(
        "no_stdio",
        "print_no_stdio.man",
        r#"fn main() i64 {
    let x: i64 = 1i64
    print("x=@x\n")
    return 0i64
}
"#,
    );
    let home = target_home("no_stdio");
    let sp = p.to_str().expect("utf8");
    for (target, extra) in [
        ("freestanding", vec!["--freestanding"]),
        ("wasm32", vec!["--target", "wasm32-unknown-unknown"]),
        ("thumbv8m", vec!["--target", "thumbv8m.main-none-eabi"]),
    ] {
        let mut args = vec!["--check"];
        args.extend(extra);
        args.push(sp);
        let (c, _, err) = run_env(&home, &args);
        assert_eq!(c, Some(1), "{target} print 应编译失败：{err}");
        assert!(
            err.contains("E-PLATFORM-NO-STDIO") && err.contains("`print`"),
            "{target} 应报 E-PLATFORM-NO-STDIO：{err}"
        );
        assert!(
            !err.contains("undefined symbol") && !err.contains("ld.lld"),
            "{target} 应在编译期拦截而非链接期：{err}"
        );
    }
    let (c, _, err) = run_env(&home, &["--check", sp]);
    assert_eq!(c, Some(0), "host print 应通过：{err}");
    assert!(
        !err.contains("E-PLATFORM-NO-STDIO"),
        "host 不应报 NO-STDIO：{err}"
    );
    let (c, _, err) = run_env(&home, &["--check", "--target", "x86_64-unknown-uefi", sp]);
    assert_eq!(c, Some(0), "UEFI（has_stdio=true）print 不应被拦：{err}");
    assert!(
        !err.contains("E-PLATFORM-NO-STDIO"),
        "UEFI 不应报 NO-STDIO：{err}"
    );
}

/// GL-08：freestanding 内核构建里 `print` 也在编译期被 `E-PLATFORM-NO-STDIO` 拦截（不再走到
/// `ld.lld` 的 undefined `stdout`/`fwrite`）；`format_into` 不依赖 stdio，freestanding `--check` 仍通过。
#[test]
fn no_stdio_print_rejected_before_link_and_format_into_allowed() {
    let p = write_src(
        "no_stdio_link",
        "kernel_print.man",
        r#"#[entry]
fn _start() {
    let x: i64 = 1i64
    print("x=@x\n")
    loop { }
}
"#,
    );
    let home = target_home("no_stdio_link");
    let out = prepare("no_stdio_link_out").join("kernel.elf");
    let (c, _, err) = run_env(
        &home,
        &[
            "--freestanding",
            "--kernel-only",
            "-o",
            out.to_str().expect("utf8"),
            p.to_str().expect("utf8"),
        ],
    );
    assert_eq!(c, Some(1), "freestanding 内核 print 应编译失败：{err}");
    assert!(
        err.contains("E-PLATFORM-NO-STDIO"),
        "应报 E-PLATFORM-NO-STDIO：{err}"
    );
    assert!(
        !err.contains("ld.lld") && !err.contains("undefined symbol"),
        "不应走到链接期（stdout/fwrite undefined）：{err}"
    );

    let fmt = write_src(
        "no_stdio_fmt",
        "format_into_freestanding.man",
        r#"fn use_fmt() i64 {
    let mut buf: [u8; 16] = [0u8; 16]
    let x: i64 = 1i64
    let r: Result<usize, usize> = format_into(&mut buf, "x=@{x}")
    let _ = r
    return 0i64
}
fn main() i64 {
    return use_fmt()
}
"#,
    );
    let (c, _, err) = run_env(
        &home,
        &["--check", "--freestanding", fmt.to_str().expect("utf8")],
    );
    assert_eq!(
        c,
        Some(0),
        "format_into 不依赖 stdio，freestanding 应放行（不应被 NO-STDIO 误拦）：{err}"
    );
    assert!(
        !err.contains("E-PLATFORM-NO-STDIO"),
        "format_into 不应报 NO-STDIO：{err}"
    );
}
