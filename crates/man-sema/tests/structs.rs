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
    // 用指针字段验证前向引用（按值嵌套暂不支持）
    ok("struct Outer {\n    inner: *Inner,\n}\nstruct Inner {\n    v: i64,\n}\n");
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
fn construction_and_field_access_typecheck() {
    ok("struct Point {\n    x: i64,\n    y: i64,\n}\nlet p = Point(1, 2)\nprint p.x\nprint p.y\n");
}

#[test]
fn field_access_yields_the_field_type() {
    ok("struct P {\n    x: i64,\n}\nlet p = P(1)\nlet v: i64 = p.x\n");
    assert_eq!(
        codes("struct P {\n    x: i64,\n}\nlet p = P(1)\nlet v: bool = p.x\n"),
        vec!["E0102"]
    );
}

#[test]
fn wrong_argument_count_is_e0504() {
    assert_eq!(
        codes("struct P {\n    x: i64,\n    y: i64,\n}\nlet p = P(1)\n"),
        vec!["E0504"]
    );
}

#[test]
fn wrong_field_argument_type_is_e0102() {
    assert_eq!(
        codes("struct P {\n    x: i64,\n}\nlet p = P(\"hi\")\n"),
        vec!["E0102"]
    );
}

#[test]
fn unknown_field_is_e0505() {
    assert_eq!(
        codes("struct P {\n    x: i64,\n}\nlet p = P(1)\nprint p.z\n"),
        vec!["E0505"]
    );
}

#[test]
fn field_access_on_non_struct_is_e0506() {
    assert_eq!(codes("let n = 1\nprint n.x\n"), vec!["E0506"]);
}

// ---------------------------------------------------------------- 字段写（第 3 步）

#[test]
fn field_write_works_on_mutable_variables() {
    ok("struct P {\n    x: i64,\n}\nlet mut p = P(1)\np.x = 2\nprint p.x\n");
    ok("struct P {\n    x: i64,\n}\nlet mut p = P(1)\np.x += 2\n");
}

#[test]
fn field_write_on_immutable_variable_is_e0103() {
    assert_eq!(
        codes("struct P {\n    x: i64,\n}\nlet p = P(1)\np.x = 2\n"),
        vec!["E0103"]
    );
}

#[test]
fn field_write_with_wrong_type_is_e0102() {
    assert_eq!(
        codes("struct P {\n    x: i64,\n}\nlet mut p = P(1)\np.x = \"hi\"\n"),
        vec!["E0102"]
    );
}

#[test]
fn field_write_to_unknown_field_is_e0505() {
    assert_eq!(
        codes("struct P {\n    x: i64,\n}\nlet mut p = P(1)\np.z = 2\n"),
        vec!["E0505"]
    );
}

#[test]
fn field_write_on_non_struct_is_e0506() {
    assert_eq!(codes("let mut n = 1\nn.x = 2\n"), vec!["E0506"]);
}

#[test]
fn passing_the_wrong_struct_type_is_e0102() {
    assert_eq!(
        codes("struct A {\n    x: i64,\n}\nstruct B {\n    y: i64,\n}\nfn take p: A -> i64 {\n    return 1\n}\nlet b = B(1)\nprint take(b)\n"),
        vec!["E0102"]
    );
}

// ---------------------------------------------------------------- 下标（第 6 步）

#[test]
fn index_read_and_write_need_unsafe() {
    // 用 null 初始化，避免引入"转换也要 unsafe"的干扰
    assert_eq!(codes("let q: *i64 = null\nprint q[0]\n"), vec!["E0401"]);
    assert_eq!(codes("let q: *i64 = null\nq[0] = 2\n"), vec!["E0401"]);
}

#[test]
fn index_works_in_unsafe() {
    ok("let mut x = 1\nlet p = &x\nunsafe {\n    let q = p as *i64\n    q[0] = 2\n    print q[0]\n}\n");
}

#[test]
fn index_on_non_pointer_is_e0102() {
    assert_eq!(
        codes("let n = 1\nunsafe {\n    print n[0]\n}\n"),
        vec!["E0102"]
    );
}

#[test]
fn index_must_be_an_integer() {
    assert_eq!(
        codes("let mut x = 1\nlet p = &x\nunsafe {\n    print p[\"a\"]\n}\n"),
        vec!["E0406"]
    );
}

#[test]
fn index_write_type_mismatch_is_e0102() {
    assert_eq!(
        codes("let mut x = 1\nlet p = &x\nunsafe {\n    p[0] = \"hi\"\n}\n"),
        vec!["E0102"]
    );
}

// ---------------------------------------------------------------- 类型查询（第 7 步）

#[test]
fn size_of_and_offset_of_are_i64() {
    ok("struct P {\n    x: i64,\n    y: i64,\n}\nlet a: i64 = size_of(P)\nlet b: i64 = offset_of(P, y)\n");
}

#[test]
fn size_of_unknown_struct_is_e0109() {
    assert_eq!(codes("print size_of(Nope)\n"), vec!["E0109"]);
}

#[test]
fn offset_of_unknown_field_is_e0505() {
    assert_eq!(
        codes("struct P {\n    x: i64,\n}\nprint offset_of(P, z)\n"),
        vec!["E0505"]
    );
}

#[test]
fn type_query_with_wrong_arity_is_e0504() {
    assert_eq!(
        codes("struct P {\n    x: i64,\n}\nprint size_of(P, P)\n"),
        vec!["E0504"]
    );
}

// ------------------------------------------------- 冻结验证时发现的三个回归

#[test]
fn a_function_body_that_is_one_unsafe_block_still_returns() {
    // 整个函数体包在 unsafe 里时，"总能返回"的分析必须认出来，
    // 否则会误报 E0106（声明了返回值但可能没 return）
    ok("fn f p: *i64 -> i64 {\n    unsafe {\n        return *p\n    }\n}\n");
}

#[test]
fn scalar_pointer_can_be_reinterpreted_as_struct_pointer() {
    // "把一段内存解释成结构体"——这是结构体指针最重要的用途
    ok("struct H {\n    magic: i64,\n}\nfn f buf: *i64 -> i64 {\n    unsafe {\n        let h = buf as *H\n        return (*h).magic\n    }\n}\n");
}

#[test]
fn struct_pointer_can_be_viewed_as_scalar_pointer() {
    ok("struct H {\n    magic: i64,\n}\nlet mut h = H(1)\nunsafe {\n    let q = &h as *i64\n    print q[0]\n}\n");
}

// ------------------------------------------------- 风险清查：明确的"还不支持"

#[test]
fn nested_struct_field_is_rejected_clearly() {
    // 之前会编译到后面报"找不到函数 Inner"——误导。现在明确说不支持。
    assert_eq!(
        codes("struct Inner {\n    v: i64,\n}\nstruct Outer {\n    inner: Inner,\n}\n"),
        vec!["E0300"]
    );
}

#[test]
fn pointer_to_struct_field_is_fine() {
    // 指针可以，按值嵌套不行
    ok("struct Inner {\n    v: i64,\n}\nstruct Outer {\n    inner: *Inner,\n}\n");
}

// ------------------------------------------------- void 调用语句

#[test]
fn void_function_can_be_called_as_a_statement() {
    ok("fn ping {\n}\nping()\n");
}

#[test]
fn value_returning_call_as_statement_is_rejected() {
    // 有返回值的函数单独成句：报错，逼着用返回值
    assert_eq!(
        codes("fn f -> i64 {\n    return 1\n}\nf()\n"),
        vec!["E0010"]
    );
}

#[test]
fn struct_typed_parameter_is_accepted_by_sema() {
    // 语义层认识这个类型；能不能生成代码是下一步的事
    ok("struct Point {\n    x: i64,\n}\nfn take p: Point {\n}\n");
}

#[test]
fn taking_the_address_of_a_struct_pointer_is_e0407() {
    // `&q` 里的 q 已经是 `*P`，会得到多级指针
    assert_eq!(
        codes("struct P {\n    x: i64,\n}\nlet p = P(1)\nlet q = &p\nlet r = &q\n"),
        vec!["E0407"]
    );
}
