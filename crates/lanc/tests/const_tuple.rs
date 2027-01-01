//! GL-11a（GAP-28）：`const`/`static` 元组值（2027-01-01）。
//!
//! 语义：
//! - `const`/`static` 元组初值按元组类型逐元素求值（`GlobalInit::Aggregate`），支持嵌套、
//!   别名、`const fn` 构造/参数/字段读、混合元素（整数/`&str`/`bool`/`char`）、结构体字段内的元组；
//! - 运行时读取 `const` 元组 → `Aggregate` 物化；`static` 元组全局初值按元组 LLVM 布局发射
//!   （`{ i64 10, i64 20 }`，不是 `zeroinitializer`）；`*T` 读取需 `unsafe`；
//! - 既有类型/字段检查保持：元组字段越界 `E-FIELD-UNKNOWN`、元素类型/元数不匹配 `E-TYPE-MISMATCH`。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-consttup-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-consttup-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_args(tag: &str, body: &str, extra: &[&str]) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = target_home(tag);
    let mut args: Vec<&str> = extra.to_vec();
    args.push("--run");
    args.push(p.to_str().expect("utf8"));
    let out = Command::new(lanc())
        .args(&args)
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --run");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn check(tag: &str, body: &str) -> (Option<i32>, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = target_home(tag);
    let out = Command::new(lanc())
        .args(["--check", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --check");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// const 元组：基本/嵌套/别名/混合元素/const fn 构造与参数/结构体字段；O0/O2 一致。
#[test]
fn const_tuple_reads_const_fn_and_struct_fields() {
    let body = r#"
const A: (i64, i64) = (1i64, 2i64)
const B: (i64, i64) = A
const N: ((i64, i64), i64) = ((3i64, 4i64), 5i64)
const fn mk(a: i64, b: i64) (i64, i64) {
    return (a + 10i64, b + 20i64)
}
const fn second(t: (i64, i64)) i64 {
    return t.1
}
const C: (i64, i64) = mk(1i64, 2i64)
const X: i64 = second(C)
const M: (i64, &str, bool, char) = (7i64, "hi", true, 'A')
struct H {
    p: (i64, i64),
    n: i64,
}
const H1: H = H((8i64, 9i64), 10i64)
fn main() i64 {
    print("a=@{A.0},@{A.1} b=@{B.0},@{B.1} n=@{N.0.1},@{N.1}\n")
    print("c=@{C.0},@{C.1} x=@{X} m=@{M.0},@{M.1},@{M.2},@{M.3} h=@{H1.p.0},@{H1.p.1},@{H1.n}\n")
    let u: (i64, i64) = A
    print("u=@{u.0},@{u.1}\n")
    return 0i64
}
"#;
    let (c, out, err) = run_args("read", body, &[]);
    assert_eq!(c, Some(0), "const 元组程序应成功：{out}{err}");
    assert!(
        out.contains("a=1,2 b=1,2 n=4,5"),
        "const 元组/嵌套/别名字段输出不对：{out:?}"
    );
    assert!(
        out.contains("c=11,22 x=22 m=7,hi,true,A h=8,9,10"),
        "const fn/混合元素/结构体字段输出不对：{out:?}"
    );
    assert!(out.contains("u=1,2"), "const 元组整体读取不对：{out:?}");

    let (c2, out2, err2) = run_args("read_o2", body, &["-O2"]);
    assert_eq!(c2, Some(0), "-O2 const 元组程序应成功：{out2}{err2}");
    assert!(
        out2.contains("a=1,2 b=1,2 n=4,5") && out2.contains("c=11,22 x=22"),
        "-O2 const 元组输出不对：{out2:?}"
    );
}

/// static 元组：非零全局初值（元组布局 `{ i64 10, i64 20 }`）、嵌套/混合、`*T` 读取。
#[test]
fn static_tuple_initializers_emit_nonzero_data() {
    let body = r#"
static SA: (i64, i64) = (10i64, 20i64)
static SN: ((i64, i64), i64) = ((30i64, 40i64), 50i64)
static SM: (i64, &str, bool) = (3i64, "hi", true)
fn main() i64 {
    let mut a: (i64, i64) = (0i64, 0i64)
    unsafe {
        a = *SA
    }
    print("a=@{a.0},@{a.1}\n")
    let mut n: ((i64, i64), i64) = ((0i64, 0i64), 0i64)
    unsafe {
        n = *SN
    }
    print("n=@{n.0.1},@{n.1}\n")
    let mut m: (i64, &str, bool) = (0i64, "", false)
    unsafe {
        m = *SM
    }
    print("m=@{m.0},@{m.1},@{m.2}\n")
    return 0i64
}
"#;
    let (c, out, err) = run_args("static", body, &[]);
    assert_eq!(c, Some(0), "static 元组程序应成功：{out}{err}");
    assert!(
        out.contains("a=10,20") && out.contains("n=40,50") && out.contains("m=3,hi,true"),
        "static 元组读取输出不对：{out:?}"
    );
    let (c2, out2, err2) = run_args("static_o2", body, &["-O2"]);
    assert_eq!(c2, Some(0), "-O2 static 元组程序应成功：{out2}{err2}");
    assert!(
        out2.contains("a=10,20") && out2.contains("m=3,hi,true"),
        "-O2 static 元组输出不对：{out2:?}"
    );

    // IR：static 元组必须发射真实初值（回归：此前 Aggregate 的 Tuple 分支缺失 → zeroinitializer）。
    let dir = prepare("static_ir");
    let src = dir.join("s.man");
    let ll = dir.join("s.ll");
    std::fs::write(&src, format!("{HDR}{body}")).expect("写源码");
    let home = target_home("static_ir");
    let o = Command::new(lanc())
        .args([
            "--emit-ir",
            src.to_str().expect("utf8"),
            "-o",
            ll.to_str().expect("utf8"),
        ])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        o.status.success(),
        "emit-ir 应成功：{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let ir = std::fs::read_to_string(&ll).expect("读 IR");
    assert!(
        ir.contains("@SA = internal constant { i64, i64 } { i64 10, i64 20 }"),
        "static 元组初值应发射真实数据（非 zeroinitializer）：\n{ir}"
    );
    assert!(
        ir.contains("@SN = internal constant { { i64, i64 }, i64 } { { i64, i64 } { i64 30, i64 40 }, i64 50 }"),
        "嵌套 static 元组初值发射不对：\n{ir}"
    );
}

/// `const fn` 内元组字段赋值：`t.0 = v`、复合赋值 `+=`/`-=`、嵌套字段 `t.0.1 = v`、从零元组写起。
#[test]
fn const_fn_tuple_field_assignment_and_compound() {
    let body = r#"
const fn bump(t: (i64, i64)) (i64, i64) {
    let mut t2: (i64, i64) = t
    t2.0 += 10i64
    t2.1 -= 1i64
    return t2
}
const fn nested(t: ((i64, i64), i64)) ((i64, i64), i64) {
    let mut t2: ((i64, i64), i64) = t
    t2.0.1 = 40i64
    return t2
}
const fn make(n: i64) (i64, i64) {
    let mut t: (i64, i64) = (0i64, 0i64)
    t.0 = n
    t.1 = n + 1i64
    return t
}
const A: (i64, i64) = bump((5i64, 6i64))
const B: ((i64, i64), i64) = nested(((1i64, 2i64), 3i64))
const C: (i64, i64) = make(9i64)
fn main() i64 {
    print("a=@{A.0},@{A.1} b=@{B.0.0},@{B.0.1},@{B.1} c=@{C.0},@{C.1}\n")
    return 0i64
}
"#;
    let (c, out, err) = run_args("assign", body, &[]);
    assert_eq!(c, Some(0), "const fn 元组字段赋值应成功：{out}{err}");
    assert!(
        out.contains("a=15,5 b=1,40,3 c=9,10"),
        "const fn 元组字段赋值/复合/嵌套输出不对：{out:?}"
    );
    let (c2, out2, err2) = run_args("assign_o2", body, &["-O2"]);
    assert_eq!(c2, Some(0), "-O2 const fn 元组字段赋值应成功：{out2}{err2}");
    assert!(
        out2.contains("a=15,5 b=1,40,3 c=9,10"),
        "-O2 输出不对：{out2:?}"
    );
}

/// 指针元组：`static mut`/嵌套/`const` 元组中的 `*const T` 元素（静态地址重定位），零指针元组。
#[test]
fn pointer_tuple_static_and_const_initializers() {
    let body = r#"
static X: i64 = 7i64
static mut MT: (*const i64, i64) = (X, 5i64)
static mut NT: ((*const i64, i64), i64) = ((X, 6i64), 7i64)
const CT: (*const i64, i64) = (X, 9i64)
const ZT: (*const i64, i64) = (0usize as *const i64, 4i64)
fn main() i64 {
    unsafe {
        let t = *MT
        let v = *(t.0)
        print("mt=@{v},@{t.1}\n")
        let n = *NT
        let nv = *(n.0.0)
        print("nt=@{nv},@{n.0.1},@{n.1}\n")
        let c = CT
        let cv = *(c.0)
        print("ct=@{cv},@{c.1}\n")
    }
    let z = ZT
    let zp = z.0 as usize
    print("zt=@{zp},@{z.1}\n")
    return 0i64
}
"#;
    let (c, out, err) = run_args("ptr", body, &[]);
    assert_eq!(c, Some(0), "指针元组程序应成功：{out}{err}");
    assert!(
        out.contains("mt=7,5") && out.contains("nt=7,6,7"),
        "static mut 指针元组/嵌套输出不对：{out:?}"
    );
    assert!(
        out.contains("ct=7,9") && out.contains("zt=0,4"),
        "const 指针元组/零指针输出不对：{out:?}"
    );
    let (c2, out2, err2) = run_args("ptr_o2", body, &["-O2"]);
    assert_eq!(c2, Some(0), "-O2 指针元组程序应成功：{out2}{err2}");
    assert!(
        out2.contains("mt=7,5") && out2.contains("ct=7,9") && out2.contains("zt=0,4"),
        "-O2 指针元组输出不对：{out2:?}"
    );
}

/// 既有诊断保持：元组字段越界 → `E-FIELD-UNKNOWN`；元素类型/元数不匹配 → `E-TYPE-MISMATCH`。
#[test]
fn const_tuple_keeps_field_and_type_diagnostics() {
    let cases = [
        (
            "oob",
            "const T: (i64, i64) = (1i64, 2i64)\nconst X: i64 = T.2\nfn main() i64 {\n    print(\"@{X}\\n\")\n    return 0i64\n}\n",
            "E-FIELD-UNKNOWN",
            "元组没有字段 `2`",
        ),
        (
            "bad_elem",
            "const T: (i64, i64) = (1i64, true)\nfn main() i64 {\n    print(\"@{T.0}\\n\")\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "元组元素需要 `i64`",
        ),
        (
            "bad_arity",
            "const T: (i64, i64) = (1i64,)\nfn main() i64 {\n    print(\"@{T.0}\\n\")\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "元组需要 `(i64, i64)`",
        ),
    ];
    for (tag, body, want_code, want_msg) in cases {
        let (c, err) = check(tag, body);
        assert_eq!(c, Some(1), "[{tag}] 应报错：{err}");
        assert!(
            err.contains(want_code) && err.contains(want_msg),
            "[{tag}] 应报 {want_code}（含 {want_msg:?}），实际：{err}"
        );
    }
}
