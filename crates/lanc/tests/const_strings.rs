//! GL-11a/GAP-28 主线 B2-R22（2026-12-20/21）：**字符串常量/静态初值**。
//!
//! 交付：`const S: &str = "…"`（读取 → `Rvalue::StrLit`，字节进 `Mir.strings`）、`static S: &str = "…"`
//! （全局 `{ ptr @.str.N, i64 len }`）、含 `&str` 的常量/静态聚合（`[&str; N]`、结构体字段、`[S; N]` 重复、
//! const 链 `const T: &str = S`、转义与空串）。运行期用法：`str_eq(S, "…")`、`let x: &str = S`；
//! `static` 仍是「名字=地址」语义 → `let mut x: &str = "a"; unsafe { x = *S }`（数组/结构体 `unsafe { t = *T }`）。
//!
//! 边界（如实）：插值/格式化串（`"a@{}"`）不是常量；枚举载荷里的 `&str` 初值显式拒绝（`E-UNSUPPORTED`，
//! 载荷区按字节落盘无法编码指针）；`const`/`static` 字符串不能用于 `match` 字面量/`const fn` 返回值/`str` 未定长
//! 类型（`const S: str` 仍 `E-TYPE-MISMATCH`）；静态字符串是只读字节（无写/无生命周期参数化）；`static` 名直接用
//! 仍是 `*const &str`（须 `*S` 解引用）。
//!
//! B2-R29（2026-12-20/21，GL-11a/GAP-28）：**`*mut` 非零静态初值**——`static mut P: *mut T = X`（X 为
//! `static mut`）/ `= &mut (*X)` / `= &mut (*B)[i]` / `= &mut (*SX).b` / `= &mut (*M)[1][0]`（静态内常量偏移）/
//! `[*mut T; N] = [X, Y]` / `[&mut (*B)[i], ...]` / `= B`（整体数组）；`&(*X)` → `*const T`（只读指针指向可变全局）；
//! 运行期 `**P` 读写、`*X` 读。**resolve**：static 初值里取 `static mut` 的**地址**放行（`in_static_init`；读取值仍拒）；
//! **checker**：static 初值聚合内 `&mut T → *mut T` 吸收，并**拒绝不可变 `static` 取 `&mut`**（`&mut (*X)` /
//! `&mut (*X).b` → `E-ASSIGN-IMMUTABLE`；否则写只读全局静默丢值/UB——运行时同样拦）。
//! **边界**：不可变 raw-ptr static `E-STATIC-NOT-SYNC`；`&(*X)` 给 `*mut`/`= X`（不可变）给 `*mut`/`= 5i64` → `E-TYPE-MISMATCH`；
//! `static mut Q: i64 = *X`（读取 static mut 值）→ `E-UNSUPPORTED`；`const P: *mut i64 = X`（const 初值，非 static init）→ `E-UNSAFE-REQUIRED`。
//!
//! B2-R28（2026-12-20/21，GL-11a/GAP-28）：**`const` 函数指针常量 + 零指针常量读取**——`const F: fn(..) -> R = inc`
//! （直接函数名；`const G = F` 一层别名；非捕获闭包 `|x| ..` 亦可）、`static mut SF: fn(..) = F`、`[F, dec]` 函数指针
//! 数组元素、函数实参 `apply(F, 41)`；读取 `F` → `Rvalue::FnAddr`（`@l.<name>`）；`const Z: *const T = 0i64 as *const T`
//! 读取 → `Rvalue::NullPtr`（codegen `null`，ptr 类型；可与 `0i64 as *const T`/其他零指针常量比较）。
//! **边界**：函数签名/初值类型不符 `E-TYPE-MISMATCH`；（B3-R12 起任意深度别名链支持，见下）；
//! `*mut` 零指针常量读取仍 `E-UNSUPPORTED`（仅 `*const`）；`const Z: *const T = 0i64`（int 非指针）`E-TYPE-MISMATCH`。
//!
//! B3-R12（2026-12-22，GL-11a/GAP-28）：**函数指针常量值全链 + `const fn` 内/返回函数指针值**——
//! `const F: fn(..) -> R = inc; const G = F; const H = G; const K = H`（任意深度别名链；`p = K`、
//! `apply(K, 41)`、`static mut SF = K`、`[K, dec]`）；`const fn pick(x) fn(..) -> .. { return inc }`、
//! `const fn pick(f: fn(..) -> .., g: fn(..) -> .., which) fn(..) -> .. { return f }` 与 `pick(inc, dec, 1)`、
//! `const fn` 内 `let f: fn(..) = inc`；`const` 指针别名链任意深度（`const R: *const T = Q; Q = P; P = N`）作
//! static/数组/读；`eval_static_init` 沿 `Const` 链（环/≥64 层报错）；`eval_const_expr` 加 `FnRef` 常量值。
//! **边界**：环（`A = B; B = A`）→ `E-UNSUPPORTED`（「`const` 之间存在循环引用」）；函数名作非函数指针类型常量值 → 错误；
//! 枚举载荷内指针/函数指针仍拒。**2027-01-01**：`const fn` 经函数指针调用已支持（参数/局部/常量/调用返回/数组元素/
//! 结构体字段的 `fn(..)` 值 → `eval_const_call` 的 `Indirect` 求值 `FnPtr` 后复用直接调用；目标仍须 `const fn`，
//! 非 const 目标 → `E-UNSUPPORTED`「不是 `const fn`」）；含函数指针的常量聚合（`const FNS: [fn(..); 2]`、含 fn 字段结构体）
//! 运行期可读（`const_field_operand` Fn 臂 → `FnAddr` 临时）；`const_fn_indirect_function_pointer_calls` 测试。
//!
//! B2-R27（2026-12-20/21，GL-11a/GAP-28）：**`const` 指针常量**——`const P: *const T = N`（整取 static 地址）/
//! `= &(*B)[i]` / `= &(*X).a` / `= &(*M)[1][0]` / `= &(*N)`（静态内常量偏移，const 初值同样放行 `&T → *const T`）；
//! 读取作运行期指针：偏移 0 → `ptr @N`，偏移 >0 → `getelementptr inbounds i8, ptr @N, i64 off` 指令（`Rvalue::GlobalAddr { name, offset }`）；
//! `const P = N` 可作 static 初值（`static mut SP: *const T = P`）与指针数组元素（`[P, Q]` → `Aggregate`/重定位）；
//! 别名 `const Q: *const T = P` 支持。**边界**：零指针常量（`0i64 as *const T`）可声明不可读（`E-UNSUPPORTED`）；
//! `*mut` 常量/非 `&T` 形式仍 `E-TYPE-MISMATCH`；const 聚合里的指针（`const PS: [*const T; 2]`）不支持（通用求值拒）；
//! 读 `const` 指针进 `const` 初值链（`const A = P` 作 i64 等）仍不支持；`&(*B)[i]` 常量下标越界 → `E-INDEX-OOB`。
//!
//! B2-R26（2026-12-20/21，GL-11a/GAP-28）：**函数指针静态初值 + 指针/函数指针聚合初值**——`static P: fn(..) -> R = f`
//! （含 `static mut`）、`[fn(..) -> R; N] = [f, g]`、`[f; N]` 重复、结构体字段 `S { f: fn(..) -> R, k: i64 }`、
//! 嵌套二维函数指针表；`static mut PS: [*const T; N] = [N1, N2]` / `[&(*B)[i], ...]` / `[N; N]` 重复、
//! 结构体指针字段 `Desc { p: *const u8, n: i64 }`（含嵌套 `Wrap { d: Desc, k: i64 }`）、二维指针表。
//! checker 在 **static 初值（含聚合元素/字段）** 期间放行 `&T → *const T`；lower `eval_static_init` 递归
//! （指针 → `PtrToGlobal`；函数指针 → `GlobalInit::FnPtr { fn_id }`；数组/结构体/重复 → `Aggregate`；其余 `eval_const_expr`）；
//! codegen 函数指针用 `fn_symbol` 发 `@l.<name>`。**边界**：不可变 raw-ptr 聚合仍 `E-STATIC-NOT-SYNC`（需 `static mut`；
//! 函数指针表因 fn ptr 是 Sync 可 immutable）；枚举载荷里的指针/函数指针仍拒（`E-UNSUPPORTED`）；`&T → *const T`
//! 只在 static 初值放行（普通 `let` 仍 `E-TYPE-MISMATCH`）；签名/元素/字段类型不符 `E-TYPE-MISMATCH`。
//!
//! B2-R25（2026-12-20/21，GL-11a/GAP-28）：**非零指针静态初值**——`static mut P: *const T = N`（整取不可变
//! static 的地址）/ `= &(*B)[i]` / `= &(*X).a` / `= &(*M)[1][0]` / `= &(*W)`（静态内常量字节偏移；checker 在
//! static 初值处放行 `&T → *const T`）。codegen：`@P = internal global ptr @N`（偏移 0）或
//! `ptr getelementptr inbounds (i8, ptr @N, i64 <off>)`（偏移 >0）；运行期经 `**P` 读（static 名=地址，`*P` 是
//! 指针值）。**边界**：不可变 `static P: *const T` 仍 `E-STATIC-NOT-SYNC`（裸指针非 Sync）；`const` 初值仍不能
//! 引用 static；`static mut` 目标/`*mut` 非零/`&N`（`&*const T`）/数组当元素指针/指针数组初值/类型不符/越界
//! 各报既有诊断；`= 0i64 as *const T` 零指针仍可用；指针偏移只支持常量下标/字段链（动态下标/切片/枚举不适用）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-strings-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-strings-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-strings-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_in(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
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

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

/// 正例：`const`/`static` 字符串与含 `&str` 聚合；两路 `--run` exit 0 + IR 全局/字节表形状。
#[test]
fn const_and_static_string_initializers() {
    prepare("pos");
    let home = target_home("pos");
    let text = format!(
        r#"{HDR}struct M {{
    s: &str,
    k: i64,
}}
const S: &str = "hi"
const T: &str = S
const ESC: &str = "a\nb"
const TABLE: [&str; 2] = ["aa", "bbb"]
const REP: [&str; 2] = [S; 2]
const M0: M = M("hi", 7i64)
const EMPTY: &str = ""
static MSG: &str = "hello"
static STABLE: [&str; 2] = ["aa", "bbb"]
static SM0: M = M("world", 5i64)
fn check_consts() i64 {{
    if !str_eq(S, "hi") {{ return 1i64 }}
    if !str_eq(T, "hi") {{ return 2i64 }}
    if !str_eq(ESC, "a\nb") {{ return 3i64 }}
    if !str_eq(TABLE[0], "aa") {{ return 4i64 }}
    if !str_eq(TABLE[1], "bbb") {{ return 5i64 }}
    if !str_eq(REP[1], "hi") {{ return 6i64 }}
    if !str_eq(M0.s, "hi") {{ return 7i64 }}
    if M0.k != 7i64 {{ return 8i64 }}
    if !str_eq(EMPTY, "") {{ return 9i64 }}
    let x: &str = S
    if !str_eq(x, "hi") {{ return 10i64 }}
    return 0i64
}}
fn check_statics() i64 {{
    let mut x: &str = "a"
    unsafe {{ x = *MSG }}
    if !str_eq(x, "hello") {{ return 1i64 }}
    let mut t: [&str; 2] = ["x", "y"]
    unsafe {{ t = *STABLE }}
    if !str_eq(t[0], "aa") {{ return 2i64 }}
    if !str_eq(t[1], "bbb") {{ return 3i64 }}
    let mut m: M = M("a", 0i64)
    unsafe {{ m = *SM0 }}
    if !str_eq(m.s, "world") {{ return 4i64 }}
    if m.k != 5i64 {{ return 5i64 }}
    return 0i64
}}
fn main() i64 {{
    if check_consts() != 0i64 {{ return 1i64 }}
    if check_statics() != 0i64 {{ return 2i64 }}
    return 0i64
}}
"#
    );
    let src = source("pos", "const_strings.man", &text);
    let (c, _o, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应过：{err}");
    let (c, _o, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{err}");
    let (c, ir, err) = run_in(&home, &["--emit-ir", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-ir 应过：{err}");
    assert!(
        ir.contains("@MSG = internal constant { i8*, i64 } { ptr @.str."),
        "static &str 全局应发 `{{{{ ptr @.str.N, i64 len }}}}`：\n{ir}"
    );
    assert!(
        ir.contains("@STABLE = internal constant [2 x { i8*, i64 }]"),
        "static [&str; 2] 全局应为 2 个胖指针：\n{ir}"
    );
    assert!(
        ir.contains("@SM0 = internal constant %struct."),
        "static 结构体（含 &str 字段）全局应发结构体常量：\n{ir}"
    );
    assert!(
        ir.matches("@.str.").count() >= 8,
        "字符串字节表应含 const/static 的字节（与运行期字面量共用 `Mir.strings`）：\n{ir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 负例/边界：非法类型、枚举载荷字符串拒绝、`static` 名须解引用、未定长 `str`。
#[test]
fn const_string_boundaries() {
    prepare("neg");
    let home = target_home("neg");
    let cases = [
        (
            "n1_const_i64_str.man",
            "const X: i64 = \"hi\"\nfn main() i64 { return 0i64 }\n",
            "E-TYPE-MISMATCH",
        ),
        (
            "n2_const_str_i64.man",
            "const S: &str = 5i64\nfn main() i64 { return 0i64 }\n",
            "E-TYPE-MISMATCH",
        ),
        (
            "n3_static_str_i64.man",
            "static S: &str = 5i64\nfn main() i64 { return 0i64 }\n",
            "E-TYPE-MISMATCH",
        ),
        (
            "n4_const_unsized_str.man",
            "const S: str = \"hi\"\nfn main() i64 { return 0i64 }\n",
            "E-TYPE-MISMATCH",
        ),
        (
            "n5_enum_payload.man",
            "enum E { A(&str), B(i64) }\nconst E0: E = E::A(\"hi\")\nfn main() i64 { return 0i64 }\n",
            "枚举载荷里的字符串初值暂不支持",
        ),
        (
            "n6_static_no_deref.man",
            "static S: &str = \"hi\"\nfn main() i64 {\n    let x: &str = S\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
        ),
        (
            "n7_const_used_as_i64.man",
            "const S: &str = \"hi\"\nfn main() i64 {\n    let x: i64 = S\n    return x\n}\n",
            "E-TYPE-MISMATCH",
        ),
        (
            "n8_static_layer_mismatch.man",
            "static S: &str = \"hi\"\nfn main() i64 {\n    let x: &str = unsafe { *S }\n    return 0i64\n}\n",
            "E-PARSE-EXPR",
        ),
    ];
    for (name, body, code) in cases {
        let s = source("neg", name, &format!("{HDR}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R25（GL-11a/GAP-28）：非零指针静态初值——`= N`（scalar static）/`= B`（数组整体）/`&(*B)[i]`
/// （数组元素 + 偏移）/`&(*X).a`/`&(*X).b`（字段偏移 +8）/`&(*M)[1][0]`（嵌套数组偏移）/`&(*W)`/`&(*N)`
/// （显式解引用取址）；两路 `--run` exit 0 + IR 全局形状（`ptr @N` / `getelementptr inbounds (i8, ptr @B, i64 k)`）。
#[test]
fn static_pointer_initializers() {
    prepare("ptr_pos");
    let home = target_home("ptr_pos");
    let text = format!(
        r#"{HDR}
static N: i64 = 7i64
static B: [u8; 3] = [104u8, 105u8, 33u8]

struct S {{
    a: i64,
    b: i64
}}
static X: S = S(3i64, 4i64)
static M: [[u8; 2]; 2] = [[1u8, 2u8], [3u8, 4u8]]
static W: i64 = 9i64

static mut P_N: *const i64 = N
static mut P_B: *const [u8; 3] = B
static mut P_B0: *const u8 = &(*B)[0]
static mut P_B1: *const u8 = &(*B)[1]
static mut P_B2: *const u8 = &(*B)[2]
static mut P_A: *const i64 = &(*X).a
static mut P_QB: *const i64 = &(*X).b
static mut P_M: *const u8 = &(*M)[1][0]
static mut P_W: *const i64 = &(*W)
static mut P_N2: *const i64 = &(*N)
static mut Z: *const i64 = 0i64 as *const i64

fn main() i64 {{
    let mut x: i64 = 0i64
    unsafe {{ x = **P_N + **P_A + **P_QB + **P_W + **P_N2 }}
    if x != 30i64 {{ return 1i64 }}
    let mut b: [u8; 3] = [0u8, 0u8, 0u8]
    unsafe {{ b = **P_B }}
    if b[0] != 104u8 {{ return 2i64 }}
    if b[1] != 105u8 {{ return 3i64 }}
    if b[2] != 33u8 {{ return 4i64 }}
    let mut e0: u8 = 0u8
    let mut e1: u8 = 0u8
    let mut e2: u8 = 0u8
    let mut em: u8 = 0u8
    unsafe {{ e0 = **P_B0 }}
    unsafe {{ e1 = **P_B1 }}
    unsafe {{ e2 = **P_B2 }}
    unsafe {{ em = **P_M }}
    if e0 != 104u8 {{ return 5i64 }}
    if e1 != 105u8 {{ return 6i64 }}
    if e2 != 33u8 {{ return 7i64 }}
    if em != 3u8 {{ return 8i64 }}
    return 0i64
}}
"#,
        HDR = HDR
    );
    let f = source("ptr_pos", "static_ptr_pos.man", &text);
    let (c, _o, err) = run_in(&home, &["--check", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应过：{err}");
    let (c, _o, err) = run_in(&home, &["--run", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{err}");
    let (c, ir, err) = run_in(&home, &["--emit-ir", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-ir 应过：{err}");
    assert!(
        ir.contains("@P_N = internal global ptr @N"),
        "整取 static 地址应发 `ptr @N`：\n{ir}"
    );
    assert!(
        ir.contains("@P_B = internal global ptr @B"),
        "数组整体地址应发 `ptr @B`：\n{ir}"
    );
    assert!(
        ir.contains("@P_B1 = internal global ptr getelementptr inbounds (i8, ptr @B, i64 1)"),
        "`&(*B)[1]` 应发字节偏移 1 的常量 GEP：\n{ir}"
    );
    assert!(
        ir.contains("@P_A = internal global ptr @X"),
        "字段 a（偏移 0）应发 `ptr @X`：\n{ir}"
    );
    assert!(
        ir.contains("@P_QB = internal global ptr getelementptr inbounds (i8, ptr @X, i64 8)"),
        "字段 b（偏移 8）应发 GEP 偏移 8：\n{ir}"
    );
    assert!(
        ir.contains("@P_M = internal global ptr getelementptr inbounds (i8, ptr @M, i64 2)"),
        "`&(*M)[1][0]`（[[u8;2];2]，偏移 0+2）应发 GEP 偏移 2：\n{ir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R25 续（边界/负例）：不可变 `*const` static → `E-STATIC-NOT-SYNC`；`&N`（`&*const T`）/类型不符/
/// 数组当元素指针/`*mut` 非零/`&S` → `E-TYPE-MISMATCH`；`const` 引用 static / 指针数组初值 → `E-UNSUPPORTED`；
/// `static mut` 目标 → `E-UNSAFE-REQUIRED`；越界下标 → `E-INDEX-OOB`。
#[test]
fn static_pointer_boundaries() {
    prepare("ptr_neg");
    let home = target_home("ptr_neg");
    let b = "static B: [u8; 3] = [104u8, 105u8, 33u8]\n";
    let x = "struct S { a: i64, b: i64 }\nstatic X: S = S(3i64, 4i64)\n";
    let mut cases: Vec<(&str, String, &str)> = Vec::new();
    cases.push((
        "n1_immut_ptr.man",
        format!("{b}static P: *const u8 = &(*B)[1]\nfn main() i64 {{ return 0i64 }}\n"),
        "E-STATIC-NOT-SYNC",
    ));
    cases.push((
        "n2_addr_of_static.man",
        "static N: i64 = 7i64\nstatic mut P: *const i64 = &N\nfn main() i64 { return 0i64 }\n"
            .to_string(),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n3_const_mut_ptr.man",
        "static N: i64 = 7i64\nconst PC: *mut i64 = N\nfn main() i64 { return 0i64 }\n".to_string(),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n4_mut_ref_to_const_ptr.man",
        "static mut B: [u8; 3] = [104u8, 105u8, 33u8]\nstatic mut P: *const u8 = &mut (*B)[1]\nfn main() i64 { return 0i64 }\n".to_string(),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n5_wrong_elem_ty.man",
        format!("{b}static mut P: *const i64 = &(*B)[0]\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n6_array_as_elem_ptr.man",
        format!("{b}static mut P: *const u8 = B\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n7_enum_ptr_payload.man",
        "static N: i64 = 7i64\nenum E { P(*const i64) }\nstatic mut X: E = E::P(N)\nfn main() i64 { return 0i64 }\n".to_string(),
        "E-UNSUPPORTED",
    ));
    cases.push((
        "n8_oob_index.man",
        format!("{b}static mut P: *const u8 = &(*B)[5]\nfn main() i64 {{ return 0i64 }}\n"),
        "E-INDEX-OOB",
    ));
    cases.push((
        "n9_mut_ptr_from_ref.man",
        format!("{x}static mut P: *mut i64 = &(*X).a\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n10_struct_as_i64_ptr.man",
        format!("{x}static mut P: *const i64 = &(*X)\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n11_field_ty_mismatch.man",
        format!("{x}static mut P: *const u8 = &(*X).a\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    for (name, body, code) in cases {
        let s = source("ptr_neg", name, &format!("{HDR}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R26（GL-11a/GAP-28）：函数指针静态初值——`static P: fn(i64) -> i64 = inc`（immutable，fn ptr 是 Sync）、
/// `static mut PM`、`static T: [fn(i64) -> i64; 2] = [inc, dec]`、`static R: [fn(i64) -> i64; 3] = [inc; 3]`、
/// `struct Ops { f: fn(i64) -> i64, k: i64 }` + `static OPS`、`static M: [[fn(i64) -> i64; 2]; 2]` 嵌套；
/// 两路 `--run` exit 0 + IR 全局形状（`@l.inc` 符号 / `[N x ptr]` / `%struct.0 { ptr @l.inc, i64 10 }`）。
#[test]
fn static_fn_pointer_tables() {
    prepare("fnptr_pos");
    let home = target_home("fnptr_pos");
    let text = format!(
        r#"{HDR}
fn inc(x: i64) i64 {{
    return x + 1i64
}}
fn dec(x: i64) i64 {{
    return x - 1i64
}}

static P: fn(i64) -> i64 = inc
static mut PM: fn(i64) -> i64 = dec
static T: [fn(i64) -> i64; 2] = [inc, dec]
static R: [fn(i64) -> i64; 3] = [inc; 3]

struct Ops {{
    f: fn(i64) -> i64,
    k: i64
}}
static OPS: Ops = Ops(inc, 10i64)
static M: [[fn(i64) -> i64; 2]; 2] = [[inc, dec], [dec, inc]]

fn main() i64 {{
    let mut p: fn(i64) -> i64 = inc
    unsafe {{ p = *P }}
    if p(41i64) != 42i64 {{ return 1i64 }}
    unsafe {{ p = *PM }}
    if p(43i64) != 42i64 {{ return 2i64 }}
    unsafe {{ p = (*T)[1] }}
    if p(43i64) != 42i64 {{ return 3i64 }}
    unsafe {{ p = (*T)[0] }}
    if p(41i64) != 42i64 {{ return 4i64 }}
    unsafe {{ p = (*R)[2] }}
    if p(0i64) != 1i64 {{ return 5i64 }}
    unsafe {{ p = (*OPS).f }}
    if p(1i64) != 2i64 {{ return 6i64 }}
    let mut k: i64 = 0i64
    unsafe {{ k = (*OPS).k }}
    if k != 10i64 {{ return 7i64 }}
    unsafe {{ p = (*M)[1][0] }}
    if p(43i64) != 42i64 {{ return 8i64 }}
    unsafe {{ p = (*M)[0][1] }}
    if p(43i64) != 42i64 {{ return 9i64 }}
    return 0i64
}}
"#,
        HDR = HDR
    );
    let f = source("fnptr_pos", "static_fnptr_pos.man", &text);
    let (c, _o, err) = run_in(&home, &["--check", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应过：{err}");
    let (c, _o, err) = run_in(&home, &["--run", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{err}");
    let (c, ir, err) = run_in(&home, &["--emit-ir", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-ir 应过：{err}");
    assert!(
        ir.contains("@P = internal constant ptr @l.inc"),
        "`= inc` 应发函数符号 `@l.inc`：\n{ir}"
    );
    assert!(
        ir.contains("@T = internal constant [2 x ptr] [ptr @l.inc, ptr @l.dec]"),
        "函数指针数组应发 `[2 x ptr] [ptr @l.inc, ptr @l.dec]`：\n{ir}"
    );
    assert!(
        ir.contains("@R = internal constant [3 x ptr] [ptr @l.inc, ptr @l.inc, ptr @l.inc]"),
        "重复 `[inc; 3]` 应展开 3 项：\n{ir}"
    );
    assert!(
        ir.contains("@OPS = internal constant %struct.0 { ptr @l.inc, i64 10 }"),
        "结构体函数指针字段应发 `%struct.0 {{{{ ptr @l.inc, i64 10 }}}}`：\n{ir}"
    );
    assert!(
        ir.contains("@M = internal constant [2 x [2 x ptr]] [[2 x ptr] [ptr @l.inc, ptr @l.dec], [2 x ptr] [ptr @l.dec, ptr @l.inc]]"),
        "嵌套函数指针表应发二维 `[2 x [2 x ptr]]`：\n{ir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R26 续（GL-11a/GAP-28）：指针聚合初值——`static mut PS: [*const i64; 2] = [N1, N2]`、`[N1; 3]` 重复、
/// `static mut PE: [*const u8; 2] = [&(*B)[0], &(*B)[2]]`（checker 聚合内 `&T → *const T`）、
/// `struct Desc { p: *const u8, n: i64 }` + 嵌套 `Wrap { d: Desc, k: i64 }`、二维指针表；
/// 两路 `--run` exit 0 + IR 全局形状（`[2 x ptr]` / GEP / `%struct.0 { ptr, i64 }`）。
#[test]
fn static_pointer_aggregates() {
    prepare("ptr_agg");
    let home = target_home("ptr_agg");
    let text = format!(
        r#"{HDR}
static N1: i64 = 11i64
static N2: i64 = 22i64
static B: [u8; 3] = [104u8, 105u8, 33u8]

static mut PS: [*const i64; 2] = [N1, N2]
static mut PR: [*const i64; 3] = [N1; 3]
static mut PE: [*const u8; 2] = [&(*B)[0], &(*B)[2]]
static mut M: [[*const i64; 2]; 2] = [[N1, N2], [N2, N1]]

struct Desc {{
    p: *const u8,
    n: i64
}}
struct Wrap {{
    d: Desc,
    k: i64
}}
static mut D: Desc = Desc(&(*B)[1], 3i64)
static mut W: Wrap = Wrap(Desc(&(*B)[0], 2i64), 5i64)

fn main() i64 {{
    let mut x: i64 = 0i64
    unsafe {{ x = *((*PS)[1]) }}
    if x != 22i64 {{ return 1i64 }}
    unsafe {{ x = *((*PR)[2]) }}
    if x != 11i64 {{ return 2i64 }}
    let mut e: u8 = 0u8
    unsafe {{ e = *((*PE)[1]) }}
    if e != 33u8 {{ return 3i64 }}
    unsafe {{ e = *((*PE)[0]) }}
    if e != 104u8 {{ return 4i64 }}
    unsafe {{ x = *((*M)[1][0]) }}
    if x != 22i64 {{ return 5i64 }}
    unsafe {{ e = *((*D).p) }}
    if e != 105u8 {{ return 6i64 }}
    let mut n: i64 = 0i64
    unsafe {{ n = (*D).n }}
    if n != 3i64 {{ return 7i64 }}
    unsafe {{ e = *((*W).d.p) }}
    if e != 104u8 {{ return 8i64 }}
    unsafe {{ n = (*W).d.n }}
    if n != 2i64 {{ return 9i64 }}
    unsafe {{ n = (*W).k }}
    if n != 5i64 {{ return 10i64 }}
    return 0i64
}}
"#,
        HDR = HDR
    );
    let f = source("ptr_agg", "static_ptr_agg_pos.man", &text);
    let (c, _o, err) = run_in(&home, &["--check", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应过：{err}");
    let (c, _o, err) = run_in(&home, &["--run", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{err}");
    let (c, ir, err) = run_in(&home, &["--emit-ir", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-ir 应过：{err}");
    assert!(
        ir.contains("@PS = internal global [2 x ptr] [ptr @N1, ptr @N2]"),
        "指针数组应发 `[2 x ptr] [ptr @N1, ptr @N2]`：\n{ir}"
    );
    assert!(
        ir.contains("@PR = internal global [3 x ptr] [ptr @N1, ptr @N1, ptr @N1]"),
        "重复指针 `[N1; 3]` 应展开 3 项：\n{ir}"
    );
    assert!(
        ir.contains("@PE = internal global [2 x ptr] [ptr @B, ptr getelementptr inbounds (i8, ptr @B, i64 2)]"),
        "`[&(*B)[0], &(*B)[2]]` 应发 `ptr @B` + GEP 偏移 2：\n{ir}"
    );
    assert!(
        ir.contains("@D = internal global %struct.0 { ptr getelementptr inbounds (i8, ptr @B, i64 1), i64 3 }"),
        "结构体指针字段应发 GEP 偏移 1 + i64 3：\n{ir}"
    );
    assert!(
        ir.contains("@W = internal global %struct.1 { %struct.0 { ptr @B, i64 2 }, i64 5 }"),
        "嵌套结构体指针字段应发 `%struct.1 {{ %struct.0 {{ ptr @B, i64 2 }}, i64 5 }}`：\n{ir}"
    );
    assert!(
        ir.contains("@M = internal global [2 x [2 x ptr]] [[2 x ptr] [ptr @N1, ptr @N2], [2 x ptr] [ptr @N2, ptr @N1]]"),
        "二维指针表应发 `[2 x [2 x ptr]]`：\n{ir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R26 续（边界/负例）：不可变 raw-ptr 聚合 → `E-STATIC-NOT-SYNC`（需 `static mut`）；指针数组元素类型不符 /
/// 函数指针签名不符 / 结构体字段类型不符 → `E-TYPE-MISMATCH`；枚举载荷里的函数指针/指针仍 `E-UNSUPPORTED`；
/// `&T → *const T` 只在 static 初值放行（普通 `let` 仍 `E-TYPE-MISMATCH`）。
#[test]
fn static_pointer_and_fn_aggregate_boundaries() {
    prepare("agg_neg");
    let home = target_home("agg_neg");
    let b = "static B: [u8; 3] = [104u8, 105u8, 33u8]\n";
    let n = "static N1: i64 = 11i64\n";
    let inc = "fn inc(x: i64) i64 { return x + 1i64 }\n";
    let mut cases: Vec<(&str, String, &str)> = Vec::new();
    cases.push((
        "n1_immut_ptr_array.man",
        format!("{n}static PS: [*const i64; 2] = [N1, N1]\nfn main() i64 {{ return 0i64 }}\n"),
        "E-STATIC-NOT-SYNC",
    ));
    cases.push((
        "n2_mixed_ptr_elem.man",
        format!(
            "{n}static mut PS: [*const i64; 2] = [N1, 3i64]\nfn main() i64 {{ return 0i64 }}\n"
        ),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n3_fn_sig_mismatch.man",
        format!("{inc}static P: fn() -> i64 = inc\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n4_fn_array_elem_mismatch.man",
        format!(
            "{inc}static T: [fn(i64) -> i64; 2] = [inc, 3i64]\nfn main() i64 {{ return 0i64 }}\n"
        ),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n5_enum_payload_fn.man",
        format!("{inc}enum E {{ F(fn(i64) -> i64) }}\nstatic X: E = E::F(inc)\nfn main() i64 {{ return 0i64 }}\n"),
        "E-UNSUPPORTED",
    ));
    cases.push((
        "n6_enum_payload_ptr.man",
        format!("{n}enum E {{ P(*const i64) }}\nstatic mut X: E = E::P(N1)\nfn main() i64 {{ return 0i64 }}\n"),
        "E-UNSUPPORTED",
    ));
    cases.push((
        "n7_struct_field_mismatch.man",
        format!("{b}struct P2 {{ p: *const i64 }}\nstatic mut X: P2 = P2(&(*B)[0])\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n8_no_coercion_in_let.man",
        "fn main() i64 {\n    let p: *const i64 = &7i64\n    return 0i64\n}\n".to_string(),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n9_mut_ref_into_fn_array.man",
        format!("{inc}static mut T: [fn(i64) -> i64; 2] = [inc, &inc]\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    for (name, body, code) in cases {
        let s = source("agg_neg", name, &format!("{HDR}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R27（GL-11a/GAP-28）：`const` 指针常量——`const P: *const i64 = N`（整取）、`= &(*B)[1]`（元素偏移）、
/// `= &(*X).b`（字段偏移 +8）、`= &(*M)[1][0]`（嵌套偏移 +2）、`= &(*N)`、别名 `const Q: *const i64 = P_N`；
/// 读取作运行期指针（GEP 偏移指令）；指针常量作函数实参；`const K: i64` / `const S: &str` 不受影响；
/// 两路 `--run` exit 0 + IR 形状（`ptr @N` / `getelementptr inbounds i8, ptr @B, i64 1` 等）。
#[test]
fn const_pointer_constants() {
    prepare("cptr_pos");
    let home = target_home("cptr_pos");
    let text = format!(
        r#"{HDR}
static N: i64 = 7i64
static B: [u8; 3] = [104u8, 105u8, 33u8]
static M: [[u8; 2]; 2] = [[1u8, 2u8], [3u8, 4u8]]

struct S {{
    a: i64,
    b: i64
}}
static X: S = S(3i64, 4i64)

const P_N: *const i64 = N
const P_ELEM: *const u8 = &(*B)[1]
const P_FIELD: *const i64 = &(*X).b
const P_NEST: *const u8 = &(*M)[1][0]
const P_REF: *const i64 = &(*N)
const P_ALIAS: *const i64 = P_N
const P_ZERO: *const i64 = 0i64 as *const i64
const K: i64 = 5i64

fn read(p: *const i64) i64 {{
    let mut x: i64 = 0i64
    unsafe {{ x = *p }}
    return x
}}

fn main() i64 {{
    let mut x: i64 = 0i64
    unsafe {{ x = *P_N }}
    if x != 7i64 {{ return 1i64 }}
    let mut e: u8 = 0u8
    unsafe {{ e = *P_ELEM }}
    if e != 105u8 {{ return 2i64 }}
    unsafe {{ x = *P_FIELD }}
    if x != 4i64 {{ return 3i64 }}
    let mut en: u8 = 0u8
    unsafe {{ en = *P_NEST }}
    if en != 3u8 {{ return 4i64 }}
    unsafe {{ x = *P_REF }}
    if x != 7i64 {{ return 5i64 }}
    unsafe {{ x = *P_ALIAS }}
    if x != 7i64 {{ return 6i64 }}
    if read(P_N) != 7i64 {{ return 7i64 }}
    if read(P_FIELD) != 4i64 {{ return 8i64 }}
    let q: *const i64 = P_FIELD
    let mut y: i64 = 0i64
    unsafe {{ y = *q + *P_N }}
    if y != 11i64 {{ return 9i64 }}
    if K != 5i64 {{ return 10i64 }}
    return 0i64
}}
"#,
        HDR = HDR
    );
    let f = source("cptr_pos", "const_ptr_pos.man", &text);
    let (c, _o, err) = run_in(&home, &["--check", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应过：{err}");
    let (c, _o, err) = run_in(&home, &["--run", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{err}");
    let (c, ir, err) = run_in(&home, &["--emit-ir", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-ir 应过：{err}");
    assert!(
        ir.contains("ptr @N"),
        "整取 static 地址应出现 `ptr @N`：\n{ir}"
    );
    assert!(
        ir.contains("getelementptr inbounds i8, ptr @B, i64 1"),
        "`&(*B)[1]` 读作运行期指针应发 GEP 偏移 1 指令：\n{ir}"
    );
    assert!(
        ir.contains("getelementptr inbounds i8, ptr @X, i64 8"),
        "`&(*X).b` 读作运行期指针应发 GEP 偏移 8 指令：\n{ir}"
    );
    assert!(
        ir.contains("getelementptr inbounds i8, ptr @M, i64 2"),
        "`&(*M)[1][0]` 读作运行期指针应发 GEP 偏移 2 指令：\n{ir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R27 续（GL-11a/GAP-28）：`const` 指针常量作 static 初值与指针数组元素——
/// `static mut SP: *const i64 = P_N`、`static mut SPA: [*const i64; 2] = [P_N, P_FIELD]`、
/// `static mut SPE: *const u8 = P_ELEM`（带偏移 const）；两路 `--run` exit 0 + IR 重定位形状。
#[test]
fn const_pointer_in_static_initializers() {
    prepare("cptr_static");
    let home = target_home("cptr_static");
    let text = format!(
        r#"{HDR}
static N: i64 = 7i64
static B: [u8; 3] = [104u8, 105u8, 33u8]

struct S {{
    a: i64,
    b: i64
}}
static X: S = S(3i64, 4i64)

const P_N: *const i64 = N
const P_FIELD: *const i64 = &(*X).b
const P_ELEM: *const u8 = &(*B)[1]

static mut SP: *const i64 = P_N
static mut SPA: [*const i64; 2] = [P_N, P_FIELD]
static mut SPE: *const u8 = P_ELEM

fn main() i64 {{
    let mut x: i64 = 0i64
    unsafe {{ x = **SP }}
    if x != 7i64 {{ return 1i64 }}
    unsafe {{ x = *((*SPA)[1]) }}
    if x != 4i64 {{ return 2i64 }}
    unsafe {{ x = *((*SPA)[0]) }}
    if x != 7i64 {{ return 3i64 }}
    let mut e: u8 = 0u8
    unsafe {{ e = **SPE }}
    if e != 105u8 {{ return 4i64 }}
    return 0i64
}}
"#,
        HDR = HDR
    );
    let f = source("cptr_static", "const_ptr_static.man", &text);
    let (c, _o, err) = run_in(&home, &["--check", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应过：{err}");
    let (c, _o, err) = run_in(&home, &["--run", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{err}");
    let (c, ir, err) = run_in(&home, &["--emit-ir", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-ir 应过：{err}");
    assert!(
        ir.contains("@SP = internal global ptr @N"),
        "`static mut SP: *const i64 = P_N` 应发 `ptr @N`：\n{ir}"
    );
    assert!(
        ir.contains("@SPA = internal global [2 x ptr] [ptr @N, ptr getelementptr inbounds (i8, ptr @X, i64 8)]"),
        "`[P_N, P_FIELD]` 应发重定位数组：\n{ir}"
    );
    assert!(
        ir.contains("@SPE = internal global ptr getelementptr inbounds (i8, ptr @B, i64 1)"),
        "`static mut SPE: *const u8 = P_ELEM`（带偏移 const）应发 GEP 常量：\n{ir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R27 续（边界/负例）：`*mut` 常量 / 类型不符 / `&N`（`&*const T`）→ `E-TYPE-MISMATCH`；越界 → `E-INDEX-OOB`；
/// 零指针常量可声明但读取 → `E-UNSUPPORTED`；const 聚合里的指针不支持 → `E-UNSUPPORTED`。
#[test]
fn const_pointer_boundaries() {
    prepare("cptr_neg");
    let home = target_home("cptr_neg");
    let b = "static B: [u8; 3] = [104u8, 105u8, 33u8]\n";
    let n = "static N: i64 = 7i64\n";
    let x = "struct S { a: i64, b: i64 }\nstatic X: S = S(3i64, 4i64)\n";
    let mut cases: Vec<(&str, String, &str)> = Vec::new();
    cases.push((
        "n1_mut_ptr_const.man",
        format!("{n}const P: *mut i64 = N\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n2_elem_ty_mismatch.man",
        format!("{b}const P: *const i64 = &(*B)[0]\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n3_addr_of_static.man",
        format!("{n}const P: *const i64 = &N\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n4_array_as_elem_ptr.man",
        format!("{b}const P: *const u8 = B\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n5_struct_as_i64_ptr.man",
        format!("{x}const P: *const i64 = &(*X)\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n6_oob.man",
        format!("{b}const P: *const u8 = &(*B)[5]\nfn main() i64 {{ return 0i64 }}\n"),
        "E-INDEX-OOB",
    ));
    cases.push((
        "n7_mut_zero_ptr_unreadable.man",
        format!("{n}const Z: *mut i64 = 0i64 as *mut i64\nfn main() i64 {{\n    let p: *mut i64 = Z\n    return 0i64\n}}\n"),
        "E-UNSUPPORTED",
    ));
    cases.push((
        "n8_const_ptr_array_unsupported.man",
        format!("{n}const PS: [*const i64; 2] = [N, N]\nfn main() i64 {{ return 0i64 }}\n"),
        "E-UNSUPPORTED",
    ));
    cases.push((
        "n9_int_not_ptr.man",
        "const P: *const i64 = 5i64\nfn main() i64 { return 0i64 }\n".to_string(),
        "E-TYPE-MISMATCH",
    ));
    for (name, body, code) in cases {
        let s = source("cptr_neg", name, &format!("{HDR}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R28（GL-11a/GAP-28）：`const` 函数指针常量——`const F: fn(i64) -> i64 = inc`、别名 `const G = F`、
/// 非捕获闭包 `const C: fn(i64) -> i64 = |x: i64| -> i64 { return x + 1i64 }`、`static mut SF: fn(..) = F`、
/// `static T: [fn(i64) -> i64; 2] = [F, dec]`、函数实参 `apply(F, 41)`；两路 `--run` exit 0 + IR 形状。
#[test]
fn const_fn_pointer_constants() {
    prepare("cfn_pos");
    let home = target_home("cfn_pos");
    let text = format!(
        r#"{HDR}
fn inc(x: i64) i64 {{
    return x + 1i64
}}
fn dec(x: i64) i64 {{
    return x - 1i64
}}

const F: fn(i64) -> i64 = inc
const G: fn(i64) -> i64 = F
const C: fn(i64) -> i64 = |x: i64| -> i64 {{ return x + 1i64 }}
static mut SF: fn(i64) -> i64 = F
static T: [fn(i64) -> i64; 2] = [F, dec]

fn apply(f: fn(i64) -> i64, x: i64) i64 {{
    return f(x)
}}

fn main() i64 {{
    let mut p: fn(i64) -> i64 = inc
    p = F
    if p(41i64) != 42i64 {{ return 1i64 }}
    p = G
    if p(41i64) != 42i64 {{ return 2i64 }}
    p = C
    if p(41i64) != 42i64 {{ return 3i64 }}
    unsafe {{ p = *SF }}
    if p(41i64) != 42i64 {{ return 4i64 }}
    unsafe {{ p = (*T)[1] }}
    if p(43i64) != 42i64 {{ return 5i64 }}
    unsafe {{ p = (*T)[0] }}
    if p(41i64) != 42i64 {{ return 6i64 }}
    if apply(F, 41i64) != 42i64 {{ return 7i64 }}
    return 0i64
}}
"#,
        HDR = HDR
    );
    let f = source("cfn_pos", "const_fnptr_pos.man", &text);
    let (c, _o, err) = run_in(&home, &["--check", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应过：{err}");
    let (c, _o, err) = run_in(&home, &["--run", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{err}");
    let (c, ir, err) = run_in(&home, &["--emit-ir", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-ir 应过：{err}");
    assert!(
        ir.contains("@SF = internal global ptr @l.inc"),
        "`static mut SF: fn(..) = F` 应发 `ptr @l.inc`：\n{ir}"
    );
    assert!(
        ir.contains("@T = internal constant [2 x ptr] [ptr @l.inc, ptr @l.dec]"),
        "`[F, dec]` 应发 `[2 x ptr] [ptr @l.inc, ptr @l.dec]`：\n{ir}"
    );
    assert!(
        ir.contains("ptr @l.inc"),
        "读 `const F` 应出现函数符号 `@l.inc`：\n{ir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R28 续（GL-11a/GAP-28）：零指针常量读取——`const Z: *const i64 = 0i64 as *const i64` 读作运行期
/// 空指针（`Rvalue::NullPtr` → `null`）；与 `0i64 as *const i64` 及其他零指针常量比较；`*const u8` 零指针；
/// 两路 `--run` exit 0 + IR（`store ptr null` / `icmp eq ptr`）。
#[test]
fn const_null_pointer_reads() {
    prepare("cnull_pos");
    let home = target_home("cnull_pos");
    let text = format!(
        r#"{HDR}
const Z: *const i64 = 0i64 as *const i64
const ZU: *const u8 = 0i64 as *const u8

fn is_null_i64(p: *const i64) bool {{
    let z: *const i64 = 0i64 as *const i64
    return p == z
}}

fn main() i64 {{
    let p: *const i64 = Z
    if !is_null_i64(p) {{ return 1i64 }}
    let q: *const u8 = ZU
    if q != (0i64 as *const u8) {{ return 2i64 }}
    let mut x: i64 = 0i64
    if p == Z {{ x = 1i64 }}
    if x != 1i64 {{ return 3i64 }}
    return 0i64
}}
"#,
        HDR = HDR
    );
    let f = source("cnull_pos", "const_null_pos.man", &text);
    let (c, _o, err) = run_in(&home, &["--check", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应过：{err}");
    let (c, _o, err) = run_in(&home, &["--run", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{err}");
    let (c, ir, err) = run_in(&home, &["--emit-ir", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-ir 应过：{err}");
    assert!(
        ir.contains("store ptr null"),
        "读零指针常量应发 `store ptr null`：\n{ir}"
    );
    assert!(
        ir.contains("icmp eq ptr"),
        "零指针比较应发 `icmp eq ptr`：\n{ir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R28 续（边界/负例）：函数签名/初值类型不符 → `E-TYPE-MISMATCH`；**B3-R12 起 `H=G` 别名链支持**（见
/// `const_fn_pointer_alias_chains_and_const_fn_values`），这里改为**环**（`A=B; B=A` → `E-UNSUPPORTED`）与
/// `const fn` 内**经函数指针调用非 const 目标**（`cf(inc)`，`inc` 非 `const fn` → `E-UNSUPPORTED`「不是 `const fn`」；
/// 2027-01-01 起指向 const fn 的间接调用已支持，见 `const_fn_indirect_function_pointer_calls`）；
/// `*mut` 零指针常量读取 → `E-UNSUPPORTED`（仅 `*const`）；`const Z: *const T = 0i64` → `E-TYPE-MISMATCH`。
#[test]
fn const_fn_pointer_and_null_boundaries() {
    prepare("cfn_neg");
    let home = target_home("cfn_neg");
    let pre = "fn inc(x: i64) i64 { return x + 1i64 }\n";
    let mut cases: Vec<(&str, String, &str)> = Vec::new();
    cases.push((
        "n1_fn_sig_mismatch.man",
        format!("{pre}const F: fn() -> i64 = inc\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n2_fn_int_init.man",
        format!("{pre}const F: fn(i64) -> i64 = 5i64\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n3_fn_alias_cycle.man",
        format!("{pre}const A: fn(i64) -> i64 = B\nconst B: fn(i64) -> i64 = A\nfn main() i64 {{ return 0i64 }}\n"),
        "E-UNSUPPORTED",
    ));
    cases.push((
        "n3b_constfn_fnptr_call.man",
        format!("{pre}const fn cf(f: fn(i64) -> i64) i64 {{\n    return f(1i64)\n}}\nconst X: i64 = cf(inc)\nfn main() i64 {{ return 0i64 }}\n"),
        "E-UNSUPPORTED",
    ));
    cases.push((
        "n4_mut_zero_read.man",
        "const Z: *mut i64 = 0i64 as *mut i64\nfn main() i64 {\n    let p: *mut i64 = Z\n    return 0i64\n}\n".to_string(),
        "E-UNSUPPORTED",
    ));
    cases.push((
        "n5_null_int.man",
        "const Z: *const i64 = 0i64\nfn main() i64 { return 0i64 }\n".to_string(),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n6_static_fn_int.man",
        format!("{pre}static mut SF: fn(i64) -> i64 = 5i64\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n7_fn_array_elem.man",
        format!("{pre}const F: fn(i64) -> i64 = inc\nstatic T: [fn(i64) -> i64; 2] = [F, 5i64]\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n8_fnptr_from_ref.man",
        format!("{pre}const F: fn(i64) -> i64 = &inc\nfn main() i64 {{ return 0i64 }}\n"),
        "E-TYPE-MISMATCH",
    ));
    for (name, body, code) in cases {
        let s = source("cfn_neg", name, &format!("{HDR}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R29（GL-11a/GAP-28）：`*mut` 非零静态初值——`static mut P: *mut i64 = X` / `= &mut (*X)`（写回经 `**P`）/
/// `= &mut (*B)[1]` / `= &mut (*SX).b` / `= &mut (*M)[1][0]` / `[*mut i64; 2] = [X, Y]` / `[&mut (*B)[0], &mut (*B)[2]]` /
/// `= B`（整数组）/ `&(*X)` → `*const i64`；两路 `--run` exit 0 + IR 全局形状（`ptr @X` / GEP 常量 / `[N x ptr]`）。
#[test]
fn static_mut_pointer_initializers() {
    prepare("mptr_pos");
    let home = target_home("mptr_pos");
    let text = format!(
        r#"{HDR}
static mut X: i64 = 5i64
static mut Y: i64 = 11i64
static mut B: [u8; 3] = [104u8, 105u8, 33u8]
static mut M: [[u8; 2]; 2] = [[1u8, 2u8], [3u8, 4u8]]

struct S {{
    a: i64,
    b: i64
}}
static mut SX: S = S(3i64, 4i64)

static mut P_X: *mut i64 = X
static mut P_R: *mut i64 = &mut (*X)
static mut P_B: *mut [u8; 3] = B
static mut P_E: *mut u8 = &mut (*B)[1]
static mut P_F: *mut i64 = &mut (*SX).b
static mut P_M: *mut u8 = &mut (*M)[1][0]
static mut PA: [*mut i64; 2] = [X, Y]
static mut PE: [*mut u8; 2] = [&mut (*B)[0], &mut (*B)[2]]
static mut PC: *const i64 = &(*X)

fn main() i64 {{
    let mut x: i64 = 0i64
    unsafe {{ x = **P_X }}
    if x != 5i64 {{ return 1i64 }}
    unsafe {{ **P_X = 9i64 }}
    unsafe {{ x = *X }}
    if x != 9i64 {{ return 2i64 }}
    unsafe {{ **P_R = 13i64 }}
    unsafe {{ x = *X }}
    if x != 13i64 {{ return 3i64 }}
    unsafe {{ x = **PC }}
    if x != 13i64 {{ return 4i64 }}
    let mut e: u8 = 0u8
    unsafe {{ e = **P_E }}
    if e != 105u8 {{ return 5i64 }}
    unsafe {{ **P_E = 77u8 }}
    unsafe {{ e = (*B)[1] }}
    if e != 77u8 {{ return 6i64 }}
    unsafe {{ x = **P_F }}
    if x != 4i64 {{ return 7i64 }}
    unsafe {{ **P_F = 44i64 }}
    unsafe {{ x = (*SX).b }}
    if x != 44i64 {{ return 8i64 }}
    unsafe {{ e = **P_M }}
    if e != 3u8 {{ return 9i64 }}
    unsafe {{ x = *((*PA)[1]) }}
    if x != 11i64 {{ return 10i64 }}
    unsafe {{ e = *((*PE)[1]) }}
    if e != 33u8 {{ return 11i64 }}
    unsafe {{ x = (**P_B)[2] as i64 }}
    if x != 33i64 {{ return 12i64 }}
    return 0i64
}}
"#,
        HDR = HDR
    );
    let f = source("mptr_pos", "static_mut_ptr_pos.man", &text);
    let (c, _o, err) = run_in(&home, &["--check", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应过：{err}");
    let (c, _o, err) = run_in(&home, &["--run", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{err}");
    let (c, ir, err) = run_in(&home, &["--emit-ir", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-ir 应过：{err}");
    assert!(
        ir.contains("@P_X = internal global ptr @X"),
        "`= X` 应发 `ptr @X`：\n{ir}"
    );
    assert!(
        ir.contains("@P_R = internal global ptr @X"),
        "`= &mut (*X)` 应发 `ptr @X`：\n{ir}"
    );
    assert!(
        ir.contains("@P_B = internal global ptr @B"),
        "`= B`（整数组）应发 `ptr @B`：\n{ir}"
    );
    assert!(
        ir.contains("@P_E = internal global ptr getelementptr inbounds (i8, ptr @B, i64 1)"),
        "`&mut (*B)[1]` 应发 GEP 偏移 1：\n{ir}"
    );
    assert!(
        ir.contains("@P_F = internal global ptr getelementptr inbounds (i8, ptr @SX, i64 8)"),
        "`&mut (*SX).b` 应发 GEP 偏移 8：\n{ir}"
    );
    assert!(
        ir.contains("@P_M = internal global ptr getelementptr inbounds (i8, ptr @M, i64 2)"),
        "`&mut (*M)[1][0]` 应发 GEP 偏移 2：\n{ir}"
    );
    assert!(
        ir.contains("@PA = internal global [2 x ptr] [ptr @X, ptr @Y]"),
        "`[X, Y]` 应发 `[2 x ptr] [ptr @X, ptr @Y]`：\n{ir}"
    );
    assert!(
        ir.contains("@PE = internal global [2 x ptr] [ptr @B, ptr getelementptr inbounds (i8, ptr @B, i64 2)]"),
        "`[&mut (*B)[0], &mut (*B)[2]]` 应发重定位数组：\n{ir}"
    );
    assert!(
        ir.contains("@PC = internal global ptr @X"),
        "`&(*X)` → `*const i64` 应发 `ptr @X`：\n{ir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R29 续（边界/负例）：不可变 raw-ptr static `E-STATIC-NOT-SYNC`；不可变 `static` 取 `&mut`
/// （初值内与函数内、字段/整体）→ `E-ASSIGN-IMMUTABLE`；`&(*X)` 给 `*mut`/`= X`（不可变）给 `*mut`/`= 5i64`
/// → `E-TYPE-MISMATCH`；`static mut Q: i64 = *X`（读 static mut 值）→ `E-UNSUPPORTED`；
/// `const P: *mut i64 = X` → `E-UNSAFE-REQUIRED`。
#[test]
#[allow(clippy::vec_init_then_push)]
fn static_mut_pointer_and_immut_boundaries() {
    prepare("mptr_neg");
    let home = target_home("mptr_neg");
    let mut cases: Vec<(&str, String, &str)> = Vec::with_capacity(9);
    cases.push((
        "n1_immut_mut_ptr_static.man",
        "static mut X: i64 = 5i64\nstatic P: *mut i64 = &mut (*X)\nfn main() i64 { return 0i64 }\n"
            .to_string(),
        "E-STATIC-NOT-SYNC",
    ));
    cases.push((
        "n2_refmut_immut_static_init.man",
        "static X: i64 = 5i64\nstatic mut P: *mut i64 = &mut (*X)\nfn main() i64 { return 0i64 }\n"
            .to_string(),
        "E-ASSIGN-IMMUTABLE",
    ));
    cases.push((
        "n3_refmut_immut_static_fn.man",
        "static X: i64 = 5i64\nfn main() i64 {\n    let p: &mut i64 = &mut (*X)\n    return 0i64\n}\n".to_string(),
        "E-ASSIGN-IMMUTABLE",
    ));
    cases.push((
        "n4_refmut_immut_static_field.man",
        "struct S { a: i64, b: i64 }\nstatic X: S = S(3i64, 4i64)\nfn main() i64 {\n    let p: &mut i64 = &mut (*X).b\n    return 0i64\n}\n".to_string(),
        "E-ASSIGN-IMMUTABLE",
    ));
    cases.push((
        "n5_refref_to_mut_ptr.man",
        "static mut X: i64 = 5i64\nstatic mut P: *mut i64 = &(*X)\nfn main() i64 { return 0i64 }\n"
            .to_string(),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n6_immut_static_to_mut_ptr.man",
        "static X: i64 = 5i64\nstatic mut P: *mut i64 = X\nfn main() i64 { return 0i64 }\n"
            .to_string(),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n7_int_to_mut_ptr.man",
        "static mut P: *mut i64 = 5i64\nfn main() i64 { return 0i64 }\n".to_string(),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n8_read_mut_in_init.man",
        "static mut X: i64 = 5i64\nstatic mut Q: i64 = *X\nfn main() i64 { return 0i64 }\n"
            .to_string(),
        "E-UNSUPPORTED",
    ));
    cases.push((
        "n9_const_mut_ptr_from_static.man",
        "static mut X: i64 = 5i64\nconst P: *mut i64 = X\nfn main() i64 { return 0i64 }\n"
            .to_string(),
        "E-UNSAFE-REQUIRED",
    ));
    for (name, body, code) in cases {
        let s = source("mptr_neg", name, &format!("{HDR}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B3-R3（GL-11a/GAP-28）：**static 前向引用**——初值可以引用**源码里更晚出现**的 static（取地址/重定位）：
/// `static mut P_X: *mut i64 = X`（X 在后）、`= &mut (*Y)`、`[*mut i64; 2] = [X, Y]`、`&mut (*SX).b`（SX 在后）。
/// `--run` 读写回（`**P_R = 13` → `*Y`=13、`*((*PA)[1])`=13；`**P_F = 44` → `(*SX).b`=44）；
/// `--emit-ir`：`@P_X = internal global ptr @X` / `@PA = ... [ptr @X, ptr @Y]` / `@P_F = ... getelementptr ... @SX, i64 8`；
/// 且前向指针全局在目标全局**之前**发射（LLVM 允许前向引用）。
#[test]
fn static_forward_references() {
    prepare("sfwd_pos");
    let home = target_home("sfwd_pos");
    let text = format!(
        r#"{HDR}
struct S {{
    a: i64,
    b: i64
}}
static mut P_X: *mut i64 = X
static mut P_R: *mut i64 = &mut (*Y)
static mut PA: [*mut i64; 2] = [X, Y]
static mut P_F: *mut i64 = &mut (*SX).b
static mut X: i64 = 5i64
static mut Y: i64 = 11i64
static mut SX: S = S(3i64, 4i64)

fn main() i64 {{
    let mut x: i64 = 0i64
    unsafe {{ x = **P_X }}
    if x != 5i64 {{ return 1i64 }}
    unsafe {{ x = **P_R }}
    if x != 11i64 {{ return 2i64 }}
    unsafe {{ **P_R = 13i64 }}
    unsafe {{ x = *Y }}
    if x != 13i64 {{ return 3i64 }}
    unsafe {{ x = *((*PA)[1]) }}
    if x != 13i64 {{ return 4i64 }}
    unsafe {{ x = **P_F }}
    if x != 4i64 {{ return 5i64 }}
    unsafe {{ **P_F = 44i64 }}
    unsafe {{ x = (*SX).b }}
    if x != 44i64 {{ return 6i64 }}
    return 0i64
}}
"#,
        HDR = HDR
    );
    let f = source("sfwd_pos", "static_fwd_pos.man", &text);
    let (c, _o, err) = run_in(&home, &["--check", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应过：{err}");
    let (c, _o, err) = run_in(&home, &["--run", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{err}");
    let (c, ir, err) = run_in(&home, &["--emit-ir", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-ir 应过：{err}");
    assert!(
        ir.contains("@P_X = internal global ptr @X"),
        "前向 `= X` 应发 `ptr @X`：\n{ir}"
    );
    assert!(
        ir.contains("@P_R = internal global ptr @Y"),
        "前向 `&mut (*Y)` 应发 `ptr @Y`：\n{ir}"
    );
    assert!(
        ir.contains("@PA = internal global [2 x ptr] [ptr @X, ptr @Y]"),
        "前向数组 `[X, Y]` 应发重定位数组：\n{ir}"
    );
    assert!(
        ir.contains("@P_F = internal global ptr getelementptr inbounds (i8, ptr @SX, i64 8)"),
        "前向 `&mut (*SX).b` 应发 GEP 偏移 8：\n{ir}"
    );
    let p_px = ir
        .find("@P_X = internal global ptr @X")
        .unwrap_or(usize::MAX);
    let p_x = ir.find("@X = internal global i64 5").unwrap_or(0);
    assert!(
        p_px < p_x,
        "前向指针全局应在目标全局之前发射（LLVM 允许前向引用）：\n{ir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B3-R3 续（GAP-28 边界）：前向引用仍守既有规则——目标类型不符 `E-TYPE-MISMATCH`；前向目标为不可变
/// static 时 `&mut (*B)` `E-ASSIGN-IMMUTABLE`；未定义名字 `E-RESOLVE-UNDEFINED`；前向读取 static **值**
/// 仍 `E-UNSUPPORTED`（只放行取地址/重定位）；不可变 raw-ptr static 仍 `E-STATIC-NOT-SYNC`（前向指针静态须 `static mut`）。
#[test]
#[allow(clippy::vec_init_then_push)]
fn static_forward_reference_boundaries() {
    prepare("sfwd_neg");
    let home = target_home("sfwd_neg");
    let mut cases: Vec<(&str, String, &str)> = Vec::with_capacity(5);
    cases.push((
        "n1_fwd_wrong_type.man",
        "static mut P: *mut i64 = B\nstatic mut B: u8 = 1u8\nfn main() i64 { return 0i64 }\n"
            .to_string(),
        "E-TYPE-MISMATCH",
    ));
    cases.push((
        "n2_fwd_refmut_to_immut.man",
        "static mut P: *mut i64 = &mut (*B)\nstatic B: i64 = 7i64\nfn main() i64 { return 0i64 }\n"
            .to_string(),
        "E-ASSIGN-IMMUTABLE",
    ));
    cases.push((
        "n3_fwd_undef.man",
        "static mut P: *mut i64 = QQ\nstatic mut B: i64 = 7i64\nfn main() i64 { return 0i64 }\n"
            .to_string(),
        "E-RESOLVE-UNDEFINED",
    ));
    cases.push((
        "n4_fwd_read_value.man",
        "static mut Q: i64 = *B\nstatic mut B: i64 = 7i64\nfn main() i64 { return 0i64 }\n"
            .to_string(),
        "E-UNSUPPORTED",
    ));
    cases.push((
        "n5_fwd_immut_ptr_not_sync.man",
        "static PC: *const i64 = &(*B)\nstatic B: i64 = 7i64\nfn main() i64 { return 0i64 }\n"
            .to_string(),
        "E-STATIC-NOT-SYNC",
    ));
    for (name, body, code) in cases {
        let s = source("sfwd_neg", name, &format!("{HDR}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B3-R12（GL-11a/GAP-28）：**函数指针常量值全链 + `const fn` 内/返回函数指针值 + 指针别名链**——
/// ① 任意深度常量别名链 `F ← G ← H ← K`：`p = K`、`apply(K, 41)`、`static mut SF = K`、`[K, dec]`；
/// ② `const fn pick(x) fn(..) -> .. { if x > 0 { return inc } return dec }` + `const P = pick(1i64)`；
/// ③ `const fn pick2(f, g, which) fn(..) -> .. { return f/g }` + `pick2(inc, dec, 1/0)`；
/// ④ `const fn` 内 `let f: fn(..) = inc`；⑤ 指针别名链 `P ← Q ← R` 作 `static mut SP`/读/解引用。
/// `--check`/`--run` 0 + IR 形状（`@SF`/`@T` 的 `@l.inc`/`@l.dec` 重定位）。
#[test]
fn const_fn_pointer_alias_chains_and_const_fn_values() {
    prepare("cfn_chain");
    let home = target_home("cfn_chain");
    let text = format!(
        r#"{HDR}
static N: i64 = 7i64
fn inc(x: i64) i64 {{
    return x + 1i64
}}
fn dec(x: i64) i64 {{
    return x - 1i64
}}
const F: fn(i64) -> i64 = inc
const G: fn(i64) -> i64 = F
const H: fn(i64) -> i64 = G
const K: fn(i64) -> i64 = H
const fn pick(x: i64) fn(i64) -> i64 {{
    if x > 0i64 {{ return inc }}
    return dec
}}
const P: fn(i64) -> i64 = pick(1i64)
const Q: fn(i64) -> i64 = pick(0i64)
const fn pick2(f: fn(i64) -> i64, g: fn(i64) -> i64, which: i64) fn(i64) -> i64 {{
    if which > 0i64 {{ return f }}
    return g
}}
const P2: fn(i64) -> i64 = pick2(H, dec, 1i64)
const Q2: fn(i64) -> i64 = pick2(H, dec, 0i64)
const fn local_fn() i64 {{
    let f: fn(i64) -> i64 = inc
    return 1i64
}}
const LOCAL: i64 = local_fn()
static mut SF: fn(i64) -> i64 = K
static T: [fn(i64) -> i64; 2] = [K, dec]
const P_N: *const i64 = N
const P_Q: *const i64 = P_N
const P_R: *const i64 = P_Q
static mut SP: *const i64 = P_R

fn apply(f: fn(i64) -> i64, x: i64) i64 {{
    return f(x)
}}

fn main() i64 {{
    let mut p: fn(i64) -> i64 = K
    if p(41i64) != 42i64 {{ return 1i64 }}
    p = P
    if p(41i64) != 42i64 {{ return 2i64 }}
    p = Q
    if p(43i64) != 42i64 {{ return 3i64 }}
    p = P2
    if p(41i64) != 42i64 {{ return 4i64 }}
    p = Q2
    if p(43i64) != 42i64 {{ return 5i64 }}
    if apply(K, 41i64) != 42i64 {{ return 6i64 }}
    if apply(H, 41i64) != 42i64 {{ return 7i64 }}
    unsafe {{ p = *SF }}
    if p(41i64) != 42i64 {{ return 8i64 }}
    unsafe {{ p = (*T)[0] }}
    if p(41i64) != 42i64 {{ return 9i64 }}
    unsafe {{ p = (*T)[1] }}
    if p(43i64) != 42i64 {{ return 10i64 }}
    if LOCAL != 1i64 {{ return 11i64 }}
    let q: *const i64 = P_R
    let mut x: i64 = 0i64
    unsafe {{ x = *q }}
    if x != 7i64 {{ return 12i64 }}
    let mut y: i64 = 0i64
    unsafe {{ y = *(*SP) }}
    if y != 7i64 {{ return 13i64 }}
    return 0i64
}}
"#,
        HDR = HDR
    );
    let f = source("cfn_chain", "const_fnptr_chain.man", &text);
    let (c, _o, err) = run_in(&home, &["--check", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应过：{err}");
    let (c, _o, err) = run_in(&home, &["--run", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{err}");
    let (c, ir, err) = run_in(&home, &["--emit-ir", f.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-ir 应过：{err}");
    assert!(
        ir.contains("@SF = internal global ptr @l.inc"),
        "`static mut SF = K`（三层别名）应发 `ptr @l.inc`：\n{ir}"
    );
    assert!(
        ir.contains("@T = internal constant [2 x ptr] [ptr @l.inc, ptr @l.dec]"),
        "`[K, dec]` 应发 `[2 x ptr] [ptr @l.inc, ptr @l.dec]`：\n{ir}"
    );
    assert!(
        ir.contains("ptr @l.dec"),
        "`pick(0i64)`/`(*T)[1]` 应出现 `@l.dec`：\n{ir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 2027-01-01 GL-11a：`const fn` 经函数指针调用（参数/局部/别名/调用返回/数组元素/结构体字段）+ 常量聚合内函数指针
/// 运行期读取（`const FNS: [fn(..); 2]`、`const H: Holder`）并间接调用。
#[test]
fn const_fn_indirect_function_pointer_calls() {
    prepare("cind");
    let home = target_home("cind");
    // A) 参数 / 局部 / 别名 / 调用返回函数指针再间接调用。
    let a = format!(
        "{HDR}{}",
        r#"const fn inc(x: i64) i64 { return x + 1i64 }
const fn dec(x: i64) i64 { return x - 1i64 }
const fn cf(f: fn(i64) -> i64, x: i64) i64 { return f(x) }
const fn cf_local() i64 {
    let f: fn(i64) -> i64 = inc
    return f(7i64)
}
const fn cf_alias(f: fn(i64) -> i64) i64 {
    let g = f
    return g(5i64)
}
const fn pick(x: i64) fn(i64) -> i64 {
    if x > 0i64 { return inc }
    return dec
}
const fn call_pick() i64 {
    let f = pick(1i64)
    return f(5i64)
}
const G: fn(i64) -> i64 = inc
const A: i64 = cf(inc, 41i64)
const B: i64 = cf(dec, 10i64)
const C: i64 = cf_local()
const D: i64 = cf_alias(G)
const E: i64 = call_pick()
fn main() i64 {
    if A != 42i64 { return 1i64 }
    if B != 9i64 { return 2i64 }
    if C != 8i64 { return 3i64 }
    if D != 6i64 { return 4i64 }
    if E != 6i64 { return 5i64 }
    return 0i64
}
"#
    );
    let src = source("cind", "const_indirect_a.man", &a);
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "const fn 间接调用 A 应返回 0：stdout={out} stderr={err}"
    );

    // B) 常量函数指针数组元素 / 结构体字段间接调用 + 运行期读取常量聚合并间接调用。
    let b = format!(
        "{HDR}{}",
        r#"const fn inc(x: i64) i64 { return x + 1i64 }
const fn dec(x: i64) i64 { return x - 1i64 }
const FNS: [fn(i64) -> i64; 2] = [inc, dec]
const fn cf_arr(i: i64, x: i64) i64 {
    let f: fn(i64) -> i64 = FNS[i]
    return f(x)
}
struct Holder {
    f: fn(i64) -> i64,
    k: i64,
}
const H: Holder = Holder(dec, 3i64)
const fn cf_field(x: i64) i64 {
    let g = H.f
    return g(x)
}
const FA: i64 = cf_arr(1i64, 10i64)
const FH: i64 = cf_field(10i64)
fn main() i64 {
    if FA != 9i64 { return 1i64 }
    if FH != 9i64 { return 2i64 }
    let f: fn(i64) -> i64 = FNS[0]
    if f(41i64) != 42i64 { return 3i64 }
    let h: fn(i64) -> i64 = FNS[1]
    if h(10i64) != 9i64 { return 4i64 }
    let s: Holder = H
    let k: fn(i64) -> i64 = s.f
    if k(10i64) != 9i64 { return 5i64 }
    if s.k != 3i64 { return 6i64 }
    return 0i64
}
"#
    );
    let src = source("cind", "const_indirect_b.man", &b);
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "const fn 间接调用 B 应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}
