//! struct 声明 → 类型系统（端到端）。

use l_frontend::parse;
use l_hir::{check, resolve, NoLibraries};
use l_types::{Target, TyData, TyId};

fn lower(src: &str) -> l_hir::ResolveResult {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);
    let out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(out.diags.is_empty(), "解析层: {:#?}", out.diags);
    out
}

fn codes(src: &str) -> Vec<&'static str> {
    let parsed = parse(src);
    let out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    out.diags.iter().map(|d| d.code).collect()
}

#[test]
fn struct_declaration_becomes_a_type() {
    let out = lower("struct Point {\n    x: i64,\n    y: i64,\n}\n");
    // 两个 i64 字段：16 字节，对齐 8
    let id = out
        .types
        .struct_def(l_types::StructId(0))
        .map(|d| d.name.clone());
    assert_eq!(id.as_deref(), Some("Point"));
}

#[test]
fn struct_can_be_used_as_a_parameter_type() {
    let out = lower(
        "struct Point {\n    x: i64,\n    y: i64,\n}\n\
         fn move_by(p: *mut Point, dx: i64) {\n}\n",
    );
    let f = out.hir.fn_by_name("move_by").unwrap();
    let TyData::Ptr { inner, .. } = out.types.data(f.params[0].ty) else {
        panic!("应该是 *mut Point");
    };
    assert!(
        matches!(out.types.data(*inner), TyData::Struct(_)),
        "指针指向的应该是一个 struct"
    );
}

#[test]
fn struct_can_be_used_as_return_type() {
    let out = lower(
        "struct Point {\n    x: i64,\n}\n\
         fn origin() Point {\n    return origin()\n}\n",
    );
    let f = out.hir.fn_by_name("origin").unwrap();
    assert!(matches!(out.types.data(f.ret), TyData::Struct(_)));
}

#[test]
fn struct_layout_is_available() {
    let out = lower("struct Mixed {\n    a: u8,\n    b: u64,\n    c: u8,\n}\n");
    let id = out.hir_struct_ty("Mixed").expect("应该有 Mixed");
    let layout = out.types.layout_of(id);
    assert_eq!(layout.size, 24);
    assert_eq!(layout.align, 8);
}

#[test]
fn fields_have_offsets() {
    let out = lower("struct Mixed {\n    a: u8,\n    b: u64,\n    c: u8,\n}\n");
    let id = out.hir_struct_ty("Mixed").unwrap();
    assert_eq!(out.types.field_by_name(id, "b").map(|(_, o, _)| o), Some(8));
    assert_eq!(
        out.types.field_by_name(id, "c").map(|(_, o, _)| o),
        Some(16)
    );
}

#[test]
fn unknown_type_is_reported() {
    assert_eq!(codes("fn f(x: Nope) {\n}\n"), vec!["E-TYPE-UNKNOWN"]);
}

#[test]
fn duplicate_struct_is_reported() {
    assert_eq!(
        codes("struct S {\n    a: i64,\n}\nstruct S {\n    b: i64,\n}\n"),
        vec!["E-RESOLVE-DUPLICATE"]
    );
}

#[test]
fn nested_struct_field() {
    let out = lower(
        "struct Inner {\n    v: u64,\n}\n\
         struct Outer {\n    tag: u8,\n    inner: Inner,\n}\n",
    );
    let outer = out.hir_struct_ty("Outer").unwrap();
    // u8 占 0，Inner(8 字节) 对齐到 8 → 16
    assert_eq!(out.types.layout_of(outer).size, 16);
    let (_, offset, ty) = out.types.field_by_name(outer, "inner").unwrap();
    assert_eq!(offset, 8);
    assert!(matches!(out.types.data(ty), TyData::Struct(_)));
}

#[test]
fn struct_in_slice_style_code_typechecks() {
    let src = r#"
struct Registers {
    control: u32,
    status: u32,
}

fn poke(base: *mut Registers, value: u32) {
    let _ = base
    let _ = value
}
"#;
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "{:#?}", parsed.diags);
    let mut out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(out.diags.is_empty(), "{:#?}", out.diags);

    let diags = check(&mut out.hir, &mut out.types);
    assert!(diags.is_empty(), "不该有类型错误: {diags:#?}");

    let f = out.hir.fn_by_name("poke").unwrap();
    let TyData::Ptr { inner, .. } = out.types.data(f.params[0].ty) else {
        panic!()
    };
    assert!(matches!(out.types.data(*inner), TyData::Struct(_)));
}

/// 测试辅助：按名字找 struct 的 TyId。
trait StructLookup {
    fn hir_struct_ty(&self, name: &str) -> Option<TyId>;
}

impl StructLookup for l_hir::ResolveResult {
    fn hir_struct_ty(&self, name: &str) -> Option<TyId> {
        let mut i = 0u32;
        loop {
            let def = self.types.struct_def(l_types::StructId(i))?;
            if def.name == name {
                return Some(
                    (0..self.types.len())
                        .map(|n| TyId(n as u32))
                        .find(|id| matches!(self.types.data(*id), TyData::Struct(s) if s.0 == i))
                        .unwrap(),
                );
            }
            i += 1;
        }
    }
}
