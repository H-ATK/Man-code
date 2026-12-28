//! GL-11a 首刀：`const` 可读（标量 + 单层聚合）与 `static` 聚合初始化。
//!
//! 覆盖：
//! - `const` 读：标量（i64/bool/char/f64）与单层聚合（数组/结构体）；
//! - `static`/`static mut` 初值：数组、结构体、嵌套数组、重复、零值、bool/char/f64；
//! - `static` 初值类型检查（语义层，不再拖到 codegen）；
//! - 常量引用/循环引用/非常量初值的清晰诊断；
//! - 边界如实：指针/枚举/元组等的 `const` 读、非零指针常量、浮点→整数 NaN/越界转换暂不支持（E-UNSUPPORTED）；
//!   嵌套聚合 `const` 读 R5 起支持（`const_nested_read.rs`）；整数/bool/char 常量运算（R1，`const_eval_ops.rs`）与浮点常量运算/`as` 转换（R2，`const_eval_float_cast.rs`）已支持。

use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-const-static-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn compile(args: &[&str], src: &Path) -> (bool, String) {
    let mut cmd = Command::new(lanc());
    for a in args {
        cmd.arg(a);
    }
    cmd.arg(src);
    let out = cmd.output().expect("跑 lanc");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn compile_stdout(args: &[&str], src: &Path) -> (bool, String) {
    let mut cmd = Command::new(lanc());
    for a in args {
        cmd.arg(a);
    }
    cmd.arg(src);
    let out = cmd.output().expect("跑 lanc");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
    )
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_in(home: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .env("MAN_HOME", home)
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

const GOOD: &str = r#"
struct Pair { a: i64, b: i64 }

const N: i64 = 5
const BIG: [i64; 3] = [1i64, 2i64, 3i64]
const PAIR: Pair = Pair(7i64, 9i64)

static mut TABLE: [i64; 2] = [N, 20i64]
static mut PAIRS: [Pair; 2] = [Pair(1i64, 2i64), Pair(3i64, 4i64)]
static mut P: Pair = PAIR
static mut NESTED: [[i64; 2]; 2] = [[1i64, 2i64], [3i64, 4i64]]
static mut REP: [u8; 4] = [7u8; 4]
static mut ZERO: [u8; 8] = [0u8; 8]
static mut BOOLS: [bool; 2] = [true, false]
static mut CHARS: [char; 2] = ['a', 'b']
static mut FLOATS: [f64; 2] = [1.5, 2.5]

#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let n: i64 = N
    let big: [i64; 3] = BIG
    let p: Pair = PAIR
    let mut sum: i64 = n + big[1] + p.a + p.b
    unsafe {
        let t: *mut i64 = TABLE as *mut i64
        sum = sum + *t + *(t + 1i64)
        let ps: *mut i64 = PAIRS as *mut i64
        sum = sum + *ps + *(ps + 1i64) + *(ps + 2i64) + *(ps + 3i64)
        let q: *mut i64 = P as *mut i64
        sum = sum + *q + *(q + 1i64)
        let ne: *mut i64 = NESTED as *mut i64
        sum = sum + *ne + *(ne + 1i64) + *(ne + 2i64) + *(ne + 3i64)
        let rp: *mut u8 = REP as *mut u8
        sum = sum + (*(rp + 3i64) as i64)
        let zp: *mut u8 = ZERO as *mut u8
        sum = sum + (*(zp + 7i64) as i64)
        let bp: *mut bool = BOOLS as *mut bool
        if *bp { sum = sum + 1i64 }
        let cp: *mut char = CHARS as *mut char
        if *cp == 'a' { sum = sum + 1i64 }
        let fp: *mut f64 = FLOATS as *mut f64
        if *fp == 1.5 { sum = sum + 1i64 }
    }
    if sum == 94i64 { return 0i64 }
    return 1i64
}
"#;

#[test]
fn const_and_static_aggregate_values_run() {
    let src = source("const_static_good.man", GOOD);
    let home = target_home("good");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const/static 常量程序应成功（期望 sum==94）：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn static_aggregate_globals_emit_constant_initializers() {
    let src = source(
        "const_static_ir.man",
        r#"
struct Pair { a: i64, b: i64 }

static TABLE: [i64; 2] = [5i64, 20i64]
static P: Pair = Pair(7i64, 9i64)
static mut REP: [u8; 4] = [7u8; 4]
static mut ZERO: [u8; 8] = [0u8; 8]
static mut BYTES: [u8; 4] = [0; 4]
static mut PTR: *mut u8 = 0

fn main() i64 {
    return 0
}
"#,
    );
    let (ok, ir) = compile_stdout(&["--emit-ir"], &src);
    assert!(ok, "--emit-ir 应成功：{ir}");
    assert!(
        ir.contains("@TABLE = internal constant [2 x i64] [i64 5, i64 20]"),
        "static 数组常量初始值 IR 不符：\n{ir}"
    );
    assert!(
        ir.contains("@P = internal constant %struct.") && ir.contains("{ i64 7, i64 9 }"),
        "static 结构体常量初始值 IR 不符：\n{ir}"
    );
    assert!(
        ir.contains("@REP = internal global [4 x i8] [i8 7, i8 7, i8 7, i8 7]"),
        "非零重复数组初始化 IR 不符：\n{ir}"
    );
    assert!(
        ir.contains("@ZERO = internal global [8 x i8] zeroinitializer"),
        "零数组应走 zeroinitializer：\n{ir}"
    );
    assert!(
        ir.contains("@BYTES = internal global [4 x i8] zeroinitializer"),
        "期望类型应把 `[0; 4]` 的 0 落位成 u8（且零值走 zeroinitializer）：\n{ir}"
    );
    assert!(
        ir.contains("@PTR = internal global ptr zeroinitializer"),
        "`static mut P: *mut u8 = 0` 应仍是零初始化指针：\n{ir}"
    );
}

#[test]
fn static_initializer_is_type_checked() {
    let src = source(
        "static_bad_type.man",
        "static X: i64 = true\nfn main() i64 {\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "`static X: i64 = true` 应被类型检查拒绝");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("static 初值需要 `i64`"),
        "错误码/消息不对：{stderr}"
    );
}

#[test]
fn const_read_type_mismatch_is_checked() {
    let src = source(
        "const_read_type.man",
        "const N: i64 = 5\nfn main() i64 {\n    let x: i32 = N\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "`let x: i32 = N`（N: i64）应被拒绝");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("`x` 的初始值需要 `i32`"),
        "错误码/消息不对：{stderr}"
    );
}

#[test]
fn const_cycle_is_reported() {
    let src = source(
        "const_cycle.man",
        "const A: i64 = B\nconst B: i64 = A\nfn main() i64 {\n    return A\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "const 循环引用应报错");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("循环引用"),
        "错误码/消息不对：{stderr}"
    );
}

#[test]
fn non_constant_initializers_are_rejected() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "const_call_init.man",
            "fn foo() i64 {\n    return 1\n}\nconst N: i64 = foo()\nfn main() i64 {\n    return N\n}\n",
            "函数调用不是常量",
        ),
        (
            "static_call_init.man",
            "fn foo() i64 {\n    return 1\n}\nstatic X: i64 = foo()\nfn main() i64 {\n    return 0\n}\n",
            "函数调用不是常量",
        ),
        (
            "const_nan_cast_init.man",
            "const N: i64 = (0.0 / 0.0) as i64\nfn main() i64 {\n    return 0\n}\n",
            "NaN/无穷大",
        ),
        (
            "const_nonzero_ptr_cast_init.man",
            "const P: *mut u8 = 1i64 as *mut u8\nfn main() i64 {\n    return 0\n}\n",
            "非零整数→指针",
        ),
        (
            "const_pointer_read.man",
            "const P: *mut u8 = 0i64 as *mut u8\nfn main() i64 {\n    let p: *mut u8 = P\n    return 0\n}\n",
            "目前不能在函数体里读取",
        ),
    ];
    for (name, text, needle) in cases {
        let src = source(name, text);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains("E-UNSUPPORTED") && stderr.contains(needle),
            "{name} 错误码/消息不对（想要 {needle}）：{stderr}"
        );
    }
}

// ---------------------------------------------------------------- GL-04c M1（B14-R9 第一刀；task-147）：SpinLock<T>/Once<T> 类型骨架（内置泛型类型 + 隐藏布局 + Sync/Copy/move 分类）
/// GL-04c M1 第一刀（B14-R9；task-147；S1–S3 前置完成后的类型/布局切片）：
/// `SpinLock<u64>` / `Once<u64>` 类型名可解析（builtin 泛型；1 实参）。
/// 隐藏布局 16B/8 对齐（size_of/align_of 经唯一 layout_of）；`--run` exit 0。
/// 类型名在诊断中显示为 `SpinLock<u64>`（类型不匹配 E-TYPE-MISMATCH）；实参个数错报 E-TYPE-MISMATCH。
/// `static L: SpinLock<u64> = 0u64` 类型不匹配（尚无 spin_new 构造器；构造器/操作属后续刀）。
/// 不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_spinlock_once_type_skeleton() {
    // 1) 类型可解析 + 布局 size/align 16/8（SpinLock/Once 均 @u64）
    let ok_src = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Pt {
    x: i64,
    y: i64
}
fn main() i64 {
    let s1: usize = size_of::<SpinLock<u64>>()
    let a1: usize = align_of::<SpinLock<u64>>()
    let s2: usize = size_of::<Once<u64>>()
    let a2: usize = align_of::<Once<u64>>()
    if s1 != 16usize { return 1i64 }
    if a1 != 8usize { return 2i64 }
    if s2 != 16usize { return 4i64 }
    if a2 != 8usize { return 5i64 }
    // 隐藏布局随 payload：8B 头 + payload（对齐 8 向上取整）
    let st: usize = size_of::<SpinLock<(i64, i64)>>()
    let sp: usize = size_of::<Once<Pt>>()
    let ap: usize = align_of::<Once<Pt>>()
    let su: usize = size_of::<SpinLock<u32>>()
    if st != 24usize { return 6i64 }
    if sp != 24usize { return 7i64 }
    if ap != 8usize { return 8i64 }
    if su != 16usize { return 9i64 }
    return 0i64
}
"#;
    let src = source("gl04c_m1_type_skeleton.man", ok_src);
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(ok, "SpinLock<u64>/Once<u64> 类型/布局应可 --run：{stderr}");

    // 2) 类型名显示（类型不匹配诊断中为 SpinLock<u64>）
    let bad_assign = source(
        "gl04c_m1_bad_assign.man",
        "fn main() i64 {\n    let x: SpinLock<u64> = 0i64\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_assign);
    assert!(!ok, "SpinLock<u64> = i64 应类型不匹配");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("SpinLock<u64>"),
        "诊断应显示 SpinLock<u64>：{stderr}"
    );

    // 3) 实参个数错（1 实参）
    let bad_arity = source(
        "gl04c_m1_bad_arity.man",
        "fn main() i64 {\n    let x: SpinLock<u64, u64> = 0i64\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_arity);
    assert!(!ok, "SpinLock<u64,u64> 应报实参个数错");
    assert!(
        stderr.contains("需要 1 个类型实参"),
        "应报需要 1 个类型实参：{stderr}"
    );

    // 4) static 初值类型不匹配（尚无 spin_new 构造器）
    let bad_static = source(
        "gl04c_m1_bad_static.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = 0u64\nfn main() i64 {\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_static);
    assert!(!ok, "static SpinLock<u64> = u64 应类型不匹配");
    assert!(
        stderr.contains("E-TYPE-MISMATCH"),
        "应为 E-TYPE-MISMATCH：{stderr}"
    );

    // 5) T 白名单 §4.1（Shared R16 纯数据 ∧ Copy ∧ Send）：引用/函数指针/String/Vec/裸指针等拒
    let rejects: &[(&str, &str)] = &[
        ("gl04c_m1_wl_string.man", "SpinLock<String>"),
        ("gl04c_m1_wl_ref.man", "SpinLock<&i64>"),
        ("gl04c_m1_wl_fn.man", "Once<fn(i64) -> i64>"),
        ("gl04c_m1_wl_tuple_ref.man", "SpinLock<(i64, &i64)>"),
        ("gl04c_m1_wl_vec.man", "Once<Vec<i64>>"),
        ("gl04c_m1_wl_ptr.man", "SpinLock<*mut u8>"),
    ];
    for (name, ty) in rejects {
        let bad = source(
            name,
            &format!(
                "#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\nfn main() i64 {{\n    let s: usize = size_of::<{ty}>()\n    return 0i64\n}}\n"
            ),
        );
        let (ok, stderr) = compile(&["--check"], &bad);
        assert!(!ok, "{ty} 应被 T 白名单拒绝");
        assert!(
            stderr.contains("E-UNSUPPORTED") && stderr.contains("T 必须是"),
            "{ty} 应报 E-UNSUPPORTED T 白名单：{stderr}"
        );
    }
}

// ---------------------------------------------------------------- GL-04c M1（B14-R10 第二刀；task-147）：SpinLock<T>/Once<T> 常量构造器 spin_new/once_new（隐藏布局初始化 + static/const 初值 + IR）
/// GL-04c M1 第二刀（B14-R10；task-147）：
/// `spin_new(v)` → `SpinLock<T>`（隐藏布局 `{ i64 0, v }`，T 白名单 R16∧Copy∧Send）；`once_new()` → `Once<T>`（隐藏布局全零，T 由期望类型定）。
/// 覆盖：static 初值（标量/struct payload）+ `--emit-ir` 常量（`{ i64 0, ... }` / zeroinitializer）；运行期 `--run` exit 0（含局部析构路径，4 O 级由 CI/探针覆盖）；错误：spin_new 白名单拒（&i64/*mut u8）、once_new 无上下文 E-INFER-AMBIGUOUS、arity E-CALL-ARITY。
/// 未实现：spin_lock/guard/`*g`、call_once/once_get、SL/OC 规则。不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_constructors() {
    let ok_src = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Pt {
    x: i64,
    y: i64
}
static L: SpinLock<u64> = spin_new(42u64)
static O: Once<u64> = once_new()
static LP: SpinLock<Pt> = spin_new(Pt(7i64, 9i64))
fn main() i64 {
    let l: SpinLock<u64> = spin_new(42u64)
    let o: Once<u64> = once_new()
    let lp: SpinLock<Pt> = spin_new(Pt(7i64, 9i64))
    let b: SpinLock<bool> = spin_new(true)
    return 0i64
}
"#;
    let src = source("gl04c_m1_constructors.man", ok_src);
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "spin_new/once_new 构造器应可 --check：{stderr}");
    let (ok, ir) = compile_stdout(&["--emit-ir"], &src);
    assert!(ok, "--emit-ir 应成功：{ir}");
    assert!(
        ir.contains("@L = internal global { i64, i64 } { i64 0, i64 42 }"),
        "static SpinLock<u64> 常量初值 IR 不符：{ir}"
    );
    assert!(
        ir.contains("@O = internal global { i64, i64 } zeroinitializer"),
        "static Once<u64> 零初始化 IR 不符：{ir}"
    );
    assert!(
        ir.contains("{ i64 0, %struct.") && ir.contains("i64 7, i64 9"),
        "static SpinLock<Pt> 常量初值 IR 不符：{ir}"
    );
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(
        ok,
        "spin_new/once_new 运行期应可 --run（含局部析构路径）：{stderr}"
    );

    // 白名单：spin_new(&i64) / spin_new(*mut u8) 拒
    for (name, body, needle) in [
        (
            "gl04c_m1_spin_new_ref.man",
            "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let x: i64 = 1i64\n    let l: SpinLock<&i64> = spin_new(&x)\n    return 0i64\n}\n",
            "&i64",
        ),
        (
            "gl04c_m1_spin_new_ptr.man",
            "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let p: *mut u8 = 0i64 as *mut u8\n    let l: SpinLock<*mut u8> = spin_new(p)\n    return 0i64\n}\n",
            "*mut u8",
        ),
    ] {
        let bad = source(name, body);
        let (ok, stderr) = compile(&["--check"], &bad);
        assert!(!ok, "{name} 应被 T 白名单拒绝");
        assert!(
            stderr.contains("E-UNSUPPORTED") && stderr.contains("T 必须是") && stderr.contains(needle),
            "{name} 应报 E-UNSUPPORTED 白名单并含 {needle}：{stderr}"
        );
    }

    // once_new 无上下文 → E-INFER-AMBIGUOUS
    let no_ctx = source(
        "gl04c_m1_once_no_ctx.man",
        "fn main() i64 {\n    let o = once_new()\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &no_ctx);
    assert!(!ok, "once_new 无上下文应报错");
    assert!(
        stderr.contains("E-INFER-AMBIGUOUS") && stderr.contains("Once<T>"),
        "once_new 无上下文应报 E-INFER-AMBIGUOUS：{stderr}"
    );

    // arity：spin_new 1 参、once_new 0 参
    let spin_arity = source(
        "gl04c_m1_spin_arity.man",
        "fn main() i64 {\n    let l: SpinLock<u64> = spin_new(1u64, 2u64)\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &spin_arity);
    assert!(!ok, "spin_new 2 参应报错");
    assert!(
        stderr.contains("E-CALL-ARITY"),
        "spin_new arity 应报 E-CALL-ARITY：{stderr}"
    );
    let once_arity = source(
        "gl04c_m1_once_arity.man",
        "fn main() i64 {\n    let o: Once<u64> = once_new(1u64)\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &once_arity);
    assert!(!ok, "once_new 带参应报错");
    assert!(
        stderr.contains("E-CALL-ARITY"),
        "once_new arity 应报 E-CALL-ARITY：{stderr}"
    );
}

// ---------------------------------------------------------------- GL-04c M1（B14-R11；task-147）：SL-1/SL-2 部分——SpinLock<T>/Once<T> 的 move/borrow 语义 + static 共享借用形式（`&*LOCK`）
/// GL-04c M1 第三刀前置验证（B14-R11；task-147；**test-only**）：不实现 spin_lock/guard；验证 R9/R10 已建类型/构造器的 move/borrow 语义，并钉住 static 借用形式。
/// 允：`let b = a`（move 后 b 可用）；`take(b)`（按值传参）；`peek(&a)` 两次共享借用；`&*L` / `&*O` 得 `&SpinLock<T>`/`&Once<T>`（static 共享借用）；本地 `&l`。
/// 拒：move 后复用（E-USE-AFTER-MOVE；let/按值传参/Once 同理）；`&mut *L`（E-ASSIGN-IMMUTABLE：不可变 static 不能 &mut）。
/// 记录：`&L`（static 名）当前类型为 `&*const SpinLock<T>`（不是 `&SpinLock<T>`）→ 共享借用 static 需写 `&*L`；spin_lock/once_get 的签名与静态用法需 handle 此点（交 task-147/Lead）。
/// 未实现 spin_lock/guard/call_once/once_get；不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_move_borrow_semantics() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn take(l: SpinLock<u64>) i64 {\n    return 0i64\n}\nfn peek(l: &SpinLock<u64>) i64 {\n    return 0i64\n}\nfn take_once(o: Once<u64>) i64 {\n    return 0i64\n}\n";
    // 1) 允：move 后使用新绑定 / 按值传参 / 共享借用两次
    let ok_src = format!(
        "{hdr}fn main() i64 {{\n    let a: SpinLock<u64> = spin_new(1u64)\n    let b: SpinLock<u64> = a\n    let r: i64 = take(b)\n    let c: SpinLock<u64> = spin_new(2u64)\n    let r1: i64 = peek(&c)\n    let r2: i64 = peek(&c)\n    let o: Once<u64> = once_new()\n    let r3: i64 = take_once(o)\n    return r + r1 + r2 + r3\n}}\n"
    );
    let src = source("gl04c_m1_move_ok.man", &ok_src);
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(ok, "SpinLock/Once move/borrow 正例应可 --run：{stderr}");

    // 2) 拒：move 后复用（let 绑定 / 按值传参 / Once）
    let rejects: &[(&str, &str, &str)] = &[
        (
            "gl04c_m1_move_reuse.man",
            "fn main() i64 {\n    let a: SpinLock<u64> = spin_new(1u64)\n    let b: SpinLock<u64> = a\n    let c: SpinLock<u64> = a\n    return 0i64\n}\n",
            "`a`",
        ),
        (
            "gl04c_m1_move_reuse_fn.man",
            "fn main() i64 {\n    let a: SpinLock<u64> = spin_new(1u64)\n    let r: i64 = take(a)\n    let r2: i64 = take(a)\n    return r + r2\n}\n",
            "`a`",
        ),
        (
            "gl04c_m1_once_move_reuse.man",
            "fn main() i64 {\n    let a: Once<u64> = once_new()\n    let b: Once<u64> = a\n    let c: Once<u64> = a\n    return 0i64\n}\n",
            "`a`",
        ),
    ];
    for (name, body, needle) in rejects {
        let bad = source(name, &format!("{hdr}{body}"));
        let (ok, stderr) = compile(&["--check"], &bad);
        assert!(!ok, "{name} 应拒");
        assert!(
            stderr.contains("E-USE-AFTER-MOVE") && stderr.contains(needle),
            "{name} 应报 E-USE-AFTER-MOVE（{needle}）：{stderr}"
        );
    }

    // 3) static 共享借用：`&*L` / `&*O` 可；`&mut *L` 拒（不可变 static）
    let static_ok = source(
        "gl04c_m1_static_ref.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = spin_new(1u64)\nstatic O: Once<u64> = once_new()\nfn main() i64 {\n    let p: &SpinLock<u64> = &*L\n    let q: &Once<u64> = &*O\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &static_ok);
    assert!(ok, "&*L / &*O 共享借用 static 应可：{stderr}");
    let static_mut = source(
        "gl04c_m1_static_mut_ref.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = spin_new(1u64)\nfn main() i64 {\n    let p: &mut SpinLock<u64> = &mut *L\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &static_mut);
    assert!(!ok, "&mut *L 应拒");
    assert!(
        stderr.contains("E-ASSIGN-IMMUTABLE"),
        "&mut *L 应报 E-ASSIGN-IMMUTABLE：{stderr}"
    );

    // 4) 本地 `&l` 可
    let local_ref = source(
        "gl04c_m1_local_ref.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let l: SpinLock<u64> = spin_new(1u64)\n    let p: &SpinLock<u64> = &l\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &local_ref);
    assert!(ok, "本地 &l 应可：{stderr}");

    // 5) 记录：`&L`（static 名）当前类型为 `&*const SpinLock<T>`（不是 `&SpinLock<T>`）
    let amp_static = source(
        "gl04c_m1_amp_static.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = spin_new(1u64)\nfn main() i64 {\n    let p: &SpinLock<u64> = &L\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &amp_static);
    assert!(
        !ok,
        "&L 当前不是 &SpinLock<u64>（应为 &*const SpinLock<u64>）"
    );
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("&*const SpinLock<u64>"),
        "&L 诊断应显示 &*const SpinLock<u64>：{stderr}"
    );
}

// ---------------------------------------------------------------- GL-04c M1（B14-R14 第三刀；task-147）：`spin_lock(&SpinLock<T>) -> SpinGuard<T>` —— CAS acquire + guard `*g` 读 + drop release；static SpinLock/Once 须可写 global
/// GL-04c M1 第三刀（B14-R14；task-147；**read-only guard 切片**）：
/// `static L: SpinLock<u64> = spin_new(0u64)` 须发 `internal global`（可写；否则 CAS 写只读段 fault）；Once 同。
/// `spin_lock(&*L)` / `spin_lock(&l)` → `SpinGuard<T>`；IR 含 `cmpxchg ptr ..., i32 0, i32 1 acq_rel acquire`；guard drop → `store atomic i32 0, ptr ..., release`；`*g` copy 读 payload（锁地址 +8）；两次获取（`fn hold()` 作用域结束释放）不死锁；`--run` 值正确。
/// 拒绝：`spin_lock(&L)`（`&*const SpinLock<T>`；static 用 `&*LOCK`）、`spin_lock(L)`、`spin_lock()`（arity）、guard move 后复用（E-USE-AFTER-MOVE）。
/// 边界：`*g = v` 写 **尚未开放**（E-NOT-A-PLACE；下一刀）；SL-3 guard 内禁调用/分配/嵌套/CS、SL-6 静态重入、call_once/once_get 均未实现。
/// 不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_spin_lock_acquire() {
    let ok_src = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
static L: SpinLock<u64> = spin_new(0u64)
static L2: SpinLock<u64> = spin_new(7u64)
fn hold() i64 {
    let g = spin_lock(&*L)
    return 0i64
}
fn read_l2() i64 {
    let g = spin_lock(&*L2)
    let v: u64 = *g
    return v as i64
}
fn read_local() i64 {
    let l: SpinLock<u64> = spin_new(5u64)
    let gl = spin_lock(&l)
    let w: u64 = *gl
    return w as i64
}
fn main() i64 {
    let a: i64 = hold()
    let b: i64 = hold()
    let v: i64 = read_l2()
    let w: i64 = read_local()
    if w != 5i64 { return 90i64 }
    if v != 7i64 { return 91i64 }
    if a != 0i64 { return 92i64 }
    if b != 0i64 { return 93i64 }
    return 0i64
}
"#;
    let src = source("gl04c_m1_spin_lock_acquire.man", ok_src);
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "spin_lock/guard 应可 --check：{stderr}");
    let (ok, ir) = compile_stdout(&["--emit-ir"], &src);
    assert!(ok, "--emit-ir 应成功：{ir}");
    assert!(
        ir.contains("@L = internal global { i64, i64 }")
            && ir.contains("@L2 = internal global { i64, i64 }"),
        "SpinLock static 须为可写 internal global（非 constant）：{ir}"
    );
    assert!(
        ir.contains("cmpxchg ptr") && ir.contains("acq_rel acquire"),
        "spin_lock 应发 cmpxchg ... acq_rel acquire：{ir}"
    );
    assert!(
        ir.contains("store atomic i32 0, ptr") && ir.contains("release"),
        "guard drop 应发 store atomic i32 0 ... release：{ir}"
    );
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(
        ok,
        "spin_lock/guard 应可 --run（断言 v=7/w=5，两次获取不死锁，exit 0）：{stderr}"
    );

    // 拒绝：&L / L / 无参
    for (name, body, needles) in [
        (
            "gl04c_m1_spin_lock_amp_static.man",
            "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = spin_new(0u64)\nfn main() i64 {\n    let g = spin_lock(&L)\n    return 0i64\n}\n",
            vec!["E-UNSUPPORTED", "&*const SpinLock<u64>"],
        ),
        (
            "gl04c_m1_spin_lock_noref.man",
            "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = spin_new(0u64)\nfn main() i64 {\n    let g = spin_lock(L)\n    return 0i64\n}\n",
            vec!["E-UNSUPPORTED", "*const SpinLock<u64>"],
        ),
        (
            "gl04c_m1_spin_lock_arity.man",
            "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = spin_new(0u64)\nfn main() i64 {\n    let g = spin_lock()\n    return 0i64\n}\n",
            vec!["E-CALL-ARITY"],
        ),
    ] {
        let bad = source(name, body);
        let (ok, stderr) = compile(&["--check"], &bad);
        assert!(!ok, "{name} 应拒");
        for n in &needles {
            assert!(stderr.contains(n), "{name} 应含 {n}：{stderr}");
        }
    }

    // guard 非 Copy：move 后复用拒；`*g =` 写需 `let mut g`（不可变 guard 拒）
    let moved = source(
        "gl04c_m1_guard_move.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = spin_new(0u64)\nfn main() i64 {\n    let g = spin_lock(&*L)\n    let h = g\n    let k = g\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &moved);
    assert!(!ok, "guard move 后复用应拒");
    assert!(
        stderr.contains("E-USE-AFTER-MOVE"),
        "应报 E-USE-AFTER-MOVE：{stderr}"
    );
    // `*g =` 写需 `let mut g`（不可变 guard 拒）
    let write_g = source(
        "gl04c_m1_guard_write_nomut.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = spin_new(0u64)\nfn main() i64 {\n    let g = spin_lock(&*L)\n    *g = 9u64\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &write_g);
    assert!(!ok, "*g = 写需 `let mut g`（不可变 guard 应拒）");
    assert!(
        stderr.contains("E-ASSIGN-IMMUTABLE") && stderr.contains("没有用 `let mut` 声明"),
        "应报 E-ASSIGN-IMMUTABLE（let mut）：{stderr}"
    );
}

// ---------------------------------------------------------------- GL-04c M1（B14-R16 第四刀；task-147）：`*g = v` 写 guard 内 payload（`let mut g`）+ 回读 + 本地/static
/// GL-04c M1 第四刀（B14-R16；task-147）：SL-3 的 `*g` copy 写（`let mut g` 才可写）。
/// 覆盖：static `spin_lock(&*L)` 后 `*g = 9u64; *g == 9`；本地 `spin_new(5u64)` → `*g = 42u64; *g == 42`；`--run` exit 0；IR 写 payload（store i64）。
/// 未实现：SL-3 guard 内禁调用/分配/嵌套/CS、SL-6 重入、call_once/once_get。不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_spin_guard_write() {
    let ok_src = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
static L: SpinLock<u64> = spin_new(0u64)
fn write_static() i64 {
    let mut g = spin_lock(&*L)
    *g = 9u64
    let v: u64 = *g
    if v != 9u64 { return 1i64 }
    return 0i64
}
fn write_local() i64 {
    let l: SpinLock<u64> = spin_new(5u64)
    let mut gl = spin_lock(&l)
    *gl = 42u64
    let w: u64 = *gl
    if w != 42u64 { return 2i64 }
    return 0i64
}
fn main() i64 {
    let a: i64 = write_static()
    if a != 0i64 { return 3i64 }
    let b: i64 = write_local()
    if b != 0i64 { return 4i64 }
    return 0i64
}
"#;
    let src = source("gl04c_m1_spin_guard_write.man", ok_src);
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "*g 写（let mut g）应可 --check：{stderr}");
    let (ok, ir) = compile_stdout(&["--emit-ir"], &src);
    assert!(ok, "--emit-ir 应成功：{ir}");
    assert!(
        ir.contains("store i64 9, ptr") || ir.contains("store i64 9, align"),
        "*g = 9u64 应发 store i64 9：{ir}"
    );
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(ok, "spin guard 写/回读应可 --run（9/42，exit 0）：{stderr}");
}

// ---------------------------------------------------------------- GL-04c M1（B14-R17；task-147）：含 SpinLock 字段的 static struct 也发可写 `internal global`（递归 interior-mut）并可经字段加锁
/// GL-04c M1（B14-R17；task-147）：R14 只对直接 `static L: SpinLock<T>`/`Once<T>` 发 `global`；本轮递归到 struct/tuple/array/enum/Box 字段。
/// `struct Holder { lock: SpinLock<u64>, pad: u64 }`；`static H: Holder = Holder(spin_new(3u64), 11u64)` → IR `@H = internal global %struct.0 { { i64, i64 } { i64 0, i64 3 }, i64 11 }`（可写）；
/// `let h: &Holder = &*H; let g = spin_lock(&h.lock); *g == 3` → `--run` exit 0（若仍发 constant，CAS 写只读段会 fault/崩溃）。
/// 记录：`H.lock` 直接字段访问不支持（E-TYPE-MISMATCH：不能直接透过裸指针访问字段）；须 `(*H).lock` 或 `let h: &Holder = &*H; &h.lock`。
/// 未实现：SL-3 效果禁令、SL-6 重入、call_once/once_get、数组 static 加锁探针（`&ARR[1]` 语法不支持；可 `(*ARR)[1]`，未测）。
/// 不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_spin_static_nested_struct() {
    let ok_src = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Holder {
    lock: SpinLock<u64>,
    pad: u64
}
static H: Holder = Holder(spin_new(3u64), 11u64)
fn main() i64 {
    let h: &Holder = &*H
    let g = spin_lock(&h.lock)
    let v: u64 = *g
    if v != 3u64 { return 1i64 }
    let p: u64 = h.pad
    if p != 11u64 { return 2i64 }
    return 0i64
}
"#;
    let src = source("gl04c_m1_spin_static_nested_struct.man", ok_src);
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(
        ok,
        "含 SpinLock 字段的 static struct 加锁应可 --check：{stderr}"
    );
    let (ok, ir) = compile_stdout(&["--emit-ir"], &src);
    assert!(ok, "--emit-ir 应成功：{ir}");
    assert!(
        ir.contains("@H = internal global %struct.")
            && ir.contains("{ i64, i64 } { i64 0, i64 3 }"),
        "static Holder（含 SpinLock 字段）应发 internal global（可写）：{ir}"
    );
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(
        ok,
        "spin_lock(&h.lock) 读 payload 3 / pad 11 应 --run（exit 0，不 fault）：{stderr}"
    );
}

// ---------------------------------------------------------------- GL-04c M1（B14-R18；task-147）：SL-2 边界探查——guard 存活期移动 lock（已知缺口）；先释放再 move / 重复经函数获取（允）
/// GL-04c M1（B14-R18 首探；B14-R23 起 **SL-2 本地 lock 已强制**；task-147）：
/// **R18 曾记录缺口**：`let g = spin_lock(&l); let l2 = l;` 当时 `--check` 通过（v1 不拦「借用后移动整个本地」）。**R23 修复（本地 lock 情形）**：guard 存活期间，被 `spin_lock(&l)` 锁定的本地 lock 再被使用/移动/借用 → `E-BORROW-CONFLICT`「SL-2：lock 在 SpinGuard 存活期间不可移动/重新使用」；guard 离开作用域（块结束）后恢复可用。
/// **仍存在的一般边界（非 lock）**：`let r: &String = &x; let y: String = x;`（String/Vec 等一般「借用后移动整本地」）当前仍通过——v1 借用检查边界，未在 R23 修（不在本轮范围；交 Lead）。
/// **允许且已验证**：经函数借用后 move（`let r = hold(&l); let l2 = l; let r2 = hold(&l2)` → 2）；move 后加锁（7）；同函数两次经函数获取（先 drop 后 release）→ 14。
/// 不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_sl2_borrow_move_boundaries() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn hold(l: &SpinLock<u64>) i64 {\n    let g = spin_lock(l)\n    let v: u64 = *g\n    return v as i64\n}\n";
    // 允：经函数借用后 move；move 后加锁；同函数两次经函数获取
    let ok_src = format!(
        "{hdr}fn main() i64 {{\n    let l: SpinLock<u64> = spin_new(1u64)\n    let r: i64 = hold(&l)\n    let l2: SpinLock<u64> = l\n    let r2: i64 = hold(&l2)\n    let l3: SpinLock<u64> = spin_new(7u64)\n    let l4: SpinLock<u64> = l3\n    let r3: i64 = hold(&l4)\n    let l5: SpinLock<u64> = spin_new(7u64)\n    let r4: i64 = hold(&l5)\n    let r5: i64 = hold(&l5)\n    if r + r2 != 2i64 {{ return 90i64 }}\n    if r3 != 7i64 {{ return 91i64 }}\n    if r4 + r5 != 14i64 {{ return 92i64 }}\n    return 0i64\n}}\n"
    );
    let src = source("gl04c_m1_sl2_allowed.man", &ok_src);
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(
        ok,
        "SL-2 允许形态（先释放再 move/两次经函数获取）应可 --run：{stderr}"
    );

    // SL-2（B14-R23 起已强制）：guard 存活期移动本地 lock → E-BORROW-CONFLICT（SL-2）
    let gap = source(
        "gl04c_m1_sl2_move_while_guard.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let l: SpinLock<u64> = spin_new(1u64)\n    let g = spin_lock(&l)\n    let l2: SpinLock<u64> = l\n    let v: u64 = *g\n    let _ = l2\n    return v as i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &gap);
    assert!(!ok, "SL-2：guard 存活期移动 lock 应拒（R23 起）");
    assert!(
        stderr.contains("E-BORROW-CONFLICT") && stderr.contains("SL-2"),
        "SL-2 move 应报 E-BORROW-CONFLICT（SL-2）：{stderr}"
    );
    // SL-2：guard 存活期再次借用本地 lock → 拒
    let gap_borrow = source(
        "gl04c_m1_sl2_borrow_while_guard.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let l: SpinLock<u64> = spin_new(1u64)\n    let g = spin_lock(&l)\n    let r: &SpinLock<u64> = &l\n    let v: u64 = *g\n    return v as i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &gap_borrow);
    assert!(!ok, "SL-2：guard 存活期再借用 lock 应拒（R23 起）");
    assert!(
        stderr.contains("E-BORROW-CONFLICT") && stderr.contains("SL-2"),
        "SL-2 borrow 应报 E-BORROW-CONFLICT（SL-2）：{stderr}"
    );
    // 一般借用后移动整个本地（非 SpinLock 专属；String 同形）
    let general = source(
        "gl04c_m1_borrow_then_move_general.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let x: String = string_from(\"hi\")\n    let r: &String = &x\n    let y: String = x\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &general);
    assert!(
        ok,
        "一般借用后移动整个本地当前也通过（v1 借用检查边界，非 SpinLock 专属）：{stderr}"
    );
}

// ---------------------------------------------------------------- GL-04c M1（B14-R19 第六刀；task-147）：SL-3 guard 存活期间禁调用/分配/嵌套锁/CS（`let` 绑定 → 块结束；禁 Call/MethodCall，构造器除外）
/// GL-04c M1 第六刀（B14-R19；task-147）：**SL-3 效果禁令（第一版）**——
/// guard（`let [mut] g = ... SpinGuard<T>`）存活（到所在块结束）期间：**禁止任何调用**（`Callee::Fn`/内建/方法调用；含 `spin_lock` 嵌套、`spin_new`/`once_new`、`box_new`/`vec_*`/`string_*` 分配、`hold()` 等）→ `E-UNSUPPORTED`；构造器 `Struct(...)` 不算调用（放行）。guard 作用域内仅 `*g` 读/写、局部运算、if/比较。
/// 覆盖：负例——guard 内调用 `hold()`；嵌套 `spin_lock(&*L)`；`box_new` 分配；`spin_new` 构造；正例——把 guard 限制在独立函数内（`read_l2`/`write_static`/`write_local`），函数外调用；if 块内 guard（块结束→guard 死）后调用放行（若语法允许）。
/// 未实现：SL-2 强制（已知缺口 P-384）、SL-6 重入、call_once/once_get、ISR/CS、blocking-effect、#[no_alloc]。不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_sl3_guard_no_call() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = spin_new(0u64)\nfn hold() i64 {\n    let g = spin_lock(&*L)\n    return 0i64\n}\n";
    let bad_cases: &[(&str, &str, &str)] = &[
        (
            "gl04c_m1_sl3_call.man",
            "fn main() i64 {\n    let g = spin_lock(&*L)\n    let r: i64 = hold()\n    return r\n}\n",
            "hold",
        ),
        (
            "gl04c_m1_sl3_nested_lock.man",
            "fn main() i64 {\n    let g = spin_lock(&*L)\n    let g2 = spin_lock(&*L)\n    return 0i64\n}\n",
            "spin_lock",
        ),
        (
            "gl04c_m1_sl3_alloc.man",
            "fn main() i64 {\n    let g = spin_lock(&*L)\n    let b: Box<i64> = box_new(1i64)\n    return 0i64\n}\n",
            "box_new",
        ),
        (
            "gl04c_m1_sl3_spin_new.man",
            "fn main() i64 {\n    let g = spin_lock(&*L)\n    let x: SpinLock<u64> = spin_new(0u64)\n    return 0i64\n}\n",
            "spin_new",
        ),
    ];
    for (name, body, _needle) in bad_cases {
        let bad = source(name, &format!("{hdr}{body}"));
        let (ok, stderr) = compile(&["--check"], &bad);
        assert!(!ok, "{name} 应被 SL-3 拒绝");
        assert!(
            stderr.contains("E-UNSUPPORTED") && stderr.contains("SL-3"),
            "{name} 应报 E-UNSUPPORTED（SL-3）：{stderr}"
        );
    }
    // 正例：guard 限制在独立函数内（调用在 guard 作用域外）；if 块内 guard（块结束→恢复）
    let ok_src = format!(
        "{hdr}fn use_in_block() i64 {{\n    if true {{\n        let g = spin_lock(&*L)\n        let v: u64 = *g\n        if v != 0u64 {{ return 1i64 }}\n    }}\n    let r: i64 = hold()\n    return r\n}}\nfn main() i64 {{\n    let r: i64 = use_in_block()\n    return r\n}}\n"
    );
    let src = source("gl04c_m1_sl3_ok.man", &ok_src);
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(
        ok,
        "SL-3 正例（guard 限于函数/if 块内，块外调用）应可 --run：{stderr}"
    );
}

// ---------------------------------------------------------------- GL-04c M1（B14-R20；task-147）：guard 循环体作用域（while/for 每轮 acquire→release 不死锁）+ SL-6 重入由 SL-3 覆盖（guard 存活期调用/递归被拒）
/// GL-04c M1（B14-R20；task-147；**test-only**）：
/// **guard 作用域 = 所在块**：`while`/`for` 循环体内 `let g = spin_lock(&*L)` → 每轮结束（块退出）guard drop→release；下一轮重新 acquire 不死锁。实测 while 3 轮 exit 0；for 3 轮 acc=3（assert）。
/// **SL-6（静态重入）/递归**：guard 存活期内任何调用（含递归 `rec(n-1)`、`hold()`）被 SL-3 拒绝 → E-UNSUPPORTED「SpinGuard 存活期间禁止调用（SL-3…）」；SL-3 的「guard 内禁调用」使 guard 存活期无法再次 spin_lock（嵌套/重入/递归均在编译期拒绝）→ SL-6 在当前模型下由 SL-3 覆盖（直接重入见 gl04c_m1_sl3_guard_no_call 嵌套 spin_lock 负例；递归见本测试）。
/// 未实现/缺口：SL-2 强制（P-384 已知缺口）；call_once/once_get；ISR/CS；blocking-effect；#[no_alloc]。不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_guard_loop_scope_and_sl6() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = spin_new(0u64)\n";
    let loop_src = format!(
        "{hdr}fn loops() i64 {{\n    let mut i: i64 = 0i64\n    while i < 3i64 {{\n        let g = spin_lock(&*L)\n        let v: u64 = *g\n        if v != 0u64 {{ return 1i64 }}\n        i = i + 1i64\n    }}\n    let mut acc: i64 = 0i64\n    for k in 0i64..3i64 {{\n        let g = spin_lock(&*L)\n        let v: u64 = *g\n        acc = acc + v as i64 + 1i64\n    }}\n    if acc != 3i64 {{ return 2i64 }}\n    return 0i64\n}}\nfn main() i64 {{\n    return loops()\n}}\n"
    );
    let src = source("gl04c_m1_guard_loop_scope.man", &loop_src);
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(
        ok,
        "while/for 每轮 guard acquire→release 应可 --run（exit 0，不死锁）：{stderr}"
    );

    // SL-6：递归调用在 guard 存活期内 → 被 SL-3 拒
    let rec = source(
        "gl04c_m1_sl6_recursion.man",
        &format!(
            "{hdr}fn rec(n: i64) i64 {{\n    let g = spin_lock(&*L)\n    if n > 0i64 {{ return rec(n - 1i64) }}\n    return 0i64\n}}\nfn main() i64 {{\n    return rec(2i64)\n}}\n"
        ),
    );
    let (ok, stderr) = compile(&["--check"], &rec);
    assert!(!ok, "guard 存活期递归调用应被 SL-3 拒（SL-6 覆盖）");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("SL-3"),
        "递归应报 E-UNSUPPORTED（SL-3）：{stderr}"
    );
    // guard 存活期在 if 块内调用 hold() → 被 SL-3 拒（guard 跨嵌套块存活）
    let nested = source(
        "gl04c_m1_sl6_nested_if_call.man",
        &format!(
            "{hdr}fn hold() i64 {{\n    let g = spin_lock(&*L)\n    return 0i64\n}}\nfn main() i64 {{\n    let g = spin_lock(&*L)\n    if true {{\n        let r: i64 = hold()\n        if r != 0i64 {{ return 1i64 }}\n    }}\n    return 0i64\n}}\n"
        ),
    );
    let (ok, stderr) = compile(&["--check"], &nested);
    assert!(!ok, "guard 存活期跨 if 块调用 hold() 应被 SL-3 拒");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("SL-3"),
        "嵌套块调用应报 E-UNSUPPORTED（SL-3）：{stderr}"
    );
}

// ---------------------------------------------------------------- GL-04c M1（B14-R24 第八刀；task-147）：`call_once(&ONCE, init) -> T`（init 须直接函数项；state acquire→Done? 读 payload : call init→store payload→release Done；标量 T 切片）
/// GL-04c M1 第八刀（B14-R24；task-147；**call_once 第一版（标量 T）**）：
/// `call_once(&*O, init)` → T：state acquire load → Done(2)? 读 payload : `call init()` → store payload → release store Done；IR 有 `load atomic i32 acquire` / `call i64 @l.init()` / `store atomic i32 2 release` / `phi i64`。
/// **runs-once 验证**：`static mut CALLS: AtomicU64 = 0`；`init` 用 `atomic_fetch_add_u64(CALLS, 1, 4)` 计数（old+1）；`call_once` 两次 → a=1、b=1；`read_calls()` → 1（init 仅跑一次；第二次走 Done 读 payload）。`--run` exit 0。R27 起 init 内 spin_lock 被 OC-2/OC-3 拒，故改用原子计数。
/// 本地 `Once<u64>`：`call_once(&o, init)` 可。
/// 拒绝：`call_once(O, init)` / `call_once(&O, init)`（E-UNSUPPORTED：需 `&Once<T>`，static 用 `&*ONCE`）；`let f = init; call_once(&*O, f)`（init 须直接函数项；E-UNSUPPORTED）；`call_once(&*O, 5u64)`；`call_once(&*O)`（E-CALL-ARITY）；`fn bad(x: i64) u64` 签名不符（E-TYPE-MISMATCH `fn() -> u64`）。
/// 未做：`once_get`（缺 Option 语言类型）；聚合 T 的 call_once（下一刀）；`#[blocking]`/`#[no_alloc]` 的 init 约束、ISR/CS、OC-1..7 完整规则；extern init 负例未测（`is_decl` 分支已实现）。
/// 不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_call_once() {
    let ok_src = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
static O: Once<u64> = once_new()
static mut CALLS: AtomicU64 = 0
fn init() u64 {
    unsafe {
        let old: u64 = atomic_fetch_add_u64(CALLS, 1u64, 4u32)
        return old + 1u64
    }
}
fn read_calls() u64 {
    unsafe {
        return atomic_load_u64(CALLS, 0u32)
    }
}
fn main() i64 {
    let a: u64 = call_once(&*O, init)
    let b: u64 = call_once(&*O, init)
    let n: u64 = read_calls()
    if a != 1u64 { return 1i64 }
    if b != 1u64 { return 2i64 }
    if n != 1u64 { return 3i64 }
    return 0i64
}
"#;
    let src = source("gl04c_m1_call_once.man", ok_src);
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "call_once(&*O, init) 应可 --check：{stderr}");
    let (ok, ir) = compile_stdout(&["--emit-ir"], &src);
    assert!(ok, "--emit-ir 应成功：{ir}");
    assert!(
        ir.contains("load atomic i32, ptr") && ir.contains("acquire"),
        "call_once 应发 state acquire load：{ir}"
    );
    assert!(
        ir.contains("store atomic i32 2, ptr") && ir.contains("release"),
        "call_once 应发 Done(2) release store：{ir}"
    );
    assert!(
        ir.contains("call i64 @l.init()") && ir.contains("phi i64"),
        "call_once 应 call init + phi 汇合：{ir}"
    );
    assert!(
        ir.contains("cmpxchg ptr") && ir.contains("i32 0, i32 1 acq_rel acquire"),
        "call_once OC-2 状态机应有 CAS 0→1（InProgress 唯一赢家）：{ir}"
    );
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(
        ok,
        "call_once 应可 --run（init 仅跑一次：a=1/b=1/peek=1；exit 0）：{stderr}"
    );

    // 本地 Once<u64>：call_once(&o, init)
    let local_src = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn init() u64 {
    return 7u64
}
fn main() i64 {
    let o: Once<u64> = once_new()
    let a: u64 = call_once(&o, init)
    if a != 7u64 { return 1i64 }
    return 0i64
}
"#;
    let lsrc = source("gl04c_m1_call_once_local.man", local_src);
    let (ok, stderr) = compile(&["--run"], &lsrc);
    assert!(
        ok,
        "本地 call_once(&o, init) 应可 --run（7，exit 0）：{stderr}"
    );

    // 拒绝：错误 once 实参 / 非直接函数项 / 非函数 / arity / 签名
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic O: Once<u64> = once_new()\nfn init() u64 {\n    return 7u64\n}\n";
    let bad_cases: &[(&str, &str, &str)] = &[
        (
            "gl04c_m1_call_once_noref.man",
            "fn main() i64 {\n    let a: u64 = call_once(O, init)\n    return 0i64\n}\n",
            "&Once<T>",
        ),
        (
            "gl04c_m1_call_once_amp_static.man",
            "fn main() i64 {\n    let a: u64 = call_once(&O, init)\n    return 0i64\n}\n",
            "&Once<T>",
        ),
        (
            "gl04c_m1_call_once_var.man",
            "fn main() i64 {\n    let f = init\n    let a: u64 = call_once(&*O, f)\n    return 0i64\n}\n",
            "直接函数项",
        ),
        (
            "gl04c_m1_call_once_nonfn.man",
            "fn main() i64 {\n    let a: u64 = call_once(&*O, 5u64)\n    return 0i64\n}\n",
            "直接函数项",
        ),
        (
            "gl04c_m1_call_once_arity.man",
            "fn main() i64 {\n    let a: u64 = call_once(&*O)\n    return 0i64\n}\n",
            "E-CALL-ARITY",
        ),
        (
            "gl04c_m1_call_once_bad_sig.man",
            "fn bad(x: i64) u64 {\n    return 7u64\n}\nfn main() i64 {\n    let a: u64 = call_once(&*O, bad)\n    return 0i64\n}\n",
            "fn() -> u64",
        ),
    ];
    for (name, body, needle) in bad_cases {
        let bad = source(name, &format!("{hdr}{body}"));
        let (ok, stderr) = compile(&["--check"], &bad);
        assert!(!ok, "{name} 应拒");
        assert!(stderr.contains(needle), "{name} 应含 `{needle}`：{stderr}");
    }
    // init 不能是 #[blocking]；extern 声明函数拒（S1 !is_decl）；guard 存活期 call_once 被 SL-3 拒
    let blocking = source(
        "gl04c_m1_call_once_blocking_init.man",
        &format!("{hdr}#[blocking]\nfn init_b() u64 {{\n    return 7u64\n}}\nfn main() i64 {{\n    let a: u64 = call_once(&*O, init_b)\n    return 0i64\n}}\n"),
    );
    let (ok, stderr) = compile(&["--check"], &blocking);
    assert!(!ok, "init 为 #[blocking] 应拒");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("#[blocking]"),
        "blocking init 应报 E-UNSUPPORTED（#[blocking]）：{stderr}"
    );
    let ext = source(
        "gl04c_m1_call_once_extern_init.man",
        &format!("{hdr}extern \"C\" fn ext_init() u64\nfn main() i64 {{\n    let a: u64 = call_once(&*O, ext_init)\n    return 0i64\n}}\n"),
    );
    let (ok, stderr) = compile(&["--check"], &ext);
    assert!(!ok, "extern 声明函数 init 应拒");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("extern"),
        "extern init 应报 E-UNSUPPORTED（extern）：{stderr}"
    );
    let guard_call = source(
        "gl04c_m1_call_once_in_guard.man",
        &format!("{hdr}static L: SpinLock<u64> = spin_new(0u64)\nfn main() i64 {{\n    let g = spin_lock(&*L)\n    let a: u64 = call_once(&*O, init)\n    let v: u64 = *g\n    return v as i64\n}}\n"),
    );
    let (ok, stderr) = compile(&["--check"], &guard_call);
    assert!(!ok, "guard 存活期 call_once 应被 SL-3 拒");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("SL-3"),
        "guard 内 call_once 应报 E-UNSUPPORTED（SL-3）：{stderr}"
    );
}

// ---------------------------------------------------------------- GL-04c M1（B14-R26 第十刀；task-147）：`call_once` 聚合 T（tuple/struct）——`fence acquire` + 普通 payload load；调用两次结果一致
/// GL-04c M1 第十刀（B14-R26；task-147）：**call_once 聚合 T**（解除标量切片限制）：
/// 标量 T（Int/Bool/Char）：payload 读 `load atomic T acquire`（原路径，见 gl04c_m1_call_once）；
/// 聚合 T（tuple/struct 等）：`fence acquire` + 普通 `load <T>`（LLVM 原子 load 不支持聚合；等价 acquire 语义）——`phi` 汇合。
/// 实测：`static O: Once<(i64,i64)> = once_new()`；`call_once(&*O, init)` 两次 → t=(3,4)、u=(3,4)（assert）→ `--run` 4 O 级 exit 0；`Once<Pt>` struct 同；IR 含 `fence acquire`、`phi { i64, i64 }`。
/// 未做：init 调用图效果（OC-2/3）；once_get（缺 Option）；ISR/CS；`#[blocking]`/extern init 已拒（R25）；不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_call_once_aggregate() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct Pt {\n    x: i64,\n    y: i64\n}\n";
    let tuple_src = format!(
        "{hdr}static O: Once<(i64, i64)> = once_new()\nfn init() (i64, i64) {{\n    return (3i64, 4i64)\n}}\nfn main() i64 {{\n    let t: (i64, i64) = call_once(&*O, init)\n    let u: (i64, i64) = call_once(&*O, init)\n    if t.0 != 3i64 {{ return 1i64 }}\n    if t.1 != 4i64 {{ return 2i64 }}\n    if u.0 != 3i64 {{ return 3i64 }}\n    if u.1 != 4i64 {{ return 4i64 }}\n    return 0i64\n}}\n"
    );
    let src = source("gl04c_m1_call_once_tuple.man", &tuple_src);
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "聚合 T（tuple）call_once 应可 --check：{stderr}");
    let (ok, ir) = compile_stdout(&["--emit-ir"], &src);
    assert!(ok, "--emit-ir 应成功：{ir}");
    assert!(
        ir.contains("fence acquire") && ir.contains("phi { i64, i64 }"),
        "聚合 T 应发 fence acquire + phi {{ i64, i64 }}：{ir}"
    );
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(
        ok,
        "tuple call_once 两次应 --run（3,4 / 3,4；exit 0）：{stderr}"
    );

    let struct_src = format!(
        "{hdr}static O: Once<Pt> = once_new()\nfn init() Pt {{\n    return Pt(3i64, 4i64)\n}}\nfn main() i64 {{\n    let p: Pt = call_once(&*O, init)\n    let q: Pt = call_once(&*O, init)\n    if p.x != 3i64 {{ return 1i64 }}\n    if p.y != 4i64 {{ return 2i64 }}\n    if q.x != 3i64 {{ return 3i64 }}\n    if q.y != 4i64 {{ return 4i64 }}\n    return 0i64\n}}\n"
    );
    let ssrc = source("gl04c_m1_call_once_struct.man", &struct_src);
    let (ok, stderr) = compile(&["--run"], &ssrc);
    assert!(
        ok,
        "struct call_once 两次应 --run（Pt(3,4) / Pt(3,4)；exit 0）：{stderr}"
    );
}

// ---------------------------------------------------------------- GL-04c M1（B14-R27 第十一刀；task-147）：`call_once` init 调用图效果（OC-2/OC-3）——禁 spin_lock/call_once/alloc/print/blocking/CS/间接/外部/static mut；纯 helper 允许
/// GL-04c M1 第十一刀（B14-R27；task-147）：**init 调用图效果检查（OC-2/OC-3）**实现于 `l-mir/verify.rs`：
/// 对每个 `Rvalue::CallOnce { init }` 站点，复用 ISR 效果事实检查 init **直接调用图**：禁 `spin_lock`/`call_once`/print/format/分配内建（Rvalue allowlist 外一律视为副作用）、分配/释放（alloc/free/Drop 堆类型）、`#[blocking]`/阻塞、临界区、间接调用/闭包/fn 指针/dyn、未知外部/库函数/extern、`static mut`/非原子可变静态；`static mut AtomicU64` 原子允许（仅 README/OC：可读 immutable static/原子）。
/// 正例：`init → helper → helper2`（纯计算）→ `call_once` 得 7，`--run` exit 0。
/// 负例（均 `E-UNSUPPORTED`「init `init` 违反 OC-2/OC-3 效果约束」）：helper 内 `spin_lock`；helper 内 `box_new`；helper 为 `#[blocking]`；`init→helper→helper2`（传递 `spin_lock`）；helper 内 `call_once`（重入禁）；**R32 补**：helper 内 `format`；helper 内 `print`；helper 读 `static mut`（`*COUNT`）；helper 经 fn 指针间接调用（`let f = h2; f()`）。
/// 正例（R32）：init 读 immutable static（`static K: u64 = 5u64; return *K`）→ 5、`--run` exit 0（OC-3 允许只读 immutable static）。
/// 另：`drop_glue_allocs` 把 SpinLock/Once/SpinGuard 视为不分配（drop 为空/release；不计 alloc 效果）。
/// 未做：CS 单独负例未测（分类在 `critical_section_usage`）；once_get（缺 Option）；ISR/CS；不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_call_once_init_effects() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic O: Once<u64> = once_new()\nstatic L: SpinLock<u64> = spin_new(0u64)\n";
    // 正例：纯 helper 链
    let ok_src = format!(
        "{hdr}fn helper2() u64 {{\n    return 3u64\n}}\nfn helper() u64 {{\n    return helper2() + 4u64\n}}\nfn init() u64 {{\n    return helper()\n}}\nfn main() i64 {{\n    let a: u64 = call_once(&*O, init)\n    if a != 7u64 {{ return 1i64 }}\n    return 0i64\n}}\n"
    );
    let src = source("gl04c_m1_call_once_init_effects_ok.man", &ok_src);
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(ok, "init→纯 helper 链应可 --run（7，exit 0）：{stderr}");

    // 正例（R32）：init 读 immutable static（OC-3 允许）→ a=5，--run exit 0
    let imm_src = format!(
        "{hdr}static K: u64 = 5u64\nfn init() u64 {{\n    return *K\n}}\nfn main() i64 {{\n    let a: u64 = call_once(&*O, init)\n    if a != 5u64 {{ return 1i64 }}\n    return 0i64\n}}\n"
    );
    let imm = source("gl04c_m1_call_once_init_effects_imm_static.man", &imm_src);
    let (ok, stderr) = compile(&["--run"], &imm);
    assert!(
        ok,
        "init 读 immutable static（*K=5）应可 --run（exit 0）：{stderr}"
    );

    let bad_cases: &[(&str, &str)] = &[
        (
            "gl04c_m1_init_effect_spin.man",
            "fn helper() u64 {\n    let g = spin_lock(&*L)\n    let v: u64 = *g\n    return v\n}\nfn init() u64 {\n    return helper()\n}\nfn main() i64 {\n    let a: u64 = call_once(&*O, init)\n    return 0i64\n}\n",
        ),
        (
            "gl04c_m1_init_effect_alloc.man",
            "fn helper() u64 {\n    let b: Box<i64> = box_new(7i64)\n    return box_take(b) as u64\n}\nfn init() u64 {\n    return helper()\n}\nfn main() i64 {\n    let a: u64 = call_once(&*O, init)\n    return 0i64\n}\n",
        ),
        (
            "gl04c_m1_init_effect_blocking.man",
            "#[blocking]\nfn helper() u64 {\n    return 7u64\n}\nfn init() u64 {\n    return helper()\n}\nfn main() i64 {\n    let a: u64 = call_once(&*O, init)\n    return 0i64\n}\n",
        ),
        (
            "gl04c_m1_init_effect_transitive.man",
            "fn helper2() u64 {\n    let g = spin_lock(&*L)\n    let v: u64 = *g\n    return v\n}\nfn helper() u64 {\n    return helper2()\n}\nfn init() u64 {\n    return helper()\n}\nfn main() i64 {\n    let a: u64 = call_once(&*O, init)\n    return 0i64\n}\n",
        ),
        (
            "gl04c_m1_init_effect_reentry.man",
            "fn helper() u64 {\n    let x: u64 = call_once(&*O, init2)\n    return x\n}\nfn init2() u64 {\n    return 9u64\n}\nfn init() u64 {\n    return helper()\n}\nfn main() i64 {\n    let a: u64 = call_once(&*O, init)\n    return 0i64\n}\n",
        ),
        // R32（B14）：print / format / static mut / 间接调用（fn 指针）——OC-3 分类补测
        (
            "gl04c_m1_init_effect_format.man",
            "fn helper() u64 {\n    let x: i64 = 3i64\n    let s: String = format(\"x=@x\")\n    let n: usize = string_len(s)\n    return n as u64\n}\nfn init() u64 {\n    return helper()\n}\nfn main() i64 {\n    let a: u64 = call_once(&*O, init)\n    return 0i64\n}\n",
        ),
        (
            "gl04c_m1_init_effect_print.man",
            "fn helper() u64 {\n    let x: i64 = 3i64\n    print(\"x=@x\")\n    return 7u64\n}\nfn init() u64 {\n    return helper()\n}\nfn main() i64 {\n    let a: u64 = call_once(&*O, init)\n    return 0i64\n}\n",
        ),
        (
            "gl04c_m1_init_effect_static_mut.man",
            "static mut COUNT: u64 = 0u64\nfn helper() u64 {\n    unsafe {\n        return *COUNT\n    }\n}\nfn init() u64 {\n    return helper()\n}\nfn main() i64 {\n    let a: u64 = call_once(&*O, init)\n    return 0i64\n}\n",
        ),
        (
            "gl04c_m1_init_effect_indirect.man",
            "fn h2() u64 {\n    return 7u64\n}\nfn helper() u64 {\n    let f = h2\n    return f()\n}\nfn init() u64 {\n    return helper()\n}\nfn main() i64 {\n    let a: u64 = call_once(&*O, init)\n    return 0i64\n}\n",
        ),
    ];
    for (name, body) in bad_cases {
        let bad = source(name, &format!("{hdr}{body}"));
        let (ok, stderr) = compile(&["--check"], &bad);
        assert!(!ok, "{name} 应被 OC-2/OC-3 拒");
        assert!(
            stderr.contains("E-UNSUPPORTED") && stderr.contains("OC-2/OC-3"),
            "{name} 应报 E-UNSUPPORTED（OC-2/OC-3）：{stderr}"
        );
    }
}

// ---------------------------------------------------------------- GL-04c M1（B14-R28 第十二刀；task-147）：ISR 调用图禁 `spin_lock` / `call_once`（SL-5 / OC-4；blocking-effect）
/// GL-04c M1 第十二刀（B14-R28；task-147）：**ISR 禁拿 SpinLock / 调 call_once（SL-5/OC-4）**——`l-mir/verify.rs` 新 `lock_once_usage`（直接 `SpinAcquire`/`CallOnce` + 沿 `Callee::Fn` 调用图不动点）；`IsrFacts.lock_once`；`check_isr_context` 命中 → **`E-ISR-BLOCKING`**「handler（或它调用的函数）调用 `spin_lock`/`call_once`（blocking-effect；SL-5/OC-4）」。
/// 负例：ISR 直接 `spin_lock(&*L)`；ISR 经 helper；ISR `call_once(&*O, init)` → 均 E-ISR-BLOCKING。
/// 正例：ISR 仅用 `static mut TICKS: AtomicU64` + `atomic_fetch_add_u64`（带 `#[unsafe(reason = "...")]`）→ `--check` 通过（既有 ISR 原子共享合法；ISR-9 理由须写）。
/// 未做：`once_get`（缺 Option；OC-4 说 ISR 仅 once_get 允许——待实现）；CS 内禁 spin_lock/call_once（SYN 侧未接）；ISR 间接调用已由既有 `E-ISR-INDIRECT` 覆盖。
/// 不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_isr_sl5_oc4() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = spin_new(0u64)\nstatic O: Once<u64> = once_new()\nfn init() u64 {\n    return 7u64\n}\n";
    let bad_cases: &[(&str, &str, &str)] = &[
        (
            "gl04c_m1_isr_spin_lock.man",
            "#[interrupt(0)]\nfn h() {\n    let g = spin_lock(&*L)\n    let v: u64 = *g\n    let _ = v\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "spin_lock",
        ),
        (
            "gl04c_m1_isr_spin_helper.man",
            "fn helper() u64 {\n    let g = spin_lock(&*L)\n    let v: u64 = *g\n    return v\n}\n#[interrupt(0)]\nfn h() {\n    let _ = helper()\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "spin_lock",
        ),
        (
            "gl04c_m1_isr_call_once.man",
            "#[interrupt(0)]\nfn h() {\n    let a: u64 = call_once(&*O, init)\n    let _ = a\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "call_once",
        ),
    ];
    for (name, body, what) in bad_cases {
        let bad = source(name, &format!("{hdr}{body}"));
        let (ok, stderr) = compile(&["--check"], &bad);
        assert!(!ok, "{name} 应被 SL-5/OC-4 拒");
        assert!(
            stderr.contains("E-ISR-BLOCKING")
                && stderr.contains("SL-5/OC-4")
                && stderr.contains(what),
            "{name} 应报 E-ISR-BLOCKING（SL-5/OC-4；{what}）：{stderr}"
        );
    }
    // 正例：ISR 仅用原子（带 unsafe reason）→ 通过
    let ok_src = format!(
        "{hdr}static mut TICKS: AtomicU64 = 0\n#[interrupt(0)]\n#[unsafe(reason = \"单核；仅本 handler 修改 TICKS\")]\nfn h() {{\n    unsafe {{\n        let _ = atomic_fetch_add_u64(TICKS, 1u64, 4u32)\n    }}\n}}\nfn main() i64 {{\n    return 0i64\n}}\n"
    );
    let ok_src = source("gl04c_m1_isr_atomic_ok.man", &ok_src);
    let (ok, stderr) = compile(&["--check"], &ok_src);
    assert!(ok, "ISR 仅用原子 + unsafe reason 应 --check 通过：{stderr}");
}

// ---------------------------------------------------------------- GL-04c M1（B14-R30 第十四刀；task-147）：CS↔SpinLock 不嵌套（SL-6/OC-4）——CS 令牌存活期禁 spin_lock/call_once；guard 存活期禁 critical_section_enter（SL-3）
/// GL-04c M1 第十四刀（B14-R30；task-147）：**CriticalSection ↔ SpinLock 不嵌套**——
/// checker 新 `cs_depth`：`let cs: CriticalSection = critical_section_enter()` → CS 令牌存活到所在块结束；`Call` 中 `Callee::SpinLock | Callee::CallOnce` 且 `cs_depth>0` → **E-UNSUPPORTED**「CriticalSection 令牌存活期间禁止 `spin_lock`/`call_once`（CS↔SpinLock 不嵌套；SL-6/OC-4）」；`check_block` 保存/恢复 `cs_depth`；`check_fn` 重置。
/// 反方向：guard 存活期 `critical_section_enter()` 已由 SL-3（guard 内禁调用）拒。
/// 负例：CS 内 `spin_lock(&*L)`；CS 内 `call_once(&*O, init)`；guard 后 `critical_section_enter()`（SL-3）。
/// 正例：CS 单独（`let cs; let _ = cs`）通过；`if` 块内 CS（块结束→cs_depth 恢复）后 `spin_lock(&*L)` 放行（仅 `--check`；`critical_section_enter` 在 host `--run` 会执行 cli→host 不适用）。
/// 未做：CS 令牌移动/转交 helper 期间（只按绑定作用域计，保守）；CS 内 alloc/blocking 由既有 `critical_section_effects` 管；ISR 内 CS 由既有 E-ISR-CS 管；once_get（缺 Option）；不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_cs_spinlock_nesting() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = spin_new(0u64)\nstatic O: Once<u64> = once_new()\nfn init() u64 {\n    return 7u64\n}\n";
    let bad_cases: &[(&str, &str, &str)] = &[
        (
            "gl04c_m1_cs_then_spinlock.man",
            "fn main() i64 {\n    let cs: CriticalSection = critical_section_enter()\n    let g = spin_lock(&*L)\n    let v: u64 = *g\n    let _ = cs\n    let _ = v\n    return 0i64\n}\n",
            "SL-6/OC-4",
        ),
        (
            "gl04c_m1_cs_then_call_once.man",
            "fn main() i64 {\n    let cs: CriticalSection = critical_section_enter()\n    let a: u64 = call_once(&*O, init)\n    let _ = cs\n    let _ = a\n    return 0i64\n}\n",
            "SL-6/OC-4",
        ),
        (
            "gl04c_m1_guard_then_cs.man",
            "fn main() i64 {\n    let g = spin_lock(&*L)\n    let cs: CriticalSection = critical_section_enter()\n    let v: u64 = *g\n    let _ = cs\n    let _ = v\n    return 0i64\n}\n",
            "SL-3",
        ),
    ];
    for (name, body, needle) in bad_cases {
        let bad = source(name, &format!("{hdr}{body}"));
        let (ok, stderr) = compile(&["--check"], &bad);
        assert!(!ok, "{name} 应被 CS↔SpinLock 规则拒");
        assert!(
            stderr.contains("E-UNSUPPORTED") && stderr.contains(needle),
            "{name} 应报 E-UNSUPPORTED（{needle}）：{stderr}"
        );
        if *needle == "SL-6/OC-4" {
            assert!(
                stderr.contains("CriticalSection"),
                "{name} 应提示 CriticalSection：{stderr}"
            );
        }
    }
    // 正例：if 块内 CS（块结束 cs_depth 恢复）后 spin_lock 放行
    let ok_src = format!(
        "{hdr}fn main() i64 {{\n    if true {{\n        let cs: CriticalSection = critical_section_enter()\n        let _ = cs\n    }}\n    let g = spin_lock(&*L)\n    let v: u64 = *g\n    return v as i64\n}}\n"
    );
    let src = source("gl04c_m1_cs_block_then_spin.man", &ok_src);
    // 注：`critical_section_enter()` 在 host `--run` 会执行 cli/恢复 IF（内核/中断特性）→ host 运行不适用；此处仅 `--check`（作用域检查）。
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "if 块内 CS 结束后的 spin_lock 应可 --check：{stderr}");
}

// ---------------------------------------------------------------- GL-04c M1（B14-R31 第十五刀；task-147）：SL-3 收紧——禁 `&*g`/`&mut *g`（guard 引用逃逸）；早返回 guard drop→release 验证
/// GL-04c M1 第十五刀（B14-R31；task-147）：**SL-3 引用/指针逃逸禁**——checker `UnOp::Ref|RefMut` 若 `&*g`/`&mut *g`（`*g` 的基为 SpinGuard 本地）→ **E-UNSUPPORTED**「SL-3：不允许 `&*g` / `&mut *g`（SpinGuard 内仅 `*g` copy 读写；无引用/指针逃逸）」。
/// **早返回**：`fn hold() i64 { let g = spin_lock(&*L); let v: u64 = *g; if v == 0u64 { return 0i64 } return 1i64 }` 连续两次 → 早返回路径 guard drop→release，不死锁、`--run` exit 0。
/// 另记录：`drop(g)` 在 guard 存活期被 SL-3（guard 内禁调用）拒（保守）；`fn peek(g: &SpinGuard<u64>)` 参数 → 既有 E-UNSUPPORTED（L8c 泛型类型未实现；guard 不能按引用传参）；可 `let r: &u64 = &*g` 已禁。
/// 未做：once_get（缺 Option）；真竞争/多核/QEMU 实测；OC-5/6/7 单测；不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_sl3_guard_ref_escape_and_early_return() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic L: SpinLock<u64> = spin_new(0u64)\n";
    let bad_cases: &[(&str, &str)] = &[
        (
            "gl04c_m1_sl3_refg.man",
            "fn main() i64 {\n    let g = spin_lock(&*L)\n    let r: &u64 = &*g\n    let v: u64 = *r\n    let _ = v\n    return 0i64\n}\n",
        ),
        (
            "gl04c_m1_sl3_refmutg.man",
            "fn main() i64 {\n    let mut g = spin_lock(&*L)\n    let r: &mut u64 = &mut *g\n    let _ = r\n    return 0i64\n}\n",
        ),
        (
            "gl04c_m1_sl3_drop_g.man",
            "fn main() i64 {\n    let g = spin_lock(&*L)\n    drop(g)\n    let v: u64 = *g\n    return v as i64\n}\n",
        ),
    ];
    for (name, body) in bad_cases {
        let bad = source(name, &format!("{hdr}{body}"));
        let (ok, stderr) = compile(&["--check"], &bad);
        assert!(!ok, "{name} 应拒（SL-3）");
        assert!(
            stderr.contains("E-UNSUPPORTED") && stderr.contains("SL-3"),
            "{name} 应报 E-UNSUPPORTED（SL-3）：{stderr}"
        );
    }
    // 早返回：guard drop→release（两次获取不死锁）
    let ok_src = format!(
        "{hdr}fn hold() i64 {{\n    let g = spin_lock(&*L)\n    let v: u64 = *g\n    if v == 0u64 {{ return 0i64 }}\n    return 1i64\n}}\nfn main() i64 {{\n    let a: i64 = hold()\n    let b: i64 = hold()\n    if a != 0i64 {{ return 9i64 }}\n    if b != 0i64 {{ return 8i64 }}\n    return 0i64\n}}\n"
    );
    let src = source("gl04c_m1_early_return_release.man", &ok_src);
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(
        ok,
        "早返回路径 guard drop→release 应 --run（两次获取不死锁；exit 0）：{stderr}"
    );
}

// ---------------------------------------------------------------- GL-04c M1（B14-R33 第十七刀；task-147）：`once_get(&ONCE) -> Option<T>`（非阻塞；OC-2/OC-4）
/// GL-04c M1 第十七刀（B14-R33；task-147）：**`once_get(&ONCE) -> Option<T>`**（OC-2「once_get 非阻塞 Option<T>」；OC-4「ISR 仅 once_get 允许」）：
/// HIR `Callee::OnceGet`（resolve `once_get`）；checker：1 参数 `&Once<T>`（同 call_once 借用规则；`&O` 是 `&*const Once<T>` → E-UNSUPPORTED）；返回 `Option<T>`（`option_ty_for`：按名复用 resolver 的 `Option<T>` 同一 TyId，缺则同形 `Some(T)/None` 定义）；guard 存活期被 SL-3 拒（调用）；CS 内允许；init 调用图内被 OC-2/OC-3 拒（不在 allowlist）；ISR 允许（`lock_once_usage` 不含 OnceGet → 无 E-ISR-BLOCKING）。
/// MIR `Rvalue::OnceGet { once, ty }`（lower/dce/print/verify/borrow/move 全 arm）；emit：state `load atomic i32 acquire` → Done(2)? → `Some(payload)`（标量 `load atomic acquire` / 聚合 `fence acquire`+load）+ tag=SomeIdx：否则 `None`（tag=NoneIdx）；Option<T> 在 entry alloca 槽按 Aggregate 约定写 tag@0 / payload@offset；赋值按聚合整体搬运。
/// 实测：`let o: Option<u64> = once_get(&*O)` 在 `call_once` 前 → None（match → 0），`call_once` 后 → Some(7)；4 O 级 exit 0；inline `match once_get(&*O)` 与 local `Once` 同。ISR 内 once_get 通过。负例：init 内 once_get（OC-2/OC-3）；`once_get(&O)`；guard 内 once_get（SL-3）。
/// 未做：真竞争/多核/QEMU 实测；聚合 T 的 once_get 未单测（emit 有 fence+load 分支；标量已测）；不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_once_get() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic O: Once<u64> = once_new()\nstatic O2: Once<u64> = once_new()\nstatic L: SpinLock<u64> = spin_new(0u64)\nfn init() u64 {\n    return 7u64\n}\n";
    // 正例 1：注解 Option<u64>；call_once 前 None、后 Some(7)
    let ok_src = format!(
        "{hdr}fn main() i64 {{\n    let o: Option<u64> = once_get(&*O)\n    let v: u64 = match o {{\n        Option::Some(x) => x,\n        Option::None => 0u64,\n    }}\n    if v != 0u64 {{ return 1i64 }}\n    let a: u64 = call_once(&*O, init)\n    let o2: Option<u64> = once_get(&*O)\n    let v2: u64 = match o2 {{\n        Option::Some(x) => x,\n        Option::None => 0u64,\n    }}\n    if v2 != 7u64 {{ return 2i64 }}\n    if a != 7u64 {{ return 3i64 }}\n    return 0i64\n}}\n"
    );
    let src = source("gl04c_m1_once_get_basic.man", &ok_src);
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(
        ok,
        "once_get 前 None / 后 Some(7) 应 --run（exit 0）：{stderr}"
    );
    let (ok, ir) = compile_stdout(&["--emit-ir"], &src);
    assert!(ok, "once_get --emit-ir 应成功：{ir}");
    assert!(
        ir.contains("icmp eq i32") && ir.contains("load atomic i64"),
        "once_get 应含 state 比较与 payload atomic load：{ir}"
    );

    // 正例 2：inline match once_get(&*O)（call_once 后）
    let inl = format!(
        "{hdr}fn main() i64 {{\n    let a: u64 = call_once(&*O, init)\n    let v: u64 = match once_get(&*O) {{\n        Option::Some(x) => x,\n        Option::None => 0u64,\n    }}\n    if v != 7u64 {{ return 1i64 }}\n    if a != 7u64 {{ return 2i64 }}\n    return 0i64\n}}\n"
    );
    let inl_src = source("gl04c_m1_once_get_inline.man", &inl);
    let (ok, stderr) = compile(&["--run"], &inl_src);
    assert!(ok, "inline match once_get 应 --run（exit 0）：{stderr}");

    // 正例 3：local Once；call_once 前 None(99)、后 Some(7)
    let loc = format!(
        "{hdr}fn main() i64 {{\n    let o: Once<u64> = once_new()\n    let v: u64 = match once_get(&o) {{\n        Option::Some(x) => x,\n        Option::None => 99u64,\n    }}\n    if v != 99u64 {{ return 1i64 }}\n    let a: u64 = call_once(&o, init)\n    let v2: u64 = match once_get(&o) {{\n        Option::Some(x) => x,\n        Option::None => 0u64,\n    }}\n    if v2 != 7u64 {{ return 2i64 }}\n    if a != 7u64 {{ return 3i64 }}\n    return 0i64\n}}\n"
    );
    let loc_src = source("gl04c_m1_once_get_local.man", &loc);
    let (ok, stderr) = compile(&["--run"], &loc_src);
    assert!(ok, "local Once once_get 应 --run（exit 0）：{stderr}");

    // 正例 4：ISR 内 once_get 允许（OC-4：ISR 仅 once_get）
    let isr = format!(
        "{hdr}#[interrupt(0)]\nfn h() {{\n    let v: u64 = match once_get(&*O) {{\n        Option::Some(x) => x,\n        Option::None => 0u64,\n    }}\n    let _ = v\n}}\nfn main() i64 {{\n    return 0i64\n}}\n"
    );
    let isr_src = source("gl04c_m1_once_get_isr_ok.man", &isr);
    let (ok, stderr) = compile(&["--check"], &isr_src);
    assert!(ok, "ISR 内 once_get 应允许（OC-4）：{stderr}");

    // 正例 5：CS 令牌存活期 once_get 允许（非 blocking-effect；SL-6 只禁 spin_lock/call_once）
    let cs = format!(
        "{hdr}fn main() i64 {{\n    let cs: CriticalSection = critical_section_enter()\n    let o: Option<u64> = once_get(&*O)\n    let _ = cs\n    let _ = o\n    return 0i64\n}}\n"
    );
    let cs_src = source("gl04c_m1_once_get_cs_ok.man", &cs);
    let (ok, stderr) = compile(&["--check"], &cs_src);
    assert!(ok, "CS 内 once_get 应允许：{stderr}");

    // 负例 1：init 内 once_get → OC-2/OC-3 拒
    let bad1 = format!(
        "{hdr}fn init2() u64 {{\n    let v: u64 = match once_get(&*O2) {{\n        Option::Some(x) => x,\n        Option::None => 0u64,\n    }}\n    return v\n}}\nfn main() i64 {{\n    let a: u64 = call_once(&*O, init2)\n    return 0i64\n}}\n"
    );
    let b1 = source("gl04c_m1_once_get_in_init.man", &bad1);
    let (ok, stderr) = compile(&["--check"], &b1);
    assert!(
        !ok && stderr.contains("E-UNSUPPORTED") && stderr.contains("OC-2/OC-3"),
        "init 内 once_get 应被 OC-2/OC-3 拒：{stderr}"
    );

    // 负例 2：once_get(&O)（非 &*ONCE）→ E-UNSUPPORTED
    let bad2 = format!("{hdr}fn main() i64 {{\n    let o: Option<u64> = once_get(&O)\n    let _ = o\n    return 0i64\n}}\n");
    let b2 = source("gl04c_m1_once_get_addr.man", &bad2);
    let (ok, stderr) = compile(&["--check"], &b2);
    assert!(
        !ok && stderr.contains("E-UNSUPPORTED") && stderr.contains("once_get"),
        "once_get(&O) 应被拒：{stderr}"
    );

    // 负例 3：guard 内 once_get → SL-3
    let bad3 = format!("{hdr}fn main() i64 {{\n    let g = spin_lock(&*L)\n    let o: Option<u64> = once_get(&*O)\n    let v: u64 = *g\n    let _ = o\n    let _ = v\n    return 0i64\n}}\n");
    let b3 = source("gl04c_m1_once_get_in_guard.man", &bad3);
    let (ok, stderr) = compile(&["--check"], &b3);
    assert!(
        !ok && stderr.contains("E-UNSUPPORTED") && stderr.contains("SL-3"),
        "guard 内 once_get 应被 SL-3 拒：{stderr}"
    );
}

// ---------------------------------------------------------------- GL-04c M1（B14-R34 第十八刀；task-147）：`once_get` 聚合 T（tuple/struct）——`fence acquire`+load；Some/None tag
/// GL-04c M1 第十八刀（B14-R34；task-147）：**聚合 T 的 `once_get`**——emit OnceGet 对非标量 T 走 `fence acquire` + 普通 `load <T>`（R26 同语义；LLVM 原子 load 不支持聚合）；`Option<T>` 槽：tag@0 = SomeIdx / NoneIdx；payload@offset；match `Option::Some(t)`/`Option::None`。
/// 实测：`Once<(i64,i64)>`：call_once 前 once_get → None（0）、后 → Some((3,4))（t.0+t.1=7）；`Once<Pt>`：前 None、后 Some(Pt(3,4))（p.x+p.y=7）；4 O 级 exit 0；IR 含 `fence acquire` 与 `store i32 0`/`store i32 1`（tag）。
/// 未做：真竞争/多核/QEMU 实测；OC-5；SL-2 一般 borrow；不关闭 GL-04c；不称安全；不新开 IR/P0；不预判 v57。
#[test]
fn gl04c_m1_once_get_aggregate() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct Pt {\n    x: i64,\n    y: i64\n}\nstatic O: Once<(i64, i64)> = once_new()\nstatic P: Once<Pt> = once_new()\nfn init() (i64, i64) {\n    return (3i64, 4i64)\n}\nfn initp() Pt {\n    return Pt(3i64, 4i64)\n}\n";
    let src_body = "fn main() i64 {\n    let a: i64 = match once_get(&*O) {\n        Option::Some(t) => t.0 + t.1,\n        Option::None => 0i64,\n    }\n    if a != 0i64 { return 1i64 }\n    let b: (i64, i64) = call_once(&*O, init)\n    let c: i64 = match once_get(&*O) {\n        Option::Some(t) => t.0 + t.1,\n        Option::None => 0i64,\n    }\n    if c != 7i64 { return 2i64 }\n    if b.0 != 3i64 { return 3i64 }\n    let d: i64 = match once_get(&*P) {\n        Option::Some(p) => p.x + p.y,\n        Option::None => 0i64,\n    }\n    if d != 0i64 { return 4i64 }\n    let e: Pt = call_once(&*P, initp)\n    let f: i64 = match once_get(&*P) {\n        Option::Some(p) => p.x + p.y,\n        Option::None => 0i64,\n    }\n    if f != 7i64 { return 5i64 }\n    if e.x != 3i64 { return 6i64 }\n    return 0i64\n}\n";
    let src = source(
        "gl04c_m1_once_get_aggregate.man",
        &format!("{hdr}{src_body}"),
    );
    let (ok, stderr) = compile(&["--run"], &src);
    assert!(
        ok,
        "聚合 once_get（tuple/struct）应 --run（exit 0）：{stderr}"
    );
    let (ok, ir) = compile_stdout(&["--emit-ir"], &src);
    assert!(ok, "聚合 once_get --emit-ir 应成功：{ir}");
    assert!(
        ir.contains("fence acquire") && ir.contains("store i32 0") && ir.contains("store i32 1"),
        "聚合 once_get 应含 fence acquire 与 Some/None tag 写：{ir}"
    );
}
