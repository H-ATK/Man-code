//! 结构体 v0.3 第 1 步：声明、名字解析、基础检查。
//!
//! 构造与字段访问还没接（见 docs/spec/structs-v0.3-draft.md §7）。

use man_frontend::parse_program;
use man_sema::analyze;

fn codes(src: &str) -> Vec<&'static str> {
    let (program, parse_diags) = parse_program(src);
    let mut all: Vec<&'static str> = parse_diags.iter().map(|d| d.code).collect();
    if all.is_empty() {
        all.extend(analyze(&program).diags.iter().map(|d| d.code));
    }
    all
}

fn ok(src: &str) {
    assert_eq!(codes(src), Vec::<&str>::new(), "source:\n{src}");
}

#[test]
fn a_simple_struct_parses() {
    ok("struct Point {\n    x: i64,\n    y: i64,\n}\n");
}

#[test]
fn fields_may_be_separated_by_newlines_or_commas() {
    ok("struct A {\n    x: i64\n    y: i64\n}\n");
    ok("struct B { x: i64, y: i64 }\n");
}

#[test]
fn a_struct_can_reference_a_later_struct() {
    ok("struct Outer {\n    inner: Inner,\n}\nstruct Inner {\n    v: i64,\n}\n");
}

#[test]
fn duplicate_field_is_e0501() {
    assert_eq!(
        codes("struct Bad {\n    x: i64,\n    x: u8,\n}\n"),
        vec!["E0501"]
    );
}

#[test]
fn duplicate_struct_name_is_e0503() {
    assert_eq!(
        codes("struct A {\n    x: i64,\n}\nstruct A {\n    y: i64,\n}\n"),
        vec!["E0503"]
    );
}

#[test]
fn unknown_field_type_is_e0109() {
    assert_eq!(codes("struct A {\n    x: Nope,\n}\n"), vec!["E0109"]);
}

#[test]
fn struct_typed_parameter_is_accepted_by_sema() {
    // 语义层认识这个类型；能不能生成代码是下一步的事
    ok("struct Point {\n    x: i64,\n}\nfn take p: Point {\n}\n");
}

#[test]
fn taking_the_address_of_a_struct_is_rejected_for_now() {
    // *Point 需要结构体指针，留到第 3 步
    assert_eq!(
        codes("struct Point {\n    x: i64,\n}\nfn take p: Point {\n    let q = &p\n}\n"),
        vec!["E0407"]
    );
}
