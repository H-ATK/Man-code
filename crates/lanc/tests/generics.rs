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

/// 负例：类型实参个数不符 → `E-TYPE-MISMATCH`；无法从实参推断且无默认的泛型函数调用 → 失败并提示 turbofish；
/// 约束（`T: Copy`）不满足 → `E-TRAIT-BOUND`；泛型函数带 `#[no_mangle]` → 拒绝。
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
    assert!(err.contains("需要 1 个泛型实参"), "诊断应说明 arity：{err}");

    // 2) 无法推断（无实参、无默认）：不得猜类型，提示显式 turbofish
    let text = prog(
        &[r#"fn make<T>() T {
    loop { }
}"#],
        r#"    let a = make()
    return a"#,
    );
    let src = source("neg", "generics_notinfer.man", &text);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "无法推断的调用不应通过：{err}");
    assert!(
        err.contains("无法推断") && err.contains("显式"),
        "应说明无法推断并提示显式 turbofish：{err}"
    );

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
    assert!(err.contains("需要 2 个泛型实参"), "应说明 arity：{err}");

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

    // 负例：方法级类型参数已支持；未声明的 trait bound 仍在声明期 E-UNSUPPORTED（不静默）。
    let mgen = prog(
        &[r#"struct S {
    x: i64,
}
impl S {
    fn id<U: Missing>(&self, y: U) U {
        return y
    }
}"#],
        r#"    return 0i64"#,
    );
    let msrc = source("impl", "generic_method_neg.man", &mgen);
    let (c, _, err) = run_env(&home, &[], &["--check", msrc.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "方法级泛型参数未知 bound 应明确拒绝：{err}");
    assert!(err.contains("E-UNSUPPORTED"), "应为 E-UNSUPPORTED：{err}");
    assert!(err.contains("尚未支持"), "诊断应说明未支持：{err}");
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
    assert!(err.contains("需要 1 个泛型实参"), "应说明 arity：{err}");

    // 负例：泛型 enum 变体无 turbofish 且实参无后缀/无法推断 → 不得静默猜测
    let neg2 = prog(
        &[r#"enum Maybe<T> {
    Some(T),
    None,
}"#],
        r#"    let a = Maybe::Some(1)
    return 0i64"#,
    );
    let nsrc2 = source("enum", "generic_enum_noturbo.man", &neg2);
    let (c, _, err) = run_env(&home, &[], &["--check", nsrc2.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "无法推断的泛型 enum 变体不应通过：{err}");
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

    // 负例：未声明的 trait 约束（用户 trait bound 只能引用已声明非泛型 trait）→ E-UNSUPPORTED（不静默）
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

/// GL-11a（2027-01-01）：类型参数默认值——`struct W<T = i64>` 裸类型/裸构造；`Pair<T, U = T>`/
/// `Chain<T, U = T, V = U>` 引用前面类型参数；`Boxed<T, C = Cell<T>>`；`ArrBuf<const N = 2, T = [u8; N]>`
/// 引用前面 const 参数；`Mixed<T = i64, const N = 3>`；显式实参覆盖；`--run` 结果与 MIR 实例名。
#[test]
fn type_param_defaults_run() {
    const TD_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
struct W<T = i64> { v: T }
struct Pair<T, U = T> { a: T, b: U }
struct Chain<T, U = T, V = U> { a: T, b: U, c: V }
struct Triple<T = i64, U = i64, V = u8> { x: T, y: U, z: V }
struct Cell<T> { v: T }
struct Boxed<T, C = Cell<T>> { x: T, c: C }
struct ArrBuf<const N: usize = 2, T = [u8; N]> { data: T }
struct Mixed<T = i64, const N: usize = 3> { v: [T; N] }
struct After<T, U = i64> { a: T, b: U }
fn take(w: W) i64 {
    return w.v
}
fn main() i64 {
    let a: W = W(3i64)
    let b: W<i64> = W::<i64>(4i64)
    let c: W<u8> = W::<u8>(5u8)
    let p: Pair<i64> = Pair::<i64>(1i64, 2i64)
    let ch: Chain<i64> = Chain::<i64>(1i64, 2i64, 3i64)
    let t: Triple = Triple(1i64, 2i64, 3u8)
    let bx: Boxed<i64> = Boxed::<i64>(7i64, Cell::<i64>(8i64))
    let ab: ArrBuf = ArrBuf([1u8, 2u8])
    let m: Mixed = Mixed([1i64, 2i64, 3i64])
    let a2: After<u8> = After::<u8>(9u8, 10i64)
    if size_of::<W>() != 8usize { return 1i64 }
    if size_of::<W<u8>>() != 1usize { return 2i64 }
    if size_of::<Pair<i64>>() != 16usize { return 3i64 }
    if size_of::<Chain<i64>>() != 24usize { return 4i64 }
    if size_of::<Triple>() != 24usize { return 5i64 }
    if size_of::<Boxed<i64>>() != 16usize { return 6i64 }
    if size_of::<ArrBuf>() != 2usize { return 7i64 }
    if size_of::<Mixed>() != 24usize { return 8i64 }
    if take(a) != 3i64 { return 9i64 }
    if b.v != 4i64 || c.v != 5u8 { return 10i64 }
    if p.b != 2i64 || ch.c != 3i64 || t.z != 3u8 || bx.c.v != 8i64 { return 11i64 }
    if ab.data[1] != 2u8 || m.v[2] != 3i64 || a2.b != 10i64 { return 12i64 }
    return 0i64
}
"#;
    let home = target_home("tdefault");
    let src = source("tdefault", "type_param_defaults.man", TD_SRC);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "类型参数默认值程序应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "W$i64",
        "W$u8",
        "Pair$i64$i64",
        "Chain$i64$i64$i64",
        "Triple$i64$i64$u8",
        "Cell$i64",
        "Boxed$i64$g$Cell$i64",
        "ArrBuf$k2",
        "Mixed$i64$k3",
        "After$u8$i64",
    ] {
        assert!(
            mir.contains(inst),
            "MIR 应含默认类型实例 {inst}（类型默认值绑定/去重）：\n{mir}"
        );
    }
}

/// GL-11a：类型参数默认值负例——arity/非尾部/前向引用/函数裸调用缺默认实参/函数默认值前向引用/impl 默认值/未知默认类型/const 参数无默认。
#[test]
fn type_param_defaults_diagnostics() {
    prepare("tdefneg");
    let home = target_home("tdefneg");
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "td_arity",
            "struct P<T, U> { a: T, b: U }\nfn main() i64 {\n    let p: P<i64> = P::<i64>(1i64, 2i64)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "需要 2 个泛型实参（2 类型 + 0 const），这里给了 1",
        ),
        (
            "td_nontrailing",
            "struct S<T = i64, U> { a: T, b: U }\nfn main() i64 {\n    let s: S = S(1, 2)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "无法推断泛型类型 `S` 的泛型实参",
        ),
        (
            "td_fwd",
            "struct P<T = U, U = i64> { a: T, b: U }\nfn main() i64 {\n    let p: P = P(1i64, 2i64)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "类型参数 `T` 的默认值引用了后面的类型参数 `U`",
        ),
        // 2027-01-02：裸调用先从实参推断类型；无后缀整数字面量不猜测，缺省且无默认值仍报无法推断。
        (
            "td_fn_bare_missing",
            "fn f<T = i64, U>(x: T, y: U) T {\n    return x\n}\nfn main() i64 {\n    return f(1, 2)\n}\n",
            "E-TYPE-MISMATCH",
            "无法推断泛型函数 `f` 的泛型实参",
        ),
        (
            "td_fn_fwd",
            "fn f<T = U, U = i64>(x: T, y: U) T {\n    return x\n}\nfn main() i64 {\n    return f(1i64, 2i64)\n}\n",
            "E-TYPE-MISMATCH",
            "类型参数 `T` 的默认值引用了后面的类型参数 `U`",
        ),
        (
            "td_impl",
            "struct W<T = i64> { v: T }\nimpl<T = i64> W<T> {\n    fn get(self) T { return self.v }\n}\nfn main() i64 {\n    let w: W = W(3i64)\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "impl 的类型参数 `T` 带默认值",
        ),
        (
            "td_unknown",
            "struct W<T = Nope> { v: T }\nfn main() i64 {\n    let w: W = W(1i64)\n    return 0i64\n}\n",
            "E-TYPE-UNKNOWN",
            "还没有类型 `Nope`",
        ),
        (
            "td_const_no_default",
            "struct S<T = i64, const N: usize> { v: [T; N] }\nfn main() i64 {\n    let s: S = S([1i64, 2i64])\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "无法推断泛型类型 `S` 的泛型实参",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source("tdefneg", name, text);
        let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "{name} 应失败：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "{name} 应报 {code} +「{needle}」：{err}"
        );
    }
}

/// GL-11a（2027-01-01）：默认泛型类型的裸路径/裸模式——`Opt::Some(..)`/`Opt::None`、`Maybe::A/B`、
/// `Arr::Data(..)`（const 默认）、`Arr2::Data(..)`（const+类型默认）、`W::make(..)`（关联函数）；
/// `if let`/`match`/`let ... else` 裸模式按默认值实例化；显式非默认仍用 turbofish。
#[test]
fn bare_generic_default_paths_run() {
    const BARE_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
struct W<T = i64> { v: T }
impl<T> W<T> {
    fn make(v: T) W<T> {
        return W::<T>(v)
    }
    fn get(self) T {
        return self.v
    }
}
enum Opt<T = i64> { Some(T), None }
enum Maybe<T = i64, U = u8> { A(T), B(U), None }
enum Arr<const N: usize = 2> { Data([u8; N]), Empty }
enum Arr2<const N: usize = 2, T = u8> { Data([T; N]), Empty }
fn main() i64 {
    let a: Opt = Opt::Some(5i64)
    let b: Opt = Opt::None
    let ma: Maybe = Maybe::A(1i64)
    let mb: Maybe = Maybe::B(2u8)
    let ad: Arr = Arr::Data([1u8, 2u8])
    let a2: Arr2 = Arr2::Data([3u8, 4u8])
    let w: W = W::make(7i64)
    let mut got: i64 = 0i64
    if let Opt::Some(n) = a {
        got = n
    }
    let v: i64 = match b {
        Opt::Some(n) => n,
        Opt::None => -1i64,
    }
    let d: i64 = match ad {
        Arr::Data(xs) => xs[1] as i64,
        Arr::Empty => -1i64,
    }
    let x: i64 = match ma {
        Maybe::A(n) => n,
        Maybe::B(_) => 0i64,
        Maybe::None => -1i64,
    }
    let y: i64 = match mb {
        Maybe::A(n) => n,
        Maybe::B(u) => u as i64,
        Maybe::None => -1i64,
    }
    let z: i64 = match a2 {
        Arr2::Data(xs) => xs[0] as i64,
        Arr2::Empty => -1i64,
    }
    if got != 5i64 { return 1i64 }
    if v != -1i64 { return 2i64 }
    if d != 2i64 { return 3i64 }
    if x != 1i64 || y != 2i64 || z != 3i64 { return 4i64 }
    if w.get() != 7i64 { return 5i64 }
    return 0i64
}
"#;
    let home = target_home("barepaths");
    let src = source("barepaths", "bare_generic_paths.man", BARE_SRC);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "裸泛型默认路径/模式程序应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["Opt$i64", "Maybe$i64$u8", "Arr$k2", "Arr2$k2$u8", "W$i64"] {
        assert!(mir.contains(inst), "MIR 应含裸路径默认实例 {inst}：\n{mir}");
    }
}

/// GL-11a：默认泛型裸路径/裸模式负例——无默认值枚举/部分默认/无默认值关联函数/
/// 实参推断与 `Opt<u8>` 注解冲突（`let` 注解不再算“无法推断”，实参优先）。
/// （裸泛型枚举模式已可由 scrutinee 类型推断，见 `generic_enum_pattern_infer` 正例。）
#[test]
fn bare_generic_default_paths_diagnostics() {
    prepare("bareneg");
    let home = target_home("bareneg");
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "bare_enum_nodefault",
            "enum Plain<T> { A(T), B }\nfn main() i64 {\n    let p = Plain::A(1)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "无法推断泛型枚举 `Plain` 的泛型实参",
        ),
        (
            "bare_partial_default",
            "enum P<T, U = i64> { A(T), B(U) }\nfn main() i64 {\n    let p = P::A(1)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "无法推断泛型枚举 `P` 的泛型实参",
        ),
        (
            "bare_assoc_nodefault",
            "struct Pair<T, U = T> { a: T, b: U }\nimpl<T, U> Pair<T, U> {\n    fn new(a: T, b: U) Pair<T, U> {\n        return Pair::<T, U>(a, b)\n    }\n}\nfn main() i64 {\n    let p = Pair::new(1, 2)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "无法推断泛型类型 `Pair` 的泛型实参",
        ),
        (
            "bare_uses_default",
            "enum Opt<T = i64> { Some(T), None }\nfn main() i64 {\n    let x: Opt<u8> = Opt::Some(1i64)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "Opt",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source("bareneg", name, text);
        let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "{name} 应失败：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "{name} 应报 {code} +「{needle}」：{err}"
        );
    }
}

/// GL-11a（2027-01-01）：**函数类型参数默认值 + 裸泛型函数调用**——`f<T = i64>` 可裸调用 `f(5i64)` 按默认值实例化
/// （`f$i64`）或显式 `f::<u8>(7u8)` 覆盖（`f$u8`）；`first<T = i64, U = T>` 尾部默认引用前参（`first$i64$i64`/
/// `first$i64$u8`）；`zeros<const N: usize = 3>`/`zb<const N: usize = BASE>` 裸调用按 const 默认（`zeros$k3`/
/// `zeros$k5`/`zb$k4`）；`pick<T = i64, const N: usize = 2>` 类型+const 组合默认（`pick$i64$k2`/`pick$u8$k3`）；
/// 函数体内泛型 struct 默认仍可用（`wmk`→`W$i64`/`W$u8`）；`--run` exit 0 + MIR 实例断言。
#[test]
fn fn_type_param_defaults_and_bare_calls_run() {
    const FN_DEFAULT_SRC: &str = r#"#[panic_handler]
fn on_panic() ! { loop { } }

const BASE: usize = 4
struct W<T = i64> { v: T }
fn f<T = i64>(x: T) T { return x }
fn first<T = i64, U = T>(a: T, b: U) T {
    let _ = b
    return a
}
fn zeros<const N: usize = 3>() [u8; N] { return [0u8; N] }
fn zb<const N: usize = BASE>() [u8; N] { return [0u8; N] }
fn pick<T = i64, const N: usize = 2>(x: T) T { return x }
fn wmk<T = i64>(x: T) W<T> { return W::<T>(x) }
fn main() i64 {
    if f(5i64) != 5i64 { return 1i64 }
    if f::<u8>(7u8) != 7u8 { return 2i64 }
    if f::<i64>(9i64) != 9i64 { return 3i64 }
    if first(1i64, 2i64) != 1i64 { return 4i64 }
    if first::<i64, u8>(11i64, 12u8) != 11i64 { return 5i64 }
    let z: [u8; 3] = zeros()
    if z[2] != 0u8 { return 6i64 }
    let z2: [u8; 5] = zeros::<5>()
    if z2[4] != 0u8 { return 7i64 }
    let zbv: [u8; 4] = zb()
    if zbv[3] != 0u8 { return 8i64 }
    if pick(6i64) != 6i64 { return 9i64 }
    if pick::<u8, 3>(7u8) != 7u8 { return 10i64 }
    let w: W = wmk(3i64)
    if w.v != 3i64 { return 11i64 }
    let w2: W<u8> = wmk::<u8>(4u8)
    if w2.v != 4u8 { return 12i64 }
    return 0i64
}"#;
    prepare("fndefault");
    let home = target_home("fndefault");
    let src = source("fndefault", "fn_type_defaults.man", FN_DEFAULT_SRC);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "函数类型参数默认值/裸调用程序应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "f$i64",
        "f$u8",
        "first$i64$i64",
        "first$i64$u8",
        "zeros$k3",
        "zeros$k5",
        "zb$k4",
        "pick$i64$k2",
        "pick$u8$k3",
        "wmk$i64",
        "wmk$u8",
        "W$i64",
        "W$u8",
    ] {
        assert!(
            mir.contains(inst),
            "MIR 应含函数默认值实例 {inst}：
{mir}"
        );
    }
}

/// GL-11a（2027-01-02）：const 泛型 trait impl 与声明期 coherence——
/// 1) `impl<const N: usize> Size for Buf<N>`/`impl<T: Copy, const N: usize> Size for Buf2<T, N>` 的 trait 方法
///    在多个 const 实例下返回正确 N（`--run`）；
/// 2) 有界泛型 impl（`impl<T: Copy> Bump for Wrap<T>`）与不重叠的具体 impl（`impl Bump for Wrap<String>`）
///    共存且各自分派正确；互不相交的具体实例（`Pair<4, 8>` 与 `impl<const N> .. Pair<N, N>` 不重叠）接受；
/// 3) 同 trait 的 impl Self 模式可覆盖同一具体类型（泛型/const 泛型 vs 泛型/具体、嵌套泛型）→
///    `E-RESOLVE-DUPLICATE` + coherence 文案，**声明期即拒绝（即使从未实例化）**；
/// 4) 未声明的 trait bound（`T: Ord`，`Ord` 未声明）声明期即 `E-UNSUPPORTED`（未实例化也不静默）。
#[test]
fn generic_impl_trait_dispatch_bounds_and_coherence() {
    prepare("coherence");
    let home = target_home("coherence");

    let pos = prog(
        &[r#"trait Size {
    fn sz(&self) usize
}
struct Buf<const N: usize> {
    data: [u8; N]
}
impl<const N: usize> Size for Buf<N> {
    fn sz(&self) usize {
        return N
    }
}
struct Buf2<T, const N: usize> {
    data: [T; N]
}
impl<T: Copy, const N: usize> Size for Buf2<T, N> {
    fn sz(&self) usize {
        return N
    }
}
struct Wrap<T>(T)
trait Bump {
    fn bump(&self) i64
}
impl<T: Copy> Bump for Wrap<T> {
    fn bump(&self) i64 {
        return 1i64
    }
}
impl Bump for Wrap<String> {
    fn bump(&self) i64 {
        return 2i64
    }
}
struct Pair<const A: usize, const B: usize> {
    v: usize
}
impl<const N: usize> Size for Pair<N, N> {
    fn sz(&self) usize {
        return N
    }
}
impl Size for Pair<4, 8> {
    fn sz(&self) usize {
        return 3usize
    }
}"#],
        r#"    let b: Buf<4> = Buf::<4>([0u8; 4])
    if b.sz() != 4usize { return 1i64 }
    let c: Buf<7> = Buf::<7>([0u8; 7])
    if c.sz() != 7usize { return 2i64 }
    let d: Buf2<u8, 5> = Buf2::<u8, 5>([0u8; 5])
    if d.sz() != 5usize { return 3i64 }
    let w: Wrap<u8> = Wrap::<u8>(3u8)
    if w.bump() != 1i64 { return 4i64 }
    let ws: Wrap<String> = Wrap::<String>(string_from("zz"))
    if ws.bump() != 2i64 { return 5i64 }
    let p: Pair<4, 8> = Pair::<4, 8>(9usize)
    if p.sz() != 3usize { return 6i64 }
    return 0i64"#,
    );
    let src = source("coherence", "impl_pos.man", &pos);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "泛型 impl 分派/约束正例应 exit 0：{out}{err}");

    let negs: Vec<(&str, &str)> = vec![
        (
            "ov_const2.man",
            r#"trait Size {
    fn sz(&self) usize
}
struct Buf<const N: usize> {
    data: [u8; N]
}
impl<const N: usize> Size for Buf<N> {
    fn sz(&self) usize { return N }
}
impl<const M: usize> Size for Buf<M> {
    fn sz(&self) usize { return M }
}"#,
        ),
        (
            "ov_const_concrete.man",
            r#"trait Size {
    fn sz(&self) usize
}
struct Buf<const N: usize> {
    data: [u8; N]
}
impl<const N: usize> Size for Buf<N> {
    fn sz(&self) usize { return N }
}
impl Size for Buf<4> {
    fn sz(&self) usize { return 44usize }
}"#,
        ),
        (
            "ov_type_concrete.man",
            r#"trait Bump {
    fn bump(&self) i64
}
struct Wrap<T>(T)
impl<T> Bump for Wrap<T> {
    fn bump(&self) i64 { return 1i64 }
}
impl Bump for Wrap<i64> {
    fn bump(&self) i64 { return 2i64 }
}"#,
        ),
        (
            "ov_nested.man",
            r#"trait Bump {
    fn bump(&self) i64
}
struct Wrap<T>(T)
impl<T> Bump for Wrap<Vec<T>> {
    fn bump(&self) i64 { return 1i64 }
}
impl Bump for Wrap<Vec<i64>> {
    fn bump(&self) i64 { return 2i64 }
}"#,
        ),
        (
            "ov_repeated_type.man",
            r#"trait Bump {
    fn bump(&self) i64
}
struct Tup<T, U> {
    a: T,
    b: U
}
impl<T> Bump for Tup<T, T> {
    fn bump(&self) i64 { return 1i64 }
}
impl Bump for Tup<i64, i64> {
    fn bump(&self) i64 { return 2i64 }
}"#,
        ),
        (
            "ov_repeated_const.man",
            r#"trait Size {
    fn sz(&self) usize
}
struct Pair<const A: usize, const B: usize> {
    v: usize
}
impl<const N: usize> Size for Pair<N, N> {
    fn sz(&self) usize { return N }
}
impl Size for Pair<4, 4> {
    fn sz(&self) usize { return 3usize }
}"#,
        ),
    ];
    for (name, body) in negs {
        let text = prog(&[body], "    return 0i64");
        let s = source("coherence", name, &text);
        let (c, _o, err) = run_env(&home, &[], &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 重叠 impl 应在声明期被拒：{err}");
        assert!(
            err.contains("E-RESOLVE-DUPLICATE") && err.contains("coherence"),
            "[{name}] 应为 E-RESOLVE-DUPLICATE + coherence：{err}"
        );
    }

    // 未声明的 trait 约束（`Ord` 未声明）：声明期即 E-UNSUPPORTED（不实例化也不静默）。
    let bad_bound = prog(
        &[r#"trait Size {
    fn sz(&self) usize
}
struct Buf<const N: usize> {
    data: [u8; N]
}
impl<T: Ord, const N: usize> Size for Buf<N> {
    fn sz(&self) usize { return N }
}"#],
        "    return 0i64",
    );
    let bs = source("coherence", "bad_bound_decl.man", &bad_bound);
    let (c, _o, err) = run_env(&home, &[], &["--check", bs.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "未知约束应在声明期明确拒绝：{err}");
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("尚未支持"),
        "应为 E-UNSUPPORTED + 尚未支持：{err}"
    );
}

/// GL-04b 收口：用户 trait bound（已声明的非泛型 trait）在函数/泛型 struct/泛型 impl 上
/// 按实际 impl 求解；泛型函数体里的 trait 方法在单态化后走具体类型分派。
#[test]
fn user_trait_bounds_solve_and_dispatch() {
    prepare("usertrait_pos");
    let home = target_home("usertrait_pos");
    let text = prog(
        &[r#"trait Show {
    fn show(&self) i64
}
trait Bump {
    fn bump(&self) i64
}
trait Size {
    fn sz(&self) usize
}
struct Leaf {
    v: i64,
}
impl Show for Leaf {
    fn show(&self) i64 { return self.v }
}
impl Bump for Leaf {
    fn bump(&self) i64 { return self.v + 1i64 }
}
struct Buf<const N: usize> {
    data: [u8; N],
}
impl<const N: usize> Size for Buf<N> {
    fn sz(&self) usize { return N }
}
struct Wrap<T> {
    inner: T,
}
impl<T: Show> Show for Wrap<T> {
    fn show(&self) i64 { return self.inner.show() + 10i64 }
}
fn show_it<T: Show>(x: T) i64 {
    return x.show()
}
fn bump_it<T: Bump + Copy>(x: T) i64 {
    return x.bump()
}
fn size_it<T: Size>(x: T) usize {
    return x.sz()
}
fn forward<U: Show>(x: U) i64 {
    return show_it::<U>(x)
}
struct Holder<T: Show> {
    item: T,
}
fn holder_value<T: Show>(h: Holder<T>) i64 {
    return h.item.show()
}"#],
        r#"    let leaf: Leaf = Leaf(7i64)
    if show_it::<Leaf>(leaf) != 7i64 { return 1i64 }
    let wrapped: Wrap<Leaf> = Wrap::<Leaf>(Leaf(5i64))
    if show_it::<Wrap<Leaf>>(wrapped) != 15i64 { return 2i64 }
    if forward::<Leaf>(Leaf(9i64)) != 9i64 { return 3i64 }
    if bump_it::<Leaf>(Leaf(3i64)) != 4i64 { return 4i64 }
    let holder: Holder<Leaf> = Holder::<Leaf>(Leaf(4i64))
    if holder_value::<Leaf>(holder) != 4i64 { return 5i64 }
    let buf: Buf<4> = Buf::<4>([0u8; 4])
    if size_it::<Buf<4>>(buf) != 4usize { return 6i64 }
    return 0i64"#,
    );
    let src = source("usertrait_pos", "user_trait_bounds_pos.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "用户 trait bound 正例应 exit 0：{out}{err}");
}

/// GL-04b 收口负例：未实现用户 trait、泛型 impl 的用户 bound 不满足、泛型 struct 的用户
/// bound 不满足均报 `E-TRAIT-BOUND`；未声明 trait 的 bound 仍声明期 `E-UNSUPPORTED`。
#[test]
fn user_trait_bounds_negative_diagnostics() {
    prepare("usertrait_neg");
    let home = target_home("usertrait_neg");
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "missing_impl.man",
            r#"trait Show {
    fn show(&self) i64
}
struct Nope {
    v: i64,
}
fn show_it<T: Show>(x: T) i64 {
    return x.show()
}"#,
            r#"    let n: Nope = Nope(1i64)
    return show_it::<Nope>(n)"#,
            "E-TRAIT-BOUND",
        ),
        (
            "generic_impl_bound.man",
            r#"trait Show {
    fn show(&self) i64
}
struct Leaf {
    v: i64,
}
impl Show for Leaf {
    fn show(&self) i64 { return self.v }
}
struct Wrap<T> {
    inner: T,
}
impl<T: Show> Show for Wrap<T> {
    fn show(&self) i64 { return self.inner.show() }
}
struct Nope {
    v: i64,
}
fn show_it<T: Show>(x: T) i64 {
    return x.show()
}"#,
            r#"    let n: Wrap<Nope> = Wrap::<Nope>(Nope(1i64))
    return show_it::<Wrap<Nope>>(n)"#,
            "E-TRAIT-BOUND",
        ),
        (
            "struct_bound.man",
            r#"trait Show {
    fn show(&self) i64
}
struct Nope {
    v: i64,
}
struct Holder<T: Show> {
    item: T,
}"#,
            r#"    let h: Holder<Nope> = Holder::<Nope>(Nope(1i64))
    return h.item.v"#,
            "E-TRAIT-BOUND",
        ),
        (
            "unknown_bound.man",
            r#"fn needs<T: Ord>(x: T) i64 {
    return 0i64
}"#,
            "    return 0i64",
            "E-UNSUPPORTED",
        ),
    ];
    for (name, parts, body, code) in cases {
        let text = prog(&[parts], body);
        let src = source("usertrait_neg", name, &text);
        let (c, out, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应报 {code}：{err}");
        if *code == "E-UNSUPPORTED" {
            assert!(
                err.contains("尚未支持") && err.contains("Ord"),
                "[{name}] 应说明未知 trait bound：{err}"
            );
        }
    }
}

/// GL-04b：裸泛型函数调用可从实参轻量类型推断类型实参（后缀字面量、已注解局部、
/// 显式泛型 struct 构造、非泛型函数返回、引用/转换/元组）；const 参数仍走默认值。
#[test]
fn implicit_generic_fn_type_inference_runs() {
    prepare("infer_pos");
    let home = target_home("infer_pos");
    let text = prog(
        &[r#"struct Leaf {
    v: i64,
}
struct Pair<T, U> {
    a: T,
    b: U,
}
fn id<T>(x: T) T {
    return x
}
fn first<T, U>(a: T, b: U) T {
    return a
}
fn wrap<T>(x: T) Option<T> {
    return Option::Some(x)
}
fn dup<T: Copy>(x: T) T {
    return x
}
fn copy_out<T: Copy>(x: &T) T {
    return *x
}
fn make_i64() i64 {
    return 5i64
}"#],
        r#"    let a: i64 = id(7i64)
    if a != 7i64 { return 1i64 }
    let b: u8 = id(2u8)
    if b != 2u8 { return 2i64 }
    let leaf: Leaf = id(Leaf(3i64))
    if leaf.v != 3i64 { return 3i64 }
    let c: i64 = first(4i64, 5u8)
    if c != 4i64 { return 4i64 }
    let o: Option<i64> = wrap(a)
    let _ = o
    let d: i64 = dup(6i64)
    if d != 6i64 { return 5i64 }
    let e: i64 = id(make_i64())
    if e != 5i64 { return 6i64 }
    let x: i64 = 8i64
    let f: i64 = id(x)
    if f != 8i64 { return 7i64 }
    let pair: Pair<i64, u8> = id(Pair::<i64, u8>(9i64, 10u8))
    if pair.a != 9i64 { return 8i64 }
    if pair.b != 10u8 { return 9i64 }
    let g = make_i64()
    let h: i64 = id(g)
    if h != 5i64 { return 10i64 }
    let ab: i64 = copy_out(&a)
    if ab != 7i64 { return 11i64 }
    return 0i64"#,
    );
    let src = source("infer_pos", "implicit_generic_call.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "隐式泛型实参推断正例应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "id$i64",
        "id$u8",
        "id$Leaf",
        "first$i64$u8",
        "wrap$i64",
        "dup$i64",
    ] {
        assert!(mir.contains(inst), "MIR 应含推断实例 {inst}：\n{mir}");
    }
}

/// GL-04b：推断出类型实参后仍必须通过既有类型检查；同一类型形参的两个实参不一致要拒绝。
#[test]
fn implicit_generic_fn_inference_rejects_mismatch() {
    prepare("infer_neg");
    let home = target_home("infer_neg");
    let text = prog(
        &[r#"fn same<T>(a: T, b: T) T {
    return a
}"#],
        r#"    return same(1i64, 2u8)"#,
    );
    let src = source("infer_neg", "implicit_mismatch.man", &text);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "推断后类型不一致应被拒：{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "应为 E-TYPE-MISMATCH：{err}"
    );
}

/// GL-04b：同名遮蔽后的新绑定若类型不可轻量推断，不能沿用被遮蔽变量的旧类型去猜类型实参。
#[test]
fn implicit_generic_inference_shadowed_unknown_local_fails_closed() {
    prepare("infer_shadow");
    let home = target_home("infer_shadow");
    let text = prog(
        &[r#"fn id<T>(x: T) T {
    return x
}"#],
        r#"    let x: u8 = 1u8
    let x = 1i64 + 2i64
    let y = id(x)
    return y"#,
    );
    let src = source("infer_shadow", "implicit_shadow.man", &text);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "未知类型的遮蔽新绑定不应被猜测推断：{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH") && err.contains("无法推断"),
        "应 fail-closed 报无法推断：{err}"
    );
}

/// GL-04b：裸泛型构造器与枚举变体也可从字段/载荷实参轻量推断类型实参
/// （`Pair(1i64, 2u8)`、`Wrap(5i64)`、`Maybe::Some(7i64)`）。
#[test]
fn implicit_generic_constructor_type_inference_runs() {
    prepare("infer_ctor");
    let home = target_home("infer_ctor");
    let text = prog(
        &[r#"struct Pair<T, U> {
    a: T,
    b: U,
}
impl<T, U> Pair<T, U> {
    fn new(a: T, b: U) Pair<T, U> {
        return Pair::<T, U>(a, b)
    }
}
fn pair_first<T, U>(p: Pair<T, U>) T {
    return p.a
}
struct Wrap<T>(T)
enum Maybe<T> {
    Some(T),
    None,
}"#],
        r#"    let p: Pair<i64, u8> = Pair(1i64, 2u8)
    if p.a != 1i64 { return 1i64 }
    if p.b != 2u8 { return 2i64 }
    let q: Pair<i64, u8> = Pair::new(11i64, 12u8)
    if q.a != 11i64 { return 5i64 }
    if q.b != 12u8 { return 6i64 }
    let w: Wrap<i64> = Wrap(5i64)
    if w.0 != 5i64 { return 3i64 }
    let p2: Pair<i64, u8> = Pair(21i64, 22u8)
    let r: i64 = pair_first(p2)
    if r != 21i64 { return 7i64 }
    let m: Maybe<i64> = Maybe::Some(7i64)
    let mv: i64 = match m { Maybe::<i64>::Some(x) => x, Maybe::<i64>::None => 0i64 }
    if mv != 7i64 { return 4i64 }
    return 0i64"#,
    );
    let src = source("infer_ctor", "implicit_constructors.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "隐式构造器/枚举变体推断正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["Pair$i64$u8", "Wrap$i64", "Maybe$i64"] {
        assert!(mir.contains(inst), "MIR 应含推断实例 {inst}：\n{mir}");
    }
}

/// GL-04b 收口证据（Vec/Map 级 dogfood）：用户泛型函数接收/返回内建 Vec<T> 与
/// HashMap<i64,i64>，单态化后走既有容器/借用/Drop 路径并运行正确。
#[test]
fn generic_vec_and_map_dogfood_runs() {
    prepare("container_dogfood");
    let home = target_home("container_dogfood");
    let text = prog(
        &[r#"struct Item {
    v: i64,
}
fn push_item<T>(v: &mut Vec<T>, x: T) {
    vec_push(v, x)
}
fn len_of<T>(v: &Vec<T>) usize {
    return vec_len(v)
}
fn map_value(k: i64, v: i64) i64 {
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, k, v)
    return hashmap_get(m, k)
}
fn wrap_map(k: i64, v: i64) HashMap<i64, i64> {
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, k, v)
    return m
}"#],
        r#"    let mut items: Vec<Item> = vec_new()
    push_item(&mut items, Item(5i64))
    push_item(&mut items, Item(6i64))
    if len_of(&items) != 2usize { return 1i64 }
    if items[0].v != 5i64 { return 2i64 }
    if items[1].v != 6i64 { return 3i64 }
    if map_value(3i64, 33i64) != 33i64 { return 4i64 }
    let m: HashMap<i64, i64> = wrap_map(4i64, 44i64)
    if hashmap_get(m, 4i64) != 44i64 { return 5i64 }
    return 0i64"#,
    );
    let src = source("container_dogfood", "generic_containers.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "泛型 Vec/Map dogfood 应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    assert!(
        mir.contains("push_item$Item") && mir.contains("len_of$Item"),
        "MIR 应含泛型容器函数实例：\n{mir}"
    );
}

/// GL-04b：泛型 trait 声明/impl/用户 bound——`trait Show<T>` 按实参实例化为 `Show$i64`，
/// 非泛型 impl 与泛型 impl（`impl<T> Show<T> for Boxed<T>`）都能被 `U: Show<i64>` 求解并分派。
#[test]
fn generic_trait_declarations_and_bounds_run() {
    prepare("generic_trait");
    let home = target_home("generic_trait");
    let text = prog(
        &[r#"trait Show<T> {
    fn show(&self) T
}
struct Leaf {
    v: i64,
}
impl Show<i64> for Leaf {
    fn show(&self) i64 { return self.v }
}
struct Boxed<T> {
    inner: T,
}
impl<T> Show<T> for Boxed<T> {
    fn show(&self) T { return self.inner }
}
fn show_it<U: Show<i64>>(x: U) i64 {
    return x.show()
}
fn show_both<A: Show<i64>, B: Show<i64>>(a: A, b: B) i64 {
    return a.show() + b.show()
}"#],
        r#"    let leaf: Leaf = Leaf(7i64)
    if show_it::<Leaf>(leaf) != 7i64 { return 1i64 }
    let b: Boxed<i64> = Boxed::<i64>(9i64)
    if show_it::<Boxed<i64>>(b) != 9i64 { return 2i64 }
    let leaf2: Leaf = Leaf(3i64)
    let b2: Boxed<i64> = Boxed::<i64>(4i64)
    if show_both::<Leaf, Boxed<i64>>(leaf2, b2) != 7i64 { return 3i64 }
    return 0i64"#,
    );
    let src = source("generic_trait", "generic_trait_pos.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "泛型 trait 正例应 exit 0：{out}{err}");
}

/// GL-04b 泛型 trait 负例：正确 trait 但实参不同、或类型没有对应 impl → E-TRAIT-BOUND。
#[test]
fn generic_trait_bounds_reject_missing_instances() {
    prepare("generic_trait_neg");
    let home = target_home("generic_trait_neg");
    let cases: &[(&str, &str, &str)] = &[
        (
            "missing_impl.man",
            r#"trait Show<T> {
    fn show(&self) T
}
struct Leaf {
    v: i64,
}
impl Show<i64> for Leaf {
    fn show(&self) i64 { return self.v }
}
struct Nope {
    v: i64,
}
fn show_it<U: Show<i64>>(x: U) i64 {
    return x.show()
}
fn main() i64 {
    return show_it::<Nope>(Nope(1i64))
}"#,
            "E-TRAIT-BOUND",
        ),
        (
            "wrong_arg.man",
            r#"trait Show<T> {
    fn show(&self) T
}
struct Leaf {
    v: i64,
}
impl Show<i64> for Leaf {
    fn show(&self) i64 { return self.v }
}
fn show_u8<U: Show<u8>>(x: U) u8 {
    return x.show()
}
fn main() i64 {
    let l: Leaf = Leaf(1i64)
    return show_u8::<Leaf>(l) as i64
}"#,
            "E-TRAIT-BOUND",
        ),
        (
            "missing_trait_args.man",
            r#"trait Show<T> {
    fn show(&self) T
}
struct Leaf {
    v: i64,
}
impl Show for Leaf {
    fn show(&self) i64 { return self.v }
}
fn take<U: Show>(x: U) i64 {
    return 0i64
}
fn main() i64 { return 0i64 }"#,
            "E-UNSUPPORTED",
        ),
    ];
    for (name, text, code) in cases {
        let src = source("generic_trait_neg", name, text);
        let (c, out, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应报 {code}：{err}");
    }
}

/// GL-04b：方法级泛型参数——非泛型 impl 与泛型 impl 上的 inherent 方法都可在调用点
/// 按接收者/实参推断，生成 `方法$类型实参` 实例并交给既有方法分派。
#[test]
fn generic_methods_inherent_and_generic_impl_run() {
    prepare("generic_methods");
    let home = target_home("generic_methods");
    let text = prog(
        &[r#"struct Leaf {
    v: i64,
}
impl Leaf {
    fn id<U>(&self, y: U) U {
        return y
    }
    fn pick<U: Copy>(&self, y: U) U {
        return y
    }
    fn via_self<U>(&self, y: U) U {
        let z: U = self.id::<U>(y)
        return z
    }
}
struct Boxed<T> {
    inner: T,
}
impl<T> Boxed<T> {
    fn put<U>(&self, y: U) U {
        return y
    }
    fn inner_value(&self) T {
        return self.inner
    }
    fn get(&self) T {
        return self.inner
    }
}
struct Holder {
    leaf: Leaf,
}"#],
        r#"    let leaf: Leaf = Leaf(1i64)
    let a: i64 = leaf.id(7i64)
    if a != 7i64 { return 1i64 }
    let b: u8 = leaf.id(2u8)
    if b != 2u8 { return 2i64 }
    let c: i64 = leaf.pick(3i64)
    if c != 3i64 { return 3i64 }
    let boxed: Boxed<i64> = Boxed::<i64>(5i64)
    let d: u8 = boxed.put(9u8)
    if d != 9u8 { return 4i64 }
    if boxed.inner_value() != 5i64 { return 5i64 }
    let e: i64 = leaf.via_self(6i64)
    if e != 6i64 { return 6i64 }
    let holder: Holder = Holder(Leaf(3i64))
    let f: i64 = holder.leaf.id(4i64)
    if f != 4i64 { return 7i64 }
    let mut leaves: Vec<Leaf> = vec_new()
    vec_push(leaves, Leaf(5i64))
    let g: i64 = leaves[0].id(8i64)
    if g != 8i64 { return 8i64 }
    let leaf_box: Boxed<Leaf> = Boxed::<Leaf>(Leaf(6i64))
    let h: i64 = leaf_box.get().id(9i64)
    if h != 9i64 { return 9i64 }
    return 0i64"#,
    );
    let src = source("generic_methods", "generic_methods_pos.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "方法级泛型参数正例应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "inherent_Leaf_id$i64",
        "inherent_Leaf_id$u8",
        "inherent_Leaf_pick$i64",
        "inherent_Boxed$i64_put$u8",
        "inherent_Boxed$i64_inner_value",
        "inherent_Boxed$Leaf_get",
        "inherent_Leaf_via_self$i64",
    ] {
        assert!(mir.contains(inst), "MIR 应含方法实例 {inst}：\n{mir}");
    }
}

/// GL-04b 方法级泛型负例：方法类型实参 bound 不满足 → E-TRAIT-BOUND；
/// 无实参、无默认且无期望类型无法推断 → E-TYPE-MISMATCH（不得猜测）。
#[test]
fn generic_methods_bounds_and_inference_negative() {
    prepare("generic_methods_neg");
    let home = target_home("generic_methods_neg");
    let cases: &[(&str, &str, &str)] = &[
        (
            "bound.man",
            r#"struct Leaf {
    v: i64,
}
impl Leaf {
    fn take<U: Copy>(&self, y: U) U {
        return y
    }
}
fn main() i64 {
    let leaf: Leaf = Leaf(1i64)
    let s: String = string_from("x")
    let _ = leaf.take(s)
    return 0i64
}"#,
            "E-TRAIT-BOUND",
        ),
        (
            "cannot_infer.man",
            r#"struct Leaf {
    v: i64,
}
impl Leaf {
    fn make<U>(&self) U {
        loop { }
    }
}
fn main() i64 {
    let leaf: Leaf = Leaf(1i64)
    let x = leaf.make()
    return x
}"#,
            "E-TYPE-MISMATCH",
        ),
    ];
    for (name, text, code) in cases {
        let src = source("generic_methods_neg", name, text);
        let (c, out, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应报 {code}：{err}");
    }
}

/// GL-04b：泛型 trait 类型形参默认值/省略实参——`trait Show<T = i64>` 的
/// `impl Show for Leaf` 与 `U: Show` 都补成 `Show$i64`；默认值可引用前面类型形参（`B = A`）。
#[test]
fn generic_trait_default_args_run() {
    prepare("generic_trait_defaults");
    let home = target_home("generic_trait_defaults");
    let text = prog(
        &[r#"trait Show<T = i64> {
    fn show(&self) T
}
trait PairTrait<A = i64, B = A> {
    fn first(&self) A
    fn second(&self) B
}
struct Leaf {
    v: i64,
}
impl Show for Leaf {
    fn show(&self) i64 { return self.v }
}
struct Boxed<T> {
    inner: T,
}
impl<T> Show<T> for Boxed<T> {
    fn show(&self) T { return self.inner }
}
struct PairVals {
    a: i64,
    b: i64,
}
impl PairTrait for PairVals {
    fn first(&self) i64 { return self.a }
    fn second(&self) i64 { return self.b }
}
fn show_it<U: Show>(x: U) i64 {
    return x.show()
}
fn sum_it<P: PairTrait>(p: P) i64 {
    return p.first() + p.second()
}"#],
        r#"    let leaf: Leaf = Leaf(7i64)
    if show_it::<Leaf>(leaf) != 7i64 { return 1i64 }
    let b: Boxed<i64> = Boxed::<i64>(9i64)
    if show_it::<Boxed<i64>>(b) != 9i64 { return 2i64 }
    let p: PairVals = PairVals(2i64, 3i64)
    if sum_it::<PairVals>(p) != 5i64 { return 3i64 }
    return 0i64"#,
    );
    let src = source(
        "generic_trait_defaults",
        "generic_trait_defaults.man",
        &text,
    );
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "泛型 trait 默认实参正例应 exit 0：{out}{err}");
}

/// GL-04b：泛型 trait 对象——`&dyn Show<i64>` 与省略实参的 `&dyn Show`（默认 `i64`）
/// 都实例化到 `Show$i64` 并走既有 vtable 动态分派。
#[test]
fn generic_trait_objects_run() {
    prepare("generic_trait_object");
    let home = target_home("generic_trait_object");
    let text = prog(
        &[r#"trait Show<T = i64> {
    fn show(&self) T
}
struct Leaf {
    v: i64,
}
impl Show for Leaf {
    fn show(&self) i64 { return self.v }
}
fn read_it(x: &dyn Show<i64>) i64 {
    return x.show()
}
fn read_default(x: &dyn Show) i64 {
    return x.show()
}"#],
        r#"    let leaf: Leaf = Leaf(7i64)
    if read_it(&leaf as &dyn Show<i64>) != 7i64 { return 1i64 }
    if read_default(&leaf as &dyn Show) != 7i64 { return 2i64 }
    let r: &dyn Show = &leaf as &dyn Show
    if r.show() != 7i64 { return 3i64 }
    return 0i64"#,
    );
    let src = source("generic_trait_object", "generic_trait_object.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "泛型 trait 对象正例应 exit 0：{out}{err}");
}

/// GL-04b：显式方法 turbofish `recv.m::<T>(args)`——方法级泛型参数可用显式实参实例化，
/// 覆盖推断；非泛型 impl 与泛型 impl 的方法均支持。
#[test]
fn explicit_method_turbofish_runs() {
    prepare("method_turbofish");
    let home = target_home("method_turbofish");
    let text = prog(
        &[r#"struct Leaf {
    v: i64,
}
impl Leaf {
    fn id<U>(&self, y: U) U {
        return y
    }
}
struct Boxed<T> {
    inner: T,
}
impl<T> Boxed<T> {
    fn put<U>(&self, y: U) U {
        return y
    }
}"#],
        r#"    let leaf: Leaf = Leaf(1i64)
    let a: u8 = leaf.id::<u8>(2u8)
    if a != 2u8 { return 1i64 }
    let boxed: Boxed<i64> = Boxed::<i64>(5i64)
    let b: i64 = boxed.put::<i64>(9i64)
    if b != 9i64 { return 2i64 }
    return 0i64"#,
    );
    let src = source("method_turbofish", "explicit_method_turbofish.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "显式方法 turbofish 正例应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    assert!(
        mir.contains("inherent_Leaf_id$u8") && mir.contains("inherent_Boxed$i64_put$i64"),
        "MIR 应含显式方法实例：\n{mir}"
    );
}

/// GL-04b 显式方法 turbofish 负例：非泛型方法写 `::<...>` → E-UNSUPPORTED；
/// 未知方法 → E-METHOD-NOT-FOUND；实参类型与方法实例不匹配 → E-TYPE-MISMATCH。
#[test]
fn explicit_method_turbofish_negative() {
    prepare("method_turbofish_neg");
    let home = target_home("method_turbofish_neg");
    let cases: &[(&str, &str, &str)] = &[
        (
            "non_generic.man",
            r#"struct Leaf {
    v: i64,
}
impl Leaf {
    fn plain(&self) i64 {
        return self.v
    }
}
fn main() i64 {
    let leaf: Leaf = Leaf(1i64)
    return leaf.plain::<i64>()
}"#,
            "E-METHOD-NOT-FOUND",
        ),
        (
            "unknown.man",
            r#"struct Leaf {
    v: i64,
}
fn main() i64 {
    let leaf: Leaf = Leaf(1i64)
    return leaf.nope::<i64>()
}"#,
            "E-METHOD-NOT-FOUND",
        ),
        (
            "mismatch.man",
            r#"struct Leaf {
    v: i64,
}
impl Leaf {
    fn id<U>(&self, y: U) U {
        return y
    }
}
fn main() i64 {
    let leaf: Leaf = Leaf(1i64)
    return leaf.id::<i64>(2u8) as i64
}"#,
            "E-TYPE-MISMATCH",
        ),
    ];
    for (name, text, code) in cases {
        let src = source("method_turbofish_neg", name, text);
        let (c, out, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应报 {code}：{err}");
    }
}

/// GL-04b：泛型 trait 的 const 形参默认值/省略——`trait Fixed<const N: usize = 2>` 的
/// `impl Fixed for Buf`、`T: Fixed` 与 `&dyn Fixed` 均补成 `Fixed$k2`，方法签名用 N=2 校验。
#[test]
fn generic_trait_const_default_args_run() {
    prepare("generic_trait_const_defaults");
    let home = target_home("generic_trait_const_defaults");
    let text = prog(
        &[r#"trait Fixed<const N: usize = 2> {
    fn data(&self) [u8; N]
}
struct Buf {
    n: u8,
}
impl Fixed for Buf {
    fn data(&self) [u8; 2] { return [self.n, 0u8] }
}
fn get_first<T: Fixed>(x: T) usize {
    let a: [u8; 2] = x.data()
    return a[0] as usize
}
fn dyn_first(x: &dyn Fixed) usize {
    let a: [u8; 2] = x.data()
    return a[0] as usize
}"#],
        r#"    let b: Buf = Buf(7u8)
    if get_first::<Buf>(b) != 7usize { return 1i64 }
    if dyn_first(&b as &dyn Fixed) != 7usize { return 2i64 }
    return 0i64"#,
    );
    let src = source(
        "generic_trait_const_defaults",
        "generic_trait_const_defaults.man",
        &text,
    );
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "泛型 trait const 默认实参正例应 exit 0：{out}{err}"
    );
}

/// GL-04b：带类型注解 `let` 的期望类型推断——泛型函数返回值（`let v: Vec<i64> = make_vec()`）、
/// 泛型构造器的无后缀字面量（`let b: Boxed<i64> = Boxed(5)`）与无参泛型枚举变体
/// （`let m: Maybe<i64> = Maybe::None`）均由注解确定类型实参。
#[test]
fn typed_let_expected_type_inference_runs() {
    prepare("expected_ty");
    let home = target_home("expected_ty");
    let text = prog(
        &[r#"struct Boxed<T> {
    value: T,
}
enum Maybe<T> {
    Some(T),
    None,
}
fn make_vec<T>() Vec<T> {
    let v: Vec<T> = vec_new()
    return v
}"#],
        r#"    let v: Vec<i64> = make_vec()
    if vec_len(v) != 0usize { return 1i64 }
    let b: Boxed<i64> = Boxed(5)
    if b.value != 5i64 { return 2i64 }
    let m: Maybe<i64> = Maybe::None
    let mv: i64 = match m { Maybe::<i64>::Some(x) => x, Maybe::<i64>::None => 11i64 }
    if mv != 11i64 { return 3i64 }
    let n: Maybe<i64> = Maybe::Some(7)
    let nv: i64 = match n { Maybe::<i64>::Some(x) => x, Maybe::<i64>::None => 0i64 }
    if nv != 7i64 { return 4i64 }
    return 0i64"#,
    );
    let src = source("expected_ty", "expected_type.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "带注解 let 的期望类型推断正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["make_vec$i64", "Boxed$i64", "Maybe$i64"] {
        assert!(
            mir.contains(inst),
            "MIR 应含期望类型推断实例 {inst}：\n{mir}"
        );
    }
}

/// GL-04b：期望类型只能作为补充，已有推断/显式后缀冲突时如实报错，不静默覆盖。
#[test]
fn typed_let_expected_type_mismatch_negative() {
    prepare("expected_ty_neg");
    let home = target_home("expected_ty_neg");
    let cases: &[(&str, &str)] = &[
        (
            "struct_boxed",
            "struct Boxed<T> { value: T }\nfn main() i64 {\n    let b: Boxed<i64> = Boxed(5u8)\n    return 0i64\n}\n",
        ),
        (
            "enum_some",
            "enum Maybe<T> { Some(T), None }\nfn main() i64 {\n    let m: Maybe<i64> = Maybe::Some(true)\n    return 0i64\n}\n",
        ),
        (
            "fn_return",
            "fn make_i64() Vec<i64> {\n    let v: Vec<i64> = vec_new()\n    return v\n}\nfn main() i64 {\n    let v: Vec<u8> = make_i64()\n    return 0i64\n}\n",
        ),
    ];
    for (name, text) in cases {
        let src = source("expected_ty_neg", name, text);
        let (c, out, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH"),
            "[{name}] 应报 E-TYPE-MISMATCH：{err}"
        );
    }
}

/// GL-04b：期望类型传播扩展——`return`、赋值/复合赋值右侧、非泛型函数/非泛型 struct 构造器/
/// 非泛型 enum 变体构造器的实参都以被调声明的类型作为实参的期望类型，使实参里的泛型调用
/// （`consume_vec(make_vec())`）与无后缀字面量构造（`Boxed(5)`）可实例化。
#[test]
fn expected_type_propagation_return_assign_and_args_run() {
    prepare("expected_prop");
    let home = target_home("expected_prop");
    let text = prog(
        &[r#"struct Boxed<T> {
    value: T,
}
enum Maybe<T> {
    Some(T),
    None,
}
fn make_vec<T>() Vec<T> {
    let v: Vec<T> = vec_new()
    return v
}
fn consume_vec(v: Vec<i64>) usize {
    return vec_len(v)
}
fn consume_box(b: Boxed<i64>) i64 {
    return b.value
}
fn consume_maybe(m: Maybe<i64>) i64 {
    return match m { Maybe::<i64>::Some(x) => x, Maybe::<i64>::None => -1i64 }
}
fn ret_vec() Vec<i64> {
    return make_vec()
}
struct Point {
    v: Vec<i64>,
}
fn point_len(p: Point) usize {
    return vec_len(p.v)
}
enum Holder {
    One(Vec<i64>),
    Empty,
}
fn make_holder(v: Vec<i64>) Holder {
    return Holder::One(v)
}
fn holder_len(h: Holder) usize {
    return match h { Holder::One(v) => vec_len(v), Holder::Empty => 0usize }
}"#],
        r#"    let mut v: Vec<i64> = vec_new()
    v = make_vec()
    if vec_len(v) != 0usize { return 1i64 }
    let mut b: Boxed<i64> = Boxed(0i64)
    b = Boxed(5)
    if b.value != 5i64 { return 2i64 }
    let n: usize = consume_vec(make_vec())
    if n != 0usize { return 3i64 }
    let bb: i64 = consume_box(Boxed(7))
    if bb != 7i64 { return 4i64 }
    let mm: i64 = consume_maybe(Maybe::None)
    if mm != -1i64 { return 5i64 }
    let ms: i64 = consume_maybe(Maybe::Some(9))
    if ms != 9i64 { return 6i64 }
    let rv: Vec<i64> = ret_vec()
    if vec_len(rv) != 0usize { return 7i64 }
    let pl: usize = point_len(Point(make_vec()))
    if pl != 0usize { return 8i64 }
    let h: Holder = make_holder(make_vec())
    if holder_len(h) != 0usize { return 9i64 }
    let h2: Holder = Holder::One(make_vec())
    if holder_len(h2) != 0usize { return 10i64 }
    return 0i64"#,
    );
    let src = source("expected_prop", "expected_propagation.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "期望类型传播（return/赋值/实参）正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["make_vec$i64", "Boxed$i64", "Maybe$i64"] {
        assert!(mir.contains(inst), "MIR 应含传播推断实例 {inst}：\n{mir}");
    }
}

/// GL-04b：期望类型传播只补充推断，return/赋值/实参与已推断实参冲突时仍报 E-TYPE-MISMATCH。
#[test]
fn expected_type_propagation_conflict_negative() {
    prepare("expected_prop_neg");
    let home = target_home("expected_prop_neg");
    let cases: &[(&str, &str)] = &[
        (
            "assign_conflict",
            "struct Boxed<T> { value: T }\nfn main() i64 {\n    let mut b: Boxed<i64> = Boxed(0i64)\n    b = Boxed(5u8)\n    return 0i64\n}\n",
        ),
        (
            "return_conflict",
            "struct Boxed<T> { value: T }\nfn bad() Boxed<i64> {\n    return Boxed(1u8)\n}\nfn main() i64 { return 0i64 }\n",
        ),
        (
            "arg_conflict",
            "struct Boxed<T> { value: T }\nfn consume_box(b: Boxed<i64>) i64 { return b.value }\nfn main() i64 {\n    let x: i64 = consume_box(Boxed(true))\n    return x\n}\n",
        ),
    ];
    for (name, text) in cases {
        let src = source("expected_prop_neg", name, text);
        let (c, out, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH"),
            "[{name}] 应报 E-TYPE-MISMATCH：{err}"
        );
    }
}

/// GL-04b：期望类型传播到已实例化的泛型被调——泛型 struct 构造器/enum 变体/generic 函数
/// （裸调用与显式 turbofish）的参数类型代入后作为实参期望，嵌套的泛型构造与无后缀字面量
/// （`Boxed(Boxed(5))`、`Maybe::Some(Boxed(6))`、`wrap(Boxed(7))`）可逐层实例化。
#[test]
fn expected_type_propagation_into_generic_callees_run() {
    prepare("expected_callee");
    let home = target_home("expected_callee");
    let text = prog(
        &[r#"struct Boxed<T> {
    value: T,
}
enum Maybe<T> {
    Some(T),
    None,
}
fn wrap<T>(x: T) Boxed<T> {
    return Boxed::<T>(x)
}
fn fill<T>(x: T) Maybe<T> {
    return Maybe::<T>::Some(x)
}"#],
        r#"    let a: Boxed<Boxed<i64>> = Boxed(Boxed(5))
    if a.value.value != 5i64 { return 1i64 }
    let b: Maybe<Boxed<i64>> = Maybe::Some(Boxed(6))
    let bv: i64 = match b { Maybe::<Boxed<i64>>::Some(x) => x.value, Maybe::<Boxed<i64>>::None => -1i64 }
    if bv != 6i64 { return 2i64 }
    let c: Boxed<Boxed<i64>> = wrap(Boxed(7))
    if c.value.value != 7i64 { return 3i64 }
    let d: Boxed<Boxed<i64>> = wrap::<Boxed<i64>>(Boxed(8))
    if d.value.value != 8i64 { return 4i64 }
    let e: Maybe<Boxed<i64>> = fill(Boxed(9))
    let ev: i64 = match e { Maybe::<Boxed<i64>>::Some(x) => x.value, Maybe::<Boxed<i64>>::None => -1i64 }
    if ev != 9i64 { return 5i64 }
    return 0i64"#,
    );
    let src = source("expected_callee", "expected_callee.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "泛型被调实参期望传播正例应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "Boxed$g$Boxed$i64",
        "Maybe$g$Boxed$i64",
        "wrap$g$Boxed$i64",
        "fill$g$Boxed$i64",
    ] {
        assert!(mir.contains(inst), "MIR 应含嵌套实例 {inst}：\n{mir}");
    }
}

/// GL-04b：泛型被调实参期望传播不允许覆盖已推断实参；嵌套类型冲突仍报 E-TYPE-MISMATCH。
#[test]
fn expected_type_propagation_into_generic_callees_negative() {
    prepare("expected_callee_neg");
    let home = target_home("expected_callee_neg");
    let prelude = "struct Boxed<T> { value: T }\nenum Maybe<T> { Some(T), None }\nfn wrap<T>(x: T) Boxed<T> { return Boxed::<T>(x) }\n";
    let cases: &[(&str, String)] = &[
        (
            "nested_struct",
            format!(
                "{prelude}fn main() i64 {{\n    let a: Boxed<Boxed<i64>> = Boxed(Boxed(5u8))\n    return 0i64\n}}\n"
            ),
        ),
        (
            "nested_enum",
            format!(
                "{prelude}fn main() i64 {{\n    let b: Maybe<Boxed<i64>> = Maybe::Some(Boxed(5u8))\n    return 0i64\n}}\n"
            ),
        ),
        (
            "nested_fn",
            format!(
                "{prelude}fn main() i64 {{\n    let c: Boxed<Boxed<i64>> = wrap(Boxed(5u8))\n    return 0i64\n}}\n"
            ),
        ),
    ];
    for (name, text) in cases {
        let src = source("expected_callee_neg", name, text);
        let (c, out, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH"),
            "[{name}] 应报 E-TYPE-MISMATCH：{err}"
        );
    }
}

/// GL-04b：方法调用实参与泛型 inherent 关联函数实参的期望类型——非泛型 inherent 方法
/// （含泛型 impl 上的非泛型方法）按接收者匹配 impl 后代入参数类型；裸/显式 `Pair::new(..)`
/// 由返回类型或显式 turbofish 实例化后代入参数类型。
#[test]
fn expected_type_propagation_method_and_assoc_args_run() {
    prepare("expected_method");
    let home = target_home("expected_method");
    let text = prog(
        &[r#"struct Boxed<T> {
    value: T,
}
enum Maybe<T> {
    Some(T),
    None,
}
struct Pair<T, U> {
    a: T,
    b: U,
}
impl<T, U> Pair<T, U> {
    fn new(a: T, b: U) Pair<T, U> {
        return Pair::<T, U>(a, b)
    }
}
fn make_vec<T>() Vec<T> {
    let v: Vec<T> = vec_new()
    return v
}
struct Sink {
    total: i64,
}
impl Sink {
    fn add(&mut self, b: Boxed<i64>) i64 {
        self.total = self.total + b.value
        return self.total
    }
    fn vec_len_of(&self, v: Vec<i64>) usize {
        return vec_len(v)
    }
    fn maybe_val(&self, m: Maybe<i64>) i64 {
        return match m { Maybe::<i64>::Some(x) => x, Maybe::<i64>::None => -1i64 }
    }
}
impl<T> Boxed<T> {
    fn put(&mut self, v: T) T {
        self.value = v
        return self.value
    }
}"#],
        r#"    let mut sink: Sink = Sink(0i64)
    if sink.add(Boxed(5)) != 5i64 { return 1i64 }
    if sink.vec_len_of(make_vec()) != 0usize { return 2i64 }
    if sink.maybe_val(Maybe::None) != -1i64 { return 3i64 }
    if sink.maybe_val(Maybe::Some(7)) != 7i64 { return 4i64 }
    let mut b: Boxed<Boxed<i64>> = Boxed(Boxed(5))
    let inner: Boxed<i64> = b.put(Boxed(6))
    if inner.value != 6i64 { return 5i64 }
    let p: Pair<Boxed<i64>, Maybe<i64>> = Pair::new(Boxed(8), Maybe::None)
    if p.a.value != 8i64 { return 6i64 }
    let pv: i64 = match p.b { Maybe::<i64>::Some(x) => x, Maybe::<i64>::None => -1i64 }
    if pv != -1i64 { return 7i64 }
    let p2: Pair<Boxed<i64>, Maybe<i64>> = Pair::<Boxed<i64>, Maybe<i64>>::new(Boxed(9), Maybe::Some(10))
    if p2.a.value != 9i64 { return 8i64 }
    let pv2: i64 = match p2.b { Maybe::<i64>::Some(x) => x, Maybe::<i64>::None => -1i64 }
    if pv2 != 10i64 { return 9i64 }
    return 0i64"#,
    );
    let src = source("expected_method", "expected_method_args.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "方法与关联函数实参期望传播正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "Pair$g$Boxed$i64$g$Maybe$i64",
        "Boxed$g$Boxed$i64",
        "maybe_val",
    ] {
        assert!(mir.contains(inst), "MIR 应含实例 {inst}：\n{mir}");
    }
}

/// GL-04b：方法/关联函数实参期望只补充推断，与已推断实参冲突时仍报 E-TYPE-MISMATCH。
#[test]
fn expected_type_propagation_method_and_assoc_args_negative() {
    prepare("expected_method_neg");
    let home = target_home("expected_method_neg");
    let cases: &[(&str, &str)] = &[
        (
            "method_conflict",
            "struct Boxed<T> { value: T }\nstruct Sink { total: i64 }\nimpl Sink {\n    fn add(&mut self, b: Boxed<i64>) i64 {\n        self.total = self.total + b.value\n        return self.total\n    }\n}\nfn main() i64 {\n    let mut s: Sink = Sink(0i64)\n    let n: i64 = s.add(Boxed(5u8))\n    return n\n}\n",
        ),
        (
            "generic_impl_method_conflict",
            "struct Boxed<T> { value: T }\nimpl<T> Boxed<T> {\n    fn put(&mut self, v: T) T {\n        self.value = v\n        return self.value\n    }\n}\nfn main() i64 {\n    let mut b: Boxed<Boxed<i64>> = Boxed(Boxed(0i64))\n    let x: Boxed<i64> = b.put(Boxed(5u8))\n    return 0i64\n}\n",
        ),
        (
            "assoc_conflict",
            "struct Boxed<T> { value: T }\nstruct Pair<T, U> { a: T, b: U }\nimpl<T, U> Pair<T, U> {\n    fn new(a: T, b: U) Pair<T, U> { return Pair::<T, U>(a, b) }\n}\nfn main() i64 {\n    let p: Pair<Boxed<i64>, i64> = Pair::new(Boxed(5u8), 1i64)\n    return 0i64\n}\n",
        ),
    ];
    for (name, text) in cases {
        let src = source("expected_method_neg", name, text);
        let (c, out, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH"),
            "[{name}] 应报 E-TYPE-MISMATCH：{err}"
        );
    }
}

/// GL-04b：方法级泛型的返回期望推断/实参期望，以及 trait 方法实参期望——
/// `let w: Boxed<i64> = b.wrap(5)` 由返回类型确定 U 并给无后缀实参期望；`b.pair(5, make_vec())`
/// 由已实例化签名给 `make_vec()` 期望；`s.feed(Boxed(5))` 由 trait impl 方法签名给实参期望。
#[test]
fn expected_type_propagation_generic_and_trait_methods_run() {
    prepare("expected_method2");
    let home = target_home("expected_method2");
    let text = prog(
        &[r#"struct Boxed<T> {
    value: T,
}
struct Sink {
    total: i64,
}
trait Feed {
    fn feed(&self, b: Boxed<i64>) i64
}
impl Feed for Sink {
    fn feed(&self, b: Boxed<i64>) i64 {
        return b.value + self.total
    }
}
fn make_vec<T>() Vec<T> {
    let v: Vec<T> = vec_new()
    return v
}
impl<T> Boxed<T> {
    fn wrap<U>(&self, x: U) Boxed<U> {
        return Boxed::<U>(x)
    }
    fn same<U>(&self, x: U, y: Boxed<U>) U {
        return y.value
    }
    fn pair<U>(&self, x: U, v: Vec<U>) Boxed<U> {
        let _ = v
        return Boxed::<U>(x)
    }
}"#],
        r#"    let b: Boxed<i64> = Boxed(0i64)
    let w: Boxed<i64> = b.wrap(5)
    if w.value != 5i64 { return 1i64 }
    let s: Sink = Sink(1i64)
    if s.feed(Boxed(5)) != 6i64 { return 2i64 }
    let c: i64 = b.same(5i64, Boxed(6))
    if c != 6i64 { return 3i64 }
    let p: Boxed<i64> = b.pair(5, make_vec())
    if p.value != 5i64 { return 4i64 }
    return 0i64"#,
    );
    let src = source("expected_method2", "expected_method2.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "泛型方法/trait 方法实参期望正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["wrap$i64", "same$i64", "pair$i64", "make_vec$i64", "feed"] {
        assert!(mir.contains(inst), "MIR 应含实例 {inst}：\n{mir}");
    }
}

/// GL-04b：返回期望与实参推断冲突（泛型方法返回/参数）及 trait 方法实参冲突仍报 E-TYPE-MISMATCH。
#[test]
fn expected_type_propagation_generic_and_trait_methods_negative() {
    prepare("expected_method2_neg");
    let home = target_home("expected_method2_neg");
    let cases: &[(&str, &str)] = &[
        (
            "generic_method_return_conflict",
            "struct Boxed<T> { value: T }\nimpl<T> Boxed<T> {\n    fn wrap<U>(&self, x: U) Boxed<U> { return Boxed::<U>(x) }\n}\nfn main() i64 {\n    let b: Boxed<i64> = Boxed(0i64)\n    let w: Boxed<i64> = b.wrap(5u8)\n    return 0i64\n}\n",
        ),
        (
            "generic_method_arg_conflict",
            "struct Boxed<T> { value: T }\nimpl<T> Boxed<T> {\n    fn same<U>(&self, x: U, y: Boxed<U>) U { return y.value }\n}\nfn main() i64 {\n    let b: Boxed<i64> = Boxed(0i64)\n    let c: i64 = b.same(5i64, Boxed(6u8))\n    return c\n}\n",
        ),
        (
            "trait_method_conflict",
            "struct Boxed<T> { value: T }\nstruct Sink { total: i64 }\ntrait Feed { fn feed(&self, b: Boxed<i64>) i64 }\nimpl Feed for Sink {\n    fn feed(&self, b: Boxed<i64>) i64 { return b.value + self.total }\n}\nfn main() i64 {\n    let s: Sink = Sink(1i64)\n    let x: i64 = s.feed(Boxed(5u8))\n    return x\n}\n",
        ),
    ];
    for (name, text) in cases {
        let src = source("expected_method2_neg", name, text);
        let (c, out, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH"),
            "[{name}] 应报 E-TYPE-MISMATCH：{err}"
        );
    }
}

/// GL-04b：方法级泛型调用结果类型轻量推断——按实参（或显式方法 turbofish）解出方法类型实参后
/// 代入返回类型，使结果继续作为链式接收者/字段访问基（`b.wrap(5i64).same(6i64)`、
/// `b.wrap(Boxed::<i64>(7i64)).value.value`、`leaf.wrap(Boxed::<i64>(12i64)).get().value`）。
#[test]
fn method_generic_call_result_inference_chains_run() {
    prepare("method_result_chain");
    let home = target_home("method_result_chain");
    let text = prog(
        &[r#"struct Boxed<T> {
    value: T,
}
struct Leaf {
    v: i64,
}
impl<T> Boxed<T> {
    fn wrap<U>(&self, y: U) Boxed<U> {
        return Boxed::<U>(y)
    }
    fn same<U>(&self, y: U) U {
        return y
    }
    fn get(&self) T {
        return self.value
    }
}
impl Leaf {
    fn wrap<U>(&self, y: U) Boxed<U> {
        return Boxed::<U>(y)
    }
}"#],
        r#"    let b: Boxed<i64> = Boxed(0i64)
    let x: i64 = b.wrap(5i64).same(6i64)
    if x != 6i64 { return 1i64 }
    let y: i64 = b.wrap(Boxed::<i64>(7i64)).value.value
    if y != 7i64 { return 2i64 }
    let leaf: Leaf = Leaf(1i64)
    let z: i64 = leaf.wrap(8i64).same(9i64)
    if z != 9i64 { return 3i64 }
    let q: i64 = leaf.wrap::<i64>(10i64).same(11i64)
    if q != 11i64 { return 4i64 }
    let r: i64 = leaf.wrap(Boxed::<i64>(12i64)).get().value
    if r != 12i64 { return 5i64 }
    let s: i64 = b.wrap::<Boxed<i64>>(Boxed::<i64>(13i64)).same(14i64)
    if s != 14i64 { return 6i64 }
    return 0i64"#,
    );
    let src = source("method_result_chain", "method_result_chain.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "方法级泛型结果链式推断正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["wrap$i64", "same$i64", "get"] {
        assert!(mir.contains(inst), "MIR 应含实例/方法 {inst}：\n{mir}");
    }
}

/// GL-04b：泛型函数/构造器/枚举变体/关联函数调用结果推断——`infer_expr_type` 对裸或显式
/// turbofish 的泛型调用按实参（或显式类型实参）代入返回类型，结果可继续作为泛型方法接收者。
#[test]
fn generic_call_result_inference_chains_run() {
    prepare("call_result_chain");
    let home = target_home("call_result_chain");
    let text = prog(
        &[r#"struct Boxed<T> {
    value: T,
}
struct Pair<T, U> {
    a: T,
    b: U,
}
enum Maybe<T> {
    Some(T),
    None,
}
fn wrap<T>(x: T) Boxed<T> {
    return Boxed::<T>(x)
}
impl<T> Boxed<T> {
    fn same<U>(&self, y: U) U {
        return y
    }
}
impl<T, U> Pair<T, U> {
    fn new(a: T, b: U) Pair<T, U> {
        return Pair::<T, U>(a, b)
    }
    fn second<U2>(&self, y: U2) U2 {
        return y
    }
}
impl<T> Maybe<T> {
    fn mark<U2>(&self, y: U2) U2 {
        return y
    }
}"#],
        r#"    let a: i64 = Boxed(5i64).same(6i64)
    if a != 6i64 { return 1i64 }
    let b: i64 = Pair::new(1i64, 2u8).second(7i64)
    if b != 7i64 { return 2i64 }
    let c: i64 = Maybe::Some(5i64).mark(8i64)
    if c != 8i64 { return 3i64 }
    let d: i64 = wrap(9i64).same(10i64)
    if d != 10i64 { return 4i64 }
    let e: i64 = wrap::<i64>(11i64).same(12i64)
    if e != 12i64 { return 5i64 }
    let f: i64 = Pair::<i64, u8>::new(1i64, 2u8).second(13i64)
    if f != 13i64 { return 6i64 }
    let g: i64 = Boxed(Boxed(14i64)).value.value
    if g != 14i64 { return 7i64 }
    return 0i64"#,
    );
    let src = source("call_result_chain", "call_result_chain.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "泛型调用结果链式推断正例应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["same$i64", "second$i64", "mark$i64", "wrap$i64"] {
        assert!(mir.contains(inst), "MIR 应含实例/方法 {inst}：\n{mir}");
    }
}

/// GL-04b：非泛型 trait + 非泛型 impl 的方法级泛型方法——trait 声明与 impl 的方法类型形参名可不同，
/// 调用按接收者匹配 impl/trait 后推断方法类型实参，生成 `show$<args>` 具体方法并同步补出 trait 签名；
/// 同时保留非泛型方法（`tag`）。
#[test]
fn trait_method_type_params_run() {
    prepare("trait_method_generic");
    let home = target_home("trait_method_generic");
    let text = prog(
        &[r#"trait Show {
    fn show<T>(&self, x: T) T
    fn tag(&self) i64
}
struct Boxed<T> {
    value: T,
}
struct Leaf {
    v: i64,
}
impl Show for Leaf {
    fn show<U>(&self, x: U) U {
        let _ = self.v
        return x
    }
    fn tag(&self) i64 {
        return self.v
    }
}"#],
        r#"    let leaf: Leaf = Leaf(1i64)
    let a: i64 = leaf.show(5i64)
    if a != 5i64 { return 1i64 }
    let b: i64 = leaf.show::<i64>(6i64)
    if b != 6i64 { return 2i64 }
    let c: i64 = leaf.show(7)
    if c != 7i64 { return 3i64 }
    let d: Boxed<i64> = leaf.show(Boxed(8i64))
    if d.value != 8i64 { return 4i64 }
    if leaf.tag() != 1i64 { return 5i64 }
    return 0i64"#,
    );
    let src = source("trait_method_generic", "trait_method_generic.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "trait 方法级泛型正例应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["show$i64", "show$g$Boxed$i64", "tag"] {
        assert!(
            mir.contains(inst),
            "MIR 应含 trait 方法实例 {inst}：\n{mir}"
        );
    }
}

/// GL-04b：trait 方法级泛型的显式实参个数错误 → E-TYPE-MISMATCH。
/// （泛型 trait/impl 自身 const 形参与方法级泛型的组合已在 `trait_method_const_combo` 覆盖正例。）
#[test]
fn trait_method_type_params_negative() {
    prepare("trait_method_generic_neg");
    let home = target_home("trait_method_generic_neg");
    let cases: &[(&str, &str, &str)] = &[
        (
            "arity",
            "trait Show { fn show<T>(&self, x: T) T }\nstruct Leaf { v: i64 }\nimpl Show for Leaf {\n    fn show<U>(&self, x: U) U { return x }\n}\nfn main() i64 {\n    let leaf: Leaf = Leaf(1i64)\n    let a: i64 = leaf.show::<i64, u8>(5i64)\n    return a\n}\n",
            "E-TYPE-MISMATCH",
        ),
    ];
    for (name, text, code) in cases {
        let src = source("trait_method_generic_neg", name, text);
        let (c, out, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应报 {code}：{err}");
    }
}

/// GL-04b：泛型 trait / 泛型 impl 的方法级泛型——trait 级类型实参与方法级类型实参共同代入
/// trait 声明侧签名（`Show$i64`/`Conv$i64`/`Plain`），impl 侧生成具体方法；trait 与 impl 方法
/// 类型形参名可不同。
#[test]
fn trait_method_type_params_generic_trait_and_impl_run() {
    prepare("trait_method_generic2");
    let home = target_home("trait_method_generic2");
    let text = prog(
        &[r#"trait Show<T> {
    fn show<U>(&self, x: T, y: U) U
}
trait Conv<T> {
    fn conv<U>(&self, x: T, y: U) U
}
trait Plain {
    fn id<U>(&self, x: U) U
}
struct Leaf {
    v: i64,
}
impl Show<i64> for Leaf {
    fn show<U>(&self, x: i64, y: U) U {
        let _ = x
        return y
    }
}
struct Boxed<T> {
    value: T,
}
impl<T> Plain for Boxed<T> {
    fn id<U>(&self, x: U) U {
        let _ = self.value
        return x
    }
}
impl<T> Conv<T> for Boxed<T> {
    fn conv<U>(&self, x: T, y: U) U {
        let _ = x
        let _ = self.value
        return y
    }
}"#],
        r#"    let leaf: Leaf = Leaf(1i64)
    let a: i64 = leaf.show(2i64, 5i64)
    if a != 5i64 { return 1i64 }
    let b: Boxed<i64> = Boxed(3i64)
    let c: i64 = b.id(6i64)
    if c != 6i64 { return 2i64 }
    let d: i64 = b.conv(4i64, 7)
    if d != 7i64 { return 3i64 }
    let e: i64 = b.conv(4i64, 8i64)
    if e != 8i64 { return 4i64 }
    return 0i64"#,
    );
    let src = source("trait_method_generic2", "trait_method_generic2.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "泛型 trait/泛型 impl 方法级泛型正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "Show$i64", "Conv$i64", "Plain", "show$i64", "conv$i64", "id$i64",
    ] {
        assert!(
            mir.contains(inst),
            "MIR 应含 trait/方法实例 {inst}：\n{mir}"
        );
    }
}

/// GL-04b：方法级泛型 inherent 关联函数——`Pair::make::<V>` 隐藏/显式类型实参、方法级类型实参
/// 由实参与返回期望共同推断，生成 `make$<args>` 实例并支持无后缀字面量与嵌套泛型实参。
#[test]
fn generic_assoc_fn_method_type_params_run() {
    prepare("assoc_method_generic");
    let home = target_home("assoc_method_generic");
    let text = prog(
        &[r#"struct Boxed<T> {
    value: T,
}
struct Pair<T, U> {
    a: T,
    b: U,
}
impl<T, U> Pair<T, U> {
    fn make<V>(a: T, b: U, v: V) Pair<T, U> {
        let _ = v
        return Pair::<T, U>(a, b)
    }
    fn make_two<V, W>(a: T, b: U, v: V, w: W) Pair<T, U> {
        let _ = v
        let _ = w
        return Pair::<T, U>(a, b)
    }
}"#],
        r#"    let p: Pair<i64, u8> = Pair::make(1, 2, true)
    if p.a != 1i64 || p.b != 2u8 { return 1i64 }
    let q: Pair<i64, u8> = Pair::<i64, u8>::make(3, 4, 5u8)
    if q.a != 3i64 || q.b != 4u8 { return 2i64 }
    let r: Pair<i64, u8> = Pair::make(6i64, 7u8, Boxed(8i64))
    if r.a != 6i64 || r.b != 7u8 { return 3i64 }
    let s: Pair<i64, u8> = Pair::make_two(9, 10, true, 'A')
    if s.a != 9i64 || s.b != 10u8 { return 4i64 }
    return 0i64"#,
    );
    let src = source("assoc_method_generic", "assoc_method_generic.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "方法级泛型关联函数正例应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "make$bool",
        "make$u8",
        "make$g$Boxed$i64",
        "make_two$bool$char",
    ] {
        assert!(mir.contains(inst), "MIR 应含方法实例 {inst}：\n{mir}");
    }
}

/// GL-04b：方法级泛型关联函数无法确定方法类型实参/显式 impl 实参个数不符时按既有诊断拒绝。
#[test]
fn generic_assoc_fn_method_type_params_negative() {
    prepare("assoc_method_generic_neg");
    let home = target_home("assoc_method_generic_neg");
    let cases: &[(&str, &str)] = &[
        (
            "arity",
            "struct Pair<T, U> { a: T, b: U }\nimpl<T, U> Pair<T, U> {\n    fn make<V>(a: T, b: U, v: V) Pair<T, U> {\n        let _ = v\n        return Pair::<T, U>(a, b)\n    }\n}\nfn main() i64 {\n    let p: Pair<i64, u8> = Pair::<i64>::make(1, 2, true)\n    return 0i64\n}\n",
        ),
        (
            "cannot_infer_method",
            "struct Pair<T, U> { a: T, b: U }\nimpl<T, U> Pair<T, U> {\n    fn unknown<V>() Pair<T, U> {\n        loop { }\n    }\n}\nfn main() i64 {\n    let p: Pair<i64, u8> = Pair::unknown()\n    return 0i64\n}\n",
        ),
    ];
    for (name, text) in cases {
        let src = source("assoc_method_generic_neg", name, text);
        let (c, out, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH"),
            "[{name}] 应报 E-TYPE-MISMATCH：{err}"
        );
    }
}

/// 2027-01-03 GL-11c R12：trait 方法签名中的 `Self`（S3）——返回 `Self`、`&Self` 参数、
/// 默认方法内 `Self`、泛型 `T: Trait` 调用；含 `Self` 签名的 trait 拒绝 `dyn`。
#[test]
fn trait_self_signatures_and_dyn_rejection() {
    let home = target_home("trait_self");
    let ok = format!(
        r#"{HDR}struct V {{ n: i64 }}
trait Dup {{
    fn dup(&self) Self
}}
impl Dup for V {{
    fn dup(&self) V {{ return V(self.n + 1i64) }}
}}
trait Same {{
    fn same(&self, other: &Self) bool
}}
impl Same for V {{
    fn same(&self, other: &V) bool {{ return self.n == other.n }}
}}
trait Twice {{
    fn dup(&self) Self
    fn twice(&self) Self {{
        let a: Self = self.dup()
        return a.dup()
    }}
}}
impl Twice for V {{
    fn dup(&self) V {{ return V(self.n + 1i64) }}
}}
fn clone_twice<T: Dup>(x: &T) T {{
    let y: T = x.dup()
    return y.dup()
}}
fn main() i64 {{
    let a: V = V(1i64)
    let b: V = a.dup()
    if b.n != 2i64 {{ return 1i64 }}
    if a.same(&b) {{ return 2i64 }}
    if !a.same(&a) {{ return 3i64 }}
    let c: V = clone_twice(&a)
    if c.n != 3i64 {{ return 4i64 }}
    let d: V = a.twice()
    if d.n != 3i64 {{ return 5i64 }}
    return 0i64
}}
"#
    );
    let p = source("trait_self", "ok.man", &ok);
    let (c, out, err) = run_env(&home, &[], &["--run", p.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "trait Self 程序应 exit 0：{out}{err}");

    let bad = format!(
        r#"{HDR}struct V {{ n: i64 }}
trait Dup {{
    fn dup(&self) Self
}}
impl Dup for V {{
    fn dup(&self) V {{ return V(self.n + 1i64) }}
}}
fn main() i64 {{
    let a: V = V(1i64)
    let _d: &dyn Dup = &a
    return 0i64
}}
"#
    );
    let pb = source("trait_self", "dyn_bad.man", &bad);
    let (cb, outb, errb) = run_env(&home, &[], &["--check", pb.to_str().expect("utf8")]);
    assert_eq!(cb, Some(1), "含 Self 签名的 dyn trait 应被拒：{outb}{errb}");
    assert!(
        errb.contains("E-DYN-NOT-OBJECT-SAFE") && errb.contains("Self"),
        "应报 E-DYN-NOT-OBJECT-SAFE 且说明 Self：{outb}{errb}"
    );
}
