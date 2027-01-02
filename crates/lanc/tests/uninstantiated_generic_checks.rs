//! GL-04b：未实例化泛型模板的轻量检查（声明/体结构与具体实参无关的规则）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-uninst-generic-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-uninst-generic-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-uninst-generic-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_env(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .env("MAN_HOME", home)
        .output()
        .expect("跑 lanc");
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

#[test]
fn uninstantiated_generics_light_check_accepts_valid_templates() {
    prepare("uninst_ok");
    let home = target_home("uninst_ok");
    let text = prog(
        &[r#"fn unused_id<T>(x: T) T {
    return x
}
struct UnusedPair<T, U> {
    a: T,
    b: U,
}
enum UnusedMaybe<T> {
    Some(T),
    None,
}
struct Holder<T> {
    v: T,
}
impl<T> Holder<T> {
    fn get(&self) T {
        return self.v
    }
    fn pick(&self, x: T) T {
        let _ = self
        return x
    }
}
impl Leaf {
    fn unused_method<U>(x: U) U {
        let mut i: i64 = 0i64
        while i < 1i64 {
            i = i + 1i64
            if i == 1i64 {
                break
            }
            continue
        }
        return x
    }
}
struct Leaf {
    v: i64,
}
fn nested_shadow<T>(x: T) T {
    let y: i64 = 1i64
    if true {
        let y: i64 = 2i64
        let _ = y
    }
    let _ = y
    return x
}
trait UnusedTr {
    fn m<U>(&self, x: U) U
}
struct TLeaf {
    v: i64,
}
impl UnusedTr for TLeaf {
    fn m<U>(&self, x: U) U {
        let y: i64 = 1i64
        if true {
            let y: i64 = 2i64
            let _ = y
        }
        let _ = y
        return x
    }
}
fn id_i64(x: i64) i64 {
    return x
}
fn builtin_types_ok<T>(x: T, v: Vec<String>, o: Option<T>, b: Box<T>) T {
    let _ = x
    let _ = v
    let _ = o
    let _ = b
    let _a: [u8; 3] = [0u8; 3]
    let _s: &str = "x"
    let _f: fn(T) i64 = id_i64
    let _n: usize = size_of::<T>()
    let g = |a: T| -> i64 {
        let _ = a
        return 1i64
    }
    let _ = g
    return x
}
trait UnusedBuiltinTr<U> {
    fn m<W>(&self, x: U, y: W) Option<U>
}
struct BuiltinFields<T> {
    a: T,
    b: Vec<String>,
    c: Option<T>,
    d: Vec<Option<Box<T>>>,
    e: [u8; 3],
    f: &str,
    g: *mut T,
}
struct Defaulted<T = Vec<i64>, U = Option<T>> {
    a: T,
    b: U,
}
struct KnownPt {
    x: i64,
    y: i64,
}
struct KnownTup(i64, i64)
enum KnownColor {
    Red,
    Green,
}
trait KnownShow {
    fn show(&self) i64
}
struct KnownShowWrap<T> {
    v: T,
}
impl<T> KnownShow for KnownShowWrap<T> {
    fn show(&self) i64 {
        let _ = self
        return 1i64
    }
}
trait Conv<U> {
    fn conv(&self, x: U) U
}
struct ConvWrap<T> {
    v: T,
}
impl<T> Conv<T> for ConvWrap<T> {
    fn conv(&self, x: T) T {
        let _ = self
        return x
    }
}
trait Mapper {
    fn map<U>(&self, x: U) U
}
struct MapWrap<T> {
    v: T,
}
impl<T> Mapper for MapWrap<T> {
    fn map<V>(&self, x: V) V {
        let _ = self
        return x
    }
}
trait SelfTaker<U> {
    fn take(&self, other: U) i64
}
struct SelfTakerWrap<T> {
    v: T,
}
impl<T> SelfTaker<SelfTakerWrap<T>> for SelfTakerWrap<T> {
    fn take(&self, other: Self) i64 {
        let _ = self
        let _ = other
        return 0i64
    }
}
struct InhW<T> {
    v: T,
}
impl<T> InhW<T> {
    fn f(&self) i64 {
        let _ = self
        return 1i64
    }
}
impl<T> InhW<T> {
    fn g(&self) i64 {
        let _ = self
        return 2i64
    }
}
struct InhV<T> {
    v: T,
}
impl<T> InhV<Vec<T>> {
    fn f(&self) i64 {
        let _ = self
        return 1i64
    }
}
impl InhV<i64> {
    fn f(&self) i64 {
        let _ = self
        return 2i64
    }
}
trait Defaulted<U = i64> {
    fn d(&self) U
}
struct DefaultedWrap<T> {
    v: T,
}
impl<T> Defaulted for DefaultedWrap<T> {
    fn d(&self) i64 {
        let _ = self
        return 1i64
    }
}
enum MaybeOk<T> {
    Some(T),
    None,
}
fn maybe_expr_ok<T>(x: T) T {
    let m: MaybeOk<T> = MaybeOk::<T>::None
    let _ = m
    return x
}
struct AssocPt {
    x: i64,
}
impl AssocPt {
    fn make(v: i64) AssocPt {
        return AssocPt(v)
    }
}
enum AssocColor {
    Red,
}
impl AssocColor {
    fn make() AssocColor {
        return AssocColor::Red
    }
}
struct AssocW<T> {
    v: T,
}
impl<T> AssocW<T> {
    fn make(v: T) AssocW<T> {
        return AssocW(v)
    }
}
const DEFAULT_BASE: usize = 3usize
struct ConstDefaulted<const A: usize, const B: usize = A * 2> {
    a: [u8; A],
    b: [u8; B],
}
struct ConstDefaulted2<const N: usize = DEFAULT_BASE + 1usize> {
    d: [u8; N],
}
trait TraitMethodGen {
    fn m<A, B = A, C: Copy>(&self, x: B, y: C) i64
}
fn assoc_ok<T>(x: T) T {
    let p: AssocPt = AssocPt::make(1i64)
    let _ = p
    let c: AssocColor = AssocColor::make()
    let _ = c
    let w: AssocW<T> = AssocW::make(x)
    let _ = w
    return x
}
fn known_shapes_ok<T>(p: KnownPt, q: KnownTup, c: KnownColor, x: T) T {
    let KnownPt { x: a, y: b } = p
    let _ = a
    let _ = b
    let KnownTup(u, w) = q
    let _ = u
    let _ = w
    let v: i64 = match c {
        KnownColor::Red => 1i64,
        KnownColor::Green => 2i64,
    }
    let _ = v
    let p2: KnownPt = KnownPt(1i64, 2i64)
    let _ = p2
    let c2: KnownColor = KnownColor::Red
    let _ = c2
    return x
}
fn bounded<T: UnusedBuiltinTr<i64>>(x: T) T {
    return x
}"#],
        r#"    let x: i64 = 0i64
    let mut i: i64 = 0i64
    loop {
        if i >= x {
            break
        }
        i = i + 1i64
    }
    return 0i64"#,
    );
    let src = source("uninst_ok", "uninst_ok.man", &text);
    let (c, out, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "合法未实例化泛型模板与循环内控制流应通过：{out}{err}"
    );
}

#[test]
fn uninstantiated_generic_template_defects_are_reported() {
    prepare("uninst_neg");
    let home = target_home("uninst_neg");
    let cases: &[(&str, &str, &str)] = &[
        (
            "dup_type_param.man",
            r#"fn f<T, T>(x: T) T {
    return x
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "dup_struct_field.man",
            r#"struct P<T> {
    a: T,
    a: i64,
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "dup_enum_variant.man",
            r#"enum E<T> {
    A(T),
    A(i64),
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "dup_param.man",
            r#"fn f<T>(x: T, x: T) T {
    return x
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "dup_generic_impl_method.man",
            r#"struct P<T> {
    a: T,
}
impl<T> P<T> {
    fn g(&self) i64 { return 1i64 }
    fn g(&self) i64 { return 2i64 }
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "break_outside_loop.man",
            r#"fn f<T>(x: T) T {
    break
    return x
}"#,
            "E-UNSUPPORTED",
        ),
        (
            "continue_outside_loop.man",
            r#"fn f<T>(x: T) T {
    continue
    return x
}"#,
            "E-UNSUPPORTED",
        ),
        (
            "method_generic_break.man",
            r#"struct Leaf {
    v: i64,
}
impl Leaf {
    fn unused_method<U>(x: U) U {
        break
        return x
    }
}"#,
            "E-UNSUPPORTED",
        ),
        (
            "dup_local_same_block.man",
            r#"fn f<T>(x: T) T {
    let y: i64 = 1i64
    let y: i64 = 2i64
    let _ = y
    return x
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "dup_local_tuple_pattern.man",
            r#"fn f<T>(x: T) T {
    let (a, b) = (1i64, 2i64)
    let a: i64 = 3i64
    let _ = a
    let _ = b
    return x
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "trait_template_break.man",
            r#"trait Tr {
    fn m<U>(&self, x: U) U
}
struct Leaf {
    v: i64,
}
impl Tr for Leaf {
    fn m<U>(&self, x: U) U {
        break
        return x
    }
}"#,
            "E-UNSUPPORTED",
        ),
        (
            "trait_template_dup_local.man",
            r#"trait Tr {
    fn m<U>(&self, x: U) U
}
struct Leaf {
    v: i64,
}
impl Tr for Leaf {
    fn m<U>(&self, x: U) U {
        let y: i64 = 1i64
        let y: i64 = 2i64
        let _ = y
        return x
    }
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "unknown_fn_param.man",
            r#"fn f<T>(x: Nope) T {
    return x
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_struct_field.man",
            r#"struct P<T> {
    a: Nope,
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_enum_variant.man",
            r#"enum E<T> {
    A(Nope),
    B,
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_impl_ret.man",
            r#"struct P<T> {
    a: T,
}
impl<T> P<T> {
    fn g(&self) Nope {
        let _ = self
        return self.a
    }
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_trait_method_sig.man",
            r#"trait Tr {
    fn m<T>(&self, x: Nope) T
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_generic_trait_sig.man",
            r#"trait Tr<T> {
    fn m(&self) Nope
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_body_let.man",
            r#"fn f<T>(x: T) T {
    let y: Nope = 0i64
    let _ = y
    return x
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_body_cast.man",
            r#"fn f<T>(x: T) T {
    let y = x as Nope
    let _ = y
    return x
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_body_closure.man",
            r#"fn f<T>(x: T) T {
    let g = |a: Nope| -> i64 {
        let _ = a
        return 1i64
    }
    let _ = g
    return x
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_body_layout.man",
            r#"fn f<T>(x: T) T {
    let _n: usize = size_of::<Nope>()
    return x
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "dup_trait_method_params.man",
            r#"trait Tr {
    fn m<T>(&self, x: T, x: T) T
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "unknown_typeparam_default.man",
            r#"struct P<T = Nope> {
    a: T,
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_bound_arg.man",
            r#"trait Tr<T> {
    fn m(&self) T
}
struct P<T: Tr<Nope>> {
    a: T,
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_impl_trait_arg.man",
            r#"trait Tr<T> {
    fn m(&self) i64
}
struct Wrap<T> {
    v: T,
}
impl<T> Tr<Nope> for Wrap<T> {
    fn m(&self) i64 {
        return 0i64
    }
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_impl_self_arg.man",
            r#"struct Pair<A, B> {
    a: A,
    b: B,
}
impl<T> Pair<Nope, T> {
    fn g(&self) i64 {
        return 0i64
    }
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_const_param_type.man",
            r#"struct P<const N: Nope> {
    a: [u8; N],
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_body_struct_pattern.man",
            r#"fn f<T>(x: T) T {
    let Nope { a } = x
    let _ = a
    return x
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_body_match_pattern.man",
            r#"fn f<T>(x: T) i64 {
    return match x {
        Nope::A => 0i64,
        _ => 1i64,
    }
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_body_iflet_pattern.man",
            r#"fn f<T>(x: T) T {
    if let Nope::A = x {
        return x
    } else {
        return x
    }
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_body_letelse_pattern.man",
            r#"fn f<T>(x: T) T {
    let Nope::A = x else { return x }
    return x
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_array_len_type.man",
            r#"struct P<T> {
    a: [u8; size_of::<Nope>()],
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "unknown_const_default_expr.man",
            r#"struct P<const N: usize = size_of::<Nope>()> {
    a: [u8; N],
}"#,
            "E-TYPE-UNKNOWN",
        ),
        (
            "struct_pattern_unknown_field.man",
            r#"struct Pt {
    x: i64,
    y: i64,
}
fn f<T>(p: Pt, x: T) T {
    let Pt { y: a, z: b } = p
    let _ = a
    let _ = b
    return x
}"#,
            "E-FIELD-UNKNOWN",
        ),
        (
            "struct_pattern_dup_field.man",
            r#"struct Pt {
    x: i64,
    y: i64,
}
fn f<T>(p: Pt, x: T) T {
    let Pt { x: a, x: b } = p
    let _ = a
    let _ = b
    return x
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "struct_pattern_missing_field.man",
            r#"struct Pt {
    x: i64,
    y: i64,
}
fn f<T>(p: Pt, x: T) T {
    let Pt { x: a } = p
    let _ = a
    return x
}"#,
            "E-TYPE-MISMATCH",
        ),
        (
            "tuple_struct_pattern_arity.man",
            r#"struct Pair(i64, i64)
fn f<T>(q: Pair, x: T) T {
    let Pair(a) = q
    let _ = a
    return x
}"#,
            "E-TYPE-MISMATCH",
        ),
        (
            "named_struct_with_tuple_pattern.man",
            r#"struct Pt {
    x: i64,
    y: i64,
}
fn f<T>(p: Pt, x: T) T {
    let Pt(a) = p
    let _ = a
    return x
}"#,
            "E-TYPE-MISMATCH",
        ),
        (
            "tuple_struct_with_named_pattern.man",
            r#"struct Pair(i64, i64)
fn f<T>(q: Pair, x: T) T {
    let Pair { a } = q
    let _ = a
    return x
}"#,
            "E-TYPE-MISMATCH",
        ),
        (
            "enum_pattern_unknown_variant.man",
            r#"enum Color {
    Red,
    Green,
}
fn f<T>(c: Color, x: T) T {
    let v: i64 = match c {
        Color::Blue => 1i64,
        _ => 0i64,
    }
    let _ = v
    return x
}"#,
            "E-VARIANT-UNKNOWN",
        ),
        (
            "generic_enum_pattern_unknown_variant.man",
            r#"enum Maybe<T> {
    Some(T),
    None,
}
fn f<T>(m: Maybe<T>, x: T) T {
    let v: i64 = match m {
        Maybe::Bogus => 1i64,
        _ => 0i64,
    }
    let _ = v
    return x
}"#,
            "E-VARIANT-UNKNOWN",
        ),
        (
            "enum_variant_expr_unknown.man",
            r#"enum Color {
    Red,
    Green,
}
fn f<T>(x: T) T {
    let c: Color = Color::Blue
    let _ = c
    return x
}"#,
            "E-VARIANT-UNKNOWN",
        ),
        (
            "struct_ctor_arity.man",
            r#"struct Pt {
    x: i64,
    y: i64,
}
fn f<T>(x: T) T {
    let p: Pt = Pt(1i64)
    let _ = p
    return x
}"#,
            "E-CALL-ARITY",
        ),
        (
            "generic_struct_ctor_arity.man",
            r#"struct Pair<A> {
    a: A,
    b: A,
}
fn f<T>(x: T) T {
    let p: Pair<i64> = Pair(x)
    let _ = p
    return x
}"#,
            "E-CALL-ARITY",
        ),
        (
            "trait_impl_unknown_trait.man",
            r#"struct Wrap<T> {
    v: T,
}
impl<T> Nope for Wrap<T> {
    fn nope(&self) i64 {
        return 0i64
    }
}"#,
            "E-RESOLVE-UNDEFINED",
        ),
        (
            "trait_impl_missing_method.man",
            r#"trait Show {
    fn show(&self) i64
}
struct Wrap<T> {
    v: T,
}
impl<T> Show for Wrap<T> {}"#,
            "E-TRAIT-METHOD-MISSING",
        ),
        (
            "trait_impl_extra_method.man",
            r#"trait Show {
    fn show(&self) i64
}
struct Wrap<T> {
    v: T,
}
impl<T> Show for Wrap<T> {
    fn show(&self) i64 {
        let _ = self
        return 1i64
    }
    fn other(&self) i64 {
        let _ = self
        return 2i64
    }
}"#,
            "E-METHOD-NOT-FOUND",
        ),
        (
            "trait_impl_wrong_receiver.man",
            r#"trait Show {
    fn show(&self) i64
}
struct Wrap<T> {
    v: T,
}
impl<T> Show for Wrap<T> {
    fn show(&mut self) i64 {
        let _ = self
        return 1i64
    }
}"#,
            "E-TYPE-MISMATCH",
        ),
        (
            "trait_impl_param_count.man",
            r#"trait Show {
    fn show(&self, x: i64) i64
}
struct Wrap<T> {
    v: T,
}
impl<T> Show for Wrap<T> {
    fn show(&self) i64 {
        let _ = self
        return 1i64
    }
}"#,
            "E-TYPE-MISMATCH",
        ),
        (
            "trait_impl_param_type.man",
            r#"trait Show {
    fn show(&self, x: i64) i64
}
struct Wrap<T> {
    v: T,
}
impl<T> Show for Wrap<T> {
    fn show(&self, x: bool) i64 {
        let _ = self
        let _ = x
        return 1i64
    }
}"#,
            "E-TYPE-MISMATCH",
        ),
        (
            "trait_impl_wrong_ret.man",
            r#"trait Show {
    fn show(&self) i64
}
struct Wrap<T> {
    v: T,
}
impl<T> Show for Wrap<T> {
    fn show(&self) bool {
        let _ = self
        return true
    }
}"#,
            "E-TYPE-MISMATCH",
        ),
        (
            "trait_impl_method_generic_arity.man",
            r#"trait Show {
    fn show<U>(&self, x: U) U
}
struct Wrap<T> {
    v: T,
}
impl<T> Show for Wrap<T> {
    fn show<U, V>(&self, x: U) U {
        let _ = self
        return x
    }
}"#,
            "E-TYPE-MISMATCH",
        ),
        (
            "dup_trait_method.man",
            r#"trait Show {
    fn show(&self) i64
    fn show(&self) bool
}
struct S {
    v: i64,
}
impl Show for S {
    fn show(&self) i64 {
        return 1i64
    }
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "dup_trait_method_generic.man",
            r#"trait Show<T> {
    fn show(&self) T
    fn show(&self) T
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "trait_impl_generic_param_type.man",
            r#"trait Conv<U> {
    fn conv(&self, x: U) U
}
struct Wrap<T> {
    v: T,
}
impl<T> Conv<T> for Wrap<T> {
    fn conv(&self, x: bool) T {
        let _ = self
        let _ = x
        return self.v
    }
}"#,
            "E-TYPE-MISMATCH",
        ),
        (
            "generic_inherent_dup_overlap.man",
            r#"struct W<T> {
    v: T,
}
impl<T> W<T> {
    fn f(&self) i64 {
        let _ = self
        return 1i64
    }
}
impl<U> W<U> {
    fn f(&self) i64 {
        let _ = self
        return 2i64
    }
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "generic_inherent_vs_specific.man",
            r#"struct W<T> {
    v: T,
}
impl<T> W<T> {
    fn f(&self) i64 {
        let _ = self
        return 1i64
    }
}
impl W<i64> {
    fn f(&self) i64 {
        let _ = self
        return 2i64
    }
}"#,
            "E-RESOLVE-DUPLICATE",
        ),
        (
            "trait_args_missing.man",
            r#"trait Conv<U> {
    fn conv(&self, x: U) U
}
struct W<T> {
    v: T,
}
impl<T> Conv for W<T> {
    fn conv(&self, x: i64) i64 {
        let _ = self
        let _ = x
        return x
    }
}"#,
            "E-UNSUPPORTED",
        ),
        (
            "trait_args_too_many.man",
            r#"trait Conv<U> {
    fn conv(&self, x: U) U
}
struct W<T> {
    v: T,
}
impl<T> Conv<i64, u8> for W<T> {
    fn conv(&self, x: i64) i64 {
        let _ = self
        let _ = x
        return x
    }
}"#,
            "E-TYPE-MISMATCH",
        ),
        (
            "generic_variant_expr_unknown.man",
            r#"enum Maybe<T> {
    Some(T),
    None,
}
fn f<T>(x: T) T {
    let m: Maybe<i64> = Maybe::<i64>::Bogus
    let _ = m
    return x
}"#,
            "E-VARIANT-UNKNOWN",
        ),
        (
            "assoc_fn_unknown.man",
            r#"struct Pt {
    x: i64,
}
impl Pt {
    fn make(v: i64) Pt {
        return Pt(v)
    }
}
fn f<T>(x: T) T {
    let p: Pt = Pt::nope(1i64)
    let _ = p
    return x
}"#,
            "E-METHOD-NOT-FOUND",
        ),
        (
            "assoc_fn_unknown_turbofish.man",
            r#"struct Pt {
    x: i64,
}
impl Pt {
    fn make<U>(v: U) Pt {
        let _ = v
        return Pt(1i64)
    }
}
fn f<T>(x: T) T {
    let p: Pt = Pt::nope::<i64>(1i64)
    let _ = p
    return x
}"#,
            "E-METHOD-NOT-FOUND",
        ),
        (
            "const_default_forward_ref.man",
            r#"struct P<const A: usize = B, const B: usize = 2> {
    a: [u8; A],
}"#,
            "E-TYPE-MISMATCH",
        ),
        (
            "trait_method_default_forward.man",
            r#"trait Tr {
    fn m<A = B, B = i64>(&self, x: A) i64
}"#,
            "E-TYPE-MISMATCH",
        ),
        (
            "trait_method_bound_unknown.man",
            r#"trait Tr {
    fn m<U: Nope>(&self, x: U) U
}"#,
            "E-UNSUPPORTED",
        ),
        (
            "const_default_later_type.man",
            r#"struct P<const N: usize = size_of::<U>(), U = i64> {
    a: [u8; 1],
}"#,
            "E-TYPE-MISMATCH",
        ),
    ];
    for (name, decl, code) in cases {
        let text = format!("{HDR}{decl}\nfn main() i64 {{\n    return 0i64\n}}\n");
        let src = source("uninst_neg", name, &text);
        let (c, out, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应报 {code}：{err}");
    }
}

#[test]
fn instantiated_generics_still_use_full_checks_without_duplicate_light_diags() {
    prepare("inst_dup");
    let home = target_home("inst_dup");
    let text = prog(
        &[r#"struct P<T> {
    a: T,
    a: T,
}"#],
        r#"    let p: P<i64> = P::<i64>(1i64, 2i64)
    let _ = p
    return 0i64"#,
    );
    let src = source("inst_dup", "inst_dup.man", &text);
    let (c, out, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(1),
        "实例化泛型 struct 的重复字段应被既有检查拒绝：{out}{err}"
    );
    assert!(
        err.contains("E-RESOLVE-DUPLICATE"),
        "应报 E-RESOLVE-DUPLICATE：{err}"
    );
    assert!(
        !err.contains("未实例化泛型模板"),
        "已实例化模板不应再走轻量检查（避免重复诊断）：{err}"
    );
}
