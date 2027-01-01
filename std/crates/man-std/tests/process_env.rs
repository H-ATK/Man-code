//! G8-1 进程参数/环境/退出定向测试（`args_env_roundtrip` 父子进程往返）。

use std::ffi::{OsStr, OsString};
use std::process::Command;

use man_std::env;
use man_std::process;

fn is_exact_child(name: &str) -> bool {
    let args: Vec<OsString> = std::env::args_os().collect();
    args.windows(2).any(|pair| {
        pair[0].as_os_str() == OsStr::new("--exact") && pair[1].as_os_str() == OsStr::new(name)
    })
}

#[test]
fn args_env_roundtrip() {
    let exe = std::env::current_exe().unwrap();
    let exe_os = exe.clone().into_os_string();
    let status = Command::new(&exe)
        .args(["--exact", "args_env_child", "--nocapture"])
        .env("MAN_STD_ENV_ROUNDTRIP", "hello-世界-42")
        .env("MAN_STD_EXPECT_ARGV0", &exe_os)
        .status()
        .unwrap();
    assert!(status.success(), "args/env child failed: {status:?}");

    // 父进程侧：非法名/缺失项是有定义错误，不是 panic。
    assert_eq!(env::var("").unwrap_err(), env::Error::InvalidName);
    assert_eq!(env::var("A=B").unwrap_err(), env::Error::InvalidName);
    assert_eq!(env::var("A\0B").unwrap_err(), env::Error::InvalidName);
    assert_eq!(
        env::set_var("A=B", "x").unwrap_err(),
        env::Error::InvalidName
    );
    assert_eq!(
        env::set_var("MAN_STD_OK_NAME", "bad\0value").unwrap_err(),
        env::Error::InvalidName
    );
    let missing = format!("MAN_STD_SURELY_MISSING_{}", std::process::id());
    assert_eq!(env::var(&missing).unwrap_err(), env::Error::NotPresent);

    // 本进程 argv[0] 指向测试可执行文件（OS 字符串，不转 UTF-8）；cargo 可能用 `/` 调用，
    // 与 current_exe() 的分隔符形式不同，故按规范化路径比较。
    let argv: Vec<OsString> = process::args().collect();
    let argv0 = argv.first().expect("argv[0] must exist");
    assert!(!argv0.is_empty());
    assert_eq!(
        std::fs::canonicalize(std::path::PathBuf::from(argv0)).unwrap(),
        std::fs::canonicalize(&exe).unwrap()
    );
}

#[test]
fn args_env_child() {
    if !is_exact_child("args_env_child") {
        return;
    }
    let expected_argv0 =
        std::env::var_os("MAN_STD_EXPECT_ARGV0").expect("parent sets expected argv0");
    let args: Vec<OsString> = process::args().collect();
    assert_eq!(
        args.first().map(OsString::as_os_str),
        Some(expected_argv0.as_os_str())
    );
    assert!(
        args.iter()
            .any(|a| a.as_os_str() == OsStr::new("args_env_child")),
        "argv must carry the child test name: {args:?}"
    );

    assert_eq!(
        env::var("MAN_STD_ENV_ROUNDTRIP").unwrap().as_str(),
        "hello-世界-42"
    );
    assert!(env::vars()
        .filter_map(Result::ok)
        .any(|(k, v)| k.as_str() == "MAN_STD_ENV_ROUNDTRIP" && v.as_str() == "hello-世界-42"));

    // 子进程内 set_var → var/vars 往返。
    let new_name = format!("MAN_STD_ENV_CHILD_SET_{}", std::process::id());
    env::set_var(&new_name, "set-by-child").unwrap();
    assert_eq!(env::var(&new_name).unwrap().as_str(), "set-by-child");
    assert!(env::vars()
        .filter_map(Result::ok)
        .any(|(k, v)| k.as_str() == new_name && v.as_str() == "set-by-child"));
    std::env::remove_var(&new_name);
    assert_eq!(env::var(&new_name).unwrap_err(), env::Error::NotPresent);

    assert_eq!(env::set_var("", "x").unwrap_err(), env::Error::InvalidName);
    assert_eq!(
        env::set_var("A=B", "x").unwrap_err(),
        env::Error::InvalidName
    );
    assert_eq!(
        env::set_var("MAN_STD_OK", "bad\0value").unwrap_err(),
        env::Error::InvalidName
    );
}

#[test]
fn process_exit_passes_through_code() {
    let exe = std::env::current_exe().unwrap();
    let status = Command::new(&exe)
        .args(["--exact", "exit_child_entrypoint", "--nocapture"])
        .status()
        .unwrap();
    assert_eq!(
        status.code(),
        Some(42),
        "process::exit(42) must pass through"
    );
}

#[test]
fn exit_child_entrypoint() {
    if is_exact_child("exit_child_entrypoint") {
        process::exit(42);
    }
}
