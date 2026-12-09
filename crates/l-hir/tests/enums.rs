//! enum 声明 → 类型系统。

use l_frontend::parse;
use l_hir::{check, resolve, NoLibraries};
use l_types::{EnumId, Target, TyData};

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

const ERROR: &str = "enum Error {\n    Timeout,\n    Busy(u32),\n}\n";

#[test]
fn enum_declaration_becomes_a_type() {
    let out = lower(ERROR);
    let def = out.types.enum_def(EnumId(0)).expect("应该有枚举");
    assert_eq!(def.name, "Error");
    assert_eq!(def.variants.len(), 2);
    assert!(def.variants[0].fields.is_empty());
    assert_eq!(def.variants[1].fields.len(), 1);
}

#[test]
fn enum_can_be_used_as_parameter_and_return_type() {
    let src = format!("{ERROR}fn handle(e: Error) Error {{\n    return e\n}}\n");
    let out = lower(&src);
    let f = out.hir.fn_by_name("handle").unwrap();
    assert!(matches!(out.types.data(f.params[0].ty), TyData::Enum(_)));
    assert!(matches!(out.types.data(f.ret), TyData::Enum(_)));
}

#[test]
fn enum_layout_is_computed() {
    let out = lower(ERROR);
    let ty = enum_ty(&out, "Error").unwrap();
    let layout = out.types.layout_of(ty);
    // tag 4 + payload(u32, 对齐 4) → 8 字节
    assert_eq!(layout.size, 8);
    assert_eq!(layout.align, 4);
}

#[test]
fn enum_with_wide_payload_aligns_up() {
    let src = "enum E {\n    A,\n    B(u64),\n}\n";
    let out = lower(src);
    let ty = enum_ty(&out, "E").unwrap();
    let layout = out.types.layout_of(ty);
    assert_eq!(layout.align, 8);
    assert_eq!(layout.size, 16);
}

#[test]
fn duplicate_enum_is_reported() {
    assert_eq!(
        codes("enum E {\n    A,\n}\nenum E {\n    B,\n}\n"),
        vec!["E-RESOLVE-DUPLICATE"]
    );
}

#[test]
fn enum_and_struct_share_the_type_namespace() {
    // 同名 struct 与 enum 要冲突
    assert_eq!(
        codes("struct S {\n    a: i64,\n}\nenum S {\n    A,\n}\n"),
        vec!["E-RESOLVE-DUPLICATE"]
    );
}

#[test]
fn unknown_enum_payload_type_is_reported() {
    assert_eq!(codes("enum E {\n    A(Nope),\n}\n"), vec!["E-TYPE-UNKNOWN"]);
}

#[test]
fn enum_as_struct_field() {
    let src = format!("{ERROR}struct State {{\n    err: Error,\n    count: u32,\n}}\n");
    let out = lower(&src);
    let state = struct_ty(&out, "State").unwrap();
    // Error 8 字节对齐 4；u32 对齐 4 → 12
    assert_eq!(out.types.layout_of(state).size, 12);
}

#[test]
fn enum_typechecks_in_signature() {
    let src =
        format!("{ERROR}fn is_timeout(e: Error) bool {{\n    let _ = e\n    return true\n}}\n");
    let parsed = parse(&src);
    assert!(parsed.diags.is_empty(), "{:#?}", parsed.diags);
    let mut out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(out.diags.is_empty(), "{:#?}", out.diags);
    let diags = check(&mut out.hir, &mut out.types);
    assert!(diags.is_empty(), "{diags:#?}");
}

// ------------------------------------------------------------------ 辅助

fn enum_ty(out: &l_hir::ResolveResult, name: &str) -> Option<l_types::TyId> {
    (0..out.types.len())
        .map(|n| l_types::TyId(n as u32))
        .find(|id| {
            matches!(out.types.data(*id), TyData::Enum(e)
            if out.types.enum_def(*e).is_some_and(|d| d.name == name))
        })
}

fn struct_ty(out: &l_hir::ResolveResult, name: &str) -> Option<l_types::TyId> {
    (0..out.types.len())
        .map(|n| l_types::TyId(n as u32))
        .find(|id| {
            matches!(out.types.data(*id), TyData::Struct(s)
            if out.types.struct_def(*s).is_some_and(|d| d.name == name))
        })
}
