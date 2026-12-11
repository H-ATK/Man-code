//! AST 打印测试：`--emit=ast` 的验收基础（slice-design §7）。

use l_frontend::dump;
use l_frontend::parse;

const SLICE: &str = r#"
use uart::init

#[entry]
fn _start() ! {
    init()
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
    // 语句位置的 `g()` 是 semi（值丢弃），最后一条 `h()` 是块尾 → tail
    // （D38 起分号非法，所以这里不写 `;`——靠"位置"而不是"分号"区分）
    let out = parse("fn f() {\n    g()\n    h()\n}\n");
    assert!(out.diags.is_empty(), "{:#?}", out.diags);
    let text = dump::dump(&out.program);
    assert!(text.contains("semi g()"), "非末尾语句应标为 semi:\n{text}");
    assert!(text.contains("tail h()"), "块尾表达式应标为 tail:\n{text}");
}

#[test]
fn dump_renders_pointer_and_reference_types() {
    let out = parse("fn f(a: *mut u32, b: &PanicInfo) {\n}\n");
    assert!(out.diags.is_empty(), "{:#?}", out.diags);
    let text = dump::dump(&out.program);
    assert!(text.contains("*mut u32"), "{text}");
    assert!(text.contains("&PanicInfo"), "{text}");
}
