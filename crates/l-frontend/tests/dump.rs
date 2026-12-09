//! AST 打印测试：`--emit=ast` 的验收基础（slice-design §7）。

use l_frontend::dump;
use l_frontend::parse;

const SLICE: &str = r#"
use uart::init

#[entry]
fn _start() ! {
    init();
    loop {}
}
"#;

#[test]
fn dump_shows_attributes_and_never_type() {
    let out = parse(SLICE);
    assert!(out.diags.is_empty(), "{:#?}", out.diags);

    let text = dump::dump(&out.program);
    assert!(text.contains("#[entry]"), "应显示属性:\n{text}");
    assert!(text.contains("fn _start()"), "应显示函数名:\n{text}");
    assert!(text.contains(" !"), "应显示 never 返回类型:\n{text}");
    assert!(text.contains("use uart::init"), "应显示 use:\n{text}");
}

#[test]
fn dump_distinguishes_semi_from_tail() {
    // `init();` 是 semi（值丢弃），`{ f() }` 的尾表达式是 tail
    let out = parse("fn f() {\n    g();\n}\nfn h() {\n    g()\n}\n");
    assert!(out.diags.is_empty(), "{:#?}", out.diags);
    let text = dump::dump(&out.program);
    assert!(text.contains("semi g()"), "分号语句应标为 semi:\n{text}");
    assert!(text.contains("tail g()"), "块尾表达式应标为 tail:\n{text}");
}

#[test]
fn dump_renders_pointer_and_reference_types() {
    let out = parse("fn f(a: *mut u32, b: &PanicInfo) {\n}\n");
    assert!(out.diags.is_empty(), "{:#?}", out.diags);
    let text = dump::dump(&out.program);
    assert!(text.contains("*mut u32"), "{text}");
    assert!(text.contains("&PanicInfo"), "{text}");
}
