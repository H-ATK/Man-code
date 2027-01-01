//! GL-04e 包可见性（`#[internal]` 跨包强制）端到端测试。
//!
//! 最小包模型（v1）：入口 `.man` 向上找到 `mans.toml` → 入口包（pkg 0）；`[dependencies]` 递归 path
//! 依赖包加载 `.mans` 库（`<dep>/src` 若存在否则 `<dep>` 根；入口包仍用入口同目录）。`#[internal]`
//! 顶层 `fn`/`const`/`static`/`struct`/`enum` 同包可用、跨包引用 → `E-ITEM-INTERNAL`。
//! 无 `mans.toml` 的旧 `.mans` 拼接模式不启用跨包检查（同包）。
use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-pkgvis-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    if let Some(par) = p.parent() {
        std::fs::create_dir_all(par).expect("建父目录");
    }
    std::fs::write(&p, text).expect("写文件");
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-pkgvis-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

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

fn run_in_dir(home: &Path, dir: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .current_dir(dir)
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

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

/// 最小两包树：`app`（入口 `app/src/main.man`，依赖 `../liba`）+ `liba`（库文件 `liba/src/liba.mans`）。
fn two_package_tree(tag: &str, liba_man: &str, app_man: &str) -> (PathBuf, PathBuf) {
    let root = prepare(tag);
    write(
        &root,
        "app/mans.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nliba = { path = \"../liba\" }\n",
    );
    write(
        &root,
        "liba/mans.toml",
        "[package]\nname = \"liba\"\nversion = \"0.1.0\"\n",
    );
    write(&root, "liba/src/liba.mans", liba_man);
    write(&root, "app/src/main.man", &format!("{HDR}{app_man}"));
    let entry = root.join("app").join("src").join("main.man");
    let app_dir = root.join("app");
    (entry, app_dir)
}

/// S1 正例：依赖包 `.mans` 被加载；依赖包的公开 API 可用，且公开函数内部调用本包 `#[internal]`
/// helper/公开 const 正常（同包允许）；运行期结果正确。
#[test]
fn dep_public_items_load_and_run() {
    let (entry, _) = two_package_tree(
        "dep_public",
        r#"#[internal]
fn liba_internal(x: i64) i64 {
    return x * 2
}

const LIBA_PUB: i64 = 7

fn liba_pub(x: i64) i64 {
    return liba_internal(x) + LIBA_PUB
}
"#,
        r#"fn main() i64 {
    let y: i64 = liba_pub(3i64)
    if y != 13i64 { return 1i64 }
    return 0i64
}
"#,
    );
    let home = target_home("dep_public");
    let (c, _, err) = run_env(&home, &["--run", entry.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "依赖包公开 API 应可用并运行正确：{err}");
}

/// S1 负例：入口在包内但依赖 manifest 缺失 → 显式 `E-PKG-MANIFEST`（不静默忽略包边界）。
#[test]
fn invalid_dep_manifest_fails_compile_explicitly() {
    let root = prepare("bad_dep");
    write(
        &root,
        "app/mans.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nliba = { path = \"../nope\" }\n",
    );
    write(
        &root,
        "app/src/main.man",
        &format!("{HDR}fn main() i64 {{ return 0i64 }}\n"),
    );
    let home = target_home("bad_dep");
    let entry = root.join("app").join("src").join("main.man");
    let (c, _, err) = run_env(&home, &["--check", entry.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "坏依赖树应使编译失败：{err}");
    assert!(
        err.contains("E-PKG-MANIFEST") && err.contains("mans.toml"),
        "应报 E-PKG-MANIFEST 并指出 mans.toml：{err}"
    );
}
