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

/// GL-04e S2/S3 证据：`#[internal]` 常量不只禁止普通值引用，跨包出现在结构体字段的
/// 数组长度与位域宽度常量表达式里同样必须在引用点报 `E-ITEM-INTERNAL`。
#[test]
fn cross_package_internal_const_in_length_and_bit_width_is_rejected() {
    const LIBA_WIDTHS: &str = r#"#[internal]
const LIBA_LEN: usize = 4

#[internal]
const LIBA_BITS: u8 = 3
"#;
    let cases: &[(&str, &str, &str)] = &[
        (
            "length",
            "struct Buf {\n    data: [u8; LIBA_LEN],\n}\n\nfn main() i64 {\n    let b: Buf = Buf([0u8; 4])\n    return b.data[0] as i64\n}\n",
            "`LIBA_LEN` 是包 `liba` 的 `#[internal]` 常量，不能从包 `app` 访问",
        ),
        (
            "bit_width",
            "struct Reg {\n    bits: u8 : LIBA_BITS,\n}\n\nfn main() i64 {\n    let r: Reg = Reg(1u8)\n    return r.bits as i64\n}\n",
            "`LIBA_BITS` 是包 `liba` 的 `#[internal]` 常量，不能从包 `app` 访问",
        ),
    ];
    for (tag, app, expect) in cases {
        let (entry, _) = two_package_tree(
            &format!("internal_const_{tag}"),
            LIBA_WIDTHS,
            &format!("{app}"),
        );
        let home = target_home(&format!("internal_const_{tag}"));
        let (c, _, err) = run_env(&home, &["--check", entry.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 跨包 internal 常量应被拒：{err}");
        assert!(
            err.contains("E-ITEM-INTERNAL"),
            "[{tag}] 应报 E-ITEM-INTERNAL：{err}"
        );
        assert!(
            err.contains(expect),
            "[{tag}] 诊断应点名 internal 常量、属包与引用包：{err}"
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

// ---------------------------------------------------------------------------- S3：测试固化 + 回归

/// 三包树：`app` → `liba` → `libb`（transitive；`libb` 无依赖）。
/// 返回 (入口 `app/src/main.man`, app 目录, liba 目录)。
fn three_package_tree(
    tag: &str,
    libb_man: &str,
    liba_man: &str,
    app_man: &str,
) -> (PathBuf, PathBuf, PathBuf) {
    let root = prepare(tag);
    write(
        &root,
        "app/mans.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nliba = { path = \"../liba\" }\n",
    );
    write(
        &root,
        "liba/mans.toml",
        "[package]\nname = \"liba\"\nversion = \"0.1.0\"\n\n[dependencies]\nlibb = { path = \"../libb\" }\n",
    );
    write(
        &root,
        "libb/mans.toml",
        "[package]\nname = \"libb\"\nversion = \"0.1.0\"\n",
    );
    write(&root, "libb/src/libb.mans", libb_man);
    write(&root, "liba/src/liba.mans", liba_man);
    write(&root, "app/src/main.man", &format!("{HDR}{app_man}"));
    (
        root.join("app").join("src").join("main.man"),
        root.join("app"),
        root.join("liba"),
    )
}

/// libb：公开函数 + `#[internal]` 函数（transitive 用例共用的最小依赖）。
const LIBB_SRC: &str = r#"#[internal]
fn libb_secret(x: i64) i64 {
    return x + 100
}

fn libb_pub(x: i64) i64 {
    return x * 3
}
"#;

/// S3 正例：transitive 依赖 `app → liba → libb`——app 直接调用 libb 的公开 API（transitive 依赖包被
/// 加载 + 运行期正确）；liba 的公开函数内部调用 libb 公开函数正常（同包/公开 API 可用）。
#[test]
fn transitive_dependencies_load_and_run() {
    let (entry, _app_dir, _liba_dir) = three_package_tree(
        "trans_ok",
        LIBB_SRC,
        r#"fn liba_via_pub(x: i64) i64 {
    return libb_pub(x)
}
"#,
        r#"fn main() i64 {
    let a: i64 = libb_pub(4i64)
    let b: i64 = liba_via_pub(5i64)
    if a != 12i64 { return 1i64 }
    if b != 15i64 { return 2i64 }
    return 0i64
}
"#,
    );
    let home = target_home("trans_ok");
    let (c, _, err) = run_env(&home, &["--run", entry.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "transitive 依赖包的公开 API 应可加载并运行正确：{err}"
    );
}

/// S3 负例：transitive——app 直接使用 libb（孙依赖）的 `#[internal]` 函数 → `E-ITEM-INTERNAL`，
/// 属包 `libb`、引用包 `app`。
#[test]
fn transitive_internal_used_from_app_is_rejected() {
    let (entry, _app_dir, _liba_dir) = three_package_tree(
        "trans_app_internal",
        LIBB_SRC,
        r#"fn liba_via_pub(x: i64) i64 {
    return libb_pub(x)
}
"#,
        r#"fn main() i64 {
    let a: i64 = libb_secret(1i64)
    return a
}
"#,
    );
    let home = target_home("trans_app_internal");
    let (c, _, err) = run_env(&home, &["--check", entry.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "app 用孙依赖的 internal 应被拒：{err}");
    assert!(
        err.contains("E-ITEM-INTERNAL")
            && err.contains("`libb_secret` 是包 `libb` 的 `#[internal]` 函数，不能从包 `app` 访问"),
        "应报 E-ITEM-INTERNAL 并点名属包 libb / 引用包 app：{err}"
    );
}

/// S3 负例：transitive——中间包 liba 自己引用 libb 的 `#[internal]` 函数 → `E-ITEM-INTERNAL`，
/// 属包 `libb`、引用包 `liba`，且 span 落在 `liba.mans`（不是入口 `main.man`）。
#[test]
fn transitive_internal_used_from_intermediate_package_is_rejected() {
    let (entry, _app_dir, liba_dir) = three_package_tree(
        "trans_mid_internal",
        LIBB_SRC,
        r#"fn liba_via_secret(x: i64) i64 {
    return libb_secret(x)
}
"#,
        r#"fn main() i64 {
    let a: i64 = liba_via_secret(1i64)
    return a
}
"#,
    );
    let home = target_home("trans_mid_internal");
    let (c, _, err) = run_env(&home, &["--check", entry.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "中间包 liba 用 libb internal 应被拒：{err}");
    assert!(
        err.contains("E-ITEM-INTERNAL")
            && err
                .contains("`libb_secret` 是包 `libb` 的 `#[internal]` 函数，不能从包 `liba` 访问"),
        "应报 E-ITEM-INTERNAL 并点名属包 libb / 引用包 liba：{err}"
    );
    let liba_file = liba_dir.join("src").join("liba.mans");
    let liba_name = liba_file
        .file_name()
        .expect("liba.mans")
        .to_string_lossy()
        .to_string();
    assert!(
        err.contains(&liba_name),
        "span 应落在 liba 源文件 `{liba_name}`：{err}"
    );
}

/// liba（S3 泛型 internal 用例）：`#[internal]` 泛型函数 + 泛型 struct；公开函数内部同包使用它们。
const LIBA_GENERIC_INTERNAL: &str = r#"#[internal]
fn liba_gen<T>(x: T) T {
    return x
}

#[internal]
struct LibAGen<T> {
    v: T,
}

fn liba_pub(x: i64) i64 {
    let g: LibAGen<i64> = LibAGen::<i64>(x)
    return liba_gen::<i64>(g.v)
}
"#;

/// S3 正例：依赖包公开函数内部使用本包 `#[internal]` 泛型函数 / 泛型 struct（同包允许），运行期正确。
#[test]
fn generic_internal_items_are_usable_within_package() {
    let (entry, _) = two_package_tree(
        "gen_same_pkg",
        LIBA_GENERIC_INTERNAL,
        r#"fn main() i64 {
    let a: i64 = liba_pub(41i64)
    if a != 41i64 { return 1i64 }
    return 0i64
}
"#,
    );
    let home = target_home("gen_same_pkg");
    let (c, _, err) = run_env(&home, &["--run", entry.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "同包 `#[internal]` 泛型函数/泛型 struct 应可用且运行正确：{err}"
    );
}

/// S3 负例：跨包使用 `#[internal]` 泛型函数（`liba_gen::<i64>`）/ 泛型 struct（`LibAGen::<i64>`）→
/// `E-ITEM-INTERNAL`（泛型不绕过包可见性）。
#[test]
fn generic_internal_items_are_rejected_cross_package() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "gen_fn",
            r#"fn main() i64 {
    let a: i64 = liba_gen::<i64>(2i64)
    return a
}
"#,
            "`liba_gen` 是包 `liba` 的 `#[internal]` 函数，不能从包 `app` 访问",
        ),
        (
            "gen_struct",
            r#"fn main() i64 {
    let g: LibAGen<i64> = LibAGen::<i64>(1i64)
    return g.v
}
"#,
            "`LibAGen` 是包 `liba` 的 `#[internal]` 类型，不能从包 `app` 访问",
        ),
    ];
    for (tag, app_man, expect) in cases {
        let (entry, _) =
            two_package_tree(&format!("gen_cross_{tag}"), LIBA_GENERIC_INTERNAL, app_man);
        let home = target_home(&format!("gen_cross_{tag}"));
        let (c, _, err) = run_env(&home, &["--check", entry.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 跨包 internal 泛型应被拒：{err}");
        assert!(
            err.contains("E-ITEM-INTERNAL") && err.contains(expect),
            "[{tag}] 应报 E-ITEM-INTERNAL 并点名项/属包/引用包：{err}"
        );
    }
}

/// S3：`lanc build` 端到端——app 依赖 liba：用公开 API → `lanc build` 成功，产物可运行且结果正确；
/// 改用 liba `#[internal]` → `lanc build` 退出 1 且 stderr 报 `E-ITEM-INTERNAL`（不只 `--check` 强制）。
#[test]
fn lanc_build_enforces_package_visibility() {
    let (entry, app_dir) = two_package_tree(
        "build_vis",
        r#"#[internal]
fn liba_internal(x: i64) i64 {
    return x + 2i64
}

fn liba_pub(x: i64) i64 {
    return x + 1i64
}
"#,
        r#"fn main() i64 {
    let a: i64 = liba_pub(4i64)
    if a != 5i64 { return 1i64 }
    return 0i64
}
"#,
    );
    let home = target_home("build_vis");
    let (c, out, err) = run_in_dir(&home, &app_dir, &["build"]);
    assert_eq!(c, Some(0), "用公开 API 的 `lanc build` 应成功：{out}{err}");
    let exe = if cfg!(windows) {
        app_dir.join("target").join("app.exe")
    } else {
        app_dir.join("target").join("app")
    };
    assert!(
        exe.is_file(),
        "`lanc build` 产物应在 target/app*：{}",
        exe.display()
    );
    let run = Command::new(&exe).output().expect("跑构建产物");
    assert_eq!(
        run.status.code(),
        Some(0),
        "构建产物应运行正确（stderr={}）",
        String::from_utf8_lossy(&run.stderr)
    );

    // 负例：入口改用 liba 的 `#[internal]` 函数 → `lanc build` 应失败并报 E-ITEM-INTERNAL。
    write(
        &app_dir,
        "src/main.man",
        &format!("{HDR}fn main() i64 {{\n    let a: i64 = liba_internal(4i64)\n    return a\n}}\n"),
    );
    let (c2, _out2, err2) = run_in_dir(&home, &app_dir, &["build"]);
    assert_eq!(c2, Some(1), "跨包 internal 的 `lanc build` 应失败：{err2}");
    assert!(
        err2.contains("E-ITEM-INTERNAL")
            && err2
                .contains("`liba_internal` 是包 `liba` 的 `#[internal]` 函数，不能从包 `app` 访问"),
        "`lanc build` 应报 E-ITEM-INTERNAL 并点名项/属包/引用包：{err2}"
    );
    let _ = entry;
}

/// S3 回归：无 `mans.toml` 的旧 `.mans` 拼接模式——同目录 `.mans` 的 `#[internal]` 项仍可用（旧行为不变），
/// 且不误报 `E-ITEM-INTERNAL`（包检查未启用 = 单包）。
#[test]
fn no_manifest_legacy_mans_internal_is_still_usable() {
    let root = prepare("legacy_no_manifest");
    write(
        &root,
        "helpers.mans",
        r#"#[internal]
fn legacy_secret(x: i64) i64 {
    return x + 7i64
}

const LEGACY_K: i64 = 3i64
"#,
    );
    write(
        &root,
        "main.man",
        &format!(
            "{HDR}fn main() i64 {{\n    let a: i64 = legacy_secret(2i64) + LEGACY_K\n    if a != 12i64 {{ return 1i64 }}\n    return 0i64\n}}\n"
        ),
    );
    let entry = root.join("main.man");
    let home = target_home("legacy_no_manifest");
    let (c, _, err) = run_env(&home, &["--run", entry.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "无 manifest 的旧 `.mans` 拼接模式（同包）应保持可用：{err}"
    );
    assert!(
        !err.contains("E-ITEM-INTERNAL"),
        "无 manifest 不应误报跨包 E-ITEM-INTERNAL：{err}"
    );
}

/// S3：公开 API 运行期正例（`use liba::liba_pub` 导入公开函数；liba 公开函数内部用本包
/// `#[internal]` helper/const，同包允许）→ `--run` 退出 0。
#[test]
fn public_api_with_internal_helpers_is_usable_via_use() {
    let (entry, _) = two_package_tree(
        "use_public",
        r#"#[internal]
fn liba_hidden(x: i64) i64 {
    return x + 9i64
}

#[internal]
const LIBA_PRIV: i64 = 4

fn liba_pub(x: i64) i64 {
    return liba_hidden(x) + LIBA_PRIV
}
"#,
        r#"use liba::liba_pub
fn main() i64 {
    let a: i64 = liba_pub(2i64)
    if a != 15i64 { return 1i64 }
    return 0i64
}
"#,
    );
    let home = target_home("use_public");
    let (c, _, err) = run_env(&home, &["--run", entry.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "`use liba::liba_pub` 公开 API 应可用且运行期正确：{err}"
    );
}
