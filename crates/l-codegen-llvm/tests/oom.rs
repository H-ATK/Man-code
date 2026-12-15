//! G8-0（GAP-17）：分配失败必须是**有定义失败**，不能静默空串/空指针/丢 push。
//!
//! 这层测试只锁 IR 形状（24 章 §8.3 验证第 ① 层）；OOM 注入的运行级测试
//! 需要 allocator 抽象（G8-0 后续，见 `docs/l9.5/gl-08-platform-contract-plan.md`）。

use l_codegen_llvm::emit_module;
use l_frontend::parse;
use l_hir::{check as type_check, resolve, NoLibraries};
use l_mir::lower;
use l_types::Target;

const DL: &str = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n8:16:32:64-S128";
const TRIPLE: &str = "x86_64-unknown-none";

fn ir_of(src: &str) -> String {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层：{:#?}", parsed.diags);

    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(hir.diags.is_empty(), "解析层：{:#?}", hir.diags);

    let tdiags = type_check(&mut hir.hir, &mut hir.types);
    assert!(tdiags.is_empty(), "类型层：{tdiags:#?}");

    let out = lower(&hir.hir, &mut hir.types);
    assert!(out.diags.is_empty(), "降级层：{:#?}", out.diags);

    emit_module(&out.mir, &hir.types, TRIPLE, DL)
}

/// 取两个符号之间的 IR 文本（用来断言某个 helper 的具体失败路径）。
fn section<'a>(ir: &'a str, start: &str) -> &'a str {
    let i = ir
        .find(start)
        .unwrap_or_else(|| panic!("缺少 {start}：\n{ir}"));
    let rest = &ir[i + start.len()..];
    let end = rest.find("\ndefine").unwrap_or(rest.len());
    &rest[..end]
}

fn assert_llvm_as_accepts(ir: &str, tag: &str) {
    let dir = std::env::temp_dir().join("l-codegen-oom");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join(format!("{tag}.ll"));
    std::fs::write(&path, ir).expect("写临时文件");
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
        "llvm-as 拒绝了 IR:\n{}\n--- IR ---\n{ir}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_from_oom_panics_instead_of_silent_empty() {
    let ir = ir_of(
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let t = string_from(\"hello\")\n    unsafe { string_free(t) }\n    return 0i64\n}\n",
    );
    let helper = section(&ir, "define { i8*, i64, i64 } @__man_string_from");
    assert!(
        helper.contains("call void @l.panic() noreturn"),
        "String::from 的 malloc 失败必须 panic（不能返回空串）：\n{helper}"
    );
    assert!(
        !helper.contains("zeroinitializer"),
        "失败路径不再返回零初始化（静默空串）：\n{helper}"
    );
    assert_llvm_as_accepts(&ir, "string_from_oom");
}

#[test]
fn string_push_oom_panics_before_memcpy() {
    let ir = ir_of(
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut s: String = string_new()\n    string_push_str(s, \"hello\")\n    unsafe { string_free(s) }\n    return 0i64\n}\n",
    );
    let helper = section(&ir, "define void @__man_string_push_str");
    assert!(
        helper.contains("icmp eq ptr %buf, null"),
        "push_str 增长前必须检查 malloc null：\n{helper}"
    );
    assert!(
        helper.contains("oom:") && helper.contains("call void @l.panic() noreturn"),
        "push_str OOM 必须走 panic（不能 memcpy 到 null）：\n{helper}"
    );
    assert_llvm_as_accepts(&ir, "string_push_oom");
}

#[test]
fn vec_push_oom_panics_instead_of_silent_drop() {
    let ir = ir_of(
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    unsafe { vec_free(v) }\n    return 0i64\n}\n",
    );
    let helper = section(&ir, "define void @__man_vec_push_");
    assert!(
        helper.contains("bail:") && helper.contains("call void @l.panic() noreturn"),
        "Vec::push 的 malloc 失败必须 panic（不能静默丢 push）：\n{helper}"
    );
    assert_llvm_as_accepts(&ir, "vec_push_oom");
}

#[test]
fn alloc_builtin_uses_checked_helper() {
    let ir = ir_of(
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let p = alloc(64usize, 8usize)\n    free(p)\n    return 0i64\n}\n",
    );
    assert!(
        ir.contains("define ptr @__man_alloc_checked"),
        "alloc 内建要发 checked helper：\n{ir}"
    );
    assert!(
        ir.contains("call ptr @__man_alloc_checked(i64 "),
        "alloc 调用点要经过 checked helper：\n{ir}"
    );
    let helper = section(&ir, "define ptr @__man_alloc_checked");
    assert!(
        helper.contains("call void @l.panic() noreturn"),
        "alloc OOM 必须 panic：\n{helper}"
    );
    assert_llvm_as_accepts(&ir, "alloc_checked");
}
