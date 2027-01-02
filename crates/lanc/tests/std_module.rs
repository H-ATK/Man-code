//! 2027-01-02 GL-08：Man 可见内建 `std` 命名空间（core/alloc 面）+ 平台能力门。
//!
//! 内建 std 当前覆盖：`std::str`/`std::String`/`std::Vec`/`std::HashMap`/`std::Box`/`std::mem`
//! （`drop`/`replace`/`swap`）——与 2 段路径别名（`String::from`/`str::get`/`Vec::new` 等）同一映射；
//! `use std::<module>::<name>` 可导入裸名；host 上裸 `use std` 合法（启用内建 std 命名空间）。
//! `std::fs/thread/time/io/process/env` 运行时未接入：全限定调用时能力位为假 →
//! `E-PLATFORM-NO-{FS,THREADS,TIME,STDIO}`（env/process 依赖 OS → STD-UNAVAILABLE）；
//! 能力满足 → 明确 `E-UNSUPPORTED`（不假称可用）；`use std::fs::...` 等沿用既有库查找
//! `E-LIB-NOT-FOUND`（能力门先于它）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-std-module-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-std-module-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_env(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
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

/// 正例：全限定 `std::` 路径与 `use std::*` 导入（String/str/Vec/HashMap/Box/mem）host `--run` exit 0。
#[test]
fn std_module_core_alloc_surface_runs() {
    const SRC: &str = r#"#[panic_handler]
fn on_panic() ! { loop { } }

use std::String::from
use std::str::get
use std::mem::swap

fn main() i64 {
    let s: String = std::String::from("  hello world  ")
    if std::String::len(s) != 15usize { return 1i64 }
    let s2: String = from("abc")
    if std::String::len(s2) != 3usize { return 2i64 }
    let t: &str = "  hello world  "
    if std::str::find(t, "world") != 8i64 { return 3i64 }
    let tt: &str = std::str::trim(t)
    if !std::str::is_char_boundary(tt, 1usize) { return 4i64 }
    let o: Option<&str> = std::str::get(t, 2usize, 7usize)
    let ok: bool = match o {
        Option::Some(x) => str_eq(x, "hello"),
        Option::None => false,
    }
    if !ok { return 5i64 }
    let o2: Option<&str> = get(t, 2usize, 7usize)
    let ok2: bool = match o2 {
        Option::Some(x) => str_eq(x, "hello"),
        Option::None => false,
    }
    if !ok2 { return 6i64 }
    let mut v: Vec<i64> = std::Vec::new()
    vec_push(v, 4i64)
    if vec_len(v) != 1usize { return 7i64 }
    let mut w: Vec<i64> = std::Vec::with_capacity(8usize)
    vec_push(w, 5i64)
    if vec_len(w) != 1usize { return 8i64 }
    let vz: Option<Vec<i64>> = std::Vec::try_with_capacity(4usize)
    let vok: bool = match vz {
        Option::Some(_v) => true,
        Option::None => false,
    }
    if !vok { return 9i64 }
    let mut h: HashMap<i64, i64> = std::HashMap::new()
    hashmap_insert(h, 1i64, 2i64)
    if hashmap_len(h) != 1usize { return 10i64 }
    let mut h2: HashMap<i64, i64> = std::HashMap::with_capacity(4usize)
    hashmap_insert(h2, 3i64, 4i64)
    if hashmap_get(h2, 3i64) != 4i64 { return 11i64 }
    let hz: Option<HashMap<i64, i64>> = std::HashMap::try_with_capacity(4usize)
    let hok: bool = match hz {
        Option::Some(_m) => true,
        Option::None => false,
    }
    if !hok { return 12i64 }
    let b: Box<i64> = std::Box::new(7i64)
    if *b != 7i64 { return 13i64 }
    let mut x: i64 = 1i64
    let mut y: i64 = 2i64
    swap(&mut x, &mut y)
    if x != 2i64 || y != 1i64 { return 14i64 }
    let mut z: i64 = 1i64
    let old: i64 = std::mem::replace(&mut z, 5i64)
    if old != 1i64 || z != 5i64 { return 15i64 }
    let ds: String = std::String::from("q")
    std::mem::drop(ds)
    return 0i64
}
"#;
    let dir = prepare("pos");
    let p = dir.join("std_surface.man");
    std::fs::write(&p, SRC).expect("写源码");
    let home = target_home("pos");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--check", &sp]);
    assert_eq!(c, Some(0), "std core/alloc 面应通过 --check：{out}{err}");
    let (c, out, err) = run_env(&home, &["--run", &sp]);
    assert_eq!(c, Some(0), "std core/alloc 面程序应 exit 0：{out}{err}");
}

/// 正例：host 上裸 `use std` 合法（启用内建 std 命名空间；不再报 `use` 形状错/库不存在）。
#[test]
fn host_bare_use_std_is_accepted() {
    let dir = prepare("bare");
    let p = dir.join("bare.man");
    std::fs::write(
        &p,
        format!("{HDR}use std\nfn main() i64 {{ return 0i64 }}\n"),
    )
    .expect("写源码");
    let home = target_home("bare");
    let (c, out, err) = run_env(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "host 裸 use std 应合法：{out}{err}");
}

/// 负例：全限定 `std::fs/thread/time/io/env` 调用——能力位为假的目标给具体 `E-PLATFORM-*`；
/// host 能力满足但运行时未接入 → `E-UNSUPPORTED`（不假称可用）；内建模块未知成员 `E-UNDEFINED-NAME`。
#[test]
fn std_module_platform_gates_and_unsupported_runtime() {
    let home = target_home("neg");
    let cases: Vec<(&str, &str, Vec<&str>, &str, &str)> = vec![
        (
            "host_fs_unsupported",
            "std::fs::set_permissions(\"x\")\n",
            vec!["--check"],
            "E-UNSUPPORTED",
            "std 模块 `fs` 的 host 运行时尚未接入",
        ),
        (
            "host_thread_unsupported",
            "std::thread::spawn(1i64)\n",
            vec!["--check"],
            "E-UNSUPPORTED",
            "std 模块 `thread` 的 host 运行时尚未接入",
        ),
        (
            "host_env_unsupported",
            "std::env::var_os(\"X\")\n",
            vec!["--check"],
            "E-UNSUPPORTED",
            "std 模块 `env` 的 host 运行时尚未接入",
        ),
        (
            "freestanding_fs_no_fs",
            "std::fs::read(\"x\")\n",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
            "std::fs::read",
        ),
        (
            "freestanding_thread_no_threads",
            "std::thread::spawn(1i64)\n",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-THREADS",
            "std::thread::spawn",
        ),
        (
            "freestanding_time_no_time",
            "std::time::now()\n",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-TIME",
            "std::time::now",
        ),
        (
            "freestanding_io_no_stdio",
            "std::io::stdout()\n",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-STDIO",
            "std::io::stdout",
        ),
        (
            "uefi_thread_no_threads",
            "std::thread::spawn(1i64)\n",
            vec!["--check", "--target", "x86_64-unknown-uefi"],
            "E-PLATFORM-NO-THREADS",
            "std::thread::spawn",
        ),
        (
            "wasm_fs_no_fs",
            "std::fs::read(\"x\")\n",
            vec!["--check", "--target", "wasm32-unknown-unknown"],
            "E-PLATFORM-NO-FS",
            "std::fs::read",
        ),
        (
            "std_unknown_member",
            "std::String::nope(\"x\")\n",
            vec!["--check"],
            "E-RESOLVE-UNDEFINED",
            "内建 std 模块没有 `std::String::nope`",
        ),
        (
            "std_unknown_module",
            "std::foo::bar()\n",
            vec!["--check"],
            "E-UNSUPPORTED",
            "std 模块 `foo` 的 host 运行时尚未接入",
        ),
    ];
    for (tag, body, args, code, needle) in cases {
        let dir = prepare(tag);
        let p = dir.join(format!("{tag}.man"));
        std::fs::write(
            &p,
            format!("{HDR}fn main() i64 {{\n    {body}    return 0i64\n}}\n"),
        )
        .expect("写源码");
        let sp = p.to_str().expect("utf8").to_string();
        let mut full = args.clone();
        full.push(&sp);
        let (c, out, err) = run_env(&home, &full);
        assert_eq!(c, Some(1), "[{tag}] 应编译失败：{out}{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "[{tag}] 应报 {code} +「{needle}」：{err}"
        );
    }
}
