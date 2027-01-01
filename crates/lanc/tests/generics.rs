//! GL-04b S1：用户泛型函数（`fn f<T>(x: T) T`）+ 显式 turbofish（`f::<T>(...)`）+
//! 单态化去重 / 预算 `E-MONO-BUDGET` / mangling `l.<f>$<args>`。
//!
//! 边界（S1 如实）：泛型 struct/enum/impl/trait、约束 `T: Copy/Send/Sync`、const 泛型（OQ-U-06）
//! 在后续切片；本文件只验证泛型函数的正例/负例/去重/预算。D514：只跑定向测试，不跑全量门。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-generics-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-generics-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-generics-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_env(
    home: &std::path::Path,
    extra_env: &[(&str, &str)],
    args: &[&str],
) -> (Option<i32>, String, String) {
    let mut cmd = Command::new(lanc());
    cmd.args(args).env("MAN_HOME", home);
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

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn prog(parts: &[&str], main_body: &str) -> String {
    format!(
        "{HDR}{}\nfn main() i64 {{\n{main_body}\n}}\n",
        parts.join("\n")
    )
}

/// 正例：泛型函数、多类型实参、泛型调泛型、内建泛型 `Option<T>`；`--run` 结果正确；
/// MIR 中实例名 `id$i64`/`id$u8` 且同键去重只生成 1 份（`id$i64` 只出现 1 次）。
#[test]
fn generic_functions_run_dedup_and_nested_calls() {
    prepare("pos");
    let home = target_home("pos");
    let text = prog(
        &[r#"fn id<T>(x: T) T {
    return x
}
fn add<T>(a: T, b: T) T {
    return a + b
}
fn twice<T>(x: T) T {
    let y: T = id::<T>(x)
    return id::<T>(y)
}
fn wrap<T>(x: T) Option<T> {
    return Option::Some(x)
}"#],
        r#"    let a: i64 = id::<i64>(40i64)
    let b: i64 = id::<i64>(1i64)
    let c: u8 = id::<u8>(2u8)
    let d: i64 = add::<i64>(a, 1i64)
    let e: i64 = twice::<i64>(19i64)
    let o: Option<i64> = wrap::<i64>(d)
    if b != 1i64 { return 11i64 }
    if c != 2u8 { return 12i64 }
    if e != 19i64 { return 13i64 }
    if d != 41i64 { return 14i64 }
    let _ = o
    return 0i64"#,
    );
    let src = source("pos", "generics_pos.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{out}{err}");

    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    // 去重：`id::<i64>` 两次调用只生成一个实例；`id` 模板本身不保留
    assert_eq!(
        mir.matches("fn id$i64(").count(),
        1,
        "id$i64 应恰好 1 份：\n{mir}"
    );
    assert_eq!(
        mir.matches("fn id$u8(").count(),
        1,
        "id$u8 应恰好 1 份：\n{mir}"
    );
    assert_eq!(mir.matches("fn add$i64(").count(), 1, "add$i64 缺失");
    assert_eq!(mir.matches("fn twice$i64(").count(), 1, "twice$i64 缺失");
    assert_eq!(mir.matches("fn wrap$i64(").count(), 1, "wrap$i64 缺失");
    assert!(
        !mir.contains("fn id("),
        "泛型模板不应保留为普通函数：\n{mir}"
    );
    // mangling：实例名带实参后缀（`l.` 前缀在 codegen 符号层；MIR 名是 `id$i64`）
    assert!(mir.contains("id$i64"), "应出现 mangling 实例名");
}

/// 预算：`MAN_MONO_MAX_INSTANCES` 与 `MAN_MONO_MAX_PER_FN` 超限 → `E-MONO-BUDGET`（exit 1）。
#[test]
fn generic_function_budget_reports_e_mono_budget() {
    prepare("budget");
    let home = target_home("budget");
    let text = prog(
        &[r#"fn id<T>(x: T) T {
    return x
}"#],
        r#"    let a: i64 = id::<i64>(1i64)
    let b: u8 = id::<u8>(2u8)
    let c: u32 = id::<u32>(3u32)
    return 0i64"#,
    );
    let src = source("budget", "generics_budget.man", &text);
    let sp = src.to_str().expect("utf8");

    // 默认预算：3 个实例 << 4096/256 → 通过
    let (c, _, err) = run_env(&home, &[], &["--check", sp]);
    assert_eq!(c, Some(0), "默认预算应通过：{err}");

    // 每 crate 实例上限 2：第 3 个实例触发 E-MONO-BUDGET
    let (c, _, err) = run_env(&home, &[("MAN_MONO_MAX_INSTANCES", "2")], &["--check", sp]);
    assert_eq!(c, Some(1), "超预算应失败：{err}");
    assert!(err.contains("E-MONO-BUDGET"), "应报 E-MONO-BUDGET：{err}");
    assert!(err.contains("单态化预算超限"), "诊断应说明预算：{err}");

    // 单泛型上限 1：同一泛型 2 个实例即触发
    let (c, _, err) = run_env(&home, &[("MAN_MONO_MAX_PER_FN", "1")], &["--check", sp]);
    assert_eq!(c, Some(1), "单泛型超预算应失败：{err}");
    assert!(err.contains("E-MONO-BUDGET"), "应报 E-MONO-BUDGET：{err}");
}

/// 负例：类型实参个数不符 → `E-TYPE-MISMATCH`；缺 turbofish 调用泛型函数 → 失败（不静默）；
/// 约束（`T: Copy`）→ S5 前明确 `E-UNSUPPORTED`（不静默忽略）；泛型函数带 `#[no_mangle]` → 拒绝。
#[test]
fn generic_function_negative_diagnostics() {
    prepare("neg");
    let home = target_home("neg");

    // 1) 实参个数不符
    let text = prog(
        &[r#"fn id<T>(x: T) T {
    return x
}"#],
        r#"    return id::<i64, u8>(1i64)"#,
    );
    let src = source("neg", "generics_arity.man", &text);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "arity 错应失败：{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "应为 E-TYPE-MISMATCH：{err}"
    );
    assert!(err.contains("需要 1 个类型实参"), "诊断应说明 arity：{err}");

    // 2) 缺 turbofish：不得静默通过
    let text = prog(
        &[r#"fn id<T>(x: T) T {
    return x
}"#],
        r#"    return id(1i64)"#,
    );
    let src = source("neg", "generics_noturbo.man", &text);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "缺 turbofish 不应通过：{err}");

    // 3) 约束：S5 前明确拒绝（不静默忽略）
    let text = prog(
        &[r#"fn dup<T: Copy>(x: T) T {
    return x
}"#],
        r#"    return dup::<i64>(1i64)"#,
    );
    let src = source("neg", "generics_bound.man", &text);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "S5 前约束应明确拒绝：{err}");
    assert!(err.contains("E-UNSUPPORTED"), "应为 E-UNSUPPORTED：{err}");
    assert!(err.contains("泛型约束"), "诊断应说明约束：{err}");

    // 4) 泛型函数不能带 #[no_mangle]
    let text = prog(
        &[r#"#[no_mangle]
fn id<T>(x: T) T {
    return x
}"#],
        r#"    return id::<i64>(1i64)"#,
    );
    let src = source("neg", "generics_attr.man", &text);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "泛型函数带 no_mangle 应拒绝：{err}");
    assert!(
        err.contains("E-ATTR-UNSUPPORTED"),
        "应为 E-ATTR-UNSUPPORTED：{err}"
    );
}
