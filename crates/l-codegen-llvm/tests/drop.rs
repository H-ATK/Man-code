//! GL-04a：Drop glue 的代码生成测试。
//!
//! 前端还没有暴露 `drop(v)`（语义层下一小步做），这里直接手搭 MIR，
//! 锁住“MIR `Statement::Drop` → IR 里的析构 helper + `free` 调用”这一层。

use l_codegen_llvm::emit_module;
use l_frontend::Span;
use l_hir::LocalId;
use l_mir::*;
use l_types::{Target, TypeTable};

const DL: &str = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n8:16:32:64-S128";
const TRIPLE: &str = "x86_64-unknown-none";

/// 造一个 `fn main() { let s: String; drop(s); }` 形状的 MIR。
fn drop_mir(types: &mut TypeTable, ty: l_types::TyId) -> (Mir, l_types::TyId) {
    let unit_ty = types.unit();
    let mut mir = Mir::default();
    mir.fns.push(MirFn {
        is_panic_handler: false,
        is_entry: false,
        is_naked: false,
        no_mangle: false,
        no_alloc: false,
        blocking: false,
        unsafe_reason: false,
        inline: false,
        cold: false,
        section: None,
        is_extern_c: false,
        is_decl: false,
        is_interrupt: None,
        name: "main".to_string(),
        params: Vec::new(),
        ret: unit_ty,
        locals: vec![Local {
            ty,
            name: "v".to_string(),
            mutable: false,
        }],
        blocks: vec![BasicBlock {
            stmts: vec![
                Statement::StorageLive(LocalId(0)),
                Statement::Drop {
                    place: Place::local(LocalId(0)),
                },
                Statement::StorageDead(LocalId(0)),
            ],
            terminator: Terminator::Return { value: None },
        }],
        span: Span::empty(0),
        stmt_spans: Vec::new(),
    });
    (mir, unit_ty)
}

fn assert_llvm_as_accepts(ir: &str, tag: &str) {
    let dir = std::env::temp_dir().join("l-codegen-drop");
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
fn string_drop_calls_free_helper() {
    let mut types = TypeTable::new(Target::X86_64);
    let string_ty = types.string_ty();
    let (mir, _) = drop_mir(&mut types, string_ty);
    let ir = emit_module(&mir, &types, TRIPLE, DL);

    let helper = format!("define void @__man_drop_{}(ptr %p)", string_ty.0);
    assert!(ir.contains(&helper), "缺少 String 的析构 helper：\n{ir}");
    assert!(
        ir.contains(&format!("call void @__man_drop_{}(ptr ", string_ty.0)),
        "Drop 语句没有调用析构 helper：\n{ir}"
    );
    assert!(
        ir.contains("call void @free(ptr"),
        "String 析构要释放堆：\n{ir}"
    );
    assert_llvm_as_accepts(&ir, "drop_string");
}

#[test]
fn vec_of_strings_drops_elements_then_buffer() {
    let mut types = TypeTable::new(Target::X86_64);
    let string_ty = types.string_ty();
    let vec_ty = types.vec_ty(string_ty);
    let (mir, _) = drop_mir(&mut types, vec_ty);
    let ir = emit_module(&mir, &types, TRIPLE, DL);

    // 元素 helper 与 Vec helper 都要有；Vec helper 必须逐个析构元素再 free buffer
    assert!(
        ir.contains(&format!("define void @__man_drop_{}(ptr %p)", string_ty.0)),
        "缺少 String 元素析构 helper：\n{ir}"
    );
    assert!(
        ir.contains(&format!("define void @__man_drop_{}(ptr %p)", vec_ty.0)),
        "缺少 Vec<String> 析构 helper：\n{ir}"
    );
    assert!(
        ir.contains(&format!("call void @__man_drop_{}(ptr %ep)", string_ty.0)),
        "Vec<String> 析构没有逐元素调用 String glue：\n{ir}"
    );
    assert!(
        ir.contains("call void @free(ptr %pp)"),
        "Vec 析构最后要释放 buffer：\n{ir}"
    );
    assert_llvm_as_accepts(&ir, "drop_vec_string");
}

/// 回归（第 130 轮抓到）：`Vec<i64>` 的元素不需要析构时，drop helper 不能发
/// `br label %done`（没有 `done:` 定义 → 非法 IR）。直接 free buffer 即可。
#[test]
fn vec_of_scalars_drop_frees_buffer_without_element_loop() {
    let mut types = TypeTable::new(Target::X86_64);
    let i64_ty = types.i64();
    let vec_ty = types.vec_ty(i64_ty);
    let (mir, _) = drop_mir(&mut types, vec_ty);
    let ir = emit_module(&mir, &types, TRIPLE, DL);

    assert!(
        ir.contains(&format!("define void @__man_drop_{}(ptr %p)", vec_ty.0)),
        "缺少 Vec<i64> 析构 helper：\n{ir}"
    );
    assert!(
        ir.contains("call void @free(ptr %pp)"),
        "Vec 析构要释放 buffer：\n{ir}"
    );
    // 标量元素不需要逐元素循环，也不能引用未定义的 %done
    assert!(
        !ir.contains("label %done"),
        "不应引用不存在的 done 标签：\n{ir}"
    );
    assert_llvm_as_accepts(&ir, "drop_vec_scalar");
}
