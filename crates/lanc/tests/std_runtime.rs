//! 2027-01-02 GL-08 G8-1 首切片：host std 运行时（64 位有 OS 目标）——
//! `std::env::var`、`std::fs::read_to_string`、`std::fs::write_string`、`std::time::unix_seconds`、
//! `std::process::exit`。
//!
//! codegen 按需发 libc helper（getenv/strlen/fopen/fread/fwrite/fclose/time/exit + 现有 malloc/free）：
//! - 读取类先校验 UTF-8，失败/缺失文件/读失败 → `Option::None`（不把非法 UTF-8 放进 String）；
//! - `write_string` 成功写满全部字节才返回 true；
//! - `env::var` 缺失 → None；`process::exit(code)` 调 libc `exit(i32)` 不再返回；
//! - 平台能力门先于运行时：freestanding `std::fs::read_to_string` → NO-FS、`std::time::unix_seconds`
//!   → NO-TIME、`std::env::var`/`std::process::exit` → STD-UNAVAILABLE。
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-std-runtime-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap_or_else(|e| panic!("建临时目录 {}: {e}", d.display()));
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_env(
    home: &Path,
    args: &[&str],
    extra_env: &[(&str, &str)],
) -> (Option<i32>, String, String) {
    let mut cmd = Command::new(lanc());
    cmd.args(args)
        .env("MAN_HOME", home)
        .stdin(std::process::Stdio::null());
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// 正例：写文件 → 读回比较内容 → 缺失文件 None → 写不存在目录 false → unix_seconds 合理下限。
#[test]
fn host_std_fs_write_read_and_time_roundtrip() {
    let home = prepare("home_fs");
    let dir = prepare("fs");
    let path = dir.join("data.txt");
    let missing = dir.join("missing.txt");
    let bad_dir = dir.join("no_such_dir").join("x.txt");
    let man_path = path.display().to_string().replace('\\', "/");
    let man_missing = missing.display().to_string().replace('\\', "/");
    let man_bad = bad_dir.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}fn main() i64 {{
    let ok: bool = std::fs::write_string("{man_path}", "hello world")
    if !ok {{ return 1i64 }}
    let o: Option<String> = std::fs::read_to_string("{man_path}")
    let good: bool = match o {{
        Option::Some(s) => string_eq_str(s, "hello world"),
        Option::None => false,
    }}
    if !good {{ return 2i64 }}
    let n: Option<String> = std::fs::read_to_string("{man_missing}")
    let miss: bool = match n {{
        Option::Some(_s) => false,
        Option::None => true,
    }}
    if !miss {{ return 3i64 }}
    let bad: bool = std::fs::write_string("{man_bad}", "x")
    if bad {{ return 4i64 }}
    let t: i64 = std::time::unix_seconds()
    if t < 1700000000i64 {{ return 5i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--check", &sp], &[]);
    assert_eq!(c, Some(0), "host std runtime 应通过 --check：{out}{err}");
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "host std runtime 程序应 exit 0：{out}{err}");
    assert_eq!(
        std::fs::read_to_string(&path).expect("读回文件"),
        "hello world"
    );
}

/// 正例：`use std::env::var` / `use std::process::exit` 导入裸名；env::var 读真实环境变量；
/// process.exit(9) 使进程以 9 退出。
#[test]
fn host_std_use_imports_env_and_exit() {
    let home = prepare("home_use");
    let dir = prepare("use");
    let src = format!(
        r#"{HDR}use std::env::var
use std::time::unix_seconds
use std::process::exit
fn main() i64 {{
    let t: i64 = unix_seconds()
    if t < 1700000000i64 {{ return 1i64 }}
    let o: Option<String> = var("MAN_STD_RUNTIME_ENV")
    let ok: bool = match o {{
        Option::Some(s) => string_eq_str(s, "value-42"),
        Option::None => false,
    }}
    if !ok {{ return 2i64 }}
    let n: Option<String> = var("MAN_STD_RUNTIME_ENV_MISSING_XYZ")
    let miss: bool = match n {{
        Option::Some(_s) => false,
        Option::None => true,
    }}
    if !miss {{ return 3i64 }}
    exit(9i64)
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(
        &home,
        &["--run", &sp],
        &[("MAN_STD_RUNTIME_ENV", "value-42")],
    );
    assert_eq!(c, Some(9), "process.exit(9) 应以 9 退出：{out}{err}");
}

/// 边界：非法 UTF-8 文件 → `read_to_string` 返回 None（不放进 String）；空文件 → Some 且长度 0；
/// 大于 4096 字节的文件走缓冲增长循环并完整读出（10000 字节）。
#[test]
fn host_std_read_to_string_invalid_utf8_empty_and_large() {
    let home = prepare("home_edges");
    let dir = prepare("edges");
    let invalid = dir.join("invalid.bin");
    std::fs::write(&invalid, [0xffu8, 0xfeu8, 0x41u8]).expect("写非法 UTF-8");
    let empty = dir.join("empty.txt");
    std::fs::write(&empty, b"").expect("写空文件");
    let large = dir.join("large.txt");
    std::fs::write(&large, "A".repeat(10000)).expect("写大文件");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}fn main() i64 {{
    let a: Option<String> = std::fs::read_to_string("{inv}")
    let a_none: bool = match a {{
        Option::Some(_s) => false,
        Option::None => true,
    }}
    if !a_none {{ return 1i64 }}
    let e: Option<String> = std::fs::read_to_string("{emp}")
    let e_ok: bool = match e {{
        Option::Some(s) => string_len(s) == 0usize,
        Option::None => false,
    }}
    if !e_ok {{ return 2i64 }}
    let l: Option<String> = std::fs::read_to_string("{lrg}")
    let l_ok: bool = match l {{
        Option::Some(s) => string_len(s) == 10000usize,
        Option::None => false,
    }}
    if !l_ok {{ return 3i64 }}
    return 0i64
}}
"#,
        inv = man(&invalid),
        emp = man(&empty),
        lrg = man(&large),
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "read_to_string 边界程序应 exit 0：{out}{err}");
}

/// 负例：平台能力门先于运行时（freestanding）；参数类型/元数错误按固定签名诊断。
#[test]
fn host_std_runtime_platform_gates_and_type_errors() {
    let home = prepare("home_neg");
    let dir = prepare("neg");
    let cases: Vec<(&str, &str, Vec<&str>, &str)> = vec![
        (
            "freestanding_fs",
            "std::fs::read_to_string(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "freestanding_time",
            "std::time::unix_seconds()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-TIME",
        ),
        (
            "freestanding_env",
            "let _o: Option<String> = std::env::var(\"X\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-STD-UNAVAILABLE",
        ),
        (
            "freestanding_exit",
            "std::process::exit(1i64)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-STD-UNAVAILABLE",
        ),
        (
            "env_wrong_type",
            "let _o: Option<String> = std::env::var(5i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "write_wrong_arity",
            "let _b: bool = std::fs::write_string(\"p\")",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "time_wrong_arity",
            "let _t: i64 = std::time::unix_seconds(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "exit_wrong_type",
            "std::process::exit(true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_io_print",
            "let _ok: bool = std::io::print(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-STDIO",
        ),
        (
            "setvar_wrong_arity",
            "let _ok: bool = std::env::set_var(\"a\")",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "rename_wrong_type",
            "let _ok: bool = std::fs::rename(1i64, \"b\")",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_sleep_ms",
            "let _ok: bool = std::time::sleep_ms(1i64)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-TIME",
        ),
        (
            "freestanding_remove_var",
            "let _ok: bool = std::env::remove_var(\"X\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-STD-UNAVAILABLE",
        ),
        (
            "sleep_wrong_type",
            "let _ok: bool = std::time::sleep_ms(true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "exists_wrong_arity",
            "let _ok: bool = std::fs::exists()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "freestanding_create_dir",
            "let _ok: bool = std::fs::create_dir(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "freestanding_unix_millis",
            "let _t: i64 = std::time::unix_millis()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-TIME",
        ),
        (
            "freestanding_current_dir",
            "let _o: Option<String> = std::env::current_dir()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-STD-UNAVAILABLE",
        ),
        (
            "freestanding_io_flush",
            "let _ok: bool = std::io::flush()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-STDIO",
        ),
        (
            "create_dir_wrong_type",
            "let _ok: bool = std::fs::create_dir(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "unix_millis_wrong_arity",
            "let _t: i64 = std::time::unix_millis(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "io_flush_wrong_arity",
            "let _ok: bool = std::io::flush(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "io_ok_result_wrong_arity",
            "let _r = std::io::ok_result(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "freestanding_io_ok_result",
            "let _r = std::io::ok_result()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-STDIO",
        ),
        (
            "freestanding_process_args",
            "let _a: Vec<String> = std::process::args()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-STD-UNAVAILABLE",
        ),
        (
            "process_args_wrong_arity",
            "let _a: Vec<String> = std::process::args(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "freestanding_fs_read_bytes",
            "let _b: Option<Vec<u8>> = std::fs::read(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "freestanding_fs_write_bytes",
            "let a: [u8; 1] = [1u8]\n    let _ok: bool = std::fs::write(\"x\", &a)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_read_wrong_arity",
            "let _b: Option<Vec<u8>> = std::fs::read()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "freestanding_fs_read_dir",
            "let _d: Option<Vec<String>> = std::fs::read_dir(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_read_dir_wrong_arity",
            "let _d: Option<Vec<String>> = std::fs::read_dir()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_read_dir_wrong_type",
            "let _d: Option<Vec<String>> = std::fs::read_dir(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "fs_write_wrong_type",
            "let _ok: bool = std::fs::write(\"x\", 1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "fs_write_wrong_elem",
            "let a: [i64; 1] = [1i64]\n    let _ok: bool = std::fs::write(\"x\", &a)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "fs_write_result_wrong_arity",
            "let _r: Result<(), Error> = std::fs::write_result(\"x\")",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_write_result_wrong_path",
            "let a: [u8; 1] = [1u8]\n    let _r: Result<(), Error> = std::fs::write_result(1i64, &a)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "fs_write_result_wrong_data",
            "let _r: Result<(), Error> = std::fs::write_result(\"x\", 1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_write_result",
            "let a: [u8; 1] = [1u8]\n    let _r: Result<(), Error> = std::fs::write_result(\"x\", &a)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_remove_result_wrong_arity",
            "let _r: Result<(), Error> = std::fs::remove_result()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_remove_result_wrong_type",
            "let _r: Result<(), Error> = std::fs::remove_result(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_remove_result",
            "let _r: Result<(), Error> = std::fs::remove_result(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_rename_result_wrong_arity",
            "let _r: Result<(), Error> = std::fs::rename_result(\"x\")",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_rename_result_wrong_type",
            "let _r: Result<(), Error> = std::fs::rename_result(\"x\", 1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_rename_result",
            "let _r: Result<(), Error> = std::fs::rename_result(\"x\", \"y\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_copy_result_wrong_arity",
            "let _r: Result<(), Error> = std::fs::copy_result(\"x\")",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_copy_result_wrong_type",
            "let _r: Result<(), Error> = std::fs::copy_result(\"x\", 1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_copy_result",
            "let _r: Result<(), Error> = std::fs::copy_result(\"x\", \"y\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_create_dir_result_wrong_arity",
            "let _r: Result<(), Error> = std::fs::create_dir_result()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_create_dir_result_wrong_type",
            "let _r: Result<(), Error> = std::fs::create_dir_result(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_create_dir_result",
            "let _r: Result<(), Error> = std::fs::create_dir_result(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_remove_dir_result_wrong_arity",
            "let _r: Result<(), Error> = std::fs::remove_dir_result()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_remove_dir_result_wrong_type",
            "let _r: Result<(), Error> = std::fs::remove_dir_result(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_remove_dir_result",
            "let _r: Result<(), Error> = std::fs::remove_dir_result(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_read_dir_result_wrong_arity",
            "let _r = std::fs::read_dir_result()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_read_dir_result_wrong_type",
            "let _r = std::fs::read_dir_result(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_read_dir_result",
            "let _r = std::fs::read_dir_result(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_append_string_result_wrong_arity",
            "let _r: Result<(), Error> = std::fs::append_string_result(\"x\")",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_append_string_result_wrong_type",
            "let _r: Result<(), Error> = std::fs::append_string_result(\"x\", 1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_append_string_result",
            "let _r: Result<(), Error> = std::fs::append_string_result(\"x\", \"y\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_read_to_string_result_wrong_arity",
            "let _r = std::fs::read_to_string_result()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_read_to_string_result_wrong_type",
            "let _r = std::fs::read_to_string_result(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_read_to_string_result",
            "let _r = std::fs::read_to_string_result(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_write_string_result_wrong_arity",
            "let _r: Result<(), Error> = std::fs::write_string_result(\"x\")",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_write_string_result_wrong_type",
            "let _r: Result<(), Error> = std::fs::write_string_result(\"x\", 1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_write_string_result",
            "let _r: Result<(), Error> = std::fs::write_string_result(\"x\", \"y\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "freestanding_env_vars",
            "let _v: Vec<(String, String)> = std::env::vars()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-STD-UNAVAILABLE",
        ),
        (
            "env_vars_wrong_arity",
            "let _v: Vec<(String, String)> = std::env::vars(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "freestanding_fs_open",
            "let _o: Option<File> = std::fs::open(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_open_wrong_arity",
            "let _o: Option<File> = std::fs::open()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_open_wrong_type",
            "let _o: Option<File> = std::fs::open(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "fs_open_mode_wrong_type",
            "let _o: Option<File> = std::fs::open(\"x\", 1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "fs_open_mode_wrong_arity",
            "let _o: Option<File> = std::fs::open(\"x\", OpenMode::Read, 1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_open_result_wrong_arity",
            "let _r: Result<File, Error> = std::fs::open_result(\"x\")",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_open_result_wrong_path",
            "let _r: Result<File, Error> = std::fs::open_result(1i64, OpenMode::Read)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "fs_open_result_wrong_mode",
            "let _r: Result<File, Error> = std::fs::open_result(\"x\", 1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_open_result",
            "let _r: Result<File, Error> = std::fs::open_result(\"x\", OpenMode::Read)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_read_result_wrong_arity",
            "let _r: Result<Vec<u8>, Error> = std::fs::read_result()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_read_result_wrong_type",
            "let _r: Result<Vec<u8>, Error> = std::fs::read_result(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_read_result",
            "let _r: Result<Vec<u8>, Error> = std::fs::read_result(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_read_some_wrong_buf",
            "let _o: Option<i64> = std::fs::read_some(1i64, 2i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_io_write_all",
            "let a: [u8; 1] = [65u8]\n    let _ok: bool = std::io::write_all(1i64, &a)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-STDIO",
        ),
        (
            "io_stdout_wrong_arity",
            "let _o: Stdout = std::io::stdout(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "io_write_all_wrong_data",
            "let _ok: bool = std::io::write_all(1i64, 2i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_alloc_try",
            "let _o: Option<*mut u8> = std::alloc::try_alloc(8usize, 8usize)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-STD-UNAVAILABLE",
        ),
        (
            "alloc_try_wrong_arity",
            "let _o: Option<*mut u8> = std::alloc::try_alloc(8usize)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "alloc_try_nonliteral_align",
            "let n: usize = 8usize\n    let _o: Option<*mut u8> = std::alloc::try_alloc(8usize, n)",
            vec!["--check"],
            "E-UNSUPPORTED",
        ),
        (
            "alloc_try_wrong_size_type",
            "let _o: Option<*mut u8> = std::alloc::try_alloc(1i64, 8usize)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "alloc_region_new_wrong_arity",
            "let _r: Region = std::alloc::region_new(0i64 as *mut u8)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "alloc_region_new_wrong_base",
            "let _r: Region = std::alloc::region_new(1i64, 8usize)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "alloc_region_new_wrong_len",
            "let _r: Region = std::alloc::region_new(0i64 as *mut u8, 8i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "alloc_region_alloc_wrong_region",
            "let _o: Option<*mut u8> = std::alloc::region_alloc(1i64, 8usize, 8usize)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "alloc_region_alloc_wrong_size",
            "let mut r = std::alloc::region_new(0i64 as *mut u8, 64usize)\n    let _o = std::alloc::region_alloc(&mut r, 8i64, 8usize)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "alloc_region_alloc_wrong_align",
            "let mut r = std::alloc::region_new(0i64 as *mut u8, 64usize)\n    let _o = std::alloc::region_alloc(&mut r, 8usize, 8i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "alloc_region_try_alloc_wrong_arity",
            "let mut r = std::alloc::region_new(0i64 as *mut u8, 64usize)\n    let _o = std::alloc::region_try_alloc(&mut r, 8usize)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "alloc_region_try_alloc_wrong_align",
            "let mut r = std::alloc::region_new(0i64 as *mut u8, 64usize)\n    let _o = std::alloc::region_try_alloc(&mut r, 8usize, 8i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "alloc_layout_new_wrong_arity",
            "let _l = std::alloc::layout_new(8usize)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "alloc_layout_new_wrong_type",
            "let _l = std::alloc::layout_new(8usize, true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "alloc_layout_try_new_wrong_arity",
            "let _l = std::alloc::layout_try_new(8usize)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "alloc_layout_try_new_wrong_type",
            "let _l = std::alloc::layout_try_new(8usize, true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "alloc_region_reset_wrong_region",
            "std::alloc::region_reset(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "alloc_region_copy_rejected",
            "let a = std::alloc::region_new(0i64 as *mut u8, 64usize)\n    let b: Region = a\n    let c: Region = a\n    let _ = b\n    let _ = c",
            vec!["--check"],
            "E-USE-AFTER-MOVE",
        ),
        (
            "freestanding_io_stdin",
            "let _s: Stdin = std::io::stdin()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-STDIO",
        ),
        (
            "io_stdin_wrong_arity",
            "let _s: Stdin = std::io::stdin(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "io_last_error_wrong_arity",
            "let _e: IoError = std::io::last_error(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "io_error_message_wrong_type",
            "let _m: Option<String> = std::io::error_message(true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "io_error_from_code_wrong_arity",
            "let _e: Error = std::io::error_from_code()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "io_error_from_code_wrong_type",
            "let _e: Error = std::io::error_from_code(true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "io_error_from_code_freestanding",
            "let _e: Error = std::io::error_from_code(2i64)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-STDIO",
        ),
        (
            "io_error_from_last_wrong_arity",
            "let _e: Error = std::io::error_from_last(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "freestanding_io_error_from_last",
            "let _e: Error = std::io::error_from_last()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-STDIO",
        ),
        (
            "str_from_utf8_wrong_arity",
            "let _o = str_from_utf8()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "str_from_utf8_wrong_type",
            "let _o = str_from_utf8(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "io_error_kind_bad_variant",
            "let _k: ErrorKind = ErrorKind::Bogus",
            vec!["--check"],
            "E-VARIANT-UNKNOWN",
        ),
        (
            "freestanding_fs_file_size",
            "let _n: Option<i64> = std::fs::file_size(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_file_size_wrong_arity",
            "let _n: Option<i64> = std::fs::file_size()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_file_size_result_wrong_arity",
            "let _r = std::fs::file_size_result()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_file_size_result_wrong_type",
            "let _r = std::fs::file_size_result(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_file_size_result",
            "let _r = std::fs::file_size_result(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "fs_is_dir_wrong_type",
            "let _b: bool = std::fs::is_dir(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "fs_metadata_result_wrong_arity",
            "let _r = std::fs::metadata_result()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_metadata_result_wrong_type",
            "let _r = std::fs::metadata_result(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_metadata_result",
            "let _r = std::fs::metadata_result(\"x\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "freestanding_io_read_line",
            "let _l: Option<String> = std::io::read_line()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-STDIO",
        ),
        (
            "io_read_line_wrong_arity",
            "let _l: Option<String> = std::io::read_line(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_read_some_result_wrong_arity",
            "let _r = std::fs::read_some_result(0i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "fs_write_some_result_wrong_type",
            "let _r = std::fs::write_some_result(0i64, 1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "fs_flush_result_wrong_arity",
            "let _r = std::fs::flush_file_result()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "io_write_all_result_wrong_arity",
            "let _r = std::io::write_all_result(0i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "env_set_var_result_wrong_arity",
            "let _r = std::env::set_var_result(\"X\")",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "env_current_dir_result_wrong_arity",
            "let _r = std::env::current_dir_result(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "io_print_result_wrong_type",
            "let _r = std::io::print_result(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_fs_read_some_result",
            "let _r = std::fs::read_some_result(0i64, 1i64)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-FS",
        ),
        (
            "freestanding_io_write_all_result",
            "let _r = std::io::write_all_result(0i64, 1i64)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-STDIO",
        ),
        (
            "freestanding_env_set_var_result",
            "let _r = std::env::set_var_result(\"X\", \"Y\")",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-STD-UNAVAILABLE",
        ),
        (
            "str_chars_wrong_arity",
            "let _v = std::str::chars()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "str_char_indices_wrong_type",
            "let _v = std::str::char_indices(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "str_bytes_wrong_arity",
            "let _v = std::str::bytes(\"a\", \"b\")",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "alloc_result_wrong_arity",
            "let _r = std::alloc::alloc(8usize)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "alloc_result_bad_align",
            "let _r = std::alloc::alloc(8usize, 3usize)",
            vec!["--check"],
            "E-UNSUPPORTED",
        ),
        (
            "alloc_result_wrong_size_type",
            "let _r = std::alloc::alloc(1i64, 8usize)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "alloc_dealloc_wrong_type",
            "std::alloc::dealloc(1i64, 8usize, 8usize)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_alloc_result",
            "let _r = std::alloc::alloc(8usize, 8usize)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-STD-UNAVAILABLE",
        ),
        (
            "alloc_realloc_wrong_arity",
            "let _r = std::alloc::realloc(0i64 as *mut u8, 8usize, 8usize)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "alloc_realloc_bad_align",
            "let _r = std::alloc::realloc(0i64 as *mut u8, 8usize, 3usize, 16usize)",
            vec!["--check"],
            "E-UNSUPPORTED",
        ),
        (
            "alloc_realloc_wrong_type",
            "let _r = std::alloc::realloc(0i64, 8usize, 8usize, 16usize)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_alloc_realloc",
            "let _r = std::alloc::realloc(0i64 as *mut u8, 8usize, 8usize, 16usize)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-STD-UNAVAILABLE",
        ),
        (
            "alloc_pool_new_wrong_arity",
            "let _r = std::alloc::pool_new(0i64 as *mut u8, 64usize)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "alloc_pool_alloc_wrong_type",
            "let _r = std::alloc::pool_alloc(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "alloc_pool_free_wrong_ptr",
            "let _b = std::alloc::pool_free(1i64, 0i64 as *mut u8)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "thread_spawn_wrong_arity",
            "let _o = std::thread::spawn()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "thread_spawn_wrong_type",
            "let _o = std::thread::spawn(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "thread_join_wrong_type",
            "let _b = std::thread::join(true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_thread_spawn",
            "let _o = std::thread::spawn()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-THREADS",
        ),
        (
            "thread_tls_alloc_wrong_arity",
            "let _o = std::thread::tls_alloc(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "thread_tls_set_wrong_arity",
            "let _b = std::thread::tls_set(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "thread_tls_get_wrong_type",
            "let _o = std::thread::tls_get(true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_tls_alloc",
            "let _o = std::thread::tls_alloc()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-THREADS",
        ),
        (
            "thread_tls_alloc_dtor_wrong_arity",
            "let _o = std::thread::tls_alloc_dtor()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "thread_tls_alloc_dtor_wrong_type",
            "let _o = std::thread::tls_alloc_dtor(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_tls_alloc_dtor",
            "let _o = std::thread::tls_alloc_dtor(0i64)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-THREADS",
        ),
        (
            "sync_mutex_new_wrong_arity",
            "let _o = std::sync::mutex_new(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "sync_mutex_lock_wrong_type",
            "let _b = std::sync::mutex_lock(true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_mutex_new",
            "let _o = std::sync::mutex_new()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-THREADS",
        ),
        (
            "sync_mutex_lock_guard_wrong_arity",
            "let _g = std::sync::mutex_lock_guard()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "sync_mutex_lock_guard_wrong_type",
            "let _g = std::sync::mutex_lock_guard(true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "sync_mutex_guard_not_copy",
            "let m = std::sync::mutex_new()\n    let h: i64 = match m { Option::Some(x) => x, Option::None => { return 0i64 } }\n    let o = std::sync::mutex_lock_guard(h)\n    let g = match o { Option::Some(x) => x, Option::None => { return 0i64 } }\n    let a = g\n    let b = g\n    let _ = a\n    let _ = b",
            vec!["--check"],
            "E-USE-AFTER-MOVE",
        ),
        (
            "sync_condvar_new_wrong_arity",
            "let _o = std::sync::condvar_new(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "sync_condvar_wait_wrong_type",
            "let _b = std::sync::condvar_wait(1i64, true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_condvar_new",
            "let _o = std::sync::condvar_new()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-THREADS",
        ),
        (
            "thread_spawn_value_wrong_type",
            "let _o = std::thread::spawn_value(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "thread_join_value_wrong_type",
            "let _v = std::thread::join_value(true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "thread_detach_wrong_arity",
            "let _b = std::thread::detach()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "freestanding_thread_detach",
            "let _b = std::thread::detach(1i64)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-THREADS",
        ),
        (
            "event_loop_new_wrong_arity",
            "let _o = std::event::loop_new(1i64)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "event_loop_post_wrong_type",
            "let _b = std::event::loop_post(1i64, true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "event_loop_poll_wrong_type",
            "let _o = std::event::loop_poll(true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_event_loop_new",
            "let _o = std::event::loop_new()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-THREADS",
        ),
        (
            "ffi_cstr_len_wrong_arity",
            "let _n = std::ffi::cstr_len()",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "ffi_cstr_len_wrong_type",
            "let _n = std::ffi::cstr_len(true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "ffi_cstr_to_string_wrong_type",
            "let _s = std::ffi::cstr_to_string(1i64)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_cstr_to_string",
            "let _s = std::ffi::cstr_to_string(0i64 as *const u8)",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-NO-ALLOC",
        ),
        (
            "ffi_abi_check_wrong_arity",
            "let _r = std::ffi::abi_check(1u32)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "ffi_abi_check_wrong_type",
            "let _r = std::ffi::abi_check(true, 1u32)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "ffi_errno_wrong_arity",
            "let _e = std::ffi::errno(1i32)",
            vec!["--check"],
            "E-CALL-ARITY",
        ),
        (
            "ffi_set_errno_wrong_type",
            "std::ffi::set_errno(true)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
        (
            "freestanding_ffi_errno",
            "let _e = std::ffi::errno()",
            vec!["--check", "--freestanding"],
            "E-PLATFORM-STD-UNAVAILABLE",
        ),
        (
            "file_raii_requires_mut_ref",
            "let r = std::fs::create(\"x\")\n    let f: File = match r { Option::Some(x) => x, Option::None => { return 0i64 } }\n    let d: [u8; 1] = [1u8]\n    let _w = std::fs::write_some(f, &d)",
            vec!["--check"],
            "E-TYPE-MISMATCH",
        ),
    ];
    for (tag, body, args, code) in cases {
        let p = dir.join(format!("{tag}.man"));
        std::fs::write(
            &p,
            format!("{HDR}fn main() i64 {{\n    {body}\n    return 0i64\n}}\n"),
        )
        .expect("写源码");
        let sp = p.to_str().expect("utf8").to_string();
        let mut full = args.clone();
        full.push(&sp);
        let (c, out, err) = run_env(&home, &full, &[]);
        assert_eq!(c, Some(1), "[{tag}] 应编译失败：{out}{err}");
        assert!(err.contains(code), "[{tag}] 应报 {code}：{out}{err}");
    }
}

/// 正例：`std::env::set_var` + `std::fs::rename`/`std::fs::remove`（use 导入裸名）；
/// set_var 后 getenv 可见；rename 后旧路径读失败、新路径内容正确；remove 后读失败；
/// 对不存在路径 rename/remove → false。
#[test]
fn host_std_set_var_and_fs_remove_rename() {
    let home = prepare("home_setvar");
    let dir = prepare("setvar");
    let a = dir.join("a.txt");
    let b = dir.join("b.txt");
    let c = dir.join("c.txt");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::env::set_var
use std::fs::rename
use std::fs::remove
fn main() i64 {{
    if !set_var("MAN_STD_SETVAR_TEST", "v-123") {{ return 1i64 }}
    let o: Option<String> = std::env::var("MAN_STD_SETVAR_TEST")
    let ok: bool = match o {{
        Option::Some(s) => string_eq_str(s, "v-123"),
        Option::None => false,
    }}
    if !ok {{ return 2i64 }}
    if !std::fs::write_string("{a}", "payload") {{ return 3i64 }}
    if !rename("{a}", "{b}") {{ return 4i64 }}
    let ob: Option<String> = std::fs::read_to_string("{b}")
    let ok2: bool = match ob {{
        Option::Some(s) => string_eq_str(s, "payload"),
        Option::None => false,
    }}
    if !ok2 {{ return 5i64 }}
    if rename("{a}", "{c}") {{ return 6i64 }}
    if !remove("{b}") {{ return 7i64 }}
    let m: Option<String> = std::fs::read_to_string("{b}")
    let gone: bool = match m {{
        Option::Some(_s) => false,
        Option::None => true,
    }}
    if !gone {{ return 8i64 }}
    if remove("{b}") {{ return 9i64 }}
    return 0i64
}}
"#,
        a = man(&a),
        b = man(&b),
        c = man(&c),
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "set_var/rename/remove 程序应 exit 0：{out}{err}"
    );
    assert!(!a.exists(), "rename 后旧路径不应存在");
    assert!(!b.exists(), "remove 后目标路径不应存在");
}

/// 正例：`std::io::print`/`std::io::eprint`（use 导入与全限定路径）写真实 stdout/stderr，
/// 返回是否写满；空串也成功。
#[test]
fn host_std_io_print_and_eprint() {
    let home = prepare("home_io");
    let dir = prepare("io");
    let src = format!(
        r#"{HDR}use std::io::print
use std::io::eprint
fn main() i64 {{
    if !print("std-io-out") {{ return 1i64 }}
    if !eprint("std-io-err") {{ return 2i64 }}
    if !std::io::print("") {{ return 3i64 }}
    if !std::io::eprint("std-io-err-2") {{ return 4i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "io print/eprint 程序应 exit 0：{out}{err}");
    assert!(out.contains("std-io-out"), "stdout 应含 std-io-out：{out}");
    assert!(err.contains("std-io-err"), "stderr 应含 std-io-err：{err}");
}

/// 正例：`std::env::remove_var`、`std::fs::append_string`、`std::fs::exists`（use 导入 + 全限定）。
/// remove_var 后 var 返回 None；append_string 追加（含空串）；exists 对存在的文件 true、缺失 false。
#[test]
fn host_std_append_exists_and_remove_var() {
    let home = prepare("home_append");
    let dir = prepare("append");
    let path = dir.join("log.txt");
    let missing = dir.join("missing.txt");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::env::remove_var
fn main() i64 {{
    if !std::env::set_var("MAN_RMV_TEST", "1") {{ return 1i64 }}
    if !remove_var("MAN_RMV_TEST") {{ return 2i64 }}
    let o: Option<String> = std::env::var("MAN_RMV_TEST")
    let gone: bool = match o {{
        Option::Some(_s) => false,
        Option::None => true,
    }}
    if !gone {{ return 3i64 }}
    if !std::fs::write_string("{path}", "a") {{ return 4i64 }}
    if !std::fs::append_string("{path}", "bc") {{ return 5i64 }}
    if !std::fs::append_string("{path}", "") {{ return 6i64 }}
    let r: Option<String> = std::fs::read_to_string("{path}")
    let ok: bool = match r {{
        Option::Some(s) => string_eq_str(s, "abc"),
        Option::None => false,
    }}
    if !ok {{ return 7i64 }}
    if !std::fs::exists("{path}") {{ return 8i64 }}
    if std::fs::exists("{missing}") {{ return 9i64 }}
    if !std::fs::remove("{path}") {{ return 10i64 }}
    if std::fs::exists("{path}") {{ return 11i64 }}
    return 0i64
}}
"#,
        path = man(&path),
        missing = man(&missing),
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "append/exists/remove_var 程序应 exit 0：{out}{err}"
    );
    assert!(!path.exists(), "remove 后文件不应存在");
    assert!(std::fs::read_to_string(&path).is_err());
}

/// 正例：`std::time::sleep_ms`——0ms 成功、负数 false、1100ms 至少跨过 1 个 unix 秒（真实等待）。
#[test]
fn host_std_time_sleep_ms() {
    let home = prepare("home_sleep");
    let dir = prepare("sleep");
    let src = format!(
        r#"{HDR}fn main() i64 {{
    if !std::time::sleep_ms(0i64) {{ return 1i64 }}
    if std::time::sleep_ms(-1i64) {{ return 2i64 }}
    let t1: i64 = std::time::unix_seconds()
    if !std::time::sleep_ms(1100i64) {{ return 3i64 }}
    let t2: i64 = std::time::unix_seconds()
    if t2 <= t1 {{ return 4i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "sleep_ms 程序应 exit 0：{out}{err}");
}

/// 正例：`create_dir`/`remove_dir`、`current_dir`/`set_current_dir`、`unix_millis`、`io::flush`。
/// create_dir 后可在子目录写相对文件（证明 chdir 生效）；切回原目录成功；unix_millis 与 unix_seconds
/// 同一时间量级（±2s）；flush 成功。
#[test]
fn host_std_dirs_time_millis_current_dir_flush() {
    let home = prepare("home_dirs");
    let dir = prepare("dirs");
    let sub = dir.join("sub_new_xyz");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::env::current_dir
use std::io::flush
fn main() i64 {{
    let sub: &str = "{sub}"
    if std::fs::exists(sub) {{ return 1i64 }}
    if !std::fs::create_dir(sub) {{ return 2i64 }}
    if !std::fs::write_string("{sub}/f.txt", "x") {{ return 3i64 }}
    if !std::fs::remove("{sub}/f.txt") {{ return 4i64 }}
    if !std::fs::remove_dir(sub) {{ return 5i64 }}
    if std::fs::remove_dir(sub) {{ return 6i64 }}
    let o: Option<String> = current_dir()
    let orig: String = match o {{
        Option::Some(s) => s,
        Option::None => string_from(""),
    }}
    if string_len(orig) == 0usize {{ return 7i64 }}
    if !std::fs::create_dir(sub) {{ return 8i64 }}
    if !std::env::set_current_dir(sub) {{ return 9i64 }}
    if !std::fs::write_string("inside.txt", "z") {{ return 10i64 }}
    if !std::env::set_current_dir(&orig) {{ return 11i64 }}
    let ms: i64 = std::time::unix_millis()
    if ms < 1700000000000i64 {{ return 12i64 }}
    let sec: i64 = std::time::unix_seconds()
    if ms / 1000i64 < sec - 2i64 {{ return 13i64 }}
    if ms / 1000i64 > sec + 2i64 {{ return 14i64 }}
    if !flush() {{ return 15i64 }}
    if !std::io::flush() {{ return 16i64 }}
    return 0i64
}}
"#,
        sub = man(&sub),
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "dirs/millis/current_dir/flush 程序应 exit 0：{out}{err}"
    );
    assert!(
        sub.join("inside.txt").is_file(),
        "chdir 后相对写法应落在子目录"
    );
}

/// 正例：`std::process::args()` 与 `std::env::args()`（别名）——编译成 host exe 后带参数运行，
/// argv[0] 为程序路径，其后参数与传入一致（Vec<String> owned for-each 逐项比较）。
#[test]
fn host_std_process_args() {
    let home = prepare("home_args");
    let dir = prepare("args");
    let src = format!(
        r#"{HDR}fn main() i64 {{
    let a: Vec<String> = std::process::args()
    let b: Vec<String> = std::env::args()
    if vec_len(a) != 4usize {{ return 1i64 }}
    if vec_len(b) != 4usize {{ return 2i64 }}
    let mut i: i64 = 0i64
    let mut seen_a: bool = false
    let mut seen_b: bool = false
    let mut seen_u: bool = false
    for s in a {{
        if i == 0i64 {{
            if string_len(s) == 0usize {{ return 4i64 }}
        }}
        if i == 1i64 {{
            if string_eq_str(s, "alpha") {{ seen_a = true }}
        }}
        if i == 2i64 {{
            if string_eq_str(s, "beta") {{ seen_b = true }}
        }}
        if i == 3i64 {{
            if string_eq_str(s, "中文参数") {{ seen_u = true }}
        }}
        i = i + 1i64
    }}
    if !seen_a || !seen_b || !seen_u {{ return 3i64 }}
    if i != 4i64 {{ return 5i64 }}
    let mut j: i64 = 0i64
    let mut seen_bu: bool = false
    for t in b {{
        if j == 3i64 {{
            if string_eq_str(t, "中文参数") {{ seen_bu = true }}
        }}
        j = j + 1i64
    }}
    if !seen_bu {{ return 6i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let exe = dir.join(if cfg!(windows) { "prog.exe" } else { "prog" });
    let (c, out, err) = run_env(
        &home,
        &["-o", exe.to_str().expect("utf8"), p.to_str().expect("utf8")],
        &[],
    );
    assert_eq!(c, Some(0), "process.args 程序应编译成功：{out}{err}");
    let run = Command::new(&exe)
        .args(["alpha", "beta", "中文参数"])
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑编译产物");
    let so = String::from_utf8_lossy(&run.stdout).to_string();
    let se = String::from_utf8_lossy(&run.stderr).to_string();
    assert_eq!(
        run.status.code(),
        Some(0),
        "带 alpha/beta/中文参数 运行应 exit 0（argv[0] 为程序路径、Unicode 参数原样到达）：{so}{se}"
    );
}

/// 正例：字节 API `std::fs::write(path: &str, data: &[u8]) -> bool` /
/// `std::fs::read(path: &str) -> Option<Vec<u8>>`——写入含 NUL 与 0xFF 的原始字节（非 UTF-8），
/// 读回逐字节一致；`read_to_string` 对同一文件返回 None（证明确为字节 API，不走 UTF-8 校验）；
/// 空文件 Some(len 0)、缺失文件 None、写不存在目录 false；`&[u8; N]` 与 `&Vec<u8>` 两种实参均可强转。
#[test]
fn host_std_fs_read_write_bytes() {
    let home = prepare("home_fsbytes");
    let dir = prepare("fsbytes");
    let path = dir.join("raw.bin");
    let empty = dir.join("empty.bin");
    let missing = dir.join("missing.bin");
    let bad = dir.join("no_such_dir").join("x.bin");
    let path2 = dir.join("from_vec.bin");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}fn is_raw(v: Vec<u8>) bool {{
    let n: usize = vec_len(v)
    if n != 5usize {{ return false }}
    if v[0] != 0u8 {{ return false }}
    if v[1] != 1u8 {{ return false }}
    if v[2] != 255u8 {{ return false }}
    if v[3] != 65u8 {{ return false }}
    if v[4] != 10u8 {{ return false }}
    return true
}}
fn is_hi(v: Vec<u8>) bool {{
    let n: usize = vec_len(v)
    if n != 2usize {{ return false }}
    if v[0] != 104u8 {{ return false }}
    if v[1] != 105u8 {{ return false }}
    return true
}}
fn main() i64 {{
    let data: [u8; 5] = [0u8, 1u8, 255u8, 65u8, 10u8]
    if !std::fs::write("{path}", &data) {{ return 1i64 }}
    let o: Option<Vec<u8>> = std::fs::read("{path}")
    let ok: bool = match o {{
        Option::Some(v) => is_raw(v),
        Option::None => false,
    }}
    if !ok {{ return 2i64 }}
    let s: Option<String> = std::fs::read_to_string("{path}")
    let is_none: bool = match s {{
        Option::Some(_x) => false,
        Option::None => true,
    }}
    if !is_none {{ return 3i64 }}
    let mut v: Vec<u8> = Vec::new()
    vec_push(v, 104u8)
    vec_push(v, 105u8)
    if !std::fs::write("{path2}", &v) {{ return 4i64 }}
    let o2: Option<Vec<u8>> = std::fs::read("{path2}")
    let ok2: bool = match o2 {{
        Option::Some(w) => is_hi(w),
        Option::None => false,
    }}
    if !ok2 {{ return 5i64 }}
    if !std::fs::write_string("{empty}", "") {{ return 6i64 }}
    let oe: Option<Vec<u8>> = std::fs::read("{empty}")
    let ok3: bool = match oe {{
        Option::Some(e) => vec_len(e) == 0usize,
        Option::None => false,
    }}
    if !ok3 {{ return 7i64 }}
    let om: Option<Vec<u8>> = std::fs::read("{missing}")
    let none_m: bool = match om {{
        Option::Some(_m) => false,
        Option::None => true,
    }}
    if !none_m {{ return 8i64 }}
    if std::fs::write("{bad}", &data) {{ return 9i64 }}
    return 0i64
}}
"#,
        path = man(&path),
        path2 = man(&path2),
        empty = man(&empty),
        missing = man(&missing),
        bad = man(&bad),
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "fs read/write 字节 API 程序应 exit 0：{out}{err}"
    );
}

/// 正例：`std::env::vars() -> Vec<(String, String)>` —— 通过进程环境注入两个变量
/// （含 UTF-8 中文值），逐个 for-each 解构元组匹配；再 set_var 后重新取回，确认能看到新变量。
#[test]
fn host_std_env_vars() {
    let home = prepare("home_vars");
    let dir = prepare("vars");
    let src = format!(
        r#"{HDR}fn main() i64 {{
    let vars: Vec<(String, String)> = std::env::vars()
    if vec_len(vars) == 0usize {{ return 1i64 }}
    let mut found_a: bool = false
    for (k, v) in vars {{
        if string_eq_str(k, "MAN_STD_VARS_A") {{
            if string_eq_str(v, "va-1") {{ found_a = true }}
        }}
    }}
    if !found_a {{ return 2i64 }}
    let vars2: Vec<(String, String)> = std::env::vars()
    let mut found_b: bool = false
    for (k, v) in vars2 {{
        if string_eq_str(k, "MAN_STD_VARS_B") {{
            if string_eq_str(v, "中文值") {{ found_b = true }}
        }}
    }}
    if !found_b {{ return 3i64 }}
    if !std::env::set_var("MAN_STD_VARS_C", "vc-9") {{ return 4i64 }}
    let vars3: Vec<(String, String)> = std::env::vars()
    let mut found_c: bool = false
    for (k, v) in vars3 {{
        if string_eq_str(k, "MAN_STD_VARS_C") {{
            if string_eq_str(v, "vc-9") {{ found_c = true }}
        }}
    }}
    if !found_c {{ return 5i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(
        &home,
        &["--run", &sp],
        &[("MAN_STD_VARS_A", "va-1"), ("MAN_STD_VARS_B", "中文值")],
    );
    assert_eq!(c, Some(0), "env::vars 程序应 exit 0：{out}{err}");
}

/// 正例：`File` RAII 面——`File`（`{handle:i64}`，非 Copy）/`Path`（str 别名）与
/// `std::fs::{open,create,read_some,write_some,flush_file,close_file}`：
/// create 写含 NUL/0xFF 的原始字节 → flush/close → open 后短缓冲分两次读回、再读返回 Some(0)（EOF）、
/// 缺失路径 open → None、写不存在目录 create → None；`use std::fs::File`/`use std::path::Path` 可导入。
#[test]
fn host_std_fs_file_handle() {
    let home = prepare("home_fileh");
    let dir = prepare("fileh");
    let path = dir.join("h.bin");
    let missing = dir.join("missing.bin");
    let bad = dir.join("no_such_dir").join("h.bin");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::fs::File
use std::path::Path
use std::fs::open
use std::fs::create
use std::fs::read_some
use std::fs::write_some
use std::fs::flush_file
use std::fs::close_file
fn main() i64 {{
    let p: &Path = "{path}"
    let o: Option<File> = create(p)
    let mut f: File = match o {{
        Option::Some(x) => x,
        Option::None => {{ return 1i64 }},
    }}
    let data: [u8; 5] = [104u8, 105u8, 0u8, 255u8, 10u8]
    let w: Option<i64> = write_some(&mut f, &data)
    let wn: i64 = match w {{
        Option::Some(n) => n,
        Option::None => -1i64,
    }}
    if wn < 0i64 {{ return 2i64 }}
    if wn != 5i64 {{ return 3i64 }}
    if !flush_file(&mut f) {{ return 4i64 }}
    if !close_file(&mut f) {{ return 5i64 }}
    if close_file(&mut f) {{ return 6i64 }}
    let o2: Option<File> = open(p)
    let mut g: File = match o2 {{
        Option::Some(x) => x,
        Option::None => {{ return 7i64 }},
    }}
    let mut buf: [u8; 3] = [0u8, 0u8, 0u8]
    let r: Option<i64> = read_some(&mut g, &mut buf)
    let rn: i64 = match r {{
        Option::Some(n) => n,
        Option::None => -1i64,
    }}
    if rn < 0i64 {{ return 7i64 }}
    if rn != 3i64 {{ return 8i64 }}
    if buf[0] != 104u8 {{ return 9i64 }}
    if buf[1] != 105u8 {{ return 10i64 }}
    if buf[2] != 0u8 {{ return 11i64 }}
    let mut buf2: [u8; 4] = [0u8, 0u8, 0u8, 0u8]
    let r2: Option<i64> = read_some(&mut g, &mut buf2)
    let rn2: i64 = match r2 {{
        Option::Some(n) => n,
        Option::None => -1i64,
    }}
    if rn2 < 0i64 {{ return 12i64 }}
    if rn2 != 2i64 {{ return 13i64 }}
    if buf2[0] != 255u8 {{ return 14i64 }}
    if buf2[1] != 10u8 {{ return 15i64 }}
    let r3: Option<i64> = read_some(&mut g, &mut buf2)
    let rn3: i64 = match r3 {{
        Option::Some(n) => n,
        Option::None => -1i64,
    }}
    if rn3 < 0i64 {{ return 16i64 }}
    if rn3 != 0i64 {{ return 17i64 }}
    if !close_file(&mut g) {{ return 18i64 }}
    let missing: Option<File> = open("{missing}")
    let is_none: bool = match missing {{
        Option::Some(_x) => false,
        Option::None => true,
    }}
    if !is_none {{ return 19i64 }}
    let o3: Option<File> = create("{bad}")
    let bad_none: bool = match o3 {{
        Option::Some(_y) => false,
        Option::None => true,
    }}
    if !bad_none {{ return 20i64 }}
    return 0i64
}}
"#,
        path = man(&path),
        missing = man(&missing),
        bad = man(&bad),
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "File 句柄程序应 exit 0：{out}{err}");
}

/// 正例：`std::io::{stdout,stderr}` 句柄（v1 与 `File` 同为 i64 `FILE*` 句柄）与
/// `std::io::write_all(handle, &[u8]) -> bool`：向 stdout/stderr 写原始字节并由测试捕获比对；
/// 同一 `write_all` 也接受 `fs::create` 得到的文件句柄，写后 close 再用 `fs::read` 读回校验。
#[test]
fn host_std_io_stdout_stderr_handles() {
    let home = prepare("home_iostd");
    let dir = prepare("iostd");
    let path = dir.join("std.bin");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::io::Stdout
use std::io::Stderr
use std::io::stdout
use std::io::stderr
use std::io::write_all
use std::io::flush_file
use std::fs::File
use std::fs::create
use std::fs::read
use std::fs::close_file
fn is_zy(v: Vec<u8>) bool {{
    let n: usize = vec_len(v)
    if n != 3usize {{ return false }}
    if v[0] != 122u8 {{ return false }}
    if v[1] != 121u8 {{ return false }}
    if v[2] != 10u8 {{ return false }}
    return true
}}
fn main() i64 {{
    let o: Stdout = stdout()
    let e: Stderr = stderr()
    if o == 0i64 {{ return 1i64 }}
    if e == 0i64 {{ return 2i64 }}
    let a: [u8; 6] = [111u8, 117u8, 116u8, 45u8, 104u8, 105u8]
    let b: [u8; 6] = [101u8, 114u8, 114u8, 45u8, 104u8, 105u8]
    if !write_all(o, &a) {{ return 3i64 }}
    if !write_all(e, &b) {{ return 4i64 }}
    if !flush_file(o) {{ return 5i64 }}
    if !flush_file(e) {{ return 6i64 }}
    let fo: Option<File> = create("{path}")
    let mut f: File = match fo {{
        Option::Some(x) => x,
        Option::None => {{ return 7i64 }},
    }}
    let c: [u8; 3] = [122u8, 121u8, 10u8]
    if !write_all(&mut f, &c) {{ return 8i64 }}
    if !close_file(&mut f) {{ return 9i64 }}
    let r: Option<Vec<u8>> = read("{path}")
    let ok: bool = match r {{
        Option::Some(v) => is_zy(v),
        Option::None => false,
    }}
    if !ok {{ return 10i64 }}
    return 0i64
}}
"#,
        path = man(&path),
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let exe = dir.join(if cfg!(windows) { "prog.exe" } else { "prog" });
    let (c, out, err) = run_env(
        &home,
        &["-o", exe.to_str().expect("utf8"), p.to_str().expect("utf8")],
        &[],
    );
    assert_eq!(c, Some(0), "io 句柄程序应编译成功：{out}{err}");
    let run = Command::new(&exe)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑编译产物");
    assert_eq!(
        run.status.code(),
        Some(0),
        "io 句柄程序应 exit 0：stdout={:?} stderr={:?}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(run.stdout, b"out-hi", "stdout 句柄应写出 out-hi");
    assert_eq!(run.stderr, b"err-hi", "stderr 句柄应写出 err-hi");
}

/// 正例：`std::alloc::try_alloc(size: usize, align: usize) -> Option<*mut u8>` 与
/// `std::alloc::try_alloc_zeroed(...)`：Some 得到可读写指针（写入/读回校验），zeroed 首次读到 0；
/// 对齐必须是编译期字面量、<=16；`free` 释放。OOM 返回 None 由 `oom_injection` 另测。
#[test]
fn host_std_alloc_try_alloc() {
    let home = prepare("home_alloc_try");
    let dir = prepare("alloc_try");
    let src = format!(
        r#"{HDR}fn read_byte(p: *mut u8) u8 {{
    unsafe {{ return *p }}
}}
fn write_byte(p: *mut u8, v: u8) {{
    unsafe {{ *p = v }}
}}
fn main() i64 {{
    let o: Option<*mut u8> = std::alloc::try_alloc(64usize, 8usize)
    let p: *mut u8 = match o {{
        Option::Some(x) => x,
        Option::None => 0usize as *mut u8,
    }}
    if p as usize == 0usize {{ return 1i64 }}
    write_byte(p, 55u8)
    let v: u8 = read_byte(p)
    if v != 55u8 {{ return 2i64 }}
    unsafe {{ free(p) }}
    let z: Option<*mut u8> = std::alloc::try_alloc_zeroed(8usize, 8usize)
    let q: *mut u8 = match z {{
        Option::Some(x) => x,
        Option::None => 0usize as *mut u8,
    }}
    if q as usize == 0usize {{ return 3i64 }}
    let b0: u8 = read_byte(q)
    if b0 != 0u8 {{ return 4i64 }}
    write_byte(q, 9u8)
    let b1: u8 = read_byte(q)
    if b1 != 9u8 {{ return 5i64 }}
    unsafe {{ free(q) }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "try_alloc 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08/GL-11c：`std::alloc::Region`（固定预算 bump 分配器）v1。
/// 绝对地址对齐、连续 bump、容量耗尽/非法对齐返回 None、reset 整体回收后复用、
/// 非对齐基址仍返回对齐指针、零长度 Region 不可分配。
#[test]
fn host_std_alloc_region_bump_reset_and_bounds() {
    let home = prepare("home_region");
    let dir = prepare("region");
    let src = format!(
        r#"{HDR}static mut B: [u8; 64] = [0u8; 64]
use std::alloc::Region
fn main() i64 {{
    let mut base: *mut u8 = 0i64 as *mut u8
    unsafe {{ base = B as *mut u8 }}
    let mut r: Region = std::alloc::region_new(base, 64usize)
    let p1 = std::alloc::region_alloc(&mut r, 3usize, 8usize)
    let q1: *mut u8 = match p1 {{ Option::Some(x) => x, Option::None => 0i64 as *mut u8 }}
    if q1 as usize == 0usize {{ return 1i64 }}
    if (q1 as usize) % 8usize != 0usize {{ return 2i64 }}
    let p2 = std::alloc::region_alloc(&mut r, 5usize, 8usize)
    let q2: *mut u8 = match p2 {{ Option::Some(x) => x, Option::None => 0i64 as *mut u8 }}
    if q2 as usize == 0usize {{ return 3i64 }}
    if (q2 as usize) % 8usize != 0usize {{ return 4i64 }}
    if (q2 as usize) - (q1 as usize) != 8usize {{ return 5i64 }}
    unsafe {{
        *q1 = 65u8
        *q2 = 66u8
    }}
    let p3 = std::alloc::region_alloc(&mut r, 100usize, 8usize)
    match p3 {{ Option::Some(_x) => {{ return 6i64 }}, Option::None => {{}} }}
    let bad = std::alloc::region_alloc(&mut r, 8usize, 3usize)
    match bad {{ Option::Some(_x) => {{ return 7i64 }}, Option::None => {{}} }}
    let bad0 = std::alloc::region_alloc(&mut r, 8usize, 0usize)
    match bad0 {{ Option::Some(_x) => {{ return 8i64 }}, Option::None => {{}} }}
    std::alloc::region_reset(&mut r)
    if r.cursor != 0usize {{ return 9i64 }}
    let p4 = std::alloc::region_alloc(&mut r, 64usize, 1usize)
    match p4 {{ Option::Some(_x) => {{}}, Option::None => {{ return 10i64 }} }}
    let p5 = std::alloc::region_alloc(&mut r, 1usize, 8usize)
    match p5 {{ Option::Some(_x) => {{ return 11i64 }}, Option::None => {{}} }}
    let base2: *mut u8 = (base as usize + 1usize) as *mut u8
    let mut r2: Region = std::alloc::region_new(base2, 63usize)
    let p6 = std::alloc::region_alloc(&mut r2, 1usize, 8usize)
    let q6: *mut u8 = match p6 {{ Option::Some(x) => x, Option::None => 0i64 as *mut u8 }}
    if q6 as usize == 0usize {{ return 12i64 }}
    if (q6 as usize) % 8usize != 0usize {{ return 13i64 }}
    if (q6 as usize) < (base2 as usize) {{ return 14i64 }}
    let mut rz: Region = std::alloc::region_new(base, 0usize)
    let pz = std::alloc::region_alloc(&mut rz, 1usize, 8usize)
    match pz {{ Option::Some(_x) => {{ return 15i64 }}, Option::None => {{}} }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Region 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08/GL-11c：`Region` 的构造/bump/reset 是纯计算，不分配、不阻塞，
/// `#[no_alloc]`（以及 ISR 同族检查）允许使用固定预算 Region。
#[test]
fn no_alloc_function_can_use_region() {
    let home = prepare("home_noalloc_region");
    let dir = prepare("noalloc_region");
    let src = format!(
        r#"{HDR}static mut B: [u8; 64] = [0u8; 64]
use std::alloc::Region
#[no_alloc]
fn f(base: *mut u8) i64 {{
    let mut r: Region = std::alloc::region_new(base, 64usize)
    let p = std::alloc::region_alloc(&mut r, 8usize, 8usize)
    match p {{
        Option::Some(_x) => {{
            std::alloc::region_reset(&mut r)
            return 0i64
        }}
        Option::None => {{ return 1i64 }}
    }}
}}
fn main() i64 {{
    let mut base: *mut u8 = 0i64 as *mut u8
    unsafe {{ base = B as *mut u8 }}
    return f(base)
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--check", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "no_alloc 使用 Region 应通过 --check：{out}{err}"
    );
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "no_alloc 使用 Region 应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08/GL-11c：Region 不依赖 OS/分配器，64 位 freestanding 也应可用
/// （`use std::alloc::Region` 与 Region 家族不被 STD-UNAVAILABLE/NO-ALLOC 总门阻挡）。
#[test]
fn region_available_on_freestanding_without_os_or_allocator() {
    let home = prepare("home_region_free");
    let dir = prepare("region_free");
    let src = format!(
        r#"{HDR}static mut B: [u8; 64] = [0u8; 64]
use std::alloc::Region
fn main() i64 {{
    let mut base: *mut u8 = 0i64 as *mut u8
    unsafe {{ base = B as *mut u8 }}
    let mut r: Region = std::alloc::region_new(base, 64usize)
    let p = std::alloc::region_alloc(&mut r, 8usize, 8usize)
    match p {{
        Option::Some(_x) => {{ return 0i64 }}
        Option::None => {{ return 1i64 }}
    }}
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--check", "--freestanding", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "freestanding 使用 Region 应通过 --check：{out}{err}"
    );
    let (c, out, err) = run_env(&home, &["--emit-ir", "--freestanding", &sp], &[]);
    assert_eq!(c, Some(0), "freestanding Region 应能生成 IR：{out}{err}");
    assert!(
        out.contains("__man_std_alloc_region_alloc"),
        "freestanding IR 应含 Region helper：{out}"
    );
}

/// 2027-01-02 GL-08/GL-11c：Region 在 32 位 freestanding 目标也可用——Region 的
/// `base/len/cursor` 随 `usize` 为 `{ptr,i32,i32}`；codegen helper 必须按 i32 字段读写
/// （偏移 4/8），不能沿用 64 位的 i64 偏移 8/16。
#[test]
fn region_available_on_32bit_freestanding_ir() {
    let home = prepare("home_region32");
    let dir = prepare("region32");
    let src = format!(
        r#"{HDR}static mut B: [u8; 64] = [0u8; 64]
use std::alloc::Region
fn main() i64 {{
    let mut base: *mut u8 = 0i64 as *mut u8
    unsafe {{ base = B as *mut u8 }}
    let mut r: Region = std::alloc::region_new(base, 64usize)
    let p = std::alloc::region_alloc(&mut r, 8usize, 8usize)
    match p {{
        Option::Some(_x) => {{
            std::alloc::region_reset(&mut r)
            return 0i64
        }}
        Option::None => {{ return 1i64 }}
    }}
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(
        &home,
        &[
            "--check",
            "--freestanding",
            "--target",
            "riscv32-unknown-none-elf",
            &sp,
        ],
        &[],
    );
    assert_eq!(
        c,
        Some(0),
        "32 位 freestanding 使用 Region 应通过 --check：{out}{err}"
    );
    let (c, out, err) = run_env(
        &home,
        &[
            "--emit-ir",
            "--freestanding",
            "--target",
            "riscv32-unknown-none-elf",
            &sp,
        ],
        &[],
    );
    assert_eq!(
        c,
        Some(0),
        "32 位 freestanding Region 应能生成 IR：{out}{err}"
    );
    assert!(
        out.contains("__man_std_alloc_region_alloc"),
        "32 位 IR 应含 Region helper：{out}"
    );
    assert!(
        out.contains("load i32, ptr %p_len") && out.contains("load i32, ptr %p_cur"),
        "32 位 Region helper 应按 i32 读取 len/cursor：{out}"
    );
    assert!(
        out.contains("store i32 %end32, ptr %p_cur"),
        "32 位 Region helper 应把 cursor 以 i32 写回：{out}"
    );
}

/// 负例：`#[no_alloc]` 函数调用 `std::alloc::try_alloc*` → `E-UNSUPPORTED`（alloc_usage 分类把
/// 它们视为分配入口；不能因为走 std::Lib 就绕过 no_alloc 检查）。
#[test]
fn no_alloc_function_cannot_call_alloc_try() {
    let home = prepare("home_noalloc_try");
    let dir = prepare("noalloc_try");
    let src = format!(
        r#"{HDR}#[no_alloc]
fn f() i64 {{
    let o: Option<*mut u8> = std::alloc::try_alloc(8usize, 8usize)
    return 0i64
}}
fn main() i64 {{ return 0i64 }}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--check", &sp], &[]);
    assert_eq!(c, Some(1), "no_alloc 调 try_alloc 应失败：{out}{err}");
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("`#[no_alloc]` 函数里不能用分配器"),
        "应报 no_alloc 分配禁用：{err}"
    );
}

/// 正例：`std::io::{stdin,read_some}`（v1 i64 FILE* 句柄）从管道读 5 字节并经 stdout 回显；
/// `IoError`（i64 errno 别名）`last_error()` 在打开缺失文件后非 0；`error_message(2)` 与
/// `error_message(last_error())` 均返回非空 Option<String>。测试在 Rust 侧用 piped stdin/stdout 驱动。
#[test]
fn host_std_io_stdin_and_errors() {
    let home = prepare("home_iostdin");
    let dir = prepare("iostdin");
    let missing = dir.join("no_such_file.bin");
    let man_missing = missing.display().to_string().replace('\\', "/");
    let man = r#"use std::io::Stdin
use std::io::Stdout
use std::io::stdin
use std::io::stdout
use std::io::read_some
use std::io::write_all
use std::io::flush_file
use std::io::IoError
use std::io::last_error
use std::io::error_message
use std::fs::File
fn main() i64 {
    let i: Stdin = stdin()
    if i == 0i64 { return 1i64 }
    let mut buf: [u8; 5] = [0u8, 0u8, 0u8, 0u8, 0u8]
    let r: Option<i64> = read_some(i, &mut buf)
    let rn: i64 = match r {
        Option::Some(n) => n,
        Option::None => -1i64,
    }
    if rn < 0i64 { return 2i64 }
    if rn != 5i64 { return 3i64 }
    let o: Stdout = stdout()
    let w: [u8; 5] = [buf[0], buf[1], buf[2], buf[3], buf[4]]
    if !write_all(o, &w) { return 4i64 }
    if !flush_file(o) { return 5i64 }
    let m1: Option<String> = error_message(2i64)
    let m1ok: bool = match m1 {
        Option::Some(s) => string_len(s) > 0usize,
        Option::None => false,
    }
    if !m1ok { return 6i64 }
    let bad: Option<File> = std::fs::open("{missing}")
    let bn: bool = match bad {
        Option::Some(_x) => false,
        Option::None => true,
    }
    if !bn { return 7i64 }
    let e2: IoError = last_error()
    if e2 == 0i64 { return 8i64 }
    let m2: Option<String> = error_message(e2)
    let m2ok: bool = match m2 {
        Option::Some(s) => string_len(s) > 0usize,
        Option::None => false,
    }
    if !m2ok { return 9i64 }
    return 0i64
}
"#;
    let src = format!("{HDR}{man}").replace("{missing}", &man_missing);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let exe = dir.join(if cfg!(windows) { "prog.exe" } else { "prog" });
    let (c, out, err) = run_env(
        &home,
        &["-o", exe.to_str().expect("utf8"), p.to_str().expect("utf8")],
        &[],
    );
    assert_eq!(c, Some(0), "stdin/IoError 程序应编译成功：{out}{err}");
    let mut child = Command::new(&exe)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("启动编译产物");
    {
        let mut sin = child.stdin.take().expect("stdin");
        sin.write_all(b"hello").expect("写 stdin");
    }
    let run = child.wait_with_output().expect("等待编译产物");
    assert_eq!(
        run.status.code(),
        Some(0),
        "stdin 回显程序应 exit 0：stderr={}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(run.stdout, b"hello", "stdin 的 5 字节应经 stdout 回显");
}

/// 2027-01-02 GL-08/GL-11c：`std::io::ErrorKind` / `std::io::Error {kind, code}` 与
/// `std::io::error_from_code(code: IoError) -> Error`。验证错误码保留、稳定类别分类，
/// 以及缺失文件后 `last_error()` 经分类得到 `ErrorKind::NotFound`。
#[test]
fn host_std_io_error_kind_and_code() {
    let home = prepare("home_ioerrtype");
    let dir = prepare("ioerrtype");
    let src = format!(
        r#"{HDR}use std::io::ErrorKind
use std::io::Error
use std::io::error_from_code
fn classify(code: i64) i64 {{
    let e: Error = error_from_code(code)
    if e.code != (code as u32) {{ return -1i64 }}
    match e.kind {{
        ErrorKind::NotFound => {{ return 0i64 }},
        ErrorKind::PermissionDenied => {{ return 1i64 }},
        ErrorKind::AlreadyExists => {{ return 2i64 }},
        ErrorKind::InvalidInput => {{ return 3i64 }},
        ErrorKind::Interrupted => {{ return 4i64 }},
        ErrorKind::TimedOut => {{ return 5i64 }},
        ErrorKind::OutOfMemory => {{ return 6i64 }},
        _ => {{ return 7i64 }},
    }}
}}
fn main() i64 {{
    if classify(2i64) != 0i64 {{ return 1i64 }}
    if classify(13i64) != 1i64 {{ return 2i64 }}
    if classify(17i64) != 2i64 {{ return 3i64 }}
    if classify(22i64) != 3i64 {{ return 4i64 }}
    if classify(4i64) != 4i64 {{ return 5i64 }}
    if classify(110i64) != 5i64 {{ return 6i64 }}
    if classify(138i64) != 5i64 {{ return 7i64 }}
    if classify(12i64) != 6i64 {{ return 8i64 }}
    if classify(999i64) != 7i64 {{ return 9i64 }}
    let o = std::fs::open("no_such_io_error_type_probe.txt")
    match o {{ Option::Some(_x) => {{ return 10i64 }}, Option::None => {{}} }}
    let le = std::io::last_error()
    let e2 = error_from_code(le)
    if e2.code != (le as u32) {{ return 11i64 }}
    match e2.kind {{
        ErrorKind::NotFound => {{ return 0i64 }},
        _ => {{ return 12i64 }},
    }}
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "io::Error 分类程序应 exit 0：{out}{err}");
}

/// 正例：`std::fs::file_size(path) -> Option<i64>`、`std::fs::is_dir(path) -> bool`、
/// `std::fs::is_file(path) -> bool`（v1 `_stat64`/`stat`）：普通文件 6 字节 → Some(6)、is_file 真、
/// is_dir 假；目录 → is_dir 真、is_file 假；缺失路径 → file_size None、is_dir/is_file 均假。
#[test]
fn host_std_fs_metadata_basic() {
    let home = prepare("home_fsmeta");
    let dir = prepare("fsmeta");
    let file = dir.join("meta.txt");
    let sub = dir.join("meta_dir");
    let missing = dir.join("meta_missing.txt");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let man_src = r#"fn main() i64 {
    if !std::fs::write_string("{file}", "abcdef") { return 1i64 }
    let n: Option<i64> = std::fs::file_size("{file}")
    let nn: i64 = match n {
        Option::Some(v) => v,
        Option::None => -1i64,
    }
    if nn != 6i64 { return 2i64 }
    if !std::fs::is_file("{file}") { return 3i64 }
    if std::fs::is_dir("{file}") { return 4i64 }
    if !std::fs::create_dir("{dir}") { return 5i64 }
    if !std::fs::is_dir("{dir}") { return 6i64 }
    if std::fs::is_file("{dir}") { return 7i64 }
    let m: Option<i64> = std::fs::file_size("{missing}")
    let mnone: bool = match m {
        Option::Some(_v) => false,
        Option::None => true,
    }
    if !mnone { return 8i64 }
    if std::fs::is_dir("{missing}") { return 9i64 }
    if std::fs::is_file("{missing}") { return 10i64 }
    return 0i64
}
"#;
    let src = format!("{HDR}{man_src}")
        .replace("{file}", &man(&file))
        .replace("{dir}", &man(&sub))
        .replace("{missing}", &man(&missing));
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "fs metadata 程序应 exit 0：{out}{err}");
}

/// 正例：`std::io::read_line() -> Option<String>` 从 stdin 逐行读（返回不含行尾 `\n` 的 String；
/// EOF 且未读到字节 → None）。测试用 piped stdin 写 "hello\nworld\n"，程序读两行比较后第三次读到 None。
#[test]
fn host_std_io_read_line() {
    let home = prepare("home_readline");
    let dir = prepare("readline");
    let man = r#"fn main() i64 {
    let a: Option<String> = std::io::read_line()
    let sa: String = match a {
        Option::Some(s) => s,
        Option::None => string_from(""),
    }
    if string_len(sa) == 0usize { return 1i64 }
    if !string_eq_str(sa, "hello") { return 2i64 }
    let b: Option<String> = std::io::read_line()
    let sb: String = match b {
        Option::Some(s) => s,
        Option::None => string_from(""),
    }
    if !string_eq_str(sb, "world") { return 3i64 }
    let c: Option<String> = std::io::read_line()
    let cnone: bool = match c {
        Option::Some(_s) => false,
        Option::None => true,
    }
    if !cnone { return 4i64 }
    return 0i64
}
"#;
    let src = format!("{HDR}{man}");
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let exe = dir.join(if cfg!(windows) { "prog.exe" } else { "prog" });
    let (c, out, err) = run_env(
        &home,
        &["-o", exe.to_str().expect("utf8"), p.to_str().expect("utf8")],
        &[],
    );
    assert_eq!(c, Some(0), "read_line 程序应编译成功：{out}{err}");
    let mut child = Command::new(&exe)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("启动编译产物");
    {
        let mut sin = child.stdin.take().expect("stdin");
        sin.write_all(b"hello\nworld\n").expect("写 stdin");
    }
    let run = child.wait_with_output().expect("等待编译产物");
    assert_eq!(
        run.status.code(),
        Some(0),
        "read_line 程序应 exit 0：stderr={}",
        String::from_utf8_lossy(&run.stderr)
    );
}

/// 正例：`std::fs::read_dir` 列出目录项（含子目录，排除 `.`/`..`），空目录返回
/// `Some(Vec)` 且 len=0，不存在目录返回 `None`；返回的是拥有所有权的 `Vec<String>`。
#[test]
fn host_std_fs_read_dir_lists_entries_and_handles_empty_and_missing() {
    let home = prepare("home_readdir");
    let dir = prepare("readdir");
    let empty = prepare("readdir_empty");
    std::fs::create_dir_all(&empty).expect("建空目录");
    std::fs::write(dir.join("a.txt"), "a").expect("写 a.txt");
    std::fs::write(dir.join("b.txt"), "b").expect("写 b.txt");
    std::fs::create_dir_all(dir.join("sub")).expect("建子目录 sub");
    let man_dir = dir.display().to_string().replace('\\', "/");
    let man_empty = empty.display().to_string().replace('\\', "/");
    let man_missing = dir.join("missing").display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}fn check_names(v: Vec<String>) i64 {{
    if vec_len(v) != 4usize {{ return 1i64 }}
    let mut seen_a: bool = false
    let mut seen_b: bool = false
    let mut seen_sub: bool = false
    let mut seen_main: bool = false
    for s in v {{
        if string_eq_str(s, "a.txt") {{ seen_a = true }}
        if string_eq_str(s, "b.txt") {{ seen_b = true }}
        if string_eq_str(s, "sub") {{ seen_sub = true }}
        if string_eq_str(s, "main.man") {{ seen_main = true }}
    }}
    if !seen_a || !seen_b || !seen_sub || !seen_main {{ return 2i64 }}
    return 0i64
}}
fn main() i64 {{
    let o: Option<Vec<String>> = std::fs::read_dir("{man_dir}")
    let r: i64 = match o {{
        Option::Some(v) => check_names(v),
        Option::None => 9i64,
    }}
    if r != 0i64 {{ return 10i64 + r }}
    let e: Option<Vec<String>> = std::fs::read_dir("{man_empty}")
    let en: usize = match e {{
        Option::Some(v) => vec_len(v),
        Option::None => 999usize,
    }}
    if en != 0usize {{ return 20i64 }}
    let m: Option<Vec<String>> = std::fs::read_dir("{man_missing}")
    let miss: bool = match m {{
        Option::Some(_v) => false,
        Option::None => true,
    }}
    if !miss {{ return 30i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--check", &sp], &[]);
    assert_eq!(c, Some(0), "read_dir 应通过 --check：{out}{err}");
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "read_dir 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08：`std::fs::is_symlink(path: &Path) -> bool`。
/// 普通文件/目录/缺失路径均为 false；Unix 上真实符号链接为 true；
/// Windows 上 junction（reparse tag = MOUNT_POINT）必须为 false（只认 SYMLINK tag）。
#[test]
fn host_std_fs_is_symlink_basic() {
    let home = prepare("home_fssymlink");
    let dir = prepare("fssymlink");
    let file = dir.join("plain.txt");
    let sub = dir.join("subdir");
    let missing = dir.join("missing.txt");
    std::fs::write(&file, "abc").expect("写普通文件");
    std::fs::create_dir_all(&sub).expect("建目录");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let mut extra = String::new();
    #[cfg(unix)]
    {
        let link = dir.join("link.txt");
        std::os::unix::fs::symlink(&file, &link).expect("Unix 建符号链接");
        extra = format!(
            "    if !std::fs::is_symlink(\"{}\") {{ return 5i64 }}\n",
            man(&link)
        );
    }
    #[cfg(windows)]
    {
        let junc = dir.join("junc");
        let status = Command::new("cmd")
            .args([
                "/C",
                "mklink",
                "/J",
                &junc.to_string_lossy(),
                &sub.to_string_lossy(),
            ])
            .status()
            .expect("执行 mklink /J");
        assert!(status.success(), "创建 junction 失败（应无需管理员权限）");
        extra = format!(
            "    if std::fs::is_symlink(\"{}\") {{ return 6i64 }}\n",
            man(&junc)
        );
    }
    let man_src = format!(
        r#"fn main() i64 {{
    if std::fs::is_symlink("{}") {{ return 1i64 }}
    if std::fs::is_symlink("{}") {{ return 2i64 }}
    if std::fs::is_symlink("{}") {{ return 3i64 }}
{}    return 0i64
}}
"#,
        man(&file),
        man(&sub),
        man(&missing),
        extra
    );
    let src = format!("{HDR}{man_src}");
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "is_symlink 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08：`std::fs::metadata(path: &Path) -> Option<Metadata>`；
/// Metadata 字段 `len/is_dir/is_symlink` 可用；缺失路径 → None。
#[test]
fn host_std_fs_metadata_option_and_fields() {
    let home = prepare("home_fsmeta2");
    let dir = prepare("fsmeta2");
    let file = dir.join("plain.txt");
    let sub = dir.join("subdir");
    let missing = dir.join("missing.txt");
    std::fs::write(&file, "abcdef").expect("写普通文件");
    std::fs::create_dir_all(&sub).expect("建目录");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let man_src = format!(
        r#"fn main() i64 {{
    let f = std::fs::metadata("{}")
    match f {{
        Option::Some(m) => {{
            if m.len != 6i64 {{ return 1i64 }}
            if m.is_dir {{ return 2i64 }}
            if m.is_symlink {{ return 3i64 }}
        }}
        Option::None => {{ return 4i64 }}
    }}
    let d = std::fs::metadata("{}")
    match d {{
        Option::Some(m) => {{
            if !m.is_dir {{ return 5i64 }}
            if m.is_symlink {{ return 6i64 }}
        }}
        Option::None => {{ return 7i64 }}
    }}
    let x = std::fs::metadata("{}")
    match x {{
        Option::Some(_m) => {{ return 8i64 }}
        Option::None => {{}}
    }}
    return 0i64
}}
"#,
        man(&file),
        man(&sub),
        man(&missing)
    );
    let src = format!("{HDR}{man_src}");
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "metadata 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08 v1 扩展：`std::fs::copy(from: &str, to: &str) -> bool`；
/// 复制覆盖目标、内容一致；源缺失 → false，不创建目标。
#[test]
fn host_std_fs_copy_roundtrip() {
    let home = prepare("home_fscopy");
    let dir = prepare("fscopy");
    let src_file = dir.join("src.txt");
    let dst_file = dir.join("dst.txt");
    let missing = dir.join("missing.txt");
    std::fs::write(&src_file, "abcdef").expect("写源文件");
    std::fs::write(&dst_file, "old").expect("写目标旧内容");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let man_src = format!(
        r#"fn main() i64 {{
    if !std::fs::copy("{}", "{}") {{ return 1i64 }}
    let o: Option<String> = std::fs::read_to_string("{}")
    match o {{
        Option::Some(s) => {{ if !string_eq_str(s, "abcdef") {{ return 2i64 }} }}
        Option::None => {{ return 3i64 }}
    }}
    if std::fs::copy("{}", "{}") {{ return 4i64 }}
    return 0i64
}}
"#,
        man(&src_file),
        man(&dst_file),
        man(&dst_file),
        man(&missing),
        man(&dst_file)
    );
    let src = format!("{HDR}{man_src}");
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "copy 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08：`std::fs::OpenMode`（Read/Write/Append/ReadWrite）与双参数
/// `std::fs::open(path, mode)`：Write 创建/截断、Append 追加、Read 只读、ReadWrite 不截断且
/// 缺失时创建；`use std::fs::OpenMode` / `use std::fs::open` 均可用。
#[test]
fn host_std_fs_open_modes() {
    let home = prepare("home_openmode");
    let dir = prepare("openmode");
    let path = dir.join("mode.txt");
    let new_file = dir.join("newmode.txt");
    let missing = dir.join("missingmode.txt");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::fs::OpenMode
use std::fs::open
fn main() i64 {{
    if !std::fs::write_string("{}", "abc") {{ return 1i64 }}
    let w = open("{}", OpenMode::Write)
    let mut f: File = match w {{ Option::Some(x) => x, Option::None => {{ return 2i64 }} }}
    let d: [u8; 3] = [88u8, 89u8, 90u8]
    let wn = std::fs::write_some(&mut f, &d)
    match wn {{ Option::Some(n) => {{ if n != 3i64 {{ return 3i64 }} }}, Option::None => {{ return 4i64 }} }}
    if !std::fs::close_file(&mut f) {{ return 5i64 }}
    let o = std::fs::read_to_string("{}")
    match o {{ Option::Some(s) => {{ if !string_eq_str(s, "XYZ") {{ return 6i64 }} }}, Option::None => {{ return 7i64 }} }}
    let a = open("{}", OpenMode::Append)
    let mut g: File = match a {{ Option::Some(x) => x, Option::None => {{ return 8i64 }} }}
    let d2: [u8; 3] = [49u8, 50u8, 51u8]
    let _ = std::fs::write_some(&mut g, &d2)
    if !std::fs::close_file(&mut g) {{ return 9i64 }}
    let o2 = std::fs::read_to_string("{}")
    match o2 {{ Option::Some(s) => {{ if !string_eq_str(s, "XYZ123") {{ return 10i64 }} }}, Option::None => {{ return 11i64 }} }}
    let r = open("{}", OpenMode::Read)
    let mut h: File = match r {{ Option::Some(x) => x, Option::None => {{ return 12i64 }} }}
    let mut buf: [u8; 2] = [0u8, 0u8]
    let rn = std::fs::read_some(&mut h, &mut buf)
    match rn {{ Option::Some(n) => {{ if n != 2i64 {{ return 13i64 }} }}, Option::None => {{ return 14i64 }} }}
    if buf[0] != 88u8 {{ return 15i64 }}
    if buf[1] != 89u8 {{ return 16i64 }}
    if !std::fs::close_file(&mut h) {{ return 17i64 }}
    let rw = open("{}", OpenMode::ReadWrite)
    let mut k: File = match rw {{ Option::Some(x) => x, Option::None => {{ return 18i64 }} }}
    let d3: [u8; 1] = [81u8]
    let wn2 = std::fs::write_some(&mut k, &d3)
    match wn2 {{ Option::Some(n) => {{ if n != 1i64 {{ return 19i64 }} }}, Option::None => {{ return 20i64 }} }}
    if !std::fs::close_file(&mut k) {{ return 21i64 }}
    let o3 = std::fs::read_to_string("{}")
    match o3 {{ Option::Some(s) => {{ if !string_eq_str(s, "QYZ123") {{ return 22i64 }} }}, Option::None => {{ return 23i64 }} }}
    let m = open("{}", OpenMode::Read)
    match m {{ Option::Some(_x) => {{ return 24i64 }}, Option::None => {{}} }}
    let n = open("{}", OpenMode::ReadWrite)
    let mut q: File = match n {{ Option::Some(x) => x, Option::None => {{ return 25i64 }} }}
    let d4: [u8; 2] = [78u8, 79u8]
    let _ = std::fs::write_some(&mut q, &d4)
    if !std::fs::close_file(&mut q) {{ return 26i64 }}
    let o4 = std::fs::read_to_string("{}")
    match o4 {{ Option::Some(s) => {{ if !string_eq_str(s, "NO") {{ return 27i64 }} }}, Option::None => {{ return 28i64 }} }}
    return 0i64
}}
"#,
        man(&path),
        man(&path),
        man(&path),
        man(&path),
        man(&path),
        man(&path),
        man(&path),
        man(&path),
        man(&missing),
        man(&new_file),
        man(&new_file)
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--check", &sp], &[]);
    assert_eq!(c, Some(0), "OpenMode 程序应通过 --check：{out}{err}");
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "OpenMode 程序应 exit 0：{out}{err}");
    assert_eq!(
        std::fs::read_to_string(&path).expect("读回 mode 文件"),
        "QYZ123"
    );
    assert_eq!(
        std::fs::read_to_string(&new_file).expect("读回新建文件"),
        "NO"
    );
}

/// 2027-01-02 GL-08/GL-11c：`std::fs::open_result(path, mode) -> Result<File, Error>`。
/// Ok 返回可用 File（复用 OpenMode 语义），Err 保留 errno 并经 ErrorKind 分类；缺失文件为 NotFound。
#[test]
fn host_std_fs_open_result_ok_and_err() {
    let home = prepare("home_openresult");
    let dir = prepare("openresult");
    let path = dir.join("result.txt");
    let missing = dir.join("missing_result.txt");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::fs::OpenMode
use std::io::ErrorKind
fn test_write(path: &str) i64 {{
    let r = std::fs::open_result(path, OpenMode::Write)
    let mut rc: i64 = 0i64
    match r {{
        Result::Ok(f0) => {{
            let mut f: File = f0
            let d: [u8; 2] = [90u8, 89u8]
            let wn = std::fs::write_some(&mut f, &d)
            let n: i64 = match wn {{ Option::Some(v) => v, Option::None => -1i64 }}
            if n != 2i64 {{ rc = 1i64 }}
            if !std::fs::close_file(&mut f) {{ rc = 2i64 }}
        }}
        Result::Err(_e) => {{ rc = 3i64 }}
    }}
    return rc
}}
fn test_missing(path: &str) i64 {{
    let r = std::fs::open_result(path, OpenMode::Read)
    let mut rc: i64 = 0i64
    match r {{
        Result::Ok(_f) => {{ rc = 4i64 }}
        Result::Err(e) => {{
            if e.code == 0u32 {{ rc = 5i64 }}
            rc = match e.kind {{
                ErrorKind::NotFound => 0i64,
                _ => 6i64,
            }}
        }}
    }}
    return rc
}}
fn main() i64 {{
    let _ = std::fs::write_string("{}", "abc")
    let a = test_write("{}")
    if a != 0i64 {{ return a }}
    let o = std::fs::read_to_string("{}")
    let ok: bool = match o {{ Option::Some(s) => string_eq_str(s, "ZY"), Option::None => false }}
    if !ok {{ return 7i64 }}
    let b = test_missing("{}")
    if b != 0i64 {{ return 8i64 }}
    return 0i64
}}
"#,
        man(&path),
        man(&path),
        man(&path),
        man(&missing)
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "open_result 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08/GL-11c：`std::fs::read_result(path) -> Result<Vec<u8>, Error>`。
/// Ok 返回原始字节（含 NUL/0xFF）；缺失文件 Err 保留 errno 并分类 NotFound。
#[test]
fn host_std_fs_read_result_ok_and_err() {
    let home = prepare("home_readresult");
    let dir = prepare("readresult");
    let path = dir.join("raw.bin");
    let missing = dir.join("missing_read_result.bin");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::io::ErrorKind
fn is_raw(v: Vec<u8>) bool {{
    if vec_len(v) != 5usize {{ return false }}
    if v[0] != 0u8 {{ return false }}
    if v[1] != 1u8 {{ return false }}
    if v[2] != 255u8 {{ return false }}
    if v[3] != 65u8 {{ return false }}
    if v[4] != 10u8 {{ return false }}
    return true
}}
fn main() i64 {{
    let data: [u8; 5] = [0u8, 1u8, 255u8, 65u8, 10u8]
    if !std::fs::write("{}", &data) {{ return 1i64 }}
    let r = std::fs::read_result("{}")
    let mut rc: i64 = 0i64
    match r {{
        Result::Ok(v) => {{ if !is_raw(v) {{ rc = 2i64 }} }}
        Result::Err(_e) => {{ rc = 3i64 }}
    }}
    if rc != 0i64 {{ return rc }}
    let r2 = std::fs::read_result("{}")
    match r2 {{
        Result::Ok(_v) => {{ rc = 4i64 }}
        Result::Err(e) => {{
            if e.code == 0u32 {{ rc = 5i64 }}
            rc = match e.kind {{
                ErrorKind::NotFound => 0i64,
                _ => 6i64,
            }}
        }}
    }}
    return rc
}}
"#,
        man(&path),
        man(&path),
        man(&missing)
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "read_result 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08/GL-11c：`std::fs::write_result(path, data) -> Result<(), Error>`。
/// Ok 写入全部字节；缺失目录 Err 保留 errno 并分类 NotFound。
#[test]
fn host_std_fs_write_result_ok_and_err() {
    let home = prepare("home_writeresult");
    let dir = prepare("writeresult");
    let path = dir.join("write.bin");
    let bad = dir.join("no_such_dir").join("write.bin");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::io::ErrorKind
fn main() i64 {{
    let data: [u8; 3] = [1u8, 2u8, 3u8]
    let r = std::fs::write_result("{}", &data)
    let mut rc: i64 = 0i64
    match r {{
        Result::Ok(_) => {{}}
        Result::Err(_e) => {{ rc = 1i64 }}
    }}
    if rc != 0i64 {{ return rc }}
    let rr = std::fs::read_result("{}")
    let ok: bool = match rr {{ Result::Ok(v) => vec_len(v) == 3usize, Result::Err(_e) => false }}
    if !ok {{ return 2i64 }}
    let r2 = std::fs::write_result("{}", &data)
    match r2 {{
        Result::Ok(_) => {{ rc = 3i64 }}
        Result::Err(e) => {{
            if e.code == 0u32 {{ rc = 4i64 }}
            rc = match e.kind {{
                ErrorKind::NotFound => 0i64,
                _ => 5i64,
            }}
        }}
    }}
    return rc
}}
"#,
        man(&path),
        man(&path),
        man(&bad)
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "write_result 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08/GL-11c：`std::fs::metadata_result(path) -> Result<Metadata, Error>`。
/// Ok 返回 Metadata 字段；目录 is_dir 真；缺失路径 Err 保留 errno 并分类 NotFound。
#[test]
fn host_std_fs_metadata_result_ok_and_err() {
    let home = prepare("home_metadataresult");
    let dir = prepare("metadataresult");
    let file = dir.join("meta.txt");
    let sub = dir.join("subdir");
    let missing = dir.join("missing_meta.txt");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::io::ErrorKind
fn main() i64 {{
    let _ = std::fs::write_string("{}", "abcdef")
    let _ = std::fs::create_dir("{}")
    let r = std::fs::metadata_result("{}")
    let mut rc: i64 = 0i64
    match r {{
        Result::Ok(m) => {{
            if m.len != 6i64 {{ rc = 1i64 }}
            if m.is_dir {{ rc = 2i64 }}
            if m.is_symlink {{ rc = 3i64 }}
        }}
        Result::Err(_e) => {{ rc = 4i64 }}
    }}
    if rc != 0i64 {{ return rc }}
    let d = std::fs::metadata_result("{}")
    match d {{
        Result::Ok(m) => {{ if !m.is_dir {{ rc = 5i64 }} }}
        Result::Err(_e) => {{ rc = 6i64 }}
    }}
    if rc != 0i64 {{ return rc }}
    let x = std::fs::metadata_result("{}")
    match x {{
        Result::Ok(_m) => {{ rc = 7i64 }}
        Result::Err(e) => {{
            if e.code == 0u32 {{ rc = 8i64 }}
            rc = match e.kind {{
                ErrorKind::NotFound => 0i64,
                _ => 9i64,
            }}
        }}
    }}
    return rc
}}
"#,
        man(&file),
        man(&sub),
        man(&file),
        man(&sub),
        man(&missing)
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "metadata_result 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08/GL-11c：`std::fs::remove_result(path)` 与 `std::fs::rename_result(from, to)`
/// 返回 `Result<(), Error>`；成功执行，缺失路径 Err 保留 errno 并分类 NotFound。
#[test]
fn host_std_fs_remove_rename_result_ok_and_err() {
    let home = prepare("home_removerename");
    let dir = prepare("removerename");
    let src = dir.join("rsrc.txt");
    let dst = dir.join("rdst.txt");
    let missing = dir.join("rmissing.txt");
    let dst2 = dir.join("rdst2.txt");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let code = format!(
        r#"{HDR}use std::io::ErrorKind
fn main() i64 {{
    let _ = std::fs::write_string("{}", "abc")
    let r = std::fs::rename_result("{}", "{}")
    let mut rc: i64 = 0i64
    match r {{
        Result::Ok(_) => {{}}
        Result::Err(_e) => {{ rc = 1i64 }}
    }}
    if rc != 0i64 {{ return rc }}
    if std::fs::exists("{}") {{ return 2i64 }}
    if !std::fs::exists("{}") {{ return 3i64 }}
    let r2 = std::fs::remove_result("{}")
    match r2 {{
        Result::Ok(_) => {{}}
        Result::Err(_e) => {{ rc = 4i64 }}
    }}
    if rc != 0i64 {{ return rc }}
    if std::fs::exists("{}") {{ return 5i64 }}
    let r3 = std::fs::remove_result("{}")
    match r3 {{
        Result::Ok(_) => {{ rc = 6i64 }}
        Result::Err(e) => {{
            if e.code == 0u32 {{ rc = 7i64 }}
            rc = match e.kind {{ ErrorKind::NotFound => 0i64, _ => 8i64 }}
        }}
    }}
    if rc != 0i64 {{ return rc }}
    let r4 = std::fs::rename_result("{}", "{}")
    match r4 {{
        Result::Ok(_) => {{ rc = 9i64 }}
        Result::Err(e) => {{
            if e.code == 0u32 {{ rc = 10i64 }}
            rc = match e.kind {{ ErrorKind::NotFound => 0i64, _ => 11i64 }}
        }}
    }}
    return rc
}}
"#,
        man(&src),
        man(&src),
        man(&dst),
        man(&src),
        man(&dst),
        man(&dst),
        man(&dst),
        man(&missing),
        man(&missing),
        man(&dst2)
    );
    let p = dir.join("main.man");
    std::fs::write(&p, code).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "remove/rename Result 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08/GL-11c：`copy_result`/`create_dir_result`/`remove_dir_result`
/// 均返回 `Result<(), Error>`；成功执行，缺失路径 Err 保留 errno 并分类 NotFound。
#[test]
fn host_std_fs_copy_and_dir_result_ok_and_err() {
    let home = prepare("home_copydirsresult");
    let dir = prepare("copydirsresult");
    let src = dir.join("csrc.txt");
    let dst = dir.join("cdst.txt");
    let missing = dir.join("cmiss.txt");
    let dst2 = dir.join("cdst2.txt");
    let new_dir = dir.join("cdir_new");
    let missing_dir = dir.join("cdir_missing");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let code = format!(
        r#"{HDR}use std::io::ErrorKind
fn main() i64 {{
    let _ = std::fs::write_string("{}", "abc")
    let r = std::fs::copy_result("{}", "{}")
    let mut rc: i64 = 0i64
    match r {{ Result::Ok(_) => {{}}, Result::Err(_e) => {{ rc = 1i64 }} }}
    if rc != 0i64 {{ return rc }}
    let o = std::fs::read_to_string("{}")
    let ok: bool = match o {{ Option::Some(s) => string_eq_str(s, "abc"), Option::None => false }}
    if !ok {{ return 2i64 }}
    let r2 = std::fs::copy_result("{}", "{}")
    match r2 {{
        Result::Ok(_) => {{ rc = 3i64 }}
        Result::Err(e) => {{
            if e.code == 0u32 {{ rc = 4i64 }}
            rc = match e.kind {{ ErrorKind::NotFound => 0i64, _ => 5i64 }}
        }}
    }}
    if rc != 0i64 {{ return rc }}
    let d1 = std::fs::create_dir_result("{}")
    match d1 {{ Result::Ok(_) => {{}}, Result::Err(_e) => {{ rc = 6i64 }} }}
    if rc != 0i64 {{ return rc }}
    if !std::fs::is_dir("{}") {{ return 7i64 }}
    let d2 = std::fs::remove_dir_result("{}")
    match d2 {{ Result::Ok(_) => {{}}, Result::Err(_e) => {{ rc = 8i64 }} }}
    if rc != 0i64 {{ return rc }}
    if std::fs::is_dir("{}") {{ return 9i64 }}
    let d3 = std::fs::remove_dir_result("{}")
    match d3 {{
        Result::Ok(_) => {{ rc = 10i64 }}
        Result::Err(e) => {{
            if e.code == 0u32 {{ rc = 11i64 }}
            rc = match e.kind {{ ErrorKind::NotFound => 0i64, _ => 12i64 }}
        }}
    }}
    return rc
}}
"#,
        man(&src),
        man(&src),
        man(&dst),
        man(&dst),
        man(&missing),
        man(&dst2),
        man(&new_dir),
        man(&new_dir),
        man(&new_dir),
        man(&new_dir),
        man(&missing_dir)
    );
    let p = dir.join("main.man");
    std::fs::write(&p, code).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "copy/dir Result 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08/GL-11c：`read_dir_result(path) -> Result<Vec<String>, Error>` 与
/// `append_string_result(path, text) -> Result<(), Error>`；成功按语义返回，缺失路径 Err NotFound。
#[test]
fn host_std_fs_read_dir_and_append_result_ok_and_err() {
    let home = prepare("home_readdirappend");
    let dir = prepare("readdirappend");
    let list_dir = dir.join("rdir");
    let child = list_dir.join("one.txt");
    let missing_dir = dir.join("rdir_missing");
    let app = dir.join("app.txt");
    let bad = dir.join("no_such_dir").join("app.txt");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let code = format!(
        r#"{HDR}use std::io::ErrorKind
fn main() i64 {{
    let _ = std::fs::create_dir("{}")
    let _ = std::fs::write_string("{}", "x")
    let r = std::fs::read_dir_result("{}")
    let mut rc: i64 = 0i64
    match r {{
        Result::Ok(v) => {{ if vec_len(v) != 1usize {{ rc = 1i64 }} }}
        Result::Err(_e) => {{ rc = 2i64 }}
    }}
    if rc != 0i64 {{ return rc }}
    let r2 = std::fs::read_dir_result("{}")
    match r2 {{
        Result::Ok(_v) => {{ rc = 3i64 }}
        Result::Err(e) => {{
            if e.code == 0u32 {{ rc = 4i64 }}
            rc = match e.kind {{ ErrorKind::NotFound => 0i64, _ => 5i64 }}
        }}
    }}
    if rc != 0i64 {{ return rc }}
    let _ = std::fs::write_string("{}", "a")
    let a1 = std::fs::append_string_result("{}", "bc")
    match a1 {{ Result::Ok(_) => {{}}, Result::Err(_e) => {{ rc = 6i64 }} }}
    if rc != 0i64 {{ return rc }}
    let o = std::fs::read_to_string("{}")
    let ok: bool = match o {{ Option::Some(s) => string_eq_str(s, "abc"), Option::None => false }}
    if !ok {{ return 7i64 }}
    let a2 = std::fs::append_string_result("{}", "x")
    match a2 {{
        Result::Ok(_) => {{ rc = 8i64 }}
        Result::Err(e) => {{
            if e.code == 0u32 {{ rc = 9i64 }}
            rc = match e.kind {{ ErrorKind::NotFound => 0i64, _ => 10i64 }}
        }}
    }}
    return rc
}}
"#,
        man(&list_dir),
        man(&child),
        man(&list_dir),
        man(&missing_dir),
        man(&app),
        man(&app),
        man(&app),
        man(&bad)
    );
    let p = dir.join("main.man");
    std::fs::write(&p, code).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "read_dir/append Result 程序应 exit 0：{out}{err}"
    );
}

/// 2027-01-02 GL-08/GL-11c：`write_string_result(path, text) -> Result<(), Error>` 与
/// `read_to_string_result(path) -> Result<String, Error>`；成功文本往返，缺失路径 Err NotFound。
#[test]
fn host_std_fs_string_result_ok_and_err() {
    let home = prepare("home_stringresult");
    let dir = prepare("stringresult");
    let path = dir.join("strres.txt");
    let missing = dir.join("strres_missing.txt");
    let bad = dir.join("no_such_dir").join("strres.txt");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let code = format!(
        r#"{HDR}use std::io::ErrorKind
fn main() i64 {{
    let w = std::fs::write_string_result("{}", "hello")
    let mut rc: i64 = 0i64
    match w {{ Result::Ok(_) => {{}}, Result::Err(_e) => {{ rc = 1i64 }} }}
    if rc != 0i64 {{ return rc }}
    let r = std::fs::read_to_string_result("{}")
    match r {{
        Result::Ok(s) => {{ if !string_eq_str(s, "hello") {{ rc = 2i64 }} }}
        Result::Err(_e) => {{ rc = 3i64 }}
    }}
    if rc != 0i64 {{ return rc }}
    let w2 = std::fs::write_string_result("{}", "x")
    match w2 {{
        Result::Ok(_) => {{ rc = 4i64 }}
        Result::Err(e) => {{
            if e.code == 0u32 {{ rc = 5i64 }}
            rc = match e.kind {{ ErrorKind::NotFound => 0i64, _ => 6i64 }}
        }}
    }}
    if rc != 0i64 {{ return rc }}
    let r2 = std::fs::read_to_string_result("{}")
    match r2 {{
        Result::Ok(_s) => {{ rc = 7i64 }}
        Result::Err(e) => {{
            if e.code == 0u32 {{ rc = 8i64 }}
            rc = match e.kind {{ ErrorKind::NotFound => 0i64, _ => 9i64 }}
        }}
    }}
    return rc
}}
"#,
        man(&path),
        man(&path),
        man(&bad),
        man(&missing)
    );
    let p = dir.join("main.man");
    std::fs::write(&p, code).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "string Result 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08/GL-11c：`file_size_result(path) -> Result<i64, Error>` 与
/// `io::error_from_last() -> Error`；成功返回大小，缺失路径 Err，当前 errno 可直接分类。
#[test]
fn host_std_fs_file_size_result_and_error_from_last() {
    let home = prepare("home_fsizelast");
    let dir = prepare("fsizelast");
    let path = dir.join("fsize.txt");
    let missing = dir.join("fsize_missing.txt");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let code = format!(
        r#"{HDR}use std::io::ErrorKind
fn main() i64 {{
    let _ = std::fs::write_string("{}", "abcdef")
    let r = std::fs::file_size_result("{}")
    let mut rc: i64 = 0i64
    match r {{
        Result::Ok(n) => {{ if n != 6i64 {{ rc = 1i64 }} }}
        Result::Err(_e) => {{ rc = 2i64 }}
    }}
    if rc != 0i64 {{ return rc }}
    let r2 = std::fs::file_size_result("{}")
    match r2 {{
        Result::Ok(_n) => {{ rc = 3i64 }}
        Result::Err(e) => {{
            if e.code == 0u32 {{ rc = 4i64 }}
            rc = match e.kind {{ ErrorKind::NotFound => 0i64, _ => 5i64 }}
        }}
    }}
    if rc != 0i64 {{ return rc }}
    let _r = std::fs::file_size_result("{}")
    let e2 = std::io::error_from_last()
    match e2.kind {{
        ErrorKind::NotFound => {{ if e2.code == 0u32 {{ return 6i64 }} }}
        _ => {{ return 7i64 }}
    }}
    return 0i64
}}
"#,
        man(&path),
        man(&path),
        man(&missing),
        man(&missing)
    );
    let p = dir.join("main.man");
    std::fs::write(&p, code).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "file_size/error_from_last 程序应 exit 0：{out}{err}"
    );
}

/// 2027-01-02 GL-08/GL-11c：补齐 host std 的剩余 Result 错误面——
/// env set/remove/current_dir/set_current_dir，fs read_some/write_some/flush_file/close_file，
/// io read_some 别名/write_all/flush/flush_file 别名/print/eprint；成功路径返回 Ok，
/// 失败路径保留 errno 并转为 io::Error（NotFound 可分类），不把失败伪装为成功。
#[test]
fn host_std_remaining_result_surface() {
    let home = prepare("home_resultsurface");
    let dir = prepare("resultsurface");
    let path = dir.join("surface.bin");
    let missing_dir = dir.join("missing_dir");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = r#"{HDR}use std::fs::OpenMode
use std::io::ErrorKind
fn main() i64 {
    let sv = std::env::set_var_result("MAN_STD_RESULT_SURFACE", "rv-1")
    match sv {
        Result::Ok(_) => {}
        Result::Err(_) => { return 1i64 }
    }
    let vo = std::env::var("MAN_STD_RESULT_SURFACE")
    let okv: bool = match vo {
        Option::Some(s) => string_eq_str(s, "rv-1"),
        Option::None => false,
    }
    if !okv { return 2i64 }
    let rv = std::env::remove_var_result("MAN_STD_RESULT_SURFACE")
    match rv {
        Result::Ok(_) => {}
        Result::Err(_) => { return 3i64 }
    }
    let vo2 = std::env::var("MAN_STD_RESULT_SURFACE")
    let gone: bool = match vo2 {
        Option::Some(_s) => false,
        Option::None => true,
    }
    if !gone { return 4i64 }
    let bad_env = std::env::set_var_result("", "x")
    let bad_ok: bool = match bad_env {
        Result::Ok(_) => false,
        Result::Err(_e) => true,
    }
    if !bad_ok { return 5i64 }
    let bad_rm = std::env::remove_var_result("")
    let bad_rm_ok: bool = match bad_rm {
        Result::Ok(_) => false,
        Result::Err(_e) => true,
    }
    if !bad_rm_ok { return 6i64 }
    let mut cwd: String = string_from("")
    let cd = std::env::current_dir_result()
    match cd {
        Result::Ok(s) => { cwd = s }
        Result::Err(_) => { return 7i64 }
    }
    if string_len(cwd) == 0usize { return 8i64 }
    let scd = std::env::set_current_dir_result(&cwd)
    match scd {
        Result::Ok(_) => {}
        Result::Err(_) => { return 9i64 }
    }
    let bad_cd = std::env::set_current_dir_result("__MISSING_DIR__")
    let not_found: bool = match bad_cd {
        Result::Ok(_) => false,
        Result::Err(e) => match e.kind {
            ErrorKind::NotFound => true,
            _ => false,
        },
    }
    if !not_found { return 10i64 }

    let w = std::fs::open_result("__PATH__", OpenMode::Write)
    let mut f: File = match w {
        Result::Ok(x) => x,
        Result::Err(_) => { return 11i64 },
    }
    let data: [u8; 3] = [65u8, 66u8, 67u8]
    let ws = std::fs::write_some_result(&mut f, &data)
    match ws {
        Result::Ok(n) => { if n != 3i64 { return 12i64 } }
        Result::Err(_) => { return 13i64 }
    }
    let fl = std::fs::flush_file_result(&mut f)
    match fl {
        Result::Ok(_) => {}
        Result::Err(_) => { return 14i64 }
    }
    let cl = std::fs::close_file_result(&mut f)
    match cl {
        Result::Ok(_) => {}
        Result::Err(_) => { return 15i64 }
    }

    let r = std::fs::open_result("__PATH__", OpenMode::Read)
    let mut g: File = match r {
        Result::Ok(x) => x,
        Result::Err(_) => { return 16i64 },
    }
    let mut buf: [u8; 2] = [0u8, 0u8]
    let rs = std::fs::read_some_result(&mut g, &mut buf)
    match rs {
        Result::Ok(n) => { if n != 2i64 { return 17i64 } }
        Result::Err(_) => { return 18i64 }
    }
    if buf[0] != 65u8 { return 19i64 }
    if buf[1] != 66u8 { return 20i64 }
    let mut buf2: [u8; 2] = [0u8, 0u8]
    let rs2 = std::io::read_some_result(&mut g, &mut buf2)
    match rs2 {
        Result::Ok(n) => { if n != 1i64 { return 21i64 } }
        Result::Err(_) => { return 22i64 }
    }
    if buf2[0] != 67u8 { return 23i64 }
    let eof = std::fs::read_some_result(&mut g, &mut buf2)
    match eof {
        Result::Ok(n) => { if n != 0i64 { return 24i64 } }
        Result::Err(_) => { return 25i64 }
    }
    let cl2 = std::fs::close_file_result(&mut g)
    match cl2 {
        Result::Ok(_) => {}
        Result::Err(_) => { return 26i64 }
    }

    let ro = std::fs::open_result("__PATH__", OpenMode::Read)
    let mut h: File = match ro {
        Result::Ok(x) => x,
        Result::Err(_) => { return 27i64 },
    }
    let one: [u8; 1] = [90u8]
    let badw = std::fs::write_some_result(&mut h, &one)
    let badw_ok: bool = match badw {
        Result::Ok(_) => false,
        Result::Err(_e) => true,
    }
    if !badw_ok { return 28i64 }
    let _ = std::fs::close_file_result(&mut h)

    let w2 = std::fs::open_result("__PATH__", OpenMode::Write)
    let mut k: File = match w2 {
        Result::Ok(x) => x,
        Result::Err(_) => { return 29i64 },
    }
    let d2: [u8; 4] = [87u8, 88u8, 89u8, 90u8]
    let wa = std::io::write_all_result(&mut k, &d2)
    match wa {
        Result::Ok(_) => {}
        Result::Err(_) => { return 30i64 }
    }
    let flf = std::io::flush_file_result(&mut k)
    match flf {
        Result::Ok(_) => {}
        Result::Err(_) => { return 31i64 }
    }
    let _ = std::fs::close_file_result(&mut k)
    let rr = std::fs::read_result("__PATH__")
    match rr {
        Result::Ok(v) => {
            if vec_len(v) != 4usize { return 32i64 }
            if v[0] != 87u8 { return 33i64 }
            if v[1] != 88u8 { return 34i64 }
            if v[2] != 89u8 { return 35i64 }
            if v[3] != 90u8 { return 36i64 }
        }
        Result::Err(_) => { return 37i64 }
    }

    let flr = std::io::flush_result()
    match flr {
        Result::Ok(_) => {}
        Result::Err(_) => { return 38i64 }
    }
    let pr = std::io::print_result("P")
    match pr {
        Result::Ok(_) => {}
        Result::Err(_) => { return 39i64 }
    }
    let er = std::io::eprint_result("E")
    match er {
        Result::Ok(_) => {}
        Result::Err(_) => { return 40i64 }
    }
    return 0i64
}
"#
    .replace("{HDR}", HDR)
    .replace("__PATH__", &man(&path))
    .replace("__MISSING_DIR__", &man(&missing_dir));
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "剩余 Result 面程序应 exit 0：{out}{err}");
    assert_eq!(out, "P", "print_result 应写 stdout");
    assert_eq!(err, "E", "eprint_result 应写 stderr");
}

/// 2027-01-02 GL-11c R8：Unicode 文本快照 `std::str::chars` / `char_indices` / `bytes`。
/// `chars` 返回 Vec<char>（按 Unicode 标量解码，含多字节与四字节字符），`char_indices`
/// 返回 Vec<(usize,char)>（字节偏移 + 字符），`bytes` 返回原始 UTF-8 字节快照；空串返回空 Vec。
#[test]
fn host_std_str_unicode_snapshots() {
    let home = prepare("home_unicode");
    let dir = prepare("unicode");
    let src = r#"{HDR}use std::str::chars
use std::str::char_indices
use std::str::bytes
fn main() i64 {
    let s = "aé中🙂"
    let cs = chars(s)
    if vec_len(cs) != 4usize { return 1i64 }
    if cs[0] != 'a' { return 2i64 }
    if cs[1] != 'é' { return 3i64 }
    if cs[2] != '中' { return 4i64 }
    if cs[3] != '🙂' { return 5i64 }
    let cis = char_indices(s)
    if vec_len(cis) != 4usize { return 6i64 }
    if cis[0].0 != 0usize { return 7i64 }
    if cis[1].0 != 1usize { return 8i64 }
    if cis[2].0 != 3usize { return 9i64 }
    if cis[3].0 != 6usize { return 10i64 }
    if cis[3].1 != '🙂' { return 11i64 }
    let bs = bytes(s)
    if vec_len(bs) != 10usize { return 12i64 }
    if bs[0] != 97u8 { return 13i64 }
    if bs[1] != 195u8 { return 14i64 }
    if bs[2] != 169u8 { return 15i64 }
    if bs[3] != 228u8 { return 16i64 }
    if bs[6] != 240u8 { return 17i64 }
    if bs[9] != 130u8 { return 18i64 }
    let ce = chars("")
    if vec_len(ce) != 0usize { return 19i64 }
    let cie = char_indices("")
    if vec_len(cie) != 0usize { return 20i64 }
    let be = bytes("")
    if vec_len(be) != 0usize { return 21i64 }
    let mut count = 0i64
    for _c in chars(s) {
        count = count + 1i64
    }
    if count != 4i64 { return 22i64 }
    return 0i64
}
"#
    .replace("{HDR}", HDR);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Unicode 快照程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R8：`std::alloc::{alloc,alloc_zeroed,dealloc}` 的 Result<_,AllocError> 面；
/// 成功返回可写指针（zeroed 全零），dealloc 归还；AllocError 可从 std::alloc 导入。
#[test]
fn host_std_alloc_result_api() {
    let home = prepare("home_alloc_result");
    let dir = prepare("alloc_result");
    let src = r#"{HDR}use std::alloc::AllocError
fn main() i64 {
    let r: Result<*mut u8, AllocError> = std::alloc::alloc(32usize, 8usize)
    let p: *mut u8 = match r {
        Result::Ok(x) => x,
        Result::Err(_e) => 0i64 as *mut u8,
    }
    if p as usize == 0usize { return 1i64 }
    unsafe { *p = 7u8 }
    let mut v: u8 = 0u8
    unsafe { v = *p }
    if v != 7u8 { return 2i64 }
    let rz: Result<*mut u8, AllocError> = std::alloc::alloc_zeroed(16usize, 8usize)
    let pz: *mut u8 = match rz {
        Result::Ok(x) => x,
        Result::Err(_e) => 0i64 as *mut u8,
    }
    if pz as usize == 0usize { return 3i64 }
    let mut z0: u8 = 1u8
    unsafe { z0 = *pz }
    if z0 != 0u8 { return 4i64 }
    unsafe { *pz = 9u8 }
    let mut z1: u8 = 0u8
    unsafe { z1 = *pz }
    if z1 != 9u8 { return 5i64 }
    std::alloc::dealloc(p, 32usize, 8usize)
    std::alloc::dealloc(pz, 16usize, 8usize)
    return 0i64
}
"#
    .replace("{HDR}", HDR);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "alloc Result 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-08/GL-11i：`File` RAII——持有 File 的函数返回时自动 fclose（无需显式 close），
/// 文件内容立即可读回；显式 close 后句柄置 0，二次 close 返回 false，关闭后的 read 返回 None，
/// 作用域结束的 drop 不再二次 fclose。
#[test]
fn host_std_file_raii_closes_on_scope_exit() {
    let home = prepare("home_fileraai");
    let dir = prepare("fileraai");
    let path = dir.join("raii.bin");
    let man = |p: &Path| p.display().to_string().replace('\\', "/");
    let src = r#"{HDR}use std::fs::OpenMode
fn write_and_scope(path: &str) i64 {
    let r = std::fs::open_result(path, OpenMode::Write)
    let mut f: File = match r {
        Result::Ok(x) => x,
        Result::Err(_) => { return 1i64 },
    }
    let d: [u8; 3] = [65u8, 66u8, 67u8]
    let ws = std::fs::write_some_result(&mut f, &d)
    match ws {
        Result::Ok(n) => { if n != 3i64 { return 2i64 } }
        Result::Err(_) => { return 3i64 }
    }
    return 0i64
}
fn main() i64 {
    let rc = write_and_scope("__PATH__")
    if rc != 0i64 { return rc }
    let r = std::fs::read_to_string("__PATH__")
    match r {
        Option::Some(s) => { if !string_eq_str(s, "ABC") { return 4i64 } }
        Option::None => { return 5i64 }
    }
    let r2 = std::fs::open_result("__PATH__", OpenMode::Read)
    let mut g: File = match r2 {
        Result::Ok(x) => x,
        Result::Err(_) => { return 6i64 },
    }
    if !std::fs::close_file(&mut g) { return 7i64 }
    if std::fs::close_file(&mut g) { return 8i64 }
    let mut buf: [u8; 1] = [0u8]
    let ro = std::fs::read_some(&mut g, &mut buf)
    let closed_none: bool = match ro {
        Option::Some(_n) => false,
        Option::None => true,
    }
    if !closed_none { return 9i64 }
    return 0i64
}
"#
    .replace("{HDR}", HDR)
    .replace("__PATH__", &man(&path));
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "File RAII 程序应 exit 0：{out}{err}");
    assert_eq!(
        std::fs::read_to_string(&path).expect("读回文件"),
        "ABC",
        "File 作用域退出应已自动关闭并落盘"
    );
}

/// 2027-01-02 GL-11c R8：`std::alloc::realloc(ptr, old_size, align, new_size)`——
/// 成功返回新块并保留 min(old,new) 字节；旧块失效；dealloc 释放新块。
#[test]
fn host_std_alloc_realloc_preserves_prefix() {
    let home = prepare("home_alloc_realloc");
    let dir = prepare("alloc_realloc");
    let src = r#"{HDR}fn main() i64 {
    let r = std::alloc::alloc(8usize, 8usize)
    let p: *mut u8 = match r {
        Result::Ok(x) => x,
        Result::Err(_) => { return 1i64 },
    }
    unsafe { *p = 42u8 }
    let r2 = std::alloc::realloc(p, 8usize, 8usize, 16usize)
    let q: *mut u8 = match r2 {
        Result::Ok(x) => x,
        Result::Err(_) => { std::alloc::dealloc(p, 8usize, 8usize) return 2i64 },
    }
    if q as usize == 0usize { return 3i64 }
    let mut v: u8 = 0u8
    unsafe { v = *q }
    if v != 42u8 { return 4i64 }
    unsafe { *q = 43u8 }
    let mut v2: u8 = 0u8
    unsafe { v2 = *q }
    if v2 != 43u8 { return 5i64 }
    std::alloc::dealloc(q, 16usize, 8usize)
    return 0i64
}
"#
    .replace("{HDR}", HDR);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "realloc 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R8：固定槽 `std::alloc::Pool`——从调用方内存建空闲链表，分配耗尽返回 None，
/// free 后可复用同一槽；重复释放/非槽地址返回 false 且不破坏链表；64 位 freestanding 可生成 IR。
#[test]
fn host_std_alloc_pool_reuses_slots_and_rejects_bad_free() {
    let home = prepare("home_alloc_pool");
    let dir = prepare("alloc_pool");
    let src = r#"{HDR}static mut B: [u64; 8] = [0u64; 8]
use std::alloc::Pool
fn main() i64 {
    let mut base: *mut u8 = 0i64 as *mut u8
    unsafe {
        let bp: *mut u64 = B as *mut u64
        base = bp as *mut u8
    }
    let o = std::alloc::pool_new(base, 48usize, 16usize)
    let mut pool: Pool = match o {
        Option::Some(x) => x,
        Option::None => { return 1i64 },
    }
    let a = std::alloc::pool_alloc(&mut pool)
    let p1: *mut u8 = match a {
        Option::Some(x) => x,
        Option::None => { return 2i64 },
    }
    let b = std::alloc::pool_alloc(&mut pool)
    let p2: *mut u8 = match b {
        Option::Some(x) => x,
        Option::None => { return 3i64 },
    }
    let c = std::alloc::pool_alloc(&mut pool)
    let p3: *mut u8 = match c {
        Option::Some(x) => x,
        Option::None => { return 4i64 },
    }
    let d = std::alloc::pool_alloc(&mut pool)
    let exhausted: bool = match d {
        Option::Some(_x) => false,
        Option::None => true,
    }
    if !exhausted { return 5i64 }
    if !std::alloc::pool_free(&mut pool, p2) { return 6i64 }
    if std::alloc::pool_free(&mut pool, p2) { return 7i64 }
    let badp = (p1 as usize + 1usize) as *mut u8
    if std::alloc::pool_free(&mut pool, badp) { return 8i64 }
    let e = std::alloc::pool_alloc(&mut pool)
    let p4: *mut u8 = match e {
        Option::Some(x) => x,
        Option::None => { return 9i64 },
    }
    if (p4 as usize) != (p2 as usize) { return 10i64 }
    let _ = std::alloc::pool_free(&mut pool, p1)
    let _ = std::alloc::pool_free(&mut pool, p3)
    let _ = std::alloc::pool_free(&mut pool, p4)
    let bad = std::alloc::pool_new(base, 48usize, 4usize)
    let bad_none: bool = match bad {
        Option::Some(_x) => false,
        Option::None => true,
    }
    if !bad_none { return 11i64 }
    return 0i64
}
"#
    .replace("{HDR}", HDR);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Pool 程序应 exit 0：{out}{err}");
    let (c, out, err) = run_env(&home, &["--emit-ir", "--freestanding", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "64 位 freestanding Pool 应能生成 IR：{out}{err}"
    );
    assert!(
        out.contains("__man_std_alloc_pool_alloc"),
        "freestanding IR 应含 Pool helper：{out}"
    );
}

/// 2027-01-02 GL-11c R9：host `std::thread::spawn(fn()) -> Option<Thread>` 与
/// `std::thread::join(Thread) -> bool`；工作线程写入静态值，join 返回后可观察到结果。
#[test]
fn host_std_thread_spawn_and_join() {
    let home = prepare("home_thread");
    let dir = prepare("thread");
    let src = r#"{HDR}use std::thread::Thread
static mut X: i64 = 0i64
fn worker() {
    unsafe { *X = 42i64 }
}
fn main() i64 {
    let f: fn() = worker
    let o = std::thread::spawn(f)
    let t: Thread = match o {
        Option::Some(x) => x,
        Option::None => { return 1i64 },
    }
    if !std::thread::join(t) { return 2i64 }
    unsafe {
        if *X != 42i64 { return 3i64 }
    }
    return 0i64
}
"#
    .replace("{HDR}", HDR);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "thread spawn/join 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R9：TLS v1——工作线程分配 key、写入 7 并读回；join 后主线程读同一 key
/// 应为 None（线程隔离）；主线程再写 0 可读回 Some(0)（值 0 不当作未设置），最后释放 key。
#[test]
fn host_std_thread_tls_isolated_per_thread() {
    let home = prepare("home_tls");
    let dir = prepare("tls");
    let src = r#"{HDR}use std::thread::Thread
static mut KEY: i64 = 0i64
static mut WORKER_OK: i64 = 0i64
fn worker() {
    unsafe {
        let ko = std::thread::tls_alloc()
        let k: i64 = match ko {
            Option::Some(x) => x,
            Option::None => { return },
        }
        *KEY = k
        if !std::thread::tls_set(k, 7i64) { return }
        let g = std::thread::tls_get(k)
        match g {
            Option::Some(v) => { if v == 7i64 { *WORKER_OK = 1i64 } }
            Option::None => {}
        }
    }
}
fn main() i64 {
    let f: fn() = worker
    let o = std::thread::spawn(f)
    let t: Thread = match o {
        Option::Some(x) => x,
        Option::None => { return 1i64 },
    }
    if !std::thread::join(t) { return 2i64 }
    unsafe {
        if *WORKER_OK != 1i64 { return 3i64 }
        let k: i64 = *KEY
        let g = std::thread::tls_get(k)
        let none_here: bool = match g {
            Option::Some(_v) => false,
            Option::None => true,
        }
        if !none_here { return 4i64 }
        if !std::thread::tls_set(k, 0i64) { return 5i64 }
        let g2 = std::thread::tls_get(k)
        match g2 {
            Option::Some(v) => { if v != 0i64 { return 6i64 } }
            Option::None => { return 7i64 }
        }
        if !std::thread::tls_free(k) { return 8i64 }
    }
    return 0i64
}
"#
    .replace("{HDR}", HDR);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "TLS 隔离程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R9：`std::sync` Mutex v1——两个并发线程各 5000 次
/// `mutex_lock` → 静态计数 +1 → `mutex_unlock`；join 后计数必须恰为 10000。
/// 另验证无效句柄 lock 返回 false、正常释放句柄。
#[test]
fn host_std_sync_mutex_serializes_two_threads() {
    let home = prepare("home_mutex");
    let dir = prepare("mutex");
    let src = r#"{HDR}use std::sync::Mutex
use std::thread::Thread
static mut M: i64 = 0i64
static mut COUNT: i64 = 0i64
fn worker() {
    let mut i: i64 = 0i64
    while i < 5000i64 {
        let mut h: i64 = 0i64
        unsafe { h = *M }
        if std::sync::mutex_lock(h) {
            unsafe { *COUNT = *COUNT + 1i64 }
            let _ = std::sync::mutex_unlock(h)
        }
        i = i + 1i64
    }
}
fn main() i64 {
    let mo = std::sync::mutex_new()
    let h: Mutex = match mo {
        Option::Some(x) => x,
        Option::None => { return 1i64 },
    }
    unsafe {
        *M = h
        *COUNT = 0i64
    }
    let f: fn() = worker
    let o1 = std::thread::spawn(f)
    let t1: Thread = match o1 {
        Option::Some(x) => x,
        Option::None => { return 2i64 },
    }
    let o2 = std::thread::spawn(f)
    let t2: Thread = match o2 {
        Option::Some(x) => x,
        Option::None => { return 3i64 },
    }
    if !std::thread::join(t1) { return 4i64 }
    if !std::thread::join(t2) { return 5i64 }
    unsafe {
        if *COUNT != 10000i64 { return 6i64 }
    }
    if !std::sync::mutex_free(h) { return 7i64 }
    if std::sync::mutex_lock(0i64) { return 8i64 }
    return 0i64
}
"#
    .replace("{HDR}", HDR);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Mutex 互斥程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R9：Mutex + Condvar 跨线程等待/唤醒——worker 持锁检查 READY，
/// 为 0 时 condvar_wait 释放锁并阻塞；main 持锁置 READY=1 后 signal，再解锁；
/// join 应成功返回（无死锁），随后释放 condvar/mutex。
#[test]
fn host_std_sync_condvar_wakes_waiter() {
    let home = prepare("home_condvar");
    let dir = prepare("condvar");
    let src = r#"{HDR}use std::sync::Mutex
use std::sync::Condvar
use std::thread::Thread
static mut M: i64 = 0i64
static mut CV: i64 = 0i64
static mut READY: i64 = 0i64
fn worker() {
    unsafe {
        let mut m: i64 = 0i64
        m = *M
        if !std::sync::mutex_lock(m) { return }
        let mut r: i64 = 0i64
        r = *READY
        while r == 0i64 {
            let _w = std::sync::condvar_wait(*CV, m)
            r = *READY
        }
        let _ = std::sync::mutex_unlock(m)
    }
}
fn main() i64 {
    let mo = std::sync::mutex_new()
    let m: Mutex = match mo {
        Option::Some(x) => x,
        Option::None => { return 1i64 },
    }
    let co = std::sync::condvar_new()
    let c: Condvar = match co {
        Option::Some(x) => x,
        Option::None => { return 2i64 },
    }
    unsafe {
        *M = m
        *CV = c
        *READY = 0i64
    }
    let f: fn() = worker
    let o = std::thread::spawn(f)
    let t: Thread = match o {
        Option::Some(x) => x,
        Option::None => { return 3i64 },
    }
    if !std::sync::mutex_lock(m) { return 4i64 }
    unsafe { *READY = 1i64 }
    if !std::sync::condvar_signal(c) { return 5i64 }
    if !std::sync::mutex_unlock(m) { return 6i64 }
    if !std::thread::join(t) { return 7i64 }
    if !std::sync::condvar_free(c) { return 8i64 }
    if !std::sync::mutex_free(m) { return 9i64 }
    return 0i64
}
"#
    .replace("{HDR}", HDR);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Condvar 等待/唤醒程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R9：`spawn_value(fn() -> i64)` / `join_value` 返回工作线程结果 123；
/// `detach` 分离无参线程后主线程轮询等待静态完成标志，再验证无效句柄 detach 返回 false。
#[test]
fn host_std_thread_value_and_detach() {
    let home = prepare("home_thread_value");
    let dir = prepare("thread_value");
    let src = r#"{HDR}use std::thread::Thread
static mut DONE: i64 = 0i64
fn worker_value() i64 {
    return 123i64
}
fn det_worker() {
    unsafe { *DONE = 1i64 }
}
fn main() i64 {
    let f: fn() -> i64 = worker_value
    let o = std::thread::spawn_value(f)
    let h: i64 = match o {
        Option::Some(x) => x,
        Option::None => { return 1i64 },
    }
    let j = std::thread::join_value(h)
    match j {
        Option::Some(v) => { if v != 123i64 { return 2i64 } }
        Option::None => { return 3i64 }
    }
    let g: fn() = det_worker
    let o2 = std::thread::spawn(g)
    let t: Thread = match o2 {
        Option::Some(x) => x,
        Option::None => { return 4i64 },
    }
    if !std::thread::detach(t) { return 5i64 }
    let mut i: i64 = 0i64
    let mut ok: bool = false
    while i < 1000i64 {
        unsafe {
            if *DONE != 0i64 { ok = true }
        }
        if ok { break }
        let _ = std::time::sleep_ms(1i64)
        i = i + 1i64
    }
    if !ok { return 6i64 }
    if std::thread::detach(0i64) { return 7i64 }
    return 0i64
}
"#
    .replace("{HDR}", HDR);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Thread value/detach 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R10：host `std::event` 事件循环 v1——post/try_poll、跨线程 post 后
/// 阻塞 poll 唤醒、close 后 poll 返回 None 且 post 拒绝、free 释放句柄；无效句柄返回 false。
#[test]
fn host_std_event_loop_post_poll_close() {
    let home = prepare("home_event");
    let dir = prepare("event");
    let src = r#"{HDR}use std::event::EventLoop
use std::thread::Thread
static mut LOOP: i64 = 0i64
fn poster() {
    unsafe {
        let mut h: i64 = 0i64
        h = *LOOP
        let _ = std::event::loop_post(h, 22i64)
    }
}
fn main() i64 {
    let o = std::event::loop_new()
    let h: EventLoop = match o {
        Option::Some(x) => x,
        Option::None => { return 1i64 },
    }
    if !std::event::loop_post(h, 11i64) { return 2i64 }
    let p = std::event::loop_try_poll(h)
    match p {
        Option::Some(v) => { if v != 11i64 { return 3i64 } }
        Option::None => { return 4i64 }
    }
    let p2 = std::event::loop_try_poll(h)
    match p2 {
        Option::Some(_v) => { return 5i64 }
        Option::None => {}
    }
    unsafe { *LOOP = h }
    let f: fn() = poster
    let o2 = std::thread::spawn(f)
    let t: Thread = match o2 {
        Option::Some(x) => x,
        Option::None => { return 6i64 },
    }
    let p3 = std::event::loop_poll(h)
    match p3 {
        Option::Some(v) => { if v != 22i64 { return 7i64 } }
        Option::None => { return 8i64 }
    }
    if !std::thread::join(t) { return 9i64 }
    if !std::event::loop_close(h) { return 10i64 }
    if std::event::loop_post(h, 9i64) { return 11i64 }
    let p4 = std::event::loop_poll(h)
    match p4 {
        Option::Some(_v) => { return 12i64 }
        Option::None => {}
    }
    if !std::event::loop_free(h) { return 13i64 }
    if std::event::loop_post(0i64, 1i64) { return 14i64 }
    if std::event::loop_close(0i64) { return 15i64 }
    if std::event::loop_free(0i64) { return 16i64 }
    return 0i64
}
"#
    .replace("{HDR}", HDR);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Event loop 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11h R11：`std::ffi` v1——C 类型别名（c_int/size_t）与 C 字符串辅助；
/// `cstr_len` 对 null 返回 0，`cstr_to_string` 复制合法 UTF-8，null/非法 UTF-8 返回 None。
#[test]
fn host_std_ffi_cstr_helpers() {
    let home = prepare("home_ffi");
    let dir = prepare("ffi");
    let src = r#"{HDR}use std::ffi::c_int
use std::ffi::size_t
use std::ffi::cstr_len
use std::ffi::cstr_to_string
static mut B: [u8; 5] = [104u8, 105u8, 0u8, 0u8, 0u8]
static mut BAD: [u8; 3] = [255u8, 254u8, 0u8]
fn addc(a: c_int, b: c_int) c_int {
    return a + b
}
fn main() i64 {
    if addc(2i32, 3i32) != 5i32 { return 1i64 }
    let mut p: *const u8 = 0i64 as *const u8
    unsafe { p = B as *const u8 }
    let n: size_t = cstr_len(p)
    if n != 2usize { return 2i64 }
    let s = cstr_to_string(p)
    match s {
        Option::Some(v) => { if !string_eq_str(v, "hi") { return 3i64 } }
        Option::None => { return 4i64 }
    }
    let np: *const u8 = 0i64 as *const u8
    if cstr_len(np) != 0usize { return 5i64 }
    let sn = cstr_to_string(np)
    match sn {
        Option::Some(_v) => { return 6i64 }
        Option::None => {}
    }
    let mut pbad: *const u8 = 0i64 as *const u8
    unsafe { pbad = BAD as *const u8 }
    let sb = cstr_to_string(pbad)
    match sb {
        Option::Some(_v) => { return 7i64 }
        Option::None => {}
    }
    return 0i64
}
"#
    .replace("{HDR}", HDR);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "FFI C 字符串程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11h R11：C 类型别名宽度——Windows LLP64 `c_long`/`c_ulong` 为 4 字节，
/// LP64 宿主为 8 字节；其余 C 标量别名按固定宽度（c_schar/c_uchar=1、c_int/c_uint/c_float=4、
/// c_longlong/c_ulonglong/c_double/intptr_t/uintptr_t/ssize_t=8 在本 host）。
#[test]
fn host_std_ffi_c_type_sizes() {
    let home = prepare("home_ffi_types");
    let dir = prepare("ffi_types");
    let long_sz = if cfg!(windows) { "4usize" } else { "8usize" };
    let src = r#"{HDR}use std::ffi::c_long
use std::ffi::c_ulong
use std::ffi::c_int
use std::ffi::c_uint
use std::ffi::c_longlong
use std::ffi::c_ulonglong
use std::ffi::c_float
use std::ffi::c_double
use std::ffi::c_schar
use std::ffi::c_uchar
use std::ffi::intptr_t
use std::ffi::uintptr_t
use std::ffi::ssize_t
fn main() i64 {
    if size_of::<c_schar>() != 1usize { return 1i64 }
    if size_of::<c_uchar>() != 1usize { return 2i64 }
    if size_of::<c_int>() != 4usize { return 3i64 }
    if size_of::<c_uint>() != 4usize { return 4i64 }
    if size_of::<c_float>() != 4usize { return 5i64 }
    if size_of::<c_longlong>() != 8usize { return 6i64 }
    if size_of::<c_ulonglong>() != 8usize { return 7i64 }
    if size_of::<c_double>() != 8usize { return 8i64 }
    if size_of::<intptr_t>() != 8usize { return 9i64 }
    if size_of::<uintptr_t>() != 8usize { return 10i64 }
    if size_of::<ssize_t>() != 8usize { return 11i64 }
    if size_of::<c_long>() != __LONG_SZ__ { return 12i64 }
    if size_of::<c_ulong>() != __LONG_SZ__ { return 13i64 }
    return 0i64
}
"#
    .replace("{HDR}", HDR)
    .replace("__LONG_SZ__", long_sz);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "C 类型宽度程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R8/R12：`AllocError` 枚举与 `Region::try_alloc` Result 面——
/// 成功返回对齐指针；容量不足 `OutOfMemory`；非法对齐（0/非 2 的幂）`InvalidLayout`；
/// 失败不推进 cursor，reset 后预算恢复。旧 `region_alloc` Option 面保持不变。
#[test]
fn host_std_alloc_region_try_alloc_error_variants() {
    let home = prepare("home_region_result");
    let dir = prepare("region_result");
    let src = format!(
        r#"{HDR}static mut B: [u8; 64] = [0u8; 64]
use std::alloc::Region
use std::alloc::AllocError
fn main() i64 {{
    let mut base: *mut u8 = 0i64 as *mut u8
    unsafe {{ base = B as *mut u8 }}
    let mut r: Region = std::alloc::region_new(base, 64usize)
    let r0 = std::alloc::region_try_alloc(&mut r, 3usize, 8usize)
    let p: *mut u8 = match r0 {{
        Result::Ok(x) => x,
        Result::Err(_e) => {{ return 1i64 }}
    }}
    if p as usize == 0usize {{ return 3i64 }}
    if (p as usize) % 8usize != 0usize {{ return 4i64 }}
    unsafe {{
        *p = 65u8
        if *p != 65u8 {{ return 5i64 }}
    }}
    let oom = std::alloc::region_try_alloc(&mut r, 100usize, 8usize)
    match oom {{
        Result::Ok(_x) => {{ return 6i64 }}
        Result::Err(e) => {{
            if e != AllocError::OutOfMemory {{ return 7i64 }}
        }}
    }}
    let bad = std::alloc::region_try_alloc(&mut r, 8usize, 3usize)
    match bad {{
        Result::Ok(_x) => {{ return 8i64 }}
        Result::Err(e) => {{
            if e != AllocError::InvalidLayout {{ return 9i64 }}
        }}
    }}
    let bad0 = std::alloc::region_try_alloc(&mut r, 8usize, 0usize)
    match bad0 {{
        Result::Ok(_x) => {{ return 10i64 }}
        Result::Err(e) => {{
            if e != AllocError::InvalidLayout {{ return 11i64 }}
        }}
    }}
    std::alloc::region_reset(&mut r)
    let full = std::alloc::region_try_alloc(&mut r, 64usize, 1usize)
    match full {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 12i64 }}
    }}
    let z = std::alloc::region_try_alloc(&mut r, 1usize, 8usize)
    match z {{
        Result::Ok(_x) => {{ return 13i64 }}
        Result::Err(e) => {{
            if e != AllocError::OutOfMemory {{ return 14i64 }}
        }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Region Result 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R13：host `MutexGuard` RAII——`mutex_lock_guard` 返回 Some(guard)，
/// guard 非 Copy/!Send/!Sync，作用域退出自动解锁；用跨线程竞争者证明解锁真正发生。
#[test]
fn host_std_sync_mutex_guard_drop_unlocks_for_other_thread() {
    let home = prepare("home_mutex_guard");
    let dir = prepare("mutex_guard");
    let src = format!(
        r#"{HDR}use std::sync::MutexGuard
static mut READY: AtomicU64 = 0
static mut DONE: AtomicU64 = 0
static mut HANDLE: i64 = 0i64
fn worker() {{
    loop {{
        let mut v: u64 = 0u64
        unsafe {{ v = atomic_load_u64(READY, 4u32) }}
        if v != 0u64 {{ break }}
    }}
    let mut h: i64 = 0i64
    unsafe {{ h = *HANDLE }}
    let o = std::sync::mutex_lock_guard(h)
    match o {{
        Option::Some(g) => {{
            let _g: MutexGuard = g
            unsafe {{ atomic_store_u64(DONE, 1u64, 4u32) }}
        }}
        Option::None => {{
            unsafe {{ atomic_store_u64(DONE, 2u64, 4u32) }}
        }}
    }}
}}
fn hold_and_drop(h: i64) i64 {{
    let o = std::sync::mutex_lock_guard(h)
    match o {{
        Option::Some(g) => {{
            let _g: MutexGuard = g
            unsafe {{ atomic_store_u64(READY, 1u64, 4u32) }}
            return 0i64
        }}
        Option::None => {{ return 1i64 }}
    }}
}}
fn main() i64 {{
    let m = std::sync::mutex_new()
    let h: i64 = match m {{
        Option::Some(x) => x,
        Option::None => {{ return 2i64 }}
    }}
    unsafe {{ *HANDLE = h }}
    let f: fn() = worker
    let t = std::thread::spawn(f)
    let th = match t {{
        Option::Some(x) => x,
        Option::None => {{ return 3i64 }}
    }}
    let r = hold_and_drop(h)
    if r != 0i64 {{ return 4i64 }}
    let mut i: i64 = 0i64
    loop {{
        if i >= 50000000i64 {{ break }}
        let mut d: u64 = 0u64
        unsafe {{ d = atomic_load_u64(DONE, 4u32) }}
        if d != 0u64 {{ break }}
        i = i + 1i64
    }}
    let mut done: u64 = 0u64
    unsafe {{ done = atomic_load_u64(DONE, 4u32) }}
    if done != 1u64 {{ return 5i64 }}
    if !std::thread::join(th) {{ return 6i64 }}
    if !std::sync::mutex_free(h) {{ return 7i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "MutexGuard drop 应解锁并让其他线程继续：{out}{err}"
    );
}

/// 2027-01-02 GL-11c R12：`#[global_allocator]` v1——指向用户不可变 static 分配器，
/// 编译器合成 malloc/free C ABI 转发；`std::alloc::alloc` 与 `String::from` 都走用户分配器，
/// `dealloc` 也走用户 dealloc；固定 align=16（v1 边界）。
#[test]
fn host_std_global_allocator_routes_alloc_and_dealloc() {
    let home = prepare("home_global_alloc");
    let dir = prepare("global_alloc");
    let src = format!(
        r#"{HDR}#[repr(align(16))]
static mut HEAP: [u8; 4096] = [0u8; 4096]
static mut ALLOCS: AtomicU64 = 0
static mut FREES: AtomicU64 = 0
static mut LAST_FREE_SIZE: AtomicU64 = 0
static mut LAST_FREE_ALIGN: AtomicU64 = 0
use std::alloc::Layout
use std::alloc::GlobalAlloc
struct Bump {{
    tag: i64
}}
static A: Bump = Bump(0i64)
#[global_allocator]
static GLOBAL: Bump = Bump(1i64)
impl GlobalAlloc for Bump {{
    unsafe fn alloc(&self, layout: Layout) *mut u8 {{
        let n: usize = layout.size
        let align: usize = layout.align
        let _ = align
        unsafe {{
            let _ = atomic_fetch_add_u64(ALLOCS, 1u64, 4u32)
            let base: *mut u8 = HEAP as *mut u8
            let hp: *mut usize = base as *mut usize
            let cur: usize = *hp
            let need: usize = (n + 15usize) & 18446744073709551600usize
            if cur + need > 4096usize {{ return 0usize as *mut u8 }}
            *hp = cur + need
            return (base as usize + cur) as *mut u8
        }}
    }}
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {{
        let _ = p
        let _sz: usize = layout.size
        let _al: usize = layout.align
        unsafe {{
            let _ = atomic_fetch_add_u64(FREES, 1u64, 4u32)
            atomic_store_u64(LAST_FREE_SIZE, layout.size as u64, 4u32)
            atomic_store_u64(LAST_FREE_ALIGN, layout.align as u64, 4u32)
        }}
    }}
}}
fn main() i64 {{
    let mut tag: i64 = 0i64
    unsafe {{ tag = (*GLOBAL).tag }}
    if tag != 1i64 {{ return 1i64 }}
    let r = std::alloc::alloc(16usize, 8usize)
    let p = match r {{
        Result::Ok(x) => x,
        Result::Err(_e) => {{ return 2i64 }}
    }}
    let mut ac: u64 = 0u64
    unsafe {{ ac = atomic_load_u64(ALLOCS, 4u32) }}
    if ac != 1u64 {{ return 3i64 }}
    std::alloc::dealloc(p, 16usize, 8usize)
    let mut fc: u64 = 0u64
    unsafe {{ fc = atomic_load_u64(FREES, 4u32) }}
    if fc != 1u64 {{ return 4i64 }}
    let mut fs: u64 = 0u64
    let mut fa: u64 = 0u64
    unsafe {{
        fs = atomic_load_u64(LAST_FREE_SIZE, 4u32)
        fa = atomic_load_u64(LAST_FREE_ALIGN, 4u32)
    }}
    if fs != 32u64 {{ return 7i64 }}
    if fa != 16u64 {{ return 8i64 }}
    let s = String::from("hello")
    if !string_eq_str(s, "hello") {{ return 5i64 }}
    let mut ac2: u64 = 0u64
    unsafe {{ ac2 = atomic_load_u64(ALLOCS, 4u32) }}
    if ac2 < 2u64 {{ return 6i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "global_allocator 程序应 exit 0：{out}{err}");
}

/// 2027-01-03 GL-11c R12：`GlobalAlloc` 默认方法 `alloc_zeroed`/`realloc`——自定义
/// 全局分配器只实现 alloc/dealloc 即可继承；覆盖脏内存清零、成功 realloc 复制旧前缀、
/// 失败返回 null 且旧块数据保留。
#[test]
fn host_std_global_allocator_default_methods() {
    let home = prepare("home_global_alloc_defaults");
    let dir = prepare("global_alloc_defaults");
    let src = format!(
        r#"{HDR}#[repr(align(16))]
static mut DATA: [u8; 128] = [0u8; 128]
static mut META: [u64; 2] = [0u64; 2]
use std::alloc::Layout
use std::alloc::GlobalAlloc
struct DirtyAlloc {{
    tag: i64
}}
impl GlobalAlloc for DirtyAlloc {{
    unsafe fn alloc(&self, layout: Layout) *mut u8 {{
        let n: usize = layout.size
        let need: usize = (n + 15usize) & 18446744073709551600usize
        unsafe {{
            let base: *mut u8 = DATA as *mut u8
            let mp: *mut usize = META as *mut usize
            let cur: usize = *mp
            if cur + need > 128usize {{ return 0usize as *mut u8 }}
            *mp = cur + need
            return (base as usize + cur) as *mut u8
        }}
    }}
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {{
        let _ = p
        let _ = layout
    }}
}}
fn alloc_zeroed_with<A: GlobalAlloc>(a: &A, size: usize, align: usize) *mut u8 {{
    let l = std::alloc::layout_new(size, align)
    unsafe {{ return a.alloc_zeroed(l) }}
}}
fn realloc_with<A: GlobalAlloc>(a: &A, p: *mut u8, os: usize, oa: usize, ns: usize, na: usize) *mut u8 {{
    let old = std::alloc::layout_new(os, oa)
    let new = std::alloc::layout_new(ns, na)
    unsafe {{ return a.realloc(p, old, new) }}
}}
fn main() i64 {{
    let a = DirtyAlloc(0i64)
    unsafe {{
        let base: *mut u8 = DATA as *mut u8
        let mut i: usize = 0usize
        while i < 128usize {{
            *((base as usize + i) as *mut u8) = 170u8
            i = i + 1usize
        }}
    }}
    let q = alloc_zeroed_with(&a, 8usize, 8usize)
    if q as usize == 0usize {{ return 1i64 }}
    let mut i: usize = 0usize
    while i < 8usize {{
        unsafe {{
            if *((q as usize + i) as *mut u8) != 0u8 {{ return 2i64 }}
        }}
        i = i + 1usize
    }}
    unsafe {{
        *q = 1u8
        *((q as usize + 7usize) as *mut u8) = 7u8
    }}
    let q2 = realloc_with(&a, q, 8usize, 8usize, 16usize, 8usize)
    if q2 as usize == 0usize {{ return 3i64 }}
    if (q2 as usize) % 8usize != 0usize {{ return 4i64 }}
    unsafe {{
        if *(q2) != 1u8 {{ return 5i64 }}
        if *((q2 as usize + 7usize) as *mut u8) != 7u8 {{ return 6i64 }}
    }}
    let fail = realloc_with(&a, q2, 16usize, 8usize, 1000usize, 8usize)
    if fail as usize != 0usize {{ return 7i64 }}
    unsafe {{
        if *(q2) != 1u8 {{ return 8i64 }}
        if *((q2 as usize + 7usize) as *mut u8) != 7u8 {{ return 9i64 }}
    }}
    let huge = alloc_zeroed_with(&a, 1000usize, 8usize)
    if huge as usize != 0usize {{ return 10i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "GlobalAlloc 默认零初始化/重分配程序应 exit 0：{out}{err}"
    );
    let (c2, out2, err2) = run_env(&home, &["--check", "--freestanding", &sp], &[]);
    assert_eq!(
        c2,
        Some(0),
        "GlobalAlloc 默认方法应可在 freestanding 检查：{out2}{err2}"
    );
}

/// 2027-01-02 GL-11c R12：`#[global_allocator]` 放置与唯一性校验。
#[test]
fn global_allocator_attribute_validation() {
    let cases = [
        (
            "global_allocator_on_fn",
            "#[global_allocator]\nfn f() {}\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-UNSUPPORTED",
        ),
        (
            "global_allocator_on_const",
            "#[global_allocator]\nconst N: i64 = 1i64\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-UNSUPPORTED",
        ),
        (
            "global_allocator_on_struct",
            "#[global_allocator]\nstruct S { x: i64 }\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-UNSUPPORTED",
        ),
        (
            "global_allocator_on_enum",
            "#[global_allocator]\nenum E { A }\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-UNSUPPORTED",
        ),
        (
            "global_allocator_static_mut",
            "struct B { x: i64 }\n#[global_allocator]\nstatic mut G: B = B(0i64)\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-VALUE",
        ),
        (
            "global_allocator_with_args",
            "struct B { x: i64 }\n#[global_allocator(x)]\nstatic G: B = B(0i64)\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-VALUE",
        ),
        (
            "global_allocator_duplicate",
            "struct B { x: i64 }\n#[global_allocator]\nstatic G1: B = B(0i64)\n#[global_allocator]\nstatic G2: B = B(0i64)\nfn main() i64 { return 0i64 }\n",
            "E-ATTR-VALUE",
        ),
    ];
    for (tag, body, code) in cases {
        let home = prepare(&format!("home_{tag}"));
        let dir = prepare(tag);
        let p = dir.join("main.man");
        let src = format!("#[panic_handler]\nfn on_panic() ! {{ loop {{ }} }}\n{body}");
        std::fs::write(&p, src).expect("写源码");
        let out = Command::new(lanc())
            .args(["--check", p.to_str().expect("utf8")])
            .env("MAN_HOME", &home)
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

/// 2027-01-02 GL-11c R12：`#[global_allocator]` 在 freestanding 满足分配器注入门——
/// 生成的 malloc/free shim 让 `String::from` 等分配点通过 `E-PLATFORM-NO-ALLOC` 检查
/// （仅 --check；不声称裸机运行语义已验证）。
#[test]
fn global_allocator_freestanding_satisfies_alloc_gate() {
    let home = prepare("home_global_alloc_fs");
    let dir = prepare("global_alloc_fs");
    let src = r#"#[panic_handler]
fn on_panic() ! { loop { } }
use std::alloc::Layout
struct B { x: i64 }
#[global_allocator]
static A: B = B(0i64)
impl B {
    fn alloc(&self, layout: Layout) *mut u8 {
        let _ = layout.size
        let _ = layout.align
        return 0usize as *mut u8
    }
    fn dealloc(&self, p: *mut u8, layout: Layout) {
        let _ = p
        let _ = layout.size
        let _ = layout.align
    }
}
fn main() i64 {
    let s = String::from("hi")
    let _ = s
    return 0i64
}
"#;
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--check", "--freestanding", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "global_allocator 应满足 freestanding 分配门：{out}{err}"
    );
}

/// 2027-01-02 GL-11c R12：host TLS 析构器——`tls_alloc_dtor(dtor: fn(i64))` 在拥有值的线程退出时
/// 调用 dtor(值)，join 返回前必须完成；析构器启用后普通 TLS 键仍支持值 0（存在性由单元判定）。
#[test]
fn host_std_thread_tls_destructor_runs_on_thread_exit() {
    let home = prepare("home_tls_dtor");
    let dir = prepare("tls_dtor");
    let src = format!(
        r#"{HDR}static mut DTOR_COUNT: AtomicU64 = 0
static mut DTOR_VALUE: AtomicU64 = 0
static mut WORKER_OK: AtomicU64 = 0
static mut KEY: i64 = 0i64
extern "C" fn on_tls(v: i64) {{
    unsafe {{
        let _ = atomic_fetch_add_u64(DTOR_COUNT, 1u64, 4u32)
        atomic_store_u64(DTOR_VALUE, v as u64, 4u32)
    }}
}}
fn worker() {{
    let mut k: i64 = 0i64
    unsafe {{ k = *KEY }}
    if std::thread::tls_set(k, 42i64) {{
        unsafe {{ atomic_store_u64(WORKER_OK, 1u64, 4u32) }}
    }}
}}
fn main() i64 {{
    let f: fn(i64) = on_tls
    let ko = std::thread::tls_alloc_dtor(f)
    let k: i64 = match ko {{
        Option::Some(x) => x,
        Option::None => {{ return 1i64 }}
    }}
    let po = std::thread::tls_alloc()
    let pk: i64 = match po {{
        Option::Some(x) => x,
        Option::None => {{ return 2i64 }}
    }}
    if !std::thread::tls_set(pk, 0i64) {{ return 3i64 }}
    let pg = std::thread::tls_get(pk)
    match pg {{
        Option::Some(v) => {{ if v != 0i64 {{ return 4i64 }} }}
        Option::None => {{ return 5i64 }}
    }}
    if !std::thread::tls_free(pk) {{ return 6i64 }}
    unsafe {{ *KEY = k }}
    let w: fn() = worker
    let to = std::thread::spawn(w)
    let th = match to {{
        Option::Some(x) => x,
        Option::None => {{ return 7i64 }}
    }}
    if !std::thread::join(th) {{ return 8i64 }}
    let mut ok: u64 = 0u64
    unsafe {{ ok = atomic_load_u64(WORKER_OK, 4u32) }}
    if ok != 1u64 {{ return 9i64 }}
    let mut c: u64 = 0u64
    unsafe {{ c = atomic_load_u64(DTOR_COUNT, 4u32) }}
    if c != 1u64 {{ return 10i64 }}
    let mut v: u64 = 0u64
    unsafe {{ v = atomic_load_u64(DTOR_VALUE, 4u32) }}
    if v != 42u64 {{ return 11i64 }}
    if !std::thread::tls_free(k) {{ return 12i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "TLS 析构器程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R12：`std::alloc::Allocator` trait——导入时编译器注入 trait 声明；
/// 泛型函数 `A: Allocator` 可调用 alloc/dealloc，`Region` 在用户 impl 中提供预算分配，
/// 失败返回 `AllocError::OutOfMemory`。
#[test]
fn host_std_alloc_allocator_trait_with_region() {
    let home = prepare("home_allocator_trait");
    let dir = prepare("allocator_trait");
    let src = format!(
        r#"{HDR}use std::alloc::Allocator
use std::alloc::Layout
use std::alloc::AllocError
use std::alloc::Region
#[repr(align(16))]
static mut B: [u8; 64] = [0u8; 64]
struct MyAlloc {{
    r: Region
}}
impl Allocator for MyAlloc {{
    unsafe fn alloc(&mut self, layout: Layout) Result<*mut u8, AllocError> {{
        return std::alloc::region_try_alloc(&mut self.r, layout.size, layout.align)
    }}
    unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout) {{
        let _ = ptr
        let _ = layout.size
        let _ = layout.align
    }}
}}
fn alloc_with<A: Allocator>(a: &mut A, size: usize, align: usize) Result<*mut u8, AllocError> {{
    let l = std::alloc::layout_new(size, align)
    unsafe {{ return a.alloc(l) }}
}}
fn dealloc_with<A: Allocator>(a: &mut A, ptr: *mut u8, size: usize, align: usize) {{
    let l = std::alloc::layout_new(size, align)
    unsafe {{ a.dealloc(ptr, l) }}
}}
fn main() i64 {{
    let mut base: *mut u8 = 0i64 as *mut u8
    unsafe {{ base = B as *mut u8 }}
    let r = std::alloc::region_new(base, 64usize)
    let mut a = MyAlloc(r)
    let p = alloc_with(&mut a, 8usize, 8usize)
    let q: *mut u8 = match p {{
        Result::Ok(x) => x,
        Result::Err(_e) => {{ return 1i64 }}
    }}
    if q as usize == 0usize {{ return 2i64 }}
    if (q as usize) % 8usize != 0usize {{ return 3i64 }}
    unsafe {{
        *q = 9u8
        if *q != 9u8 {{ return 4i64 }}
    }}
    dealloc_with(&mut a, q, 8usize, 8usize)
    let oom = alloc_with(&mut a, 100usize, 8usize)
    match oom {{
        Result::Ok(_x) => {{ return 5i64 }}
        Result::Err(e) => {{
            if e != AllocError::OutOfMemory {{ return 6i64 }}
        }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Allocator trait 程序应 exit 0：{out}{err}");
    let (c2, out2, err2) = run_env(&home, &["--check", "--freestanding", &sp], &[]);
    assert_eq!(
        c2,
        Some(0),
        "Allocator trait/Layout/AllocError 应可在 freestanding 检查：{out2}{err2}"
    );
}

/// 2027-01-02 GL-11c R12：内置 `impl Allocator for Region`——泛型 `A: Allocator` 可直接
/// 传 `&mut Region`；对齐分配、写入读回、预算耗尽 OutOfMemory、非法对齐 InvalidLayout。
#[test]
fn host_std_alloc_allocator_region_impl() {
    let home = prepare("home_allocator_region");
    let dir = prepare("allocator_region");
    let src = format!(
        r#"{HDR}use std::alloc::Allocator
use std::alloc::Layout
use std::alloc::AllocError
use std::alloc::Region
#[repr(align(16))]
static mut B: [u8; 64] = [0u8; 64]
fn alloc_with<A: Allocator>(a: &mut A, size: usize, align: usize) Result<*mut u8, AllocError> {{
    let l = std::alloc::layout_new(size, align)
    unsafe {{ return a.alloc(l) }}
}}
fn main() i64 {{
    let mut base: *mut u8 = 0i64 as *mut u8
    unsafe {{ base = B as *mut u8 }}
    let mut r = std::alloc::region_new(base, 64usize)
    let p = alloc_with(&mut r, 8usize, 8usize)
    let q: *mut u8 = match p {{
        Result::Ok(x) => x,
        Result::Err(_e) => {{ return 1i64 }}
    }}
    if q as usize == 0usize {{ return 2i64 }}
    if (q as usize) % 8usize != 0usize {{ return 3i64 }}
    unsafe {{
        *q = 9u8
        if *q != 9u8 {{ return 4i64 }}
    }}
    let oom = alloc_with(&mut r, 100usize, 8usize)
    match oom {{
        Result::Ok(_x) => {{ return 5i64 }}
        Result::Err(e) => {{
            if e != AllocError::OutOfMemory {{ return 6i64 }}
        }}
    }}
    let bad = alloc_with(&mut r, 8usize, 3usize)
    match bad {{
        Result::Ok(_x) => {{ return 7i64 }}
        Result::Err(e) => {{
            if e != AllocError::InvalidLayout {{ return 8i64 }}
        }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "Region Allocator impl 程序应 exit 0：{out}{err}"
    );
    let (c2, out2, err2) = run_env(&home, &["--check", "--freestanding", &sp], &[]);
    assert_eq!(
        c2,
        Some(0),
        "Region Allocator impl 应可在 freestanding 检查：{out2}{err2}"
    );
}

/// 2027-01-03 GL-11c R12：`Allocator` 默认方法 `alloc_zeroed`/`realloc`——自定义分配器
/// 只实现 alloc/dealloc，即可经泛型 `A: Allocator` 继承默认实现；验证清零（Region
/// reset 后覆盖脏内存）、成功 realloc 复制旧前缀、失败时旧块内容仍可读。
#[test]
fn host_std_alloc_allocator_zeroed_realloc_defaults() {
    let home = prepare("home_allocator_zeroed_realloc");
    let dir = prepare("allocator_zeroed_realloc");
    let src = format!(
        r#"{HDR}use std::alloc::Allocator
use std::alloc::Layout
use std::alloc::AllocError
use std::alloc::Region
#[repr(align(16))]
static mut B: [u8; 64] = [0u8; 64]
struct MyAlloc {{
    r: Region
}}
impl Allocator for MyAlloc {{
    unsafe fn alloc(&mut self, layout: Layout) Result<*mut u8, AllocError> {{
        return std::alloc::region_try_alloc(&mut self.r, layout.size, layout.align)
    }}
    unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout) {{
        let _ = ptr
        let _ = layout.size
        let _ = layout.align
    }}
}}
fn alloc_zeroed_with<A: Allocator>(a: &mut A, size: usize, align: usize) Result<*mut u8, AllocError> {{
    let l = std::alloc::layout_new(size, align)
    unsafe {{ return a.alloc_zeroed(l) }}
}}
fn realloc_with<A: Allocator>(a: &mut A, ptr: *mut u8, os: usize, oa: usize, ns: usize, na: usize) Result<*mut u8, AllocError> {{
    let old = std::alloc::layout_new(os, oa)
    let new = std::alloc::layout_new(ns, na)
    unsafe {{ return a.realloc(ptr, old, new) }}
}}
fn main() i64 {{
    let mut base: *mut u8 = 0i64 as *mut u8
    unsafe {{ base = B as *mut u8 }}
    let r = std::alloc::region_new(base, 64usize)
    let mut a = MyAlloc(r)
    let p = alloc_zeroed_with(&mut a, 8usize, 8usize)
    let q: *mut u8 = match p {{
        Result::Ok(x) => x,
        Result::Err(_e) => {{ return 1i64 }}
    }}
    if q as usize == 0usize {{ return 2i64 }}
    unsafe {{
        *q = 1u8
        *((q as usize + 7usize) as *mut u8) = 7u8
    }}
    let p2 = realloc_with(&mut a, q, 8usize, 8usize, 16usize, 8usize)
    let q2: *mut u8 = match p2 {{
        Result::Ok(x) => x,
        Result::Err(_e) => {{ return 3i64 }}
    }}
    if q2 as usize == 0usize {{ return 4i64 }}
    if (q2 as usize) % 8usize != 0usize {{ return 5i64 }}
    unsafe {{
        if *(q2) != 1u8 {{ return 6i64 }}
        if *((q2 as usize + 7usize) as *mut u8) != 7u8 {{ return 7i64 }}
    }}
    let fail = realloc_with(&mut a, q2, 16usize, 8usize, 1000usize, 8usize)
    match fail {{
        Result::Ok(_x) => {{ return 8i64 }}
        Result::Err(e) => {{
            if e != AllocError::OutOfMemory {{ return 9i64 }}
        }}
    }}
    unsafe {{
        if *(q2) != 1u8 {{ return 10i64 }}
        if *((q2 as usize + 7usize) as *mut u8) != 7u8 {{ return 11i64 }}
    }}
    // 让底层内存复用并带旧数据，再验证默认 alloc_zeroed 会真正清零。
    std::alloc::region_reset(&mut a.r)
    let z = alloc_zeroed_with(&mut a, 8usize, 8usize)
    let qz: *mut u8 = match z {{
        Result::Ok(x) => x,
        Result::Err(_e) => {{ return 12i64 }}
    }}
    unsafe {{
        if *(qz) != 0u8 {{ return 13i64 }}
        if *((qz as usize + 7usize) as *mut u8) != 0u8 {{ return 14i64 }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "Allocator 默认零初始化/重分配程序应 exit 0：{out}{err}"
    );
    let (c2, out2, err2) = run_env(&home, &["--check", "--freestanding", &sp], &[]);
    assert_eq!(
        c2,
        Some(0),
        "Allocator 默认方法应可在 freestanding 检查：{out2}{err2}"
    );
}

/// 2027-01-02 GL-11c R12：`std::alloc::layout_try_new(size, align)` 校验 Layout 不变量——
/// align 合法且 size+align-1 不溢出返回 Ok(Layout)，否则 Err(InvalidLayout)。
#[test]
fn host_std_alloc_layout_try_new_validates() {
    let home = prepare("home_layout_try");
    let dir = prepare("layout_try");
    let src = format!(
        r#"{HDR}use std::alloc::Layout
use std::alloc::AllocError
fn main() i64 {{
    let a = std::alloc::layout_try_new(8usize, 8usize)
    match a {{
        Result::Ok(l) => {{
            if l.size != 8usize {{ return 1i64 }}
            if l.align != 8usize {{ return 2i64 }}
        }}
        Result::Err(_e) => {{ return 3i64 }}
    }}
    let b = std::alloc::layout_try_new(0usize, 1usize)
    match b {{
        Result::Ok(l) => {{
            if l.size != 0usize {{ return 4i64 }}
            if l.align != 1usize {{ return 5i64 }}
        }}
        Result::Err(_e) => {{ return 6i64 }}
    }}
    let z = std::alloc::layout_try_new(8usize, 0usize)
    match z {{
        Result::Ok(_l) => {{ return 7i64 }}
        Result::Err(e) => {{
            if e != AllocError::InvalidLayout {{ return 8i64 }}
        }}
    }}
    let np = std::alloc::layout_try_new(8usize, 3usize)
    match np {{
        Result::Ok(_l) => {{ return 9i64 }}
        Result::Err(e) => {{
            if e != AllocError::InvalidLayout {{ return 10i64 }}
        }}
    }}
    let maxusize: usize = 18446744073709551615usize
    let ov = std::alloc::layout_try_new(maxusize, 2usize)
    match ov {{
        Result::Ok(_l) => {{ return 11i64 }}
        Result::Err(e) => {{
            if e != AllocError::InvalidLayout {{ return 12i64 }}
        }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "layout_try_new 程序应 exit 0：{out}{err}");
    let (c2, out2, err2) = run_env(&home, &["--check", "--freestanding", &sp], &[]);
    assert_eq!(
        c2,
        Some(0),
        "layout_try_new 应可在 freestanding 检查：{out2}{err2}"
    );
}

/// 2027-01-02 GL-11c R12：`std::io::Write` trait——导入时注入 trait 声明与 `File` 的 Result 级
/// 实现（write 返回 usize，flush）；通过泛型 `W: Write` 写入并读回验证。
#[test]
fn host_std_io_write_trait_file_roundtrip() {
    let home = prepare("home_io_write_trait");
    let dir = prepare("io_write_trait");
    let path = dir.join("trait.txt");
    let man_path = path.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::io::Write
use std::io::Error
use std::fs::File
fn write_generic<W: Write>(w: &mut W, data: &[u8]) Result<usize, Error> {{
    return w.write(data)
}}
fn flush_generic<W: Write>(w: &mut W) Result<(), Error> {{
    return w.flush()
}}
fn main() i64 {{
    let c = std::fs::create("{man_path}")
    let mut f: File = match c {{
        Option::Some(x) => x,
        Option::None => {{ return 1i64 }}
    }}
    let d: [u8; 5] = [104u8, 101u8, 108u8, 108u8, 111u8]
    let wr = write_generic(&mut f, &d)
    match wr {{
        Result::Ok(n) => {{ if n != 5usize {{ return 2i64 }} }}
        Result::Err(_e) => {{ return 3i64 }}
    }}
    let fl = flush_generic(&mut f)
    match fl {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 4i64 }}
    }}
    let cl = std::fs::close_file_result(&mut f)
    match cl {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 5i64 }}
    }}
    let ro = std::fs::read_to_string("{man_path}")
    let s = match ro {{
        Option::Some(x) => x,
        Option::None => {{ return 6i64 }}
    }}
    if !string_eq_str(s, "hello") {{ return 7i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Write trait 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R12：`Write` 的内存后端——`Vec<u8>` 接受任意字节，
/// `String` 仅接受合法 UTF-8（非法输入返回 Err 且不修改原串）；两者 flush 为 Ok。
#[test]
fn host_std_io_write_trait_string_and_vec() {
    let home = prepare("home_io_write_mem");
    let dir = prepare("io_write_mem");
    let src = format!(
        r#"{HDR}use std::io::Write
use std::io::Error
fn write_generic<W: Write>(w: &mut W, data: &[u8]) Result<usize, Error> {{
    return w.write(data)
}}
fn flush_generic<W: Write>(w: &mut W) Result<(), Error> {{
    return w.flush()
}}
fn main() i64 {{
    let d: [u8; 5] = [104u8, 101u8, 108u8, 108u8, 111u8]
    let mut v: Vec<u8> = vec_new()
    let rv = write_generic(&mut v, &d)
    match rv {{
        Result::Ok(n) => {{ if n != 5usize {{ return 1i64 }} }}
        Result::Err(_e) => {{ return 2i64 }}
    }}
    if vec_len(v) != 5usize {{ return 3i64 }}
    if v[0] != 104u8 {{ return 4i64 }}
    if v[4] != 111u8 {{ return 5i64 }}
    let fv = flush_generic(&mut v)
    match fv {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 6i64 }}
    }}
    let mut s: String = String::from("")
    let rs = write_generic(&mut s, &d)
    match rs {{
        Result::Ok(n) => {{ if n != 5usize {{ return 7i64 }} }}
        Result::Err(_e) => {{ return 8i64 }}
    }}
    if !string_eq_str(s, "hello") {{ return 9i64 }}
    let bad: [u8; 2] = [255u8, 0u8]
    let rb = write_generic(&mut s, &bad)
    match rb {{
        Result::Ok(_n) => {{ return 10i64 }}
        Result::Err(_e) => {{}}
    }}
    if !string_eq_str(s, "hello") {{ return 11i64 }}
    let fs = flush_generic(&mut s)
    match fs {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 12i64 }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Write 内存后端程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R12：`Stdout`/`Stderr`（v1 均为 i64 句柄别名）通过泛型 `W: Write`
/// 写入并 flush；验证真实 stdout/stderr 输出与 write 返回的字节数。
#[test]
fn host_std_io_write_trait_stdout_and_stderr() {
    let home = prepare("home_io_write_stdio");
    let dir = prepare("io_write_stdio");
    let src = format!(
        r#"{HDR}use std::io::Write
use std::io::Error
use std::io::stdout
use std::io::stderr
fn write_generic<W: Write>(w: &mut W, data: &[u8]) Result<usize, Error> {{
    return w.write(data)
}}
fn flush_generic<W: Write>(w: &mut W) Result<(), Error> {{
    return w.flush()
}}
fn main() i64 {{
    let mut o = stdout()
    let mut e = stderr()
    let od: [u8; 7] = [119u8, 114u8, 45u8, 111u8, 117u8, 116u8, 10u8]
    let ed: [u8; 7] = [119u8, 114u8, 45u8, 101u8, 114u8, 114u8, 10u8]
    let ro = write_generic(&mut o, &od)
    match ro {{
        Result::Ok(n) => {{ if n != 7usize {{ return 1i64 }} }}
        Result::Err(_x) => {{ return 2i64 }}
    }}
    let fo = flush_generic(&mut o)
    match fo {{
        Result::Ok(_x) => {{}}
        Result::Err(_x) => {{ return 3i64 }}
    }}
    let re = write_generic(&mut e, &ed)
    match re {{
        Result::Ok(n) => {{ if n != 7usize {{ return 4i64 }} }}
        Result::Err(_x) => {{ return 5i64 }}
    }}
    let fe = flush_generic(&mut e)
    match fe {{
        Result::Ok(_x) => {{}}
        Result::Err(_x) => {{ return 6i64 }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Write stdio 程序应 exit 0：{out}{err}");
    assert!(out.contains("wr-out"), "stdout 应含 wr-out：{out}");
    assert!(err.contains("wr-err"), "stderr 应含 wr-err：{err}");
}

/// 2027-01-02 GL-11c R12：`Write::write_all`——四个内置实现均提供完整写入；
/// 泛型 `W: Write` 对 Vec<u8>、String 与 File 调用，非法 UTF-8 返回 Err 且原串不变。
#[test]
fn host_std_io_write_trait_write_all() {
    let home = prepare("home_io_write_all");
    let dir = prepare("io_write_all");
    let path = dir.join("all.txt");
    let man_path = path.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::io::Write
use std::io::Error
use std::fs::File
fn write_all_generic<W: Write>(w: &mut W, data: &[u8]) Result<(), Error> {{
    return w.write_all(data)
}}
fn main() i64 {{
    let d: [u8; 5] = [104u8, 101u8, 108u8, 108u8, 111u8]
    let mut v: Vec<u8> = vec_new()
    let rv = write_all_generic(&mut v, &d)
    match rv {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 1i64 }}
    }}
    if vec_len(v) != 5usize {{ return 2i64 }}
    if v[0] != 104u8 {{ return 3i64 }}
    if v[4] != 111u8 {{ return 4i64 }}
    let mut s: String = String::from("")
    let rs = write_all_generic(&mut s, &d)
    match rs {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 5i64 }}
    }}
    if !string_eq_str(s, "hello") {{ return 6i64 }}
    let bad: [u8; 2] = [255u8, 0u8]
    let rb = write_all_generic(&mut s, &bad)
    match rb {{
        Result::Ok(_x) => {{ return 7i64 }}
        Result::Err(_e) => {{}}
    }}
    if !string_eq_str(s, "hello") {{ return 8i64 }}
    let c = std::fs::create("{man_path}")
    let mut f: File = match c {{
        Option::Some(x) => x,
        Option::None => {{ return 9i64 }}
    }}
    let rf = write_all_generic(&mut f, &d)
    match rf {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 10i64 }}
    }}
    if !std::fs::close_file(&mut f) {{ return 11i64 }}
    let r = std::fs::read_to_string("{man_path}")
    match r {{
        Option::Some(t) => {{
            if !string_eq_str(t, "hello") {{ return 12i64 }}
        }}
        Option::None => {{ return 13i64 }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Write write_all 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R12：`Write::write_vectored`——对 `&[&[u8]]` 顺序完整写入并返回总字节数；
/// 覆盖 Vec<u8>、String、File 与 Stdout，非法 UTF-8 时 String 返回 Err。
#[test]
fn host_std_io_write_trait_write_vectored() {
    let home = prepare("home_io_writev");
    let dir = prepare("io_writev");
    let path = dir.join("vectored.txt");
    let man_path = path.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::io::Write
use std::io::Error
use std::io::Stdout
use std::io::stdout
use std::fs::File
fn writev_generic<W: Write>(w: &mut W, bufs: &[&[u8]]) Result<usize, Error> {{
    return w.write_vectored(bufs)
}}
fn flush_generic<W: Write>(w: &mut W) Result<(), Error> {{
    return w.flush()
}}
fn main() i64 {{
    let a: [u8; 2] = [104u8, 105u8]
    let b: [u8; 1] = [33u8]
    let bufs: [&[u8]; 2] = [&a, &b]
    let mut v: Vec<u8> = vec_new()
    let rv = writev_generic(&mut v, &bufs)
    match rv {{
        Result::Ok(n) => {{ if n != 3usize {{ return 1i64 }} }}
        Result::Err(_e) => {{ return 2i64 }}
    }}
    if vec_len(v) != 3usize {{ return 3i64 }}
    if v[0] != 104u8 {{ return 4i64 }}
    if v[2] != 33u8 {{ return 5i64 }}
    let mut s: String = String::from("")
    let rs = writev_generic(&mut s, &bufs)
    match rs {{
        Result::Ok(n) => {{ if n != 3usize {{ return 6i64 }} }}
        Result::Err(_e) => {{ return 7i64 }}
    }}
    if !string_eq_str(s, "hi!") {{ return 8i64 }}
    let bad: [u8; 1] = [255u8]
    let badbufs: [&[u8]; 2] = [&a, &bad]
    let rb = writev_generic(&mut s, &badbufs)
    match rb {{
        Result::Ok(_n) => {{ return 9i64 }}
        Result::Err(_e) => {{}}
    }}
    let c = std::fs::create("{man_path}")
    let mut f: File = match c {{
        Option::Some(x) => x,
        Option::None => {{ return 10i64 }}
    }}
    let rf = writev_generic(&mut f, &bufs)
    match rf {{
        Result::Ok(n) => {{ if n != 3usize {{ return 11i64 }} }}
        Result::Err(_e) => {{ return 12i64 }}
    }}
    if !std::fs::close_file(&mut f) {{ return 13i64 }}
    let rr = std::fs::read_to_string("{man_path}")
    match rr {{
        Option::Some(t) => {{
            if !string_eq_str(t, "hi!") {{ return 14i64 }}
        }}
        Option::None => {{ return 15i64 }}
    }}
    let mut o: Stdout = stdout()
    let ro = writev_generic(&mut o, &bufs)
    match ro {{
        Result::Ok(n) => {{ if n != 3usize {{ return 16i64 }} }}
        Result::Err(_e) => {{ return 17i64 }}
    }}
    let fo = flush_generic(&mut o)
    match fo {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 18i64 }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Write write_vectored 程序应 exit 0：{out}{err}");
    assert!(out.contains("hi!"), "stdout 应含 hi!：{out}");
}

/// 2027-01-02 GL-11c R12：`std::io::BufWriter<W: Write>` v1——显式 flush 写出已缓冲数据，
/// 作用域退出时 Drop 自动 flush 剩余数据；最终文件内容为 "hello world"。
#[test]
fn host_std_io_bufwriter_flushes_and_drop_flush() {
    let home = prepare("home_io_bufwriter");
    let dir = prepare("io_bufwriter");
    let path = dir.join("buf.txt");
    let man_path = path.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::io::Write
use std::io::Error
use std::io::BufWriter
use std::fs::File
fn write_all_generic<W: Write>(w: &mut W, data: &[u8]) Result<(), Error> {{
    return w.write_all(data)
}}
fn flush_generic<W: Write>(w: &mut W) Result<(), Error> {{
    return w.flush()
}}
fn main() i64 {{
    let c = std::fs::create("{man_path}")
    let f: File = match c {{
        Option::Some(x) => x,
        Option::None => {{ return 1i64 }}
    }}
    {{
        let mut bw = BufWriter::new(f)
        let d1: [u8; 5] = [104u8, 101u8, 108u8, 108u8, 111u8]
        let r1 = write_all_generic(&mut bw, &d1)
        match r1 {{
            Result::Ok(_x) => {{}}
            Result::Err(_e) => {{ return 2i64 }}
        }}
        let fl = flush_generic(&mut bw)
        match fl {{
            Result::Ok(_x) => {{}}
            Result::Err(_e) => {{ return 3i64 }}
        }}
        let d2: [u8; 6] = [32u8, 119u8, 111u8, 114u8, 108u8, 100u8]
        let r2 = write_all_generic(&mut bw, &d2)
        match r2 {{
            Result::Ok(_x) => {{}}
            Result::Err(_e) => {{ return 4i64 }}
        }}
    }}
    let rr = std::fs::read_to_string("{man_path}")
    match rr {{
        Option::Some(t) => {{
            if !string_eq_str(t, "hello world") {{ return 5i64 }}
        }}
        Option::None => {{ return 6i64 }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "BufWriter 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R12：`BufWriter::buffered()`——显式 flush 前待写 5 字节，
/// flush 后为 0；再写 6 字节后 buffered 为 6，Drop 后读回 "hello world"。
#[test]
fn host_std_io_bufwriter_buffered_count() {
    let home = prepare("home_io_bufwriter_buffered");
    let dir = prepare("io_bufwriter_buffered");
    let path = dir.join("buffered.txt");
    let man_path = path.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::io::Write
use std::io::Error
use std::io::BufWriter
use std::fs::File
fn write_all_generic<W: Write>(w: &mut W, data: &[u8]) Result<(), Error> {{
    return w.write_all(data)
}}
fn flush_generic<W: Write>(w: &mut W) Result<(), Error> {{
    return w.flush()
}}
fn main() i64 {{
    let c = std::fs::create("{man_path}")
    let f: File = match c {{
        Option::Some(x) => x,
        Option::None => {{ return 1i64 }}
    }}
    {{
        let mut bw = BufWriter::new(f)
        let d1: [u8; 5] = [104u8, 101u8, 108u8, 108u8, 111u8]
        let r1 = write_all_generic(&mut bw, &d1)
        match r1 {{
            Result::Ok(_x) => {{}}
            Result::Err(_e) => {{ return 2i64 }}
        }}
        if bw.buffered() != 5usize {{ return 3i64 }}
        let fl = flush_generic(&mut bw)
        match fl {{
            Result::Ok(_x) => {{}}
            Result::Err(_e) => {{ return 4i64 }}
        }}
        if bw.buffered() != 0usize {{ return 5i64 }}
        let d2: [u8; 6] = [32u8, 119u8, 111u8, 114u8, 108u8, 100u8]
        let r2 = write_all_generic(&mut bw, &d2)
        match r2 {{
            Result::Ok(_x) => {{}}
            Result::Err(_e) => {{ return 6i64 }}
        }}
        if bw.buffered() != 6usize {{ return 7i64 }}
    }}
    let rr = std::fs::read_to_string("{man_path}")
    match rr {{
        Option::Some(t) => {{
            if !string_eq_str(t, "hello world") {{ return 8i64 }}
        }}
        Option::None => {{ return 9i64 }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "BufWriter buffered 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R12：用户自定义 writer 实现 `std::io::Write` 四方法，并可经泛型
/// `W: Write` 调用 `write_vectored`；验证 `std::io::ok_result()` 可用于 flush 成功值。
#[test]
fn host_std_io_write_trait_custom_writer() {
    let home = prepare("home_io_custom_writer");
    let dir = prepare("io_custom_writer");
    let src = format!(
        r#"{HDR}use std::io::Write
use std::io::Error
struct Acc {{ total: i64 }}
impl Write for Acc {{
    fn write(&mut self, data: &[u8]) Result<usize, Error> {{
        self.total = self.total + data.len as i64
        return Result::Ok(data.len)
    }}
    fn write_all(&mut self, data: &[u8]) Result<(), Error> {{
        let r = self.write(data)
        match r {{
            Result::Ok(_n) => {{ return std::io::ok_result() }}
            Result::Err(e) => {{ return Result::Err(e) }}
        }}
    }}
    fn write_vectored(&mut self, bufs: &[&[u8]]) Result<usize, Error> {{
        let mut total: usize = 0usize
        let mut i: usize = 0usize
        while i < bufs.len {{
            let r = self.write_all(bufs[i])
            match r {{
                Result::Ok(_x) => {{ total = total + bufs[i].len }}
                Result::Err(e) => {{ return Result::Err(e) }}
            }}
            i = i + 1usize
        }}
        return Result::Ok(total)
    }}
    fn flush(&mut self) Result<(), Error> {{
        return std::io::ok_result()
    }}
}}
fn writev_generic<W: Write>(w: &mut W, bufs: &[&[u8]]) Result<usize, Error> {{
    return w.write_vectored(bufs)
}}
fn main() i64 {{
    let a: [u8; 2] = [104u8, 105u8]
    let b: [u8; 1] = [33u8]
    let bufs: [&[u8]; 2] = [&a, &b]
    let mut acc = Acc(0i64)
    let r = writev_generic(&mut acc, &bufs)
    match r {{
        Result::Ok(n) => {{ if n != 3usize {{ return 1i64 }} }}
        Result::Err(_e) => {{ return 2i64 }}
    }}
    if acc.total != 3i64 {{ return 3i64 }}
    let fl = acc.flush()
    match fl {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 4i64 }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "自定义 writer 程序应 exit 0：{out}{err}");
}

/// 2027-01-03 GL-11c R12：`io::Write` 默认方法——自定义 writer 只实现必需方法
/// `write`，`write_all`（逐字节默认）、`write_vectored`、`flush` 均由默认方法继承。
#[test]
fn host_std_io_write_trait_default_methods() {
    let home = prepare("home_io_write_defaults");
    let dir = prepare("io_write_defaults");
    let src = format!(
        r#"{HDR}use std::io::Write
use std::io::Error
struct Acc {{ total: i64 }}
impl Write for Acc {{
    fn write(&mut self, data: &[u8]) Result<usize, Error> {{
        self.total = self.total + data.len as i64
        return Result::Ok(data.len)
    }}
}}
struct Stuck {{ }}
impl Write for Stuck {{
    fn write(&mut self, data: &[u8]) Result<usize, Error> {{
        let _ = data
        return Result::Ok(0usize)
    }}
}}
fn main() i64 {{
    let a: [u8; 2] = [104u8, 105u8]
    let b: [u8; 1] = [33u8]
    let bufs: [&[u8]; 2] = [&a, &b]
    let mut acc = Acc(0i64)
    let r = acc.write_all(&a)
    match r {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 1i64 }}
    }}
    if acc.total != 2i64 {{ return 2i64 }}
    let r2 = acc.write_vectored(&bufs)
    match r2 {{
        Result::Ok(n) => {{ if n != 3usize {{ return 3i64 }} }}
        Result::Err(_e) => {{ return 4i64 }}
    }}
    if acc.total != 5i64 {{ return 5i64 }}
    let fl = acc.flush()
    match fl {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 6i64 }}
    }}
    let mut st = Stuck()
    let z = st.write_all(&a)
    match z {{
        Result::Ok(_x) => {{ return 7i64 }}
        Result::Err(_e) => {{}}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "默认 Write 方法程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R12：`BufWriter::with_capacity(cap, inner)`——缓冲达到 cap 时
/// write 自动 flush（buffered 归零）；cap=0 保持无界（由 new 使用，既有测试覆盖）。
#[test]
fn host_std_io_bufwriter_capacity_flush() {
    let home = prepare("home_io_bufwriter_capacity");
    let dir = prepare("io_bufwriter_capacity");
    let path = dir.join("capacity.txt");
    let man_path = path.display().to_string().replace('\\', "/");
    let src = format!(
        r#"{HDR}use std::io::Write
use std::io::Error
use std::io::BufWriter
use std::fs::File
fn write_all_generic<W: Write>(w: &mut W, data: &[u8]) Result<(), Error> {{
    return w.write_all(data)
}}
fn main() i64 {{
    let c = std::fs::create("{man_path}")
    let f: File = match c {{
        Option::Some(x) => x,
        Option::None => {{ return 1i64 }}
    }}
    {{
        let mut bw = BufWriter::with_capacity(4usize, f)
        if bw.capacity() < 4usize {{ return 10i64 }}
        let d1: [u8; 3] = [97u8, 98u8, 99u8]
        let r1 = write_all_generic(&mut bw, &d1)
        match r1 {{
            Result::Ok(_x) => {{}}
            Result::Err(_e) => {{ return 2i64 }}
        }}
        if bw.buffered() != 3usize {{ return 3i64 }}
        let d2: [u8; 3] = [100u8, 101u8, 102u8]
        let r2 = write_all_generic(&mut bw, &d2)
        match r2 {{
            Result::Ok(_x) => {{}}
            Result::Err(_e) => {{ return 4i64 }}
        }}
        if bw.buffered() != 0usize {{ return 5i64 }}
        let d3: [u8; 2] = [33u8, 33u8]
        let r3 = write_all_generic(&mut bw, &d3)
        match r3 {{
            Result::Ok(_x) => {{}}
            Result::Err(_e) => {{ return 6i64 }}
        }}
        if bw.buffered() != 2usize {{ return 7i64 }}
    }}
    let rr = std::fs::read_to_string("{man_path}")
    match rr {{
        Option::Some(t) => {{
            if !string_eq_str(t, "abcdef!!") {{ return 8i64 }}
        }}
        Option::None => {{ return 9i64 }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "BufWriter capacity 程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R12：`BufWriter::new(stdout())` 无类型标注构造——mono 从
/// `stdout()` 推断 i64，实例化 `BufWriter<i64>`；泛型 write_all/flush 输出到真实 stdout。
#[test]
fn host_std_io_bufwriter_over_stdout_inferred() {
    let home = prepare("home_io_bufwriter_stdout");
    let dir = prepare("io_bufwriter_stdout");
    let src = format!(
        r#"{HDR}use std::io::Write
use std::io::Error
use std::io::BufWriter
use std::io::stdout
fn write_all_generic<W: Write>(w: &mut W, data: &[u8]) Result<(), Error> {{
    return w.write_all(data)
}}
fn flush_generic<W: Write>(w: &mut W) Result<(), Error> {{
    return w.flush()
}}
fn main() i64 {{
    let mut bw = BufWriter::new(stdout())
    let d: [u8; 8] = [98u8, 117u8, 102u8, 45u8, 111u8, 117u8, 116u8, 10u8]
    let r = write_all_generic(&mut bw, &d)
    match r {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 1i64 }}
    }}
    if bw.buffered() != 8usize {{ return 2i64 }}
    let fl = flush_generic(&mut bw)
    match fl {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 3i64 }}
    }}
    if bw.buffered() != 0usize {{ return 4i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "BufWriter<stdout> 程序应 exit 0：{out}{err}");
    assert!(out.contains("buf-out"), "stdout 应含 buf-out：{out}");
}

/// 2027-01-02 GL-11c R12：mono 推断 `layout_new`/`layout_try_new` 返回类型；
/// 经泛型 `id<T>` 传回后字段与 Result 匹配仍正确。
#[test]
fn host_std_alloc_layout_builtin_inference() {
    let home = prepare("home_layout_infer");
    let dir = prepare("layout_infer");
    let src = format!(
        r#"{HDR}use std::alloc::AllocError
fn id<T>(x: T) T {{
    return x
}}
fn main() i64 {{
    let l = std::alloc::layout_new(8usize, 8usize)
    let l2 = id(l)
    if l2.size != 8usize {{ return 1i64 }}
    if l2.align != 8usize {{ return 2i64 }}
    let r = std::alloc::layout_try_new(8usize, 8usize)
    let r2 = id(r)
    match r2 {{
        Result::Ok(l3) => {{
            if l3.size != 8usize {{ return 3i64 }}
            if l3.align != 8usize {{ return 4i64 }}
        }}
        Result::Err(_e) => {{ return 5i64 }}
    }}
    let bad = std::alloc::layout_try_new(8usize, 3usize)
    let bad2 = id(bad)
    match bad2 {{
        Result::Ok(_l) => {{ return 6i64 }}
        Result::Err(e) => {{
            if e != AllocError::InvalidLayout {{ return 7i64 }}
        }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Layout 泛型推断程序应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R12：`BufWriter::flush` 失败时保留缓冲——内层 String 拒绝非法
/// UTF-8，flush 返回 Err 且 buffered 计数不变，追加的字节也仍在缓冲中。
#[test]
fn host_std_io_bufwriter_flush_failure_retains_buffer() {
    let home = prepare("home_bufwriter_flush_fail");
    let dir = prepare("bufwriter_flush_fail");
    let src = format!(
        r#"{HDR}use std::io::Write
use std::io::Error
use std::io::BufWriter
fn write_all_generic<W: Write>(w: &mut W, data: &[u8]) Result<(), Error> {{
    return w.write_all(data)
}}
fn main() i64 {{
    let inner = String::from("ok")
    let mut bw: BufWriter<String> = BufWriter::new(inner)
    let bad: [u8; 1] = [255u8]
    let r1 = write_all_generic(&mut bw, &bad)
    match r1 {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 1i64 }}
    }}
    if bw.buffered() != 1usize {{ return 2i64 }}
    let f1 = bw.flush()
    match f1 {{
        Result::Ok(_x) => {{ return 3i64 }}
        Result::Err(_e) => {{}}
    }}
    if bw.buffered() != 1usize {{ return 4i64 }}
    let good: [u8; 1] = [65u8]
    let r2 = write_all_generic(&mut bw, &good)
    match r2 {{
        Result::Ok(_x) => {{}}
        Result::Err(_e) => {{ return 5i64 }}
    }}
    if bw.buffered() != 2usize {{ return 6i64 }}
    let f2 = bw.flush()
    match f2 {{
        Result::Ok(_x) => {{ return 7i64 }}
        Result::Err(_e) => {{}}
    }}
    if bw.buffered() != 2usize {{ return 8i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "BufWriter flush 失败测试应 exit 0：{out}{err}");
}

/// 2027-01-02 GL-11c R12：`str_from_utf8(bytes: &[u8]) -> Option<&str>`——不分配、
/// 严格 UTF-8 校验；合法返回借用视图（ASCII/emoji/空串），非法返回 None。
#[test]
fn str_from_utf8_run_and_freestanding_check() {
    let home = prepare("home_str_from_utf8");
    let dir = prepare("str_from_utf8");
    let src = format!(
        r#"{HDR}fn main() i64 {{
    let a: [u8; 2] = [104u8, 105u8]
    match str_from_utf8(&a) {{
        Option::Some(s) => {{
            if !str_eq(s, "hi") {{ return 1i64 }}
        }}
        Option::None => {{ return 2i64 }}
    }}
    let bad: [u8; 2] = [195u8, 40u8]
    match str_from_utf8(&bad) {{
        Option::Some(_s) => {{ return 3i64 }}
        Option::None => {{}}
    }}
    let empty: [u8; 0] = []
    match str_from_utf8(&empty) {{
        Option::Some(s) => {{
            if !str_eq(s, "") {{ return 4i64 }}
        }}
        Option::None => {{ return 5i64 }}
    }}
    let u: [u8; 4] = [240u8, 159u8, 152u8, 128u8]
    match str_from_utf8(&u) {{
        Option::Some(s) => {{
            if !str_eq(s, "😀") {{ return 6i64 }}
        }}
        Option::None => {{ return 7i64 }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "str_from_utf8 程序应 exit 0：{out}{err}");
    let (c2, out2, err2) = run_env(&home, &["--check", "--freestanding", &sp], &[]);
    assert_eq!(
        c2,
        Some(0),
        "str_from_utf8 应可在 freestanding 检查：{out2}{err2}"
    );
}

/// 2027-01-03 GL-11c R12：trait 方法 `unsafe fn` 标记与 impl 一致性——
/// `GlobalAlloc` 要求 unsafe fn，安全 fn 实现应报 `E-TYPE-MISMATCH`。
#[test]
fn allocator_trait_unsafe_fn_impl_mismatch() {
    let home = prepare("home_unsafe_impl_mismatch");
    let dir = prepare("unsafe_impl_mismatch");
    let body = r#"use std::alloc::GlobalAlloc
use std::alloc::Layout
struct B { x: i64 }
impl GlobalAlloc for B {
    fn alloc(&self, layout: Layout) *mut u8 {
        let _ = layout.size
        let _ = layout.align
        return 0usize as *mut u8
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let _ = ptr
        let _ = layout.size
        let _ = layout.align
    }
}
fn main() i64 { return 0i64 }
"#;
    let src = format!("{HDR}{body}");
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--check", &sp], &[]);
    assert_eq!(c, Some(1), "unsafe 标记不一致应编译失败：{out}{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH") && err.contains("unsafe 标记"),
        "应报 unsafe 标记不一致：{out}{err}"
    );
}

/// 2027-01-03 GL-11c R12：安全上下文调用 `unsafe fn`（直接函数与 trait 方法）→
/// `E-UNSAFE-REQUIRED`。
#[test]
fn unsafe_fn_call_requires_unsafe_context() {
    let home = prepare("home_unsafe_call");
    let dir = prepare("unsafe_call");
    let direct_body = r#"unsafe fn danger() i64 {
    return 7i64
}
fn main() i64 {
    let v = danger()
    let _ = v
    return 0i64
}
"#;
    let direct_src = format!("{HDR}{direct_body}");
    let p1 = dir.join("direct.man");
    std::fs::write(&p1, direct_src).expect("写源码");
    let sp1 = p1.to_str().expect("utf8").to_string();
    let (c1, out1, err1) = run_env(&home, &["--check", &sp1], &[]);
    assert_eq!(c1, Some(1), "直接调用 unsafe fn 应被拒：{out1}{err1}");
    assert!(
        err1.contains("E-UNSAFE-REQUIRED"),
        "直接调用应报 E-UNSAFE-REQUIRED：{out1}{err1}"
    );

    let trait_body = r#"use std::alloc::Allocator
use std::alloc::Region
use std::alloc::Layout
fn main() i64 {
    let mut base: *mut u8 = 0i64 as *mut u8
    let mut r: Region = std::alloc::region_new(base, 64usize)
    let l = std::alloc::layout_new(8usize, 8usize)
    let _p = r.alloc(l)
    return 0i64
}
"#;
    let trait_src = format!("{HDR}{trait_body}");
    let p2 = dir.join("trait_call.man");
    std::fs::write(&p2, trait_src).expect("写源码");
    let sp2 = p2.to_str().expect("utf8").to_string();
    let (c2, out2, err2) = run_env(&home, &["--check", &sp2], &[]);
    assert_eq!(c2, Some(1), "trait unsafe 方法调用应被拒：{out2}{err2}");
    assert!(
        err2.contains("E-UNSAFE-REQUIRED"),
        "trait 方法调用应报 E-UNSAFE-REQUIRED：{out2}{err2}"
    );
}

/// 2027-01-03 GL-11c R12：函数指针类型携带 unsafe 标记——`unsafe fn` 只能赋给
/// `unsafe fn()` 指针；安全上下文经该指针调用报 `E-UNSAFE-REQUIRED`，unsafe 块内可调用。
#[test]
fn function_pointer_unsafe_marker_enforced() {
    let home = prepare("home_fnptr_unsafe");
    let dir = prepare("fnptr_unsafe");
    let ok_body = r#"unsafe fn danger() i64 {
    return 7i64
}
fn main() i64 {
    let f: unsafe fn() -> i64 = danger
    let mut v: i64 = 0i64
    unsafe {
        v = f()
    }
    if v != 7i64 { return 1i64 }
    return 0i64
}
"#;
    let p_ok = dir.join("ok.man");
    std::fs::write(&p_ok, format!("{HDR}{ok_body}")).expect("写源码");
    let sp_ok = p_ok.to_str().expect("utf8").to_string();
    let (c_ok, out_ok, err_ok) = run_env(&home, &["--run", &sp_ok], &[]);
    assert_eq!(
        c_ok,
        Some(0),
        "unsafe fn 指针正例应 exit 0：{out_ok}{err_ok}"
    );

    let bad_body = r#"unsafe fn danger() i64 {
    return 7i64
}
fn main() i64 {
    let f: unsafe fn() -> i64 = danger
    let v = f()
    let _ = v
    return 0i64
}
"#;
    let p_bad = dir.join("bad.man");
    std::fs::write(&p_bad, format!("{HDR}{bad_body}")).expect("写源码");
    let sp_bad = p_bad.to_str().expect("utf8").to_string();
    let (c_bad, out_bad, err_bad) = run_env(&home, &["--check", &sp_bad], &[]);
    assert_eq!(
        c_bad,
        Some(1),
        "安全上下文调用 unsafe fn 指针应被拒：{out_bad}{err_bad}"
    );
    assert!(
        err_bad.contains("E-UNSAFE-REQUIRED"),
        "应报 E-UNSAFE-REQUIRED：{out_bad}{err_bad}"
    );

    let mismatch_body = r#"unsafe fn danger() i64 {
    return 7i64
}
fn main() i64 {
    let f: fn() -> i64 = danger
    let _ = f
    return 0i64
}
"#;
    let p_mis = dir.join("mismatch.man");
    std::fs::write(&p_mis, format!("{HDR}{mismatch_body}")).expect("写源码");
    let sp_mis = p_mis.to_str().expect("utf8").to_string();
    let (c_mis, out_mis, err_mis) = run_env(&home, &["--check", &sp_mis], &[]);
    assert_eq!(
        c_mis,
        Some(1),
        "unsafe fn 赋给安全 fn 指针应被拒：{out_mis}{err_mis}"
    );
    assert!(
        err_mis.contains("E-TYPE-MISMATCH"),
        "应报 E-TYPE-MISMATCH：{out_mis}{err_mis}"
    );
}

/// 2027-01-03 GL-11c R12：trait 默认方法 v1——非泛型 trait 的默认方法由 AST 展开
/// 注入缺少同名方法的 impl；显式 override 优先；仍缺失的必需方法报
/// `E-TRAIT-METHOD-MISSING`。
#[test]
fn trait_default_methods_expanded_into_impls() {
    let home = prepare("home_trait_defaults");
    let dir = prepare("trait_defaults");
    let ok_body = r#"trait Greet {
    fn name(&self) i64
    fn twice(&self) i64 {
        return self.name() * 2i64
    }
    fn add(&self, n: i64) i64 {
        return self.name() + n
    }
    fn quad(&self) i64 {
        return self.twice() * 2i64
    }
}
struct A {
    v: i64,
}
struct B {
    v: i64,
}
struct Wrap<T> {
    v: T,
}
impl Greet for A {
    fn name(&self) i64 {
        return self.v
    }
}
impl Greet for B {
    fn name(&self) i64 {
        return self.v
    }
    fn twice(&self) i64 {
        return self.v + 100i64
    }
}
impl<T> Greet for Wrap<T> {
    fn name(&self) i64 {
        return 9i64
    }
}
fn total(d: &dyn Greet) i64 {
    return d.twice()
}
fn main() i64 {
    let a: A = A(5i64)
    let b: B = B(7i64)
    if a.twice() != 10i64 { return 1i64 }
    if a.add(3i64) != 8i64 { return 2i64 }
    if b.twice() != 107i64 { return 3i64 }
    if b.add(3i64) != 10i64 { return 4i64 }
    if a.quad() != 20i64 { return 5i64 }
    if b.quad() != 214i64 { return 6i64 }
    let w: Wrap<i64> = Wrap(1i64)
    if w.twice() != 18i64 { return 7i64 }
    let d: &dyn Greet = &a as &dyn Greet
    if total(d) != 10i64 { return 8i64 }
    return 0i64
}
"#;
    let p_ok = dir.join("ok.man");
    std::fs::write(&p_ok, format!("{HDR}{ok_body}")).expect("写源码");
    let sp_ok = p_ok.to_str().expect("utf8").to_string();
    let (c_ok, out_ok, err_ok) = run_env(&home, &["--run", &sp_ok], &[]);
    assert_eq!(
        c_ok,
        Some(0),
        "默认方法与 override 正例应 exit 0：{out_ok}{err_ok}"
    );

    let bad_body = r#"trait Greet {
    fn name(&self) i64
    fn twice(&self) i64 {
        return self.name() * 2i64
    }
}
struct C {
    v: i64,
}
impl Greet for C {
    fn twice(&self) i64 {
        return self.v
    }
}
fn main() i64 {
    return 0i64
}
"#;
    let p_bad = dir.join("bad.man");
    std::fs::write(&p_bad, format!("{HDR}{bad_body}")).expect("写源码");
    let sp_bad = p_bad.to_str().expect("utf8").to_string();
    let (c_bad, out_bad, err_bad) = run_env(&home, &["--check", &sp_bad], &[]);
    assert_eq!(c_bad, Some(1), "缺必需方法应被拒：{out_bad}{err_bad}");
    assert!(
        err_bad.contains("E-TRAIT-METHOD-MISSING") && err_bad.contains("name"),
        "应报 E-TRAIT-METHOD-MISSING 指出 name：{out_bad}{err_bad}"
    );
}

/// 2027-01-03 GL-11c R12：泛型 trait 默认方法——mono 在实例化时按 trait 形参→实参
/// 替换并注入缺失方法（具体 impl 与泛型 impl 模板两路）；显式 override 优先；默认
/// 方法体内使用 trait 类型参数（`let x: T`）也应被正确替换。
#[test]
fn generic_trait_default_methods_instantiate() {
    let home = prepare("home_generic_trait_defaults");
    let dir = prepare("generic_trait_defaults");
    let ok_body = r#"trait Show<T> {
    fn get(&self) i64
    fn show(&self) T
    fn doubled(&self) i64 {
        return self.get() * 2i64
    }
    fn wrapped(&self) T {
        let x: T = self.show()
        return x
    }
}
struct Leaf {
    v: i64,
}
struct Wrap<U> {
    v: U,
}
struct Override {
    v: i64,
}
impl Show<i64> for Leaf {
    fn get(&self) i64 {
        return self.v
    }
    fn show(&self) i64 {
        return self.v
    }
}
impl<U> Show<U> for Wrap<U> {
    fn get(&self) i64 {
        return 7i64
    }
    fn show(&self) U {
        return self.v
    }
}
impl Show<i64> for Override {
    fn get(&self) i64 {
        return self.v
    }
    fn show(&self) i64 {
        return self.v
    }
    fn doubled(&self) i64 {
        return self.v + 100i64
    }
}
trait Scale<const K: usize> {
    fn base(&self) usize
    fn scaled(&self) usize {
        return self.base() * K
    }
}
struct S {
    v: usize,
}
impl Scale<3> for S {
    fn base(&self) usize {
        return self.v
    }
}
fn main() i64 {
    let l: Leaf = Leaf(5i64)
    if l.doubled() != 10i64 { return 1i64 }
    if l.wrapped() != 5i64 { return 2i64 }
    let w: Wrap<i64> = Wrap(8i64)
    if w.doubled() != 14i64 { return 3i64 }
    if w.wrapped() != 8i64 { return 4i64 }
    let o: Override = Override(6i64)
    if o.doubled() != 106i64 { return 5i64 }
    let s: S = S(4usize)
    if s.scaled() != 12usize { return 6i64 }
    return 0i64
}
"#;
    let p_ok = dir.join("ok.man");
    std::fs::write(&p_ok, format!("{HDR}{ok_body}")).expect("写源码");
    let sp_ok = p_ok.to_str().expect("utf8").to_string();
    let (c_ok, out_ok, err_ok) = run_env(&home, &["--run", &sp_ok], &[]);
    assert_eq!(
        c_ok,
        Some(0),
        "泛型 trait 默认方法正例应 exit 0：{out_ok}{err_ok}"
    );

    let bad_body = r#"trait Show<T> {
    fn get(&self) i64
    fn show(&self) T
    fn doubled(&self) i64 {
        return self.get() * 2i64
    }
}
struct BadWrap<U> {
    v: U,
}
impl<U> Show<U> for BadWrap<U> {
    fn show(&self) U {
        return self.v
    }
}
fn main() i64 {
    return 0i64
}
"#;
    let p_bad = dir.join("bad.man");
    std::fs::write(&p_bad, format!("{HDR}{bad_body}")).expect("写源码");
    let sp_bad = p_bad.to_str().expect("utf8").to_string();
    let (c_bad, out_bad, err_bad) = run_env(&home, &["--check", &sp_bad], &[]);
    assert_eq!(c_bad, Some(1), "缺必需方法应被拒：{out_bad}{err_bad}");
    assert!(
        err_bad.contains("E-TRAIT-METHOD-MISSING") && err_bad.contains("get"),
        "应报 E-TRAIT-METHOD-MISSING 指出 get：{out_bad}{err_bad}"
    );
}

/// 2027-01-03 GL-11c R13：`std::cell::{Cell, RefCell}` v1 内部可变性——Cell 提供 Copy 值
/// get/set/replace；RefCell 通过作用域回调 `borrow`/`borrow_mut` 做运行期借用检查，冲突返回 None；
/// v1 无生命周期，不暴露可逃逸的 guard/引用。
#[test]
fn std_cell_and_refcell_interior_mutability() {
    let home = prepare("home_cell_refcell");
    let dir = prepare("cell_refcell");
    let src = format!(
        r#"{HDR}use std::cell::Cell
use std::cell::RefCell
fn read_i64(x: &i64, rc: &RefCell<i64>) i64 {{
    let _ = rc
    return *x
}}
fn read_nested(x: &i64, rc: &RefCell<i64>) i64 {{
    let nested = rc.borrow::<i64>(read_i64)
    match nested {{
        Option::Some(v) => {{ if v != *x {{ return -1i64 }} }}
        Option::None => {{ return -2i64 }}
    }}
    return *x
}}
fn deny_mut(x: &i64, rc: &RefCell<i64>) bool {{
    let bad = rc.borrow_mut::<i64>(try_mut)
    match bad {{
        Option::Some(_v) => {{ return false }}
        Option::None => {{}}
    }}
    return *x == 10i64
}}
fn try_mut(x: &mut i64, rc: &RefCell<i64>) i64 {{
    let _ = rc
    *x = *x + 1i64
    return *x
}}
fn deny_shared_on_mut(_x: &mut i64, rc: &RefCell<i64>) bool {{
    let bad = rc.borrow::<i64>(read_i64)
    match bad {{
        Option::Some(_v) => {{ return false }}
        Option::None => {{}}
    }}
    return true
}}
fn hold_shared(rc: &RefCell<i64>) bool {{
    let r = rc.borrow::<bool>(deny_mut)
    match r {{
        Option::Some(ok) => {{ return ok }}
        Option::None => {{ return false }}
    }}
}}
fn main() i64 {{
    let c = Cell::new(1i64)
    c.set(5i64)
    if c.get() != 5i64 {{ return 1i64 }}
    if c.replace(7i64) != 5i64 {{ return 2i64 }}
    if c.get() != 7i64 {{ return 3i64 }}
    let rc = RefCell::new(10i64)
    if !hold_shared(&rc) {{ return 4i64 }}
    let r = rc.borrow::<i64>(read_nested)
    match r {{
        Option::Some(v) => {{ if v != 10i64 {{ return 5i64 }} }}
        Option::None => {{ return 6i64 }}
    }}
    let m = rc.borrow_mut::<bool>(deny_shared_on_mut)
    match m {{
        Option::Some(ok) => {{ if !ok {{ return 7i64 }} }}
        Option::None => {{ return 8i64 }}
    }}
    let u = rc.borrow_mut::<i64>(try_mut)
    match u {{
        Option::Some(v) => {{ if v != 11i64 {{ return 9i64 }} }}
        Option::None => {{ return 10i64 }}
    }}
    let r2 = rc.borrow::<i64>(read_i64)
    match r2 {{
        Option::Some(v) => {{ if v != 11i64 {{ return 11i64 }} }}
        Option::None => {{ return 12i64 }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Cell/RefCell 程序应 exit 0：{out}{err}");
    let (c2, out2, err2) = run_env(&home, &["--check", "--freestanding", &sp], &[]);
    assert_eq!(
        c2,
        Some(0),
        "Cell/RefCell 应可在 freestanding 检查：{out2}{err2}"
    );
    let bad = format!(
        r#"{HDR}use std::cell::Cell
static C: Cell<i64> = Cell(1i64)
fn main() i64 {{
    return 0i64
}}
"#
    );
    let p_bad = dir.join("bad_static.man");
    std::fs::write(&p_bad, bad).expect("写源码");
    let sp_bad = p_bad.to_str().expect("utf8").to_string();
    let (c3, out3, err3) = run_env(&home, &["--check", &sp_bad], &[]);
    assert_eq!(c3, Some(1), "static Cell 应被拒：{out3}{err3}");
    assert!(
        err3.contains("E-STATIC-NOT-SYNC"),
        "static Cell 应报 E-STATIC-NOT-SYNC：{out3}{err3}"
    );
}

/// 2027-01-03 GL-11c R13：`std::mem::{ManuallyDrop, forget}` 显式泄漏——ManuallyDrop
/// 包装不运行内部值的 Drop；`into_inner` 恢复所有权后正常析构；unsafe `forget` 永久泄漏。
#[test]
fn std_mem_manually_drop_and_forget() {
    let home = prepare("home_manually_drop");
    let dir = prepare("manually_drop");
    let src = format!(
        r#"{HDR}use std::mem::ManuallyDrop
use std::mem::forget
static mut DROPS: AtomicU64 = 0
struct T {{
    v: i64,
}}
impl Drop for T {{
    fn drop(&mut self) {{
        unsafe {{ let _ = atomic_fetch_add_u64(DROPS, 1u64, 4u32) }}
    }}
}}
fn baseline() {{
    let t: T = T(1i64)
    let _ = t.v
}}
fn leak_wrapper() {{
    let m: ManuallyDrop<T> = ManuallyDrop::new(T(2i64))
    let _ = m
}}
fn recover() {{
    let m: ManuallyDrop<T> = ManuallyDrop::new(T(3i64))
    let t: T = ManuallyDrop::into_inner(m)
    let _ = t.v
}}
fn leak_forget() {{
    unsafe {{ forget(T(4i64)) }}
}}
fn main() i64 {{
    let mut a: u64 = 0u64
    unsafe {{ a = atomic_load_u64(DROPS, 4u32) }}
    if a != 0u64 {{ return 1i64 }}
    baseline()
    let mut b: u64 = 0u64
    unsafe {{ b = atomic_load_u64(DROPS, 4u32) }}
    if b != 1u64 {{ return 2i64 }}
    leak_wrapper()
    let mut c: u64 = 0u64
    unsafe {{ c = atomic_load_u64(DROPS, 4u32) }}
    if c != 1u64 {{ return 3i64 }}
    recover()
    let mut d: u64 = 0u64
    unsafe {{ d = atomic_load_u64(DROPS, 4u32) }}
    if d != 2u64 {{ return 4i64 }}
    leak_forget()
    let mut e: u64 = 0u64
    unsafe {{ e = atomic_load_u64(DROPS, 4u32) }}
    if e != 2u64 {{ return 5i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "ManuallyDrop 程序应 exit 0：{out}{err}");
    let (c2, out2, err2) = run_env(&home, &["--check", "--freestanding", &sp], &[]);
    assert_eq!(
        c2,
        Some(0),
        "ManuallyDrop/forget 应可在 freestanding 检查：{out2}{err2}"
    );
    let bad = format!(
        r#"{HDR}use std::mem::forget
fn main() i64 {{
    forget(1i64)
    return 0i64
}}
"#
    );
    let p_bad = dir.join("bad_forget.man");
    std::fs::write(&p_bad, bad).expect("写源码");
    let sp_bad = p_bad.to_str().expect("utf8").to_string();
    let (c3, out3, err3) = run_env(&home, &["--check", &sp_bad], &[]);
    assert_eq!(c3, Some(1), "安全上下文调用 forget 应被拒：{out3}{err3}");
    assert!(
        err3.contains("E-UNSAFE-REQUIRED"),
        "forget 在安全上下文应报 E-UNSAFE-REQUIRED：{out3}{err3}"
    );
}

/// 2027-01-03 GL-11c R13：R-13.3.4-h `MaybeUninit<T>` v1——`new`/`uninit`（uninit 以
/// all-zero 位模式表示未初始化存储，仅可零化类型可用）/ unsafe `assume_init`（值接收者，
/// 调用者保证已初始化）；内部值不运行 Drop；`zeroed()` 为 unsafe 内建并由期望类型推断。
#[test]
fn std_mem_maybe_uninit_zeroable_and_assume_init() {
    let home = prepare("home_maybe_uninit");
    let dir = prepare("maybe_uninit");
    let src = format!(
        r#"{HDR}use std::mem::MaybeUninit
use std::mem::zeroed
static mut DROPS: AtomicU64 = 0
struct T {{
    v: i64,
}}
impl Drop for T {{
    fn drop(&mut self) {{
        unsafe {{ let _ = atomic_fetch_add_u64(DROPS, 1u64, 4u32) }}
    }}
}}
fn take(w: MaybeUninit<T>) T {{
    unsafe {{ return w.assume_init() }}
}}
fn baseline() {{
    let t: T = T(1i64)
    let _ = t.v
}}
fn wrap_only() {{
    let m: MaybeUninit<T> = MaybeUninit::new(T(2i64))
    let _ = m
}}
fn recover() {{
    let m: MaybeUninit<T> = MaybeUninit::new(T(3i64))
    let t: T = take(m)
    let _ = t.v
}}
fn main() i64 {{
    let m: MaybeUninit<i64> = MaybeUninit::uninit()
    let mut x: i64 = 99i64
    unsafe {{ x = m.assume_init() }}
    if x != 0i64 {{ return 1i64 }}
    let arr: MaybeUninit<[u8; 4]> = MaybeUninit::uninit()
    let mut a: [u8; 4] = [9u8; 4]
    unsafe {{ a = arr.assume_init() }}
    if a[0] != 0u8 {{ return 2i64 }}
    if a[3] != 0u8 {{ return 3i64 }}
    let mut z: u64 = 1u64
    unsafe {{ z = zeroed() }}
    if z != 0u64 {{ return 4i64 }}
    let mut a0: u64 = 0u64
    unsafe {{ a0 = atomic_load_u64(DROPS, 4u32) }}
    if a0 != 0u64 {{ return 5i64 }}
    baseline()
    let mut a1: u64 = 0u64
    unsafe {{ a1 = atomic_load_u64(DROPS, 4u32) }}
    if a1 != 1u64 {{ return 6i64 }}
    wrap_only()
    let mut a2: u64 = 0u64
    unsafe {{ a2 = atomic_load_u64(DROPS, 4u32) }}
    if a2 != 1u64 {{ return 7i64 }}
    recover()
    let mut a3: u64 = 0u64
    unsafe {{ a3 = atomic_load_u64(DROPS, 4u32) }}
    if a3 != 2u64 {{ return 8i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "MaybeUninit 程序应 exit 0：{out}{err}");
    let (c2, out2, err2) = run_env(&home, &["--check", "--freestanding", &sp], &[]);
    assert_eq!(
        c2,
        Some(0),
        "MaybeUninit 应可在 freestanding 检查：{out2}{err2}"
    );

    // 负例 1：安全上下文调用 unsafe `assume_init` → E-UNSAFE-REQUIRED。
    let bad_safe = format!(
        r#"{HDR}use std::mem::MaybeUninit
fn main() i64 {{
    let m: MaybeUninit<i64> = MaybeUninit::uninit()
    let x: i64 = m.assume_init()
    return 0i64
}}
"#
    );
    let p_safe = dir.join("bad_safe_assume_init.man");
    std::fs::write(&p_safe, bad_safe).expect("写源码");
    let sp_safe = p_safe.to_str().expect("utf8").to_string();
    let (c3, out3, err3) = run_env(&home, &["--check", &sp_safe], &[]);
    assert_eq!(c3, Some(1), "安全上下文 assume_init 应被拒：{out3}{err3}");
    assert!(
        err3.contains("E-UNSAFE-REQUIRED"),
        "assume_init 在安全上下文应报 E-UNSAFE-REQUIRED：{out3}{err3}"
    );

    // 负例 2：安全上下文调用 unsafe `zeroed` → E-UNSAFE-REQUIRED。
    let bad_zeroed = format!(
        r#"{HDR}fn main() i64 {{
    let x: i64 = zeroed()
    return 0i64
}}
"#
    );
    let p_zeroed = dir.join("bad_safe_zeroed.man");
    std::fs::write(&p_zeroed, bad_zeroed).expect("写源码");
    let sp_zeroed = p_zeroed.to_str().expect("utf8").to_string();
    let (c4, out4, err4) = run_env(&home, &["--check", &sp_zeroed], &[]);
    assert_eq!(c4, Some(1), "安全上下文 zeroed 应被拒：{out4}{err4}");
    assert!(
        err4.contains("E-UNSAFE-REQUIRED"),
        "zeroed 在安全上下文应报 E-UNSAFE-REQUIRED：{out4}{err4}"
    );

    // 负例 3：MaybeUninit<T> 与 T 类型不同 → 不能直接赋值（类型层表达未初始化）。
    let bad_type = format!(
        r#"{HDR}use std::mem::MaybeUninit
fn main() i64 {{
    let m: MaybeUninit<i64> = MaybeUninit::uninit()
    let x: i64 = m
    return 0i64
}}
"#
    );
    let p_type = dir.join("bad_type_confusion.man");
    std::fs::write(&p_type, bad_type).expect("写源码");
    let sp_type = p_type.to_str().expect("utf8").to_string();
    let (c5, out5, err5) = run_env(&home, &["--check", &sp_type], &[]);
    assert_eq!(c5, Some(1), "MaybeUninit 直接赋给 T 应被拒：{out5}{err5}");
    assert!(
        err5.contains("E-TYPE-MISMATCH"),
        "MaybeUninit<T> 与 T 类型不同应报 E-TYPE-MISMATCH：{out5}{err5}"
    );
}

/// 2027-01-03 GL-11c R13：`MaybeUninit<T>` 就地初始化——`write`（覆盖不析构旧值，旧值
/// 泄漏，与 Rust `MaybeUninit::write` 一致）、`as_mut_ptr`/`as_ptr`（unsafe 访问契约）。
#[test]
fn std_mem_maybe_uninit_write_and_pointers() {
    let home = prepare("home_maybe_uninit_write");
    let dir = prepare("maybe_uninit_write");
    let src = format!(
        r#"{HDR}use std::mem::MaybeUninit
static mut DROPS: AtomicU64 = 0
struct T {{
    v: i64,
}}
impl Drop for T {{
    fn drop(&mut self) {{
        unsafe {{ let _ = atomic_fetch_add_u64(DROPS, 1u64, 4u32) }}
    }}
}}
fn take(w: MaybeUninit<T>) T {{
    unsafe {{ return w.assume_init() }}
}}
fn write_twice() {{
    let mut m: MaybeUninit<T> = MaybeUninit::uninit()
    m.write(T(7i64))
    m.write(T(8i64))
    let t: T = take(m)
    let _ = t.v
}}
fn main() i64 {{
    let mut m: MaybeUninit<[u8; 4]> = MaybeUninit::uninit()
    m.write([1u8, 2u8, 3u8, 4u8])
    let mut a: [u8; 4] = [9u8; 4]
    unsafe {{ a = m.assume_init() }}
    if a[0] != 1u8 {{ return 1i64 }}
    if a[3] != 4u8 {{ return 2i64 }}
    let mut m2: MaybeUninit<[u8; 4]> = MaybeUninit::uninit()
    let p: *mut [u8; 4] = m2.as_mut_ptr()
    unsafe {{ *p = [5u8; 4] }}
    let mut a2: [u8; 4] = [9u8; 4]
    unsafe {{ a2 = m2.assume_init() }}
    if a2[1] != 5u8 {{ return 3i64 }}
    let mut m3: MaybeUninit<i64> = MaybeUninit::uninit()
    m3.write(42i64)
    let cp: *const i64 = m3.as_ptr()
    let mut rv: i64 = 0i64
    unsafe {{ rv = *cp }}
    if rv != 42i64 {{ return 4i64 }}
    let mut d0: u64 = 0u64
    unsafe {{ d0 = atomic_load_u64(DROPS, 4u32) }}
    if d0 != 0u64 {{ return 5i64 }}
    write_twice()
    let mut d1: u64 = 0u64
    unsafe {{ d1 = atomic_load_u64(DROPS, 4u32) }}
    if d1 != 1u64 {{ return 6i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "MaybeUninit write/指针程序应 exit 0：{out}{err}"
    );
    let (c2, out2, err2) = run_env(&home, &["--check", "--freestanding", &sp], &[]);
    assert_eq!(
        c2,
        Some(0),
        "MaybeUninit write/指针应可在 freestanding 检查：{out2}{err2}"
    );
    // 所有权类型（String）也可 MaybeUninit::new/write/assume_init（mono 会实例化
    // uninit 里的 zeroed；zeroed 为 unsafe，零位非法类型的有效性由 assume_init 契约负责）。
    let owned_src = format!(
        r#"{HDR}use std::mem::MaybeUninit
fn take_str(m: MaybeUninit<String>) String {{
    unsafe {{ return m.assume_init() }}
}}
fn main() i64 {{
    let mut m: MaybeUninit<String> = MaybeUninit::new(string_from("a"))
    m.write(string_from("bb"))
    let s: String = take_str(m)
    let n: usize = string_len(s)
    if n != 2usize {{ return 1i64 }}
    unsafe {{ string_free(s) }}
    return 0i64
}}
"#
    );
    let po = dir.join("owned.man");
    std::fs::write(&po, owned_src).expect("写源码");
    let spo = po.to_str().expect("utf8").to_string();
    let (c3, out3, err3) = run_env(&home, &["--run", &spo], &[]);
    assert_eq!(
        c3,
        Some(0),
        "MaybeUninit<String> 程序应 exit 0：{out3}{err3}"
    );
}

/// 2027-01-03 GL-11c R13：`std::rc::Rc<T>` 单线程引用计数 v1——共享堆块（RcBox）用
/// MaybeUninit<T> 槽位 + AtomicUsize 计数；new/clone/strong_count/with；最后一个引用释放时
/// 析构 T 并 free（Drop 计数证据）；Rc 非 Send/非 Sync（裸指针字段）。
#[test]
fn std_rc_reference_counting_v1() {
    let home = prepare("home_rc_v1");
    let dir = prepare("rc_v1");
    let src = format!(
        r#"{HDR}use std::rc::Rc
static mut DROPS: AtomicU64 = 0
struct T {{
    v: i64,
}}
impl Drop for T {{
    fn drop(&mut self) {{
        unsafe {{ let _ = atomic_fetch_add_u64(DROPS, 1u64, 4u32) }}
    }}
}}
fn read_v(t: &T) i64 {{ return t.v }}
fn read_i(v: &i64) i64 {{ return *v }}
fn slen(s: &String) usize {{ return string_len(s) }}
fn exercise() i64 {{
    let a: Rc<T> = Rc::new(T(5i64))
    if a.strong_count() != 1usize {{ return 1i64 }}
    let b: Rc<T> = a.clone()
    if a.strong_count() != 2usize {{ return 2i64 }}
    let v: i64 = a.with(read_v)
    if v != 5i64 {{ return 3i64 }}
    let v2: i64 = b.with(read_v)
    if v2 != 5i64 {{ return 4i64 }}
    drop(b)
    if a.strong_count() != 1usize {{ return 5i64 }}
    let mut d1: u64 = 0u64
    unsafe {{ d1 = atomic_load_u64(DROPS, 4u32) }}
    if d1 != 0u64 {{ return 6i64 }}
    return 0i64
}}
fn exercise_i64() i64 {{
    let a: Rc<i64> = Rc::new(7i64)
    let b: Rc<i64> = a.clone()
    if a.strong_count() != 2usize {{ return 1i64 }}
    let v: i64 = a.with(read_i)
    if v != 7i64 {{ return 2i64 }}
    drop(b)
    if a.strong_count() != 1usize {{ return 3i64 }}
    return 0i64
}}
fn exercise_string() i64 {{
    let a: Rc<String> = Rc::new(string_from("hello"))
    let b: Rc<String> = a.clone()
    if a.strong_count() != 2usize {{ return 1i64 }}
    let n: usize = a.with(slen)
    if n != 5usize {{ return 2i64 }}
    drop(b)
    if a.strong_count() != 1usize {{ return 3i64 }}
    return 0i64
}}
fn main() i64 {{
    let mut d0: u64 = 0u64
    unsafe {{ d0 = atomic_load_u64(DROPS, 4u32) }}
    if d0 != 0u64 {{ return 10i64 }}
    let r: i64 = exercise()
    if r != 0i64 {{ return 20i64 + r }}
    let mut d1: u64 = 0u64
    unsafe {{ d1 = atomic_load_u64(DROPS, 4u32) }}
    if d1 != 1u64 {{ return 30i64 }}
    let r2: i64 = exercise_i64()
    if r2 != 0i64 {{ return 40i64 + r2 }}
    let r3: i64 = exercise_string()
    if r3 != 0i64 {{ return 50i64 + r3 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Rc 程序应 exit 0：{out}{err}");

    // 负例 1：引用类型藏进 Rc → 借用逃逸（v1 无生命周期，函数不能返回含引用的类型）。
    let bad = format!(
        r#"{HDR}use std::rc::Rc
fn make() Rc<&i64> {{
    let x: i64 = 7i64
    return Rc::new(&x)
}}
fn main() i64 {{
    let r: Rc<&i64> = make()
    return 0i64
}}
"#
    );
    let pb = dir.join("bad_ref.man");
    std::fs::write(&pb, bad).expect("写源码");
    let spb = pb.to_str().expect("utf8").to_string();
    let (cb, outb, errb) = run_env(&home, &["--check", &spb], &[]);
    assert_eq!(cb, Some(1), "Rc<&i64> 借用逃逸应被拒：{outb}{errb}");
    assert!(
        errb.contains("E-BORROW-ESCAPE"),
        "Rc<&T> 应报 E-BORROW-ESCAPE：{outb}{errb}"
    );

    // 负例 2：freestanding 无分配器时使用 Rc::new → E-PLATFORM-NO-ALLOC（alloc/free 门）。
    let bad_free = format!(
        r#"{HDR}use std::rc::Rc
fn main() i64 {{
    let r: Rc<i64> = Rc::new(1i64)
    return 0i64
}}
"#
    );
    let pf = dir.join("bad_free.man");
    std::fs::write(&pf, bad_free).expect("写源码");
    let spf = pf.to_str().expect("utf8").to_string();
    let (cf, outf, errf) = run_env(&home, &["--check", "--freestanding", &spf], &[]);
    assert_eq!(
        cf,
        Some(1),
        "freestanding 下 Rc::new 应报无分配器：{outf}{errf}"
    );
    assert!(
        errf.contains("E-PLATFORM-NO-ALLOC"),
        "freestanding Rc::new 应报 E-PLATFORM-NO-ALLOC：{outf}{errf}"
    );
}

/// 2027-01-03 GL-11c R13：`std::sync::Arc<T>` 跨线程引用计数 v1——与 Rc 同构（RcBox 换
/// ArcBox、原子计数、最后一个引用析构 T 并 free）；Send/Sync 随 T: Send+Sync（l-types 特判）。
#[test]
fn std_arc_reference_counting_v1() {
    let home = prepare("home_arc_v1");
    let dir = prepare("arc_v1");
    let src = format!(
        r#"{HDR}use std::sync::Arc
static mut DROPS: AtomicU64 = 0
struct T {{
    v: i64,
}}
impl Drop for T {{
    fn drop(&mut self) {{
        unsafe {{ let _ = atomic_fetch_add_u64(DROPS, 1u64, 4u32) }}
    }}
}}
fn read_v(t: &T) i64 {{ return t.v }}
fn read_i(v: &i64) i64 {{ return *v }}
fn slen(s: &String) usize {{ return string_len(s) }}
fn exercise() i64 {{
    let a: Arc<T> = Arc::new(T(5i64))
    if a.strong_count() != 1usize {{ return 1i64 }}
    let b: Arc<T> = a.clone()
    if a.strong_count() != 2usize {{ return 2i64 }}
    let v: i64 = a.with(read_v)
    if v != 5i64 {{ return 3i64 }}
    let v2: i64 = b.with(read_v)
    if v2 != 5i64 {{ return 4i64 }}
    drop(b)
    if a.strong_count() != 1usize {{ return 5i64 }}
    let mut d1: u64 = 0u64
    unsafe {{ d1 = atomic_load_u64(DROPS, 4u32) }}
    if d1 != 0u64 {{ return 6i64 }}
    return 0i64
}}
fn exercise_i64() i64 {{
    let a: Arc<i64> = Arc::new(7i64)
    let b: Arc<i64> = a.clone()
    if a.strong_count() != 2usize {{ return 1i64 }}
    let v: i64 = a.with(read_i)
    if v != 7i64 {{ return 2i64 }}
    drop(b)
    if a.strong_count() != 1usize {{ return 3i64 }}
    return 0i64
}}
fn exercise_string() i64 {{
    let a: Arc<String> = Arc::new(string_from("hello"))
    let b: Arc<String> = a.clone()
    if a.strong_count() != 2usize {{ return 1i64 }}
    let n: usize = a.with(slen)
    if n != 5usize {{ return 2i64 }}
    drop(b)
    if a.strong_count() != 1usize {{ return 3i64 }}
    return 0i64
}}
fn main() i64 {{
    let r: i64 = exercise()
    if r != 0i64 {{ return 20i64 + r }}
    let mut d2: u64 = 0u64
    unsafe {{ d2 = atomic_load_u64(DROPS, 4u32) }}
    if d2 != 1u64 {{ return 30i64 }}
    let r2: i64 = exercise_i64()
    if r2 != 0i64 {{ return 40i64 + r2 }}
    let r3: i64 = exercise_string()
    if r3 != 0i64 {{ return 50i64 + r3 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Arc 程序应 exit 0：{out}{err}");

    // 负例 1：Arc<&i64> 借用逃逸。
    let bad = format!(
        r#"{HDR}use std::sync::Arc
fn make() Arc<&i64> {{
    let x: i64 = 7i64
    return Arc::new(&x)
}}
fn main() i64 {{
    let r: Arc<&i64> = make()
    return 0i64
}}
"#
    );
    let pb = dir.join("bad_ref.man");
    std::fs::write(&pb, bad).expect("写源码");
    let spb = pb.to_str().expect("utf8").to_string();
    let (cb, outb, errb) = run_env(&home, &["--check", &spb], &[]);
    assert_eq!(cb, Some(1), "Arc<&i64> 借用逃逸应被拒：{outb}{errb}");
    assert!(
        errb.contains("E-BORROW-ESCAPE"),
        "Arc<&T> 应报 E-BORROW-ESCAPE：{outb}{errb}"
    );

    // 负例 2：freestanding 无分配器时 Arc::new 报 E-PLATFORM-NO-ALLOC。
    let bad_free = format!(
        r#"{HDR}use std::sync::Arc
fn main() i64 {{
    let r: Arc<i64> = Arc::new(1i64)
    return 0i64
}}
"#
    );
    let pf = dir.join("bad_free.man");
    std::fs::write(&pf, bad_free).expect("写源码");
    let spf = pf.to_str().expect("utf8").to_string();
    let (cf, outf, errf) = run_env(&home, &["--check", "--freestanding", &spf], &[]);
    assert_eq!(
        cf,
        Some(1),
        "freestanding 下 Arc::new 应报无分配器：{outf}{errf}"
    );
    assert!(
        errf.contains("E-PLATFORM-NO-ALLOC"),
        "freestanding Arc::new 应报 E-PLATFORM-NO-ALLOC：{outf}{errf}"
    );
}

/// 2027-01-03 GL-11c R13：`RcWeak<T>`/`ArcWeak<T>` 弱引用 v1——`downgrade`/`upgrade`
/// （强计数 CAS 0→+1）、`strong_count`/`weak_count`；最后一个强引用析构 T、最后一个弱引用
/// 释放堆块（隐式弱计数模型）。
#[test]
fn std_weak_upgrade_and_counts_v1() {
    let home = prepare("home_weak_v1");
    let dir = prepare("weak_v1");
    let src = format!(
        r#"{HDR}use std::rc::Rc
use std::rc::RcWeak
use std::sync::Arc
use std::sync::ArcWeak
static mut DROPS: AtomicU64 = 0
struct T {{
    v: i64,
}}
impl Drop for T {{
    fn drop(&mut self) {{
        unsafe {{ let _ = atomic_fetch_add_u64(DROPS, 1u64, 4u32) }}
    }}
}}
fn rc_scope() i64 {{
    let a: Rc<T> = Rc::new(T(5i64))
    if a.weak_count() != 0usize {{ return 1i64 }}
    let w: RcWeak<T> = a.downgrade()
    if a.weak_count() != 1usize {{ return 2i64 }}
    let b: Rc<T> = a.clone()
    if a.strong_count() != 2usize {{ return 3i64 }}
    let up: Option<Rc<T>> = w.upgrade()
    match up {{
        Option::Some(c) => {{
            if c.strong_count() != 3usize {{ return 4i64 }}
            drop(c)
        }}
        Option::None => {{ return 5i64 }}
    }}
    drop(b)
    if a.strong_count() != 1usize {{ return 6i64 }}
    drop(a)
    let mut d: u64 = 0u64
    unsafe {{ d = atomic_load_u64(DROPS, 4u32) }}
    if d != 1u64 {{ return 7i64 }}
    if w.strong_count() != 0usize {{ return 8i64 }}
    if w.weak_count() != 1usize {{ return 9i64 }}
    let up2: Option<Rc<T>> = w.upgrade()
    match up2 {{
        Option::Some(_x) => {{ return 10i64 }}
        Option::None => {{}}
    }}
    return 0i64
}}
fn arc_scope() i64 {{
    let a: Arc<T> = Arc::new(T(7i64))
    if a.weak_count() != 0usize {{ return 1i64 }}
    let w: ArcWeak<T> = a.downgrade()
    if a.weak_count() != 1usize {{ return 2i64 }}
    let w2: ArcWeak<T> = a.downgrade()
    if a.weak_count() != 2usize {{ return 3i64 }}
    let b: Arc<T> = a.clone()
    if a.strong_count() != 2usize {{ return 4i64 }}
    let up: Option<Arc<T>> = w.upgrade()
    match up {{
        Option::Some(c) => {{
            if c.strong_count() != 3usize {{ return 5i64 }}
            drop(c)
        }}
        Option::None => {{ return 6i64 }}
    }}
    drop(b)
    drop(w2)
    if a.weak_count() != 1usize {{ return 7i64 }}
    drop(a)
    let mut d: u64 = 0u64
    unsafe {{ d = atomic_load_u64(DROPS, 4u32) }}
    if d != 2u64 {{ return 8i64 }}
    if w.strong_count() != 0usize {{ return 9i64 }}
    if w.weak_count() != 1usize {{ return 10i64 }}
    let up2: Option<Arc<T>> = w.upgrade()
    match up2 {{
        Option::Some(_x) => {{ return 11i64 }}
        Option::None => {{}}
    }}
    return 0i64
}}
fn main() i64 {{
    let r: i64 = rc_scope()
    if r != 0i64 {{ return 20i64 + r }}
    let mut d1: u64 = 0u64
    unsafe {{ d1 = atomic_load_u64(DROPS, 4u32) }}
    if d1 != 1u64 {{ return 30i64 }}
    let r2: i64 = arc_scope()
    if r2 != 0i64 {{ return 40i64 + r2 }}
    let mut d2: u64 = 0u64
    unsafe {{ d2 = atomic_load_u64(DROPS, 4u32) }}
    if d2 != 2u64 {{ return 50i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Weak 程序应 exit 0：{out}{err}");
}

/// 2027-01-03 GL-11c R12：hosted 默认 panic handler——无用户 `#[panic_handler]` 时
/// codegen 生成 `@l.panic` 定义（调用 CRT `abort()` 后 unreachable）；freestanding 仍报
/// `E-NO-PANIC-HANDLER`（13 章 R-13.3.6-c）。
#[test]
fn hosted_default_panic_handler_aborts() {
    let home = prepare("home_hosted_default_panic");
    let dir = prepare("hosted_default_panic");
    let ok_src = "fn main() i64 {\n    return 0i64\n}\n";
    let p_ok = dir.join("ok.man");
    std::fs::write(&p_ok, ok_src).expect("写源码");
    let sp_ok = p_ok.to_str().expect("utf8").to_string();
    let (c0, out0, err0) = run_env(&home, &["--run", &sp_ok], &[]);
    assert_eq!(
        c0,
        Some(0),
        "无 handler 的无 panic host 程序应 exit 0：{out0}{err0}"
    );

    let panic_src = "fn zero() i64 {\n    return 0i64\n}\nfn main() i64 {\n    let x: i64 = 10i64 / zero()\n    return x\n}\n";
    let p_panic = dir.join("panic.man");
    std::fs::write(&p_panic, panic_src).expect("写源码");
    let sp_panic = p_panic.to_str().expect("utf8").to_string();
    let (c1, out1, err1) = run_env(&home, &["--run", &sp_panic], &[]);
    assert_ne!(
        c1,
        Some(0),
        "hosted 默认 abort 的 panic 程序不应 exit 0：{out1}{err1}"
    );

    // IR 证据：无用户 handler 时定义 @l.panic 并调用 abort。
    let (c2, ir, err2) = run_env(&home, &["--emit-ir", &sp_panic], &[]);
    assert_eq!(c2, Some(0), "hosted 默认 panic 应可出 IR：{err2}");
    assert!(
        ir.contains("define void @l.panic() noreturn")
            && ir.contains("call void @abort()")
            && ir.contains("unreachable"),
        "默认 panic 的 IR 证据缺失：{ir}"
    );

    // hosted --check 不再报缺 handler。
    let (c3, out3, err3) = run_env(&home, &["--check", &sp_panic], &[]);
    assert_eq!(c3, Some(0), "hosted --check 不应报缺 handler：{out3}{err3}");

    // freestanding 仍报 E-NO-PANIC-HANDLER。
    let (c4, out4, err4) = run_env(&home, &["--check", "--freestanding", &sp_panic], &[]);
    assert_eq!(c4, Some(1), "freestanding 缺 handler 应被拒：{out4}{err4}");
    assert!(
        err4.contains("E-NO-PANIC-HANDLER"),
        "freestanding 应报 E-NO-PANIC-HANDLER：{out4}{err4}"
    );
}

/// 2027-01-03 GL-11c R12：`std::clone::Clone` 显式深拷贝 v1——导入时注入 trait 与标量/
/// String/Vec<i64>/Vec<u8>/Vec<String> 具体 impl；`x.clone()` 深拷贝独立（修改副本不影响原）。
#[test]
fn std_clone_trait_v1() {
    let home = prepare("home_clone_v1");
    let dir = prepare("clone_v1");
    let src = format!(
        r#"{HDR}use std::clone::Clone
use std::rc::Rc
use std::rc::RcWeak
use std::sync::Arc
use std::sync::ArcWeak
struct PairC {{
    a: i64,
    b: String,
}}
impl Clone for PairC {{
    fn clone(&self) PairC {{
        let bb: String = self.b.clone()
        let aa: i64 = self.a.clone()
        return PairC(aa, bb)
    }}
}}
struct NoCloneC {{
    v: i64,
}}
fn dup<T: Clone>(x: T) T {{
    return x.clone()
}}
fn main() i64 {{
    let x: i64 = 7i64
    let y: i64 = x.clone()
    if y != 7i64 {{ return 1i64 }}
    let ux: usize = 9usize
    let uy: usize = ux.clone()
    if uy != 9usize {{ return 2i64 }}
    let s1: String = string_from("hi")
    let mut s2: String = s1.clone()
    string_push_str(s2, "!")
    if string_len(s2) != 3usize {{ return 3i64 }}
    if string_len(s1) != 2usize {{ return 4i64 }}
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    vec_push(v, 2i64)
    let w: Vec<i64> = v.clone()
    vec_push(v, 3i64)
    if vec_len(w) != 2usize {{ return 5i64 }}
    if vec_len(v) != 3usize {{ return 6i64 }}
    if w[0] != 1i64 {{ return 7i64 }}
    let mut vs: Vec<String> = vec_new()
    vec_push(vs, string_from("a"))
    let ws: Vec<String> = vs.clone()
    vec_push(vs, string_from("b"))
    if vec_len(ws) != 1usize {{ return 8i64 }}
    let r0: &String = &ws[0]
    if string_len(r0) != 1usize {{ return 9i64 }}
    let mut vb: Vec<u8> = vec_new()
    vec_push(vb, 65u8)
    let wb: Vec<u8> = vb.clone()
    if vec_len(wb) != 1usize {{ return 10i64 }}
    let mut vp: Vec<PairC> = vec_new()
    vec_push(vp, PairC(1i64, string_from("x")))
    let wp: Vec<PairC> = vp.clone()
    vec_push(vp, PairC(2i64, string_from("y")))
    if vec_len(wp) != 1usize {{ return 11i64 }}
    let p0: &PairC = &wp[0]
    if p0.a != 1i64 {{ return 12i64 }}
    let pb: &String = &p0.b
    if string_len(pb) != 1usize {{ return 13i64 }}
    let mut vv: Vec<Vec<i64>> = vec_new()
    let row: Vec<i64> = vec_new()
    vec_push(vv, row)
    let wv: Vec<Vec<i64>> = vv.clone()
    if vec_len(wv) != 1usize {{ return 14i64 }}
    let bx: Box<String> = box_new(string_from("box"))
    let bxc: Box<String> = bx.clone()
    let bxv: String = box_take(bxc)
    if string_len(bxv) != 3usize {{ return 17i64 }}
    let oo: Option<String> = Option::Some(string_from("hi"))
    match &oo {{
        Option::Some(v) => {{
            if string_len(v) != 2usize {{ return 18i64 }}
        }}
        Option::None => {{ return 19i64 }}
    }}
    let oc: Option<String> = oo.clone()
    match oc {{
        Option::Some(v) => {{
            if string_len(v) != 2usize {{ return 20i64 }}
        }}
        Option::None => {{ return 21i64 }}
    }}
    let rr: Result<i64, String> = Result::Err(string_from("e"))
    let rc: Result<i64, String> = rr.clone()
    match rc {{
        Result::Ok(_v) => {{ return 22i64 }}
        Result::Err(e) => {{
            if string_len(e) != 1usize {{ return 23i64 }}
        }}
    }}
    let mut hm: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(hm, 1i64, 10i64)
    hashmap_insert(hm, 2i64, 20i64)
    let mut hc: HashMap<i64, i64> = hm.clone()
    hashmap_insert(hc, 3i64, 30i64)
    if hashmap_len(hc) != 3usize {{ return 24i64 }}
    if hashmap_len(hm) != 2usize {{ return 25i64 }}
    if hashmap_get(hc, 1i64) != 10i64 {{ return 26i64 }}
    if hashmap_get(hc, 3i64) != 30i64 {{ return 27i64 }}
    let r: Rc<String> = Rc::new(string_from("hi"))
    let r2: Rc<String> = dup(r)
    if r2.strong_count() != 1usize {{ return 28i64 }}
    let r3: Rc<String> = r2.clone()
    if r3.strong_count() != 2usize {{ return 29i64 }}
    if !r2.ptr_eq(&r3) {{ return 40i64 }}
    let rp1: Rc<i64> = Rc::new(1i64)
    let rp2: Rc<i64> = Rc::new(2i64)
    if rp1.ptr_eq(&rp2) {{ return 41i64 }}
    let a: Arc<String> = Arc::new(string_from("yo"))
    let a2: Arc<String> = dup(a)
    if a2.strong_count() != 1usize {{ return 30i64 }}
    let a3: Arc<String> = a2.clone()
    if a3.strong_count() != 2usize {{ return 31i64 }}
    if !a2.ptr_eq(&a3) {{ return 42i64 }}
    let ap1: Arc<i64> = Arc::new(3i64)
    let ap2: Arc<i64> = Arc::new(4i64)
    if ap1.ptr_eq(&ap2) {{ return 43i64 }}
    let nr: Rc<NoCloneC> = Rc::new(NoCloneC(5i64))
    let nr2: Rc<NoCloneC> = dup(nr)
    if nr2.strong_count() != 1usize {{ return 32i64 }}
    let na: Arc<NoCloneC> = Arc::new(NoCloneC(6i64))
    let na2: Arc<NoCloneC> = dup(na)
    if na2.strong_count() != 1usize {{ return 33i64 }}
    let rw: RcWeak<NoCloneC> = nr2.downgrade()
    let rw2: RcWeak<NoCloneC> = rw.clone()
    if nr2.weak_count() != 2usize {{ return 34i64 }}
    if rw.strong_count() != 1usize {{ return 36i64 }}
    if rw2.strong_count() != 1usize {{ return 37i64 }}
    let aw: ArcWeak<NoCloneC> = na2.downgrade()
    let aw2: ArcWeak<NoCloneC> = aw.clone()
    if na2.weak_count() != 2usize {{ return 35i64 }}
    if aw.strong_count() != 1usize {{ return 38i64 }}
    if aw2.strong_count() != 1usize {{ return 39i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "Clone 程序应 exit 0：{out}{err}");

    // 负例 1：Clone 导入仅 host；freestanding 报 E-PLATFORM-STD-UNAVAILABLE。
    let bad_free = format!(
        r#"{HDR}use std::clone::Clone
fn main() i64 {{ return 0i64 }}
"#
    );
    let pf = dir.join("free.man");
    std::fs::write(&pf, bad_free).expect("写源码");
    let spf = pf.to_str().expect("utf8").to_string();
    let (cf, outf, errf) = run_env(&home, &["--check", "--freestanding", &spf], &[]);
    assert_eq!(cf, Some(1), "freestanding 导入 Clone 应被拒：{outf}{errf}");
    assert!(
        errf.contains("E-PLATFORM-STD-UNAVAILABLE"),
        "freestanding Clone 导入应报 E-PLATFORM-STD-UNAVAILABLE：{outf}{errf}"
    );

    // 负例 2：未导入 Clone 时 scalars 没有 .clone() → E-METHOD-NOT-FOUND。
    let no_import = format!(
        r#"{HDR}fn main() i64 {{
    let x: i64 = 7i64
    let y: i64 = x.clone()
    return 0i64
}}
"#
    );
    let pn = dir.join("no_import.man");
    std::fs::write(&pn, no_import).expect("写源码");
    let spn = pn.to_str().expect("utf8").to_string();
    let (cn, outn, errn) = run_env(&home, &["--check", &spn], &[]);
    assert_eq!(cn, Some(1), "未导入 Clone 的 .clone() 应被拒：{outn}{errn}");
    assert!(
        errn.contains("E-METHOD-NOT-FOUND"),
        "未导入 Clone 应报 E-METHOD-NOT-FOUND：{outn}{errn}"
    );

    // 负例 3：`match &mut Option<String>` 的 owned 载荷绑定仍 E-UNSUPPORTED（仅共享引用层支持 `&T` 绑定）。
    let mut_ref = format!(
        r#"{HDR}fn main() i64 {{
    let mut o: Option<String> = Option::Some(string_from("hi"))
    match &mut o {{
        Option::Some(v) => {{
            string_len(v)
        }}
        Option::None => {{}}
    }}
    return 0i64
}}
"#
    );
    let pm = dir.join("mut_ref.man");
    std::fs::write(&pm, mut_ref).expect("写源码");
    let spm = pm.to_str().expect("utf8").to_string();
    let (cm, outm, errm) = run_env(&home, &["--check", &spm], &[]);
    assert_eq!(
        cm,
        Some(1),
        "&mut 引用 match owned 载荷绑定应被拒：{outm}{errm}"
    );
    assert!(
        errm.contains("E-UNSUPPORTED"),
        "&mut 引用 match owned 载荷绑定应报 E-UNSUPPORTED：{outm}{errm}"
    );
}

/// 2027-01-03 GL-11c R12/R13：`Clone` 扩展 `Cell<T: Copy>`、`RefCell<T: Clone>`、`ManuallyDrop<T: Clone>`——
/// 同时导入对应模块与 `std::clone::Clone` 时注入；Cell 克隆为独立值、RefCell 克隆出独立借用计数的新单元、
/// ManuallyDrop 克隆内部值（仍不自动析构）。
#[test]
fn std_clone_cell_refcell_manuallydrop_v1() {
    let home = prepare("home_clone_cell_v1");
    let dir = prepare("clone_cell_v1");
    let src = format!(
        r#"{HDR}use std::clone::Clone
use std::cell::Cell
use std::cell::RefCell
use std::mem::ManuallyDrop
fn read_len(s: &String, _r: &RefCell<String>) usize {{
    return string_len(s)
}}
fn push_bang(s: &mut String, _r: &RefCell<String>) i64 {{
    string_push_str(s, "!")
    return 1i64
}}
fn main() i64 {{
    let c: Cell<i64> = Cell::new(5i64)
    let d: Cell<i64> = c.clone()
    d.set(9i64)
    if c.get() != 5i64 {{ return 1i64 }}
    if d.get() != 9i64 {{ return 2i64 }}
    let rc: RefCell<String> = RefCell::new(string_from("hi"))
    let rd: RefCell<String> = rc.clone()
    let m: Option<i64> = rd.borrow_mut(push_bang)
    match m {{
        Option::Some(n) => {{ if n != 1i64 {{ return 3i64 }} }}
        Option::None => {{ return 4i64 }}
    }}
    let a: Option<usize> = rc.borrow(read_len)
    match a {{
        Option::Some(n) => {{ if n != 2usize {{ return 5i64 }} }}
        Option::None => {{ return 6i64 }}
    }}
    let b: Option<usize> = rd.borrow(read_len)
    match b {{
        Option::Some(n) => {{ if n != 3usize {{ return 7i64 }} }}
        Option::None => {{ return 8i64 }}
    }}
    let md: ManuallyDrop<String> = ManuallyDrop::new(string_from("md"))
    let md2: ManuallyDrop<String> = md.clone()
    let s2: String = ManuallyDrop::into_inner(md2)
    if string_len(s2) != 2usize {{ return 9i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "Cell/RefCell/ManuallyDrop Clone 程序应 exit 0：{out}{err}"
    );
}

/// 2027-01-03 GL-11c R12/R13：`Cell::into_inner`/`RefCell::into_inner` 取回内部值；
/// `RcWeak::ptr_eq`/`ArcWeak::ptr_eq` 同堆块比较。
#[test]
fn std_cell_refcell_into_inner_and_weak_ptr_eq_v1() {
    let home = prepare("home_cell_into_v1");
    let dir = prepare("cell_into_v1");
    let src = format!(
        r#"{HDR}use std::cell::Cell
use std::cell::RefCell
use std::rc::Rc
use std::rc::RcWeak
use std::sync::Arc
use std::sync::ArcWeak
fn main() i64 {{
    let c: Cell<i64> = Cell::new(5i64)
    let cv: i64 = c.into_inner()
    if cv != 5i64 {{ return 1i64 }}
    let rc: RefCell<String> = RefCell::new(string_from("hi"))
    let s: String = rc.into_inner()
    if string_len(s) != 2usize {{ return 2i64 }}
    let r: Rc<i64> = Rc::new(7i64)
    let r2: Rc<i64> = Rc::new(8i64)
    let w1: RcWeak<i64> = r.downgrade()
    let w2: RcWeak<i64> = r.downgrade()
    let w3: RcWeak<i64> = r2.downgrade()
    if !w1.ptr_eq(&w2) {{ return 3i64 }}
    if w1.ptr_eq(&w3) {{ return 4i64 }}
    let a: Arc<i64> = Arc::new(9i64)
    let a2: Arc<i64> = Arc::new(10i64)
    let aw1: ArcWeak<i64> = a.downgrade()
    let aw2: ArcWeak<i64> = a.downgrade()
    let aw3: ArcWeak<i64> = a2.downgrade()
    if !aw1.ptr_eq(&aw2) {{ return 5i64 }}
    if aw1.ptr_eq(&aw3) {{ return 6i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "Cell/RefCell into_inner + Weak ptr_eq 程序应 exit 0：{out}{err}"
    );
}

/// 2027-01-03 GL-11c R12：内置 `#[derive(Clone)]` v1（struct/枚举/泛型 struct 与泛型枚举；无需 `use std::clone::Clone`）——
/// 字段标量/数组/引用直接复制、String/泛型 T 走 `.clone()`；负例：其他 derive 参数仍 E-ATTR-UNSUPPORTED，
/// 字段类型无 Clone impl 时报 E-METHOD-NOT-FOUND。
#[test]
fn std_derive_clone_struct_enum_generic_v1() {
    let home = prepare("home_derive_clone_v1");
    let dir = prepare("derive_clone_v1");
    let src = format!(
        r#"{HDR}#[derive(Clone)]
struct DS {{
    a: i64,
    b: String,
}}
#[derive(Clone)]
struct DT {{
    n: i64,
    s: String,
    arr: [i64; 2],
}}
#[derive(Clone)]
struct DT2(i64, String)
#[derive(Clone)]
enum DE {{
    A,
    B(i64),
    C(String, i64),
}}
#[derive(Clone)]
struct G<T> {{
    v: T,
    n: i64,
}}
#[derive(Clone)]
enum GE<T> {{
    One(T),
    None,
}}
fn main() i64 {{
    let mut x: DS = DS(1i64, string_from("hi"))
    let y: DS = x.clone()
    string_push_str(x.b, "!")
    if y.a != 1i64 {{ return 1i64 }}
    if string_len(y.b) != 2usize {{ return 2i64 }}
    if string_len(x.b) != 3usize {{ return 3i64 }}
    let a2: [i64; 2] = [1i64, 2i64]
    let t: DT = DT(5i64, string_from("ab"), a2)
    let u: DT = t.clone()
    if u.n != 5i64 {{ return 4i64 }}
    if string_len(u.s) != 2usize {{ return 5i64 }}
    if u.arr[1] != 2i64 {{ return 6i64 }}
    let ts: DT2 = DT2(9i64, string_from("tu"))
    let ts2: DT2 = ts.clone()
    if ts2.0 != 9i64 {{ return 15i64 }}
    if string_len(ts2.1) != 2usize {{ return 16i64 }}
    let e: DE = DE::C(string_from("xy"), 7i64)
    let f: DE = e.clone()
    match f {{
        DE::A => {{ return 7i64 }}
        DE::B(_v) => {{ return 8i64 }}
        DE::C(s, n) => {{
            if string_len(s) != 2usize {{ return 9i64 }}
            if n != 7i64 {{ return 10i64 }}
        }}
    }}
    let g: G<String> = G(string_from("zz"), 3i64)
    let h: G<String> = g.clone()
    if string_len(h.v) != 2usize {{ return 11i64 }}
    if h.n != 3i64 {{ return 12i64 }}
    let ge: GE<String> = GE::<String>::One(string_from("q"))
    let gf: GE<String> = ge.clone()
    match gf {{
        GE::<String>::One(s) => {{ if string_len(s) != 1usize {{ return 13i64 }} }}
        _ => {{ return 14i64 }}
    }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "derive(Clone) 程序应 exit 0：{out}{err}");

    // 负例 1：其他 derive 参数仍被拒（E-ATTR-UNSUPPORTED）
    let bad_attr = format!(
        r#"{HDR}#[derive(Clone, Debug)]
struct X {{ a: i64 }}
fn main() i64 {{ return 0i64 }}
"#
    );
    let p1 = dir.join("bad_attr.man");
    std::fs::write(&p1, bad_attr).expect("写源码");
    let sp1 = p1.to_str().expect("utf8").to_string();
    let (c1, out1, err1) = run_env(&home, &["--check", &sp1], &[]);
    assert_eq!(c1, Some(1), "derive(Clone, Debug) 应被拒：{out1}{err1}");
    assert!(
        err1.contains("E-ATTR-UNSUPPORTED"),
        "derive 负例诊断不对：{out1}{err1}"
    );

    // 负例 2：字段类型没有 Clone impl → E-METHOD-NOT-FOUND
    let bad_field = format!(
        r#"{HDR}struct Inner {{ v: i64 }}
#[derive(Clone)]
struct Outer {{ inner: Inner }}
fn main() i64 {{ return 0i64 }}
"#
    );
    let p2 = dir.join("bad_field.man");
    std::fs::write(&p2, bad_field).expect("写源码");
    let sp2 = p2.to_str().expect("utf8").to_string();
    let (c2, out2, err2) = run_env(&home, &["--check", &sp2], &[]);
    assert_eq!(c2, Some(1), "非 Clone 字段的 derive 应被拒：{out2}{err2}");
    assert!(
        err2.contains("E-METHOD-NOT-FOUND"),
        "非 Clone 字段诊断不对：{out2}{err2}"
    );
}

/// 2027-01-03 GL-11c R12：Rc/Arc `into_raw`/`from_raw` v1（Man 往返令牌 `*mut RcBox<T>`/`*mut ArcBox<T>`）——
/// `into_raw` 以一次强计数 +1 保持净计数不变（随后 self 正常析构）；`from_raw` unsafe 重建句柄；
/// 重建后 strong_count=1、值可读、再 clone 计数正确。
#[test]
fn std_rc_arc_into_raw_from_raw_v1() {
    let home = prepare("home_rc_raw_v1");
    let dir = prepare("rc_raw_v1");
    let src = format!(
        r#"{HDR}use std::rc::Rc
use std::sync::Arc
fn get_i64(x: &i64) i64 {{
    return *x
}}
fn main() i64 {{
    let r: Rc<i64> = Rc::new(7i64)
    let p: *mut RcBox<i64> = r.into_raw()
    let mut r2: Rc<i64> = Rc::new(0i64)
    unsafe {{
        r2 = Rc::<i64>::from_raw(p)
    }}
    if r2.strong_count() != 1usize {{ return 1i64 }}
    let v: i64 = r2.with(get_i64)
    if v != 7i64 {{ return 2i64 }}
    let r3: Rc<i64> = r2.clone()
    if r3.strong_count() != 2usize {{ return 3i64 }}
    let a: Arc<i64> = Arc::new(9i64)
    let ap: *mut ArcBox<i64> = a.into_raw()
    let mut a2: Arc<i64> = Arc::new(0i64)
    unsafe {{
        a2 = Arc::<i64>::from_raw(ap)
    }}
    if a2.strong_count() != 1usize {{ return 4i64 }}
    let av: i64 = a2.with(get_i64)
    if av != 9i64 {{ return 5i64 }}
    let a3: Arc<i64> = a2.clone()
    if a3.strong_count() != 2usize {{ return 6i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(
        c,
        Some(0),
        "Rc/Arc into_raw/from_raw 程序应 exit 0：{out}{err}"
    );

    // 负例：安全上下文调用 unsafe fn from_raw → E-UNSAFE-REQUIRED（无接收者 unsafe 关联函数）。
    let bad = format!(
        r#"{HDR}use std::rc::Rc
fn main() i64 {{
    let r: Rc<i64> = Rc::new(7i64)
    let p: *mut RcBox<i64> = r.into_raw()
    let r2: Rc<i64> = Rc::<i64>::from_raw(p)
    return 0i64
}}
"#
    );
    let pb = dir.join("bad.man");
    std::fs::write(&pb, bad).expect("写源码");
    let spb = pb.to_str().expect("utf8").to_string();
    let (cb, outb, errb) = run_env(&home, &["--check", &spb], &[]);
    assert_eq!(cb, Some(1), "安全上下文 Rc::from_raw 应被拒：{outb}{errb}");
    assert!(
        errb.contains("E-UNSAFE-REQUIRED") && errb.contains("unsafe fn from_raw"),
        "Rc::from_raw 负例诊断不对：{outb}{errb}"
    );
}

/// 2027-01-03 GL-11c R13：类型化固定池 `Pool<T,N>`/`Slot<T>` 手工归还 v1（Slot 仅保存
/// value+index，不保存 Pool 指针，因此移动 Pool 安全；RAII 自动归还需生命周期，仍待续）。
#[test]
fn host_std_alloc_typed_pool_manual_release() {
    let home = prepare("home_alloc_typed_pool");
    let dir = prepare("alloc_typed_pool");
    let src = format!(
        r#"{HDR}use std::alloc::Pool
use std::alloc::Slot
fn main() i64 {{
    let mut p: Pool<i64, 2> = Pool::<i64, 2>::new()
    if p.capacity() != 2usize {{ return 1i64 }}
    if p.used() != 0usize {{ return 2i64 }}
    if p.available() != 2usize {{ return 3i64 }}
    if !p.is_empty() {{ return 4i64 }}
    let a: Slot<i64> = match p.alloc(5i64) {{
        Option::Some(x) => x,
        Option::None => {{ return 5i64 }}
    }}
    let b: Slot<i64> = match p.alloc(10i64) {{
        Option::Some(x) => x,
        Option::None => {{ return 6i64 }}
    }}
    if p.used() != 2usize {{ return 7i64 }}
    if !p.is_full() {{ return 8i64 }}
    let full = p.alloc(7i64)
    match full {{
        Option::Some(_x) => {{ return 9i64 }}
        Option::None => {{}}
    }}
    let av = p.release(a)
    if av != 5i64 {{ return 10i64 }}
    if p.used() != 1usize {{ return 11i64 }}
    if p.available() != 1usize {{ return 12i64 }}
    let c: Slot<i64> = match p.alloc(9i64) {{
        Option::Some(x) => x,
        Option::None => {{ return 13i64 }}
    }}
    let bv = p.release(b)
    let cv = p.release(c)
    if bv != 10i64 {{ return 14i64 }}
    if cv != 9i64 {{ return 15i64 }}
    if !p.is_empty() {{ return 16i64 }}
    let d: Slot<i64> = match p.alloc(21i64) {{
        Option::Some(x) => x,
        Option::None => {{ return 17i64 }}
    }}
    let mut moved: Pool<i64, 2> = p
    let dv = moved.release(d)
    if dv != 21i64 {{ return 18i64 }}
    if moved.used() != 0usize {{ return 19i64 }}
    return 0i64
}}
"#
    );
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let sp = p.to_str().expect("utf8").to_string();
    let (c, out, err) = run_env(&home, &["--run", &sp], &[]);
    assert_eq!(c, Some(0), "类型化 Pool 程序应 exit 0：{out}{err}");
    let (c2, out2, err2) = run_env(&home, &["--check", "--freestanding", &sp], &[]);
    assert_eq!(
        c2,
        Some(0),
        "类型化 Pool 应可在 freestanding 检查：{out2}{err2}"
    );
}
