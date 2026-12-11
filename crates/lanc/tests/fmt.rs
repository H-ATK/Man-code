//! `lanc fmt` 的测试（L6e）。
//!
//! 三条硬性质：
//! - **语义不变**：格式化前后 **token 序列完全一样**（只动空白，别的都不许动）；
//! - **幂等**：`format(format(x)) == format(x)`；
//! - **不猜**：词法有错就拒绝，不半懂不懂地改坏文件。

use std::process::Command;

fn lanc() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_BIN_EXE_lanc"))
}

fn tmp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join("lanc-fmt");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

fn write(name: &str, text: &str) -> std::path::PathBuf {
    let p = tmp(name);
    std::fs::write(&p, text).unwrap();
    p
}

/// 真正的语义保护：token 序列不变。
fn token_stream(src: &str) -> Vec<String> {
    let lexed = l_frontend::lex(src);
    assert!(
        lexed.diags.is_empty(),
        "测试输入不该有词法错误：{:?}",
        lexed.diags
    );
    lexed
        .tokens
        .iter()
        .map(|t| format!("{:?}", t.kind))
        .collect()
}

#[test]
fn fmt_indents_by_nesting_and_strips_trailing_space() {
    let messy = "#[panic_handler]\nfn on_panic() ! {\n      loop { }\n}\n\nfn f() i64 {\n\tlet a = 1   \n if a > 0 {\n    return a\n }\n return a\n}\n";
    let p = write("messy.man", messy);
    let out = Command::new(lanc()).arg("fmt").arg(&p).output().unwrap();
    assert!(out.status.success(), "fmt 应该成功");
    let got = std::fs::read_to_string(&p).unwrap();
    let want = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn f() i64 {\n    let a = 1\n    if a > 0 {\n        return a\n    }\n    return a\n}\n";
    assert_eq!(got, want);
}

#[test]
fn fmt_is_idempotent_and_keeps_the_token_stream() {
    for name in ["ring3.man", "uart_driver.man"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name);
        let src = std::fs::read_to_string(&path).unwrap();
        let p = write(&format!("idem-{name}"), &src);

        // 第一次：格式化
        let out = Command::new(lanc()).arg("fmt").arg(&p).output().unwrap();
        assert!(out.status.success(), "{name}: 第一次 fmt 失败");
        let once = std::fs::read_to_string(&p).unwrap();

        // 语义不变：token 序列一样
        assert_eq!(
            token_stream(&src),
            token_stream(&once),
            "{name}: 格式化改了 token 序列（那就是改语义）"
        );

        // 第二次：必须什么都不改（幂等）
        let out = Command::new(lanc()).arg("fmt").arg(&p).output().unwrap();
        assert!(out.status.success(), "{name}: 第二次 fmt 失败");
        let twice = std::fs::read_to_string(&p).unwrap();
        assert_eq!(once, twice, "{name}: fmt 不幂等");

        // 幂等之后再 `--check` 必须干净
        let out = Command::new(lanc())
            .arg("fmt")
            .arg("--check")
            .arg(&p)
            .output()
            .unwrap();
        assert!(out.status.success(), "{name}: 格式化后 --check 应该通过");

        // 更强的一条：格式化后的文件仍能过**语义**检查（不只是词法）
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&p)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{name}: 格式化后过不了 --check：{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn fmt_check_reports_unformatted_files() {
    let p = write("needs.man", "fn f() {\nlet a = 1\n}\n");
    let out = Command::new(lanc())
        .arg("fmt")
        .arg("--check")
        .arg(&p)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "没格式化时 --check 要退 1");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("需要格式化"), "应该提示需要格式化：{err}");
    // 而且**不许**动文件
    assert_eq!(
        std::fs::read_to_string(&p).unwrap(),
        "fn f() {\nlet a = 1\n}\n"
    );
}

#[test]
fn fmt_refuses_files_with_lex_errors() {
    let bad = "fn f() {\n    let x = a $ b\n}\n";
    let p = write("bad.man", bad);
    let out = Command::new(lanc()).arg("fmt").arg(&p).output().unwrap();
    assert_eq!(out.status.code(), Some(1), "词法有错要退 1");
    // 文件必须原样不动（半懂不懂地改坏文件最糟糕）
    assert_eq!(std::fs::read_to_string(&p).unwrap(), bad);
}

#[test]
fn fmt_keeps_the_bom() {
    let src = "\u{feff}fn f() {\nlet a = 1\n}\n";
    let p = write("bom.man", src);
    let out = Command::new(lanc()).arg("fmt").arg(&p).output().unwrap();
    assert!(out.status.success());
    let got = std::fs::read_to_string(&p).unwrap();
    assert!(
        got.starts_with('\u{feff}'),
        "BOM 要留着（Windows 编辑器默认写 BOM）"
    );
    assert!(got.contains("\n    let a = 1\n"), "缩进仍要生效：{got:?}");
}

#[test]
fn fmt_indents_continuation_lines_inside_parens() {
    let src = "fn f() {\n    g(\n1,\n2,\n)\n}\n";
    let p = write("paren.man", src);
    let out = Command::new(lanc()).arg("fmt").arg(&p).output().unwrap();
    assert!(out.status.success());
    let got = std::fs::read_to_string(&p).unwrap();
    assert_eq!(got, "fn f() {\n    g(\n        1,\n        2,\n    )\n}\n");
}
