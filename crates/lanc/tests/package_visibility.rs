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

/// 带 `#[internal]` 顶层项的 liba（fn/const/static/struct/enum 各一 + 公开项）。
const LIBA_INTERNAL_ALL: &str = r#"#[internal]
fn liba_internal(x: i64) i64 {
    return x * 2
}

#[internal]
const LIBA_SECRET: i64 = 11

#[internal]
static LIBA_HID: i64 = 5

#[internal]
struct LibAInner {
    v: i64,
}

#[internal]
enum LibAEnum {
    A,
    B,
}

const LIBA_PUB: i64 = 7

fn liba_pub(x: i64) i64 {
    let inner: LibAInner = LibAInner(3i64)
    let e: LibAEnum = LibAEnum::A
    let p: *const i64 = LIBA_HID
    let mut h: i64 = 0i64
    unsafe { h = *p }
    let m: i64 = match e {
        LibAEnum::A => 1i64,
        _ => 2i64,
    }
    return liba_internal(x) + LIBA_SECRET + inner.v + m + h + LIBA_PUB
}
"#;

/// S2 正例：**同包** `#[internal]` 可用——入口包自己的 `.mans` 里 internal 顶层项在入口 `.man` 使用；
/// 依赖包的公开函数内部使用本包 internal fn/const/static/struct/enum（同包允许）；运行期结果正确。
#[test]
fn same_package_internal_items_are_usable() {
    let (entry, app_dir) = two_package_tree(
        "same_pkg",
        LIBA_INTERNAL_ALL,
        r#"fn main() i64 {
    let r: RootInner = RootInner(4i64)
    let e: RootEnum = RootEnum::B
    let m: i64 = match e {
        RootEnum::A => 1i64,
        _ => 2i64,
    }
    let a: i64 = root_secret(1i64) + ROOT_SECRET + r.v + m
    if a != 19i64 { return 1i64 }
    let y: i64 = liba_pub(3i64)
    if y != 33i64 { return 2i64 }
    return 0i64
}
"#,
    );
    write(
        &app_dir,
        "src/rootlib.mans",
        r#"#[internal]
fn root_secret(x: i64) i64 {
    return x + 10
}

#[internal]
const ROOT_SECRET: i64 = 2

#[internal]
struct RootInner {
    v: i64,
}

#[internal]
enum RootEnum {
    A,
    B,
}
"#,
    );
    let home = target_home("same_pkg");
    let (c, _, err) = run_env(&home, &["--run", entry.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "同包 internal（入口包 .mans 与依赖包内部）应可用且运行正确：{err}"
    );
}

/// S2 负例：跨包引用依赖包的 `#[internal]` 顶层项（fn/const/static/struct/enum）→ `E-ITEM-INTERNAL`，
/// 点名项、属包 `liba`、引用包 `app`；退出码 1。
#[test]
fn cross_package_internal_items_are_rejected() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "fn",
            r#"    let a: i64 = liba_internal(2i64)
    return a"#,
            "`liba_internal` 是包 `liba` 的 `#[internal]` 函数，不能从包 `app` 访问",
            "函数",
        ),
        (
            "const",
            r#"    let a: i64 = LIBA_SECRET
    return a"#,
            "`LIBA_SECRET` 是包 `liba` 的 `#[internal]` 常量，不能从包 `app` 访问",
            "常量",
        ),
        (
            "static",
            r#"    let p: *const i64 = LIBA_HID
    return 0i64"#,
            "`LIBA_HID` 是包 `liba` 的 `#[internal]` 静态量，不能从包 `app` 访问",
            "静态量",
        ),
        (
            "struct",
            r#"    let x: LibAInner = LibAInner(1i64)
    return x.v"#,
            "`LibAInner` 是包 `liba` 的 `#[internal]` 类型，不能从包 `app` 访问",
            "类型",
        ),
        (
            "enum",
            r#"    let e: LibAEnum = LibAEnum::A
    let m: i64 = match e {
        LibAEnum::A => 1i64,
        _ => 2i64,
    }
    return m"#,
            "`LibAEnum` 是包 `liba` 的 `#[internal]` 类型，不能从包 `app` 访问",
            "类型",
        ),
    ];
    for (tag, body, expect, kind) in cases {
        let (entry, _) = two_package_tree(
            &format!("cross_{tag}"),
            LIBA_INTERNAL_ALL,
            &format!("fn main() i64 {{\n{body}\n}}\n"),
        );
        let home = target_home(&format!("cross_{tag}"));
        let (c, _, err) = run_env(&home, &["--check", entry.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 跨包 internal 应被拒：{err}");
        assert!(
            err.contains("E-ITEM-INTERNAL"),
            "[{tag}] 应报 E-ITEM-INTERNAL：{err}"
        );
        assert!(
            err.contains(expect),
            "[{tag}] 诊断应点名项/属包/引用包与 kind={kind}：{err}"
        );
        assert!(
            err.contains("去掉 `#[internal]`") || err.contains("同一个包"),
            "[{tag}] help 应给可行动修复：{err}"
        );
    }
}

/// S2 负例：`use liba::liba_internal` 导入跨包 internal 项 → 导入点即 `E-ITEM-INTERNAL`。
#[test]
fn use_import_of_cross_package_internal_is_rejected() {
    let (entry, _) = two_package_tree(
        "use_internal",
        LIBA_INTERNAL_ALL,
        r#"use liba::liba_internal
fn main() i64 {
    let a: i64 = liba_internal(2i64)
    return a
}
"#,
    );
    let home = target_home("use_internal");
    let (c, _, err) = run_env(&home, &["--check", entry.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "use 跨包 internal 应被拒：{err}");
    assert!(
        err.contains("E-ITEM-INTERNAL")
            && err.contains("`liba_internal` 是包 `liba` 的 `#[internal]` 函数"),
        "导入点应报 E-ITEM-INTERNAL：{err}"
    );
}

/// S2 边界：`#[internal]` 写在 trait / impl 块 / impl 方法上 → 显式 `E-ATTR-UNSUPPORTED`
/// （v1 只强制顶层项；不能静默当成生效）。
#[test]
fn internal_on_trait_impl_and_methods_is_explicitly_rejected() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "trait",
            r#"#[internal]
trait T {
    fn f(&self) i64
}
"#,
            "trait 的跨包可见性未实现",
        ),
        (
            "impl_block",
            r#"struct S {
    v: i64,
}

#[internal]
impl S {
    fn g(&self) i64 {
        return self.v
    }
}
"#,
            "impl 块级可见性未实现",
        ),
        (
            "impl_method",
            r#"struct S {
    v: i64,
}

impl S {
    #[internal]
    fn g(&self) i64 {
        return self.v
    }
}
"#,
            "方法 `g` 的可见性未实现",
        ),
    ];
    for (tag, part, expect) in cases {
        let (entry, _) = two_package_tree(
            &format!("attr_{tag}"),
            "fn liba_pub(x: i64) i64 {\n    return x\n}\n",
            &format!("{part}\nfn main() i64 {{\n    return 0i64\n}}\n"),
        );
        let home = target_home(&format!("attr_{tag}"));
        let (c, _, err) = run_env(&home, &["--check", entry.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应被显式拒绝：{err}");
        assert!(
            err.contains("E-ATTR-UNSUPPORTED") && err.contains(expect),
            "[{tag}] 应报 E-ATTR-UNSUPPORTED 并说明未实现：{err}"
        );
    }
}
