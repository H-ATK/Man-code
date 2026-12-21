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
    let d = std::env::temp_dir().join("lanc-const-strings").join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir().join("lanc-const-strings").join(tag);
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
        "static &str 全局应发 `{{ ptr @.str.N, i64 len }}`：\n{ir}"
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
        "n3_const_ptr_static.man",
        "static N: i64 = 7i64\nconst PC: *const i64 = N\nfn main() i64 { return 0i64 }\n"
            .to_string(),
        "E-UNSUPPORTED",
    ));
    cases.push((
        "n4_mut_target.man",
        "static mut B: [u8; 3] = [104u8, 105u8, 33u8]\nstatic mut P: *const u8 = &(*B)[1]\nfn main() i64 { return 0i64 }\n".to_string(),
        "E-UNSAFE-REQUIRED",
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
        "n7_ptr_array_init.man",
        "static N: i64 = 7i64\nstatic mut PS: [*const i64; 2] = [N, N]\nfn main() i64 { return 0i64 }\n".to_string(),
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
