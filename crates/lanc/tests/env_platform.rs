//! GL-08 G8-5a（GAP-20）：`lanc env --json` 暴露 `PlatformSpec` 能力投影（2027-01-01）。
//!
//! 契约：
//! - 既有 10 字段冻结（只增不改）；新增 `platform` 子对象（默认 target = host 的六项能力 +
//!   `stdAvailable` = `PlatformSpec::std_available()`）；
//! - `stdAvailable` 只表示**目标能力**（`has_os`），不代表 std crate 已存在：当前 std 仍未实现，
//!   host 上 `use std` 仍 `E-LIB-NOT-FOUND`（不是 `E-PLATFORM-STD-UNAVAILABLE`）；
//! - `lanc env` 与 `lanc env --json` 输出相同（`--json` 可省）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn temp_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-envplat-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    home
}

fn env_json(home: &PathBuf) -> serde_json::Value {
    let out = Command::new(lanc())
        .args(["env", "--json"])
        .env("MAN_HOME", home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc env --json");
    assert!(
        out.status.success(),
        "env --json 应成功：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "env --json 不是合法 JSON：{e}\n{}",
            String::from_utf8_lossy(&out.stdout)
        )
    })
}

/// `platform` 六项能力 + `stdAvailable` 与 host `PlatformSpec` 一致；既有冻结字段保留。
#[test]
fn env_json_platform_matches_host_platformspec() {
    let home = temp_home("match");
    let v = env_json(&home);
    let p = v
        .get("platform")
        .unwrap_or_else(|| panic!("env --json 缺 platform 字段：{v}"));
    let host = l_types::PlatformSpec::HOST;
    for (key, want) in [
        ("hasOs", host.has_os),
        ("hasThreads", host.has_threads),
        ("hasFs", host.has_fs),
        ("hasAlloc", host.has_alloc),
        ("hasStdio", host.has_stdio),
        ("hasTime", host.has_time),
        ("stdAvailable", host.std_available()),
    ] {
        assert_eq!(
            p.get(key).and_then(|x| x.as_bool()),
            Some(want),
            "platform.{key} 应为 {want}：{p}"
        );
    }
    // 既有冻结字段仍在（只增不改）。
    for key in [
        "schema", "host", "target", "version", "commit", "llvm", "home", "std", "pkgCache",
        "targets",
    ] {
        assert!(v.get(key).is_some(), "env --json 缺既有字段 {key}：{v}");
    }
    assert_eq!(v["schema"], 1, "schema 应为 1：{v}");
    assert_eq!(
        v["target"].as_str(),
        v["host"].as_str(),
        "env target 应为 host"
    );
}

/// `stdAvailable` 是目标能力而非 std 已安装：空 MAN_HOME 无 std 目录仍为 true，
/// host `use std` 仍报 `E-LIB-NOT-FOUND`（不是平台能力码）。
#[test]
fn env_platform_is_capability_not_std_installation() {
    let home = temp_home("capability");
    let v = env_json(&home);
    let std_path = v["std"].as_str().expect("std 字段应为字符串");
    assert!(
        !PathBuf::from(std_path).exists(),
        "空 MAN_HOME 下 std 路径不应存在：{std_path}"
    );
    assert_eq!(
        v["platform"]["stdAvailable"].as_bool(),
        Some(true),
        "host 目标能力 stdAvailable 应为 true：{v}"
    );
    assert_eq!(
        v["stdBuiltin"].as_bool(),
        Some(true),
        "2027-01-02 起内建 std 标记 stdBuiltin 应为 true：{v}"
    );

    let p = home.join("use_std.man");
    std::fs::write(
        &p,
        "#[panic_handler]\nfn on_panic() ! { loop { } }\nuse std::fs::set_permissions\nfn main() i64 {\n    return 0i64\n}\n",
    )
    .expect("写源码");
    let out = Command::new(lanc())
        .args(["--check", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --check");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(1),
        "host use std 未接入成员应失败：{err}"
    );
    assert!(
        err.contains("E-LIB-NOT-FOUND") && !err.contains("E-PLATFORM-STD-UNAVAILABLE"),
        "host use std 应报 E-LIB-NOT-FOUND（非平台能力码）：{err}"
    );
}
