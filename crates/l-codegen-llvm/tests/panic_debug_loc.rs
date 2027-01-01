//! ISS-20270101-03 回归：`-g` 下 panic/trap 冷块的 debug location 必须指向触发检查的
//! 表达式行（而非函数声明行）。
//!
//! lowering 把溢出/越界/除零等检查分支到**函数级共享 trap 块**（`[Panic] + unreachable`），
//! 唯一 `call @l.panic` 的 span 落回函数声明行；emit `-g` 时为每个指向纯 panic 块的前驱
//! 分支发一个局部冷桩（沿用该分支块末条语句的行号），DWARF 行表据此把 call 归到检查所在行。
//! DAP 的 panic 调用者帧行号与声明行前局部可见性都依赖这个行号。

use l_codegen_llvm::{emit_module_opts_debug, CodegenOptions, DebugFile, DebugSource};
use l_frontend::parse;
use l_hir::{check as type_check, resolve, NoLibraries};
use l_mir::lower;
use l_types::Target;

use std::collections::BTreeMap;

const DL: &str = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n8:16:32:64-S128";
const TRIPLE: &str = "x86_64-unknown-none";

fn line_of(src: &str, offset: usize) -> u32 {
    let mut end = offset.min(src.len());
    while end > 0 && !src.is_char_boundary(end) {
        end -= 1;
    }
    src[..end].bytes().filter(|b| *b == b'\n').count() as u32 + 1
}

/// 源码 → 带 `-g` 调试元数据的 LLVM IR（与驱动 lanc 传入的 `stmt_lines` 同构）。
fn emit_debug_ir(src: &str) -> String {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);
    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(hir.diags.is_empty(), "解析层: {:#?}", hir.diags);
    let tdiags = type_check(&mut hir.hir, &mut hir.types);
    assert!(tdiags.is_empty(), "类型层: {tdiags:#?}");
    let out = lower(&hir.hir, &mut hir.types);
    assert!(out.diags.is_empty(), "降级层: {:#?}", out.diags);
    let mir = &out.mir;
    let dbg_files = vec![DebugFile {
        filename: "panic_line.man".to_string(),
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
    let global_files: Vec<u32> = mir.globals.iter().map(|g| g.span.file).collect();
    let global_lines: Vec<u32> = mir
        .globals
        .iter()
        .map(|g| line_of(src, g.span.start))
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
            global_files: &global_files,
            global_lines: &global_lines,
        }),
    )
}

/// 取 `@sym` 函数定义的文本（从 `define` 到函数收尾 `}`）。
fn fn_segment<'a>(ir: &'a str, sym: &str) -> &'a str {
    let needle = format!(" @{sym}(");
    let pos = ir
        .find(&needle)
        .unwrap_or_else(|| panic!("IR 里缺少函数 @{sym}"));
    let def_start = ir[..pos]
        .rfind("define ")
        .unwrap_or_else(|| panic!("@{sym} 前找不到 define"));
    let end = ir[def_start..]
        .find("\n}\n")
        .map(|i| def_start + i + 3)
        .unwrap_or(ir.len());
    &ir[def_start..end]
}

/// 解析 `!N = !DILocation(line: L, scope: !SP)` → `N → L`。
fn dilocation_lines(ir: &str) -> BTreeMap<u32, u32> {
    let mut map = BTreeMap::new();
    for line in ir.lines() {
        let Some(rest) = line.strip_prefix('!') else {
            continue;
        };
        let Some(eq) = rest.find(" = !DILocation(line: ") else {
            continue;
        };
        let id: u32 = rest[..eq]
            .parse()
            .unwrap_or_else(|_| panic!("无法解析 metadata id：{line}"));
        let tail = &rest[eq + " = !DILocation(line: ".len()..];
        let digits: String = tail.chars().take_while(|c| c.is_ascii_digit()).collect();
        let l: u32 = digits
            .parse()
            .unwrap_or_else(|_| panic!("无法解析 DILocation 行号：{line}"));
        map.insert(id, l);
    }
    map
}

/// 函数段内所有 `call void @l.panic()` 的 debug location 行号（按出现顺序）。
fn panic_call_lines(seg: &str, locs: &BTreeMap<u32, u32>) -> Vec<u32> {
    let mut lines = Vec::new();
    for line in seg.lines() {
        let Some(pos) = line.find("call void @l.panic()") else {
            continue;
        };
        let rest = &line[pos..];
        let Some(dbg) = rest.find("!dbg !") else {
            panic!("panic 调用缺少 !dbg：{line}");
        };
        let id: u32 = rest[dbg + "!dbg !".len()..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .unwrap_or_else(|_| panic!("无法解析 panic 调用的 !dbg：{line}"));
        let l = locs
            .get(&id)
            .unwrap_or_else(|| panic!("!dbg !{id} 没有对应 DILocation：{line}"));
        lines.push(*l);
    }
    lines
}

#[test]
fn panic_cold_stub_carries_check_expression_line() {
    let src_text = "\
extern \"C\" fn exit(code: i32)

#[panic_handler]
fn on_panic() ! {
    exit(9)
    loop { }
}
fn boom(x: i64) i64 {
    let m = 9223372036854775807i64
    return m + x
}
fn mid(x: i64) i64 {
    let y = x * 2i64 + 1i64
    let r = boom(y)
    return r
}
fn pick(i: i64) i64 {
    let a = [10i64, 20i64]
    return a[i]
}
fn main() i64 {
    let v = 2i64
    let out = mid(v)
    return out & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let boom_decl = find("fn boom(x: i64) i64 {");
    let boom_expr = find("return m + x");
    let mid_decl = find("fn mid(x: i64) i64 {");
    let mid_expr = find("let y = x * 2i64 + 1i64");
    let pick_decl = find("fn pick(i: i64) i64 {");
    let pick_expr = find("return a[i]");

    let ir = emit_debug_ir(src_text);
    let locs = dilocation_lines(&ir);

    // boom：单个溢出检查 → 冷桩 call 必须归到 `return m + x` 行，且段内不再有声明行的 call。
    let boom = fn_segment(&ir, "l.boom");
    let boom_calls = panic_call_lines(boom, &locs);
    assert_eq!(
        boom_calls,
        vec![boom_expr],
        "l.boom 的 call @l.panic 应全部归到表达式行 {boom_expr}（声明行 {boom_decl}），实际 {boom_calls:?}\n{boom}"
    );
    assert!(
        !boom_calls.contains(&boom_decl),
        "l.boom 的冷块不应再归到声明行 {boom_decl}"
    );

    // mid：同一行两个溢出检查（乘/加）→ 两个前驱各自冷桩，均归到该表达式行。
    let mid = fn_segment(&ir, "l.mid");
    let mid_calls = panic_call_lines(mid, &locs);
    assert!(
        !mid_calls.is_empty() && mid_calls.iter().all(|l| *l == mid_expr),
        "l.mid 的 call @l.panic 应归到表达式行 {mid_expr}（声明行 {mid_decl}），实际 {mid_calls:?}\n{mid}"
    );
    assert_eq!(
        mid_calls.len(),
        mid.matches("call void @l.panic()").count(),
        "l.mid 每个 panic 调用都必须有 debug location"
    );

    // pick：数组越界检查同样归到 `return a[i]` 行，而非声明行。
    let pick = fn_segment(&ir, "l.pick");
    let pick_calls = panic_call_lines(pick, &locs);
    assert_eq!(
        pick_calls,
        vec![pick_expr],
        "l.pick 的 call @l.panic 应归到越界表达式行 {pick_expr}（声明行 {pick_decl}），实际 {pick_calls:?}\n{pick}"
    );
}
