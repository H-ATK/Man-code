//! GL-11h（阶段 16）补强：C ABI 互操作回归（GAP-10）。
//!
//! 覆盖：
//! - `extern "C"` 函数声明 + Man `extern "C" fn` 作为 C 回调传入 libc `qsort`（函数指针 C ABI）；
//! - `#[repr(C)]` 结构体按 C ABI 由 libc `div` 按值返回（`div_t` = `{i32 quot, i32 rem}`）；
//! - `#[link(name = "...")]` 显式链接 C 静态库，并做一次 Man→C→Man 回调往返；
//! - `#[abi_versioned]` 结构体与 C 的 `sizeof`/`offsetof` 一致，高版本 ABI 返回 `UnsupportedVersion`；
//! - `std::ffi::{errno,set_errno}` 与 C 的线程局部 errno 双向同值。
//!
//! 仍缺（如实）：通用回调 ABI、可变参数 C 函数、Man↔C 全表面双向互测与独立复核；
//! GAP-10 不关闭。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-ffi-c-abi-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-ffi-c-abi-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_prog(tag: &str, src: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", target_home(tag))
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// C 回调：Man `extern "C" fn` 作为比较器传给 libc `qsort`，排序结果正确。
#[test]
fn c_callback_qsort_via_extern_c_fn() {
    let src = r#"#[panic_handler]
fn on_panic() ! { loop { } }
fn load_i64(p: *const u8) i64 {
    unsafe { return *(p as *const i64) }
}
extern "C" {
    fn qsort(base: *mut u8, nmemb: usize, size: usize, compar: fn(*const u8, *const u8) -> i32)
}
extern "C" fn cmp(a: *const u8, b: *const u8) i32 {
    let x: i64 = load_i64(a)
    let y: i64 = load_i64(b)
    if x < y { return -1i32 }
    if x > y { return 1i32 }
    return 0i32
}
fn main() i64 {
    let mut arr: [i64; 5] = [5i64, 2i64, 4i64, 1i64, 3i64]
    qsort(&mut arr as *mut i64 as *mut u8, 5usize, 8usize, cmp)
    if arr[0] != 1i64 { return 1i64 }
    if arr[1] != 2i64 { return 2i64 }
    if arr[2] != 3i64 { return 3i64 }
    if arr[3] != 4i64 { return 4i64 }
    if arr[4] != 5i64 { return 5i64 }
    return 0i64
}
"#;
    let (c, out, err) = run_prog("qsort", src);
    assert_eq!(c, Some(0), "qsort C 回调程序应 exit 0：{out}{err}");
}

/// C ABI 结构体按值返回：`#[repr(C)]` 的 `Div { quot: i32, rem: i32 }` 接 libc `div`。
#[test]
fn c_repr_c_struct_return_via_div() {
    let src = r#"#[panic_handler]
fn on_panic() ! { loop { } }
#[repr(C)]
struct Div {
    quot: i32,
    rem: i32
}
extern "C" {
    fn div(a: i32, b: i32) Div
}
fn main() i64 {
    let r: Div = div(17i32, 5i32)
    if r.quot != 3i32 { return 1i64 }
    if r.rem != 2i32 { return 2i64 }
    let q: Div = div(-17i32, 5i32)
    if q.quot != -3i32 { return 3i64 }
    return 0i64
}
"#;
    let (c, out, err) = run_prog("div", src);
    assert_eq!(c, Some(0), "div 结构体返回程序应 exit 0：{out}{err}");
}

/// GL-11h R11：`#[link(name = "...")]` 显式链接由 C 编出的静态库；
/// Man 调 C 的 `man_ffi_apply`，C 再回调 Man 的 `extern "C"` 函数，形成一次往返。
#[test]
fn c_library_explicit_link_and_callback_roundtrip() {
    let dir = prepare("linklib");
    let csrc = dir.join("man_ffi_lib.c");
    std::fs::write(
        &csrc,
        "typedef long long (*man_cb)(long long);\n\
         long long man_ffi_apply(man_cb cb, long long x) { return cb(x) + 1LL; }\n",
    )
    .expect("写 C 源码");
    let obj = dir.join(if cfg!(windows) {
        "man_ffi_lib.obj"
    } else {
        "man_ffi_lib.o"
    });
    let lib = dir.join(if cfg!(windows) {
        "manffi.lib"
    } else {
        "libmanffi.a"
    });
    let cc = Command::new("clang")
        .arg("-c")
        .arg(&csrc)
        .arg("-o")
        .arg(&obj)
        .output()
        .expect("跑 clang 编 C 静态库");
    assert!(
        cc.status.success(),
        "C 目标文件编译失败：{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let ar = if cfg!(windows) { "llvm-ar" } else { "ar" };
    let archive = Command::new(ar)
        .arg("rcs")
        .arg(&lib)
        .arg(&obj)
        .output()
        .expect("跑 llvm-ar/ar");
    assert!(
        archive.status.success(),
        "C 静态库归档失败：{}",
        String::from_utf8_lossy(&archive.stderr)
    );

    let src = r#"#[panic_handler]
fn on_panic() ! { loop { } }
extern "C" {
    #[link(name = "manffi")]
    fn man_ffi_apply(cb: fn(i64) -> i64, x: i64) i64
}
extern "C" fn man_twice(v: i64) i64 {
    return v * 2i64
}
fn main() i64 {
    let r: i64 = man_ffi_apply(man_twice, 20i64)
    if r != 41i64 { return 1i64 }
    return 0i64
}
"#;
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写 Man 源码");
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", target_home("linklib"))
        .env("LIBRARY_PATH", &dir)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    assert_eq!(
        out.status.code(),
        Some(0),
        "显式 C 库链接与回调往返应 exit 0：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// GL-11h R11：`#[link]` 的语义校验——只能用于无函数体的 host `extern "C"` 声明；
/// 库名必须是安全的单个 ASCII 名字（不接受路径/空名字），不能静默忽略。
#[test]
fn ffi_link_attribute_validation() {
    let cases = [
        (
            "link_on_definition",
            "#[link(name = \"manffi\")]\nextern \"C\" fn man_local(x: i64) i64 { return x }\nfn main() i64 { return man_local(1i64) }\n",
            vec!["--check"],
            "E-ATTR-UNSUPPORTED",
        ),
        (
            "link_missing_name",
            "extern \"C\" {\n    #[link]\n    fn man_missing(x: i64) i64\n}\nfn main() i64 { return 0i64 }\n",
            vec!["--check"],
            "E-ATTR-VALUE",
        ),
        (
            "link_bad_name",
            "extern \"C\" {\n    #[link(name = \"../escape\")]\n    fn man_bad(x: i64) i64\n}\nfn main() i64 { return 0i64 }\n",
            vec!["--check"],
            "E-ATTR-VALUE",
        ),
        (
            "link_freestanding",
            "extern \"C\" {\n    #[link(name = \"manffi\")]\n    fn man_apply(x: i64) i64\n}\nfn main() i64 { return 0i64 }\n",
            vec!["--check", "--freestanding"],
            "E-ATTR-UNSUPPORTED",
        ),
        (
            "link_on_const",
            "#[link(name = \"manffi\")]\nconst NB: i64 = 1i64\nfn main() i64 { return NB }\n",
            vec!["--check"],
            "E-ATTR-UNSUPPORTED",
        ),
    ];
    for (tag, body, args, code) in cases {
        let dir = prepare(tag);
        let p = dir.join("main.man");
        let src = format!("#[panic_handler]\nfn on_panic() ! {{ loop {{ }} }}\n{body}");
        std::fs::write(&p, src).expect("写源码");
        let mut cmd = Command::new(lanc());
        cmd.args(&args)
            .arg(&p)
            .env("MAN_HOME", target_home(tag))
            .stdin(std::process::Stdio::null());
        let out = cmd.output().expect("跑 lanc");
        assert_eq!(
            out.status.code(),
            Some(1),
            "[{tag}] 应编译失败：{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains(code), "[{tag}] 应报 {code}：{err}");
    }
}

/// GL-11h R11：ABI 版本化结构体协议——`#[abi_versioned]` + `#[repr(C)]`、
/// 首字段 `abi_version: u32`；Man 与 C 的 `sizeof`/`offsetof` 一致；
/// 接收方按版本读取，高版本由 `std::ffi::abi_check` 返回 `Err(AbiError::UnsupportedVersion)`。
#[test]
fn abi_versioned_struct_matches_c_and_rejects_newer_version() {
    let dir = prepare("abi_versioned");
    let csrc = dir.join("man_abi_lib.c");
    std::fs::write(
        &csrc,
        "#include <stdint.h>\n#include <stddef.h>\n\
         typedef struct { uint32_t abi_version; int32_t code; int64_t value; } EventV1;\n\
         long long man_abi_size(void) { return (long long)sizeof(EventV1); }\n\
         long long man_abi_version_offset(void) { return (long long)offsetof(EventV1, abi_version); }\n\
         int man_abi_code_at(const void *p) { return ((const EventV1 *)p)->code; }\n\
         int man_abi_accept(const void *p) {\n\
             const EventV1 *e = (const EventV1 *)p;\n\
             if (e->abi_version > 1u) return 1;\n\
             if (e->abi_version == 0u) return 2;\n\
             return 0;\n\
         }\n",
    )
    .expect("写 C 源码");
    let obj = dir.join(if cfg!(windows) {
        "man_abi_lib.obj"
    } else {
        "man_abi_lib.o"
    });
    let lib = dir.join(if cfg!(windows) {
        "manabi.lib"
    } else {
        "libmanabi.a"
    });
    let cc = Command::new("clang")
        .arg("-c")
        .arg(&csrc)
        .arg("-o")
        .arg(&obj)
        .output()
        .expect("跑 clang 编 C 静态库");
    assert!(
        cc.status.success(),
        "C 目标文件编译失败：{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let ar = if cfg!(windows) { "llvm-ar" } else { "ar" };
    let archive = Command::new(ar)
        .arg("rcs")
        .arg(&lib)
        .arg(&obj)
        .output()
        .expect("跑 llvm-ar/ar");
    assert!(
        archive.status.success(),
        "C 静态库归档失败：{}",
        String::from_utf8_lossy(&archive.stderr)
    );

    let src = r#"#[panic_handler]
fn on_panic() ! { loop { } }
use std::ffi::AbiError
#[repr(C)]
#[abi_versioned]
struct EventV1 {
    abi_version: u32,
    code: i32,
    value: i64
}
extern "C" {
    #[link(name = "manabi")]
    fn man_abi_size() i64
    fn man_abi_version_offset() i64
    fn man_abi_code_at(p: *const u8) i32
    fn man_abi_accept(p: *const u8) i32
}
fn main() i64 {
    let e: EventV1 = EventV1(1u32, 7i32, 9i64)
    if size_of::<EventV1>() as i64 != man_abi_size() { return 1i64 }
    if offset_of(EventV1, abi_version) as i64 != man_abi_version_offset() { return 2i64 }
    let p: *const u8 = &e as *const EventV1 as *const u8
    if man_abi_code_at(p) != 7i32 { return 3i64 }
    if man_abi_accept(p) != 0i32 { return 4i64 }
    let e2: EventV1 = EventV1(2u32, 7i32, 9i64)
    let p2: *const u8 = &e2 as *const EventV1 as *const u8
    if man_abi_accept(p2) != 1i32 { return 5i64 }
    let ok = std::ffi::abi_check(1u32, 1u32)
    match ok {
        Result::Ok(_) => {}
        Result::Err(_) => { return 6i64 }
    }
    let old = std::ffi::abi_check(0u32, 1u32)
    match old {
        Result::Ok(_) => {}
        Result::Err(_) => { return 7i64 }
    }
    let bad = std::ffi::abi_check(2u32, 1u32)
    match bad {
        Result::Ok(_) => { return 8i64 }
        Result::Err(e) => {
            match e {
                AbiError::UnsupportedVersion => {}
            }
        }
    }
    return 0i64
}
"#;
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写 Man 源码");
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", target_home("abi_versioned"))
        .env("LIBRARY_PATH", &dir)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    assert_eq!(
        out.status.code(),
        Some(0),
        "ABI 版本化结构体程序应 exit 0：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// GL-11h R11：`#[abi_versioned]` 的编译期规则与放置限制。
#[test]
fn abi_versioned_attribute_validation() {
    let cases = [
        (
            "abi_versioned_missing_repr_c",
            "#[abi_versioned]\nstruct E { abi_version: u32, code: i32 }\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-VALUE",
        ),
        (
            "abi_versioned_no_fields",
            "#[repr(C)]\n#[abi_versioned]\nstruct E { }\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-VALUE",
        ),
        (
            "abi_versioned_bad_first_name",
            "#[repr(C)]\n#[abi_versioned]\nstruct E { version: u32, code: i32 }\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-VALUE",
        ),
        (
            "abi_versioned_bad_first_type",
            "#[repr(C)]\n#[abi_versioned]\nstruct E { abi_version: i64, code: i32 }\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-VALUE",
        ),
        (
            "abi_versioned_bitfield_first",
            "#[repr(C)]\n#[abi_versioned]\nstruct E { abi_version: u32 : 8, code: i32 }\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-VALUE",
        ),
        (
            "abi_versioned_on_enum",
            "#[abi_versioned]\nenum E { A }\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-UNSUPPORTED",
        ),
        (
            "abi_versioned_on_fn",
            "#[abi_versioned]\nfn f() { }\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-UNSUPPORTED",
        ),
        (
            "abi_versioned_on_const",
            "#[abi_versioned]\nconst N: i64 = 1i64\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-UNSUPPORTED",
        ),
        (
            "abi_versioned_on_static",
            "#[abi_versioned]\nstatic mut N: i64 = 0i64\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-UNSUPPORTED",
        ),
    ];
    for (tag, body, code) in cases {
        let dir = prepare(tag);
        let p = dir.join("main.man");
        let src = format!("#[panic_handler]\nfn on_panic() ! {{ loop {{ }} }}\n{body}");
        std::fs::write(&p, src).expect("写源码");
        let out = Command::new(lanc())
            .args(["--check", p.to_str().expect("utf8")])
            .env("MAN_HOME", target_home(tag))
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        assert_eq!(
            out.status.code(),
            Some(1),
            "[{tag}] 应编译失败：{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains(code), "[{tag}] 应报 {code}：{err}");
    }
}

/// GL-11h R11：errno 约定——C 函数设置 errno 后，Man `std::ffi::errno` 立刻读到同值；
/// Man `set_errno` 后，C 侧 `errno` 读到同值。errno 是线程局部、仅表示最近一次失败的 C 调用。
#[test]
fn ffi_errno_roundtrips_through_c_runtime() {
    let dir = prepare("errno");
    let csrc = dir.join("man_errno_lib.c");
    std::fs::write(
        &csrc,
        "#include <errno.h>\n\
         int man_errno_set(int v) { errno = v; return -1; }\n\
         int man_errno_get(void) { return errno; }\n",
    )
    .expect("写 C 源码");
    let obj = dir.join(if cfg!(windows) {
        "man_errno_lib.obj"
    } else {
        "man_errno_lib.o"
    });
    let lib = dir.join(if cfg!(windows) {
        "manerrno.lib"
    } else {
        "libmanerrno.a"
    });
    let cc = Command::new("clang")
        .arg("-c")
        .arg(&csrc)
        .arg("-o")
        .arg(&obj)
        .output()
        .expect("跑 clang 编 C 静态库");
    assert!(
        cc.status.success(),
        "C 目标文件编译失败：{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let ar = if cfg!(windows) { "llvm-ar" } else { "ar" };
    let archive = Command::new(ar)
        .arg("rcs")
        .arg(&lib)
        .arg(&obj)
        .output()
        .expect("跑 llvm-ar/ar");
    assert!(
        archive.status.success(),
        "C 静态库归档失败：{}",
        String::from_utf8_lossy(&archive.stderr)
    );

    let src = r#"#[panic_handler]
fn on_panic() ! { loop { } }
use std::ffi::errno
use std::ffi::set_errno
extern "C" {
    #[link(name = "manerrno")]
    fn man_errno_set(v: i32) i32
    fn man_errno_get() i32
}
fn main() i64 {
    let r: i32 = man_errno_set(42i32)
    if r != -1i32 { return 1i64 }
    if errno() != 42i32 { return 2i64 }
    set_errno(7i32)
    if errno() != 7i32 { return 3i64 }
    if man_errno_get() != 7i32 { return 4i64 }
    return 0i64
}
"#;
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写 Man 源码");
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", target_home("errno"))
        .env("LIBRARY_PATH", &dir)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    assert_eq!(
        out.status.code(),
        Some(0),
        "FFI errno 往返程序应 exit 0：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
