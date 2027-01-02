//! 端到端：源码 → MIR → LLVM IR → `llvm-as` 校验。

use l_codegen_llvm::{emit_module, emit_module_opts, CodegenOptions};
use l_frontend::parse;
use l_hir::{check as type_check, resolve, NoLibraries};
use l_mir::lower;
use l_types::Target;

const DL: &str = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n8:16:32:64-S128";
const TRIPLE: &str = "x86_64-unknown-none";

/// 源码 → LLVM IR 文本。
fn ir_of(src: &str) -> String {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);

    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(hir.diags.is_empty(), "解析层: {:#?}", hir.diags);

    let tdiags = type_check(&mut hir.hir, &mut hir.types);
    assert!(tdiags.is_empty(), "类型层: {tdiags:#?}");

    let out = lower(&hir.hir, &mut hir.types);
    assert!(out.diags.is_empty(), "降级层: {:#?}", out.diags);

    emit_module(&out.mir, &hir.types, TRIPLE, DL)
}

/// 同 `ir_of`，但可传代码生成选项（用于验证实验性开关）。
fn ir_of_opts(src: &str, opts: CodegenOptions) -> String {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);
    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(hir.diags.is_empty(), "解析层: {:#?}", hir.diags);
    let tdiags = type_check(&mut hir.hir, &mut hir.types);
    assert!(tdiags.is_empty(), "类型层: {tdiags:#?}");
    let out = lower(&hir.hir, &mut hir.types);
    assert!(out.diags.is_empty(), "降级层: {:#?}", out.diags);
    emit_module_opts(&out.mir, &hir.types, TRIPLE, DL, opts)
}

/// 同 `ir_of`，但按 i386（32 位 x86）目标出 IR：ISR 桩的 32 位路径没有 QEMU 测试，
/// 只能在 IR 层锁地址顺序（第 141 轮）。
fn ir_of_i386(src: &str) -> String {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);
    let target = Target {
        pointer_bits: 32,
        arch: l_types::Arch::X86,
        freestanding: false,
    };
    let mut hir = resolve(&parsed.program, target, &NoLibraries);
    assert!(hir.diags.is_empty(), "解析层: {:#?}", hir.diags);
    let tdiags = type_check(&mut hir.hir, &mut hir.types);
    assert!(tdiags.is_empty(), "类型层: {tdiags:#?}");
    let out = lower(&hir.hir, &mut hir.types);
    assert!(out.diags.is_empty(), "降级层: {:#?}", out.diags);
    emit_module(&out.mir, &hir.types, "i386-unknown-none", DL)
}

/// 用 `llvm-as` 校验；没有 llvm-as 就跳过（不假装验证过）。
fn assert_llvm_as_accepts(ir: &str, tag: &str) {
    let dir = std::env::temp_dir().join("l-codegen-emit");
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
fn simple_add_function() {
    let ir = ir_of("fn add(a: i64, b: i64) i64 {\n    return a + b\n}\n");
    // 标量参数带 `noundef`：参数总有定义值（规划 §17.2 要求发属性）
    assert!(
        ir.contains("define i64 @l.add(i64 noundef %p0, i64 noundef %p1)"),
        "{ir}"
    );
    assert!(ir.contains("add i64"), "{ir}");
    assert!(ir.contains("ret i64"), "{ir}");
    assert_llvm_as_accepts(&ir, "simple_add");
}

#[test]
fn every_block_gets_a_label_and_terminator() {
    let ir = ir_of("fn f(a: i64) i64 {\n    return a\n}\n");
    assert!(ir.contains("bb0:"), "{ir}");
    assert!(ir.contains("ret i64"), "{ir}");
    assert_llvm_as_accepts(&ir, "one_block");
}

#[test]
fn comparisons_pick_signed_or_unsigned() {
    let signed_ir = ir_of("fn f(a: i64, b: i64) bool {\n    return a < b\n}\n");
    assert!(signed_ir.contains("icmp slt"), "{signed_ir}");
    assert_llvm_as_accepts(&signed_ir, "cmp_signed");

    let unsigned_ir = ir_of("fn f(a: u64, b: u64) bool {\n    return a < b\n}\n");
    assert!(unsigned_ir.contains("icmp ult"), "{unsigned_ir}");
    assert_llvm_as_accepts(&unsigned_ir, "cmp_unsigned");
}

#[test]
fn division_and_shift_pick_by_signedness() {
    let ir = ir_of("fn f(a: u64, b: u64) u64 {\n    return a / b\n}\n");
    assert!(ir.contains("udiv"), "{ir}");

    let ir = ir_of("fn f(a: i64, b: i64) i64 {\n    return a / b\n}\n");
    assert!(ir.contains("sdiv"), "{ir}");

    let ir = ir_of("fn f(a: u64, b: u64) u64 {\n    return a >> b\n}\n");
    assert!(ir.contains("lshr"), "{ir}");
}

#[test]
fn field_access_uses_byte_offsets_and_no_inbounds() {
    let src = "\
struct S {\n    a: u8,\n    b: u64,\n}\n\
fn f(s: S) u64 {\n    return s.b\n}\n";
    let ir = ir_of(src);
    assert!(ir.contains("getelementptr i8"), "必须用字节 GEP:\n{ir}");
    assert!(
        !ir.contains("inbounds"),
        "绝不能加 inbounds（MMIO 越界可能合法）:\n{ir}"
    );
    assert_llvm_as_accepts(&ir, "field_access");
}

#[test]
fn cast_truncates_and_extends() {
    let ir = ir_of("fn f(x: i64) u8 {\n    return x as u8\n}\n");
    assert!(ir.contains("trunc i64"), "{ir}");
    assert_llvm_as_accepts(&ir, "cast_trunc");

    let ir = ir_of("fn f(x: u8) i64 {\n    return x as i64\n}\n");
    assert!(ir.contains("zext i8"), "{ir}");
    assert_llvm_as_accepts(&ir, "cast_zext");
}

#[test]
fn while_loop_generates_a_back_edge() {
    let src = "fn f() {\n    let mut i: i64 = 0\n    while i < 3 {\n        i = i + 1\n    }\n}\n";
    let ir = ir_of(src);
    assert!(ir.contains("br label %bb1"), "{ir}");
    assert!(ir.contains("switch i8"), "bool 条件是 i8:\n{ir}");
    assert_llvm_as_accepts(&ir, "while_loop");
}

#[test]
fn match_generates_a_switch() {
    let src = "\
enum E {\n    A,\n    B,\n}\n\
fn f(e: E) i64 {\n    return match e {\n        E::A => 0,\n        E::B => 1,\n    }\n}\n";
    let ir = ir_of(src);
    assert!(ir.contains("switch"), "{ir}");
    assert_llvm_as_accepts(&ir, "match_switch");
}

#[test]
fn entry_function_keeps_its_raw_name() {
    let ir = ir_of("#[entry]\nfn _start() {\n    loop { }\n}\n");
    assert!(ir.contains("@_start"), "入口不能加前缀:\n{ir}");
    assert_llvm_as_accepts(&ir, "entry");
}

#[test]
fn struct_typedefs_are_emitted() {
    let src = "\
struct P {\n    x: i64,\n    y: i64,\n}\n\
fn f(p: P) i64 {\n    return p.x\n}\n";
    let ir = ir_of(src);
    assert!(ir.contains("%struct.0 = type"), "{ir}");
    assert_llvm_as_accepts(&ir, "struct_typedef");
}

/// P0 回归：`[v; N]` 重复字面量必须**整体拷贝**进数组槽。
///
/// 曾经漏掉 `Rvalue::Repeat` 的 memcpy 分支，掉进 `store ptr` 兜底：
/// 只把指针写进数组槽（8 字节），字面量数据留在临时里，
/// 之后通过引用读数组拿到的是垃圾值（静默错值）。
#[test]
fn repeat_array_literal_is_copied_not_pointer_stored() {
    let ir = ir_of("fn f() i64 {\n    let a: [i64; 2] = [7i64; 2]\n    return 0\n}\n");
    assert!(
        ir.contains("load [2 x i64], ptr %t0") && ir.contains("store [2 x i64]"),
        "重复字面量没有整体拷贝进数组槽：\n{ir}"
    );
    // 兜底路径会写出 `store ptr %t0, ptr %a1`——那正是错值来源
    assert!(
        !ir.contains("store ptr %t0, ptr %a1"),
        "数组槽被写入了指针而不是数据：\n{ir}"
    );
    assert_llvm_as_accepts(&ir, "repeat_literal");
}

/// 循环宽度提示：默认**不发**任何 `llvm.loop` 元数据（不改别人的代码生成）。
#[test]
fn loop_hint_is_off_by_default() {
    let ir = ir_of("fn f() i64 {\n    let mut i: i64 = 0\n    while i < 10i64 {\n        i = i + 1i64\n    }\n    return i\n}\n");
    assert!(!ir.contains("llvm.loop"), "默认不应发循环元数据：\n{ir}");
}

/// 打开提示后：只给**简单循环**挂 `llvm.loop.vectorize.width`，且 IR 合法。
#[test]
fn loop_hint_is_emitted_for_simple_loops() {
    // 形状取自 bench\call_heavy：这种「体里做点计算」的 while 在 MIR 里是 2 块，
    // 才是我们愿意提宽度的"简单循环"。
    let src = "#[panic_handler]\nfn p() ! {\n    loop { }\n}\n\nfn f() i64 {\n    let mut acc: i64 = 0\n    let mut i: i64 = 0\n    while i < 1000i64 {\n        acc = acc + i\n        i = i + 1i64\n    }\n    return acc & 255i64\n}\n";
    let parsed = parse(src);
    assert!(parsed.diags.is_empty());
    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(hir.diags.is_empty());
    assert!(type_check(&mut hir.hir, &mut hir.types).is_empty());
    let out = lower(&hir.hir, &mut hir.types);
    assert!(out.diags.is_empty());

    let ir = emit_module_opts(
        &out.mir,
        &hir.types,
        TRIPLE,
        DL,
        CodegenOptions {
            loop_vec_width: 4,
            loop_vec_width_auto: false,
            param_attrs: false,
            ..Default::default()
        },
    );
    assert!(ir.contains("!llvm.loop !"), "没有挂循环元数据：\n{ir}");
    assert!(
        ir.contains("!\"llvm.loop.vectorize.width\", i32 4"),
        "元数据内容不对：\n{ir}"
    );
    assert_llvm_as_accepts(&ir, "loop_hint");
}

/// GAP-18：`_start` 打开 CR4.OSFXSR/OSXMMEXCPT；ISR 桩用 fxsave/fxrstor 保存 x87/XMM。
#[test]
fn startup_and_isr_stubs_save_fpu_context() {
    let ir = ir_of("#[interrupt(0)]\nfn divide_error() {\n}\n#[entry]\nfn main() {\n}\n");
    let start = &ir[ir.find("define void @_start").expect("_start")..];
    assert!(
        start.contains("$$0x600"),
        "`_start` 应打开 CR4.OSFXSR/OSXMMEXCPT（0x600）：\n{start}"
    );
    let isr = &ir[ir.find("define void @divide_error_isr").expect("isr")..];
    assert!(isr.contains("fxsave64"), "ISR 应保存 x87/XMM：\n{isr}");
    assert!(isr.contains("fxrstor64"), "ISR 应恢复 x87/XMM：\n{isr}");
    // 第 141 轮：保存区和恢复区必须是**同一个地址**。之前先 `movq %rsp, %r12`
    // 再 `subq $512`，fxrstor64 从保存区**末尾**读 512 字节，等于什么都没恢复；
    // 只有 QEMU 浮点往返测试能抓到（IR 里 fxsave/fxrstor 都在）。
    let sub = isr
        .find("subq $$512, %rsp")
        .expect("ISR 应先减 512 留出 FXSAVE 区");
    let set_area = isr
        .find("movq %rsp, %r12")
        .expect("ISR 应记录 FXSAVE 区地址");
    let save = isr
        .find("fxsave64 (%r12)")
        .expect("fxsave 应落在记录下来的区");
    let restore = isr
        .find("fxrstor64 (%r12)")
        .expect("fxrstor 应从同一个区恢复");
    assert!(
        sub < set_area && set_area < save && save < restore,
        "FXSAVE 区地址必须在 subl 之后记录，且保存/恢复用同一寄存器：\n{isr}"
    );
    assert_llvm_as_accepts(&ir, "fpu_context_stubs");

    // 32 位路径（i386）：同一个 bug 也在，但没有 QEMU 往返测试，先在 IR 层锁顺序。
    let ir32 = ir_of_i386("#[interrupt(0)]\nfn divide_error() {\n}\n#[entry]\nfn main() {\n}\n");
    let isr32 = &ir32[ir32.find("define void @divide_error_isr").expect("isr32")..];
    let sub32 = isr32
        .find("subl $$512, %esp")
        .expect("32 位 ISR 应先减 512 留出 FXSAVE 区");
    let set32 = isr32
        .find("movl %esp, %ebx")
        .expect("32 位 ISR 应记录 FXSAVE 区地址");
    let save32 = isr32
        .find("fxsave (%ebx)")
        .expect("fxsave 应落在记录下来的区");
    let restore32 = isr32
        .find("fxrstor (%ebx)")
        .expect("fxrstor 应从同一个区恢复");
    assert!(
        sub32 < set32 && set32 < save32 && save32 < restore32,
        "32 位 FXSAVE 区地址也必须在 subl 之后记录：\n{isr32}"
    );
    assert_llvm_as_accepts(&ir32, "fpu_context_stubs_i386");
}
#[test]
fn entry_stub_clears_direction_flag_before_bss() {
    let ir = ir_of("#[entry]\nfn main() i64 {\n    return 0i64\n}\n");
    assert!(ir.contains("define void @_start() naked"), "{ir}");
    let stub = &ir[ir.find("define void @_start").expect("_start")..];
    let cld = stub.find("cld;").expect("GAP-18：_start 必须先 cld");
    let stos = stub.find("rep stosb").expect("_start 要清 .bss");
    assert!(cld < stos, "cld 必须在 rep stosb 之前：\n{stub}");
    assert_llvm_as_accepts(&ir, "entry_stub_cld");
}

/// GAP-02：借用健全性未达成前，`noalias`/`nonnull`/`dereferenceable` 默认**不发**
/// （属性会把借用错误升级成 LLVM 层 UB）；`--param-attrs=on` 才显式打开。
#[test]
fn borrow_param_attrs_are_off_by_default() {
    let src = "fn f(a: &mut i64, b: &i64) i64 {\n    return *b\n}\n";
    let ir = ir_of(src);
    for attr in ["noalias", "nonnull", "dereferenceable"] {
        assert!(
            !ir.contains(attr),
            "GAP-02：默认不应发 `{attr}`（借用健全性未达成）：\n{ir}"
        );
    }
    let ir_on = ir_of_opts(
        src,
        CodegenOptions {
            param_attrs: true,
            ..Default::default()
        },
    );
    for attr in ["noalias", "nonnull", "dereferenceable"] {
        assert!(
            ir_on.contains(attr),
            "`--param-attrs=on` 应发 `{attr}`：\n{ir_on}"
        );
    }
    assert_llvm_as_accepts(&ir_on, "param_attrs_on");
}
