//! ISS-20270101-06 回归：`-g` 下全局/静态变量（`static` / `static mut`）必须进 DWARF。
//!
//! 旧行为：`emit.rs` 的调试块只给函数局部/参数发 `DILocalVariable`；`@G`（`MirGlobal`）只有 COFF
//! 符号、没有 `DW_TAG_variable`（实测 `-g` 产物 `--debug-info` 无 `G`），DAP 无法显示 Globals。
//! 现在：`-g` 下全局变量发 `DIGlobalVariableExpression`/`DIGlobalVariable` + 类型 DIE（`debug_type_id`），
//! `@G` 挂 `!dbg`，`DICompileUnit.globals` 列出 expr；不可表示的类型仍不挂（旧行为）；非 `-g` IR 不变。
//!
//! 验收：IR 元数据断言 + `llvm-as` 校验（缺失跳过）+ `llc`+`llvm-dwarfdump` 端到端 DWARF 断言（缺失跳过）。

use l_codegen_llvm::{
    emit_module_opts, emit_module_opts_debug, CodegenOptions, DebugFile, DebugSource,
};
use l_frontend::parse;
use l_hir::{check as type_check, resolve, NoLibraries};
use l_mir::lower;
use l_types::Target;

const DL: &str = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n8:16:32:64-S128";
const TRIPLE: &str = "x86_64-unknown-none";

fn line_of(src: &str, offset: usize) -> u32 {
    let mut end = offset.min(src.len());
    while end > 0 && !src.is_char_boundary(end) {
        end -= 1;
    }
    src[..end].bytes().filter(|b| *b == b'\n').count() as u32 + 1
}

/// 源码 → LLVM IR；`debug=true` 走 `-g`（与驱动 lanc 传入的 `DebugSource` 同构），否则非调试。
fn emit_ir(src: &str, debug: bool) -> String {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);
    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(hir.diags.is_empty(), "解析层: {:#?}", hir.diags);
    let tdiags = type_check(&mut hir.hir, &mut hir.types);
    assert!(tdiags.is_empty(), "类型层: {tdiags:#?}");
    let out = lower(&hir.hir, &mut hir.types);
    assert!(out.diags.is_empty(), "降级层: {:#?}", out.diags);
    let mir = &out.mir;
    if !debug {
        return emit_module_opts(mir, &hir.types, TRIPLE, DL, CodegenOptions::default());
    }
    let dbg_files = vec![DebugFile {
        filename: "global_debug.man".to_string(),
        directory: ".".to_string(),
    }];
    let fn_files: Vec<u32> = mir.fns.iter().map(|f| f.span.file).collect();
    let fn_lines: Vec<u32> = mir.fns.iter().map(|f| line_of(src, f.span.start)).collect();
    let stmt_lines: Vec<Vec<Vec<u32>>> = mir
        .fns
        .iter()
        .map(|f| {
            f.blocks
                .iter()
                .enumerate()
                .map(|(bi, block)| {
                    (0..block.stmts.len())
                        .map(|si| {
                            f.span_at(bi, si)
                                .map(|s| line_of(src, s.start))
                                .unwrap_or(0)
                        })
                        .collect()
                })
                .collect()
        })
        .collect();
    emit_module_opts_debug(
        mir,
        &hir.types,
        TRIPLE,
        DL,
        CodegenOptions::default(),
        Some(DebugSource {
            files: &dbg_files,
            fn_files: &fn_files,
            fn_lines: &fn_lines,
            stmt_lines: &stmt_lines,
        }),
    )
}

fn global_line<'a>(ir: &'a str, name: &str) -> &'a str {
    let prefix = format!("@{name} = ");
    ir.lines()
        .find(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("IR 缺少全局 @{name}"))
}

/// 取行内 `needle`（如 `!dbg !`、`var: !`、`type: !`、`globals: !`）之后紧跟的数字 id。
fn id_after(line: &str, needle: &str) -> u32 {
    let pos = line
        .find(needle)
        .unwrap_or_else(|| panic!("行内缺少 `{needle}`：{line}"));
    let rest = &line[pos + needle.len()..];
    rest.chars()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap_or_else(|_| panic!("`{needle}` 后不是 metadata id：{line}"))
}

fn meta_line<'a>(ir: &'a str, id: u32, needle: &str) -> &'a str {
    let prefix = format!("!{id} = ");
    ir.lines()
        .find(|l| l.starts_with(&prefix) && l.contains(needle))
        .unwrap_or_else(|| panic!("缺少 metadata !{id}（应含 `{needle}`）"))
}

/// 用 `llvm-as` 校验；没有 llvm-as 就跳过（不假装验证过）。
fn assert_llvm_as_accepts(ir: &str, tag: &str) {
    let dir = std::env::temp_dir().join(format!("l-codegen-globaldbg-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join(format!("{tag}.ll"));
    std::fs::write(&path, ir).expect("写临时 IR");
    let out = std::process::Command::new("llvm-as")
        .arg(&path)
        .arg("-o")
        .arg(dir.join(format!("{tag}.bc")))
        .output();
    let Ok(out) = out else {
        eprintln!("跳过：没有 llvm-as");
        return;
    };
    assert!(
        out.status.success(),
        "llvm-as 拒绝了 IR：\n{}\n--- IR ---\n{ir}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// `llc` 生成 COFF 目标文件后 `llvm-dwarfdump --debug-info` 读回 DWARF；工具缺失返回 None（跳过）。
fn llc_dwarfdump_info(ir: &str, tag: &str) -> Option<String> {
    let dir = std::env::temp_dir().join(format!("l-codegen-globaldbg-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let ll = dir.join(format!("{tag}.ll"));
    let obj = dir.join(format!("{tag}.obj"));
    std::fs::write(&ll, ir).expect("写临时 IR");
    let out = std::process::Command::new("llc")
        .arg("-filetype=obj")
        .arg(&ll)
        .arg("-o")
        .arg(&obj)
        .output()
        .ok()?;
    assert!(
        out.status.success(),
        "llc 拒绝了 IR：\n{}\n--- IR ---\n{ir}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = std::process::Command::new("llvm-dwarfdump")
        .arg("--debug-info")
        .arg(&obj)
        .output()
        .ok()?;
    assert!(
        out.status.success(),
        "llvm-dwarfdump 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

const GLOBAL_SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Point { x: i64, y: i64 }
static mut G: i64 = 5i64
static COUNT: u32 = 7u32
static mut P: Point = Point(3i64, 4i64)
fn main() i64 {
    let mut y = 0i64
    unsafe {
        *G = *G + 1i64
        y = *G
    }
    return y
}
";

#[test]
fn global_static_variables_emit_dwarf_dies() {
    let ir = emit_ir(GLOBAL_SRC, true);

    // 1) IR 全局定义：语义不变（G/P 可写 global，COUNT 只读 constant），各挂 !dbg。
    let g = global_line(&ir, "G");
    assert!(g.contains("@G = internal global i64 5"), "G 行：{g}");
    let count = global_line(&ir, "COUNT");
    assert!(
        count.contains("@COUNT = internal constant i32 7"),
        "COUNT 行：{count}"
    );
    let p = global_line(&ir, "P");
    assert!(
        p.contains("@P = internal global %struct.0 { i64 3, i64 4 }"),
        "P 行：{p}"
    );

    // 2) 标量全局：DIGlobalVariableExpression → DIGlobalVariable → DIBasicType（i64/u32），并进 CU globals。
    for (name, ty_name, bits, enc) in [
        ("G", "i64", "64", "DW_ATE_signed"),
        ("COUNT", "u32", "32", "DW_ATE_unsigned"),
    ] {
        let line = global_line(&ir, name);
        let expr = id_after(line, "!dbg !");
        let expr_line = meta_line(&ir, expr, "DIGlobalVariableExpression");
        assert!(
            expr_line.contains("expr: !DIExpression()"),
            "expr 行：{expr_line}"
        );
        let var = id_after(expr_line, "var: !");
        let var_line = meta_line(&ir, var, "DIGlobalVariable");
        assert!(
            var_line.contains(&format!("name: \"{name}\""))
                && var_line.contains(&format!("linkageName: \"{name}\""))
                && var_line.contains("scope: !0")
                && var_line.contains("file: !1")
                && var_line.contains("isLocal: false")
                && var_line.contains("isDefinition: true"),
            "{name} 的 DIGlobalVariable 字段不对：{var_line}"
        );
        let ty = id_after(var_line, "type: !");
        let ty_line = meta_line(&ir, ty, "DIBasicType");
        assert!(
            ty_line.contains(&format!("name: \"{ty_name}\""))
                && ty_line.contains(&format!("size: {bits}"))
                && ty_line.contains(&format!("encoding: {enc}")),
            "{name} 的类型 DIE 不对：{ty_line}"
        );
        let cu = ir
            .lines()
            .find(|l| l.starts_with("!0 = distinct !DICompileUnit"))
            .unwrap_or_else(|| panic!("缺少 DICompileUnit"));
        let gl = id_after(cu, "globals: !");
        let gl_line = meta_line(&ir, gl, "!");
        assert!(
            gl_line.contains(&format!("!{expr}")),
            "CU globals 列表应含 !{expr}：{gl_line}"
        );
    }

    // 3) 聚合全局：Point 结构体类型 + 字段 DIE。
    let p_line = global_line(&ir, "P");
    let p_expr = id_after(p_line, "!dbg !");
    let p_var = id_after(
        meta_line(&ir, p_expr, "DIGlobalVariableExpression"),
        "var: !",
    );
    let p_var_line = meta_line(&ir, p_var, "DIGlobalVariable");
    assert!(p_var_line.contains("name: \"P\""), "P var 行：{p_var_line}");
    let p_ty = id_after(p_var_line, "type: !");
    let p_ty_line = meta_line(&ir, p_ty, "DICompositeType");
    assert!(
        p_ty_line.contains("tag: DW_TAG_structure_type")
            && p_ty_line.contains("name: \"Point\"")
            && p_ty_line.contains("size: 128"),
        "P 的类型应为 Point（16 字节）：{p_ty_line}"
    );
    // CU globals 同时列三个 expr（G/COUNT/P），顺序同 mir.globals。
    let cu = ir
        .lines()
        .find(|l| l.starts_with("!0 = distinct !DICompileUnit"))
        .unwrap_or_else(|| panic!("缺少 DICompileUnit"));
    let gl_line = meta_line(&ir, id_after(cu, "globals: !"), "!");
    assert!(
        gl_line.contains(&format!("!{p_expr}")),
        "CU globals 应含 P 的 expr !{p_expr}：{gl_line}"
    );
    assert!(
        gl_line.matches('!').count() >= 4,
        "CU globals 应同时含 G/COUNT/P 三个 expr：{gl_line}"
    );

    // 4) 函数局部/参数仍正常发 DILocalVariable（不回归）。
    assert!(
        ir.contains("!DILocalVariable(name: \"y\""),
        "局部 y 仍应发 DILocalVariable"
    );

    // 5) IR 合法；`llc`+dwarfdump 端到端确认 DWARF 里确有 DW_TAG_variable + DW_OP_addr。
    assert_llvm_as_accepts(&ir, "globals-debug");
    if let Some(info) = llc_dwarfdump_info(&ir, "globals-debug") {
        assert!(
            info.contains("DW_TAG_structure_type"),
            "DWARF 应含 Point 结构体：\n{info}"
        );
        for name in ["G", "COUNT", "P", "Point"] {
            assert!(
                info.lines()
                    .any(|l| l.contains("DW_AT_name") && l.contains(&format!("\"{name}\""))),
                "DWARF 应有 DW_AT_name ({name})：\n{info}"
            );
        }
        assert_eq!(
            info.lines()
                .filter(|l| l.contains("DW_AT_location") && l.contains("DW_OP_addr"))
                .count(),
            3,
            "G/COUNT/P 三个全局应有 DW_OP_addr 位置：\n{info}"
        );
        assert!(
            info.lines()
                .any(|l| l.contains("DW_TAG_variable") && l.contains("G")),
            "DWARF 应有 DW_TAG_variable\n{info}"
        );
    } else {
        eprintln!("跳过 DWARF 端到端断言：缺少 llc 或 llvm-dwarfdump");
    }
}

#[test]
fn non_debug_ir_has_no_global_debug_metadata() {
    let ir = emit_ir(GLOBAL_SRC, false);
    let g = global_line(&ir, "G");
    assert_eq!(
        g, "@G = internal global i64 5",
        "非 -g 的 @G 行不应有 !dbg：{g}"
    );
    let count = global_line(&ir, "COUNT");
    assert_eq!(
        count, "@COUNT = internal constant i32 7",
        "非 -g 的 @COUNT 行不应有 !dbg：{count}"
    );
    assert!(
        !ir.contains("DIGlobalVariable") && !ir.contains("globals: !"),
        "非 -g IR 不应出现全局调试元数据"
    );
    assert_llvm_as_accepts(&ir, "globals-nodebug");
}

#[test]
fn debug_ir_without_globals_keeps_cu_shape() {
    let src = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let x = 1i64
    return x
}
";
    let ir = emit_ir(src, true);
    let cu = ir
        .lines()
        .find(|l| l.starts_with("!0 = distinct !DICompileUnit"))
        .unwrap_or_else(|| panic!("缺少 DICompileUnit"));
    assert!(
        !cu.contains("globals:") && !ir.contains("DIGlobalVariable"),
        "无全局变量时 CU 不应带 globals 字段/全局 DIE：{cu}"
    );
    assert!(
        ir.contains("!DILocalVariable(name: \"x\""),
        "局部变量仍应正常发 DIE"
    );
    assert_llvm_as_accepts(&ir, "no-globals-debug");
}
