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
    let dir = std::env::temp_dir().join(format!("lanc-fmt-{}", std::process::id()));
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

/// 折行会改变换行位置：语义保护比较**忽略 Newline token** 的 token 序列
/// （newline 在 `()`/`[]` 内是空白；真正的语义保护另有格式化后 `--check` 验证）。
fn token_stream_no_newlines(src: &str) -> Vec<String> {
    token_stream(src)
        .into_iter()
        .filter(|t| t != "Newline")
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

/// 第 364 轮：**CRLF 输入**（Windows 编辑器常见）——`fmt --check` 应报「需要格式化」（CRLF 不算已格式化）；
/// `fmt` 后换行统一为 LF（无 `\r`），语义/token 序列不变、非 ASCII 注释（中文）不损坏；再 `--check` 干净、
/// 二次 `fmt` 幂等。此前 fmt.rs 只测 LF 输入（含 BOM/续行/词法错），CRLF 未覆盖。
#[test]
fn fmt_normalizes_crlf_and_check_reports_it() {
    // 带中文注释 + 乱缩进 + CRLF。
    let crlf = "// 中文注释：CRLF 输入\r\nfn main() i64 {\r\n      let x: i64 = 1i64\r\n   return x\r\n}\r\n";
    let p = write("crlf.man", crlf);
    // ① --check 应报需要格式化（exit 1）。
    let chk = Command::new(lanc())
        .args(["fmt", "--check"])
        .arg(&p)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&chk.stderr);
    assert_eq!(
        chk.status.code(),
        Some(1),
        "CRLF 文件 --check 应 exit 1：{err}"
    );
    assert!(err.contains("需要格式化"), "应提示需要格式化：{err}");
    // ② fmt：exit 0；无 \r；中文注释保留；token 序列不变。
    let out = Command::new(lanc()).arg("fmt").arg(&p).output().unwrap();
    assert!(
        out.status.success(),
        "fmt 应成功：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let bytes = std::fs::read(&p).unwrap();
    assert!(
        !bytes.contains(&b'\r'),
        "fmt 后不应残留 CR（应统一为 LF）：{:?}",
        String::from_utf8_lossy(&bytes)
    );
    let got = String::from_utf8(bytes.clone()).expect("fmt 后应是合法 UTF-8");
    assert!(
        got.contains("// 中文注释：CRLF 输入"),
        "非 ASCII 注释应保留：{got}"
    );
    assert_eq!(
        token_stream(crlf),
        token_stream(&got),
        "CRLF→LF 格式化不得改 token 序列"
    );
    // ③ 再 --check 应干净（exit 0）；二次 fmt 幂等（字节不变）。
    let chk2 = Command::new(lanc())
        .args(["fmt", "--check"])
        .arg(&p)
        .output()
        .unwrap();
    assert_eq!(
        chk2.status.code(),
        Some(0),
        "fmt 后 --check 应 exit 0：{}",
        String::from_utf8_lossy(&chk2.stderr)
    );
    let out2 = Command::new(lanc()).arg("fmt").arg(&p).output().unwrap();
    assert!(out2.status.success(), "二次 fmt 应成功");
    assert_eq!(
        std::fs::read(&p).unwrap(),
        bytes,
        "二次 fmt 应幂等（字节不变）"
    );
}

/// GL-04f L6e-2：canonical 折行——只在 `()`/`[]` 内的 `,` 后断行；续行缩进 2 级（8 空格）；
/// token 序列不变、幂等、`--check` 干净、语义检查仍过。
#[test]
fn fmt_wraps_long_line_at_commas_and_is_idempotent() {
    let a = "a".repeat(40);
    let b = "b".repeat(40);
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn add(x: i64, y: i64) i64 {\n    return x + y\n}\n\n";
    let src = format!(
        "{hdr}fn main() i64 {{\n    let {a}: i64 = 1i64\n    let {b}: i64 = 2i64\n    let total: i64 = add({a}, {b})\n    return total\n}}\n"
    );
    let p = write("wrap.man", &src);
    let out = Command::new(lanc()).arg("fmt").arg(&p).output().unwrap();
    assert!(
        out.status.success(),
        "fmt 应成功：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let got = std::fs::read_to_string(&p).unwrap();
    let want_line1 = format!("    let total: i64 = add({a},\n");
    let want_line2 = format!("        {b})\n");
    assert!(
        got.contains(&want_line1),
        "长调用行应在 `()` 内逗号后折行：{got}"
    );
    assert!(
        got.contains(&want_line2),
        "续行应缩进 2 级（8 空格）并保留其余内容：{got}"
    );
    assert!(
        !got.contains(&format!("add({a}, {b})")),
        "原长行应已折开：{got}"
    );
    // 语义不变（忽略换行 token 的 token 序列不变；`--check` 另证）
    assert_eq!(
        token_stream_no_newlines(&src),
        token_stream_no_newlines(&got),
        "折行不得改 token 序列"
    );
    // 幂等 + --check 干净 + 语义检查仍过
    let out2 = Command::new(lanc()).arg("fmt").arg(&p).output().unwrap();
    assert!(out2.status.success());
    assert_eq!(
        got,
        std::fs::read_to_string(&p).unwrap(),
        "折行后第二次 fmt 应幂等"
    );
    let chk = Command::new(lanc())
        .args(["fmt", "--check"])
        .arg(&p)
        .output()
        .unwrap();
    assert_eq!(
        chk.status.code(),
        Some(0),
        "折行后 --check 应干净：{}",
        String::from_utf8_lossy(&chk.stderr)
    );
    let sem = Command::new(lanc())
        .arg("--check")
        .arg(&p)
        .output()
        .unwrap();
    assert!(
        sem.status.success(),
        "折行后应仍能过语义检查：{}",
        String::from_utf8_lossy(&sem.stderr)
    );
}

/// 没有安全断点（`()`/`[]` 内没有逗号）的长行不硬切：保持原样、token 序列不变。
#[test]
fn fmt_leaves_long_line_without_safe_breakpoint_unchanged() {
    let a = "a".repeat(40);
    let b = "b".repeat(40);
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\n";
    let src = format!(
        "{hdr}fn main() i64 {{\n    let {a}: i64 = 1i64\n    let {b}: i64 = 2i64\n    let total: i64 = {a} + {b}\n    return total\n}}\n"
    );
    let p = write("nowrap.man", &src);
    let out = Command::new(lanc()).arg("fmt").arg(&p).output().unwrap();
    assert!(out.status.success());
    let got = std::fs::read_to_string(&p).unwrap();
    assert_eq!(got, src, "无安全断点的长行应原样保留（不硬切）");
    assert_eq!(token_stream(&src), token_stream(&got));
}
