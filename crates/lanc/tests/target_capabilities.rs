//! 2027-01-02 GL-08：target 包能力收窄声明（`MAN_HOME/targets/<triple>/target.toml` 的
//! `has_os`/`has_threads`/`has_fs`/`has_alloc`/`has_stdio`/`has_time` 键——只能更窄）。
//!
//! - `Some(false)` 收窄 triple 基底能力 → 编译期能力门按收窄后的值生效（`std::fs/thread/time`
//!   全限定调用与 use 形式按模块能力位给 `E-PLATFORM-NO-*`；`has_alloc=false` 给 NO-ALLOC）；
//! - `Some(true)` 而 triple 基底为假 → `E-PLATFORM-SPEC-CONFLICT`（不静默当成可用）；
//! - 无 target.toml → 沿用 triple 基底（既有行为不变）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-target-caps-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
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

fn host_triple(home: &std::path::Path) -> String {
    let (_, out, err) = run_env(home, &["env", "--json"]);
    for key in ["\"host\":", "\"target\":"] {
        if let Some(i) = out.find(key) {
            let rest = &out[i + key.len()..];
            if let Some(q1) = rest.find('"') {
                let rest = &rest[q1 + 1..];
                if let Some(q2) = rest.find('"') {
                    return rest[..q2].to_string();
                }
            }
        }
    }
    panic!("env --json 没有 host 字段：{out}{err}");
}

fn write_target(home: &std::path::Path, triple: &str, extra: &str) {
    let dir = home.join("targets").join(triple);
    std::fs::create_dir_all(&dir).expect("建 target 目录");
    let text = format!(
        "[target]\ntriple = \"{triple}\"\npointer_bits = 64\nhost = false\nsource = \"test\"\n{extra}"
    );
    std::fs::write(dir.join("target.toml"), text).expect("写 target.toml");
}

fn compile(
    home: &std::path::Path,
    tag: &str,
    body: &str,
    extra_args: &[&str],
) -> (Option<i32>, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(
        &p,
        format!("{HDR}fn main() i64 {{\n{body}\n    return 0i64\n}}\n"),
    )
    .expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let mut args: Vec<&str> = vec!["--check"];
    args.extend_from_slice(extra_args);
    args.push(&sp);
    let (c, out, err) = run_env(home, &args);
    (c, format!("{out}{err}"))
}

/// host 目标包声明 `has_fs/has_threads/has_time = false`：三项能力门按收窄后的值拒绝；
/// 不依赖这些能力的 core/alloc std（`std::String::from`/`std::str::find`）仍可通过。
#[test]
fn host_manifest_narrows_thread_fs_time_gates() {
    let home = prepare("narrow_three");
    let host = host_triple(&home);
    write_target(
        &home,
        &host,
        "has_os = true\nhas_fs = false\nhas_threads = false\nhas_time = false\nhas_alloc = true\nhas_stdio = true\n",
    );
    let (c, err) = compile(
        &home,
        "three",
        "    std::fs::read(\"x\")\n    std::thread::spawn(1i64)\n    std::time::now()",
        &[],
    );
    assert_eq!(c, Some(1), "收窄后三项调用应全部被拒：{err}");
    for code in [
        "E-PLATFORM-NO-FS",
        "E-PLATFORM-NO-THREADS",
        "E-PLATFORM-NO-TIME",
    ] {
        assert!(err.contains(code), "应报 {code}：{err}");
    }
    assert!(
        !err.contains("E-PLATFORM-SPEC-CONFLICT"),
        "收窄不是冲突：{err}"
    );

    let (c, err) = compile(
        &home,
        "core_still_ok",
        "    let s: String = std::String::from(\"abc\")\n    if std::String::len(s) != 3usize { return 1i64 }\n    let i: i64 = std::str::find(\"abc\", \"b\")\n    if i != 1i64 { return 2i64 }",
        &[],
    );
    assert_eq!(
        c,
        Some(0),
        "收窄 fs/threads/time 后 core/alloc std 仍应可用：{err}"
    );
}

/// use 形式同样看到收窄后的能力位：`has_fs=false` 的 host 目标 `use std::fs::read` → NO-FS。
#[test]
fn host_manifest_narrowed_use_form_rejected_with_no_fs() {
    let home = prepare("narrow_use");
    let host = host_triple(&home);
    write_target(&home, &host, "has_fs = false\n");
    let dir = prepare("use_source");
    let p = dir.join("u.man");
    std::fs::write(
        &p,
        format!("{HDR}use std::fs::read\nfn main() i64 {{ return 0i64 }}\n"),
    )
    .expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--check", &sp]);
    assert_eq!(
        c,
        Some(1),
        "收窄 has_fs=false 后 use std::fs 应失败：{out}{err}"
    );
    assert!(
        err.contains("E-PLATFORM-NO-FS"),
        "use 形式应按收窄后的能力位报 NO-FS（不是 E-LIB-NOT-FOUND）：{err}"
    );
}

/// host 目标包声明 `has_alloc = false`：分配 API 按收窄后的值 → `E-PLATFORM-NO-ALLOC`；
/// 不分配的 `std::str::find` 仍可通过。
#[test]
fn host_manifest_narrowed_alloc_gate() {
    let home = prepare("narrow_alloc");
    let host = host_triple(&home);
    write_target(&home, &host, "has_alloc = false\n");
    let (c, err) = compile(
        &home,
        "alloc_call",
        "    let mut v: Vec<i64> = Vec::new()\n    vec_push(v, 1i64)",
        &[],
    );
    assert_eq!(c, Some(1), "收窄 has_alloc=false 后 vec_push 应被拒：{err}");
    assert!(err.contains("E-PLATFORM-NO-ALLOC"), "应报 NO-ALLOC：{err}");
    let (c, err) = compile(
        &home,
        "str_ok",
        "    let i: i64 = std::str::find(\"abc\", \"b\")\n    if i != 1i64 { return 1i64 }",
        &[],
    );
    assert_eq!(c, Some(0), "不分配的 std::str 查询仍应可用：{err}");
}

/// 目标包声明比 triple 基底更宽 → `E-PLATFORM-SPEC-CONFLICT`（编译失败，不静默当成可用）。
#[test]
fn manifest_claiming_capability_beyond_triple_is_conflict() {
    let home = prepare("conflict");
    write_target(&home, "x86_64-unknown-none", "has_fs = true\n");
    let (c, err) = compile(
        &home,
        "conflict_none",
        "    let x: i64 = 1i64\n    if x != 1i64 { return 1i64 }",
        &["--target", "x86_64-unknown-none"],
    );
    assert_eq!(c, Some(1), "更宽声明应编译失败：{err}");
    assert!(
        err.contains("E-PLATFORM-SPEC-CONFLICT") && err.contains("has_fs"),
        "应报 E-PLATFORM-SPEC-CONFLICT 且点名 has_fs：{err}"
    );

    let home2 = prepare("conflict_uefi");
    write_target(&home2, "x86_64-unknown-uefi", "has_os = true\n");
    let (c, err) = compile(
        &home2,
        "conflict_uefi_src",
        "    let x: i64 = 1i64\n    if x != 1i64 { return 1i64 }",
        &["--target", "x86_64-unknown-uefi"],
    );
    assert_eq!(c, Some(1), "UEFI 声明 has_os=true 应冲突：{err}");
    assert!(
        err.contains("E-PLATFORM-SPEC-CONFLICT") && err.contains("has_os"),
        "应点名 has_os：{err}"
    );
}

/// 对照：无 target.toml（空 MAN_HOME）时沿用 triple 基底——host `std::String::from` 正常编译。
#[test]
fn no_manifest_keeps_triple_baseline() {
    let home = prepare("baseline");
    let (c, err) = compile(
        &home,
        "baseline_ok",
        "    let s: String = std::String::from(\"abc\")\n    if std::String::len(s) != 3usize { return 1i64 }",
        &[],
    );
    assert_eq!(c, Some(0), "无 target.toml 时应沿用 host 基底：{err}");
}
