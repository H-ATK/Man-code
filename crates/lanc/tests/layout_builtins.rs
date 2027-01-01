//! GL-11a 主线 R8（2026-12-19）：布局内建 `size_of::<T>()` / `align_of::<T>()` / `offset_of(T, field)`（BI-12/13/14）。
//!
//! 覆盖：
//! - 编译期常量：`const`/`static` 初值、`const _: () = assert(...)`（R7 目标形态 `assert(size_of::<S>() == 24)`）、
//!   运行期表达式/函数内使用、与 `usize`/无后缀字面量比较/算术；
//! - 布局来源唯一：`l-types::layout_of` / `field_by_name`——普通结构体、`#[repr(packed)]`、`#[repr(align(16))]`、
//!   数组/指针/枚举/`Option<i64>`/`()`；
//! - 边界：未知字段 → `E-FIELD-UNKNOWN`；非结构体/枚举 → `E-TYPE-MISMATCH`；`Format` 无布局（且不可命名）→ `E-TYPE-UNKNOWN`；
//!   未知类型 → `E-TYPE-UNKNOWN`；类型错 → `E-TYPE-MISMATCH`；布局断言假 → `E-ASSERT-FAILED`；
//!   缺 `()`/`,` → parser 报错。
//! - 注：数组长度/长度上下文里的布局内建自 **R9** 起可用（`tests/layout_in_len.rs`；本文件原本的 2 个
//!   “长度上下文 E-UNSUPPORTED”负例已迁为正向测试）；自引用/循环依赖仍报错，见 `layout_in_len.rs`。
//! - 2027-01-01：`offset_of` 支持嵌套结构体字段路径（`offset_of(Outer, mid.inner.b)`）与元组/元组结构体
//!   数字字段（`offset_of(Pair, 0)`/`offset_of(Wrapper, pair.1)`；含泛型实例与 `#[repr(packed)]`）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-layout-builtins-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-layout-home-{tag}"));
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

const CONST_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

struct Mixed {
    a: u8,
    b: u64,
    c: u32,
    d: u8,
}

#[repr(packed)]
struct Packed {
    a: u8,
    b: u64,
}

#[repr(align(16))]
struct Aligned {
    a: i64,
}

enum Color {
    Red,
    Green,
}

const SZ: usize = size_of::<Point>()
const AL: usize = align_of::<Point>()
const OFF: usize = offset_of(Point, y)
const CHECK: usize = size_of::<Point>() * 2usize
const MIX_SZ: usize = size_of::<Mixed>()
const MIX_B: usize = offset_of(Mixed, b)
const MIX_C: usize = offset_of(Mixed, c)
const MIX_D: usize = offset_of(Mixed, d)
const PK_SZ: usize = size_of::<Packed>()
const PK_AL: usize = align_of::<Packed>()
const PK_B: usize = offset_of(Packed, b)
const AL_SZ: usize = size_of::<Aligned>()
const AL_AL: usize = align_of::<Aligned>()
const ARR_SZ: usize = size_of::<[u64; 3]>()
const PTR_SZ: usize = size_of::<*mut u8>()
const OPT_SZ: usize = size_of::<Option<i64>>()
const ENUM_SZ: usize = size_of::<Color>()
const UNIT_SZ: usize = size_of::<()>()

const _: () = assert(size_of::<Point>() == 16)
const _: () = assert(align_of::<Point>() == 8)
const _: () = assert(offset_of(Point, x) == 0)
const _: () = assert(offset_of(Point, y) == 8)
const _: () = assert(size_of::<Mixed>() == 24)
const _: () = assert(align_of::<Mixed>() == 8)
const _: () = assert(offset_of(Mixed, a) == 0)
const _: () = assert(offset_of(Mixed, b) == 8)
const _: () = assert(offset_of(Mixed, c) == 16)
const _: () = assert(offset_of(Mixed, d) == 20)
const _: () = assert(size_of::<Packed>() == 9)
const _: () = assert(align_of::<Packed>() == 1)
const _: () = assert(offset_of(Packed, b) == 1)
const _: () = assert(size_of::<Aligned>() == 16)
const _: () = assert(align_of::<Aligned>() == 16)
const _: () = assert(size_of::<[u64; 3]>() == 24)
const _: () = assert(align_of::<[u8; 3]>() == 1)
const _: () = assert(size_of::<*mut u8>() == 8)
const _: () = assert(size_of::<Option<i64>>() == 16)
const _: () = assert(align_of::<Option<i64>>() == 8)
const _: () = assert(size_of::<Color>() == 4)
const _: () = assert(align_of::<Color>() == 4)
const _: () = assert(size_of::<()>() == 0)
const _: () = assert(CHECK == 32)

fn main() i64 {
    let sz: usize = SZ
    let al: usize = AL
    let off: usize = OFF
    if sz != 16usize || al != 8usize || off != 8usize { return 1i64 }
    if MIX_SZ != 24usize || MIX_B != 8usize || MIX_C != 16usize || MIX_D != 20usize { return 2i64 }
    if PK_SZ != 9usize || PK_AL != 1usize || PK_B != 1usize { return 3i64 }
    if AL_SZ != 16usize || AL_AL != 16usize { return 4i64 }
    if ARR_SZ != 24usize || PTR_SZ != 8usize || OPT_SZ != 16usize || ENUM_SZ != 4usize || UNIT_SZ != 0usize { return 5i64 }
    if size_of::<Point>() != 16 { return 6i64 }
    if align_of::<Point>() != 8 { return 7i64 }
    if offset_of(Point, y) != 8 { return 8i64 }
    if offset_of(Mixed, c) + offset_of(Mixed, d) != 36 { return 9i64 }
    return 0i64
}
"#;

const RUNTIME_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

struct Mixed {
    a: u8,
    b: u64,
    c: u32,
    d: u8,
}

static mut G_SZ: usize = size_of::<Mixed>()
static mut G_OFF: usize = offset_of(Mixed, c)
static mut G_AL: usize = align_of::<Point>()

fn total() usize {
    return size_of::<Mixed>() + offset_of(Mixed, c)
}

fn main() i64 {
    let n: usize = size_of::<Mixed>()
    if n != 24 { return 1i64 }
    if size_of::<[u16; 5]>() != 10 { return 2i64 }
    if align_of::<u64>() != 8 { return 3i64 }
    if offset_of(Point, y) != 8 { return 4i64 }
    if total() != 40 { return 5i64 }
    let x: usize = offset_of(Mixed, d)
    if x + 4usize != 24usize { return 6i64 }
    unsafe {
        if *G_SZ != 24usize || *G_OFF != 16usize || *G_AL != 8usize { return 7i64 }
    }
    return 0i64
}
"#;

#[test]
fn layout_builtins_const_and_asserts_run() {
    let src = source("layout_const.man", CONST_SRC);
    let home = target_home("const");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "布局内建常量/断言应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn layout_builtins_runtime_and_static_run() {
    let src = source("layout_runtime.man", RUNTIME_SRC);
    let home = target_home("runtime");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "布局内建运行期/static 使用应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn layout_builtin_boundaries_are_diagnostics() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "unknown_field.man",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nfn main() i64 {\n    let o: usize = offset_of(Point, z)\n    return 0i64\n}\n",
            "E-FIELD-UNKNOWN",
            "结构体没有字段 `z`",
        ),
        (
            "offset_on_enum.man",
            "enum Color {\n    Red,\n    Green,\n}\nfn main() i64 {\n    let o: usize = offset_of(Color, Red)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "必须是结构体",
        ),
        (
            "offset_on_int.man",
            "fn main() i64 {\n    let o: usize = offset_of(i64, x)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "必须是结构体",
        ),
        (
            "size_of_format.man",
            "fn main() i64 {\n    let n: usize = size_of::<Format>()\n    return 0i64\n}\n",
            "E-TYPE-UNKNOWN",
            "Format",
        ),
        (
            "size_of_unknown_type.man",
            "fn main() i64 {\n    let n: usize = size_of::<Missing>()\n    return 0i64\n}\n",
            "E-TYPE-UNKNOWN",
            "Missing",
        ),
        (
            "wrong_const_type.man",
            "const BAD: i64 = size_of::<i64>()\nfn main() i64 {\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "常量初值",
        ),
        (
            "assert_false_layout.man",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nconst _: () = assert(size_of::<Point>() == 15)\nfn main() i64 {\n    return 0i64\n}\n",
            "E-ASSERT-FAILED",
            "编译期断言失败",
        ),
        (
            "missing_call_parens.man",
            "fn main() i64 {\n    let n: usize = size_of::<i64>\n    return 0i64\n}\n",
            "E-PARSE-TOKEN",
            "这里需要`(`",
        ),
        (
            "missing_offset_comma.man",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nfn main() i64 {\n    let o: usize = offset_of(Point)\n    return 0i64\n}\n",
            "E-PARSE-TOKEN",
            "这里需要`,`",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source(name, text);
        let home = target_home("neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(err.contains(code), "{name} 应含 {code}：{err}");
        assert!(err.contains(needle), "{name} 应含「{needle}」：{err}");
    }
}

/// GL-11a（2027-01-01）：`offset_of` 嵌套结构体字段路径——`offset_of(Outer, mid.inner.b)` 逐段累加
/// `field_by_name` 偏移；普通/`#[repr(packed)]` 结构体均可用；const/assert/static/数组长度/运行期同源。
const NESTED_OFFSET_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Inner { a: u16, b: u64, c: u8 }
struct Mid { pad: u8, inner: Inner, k: u32 }
struct Outer { head: u64, mid: Mid, tail: u8 }
#[repr(packed)]
struct PInner { a: u8, b: u64 }
struct POuter { head: u32, p: PInner, tail: u8 }
const O_MID: usize = offset_of(Outer, mid)
const O_INNER: usize = offset_of(Outer, mid.inner)
const O_B: usize = offset_of(Outer, mid.inner.b)
const O_C: usize = offset_of(Outer, mid.inner.c)
const O_K: usize = offset_of(Outer, mid.k)
const O_TAIL: usize = offset_of(Outer, tail)
const O_PB: usize = offset_of(POuter, p.b)
const _: () = assert(offset_of(Outer, mid.inner.b) == 24)
const _: () = assert(offset_of(POuter, p.b) == 5)
static S_OFF: usize = offset_of(Outer, mid.inner.c)
fn main() i64 {
    if O_MID != 8usize { return 1i64 }
    if O_INNER != 16usize { return 2i64 }
    if O_B != 24usize { return 3i64 }
    if O_C != 32usize { return 4i64 }
    if O_K != 40usize { return 5i64 }
    if O_TAIL != 48usize { return 6i64 }
    if O_PB != 5usize { return 7i64 }
    if offset_of(Mid, inner.c) != 24usize { return 8i64 }
    if offset_of(POuter, p.a) != 4usize { return 9i64 }
    let a: [u8; offset_of(Outer, mid.k)] = [0u8; offset_of(Outer, mid.k)]
    let b: [u8; offset_of(Mid, inner.b) - 8usize] = [7u8; offset_of(Mid, inner.b) - 8usize]
    if a[39] != 0u8 || b[7] != 7u8 { return 10i64 }
    if *S_OFF != 32usize { return 11i64 }
    if size_of::<Outer>() != 56usize { return 12i64 }
    if size_of::<Mid>() != 40usize { return 13i64 }
    return 0i64
}
"#;

#[test]
fn layout_builtins_nested_offset_run() {
    let src = source("layout_nested_off.man", NESTED_OFFSET_SRC);
    let home = target_home("nested_off");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "嵌套 offset_of（普通/packed）应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// GL-11a：嵌套 `offset_of` 负例——叶子/中间段缺字段、中间段非结构体、嵌套位域（运行期/const/长度）。
#[test]
fn layout_builtins_nested_offset_diagnostics() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "nested_missing_leaf.man",
            "struct Inner { a: u16, b: u64 }\nstruct Outer { mid: Inner, tail: u8 }\nfn main() i64 {\n    let o: usize = offset_of(Outer, mid.zz)\n    return 0i64\n}\n",
            "E-FIELD-UNKNOWN",
            "结构体没有字段 `zz`（`offset_of` 路径 `mid.zz`）",
        ),
        (
            "nested_missing_mid.man",
            "struct Inner { a: u16, b: u64 }\nstruct Outer { mid: Inner, tail: u8 }\nfn main() i64 {\n    let o: usize = offset_of(Outer, nope.x)\n    return 0i64\n}\n",
            "E-FIELD-UNKNOWN",
            "结构体没有字段 `nope`（`offset_of` 路径 `nope.x`）",
        ),
        (
            "nested_nonstruct_mid.man",
            "struct H { x: i64 }\nfn main() i64 {\n    let o: usize = offset_of(H, x.foo)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "字段路径 `x.foo` 的 `.foo` 基类型不是结构体",
        ),
        (
            "nested_bitfield_run.man",
            "struct BF { a: u8 : 3, b: u8 : 5 }\nstruct Wrap { bf: BF, x: u8 }\nfn main() i64 {\n    let o: usize = offset_of(Wrap, bf.a)\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "位域 `a` 没有独立字节偏移，不能用于 `offset_of`",
        ),
        (
            "nested_bitfield_const.man",
            "struct BF { a: u8 : 3, b: u8 : 5 }\nstruct Wrap { bf: BF, x: u8 }\nconst O: usize = offset_of(Wrap, bf.a)\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "位域 `a` 没有独立字节偏移，不能用于 `offset_of`",
        ),
        (
            "nested_bitfield_len.man",
            "struct BF { a: u8 : 3, b: u8 : 5 }\nstruct Wrap { bf: BF, x: u8 }\nfn main() i64 {\n    let a: [u8; offset_of(Wrap, bf.a)] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "位域 `a` 没有独立字节偏移，不能用于 `offset_of`",
        ),
        (
            "nested_missing_const.man",
            "struct Inner { a: u16, b: u64 }\nstruct Outer { mid: Inner, tail: u8 }\nconst O: usize = offset_of(Outer, mid.zz)\nfn main() i64 {\n    return 0i64\n}\n",
            "E-FIELD-UNKNOWN",
            "结构体没有字段 `zz`（`offset_of` 路径 `mid.zz`）",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source(name, text);
        let home = target_home("nested_neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(err.contains(code), "{name} 应含 {code}：{err}");
        assert!(err.contains(needle), "{name} 应含「{needle}」：{err}");
    }
}

/// GL-11a（2027-01-01）：`offset_of` 元组/元组结构体数字字段与嵌套数字段——`offset_of(Pair, 0/1/2)`、
/// `offset_of(Wrapper, pair.0/1/2)`、泛型元组结构体 `TP<i64>`/`W2<u8>`、packed 元组结构体；
/// const/assert/static/数组长度/运行期同源。
const TUPLE_OFFSET_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Pair(i64, u16, u8)
struct Wrapper { head: u8, pair: Pair, tail: u8 }
struct TP<T>(T, T)
struct W2<T> { p: TP<T>, x: u8 }
#[repr(packed)]
struct PP(u8, u64)
const O0: usize = offset_of(Pair, 0)
const O1: usize = offset_of(Pair, 1)
const O2: usize = offset_of(Pair, 2)
const OP0: usize = offset_of(Wrapper, pair.0)
const OP1: usize = offset_of(Wrapper, pair.1)
const OP2: usize = offset_of(Wrapper, pair.2)
const OP: usize = offset_of(Wrapper, pair)
const OT: usize = offset_of(Wrapper, tail)
const OPP: usize = offset_of(PP, 1)
const _: () = assert(offset_of(Pair, 1) == 8)
const _: () = assert(offset_of(Wrapper, pair.2) == 18)
const _: () = assert(offset_of(TP<i64>, 1) == 8)
const _: () = assert(offset_of(W2<i64>, p.1) == 8)
static S_OP1: usize = offset_of(Wrapper, pair.1)
fn main() i64 {
    if O0 != 0usize { return 1i64 }
    if O1 != 8usize { return 2i64 }
    if O2 != 10usize { return 3i64 }
    if OP != 8usize { return 4i64 }
    if OP0 != 8usize { return 5i64 }
    if OP1 != 16usize { return 6i64 }
    if OP2 != 18usize { return 7i64 }
    if OT != 24usize { return 8i64 }
    if OPP != 1usize { return 9i64 }
    if offset_of(TP<u8>, 1) != 1usize { return 10i64 }
    if offset_of(W2<u8>, p.1) != 1usize { return 11i64 }
    if *S_OP1 != 16usize { return 12i64 }
    let a: [u8; offset_of(Wrapper, pair.1)] = [0u8; offset_of(Wrapper, pair.1)]
    if a[15] != 0u8 { return 13i64 }
    if size_of::<Pair>() != 16usize { return 14i64 }
    return 0i64
}
"#;

#[test]
fn layout_builtins_tuple_struct_offset_run() {
    let src = source("layout_tuple_off.man", TUPLE_OFFSET_SRC);
    let home = target_home("tuple_off");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "元组结构体数字字段 offset_of 应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// GL-11a：元组结构体数字字段 `offset_of` 负例——数字越界/名字错/嵌套数字越界/命名结构体写数字/
/// 元组类型首参/非结构体中间段数字路径。
#[test]
fn layout_builtins_tuple_struct_offset_diagnostics() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "tuple_oob.man",
            "struct Pair(i64, u16, u8)\nfn main() i64 {\n    let o: usize = offset_of(Pair, 3)\n    return 0i64\n}\n",
            "E-FIELD-UNKNOWN",
            "结构体没有字段 `3`（`offset_of`）",
        ),
        (
            "tuple_named_bad.man",
            "struct Pair(i64, u16, u8)\nfn main() i64 {\n    let o: usize = offset_of(Pair, x)\n    return 0i64\n}\n",
            "E-FIELD-UNKNOWN",
            "结构体没有字段 `x`（`offset_of`）",
        ),
        (
            "nested_num_oob.man",
            "struct Pair(i64, u16, u8)\nstruct Wrapper { pair: Pair, tail: u8 }\nfn main() i64 {\n    let o: usize = offset_of(Wrapper, pair.5)\n    return 0i64\n}\n",
            "E-FIELD-UNKNOWN",
            "结构体没有字段 `5`（`offset_of` 路径 `pair.5`）",
        ),
        (
            "named_num.man",
            "struct Named { x: i64 }\nfn main() i64 {\n    let o: usize = offset_of(Named, 0)\n    return 0i64\n}\n",
            "E-FIELD-UNKNOWN",
            "结构体没有字段 `0`（`offset_of`）",
        ),
        (
            "tuple_type.man",
            "fn main() i64 {\n    let o: usize = offset_of((i64, u8), 0)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`offset_of` 的第一个参数必须是结构体类型（实际不是结构体）",
        ),
        (
            "nonstruct_num_path.man",
            "struct W { n: i64 }\nfn main() i64 {\n    let o: usize = offset_of(W, n.0)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "字段路径 `n.0` 的 `.0` 基类型不是结构体",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source(name, text);
        let home = target_home("tuple_off_neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(err.contains(code), "{name} 应含 {code}：{err}");
        assert!(err.contains(needle), "{name} 应含「{needle}」：{err}");
    }
}
