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

    // codegen 符号层：`l.<f>$<args>`（D31：当前单包前缀 `l.` + 实参后缀）
    let (c, ir, err) = run_env(&home, &[], &["--emit-ir", sp]);
    assert_eq!(c, Some(0), "--emit-ir 应成功：{err}");
    assert!(
        ir.contains("@l.id$i64("),
        "IR 应含 mangled 符号 @l.id$i64：\n{ir}"
    );
    assert!(
        ir.contains("@l.id$u8("),
        "IR 应含 mangled 符号 @l.id$u8：\n{ir}"
    );
    assert!(
        ir.contains("@l.twice$i64("),
        "IR 应含 mangled 符号 @l.twice$i64：\n{ir}"
    );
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

    // 3) 约束：S5 已实现 `T: Copy/Send/Sync` 内建谓词；不满足 → E-TRAIT-BOUND
    let text = prog(
        &[r#"fn dup<T: Copy>(x: T) T {
    return x
}"#],
        r#"    let v: Vec<u8> = vec_new()
    let w: Vec<u8> = dup::<Vec<u8>>(v)
    return 0i64"#,
    );
    let src = source("neg", "generics_bound.man", &text);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "Copy 约束不满足应拒绝：{err}");
    assert!(err.contains("E-TRAIT-BOUND"), "应为 E-TRAIT-BOUND：{err}");
    assert!(err.contains("不满足约束"), "诊断应说明约束：{err}");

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

/// S2：泛型 struct（命名/元组/嵌套）+ `Name::<T>(...)` 构造 + 泛型 fn 返回泛型 struct +
/// `size_of::<Pair<...>>()` 布局；含去重（同实例只 1 份、预算 1 仍通过）。
#[test]
fn generic_structs_fields_nested_constructors_and_dedup() {
    prepare("struct");
    let home = target_home("struct");
    let text = prog(
        &[r#"struct Pair<T, U> {
    a: T,
    b: U,
}
struct Wrap<T>(T)
fn mk<T, U>(a: T, b: U) Pair<T, U> {
    let p: Pair<T, U> = Pair::<T, U>(a, b)
    return p
}"#],
        r#"    let p: Pair<i64, u8> = Pair::<i64, u8>(40i64, 2u8)
    let q: Pair<i64, u8> = mk::<i64, u8>(2i64, 0u8)
    let w: Wrap<Pair<i64, u8>> = Wrap::<Pair<i64, u8>>(p)
    if w.0.a != 40i64 { return 11i64 }
    if w.0.b != 2u8 { return 12i64 }
    if q.a + q.b as i64 != 2i64 { return 13i64 }
    if size_of::<Pair<i64, u8>>() != 16usize { return 14i64 }
    return 0i64"#,
    );
    let src = source("struct", "generic_struct_pos.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{out}{err}");

    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    assert!(
        mir.contains("Pair$i64$u8"),
        "MIR 应含实例类型 Pair$i64$u8：\\n{mir}"
    );
    assert!(mir.contains("Wrap$"), "MIR 应含嵌套实例 Wrap$...：\\n{mir}");
    assert!(mir.contains("mk$i64$u8"), "MIR 应含泛型 fn 实例 mk$i64$u8");

    let (c, ir, err) = run_env(&home, &[], &["--emit-ir", sp]);
    assert_eq!(c, Some(0), "--emit-ir 应成功：{err}");
    assert!(
        ir.contains("@l.mk$i64$u8("),
        "IR 符号应为 @l.mk$i64$u8：\\n{ir}"
    );

    // 去重：本程序不同实例恰为 3 个（Pair$i64$u8、Wrap$Pair...、mk$i64$u8；Pair 多处使用只算 1 个）。
    // 预算 3 应通过（若去重失效，会 >3 而报 E-MONO-BUDGET）；预算 2 应失败。
    let (c, _, err) = run_env(&home, &[("MAN_MONO_MAX_INSTANCES", "3")], &["--check", sp]);
    assert_eq!(c, Some(0), "去重后实例数=3，预算 3 应通过：{err}");
    let (c, _, err) = run_env(&home, &[("MAN_MONO_MAX_INSTANCES", "2")], &["--check", sp]);
    assert_eq!(c, Some(1), "实例数=3 > 预算 2 应失败：{err}");
    assert!(err.contains("E-MONO-BUDGET"), "应报 E-MONO-BUDGET：{err}");
}

/// S2 负例/预算：泛型 struct arity 错 → E-TYPE-MISMATCH；第二个不同类型实例超预算 → E-MONO-BUDGET；
/// 泛型 struct 带约束 → S5 前明确 E-UNSUPPORTED。
#[test]
fn generic_struct_negative_and_budget() {
    prepare("structneg");
    let home = target_home("structneg");

    // arity：Pair 需要 2 个实参，只给 1 个
    let text = prog(
        &[r#"struct Pair<T, U> {
    a: T,
    b: U,
}"#],
        r#"    let p: Pair<i64> = Pair::<i64>(1i64, 2i64)
    return 0i64"#,
    );
    let src = source("structneg", "struct_arity.man", &text);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "泛型 struct arity 错应失败：{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "应为 E-TYPE-MISMATCH：{err}"
    );
    assert!(err.contains("需要 2 个类型实参"), "应说明 arity：{err}");

    // 预算：两个不同类型实参的 Pair + 每 crate 实例上限 1 → 第 2 个触发 E-MONO-BUDGET
    let text2 = prog(
        &[r#"struct Pair<T> {
    a: T,
    b: T,
}"#],
        r#"    let p: Pair<i64> = Pair::<i64>(1i64, 2i64)
    let q: Pair<u8> = Pair::<u8>(1u8, 2u8)
    return 0i64"#,
    );
    let src2 = source("structneg", "struct_budget.man", &text2);
    let sp2 = src2.to_str().expect("utf8");
    let (c, _, err) = run_env(&home, &[], &["--check", sp2]);
    assert_eq!(c, Some(0), "默认预算应通过：{err}");
    let (c, _, err) = run_env(&home, &[("MAN_MONO_MAX_INSTANCES", "1")], &["--check", sp2]);
    assert_eq!(c, Some(1), "超预算应失败：{err}");
    assert!(err.contains("E-MONO-BUDGET"), "应报 E-MONO-BUDGET：{err}");

    // 约束：泛型 struct 带约束在实例化时校验；不满足 → E-TRAIT-BOUND
    let text3 = prog(
        &[r#"struct S<T: Copy> {
    x: T,
}"#],
        r#"    let v: Vec<u8> = vec_new()
    let s: S<Vec<u8>> = S::<Vec<u8>>(v)
    return 0i64"#,
    );
    let src3 = source("structneg", "struct_bound.man", &text3);
    let (c, _, err) = run_env(&home, &[], &["--check", src3.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "struct 约束不满足应拒绝：{err}");
    assert!(err.contains("E-TRAIT-BOUND"), "应为 E-TRAIT-BOUND：{err}");
    assert!(err.contains("不满足约束"), "诊断应说明约束：{err}");
}

/// S3：泛型 impl（固有 `impl<T> Pair<T,T>` / 模式 `impl<T> Pair<T,i64>` / trait `impl<T> Bump for Wrap<T>`）、
/// 方法/关联函数（`Pair::<i64,i64>::new`）/ trait 静态分派；模式不匹配的实例不生成该 impl。
#[test]
fn generic_impls_methods_assoc_and_trait_dispatch() {
    prepare("impl");
    let home = target_home("impl");
    let text = prog(
        &[r#"struct Pair<T, U> {
    a: T,
    b: U,
}
struct Wrap<T>(T)
trait Bump {
    fn bump(&self, d: i64) i64
}
impl<T> Pair<T, T> {
    fn first(&self) T {
        return self.a
    }
    fn new(a: T, b: T) Pair<T, T> {
        return Pair::<T, T>(a, b)
    }
}
impl<T> Pair<T, i64> {
    fn bval(&self) i64 {
        return self.b
    }
}
impl<T> Bump for Wrap<T> {
    fn bump(&self, d: i64) i64 {
        return d + 1i64
    }
}"#],
        r#"    let p: Pair<i64, i64> = Pair::<i64, i64>::new(40i64, 2i64)
    let q: Pair<i64, u8> = Pair::<i64, u8>(5i64, 6u8)
    let w: Wrap<i64> = Wrap::<i64>(0i64)
    let t: i64 = w.bump(41i64)
    if p.first() != 40i64 { return 11i64 }
    if p.bval() != 2i64 { return 12i64 }
    if t != 42i64 { return 13i64 }
    if q.a != 5i64 { return 14i64 }
    return 0i64"#,
    );
    let src = source("impl", "generic_impl_pos.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{out}{err}");

    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    assert!(
        mir.contains("inherent_Pair$i64$i64_first"),
        "应生成实例方法 inherent_Pair$i64$i64_first：\n{mir}"
    );
    assert!(
        mir.contains("assoc_Pair$i64$i64_new"),
        "应生成实例关联函数 assoc_Pair$i64$i64_new：\n{mir}"
    );
    assert!(
        mir.contains("inherent_Pair$i64$i64_bval"),
        "模式 impl<T> Pair<T,i64> 应匹配 Pair<i64,i64>：\n{mir}"
    );
    assert!(
        mir.contains("impl_Bump_Wrap$i64_bump"),
        "应生成 trait 实例方法 impl_Bump_Wrap$i64_bump：\n{mir}"
    );
    // 模式不匹配：impl<T> Pair<T, i64> 不应给 Pair<i64, u8> 生成 bval
    assert!(
        !mir.contains("inherent_Pair$i64$u8_bval"),
        "Pair<i64,u8> 不满足 Pair<T,i64> 模式，不应生成 bval：\n{mir}"
    );

    // 负例：对 Pair<i64,u8> 调 bval() → E-METHOD-NOT-FOUND
    let neg = prog(
        &[r#"struct Pair<T, U> {
    a: T,
    b: U,
}
impl<T> Pair<T, i64> {
    fn bval(&self) i64 {
        return self.b
    }
}"#],
        r#"    let q: Pair<i64, u8> = Pair::<i64, u8>(5i64, 6u8)
    return q.bval()"#,
    );
    let nsrc = source("impl", "generic_impl_pattern_neg.man", &neg);
    let (c, _, err) = run_env(&home, &[], &["--check", nsrc.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "模式不匹配的方法调用应失败：{err}");
    assert!(
        err.contains("E-METHOD-NOT-FOUND"),
        "应为 E-METHOD-NOT-FOUND：{err}"
    );

    // 负例：方法级类型参数（S3 后续切片）→ 明确 E-UNSUPPORTED（不静默）
    let mgen = prog(
        &[r#"struct S {
    x: i64,
}
impl S {
    fn id<U>(&self, y: U) U {
        return y
    }
}"#],
        r#"    return 0i64"#,
    );
    let msrc = source("impl", "generic_method_neg.man", &mgen);
    let (c, _, err) = run_env(&home, &[], &["--check", msrc.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "方法级泛型参数应明确拒绝：{err}");
    assert!(err.contains("E-UNSUPPORTED"), "应为 E-UNSUPPORTED：{err}");
    assert!(err.contains("泛型方法"), "诊断应说明泛型方法：{err}");
}

/// S4：泛型 enum（`Maybe<T>`/`Either<A,B>`）+ `Name::<T>::Variant` 构造 + `match` 显式实参模式 +
/// 泛型 fn 返回泛型 enum + 泛型 enum 的 impl 方法；负例：arity 错 / 缺 turbofish 不静默。
#[test]
fn generic_enums_construct_match_and_impl() {
    prepare("enum");
    let home = target_home("enum");
    let text = prog(
        &[r#"enum Maybe<T> {
    Some(T),
    None,
}
enum Either<A, B> {
    Left(A),
    Right(B),
}
fn mk<T>(x: T) Maybe<T> {
    return Maybe::<T>::Some(x)
}
impl<T> Maybe<T> {
    fn tag(&self) i64 {
        return 7i64
    }
}"#],
        r#"    let a: Maybe<i64> = Maybe::<i64>::Some(38i64)
    let b: Maybe<i64> = Maybe::<i64>::None
    let e: Either<i64, u8> = Either::<i64, u8>::Left(2i64)
    let m: Maybe<i64> = mk::<i64>(3i64)
    let v: i64 = match a { Maybe::<i64>::Some(x) => x, Maybe::<i64>::None => 0i64 }
    let w: i64 = match b { Maybe::<i64>::Some(x) => x, Maybe::<i64>::None => 1i64 }
    let z: i64 = match e { Either::<i64, u8>::Left(x) => x, Either::<i64, u8>::Right(y) => y as i64 }
    let u: i64 = match m { Maybe::<i64>::Some(x) => x, Maybe::<i64>::None => 0i64 }
    if v + w + z + u != 44i64 { return 11i64 }
    if a.tag() != 7i64 { return 12i64 }
    return 0i64"#,
    );
    let src = source("enum", "generic_enum_pos.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{out}{err}");

    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    assert!(mir.contains("Maybe$i64"), "MIR 应含 Maybe$i64：\n{mir}");
    assert!(
        mir.contains("Either$i64$u8"),
        "MIR 应含 Either$i64$u8：\n{mir}"
    );
    assert!(mir.contains("mk$i64"), "MIR 应含 mk$i64");
    assert!(
        mir.contains("inherent_Maybe$i64_tag"),
        "泛型 enum 的 impl 方法应实例化：\n{mir}"
    );

    // 负例：泛型 enum arity 错 → E-TYPE-MISMATCH
    let neg = prog(
        &[r#"enum Maybe<T> {
    Some(T),
    None,
}"#],
        r#"    let a: Maybe<i64, u8> = Maybe::<i64, u8>::None
    return 0i64"#,
    );
    let nsrc = source("enum", "generic_enum_arity.man", &neg);
    let (c, _, err) = run_env(&home, &[], &["--check", nsrc.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "泛型 enum arity 错应失败：{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "应为 E-TYPE-MISMATCH：{err}"
    );
    assert!(err.contains("需要 1 个类型实参"), "应说明 arity：{err}");

    // 负例：泛型 enum 变体缺 turbofish → 不得静默通过
    let neg2 = prog(
        &[r#"enum Maybe<T> {
    Some(T),
    None,
}"#],
        r#"    let a: Maybe<i64> = Maybe::Some(1i64)
    return 0i64"#,
    );
    let nsrc2 = source("enum", "generic_enum_noturbo.man", &neg2);
    let (c, _, err) = run_env(&home, &[], &["--check", nsrc2.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "泛型 enum 变体缺 turbofish 不应通过：{err}");
}

/// S5：`T: Copy/Send/Sync` 内建约束（正例/负例）、未知约束 E-UNSUPPORTED、泛型 impl 约束、
/// 8MiB 估算体量预算（MAN_MONO_MAX_BYTES）。
#[test]
fn generic_bounds_copy_send_sync_and_bytes_budget() {
    prepare("bounds");
    let home = target_home("bounds");

    // 正例：Copy（i64 / 泛型 struct 实例）+ Send + Sync + 带约束的泛型 impl
    let text = prog(
        &[r#"struct Pair<T, U> {
    a: T,
    b: U,
}
fn dup<T: Copy>(x: T) T {
    return x
}
fn need_send<T: Send>(x: T) i64 {
    let _ = x
    return 1i64
}
fn need_sync<T: Sync>(x: T) i64 {
    let _ = x
    return 2i64
}
impl<T: Copy> Pair<T, T> {
    fn first(&self) T {
        return self.a
    }
}"#],
        r#"    let a: i64 = dup::<i64>(40i64)
    let p: Pair<i64, i64> = Pair::<i64, i64>(1i64, 2i64)
    if p.first() != 1i64 { return 11i64 }
    let q: Pair<i64, i64> = dup::<Pair<i64, i64>>(p)
    let s1: i64 = need_send::<i64>(1i64)
    let s2: i64 = need_send::<Pair<i64, i64>>(q)
    let y1: i64 = need_sync::<i64>(1i64)
    if a + s1 + s2 + y1 != 44i64 { return 12i64 }
    return 0i64"#,
    );
    let src = source("bounds", "bounds_pos.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "bounds 正例 --run 应 exit 0：{out}{err}");

    // 负例：Send 不满足（裸指针 *mut i64 非 Send）→ E-TRAIT-BOUND
    let neg = prog(
        &[r#"fn need_send<T: Send>(x: T) i64 {
    let _ = x
    return 0i64
}"#],
        r#"    let mut z: i64 = 0i64
    let p: *mut i64 = &mut z as *mut i64
    return need_send::<*mut i64>(p)"#,
    );
    let nsrc = source("bounds", "bounds_send_neg.man", &neg);
    let (c, _, err) = run_env(&home, &[], &["--check", nsrc.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "非 Send 类型应被拒：{err}");
    assert!(err.contains("E-TRAIT-BOUND"), "应为 E-TRAIT-BOUND：{err}");
    assert!(err.contains("T: Send"), "诊断应指出约束：{err}");

    // 负例：未知约束（用户 trait bound 尚未支持）→ E-UNSUPPORTED（不静默）
    let neg2 = prog(
        &[r#"fn f<T: Display>(x: T) i64 {
    let _ = x
    return 0i64
}"#],
        r#"    return f::<i64>(1i64)"#,
    );
    let nsrc2 = source("bounds", "bounds_unknown.man", &neg2);
    let (c, _, err) = run_env(&home, &[], &["--check", nsrc2.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "未知约束应明确拒绝：{err}");
    assert!(err.contains("E-UNSUPPORTED"), "应为 E-UNSUPPORTED：{err}");
    assert!(err.contains("尚未支持"), "诊断应说明约束暂不支持：{err}");

    // 8MiB 估算体量预算：MAN_MONO_MAX_BYTES=1 → E-MONO-BUDGET
    let (c, _, err) = run_env(&home, &[("MAN_MONO_MAX_BYTES", "1")], &["--check", sp]);
    assert_eq!(c, Some(1), "IR 体量预算超限应失败：{err}");
    assert!(err.contains("E-MONO-BUDGET"), "应报 E-MONO-BUDGET：{err}");
    assert!(err.contains("IR 体量"), "诊断应说明体量预算：{err}");
}
