//! 2027-01-02 GL-11a：const 泛型实参/默认值中的 `const fn` 调用（简单控制流 v1）。
//!
//! 支持本文件非泛型 const fn：参数绑定、简单 `let x = ...`、简单 `if`/`else`、`while`/`loop`/
//! `for 整数范围`、`for` 数组遍历（数组字面量/重复/顶层 const 数组/const fn 返回数组/`&`·`&mut` 引用）、
//! 局部赋值/复合赋值、`break`/`continue`、标量 `match`（字面量/`_` + 守卫）、
//! `let` 元组/结构体解构（元素为标量常量；初值为元组/结构体字面量或返回它们的 const fn）、
//! `return ...`/尾表达式；函数作用域隔离且分支局部不外泄；递归有界、循环迭代预算 4096；
//! 实参/默认值/布局数组长度内均可用。聚合返回 const fn 另支持元组/结构体解构（元组：标识符/`_`/嵌套；
//! 结构体：`Pair { a, b }`/`字段: 模式`/嵌套结构体）与
//! `for` 数组遍历（数组字面量/重复/顶层 const 数组，含 const fn 返回数组与 `&`/`&mut` 引用）；`assert(cond[, msg])`、
//! `assert_eq(a, b[, msg])`/`assert_ne(a, b[, msg])` 语句与枚举 `match`（变体/载荷绑定/守卫）亦支持
//! （2027-01-02）；标量 const fn 函数体内局部数组/结构体/枚举（含枚举 `match`·`if let`）经聚合求值器回退
//! 亦支持（2027-01-02）；泛型 const fn 调用（全部泛型参数为 const；显式/默认实参、嵌套调用与聚合返回字段）
//! 2027-01-02 已支持；非 const 泛型函数/方法/普通函数仍显式拒绝。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-generic-fn-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run(tag: &str, body: &str, mode: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-const-generic-fn-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args([mode, p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn const_generic_fn_calls_run() {
    const SRC: &str = r#"
const fn add(a: usize, b: usize) usize {
    let c = a + b
    return c
}
const fn twice(x: usize) usize {
    return x * 2usize
}
const fn yes(flag: bool) bool {
    return flag
}
const fn maxv(a: usize, b: usize) usize {
    if a > b { return a }
    return b
}
const fn pick(x: usize) usize {
    if x == 0usize {
        return 10usize
    } else if x == 1usize {
        return 20usize
    } else {
        return 30usize
    }
    return 99usize
}
const fn sum_to(n: usize) usize {
    let mut i = 0usize
    let mut s = 0usize
    while i < n {
        s += i
        i += 1usize
    }
    return s
}
const fn sum_for(n: usize) usize {
    let mut t = 0usize
    for i in 0usize..n {
        t += i
    }
    return t
}
const fn sum_odd(n: usize) usize {
    let mut i = 0usize
    let mut s = 0usize
    while i < n {
        i += 1usize
        if i % 2usize == 0usize { continue }
        s += i
    }
    return s
}
const fn loop_break(n: usize) usize {
    let mut x = n
    loop {
        if x == 1usize { break }
        x -= 1usize
    }
    return x
}
const fn branch_assign(x: usize) usize {
    let mut r = 5usize
    if x > 0usize {
        r = 7usize
    } else {
        r = 9usize
    }
    return r
}
const fn find_ge(n: usize) usize {
    let mut i = 0usize
    while i < 100usize {
        if i * i >= n { return i }
        i += 1usize
    }
    return 0usize
}
const fn cls(x: usize) usize {
    return match x { 0usize => 10usize, 1usize => 20usize, _ => 30usize }
}
const fn cls_guard(x: usize, on: bool) usize {
    return match x { 1usize if on => 100usize, _ => 7usize }
}
const fn letmatch(x: usize) usize {
    let r = match x { 2usize => 4usize, _ => 5usize }
    return r + 1usize
}
const fn bcls(b: bool) usize {
    return match b { true => 1usize, _ => 2usize }
}
struct Pair {
    a: usize,
    b: usize
}
const fn mkpair(a: usize) Pair {
    let b = a + 1usize
    return Pair(a, b)
}
const PA: Pair = mkpair(2usize)
const fn mktup(a: usize) (usize, usize) {
    return (a, a + 2usize)
}
const TU: (usize, usize) = mktup(4usize)
const fn mktail(x: usize) Pair {
    return Pair(x * 2usize, x * 3usize)
}
const PT: Pair = mktail(3usize)
const fn mkarr(a: usize) [usize; 2] {
    return [a, a + 1usize]
}
const AR: [usize; 2] = mkarr(7usize)
const fn mkif(c: bool) Pair {
    if c {
        return Pair(1usize, 2usize)
    } else {
        return Pair(3usize, 4usize)
    }
    return Pair(5usize, 6usize)
}
const PI: Pair = mkif(true)
const PJ: Pair = mkif(false)
const fn mkmatch(x: usize) Pair {
    return match x {
        0usize => Pair(1usize, 2usize),
        _ => Pair(3usize, 4usize)
    }
}
const PM: Pair = mkmatch(0usize)
const PN: Pair = mkmatch(5usize)
const fn mkloop(n: usize) Pair {
    let mut i = 0usize
    let mut s = 0usize
    while i < n {
        s += i
        i += 1usize
    }
    return Pair(s, s + 1usize)
}
const PL: Pair = mkloop(4usize)
const fn mkfor(n: usize) Pair {
    let mut t = 0usize
    for i in 0usize..n {
        t += i
    }
    return Pair(t, n)
}
const PF: Pair = mkfor(3usize)
const fn mkfield(x: usize) Pair {
    let mut p = Pair(1usize, 2usize)
    p.a = x
    p.b = p.a + 1usize
    return p
}
const PX: Pair = mkfield(7usize)
const fn mkarr2(x: usize) (usize, usize) {
    let mut a = [1usize, 2usize]
    a[1] = x
    return (a[0], a[1] + 1usize)
}
const PTA: (usize, usize) = mkarr2(5usize)
const fn mkdestr(a: usize, b: usize) Pair {
    let (x, y) = (a + 1usize, b + 2usize)
    return Pair(x, y)
}
const PD: Pair = mkdestr(1usize, 2usize)
const fn mkdestr_call(a: usize) Pair {
    let (x, y) = mktup(a)
    return Pair(x, y)
}
const PC: Pair = mkdestr_call(3usize)
const fn mknest(a: usize) Pair {
    let (x, (y, _)) = (a, (a + 1usize, a + 2usize))
    return Pair(x, y)
}
const PNEST: Pair = mknest(5usize)
const fn mkforeach(x: usize) Pair {
    let arr = [1usize, 2usize, 3usize]
    let mut s = 0usize
    for v in arr {
        s += v
    }
    return Pair(s, s + x)
}
const PE: Pair = mkforeach(10usize)
const fn mkrepeat(x: usize) Pair {
    let arr = [3usize; 2usize]
    let mut s = 0usize
    for v in arr {
        s += v
    }
    return Pair(s, s + x)
}
const PR: Pair = mkrepeat(4usize)
const CSA: [usize; 3] = [4usize, 5usize, 6usize]
const fn mkforeach_const(x: usize) Pair {
    let mut s = 0usize
    for v in CSA {
        s += v
    }
    return Pair(s, x)
}
const PFC: Pair = mkforeach_const(2usize)
const fn mkforeach_fn(x: usize) Pair {
    let mut s = 0usize
    for v in mkarr(x) {
        s += v
    }
    return Pair(s, s + 1usize)
}
const PFA: Pair = mkforeach_fn(4usize)
const fn mkforeach_ctrl() Pair {
    let arr = [1usize, 2usize, 3usize, 4usize]
    let mut s = 0usize
    for v in arr {
        if v == 2usize { continue }
        if v == 4usize { break }
        s += v
    }
    return Pair(s, s + 1usize)
}
const PFCtrl: Pair = mkforeach_ctrl()
const fn mkforeach_scope() Pair {
    let v = 50usize
    let mut s = 0usize
    for v in [1usize, 2usize] {
        s += v
    }
    return Pair(s, v)
}
const PFS: Pair = mkforeach_scope()
const fn checked(x: usize) usize {
    assert(x > 0usize)
    return x
}
const fn mkasserted(x: usize) Pair {
    assert(x > 0usize, "x 必须大于 0")
    return Pair(x, x + 1usize)
}
const PAS: Pair = mkasserted(4usize)
const fn mkassertloop(n: usize) Pair {
    let mut i = 0usize
    while i < n {
        assert(i < 10usize)
        i += 1usize
    }
    return Pair(i, i + 1usize)
}
const PAL: Pair = mkassertloop(3usize)
const fn mkrepset(x: usize) Pair {
    let mut a = [5usize; 3usize]
    a[1] = x
    return Pair(a[0] + a[1], a[2])
}
const PRS: Pair = mkrepset(7usize)
const fn mkrepset_op(x: usize) Pair {
    let mut a = [5usize; 2usize]
    a[0] += x
    return Pair(a[0], a[1])
}
const PRSO: Pair = mkrepset_op(3usize)
enum Kind {
    A,
    B(usize)
}
const fn mk_enum(x: usize) Pair {
    let k = Kind::B(x)
    return match k {
        Kind::A => Pair(1usize, 2usize),
        Kind::B(v) => Pair(v + 1usize, v + 2usize)
    }
}
const PEK: Pair = mk_enum(5usize)
const fn kind_of(flag: bool) Kind {
    if flag { return Kind::A }
    return Kind::B(7usize)
}
const fn mk_enum_arg(k: Kind) Pair {
    return match k {
        Kind::A => Pair(10usize, 20usize),
        Kind::B(v) => Pair(v, v + 1usize)
    }
}
const PEU1: Pair = mk_enum_arg(kind_of(true))
const PEU2: Pair = mk_enum_arg(kind_of(false))
const fn mk_enum_wild(x: usize) Pair {
    let k = Kind::B(x)
    return match k {
        Kind::A => Pair(1usize, 2usize),
        _ => Pair(3usize, 4usize)
    }
}
const PEW: Pair = mk_enum_wild(5usize)
const fn mk_enum_guard(x: usize) Pair {
    let k = Kind::B(x)
    return match k {
        Kind::B(v) if v > 3usize => Pair(v, v + 1usize),
        _ => Pair(1usize, 2usize)
    }
}
const PEG1: Pair = mk_enum_guard(5usize)
const PEG2: Pair = mk_enum_guard(2usize)
const fn check_eq(x: usize) usize {
    assert_eq(x, 5usize)
    assert_ne(x, 0usize)
    return x + 1usize
}
const fn mk_assert_eq(x: usize) Pair {
    assert_eq(x, 5usize, "需要 5")
    assert_ne(x, 1usize)
    return Pair(x, x + 1usize)
}
const PAE: Pair = mk_assert_eq(5usize)
const fn mkforeach_ref(x: usize) Pair {
    let arr = [1usize, 2usize, 3usize]
    let mut s = 0usize
    for v in &arr {
        s += v
    }
    return Pair(s + x, s)
}
const PFR: Pair = mkforeach_ref(10usize)
const fn mkforeach_refmut(x: usize) Pair {
    let mut arr = [1usize, 2usize]
    let mut s = 0usize
    for v in &mut arr {
        s += v
    }
    return Pair(s, x)
}
const PFRM: Pair = mkforeach_refmut(4usize)
const fn mkforeach_cref() Pair {
    let mut s = 0usize
    for v in &CSA {
        s += v
    }
    return Pair(s, s + 1usize)
}
const PFCR: Pair = mkforeach_cref()
const fn sum_foreach(n: usize) usize {
    let mut s = 0usize
    for v in [1usize, 2usize, 3usize] {
        s += v
    }
    return s + n
}
const fn sum_foreach_rep(x: usize) usize {
    let mut s = 0usize
    for v in [3usize; 2usize] {
        s += v
    }
    return s + x
}
const fn sum_foreach_const() usize {
    let mut s = 0usize
    for v in CSA {
        s += v
    }
    return s
}
const fn sum_foreach_ref() usize {
    let mut s = 0usize
    for v in &CSA {
        s += v
    }
    return s
}
const fn sum_foreach_fn(x: usize) usize {
    let mut s = 0usize
    for v in mkarr(x) {
        s += v
    }
    return s
}
const fn sum_foreach_ctrl() usize {
    let mut s = 0usize
    for v in [1usize, 2usize, 3usize, 4usize] {
        if v == 2usize { continue }
        if v == 4usize { break }
        s += v
    }
    return s
}
const fn mkdestr_struct(x: usize) Pair {
    let p = Pair(x, x + 1usize)
    let Pair { a, b } = p
    return Pair(a + b, b)
}
const PDS: Pair = mkdestr_struct(3usize)
const fn mkdestr_rename(x: usize) Pair {
    let p = Pair(x, x * 2usize)
    let Pair { a: left, b: _ } = p
    return Pair(left, left + 1usize)
}
const PDR: Pair = mkdestr_rename(3usize)
struct Nested {
    p: Pair,
    n: usize
}
const fn mkdestr_nested(x: usize) Pair {
    let nst = Nested(Pair(x, x + 1usize), x + 2usize)
    let Nested { p: Pair { a, b }, n } = nst
    return Pair(a + b, n)
}
const PDN: Pair = mkdestr_nested(2usize)
const fn sum_destr_tuple(x: usize) usize {
    let (a, b) = (x, x + 2usize)
    return a + b
}
const fn sum_destr_fn(x: usize) usize {
    let (a, b) = mktup(x)
    return a + b
}
const fn sum_destr_struct(x: usize) usize {
    let Pair { a, b } = mkpair(x)
    return a + b
}
const fn sum_destr_nested(x: usize) usize {
    let Nested { p: Pair { a, b }, n } = Nested(Pair(x, x + 1usize), x + 2usize)
    return a + b + n
}
const fn mkforeach_slice(x: usize) Pair {
    let arr = [1usize, 2usize, 3usize, 4usize]
    let mut s = 0usize
    for v in arr[1..3] {
        s += v
    }
    return Pair(s + x, s)
}
const fn mkunsafe(x: usize) Pair {
    let mut s = 0usize
    unsafe {
        s = x + 1usize
    }
    return Pair(s, s + 1usize)
}
const PUS: Pair = mkunsafe(3usize)
const fn sum_unsafe(x: usize) usize {
    let mut s = x
    unchecked {
        s += 2usize
    }
    return s
}
const fn sum_unsafe2(x: usize) usize {
    let mut s = 0usize
    unsafe {
        let mut t = x
        unchecked {
            t += 3usize
        }
        s = t
    }
    return s
}
fn f<const N: usize = twice(3usize)>(x: [u8; N]) i64 {
    return N as i64
}
fn pick<const B: bool>() i64 {
    if B { return 1i64 }
    return 0i64
}
fn main() i64 {
    if f::<add(2usize, 3usize)>([0u8; 5]) != 5i64 { return 1i64 }
    if f::<twice(4usize)>([0u8; 8]) != 8i64 { return 2i64 }
    if f([0u8; 6]) != 6i64 { return 3i64 }
    if pick::<yes(true)>() != 1i64 { return 4i64 }
    if pick::<yes(false)>() != 0i64 { return 5i64 }
    if f::<size_of::<[u8; twice(2usize)]>()>([0u8; 4]) != 4i64 { return 6i64 }
    if f::<maxv(3usize, 7usize)>([0u8; 7]) != 7i64 { return 7i64 }
    if f::<pick(0usize)>([0u8; 10]) != 10i64 { return 8i64 }
    if f::<pick(1usize)>([0u8; 20]) != 20i64 { return 9i64 }
    if f::<pick(2usize)>([0u8; 30]) != 30i64 { return 10i64 }
    if f::<sum_to(4usize)>([0u8; 6]) != 6i64 { return 11i64 }
    if f::<sum_for(5usize)>([0u8; 10]) != 10i64 { return 12i64 }
    if f::<sum_odd(5usize)>([0u8; 9]) != 9i64 { return 13i64 }
    if f::<loop_break(3usize)>([0u8; 1]) != 1i64 { return 14i64 }
    if f::<branch_assign(1usize)>([0u8; 7]) != 7i64 { return 15i64 }
    if f::<branch_assign(0usize)>([0u8; 9]) != 9i64 { return 16i64 }
    if f::<find_ge(10usize)>([0u8; 4]) != 4i64 { return 17i64 }
    if f::<cls(0usize)>([0u8; 10]) != 10i64 { return 18i64 }
    if f::<cls(1usize)>([0u8; 20]) != 20i64 { return 19i64 }
    if f::<cls(7usize)>([0u8; 30]) != 30i64 { return 20i64 }
    if f::<cls_guard(1usize, true)>([0u8; 100]) != 100i64 { return 21i64 }
    if f::<cls_guard(1usize, false)>([0u8; 7]) != 7i64 { return 22i64 }
    if f::<letmatch(2usize)>([0u8; 5]) != 5i64 { return 23i64 }
    if f::<bcls(true)>([0u8; 1]) != 1i64 { return 24i64 }
    if f::<bcls(false)>([0u8; 2]) != 2i64 { return 25i64 }
    if f::<PA.a>([0u8; 2]) != 2i64 { return 26i64 }
    if f::<PA.b>([0u8; 3]) != 3i64 { return 27i64 }
    if f::<TU.1>([0u8; 6]) != 6i64 { return 28i64 }
    if f::<PT.b>([0u8; 9]) != 9i64 { return 29i64 }
    if f::<PA.a + TU.0>([0u8; 6]) != 6i64 { return 30i64 }
    if f::<AR[1]>([0u8; 8]) != 8i64 { return 31i64 }
    if f::<PI.a>([0u8; 1]) != 1i64 { return 32i64 }
    if f::<PJ.b>([0u8; 4]) != 4i64 { return 33i64 }
    if f::<PM.a>([0u8; 1]) != 1i64 { return 34i64 }
    if f::<PN.b>([0u8; 4]) != 4i64 { return 35i64 }
    if f::<PL.a>([0u8; 6]) != 6i64 { return 36i64 }
    if f::<PF.b>([0u8; 3]) != 3i64 { return 37i64 }
    if f::<PX.a>([0u8; 7]) != 7i64 { return 38i64 }
    if f::<PX.b>([0u8; 8]) != 8i64 { return 39i64 }
    if f::<PTA.0>([0u8; 1]) != 1i64 { return 40i64 }
    if f::<PTA.1>([0u8; 6]) != 6i64 { return 41i64 }
    if f::<PD.a>([0u8; 2]) != 2i64 { return 42i64 }
    if f::<PD.b>([0u8; 4]) != 4i64 { return 43i64 }
    if f::<PC.a>([0u8; 3]) != 3i64 { return 44i64 }
    if f::<PC.b>([0u8; 5]) != 5i64 { return 45i64 }
    if f::<PNEST.a>([0u8; 5]) != 5i64 { return 46i64 }
    if f::<PNEST.b>([0u8; 6]) != 6i64 { return 47i64 }
    if f::<PE.a>([0u8; 6]) != 6i64 { return 48i64 }
    if f::<PE.b>([0u8; 16]) != 16i64 { return 49i64 }
    if f::<PR.a>([0u8; 6]) != 6i64 { return 50i64 }
    if f::<PR.b>([0u8; 10]) != 10i64 { return 51i64 }
    if f::<PFC.a>([0u8; 15]) != 15i64 { return 52i64 }
    if f::<PFC.b>([0u8; 2]) != 2i64 { return 53i64 }
    if f::<PFA.a>([0u8; 9]) != 9i64 { return 54i64 }
    if f::<PFA.b>([0u8; 10]) != 10i64 { return 55i64 }
    if f::<PFCtrl.a>([0u8; 4]) != 4i64 { return 56i64 }
    if f::<PFCtrl.b>([0u8; 5]) != 5i64 { return 57i64 }
    if f::<PFS.a>([0u8; 3]) != 3i64 { return 58i64 }
    if f::<PFS.b>([0u8; 50]) != 50i64 { return 59i64 }
    if f::<checked(5usize)>([0u8; 5]) != 5i64 { return 60i64 }
    if f::<PAS.a>([0u8; 4]) != 4i64 { return 61i64 }
    if f::<PAS.b>([0u8; 5]) != 5i64 { return 62i64 }
    if f::<PAL.a>([0u8; 3]) != 3i64 { return 63i64 }
    if f::<PAL.b>([0u8; 4]) != 4i64 { return 64i64 }
    if f::<PRS.a>([0u8; 12]) != 12i64 { return 65i64 }
    if f::<PRS.b>([0u8; 5]) != 5i64 { return 66i64 }
    if f::<PRSO.a>([0u8; 8]) != 8i64 { return 67i64 }
    if f::<PRSO.b>([0u8; 5]) != 5i64 { return 68i64 }
    if f::<PEK.a>([0u8; 6]) != 6i64 { return 69i64 }
    if f::<PEK.b>([0u8; 7]) != 7i64 { return 70i64 }
    if f::<PEU1.a>([0u8; 10]) != 10i64 { return 71i64 }
    if f::<PEU1.b>([0u8; 20]) != 20i64 { return 72i64 }
    if f::<PEU2.a>([0u8; 7]) != 7i64 { return 73i64 }
    if f::<PEU2.b>([0u8; 8]) != 8i64 { return 74i64 }
    if f::<PEW.a>([0u8; 3]) != 3i64 { return 75i64 }
    if f::<PEW.b>([0u8; 4]) != 4i64 { return 76i64 }
    if f::<PEG1.a>([0u8; 5]) != 5i64 { return 77i64 }
    if f::<PEG1.b>([0u8; 6]) != 6i64 { return 78i64 }
    if f::<PEG2.a>([0u8; 1]) != 1i64 { return 79i64 }
    if f::<PEG2.b>([0u8; 2]) != 2i64 { return 80i64 }
    if f::<check_eq(5usize)>([0u8; 6]) != 6i64 { return 81i64 }
    if f::<PAE.a>([0u8; 5]) != 5i64 { return 82i64 }
    if f::<PAE.b>([0u8; 6]) != 6i64 { return 83i64 }
    if f::<PFR.a>([0u8; 16]) != 16i64 { return 84i64 }
    if f::<PFR.b>([0u8; 6]) != 6i64 { return 85i64 }
    if f::<PFRM.a>([0u8; 3]) != 3i64 { return 86i64 }
    if f::<PFRM.b>([0u8; 4]) != 4i64 { return 87i64 }
    if f::<PFCR.a>([0u8; 15]) != 15i64 { return 88i64 }
    if f::<PFCR.b>([0u8; 16]) != 16i64 { return 89i64 }
    if f::<sum_foreach(10usize)>([0u8; 16]) != 16i64 { return 90i64 }
    if f::<sum_foreach_rep(1usize)>([0u8; 7]) != 7i64 { return 91i64 }
    if f::<sum_foreach_const()>([0u8; 15]) != 15i64 { return 92i64 }
    if f::<sum_foreach_ref()>([0u8; 15]) != 15i64 { return 93i64 }
    if f::<sum_foreach_fn(4usize)>([0u8; 9]) != 9i64 { return 94i64 }
    if f::<sum_foreach_ctrl()>([0u8; 4]) != 4i64 { return 95i64 }
    if f::<PDS.a>([0u8; 7]) != 7i64 { return 96i64 }
    if f::<PDS.b>([0u8; 4]) != 4i64 { return 97i64 }
    if f::<PDR.a>([0u8; 3]) != 3i64 { return 98i64 }
    if f::<PDR.b>([0u8; 4]) != 4i64 { return 99i64 }
    if f::<PDN.a>([0u8; 5]) != 5i64 { return 100i64 }
    if f::<PDN.b>([0u8; 4]) != 4i64 { return 101i64 }
    if f::<sum_destr_tuple(3usize)>([0u8; 8]) != 8i64 { return 102i64 }
    if f::<sum_destr_fn(3usize)>([0u8; 8]) != 8i64 { return 103i64 }
    if f::<sum_destr_struct(3usize)>([0u8; 7]) != 7i64 { return 104i64 }
    if f::<sum_destr_nested(2usize)>([0u8; 9]) != 9i64 { return 105i64 }
    if f::<mkforeach_slice(10usize).a>([0u8; 15]) != 15i64 { return 106i64 }
    if f::<mkforeach_slice(10usize).b>([0u8; 5]) != 5i64 { return 107i64 }
    if f::<PUS.a>([0u8; 4]) != 4i64 { return 108i64 }
    if f::<PUS.b>([0u8; 5]) != 5i64 { return 109i64 }
    if f::<sum_unsafe(3usize)>([0u8; 5]) != 5i64 { return 110i64 }
    if f::<sum_unsafe2(4usize)>([0u8; 7]) != 7i64 { return 111i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("run", SRC, "--run");
    assert_eq!(
        c,
        Some(0),
        "const fn 作 const 泛型实参/默认值应运行 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "non_const",
            "fn helper(x: usize) usize { return x }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<helper(2usize)>() }\n",
            "E-TYPE-MISMATCH",
            "不是本文件可调用的非泛型 const fn",
        ),
        (
            "loop_budget",
            "const fn spin() usize { loop { } }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<spin()>() }\n",
            "E-TYPE-MISMATCH",
            "超过预算",
        ),
        (
            "nonlinear_aggregate",
            "struct Pair {\n    a: usize,\n    b: usize\n}\nconst fn mknl(x: usize) Pair { x + 1usize\n return Pair(x, x) }\nconst PNL: Pair = mknl(1usize)\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<PNL.a>() }\n",
            "E-TYPE-MISMATCH",
            "暂只支持",
        ),
        (
            "arity",
            "const fn one(x: usize) usize { return x }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<one()>() }\n",
            "E-TYPE-MISMATCH",
            "需要 1 个实参",
        ),
        (
            "recursion",
            "const fn rec(x: usize) usize { return rec(x) }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<rec(1usize)>() }\n",
            "E-TYPE-MISMATCH",
            "嵌套过深/存在循环",
        ),
        (
            "assert_false_scalar",
            "const fn bad(x: usize) usize { assert(x > 0usize)\n return x }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<bad(0usize)>() }\n",
            "E-TYPE-MISMATCH",
            "断言失败",
        ),
        (
            "assert_false_aggregate",
            "struct Pair {\n    a: usize,\n    b: usize\n}\nconst fn mkbad() Pair { assert(false)\n return Pair(1usize, 2usize) }\nconst PB: Pair = mkbad()\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<PB.a>() }\n",
            "E-TYPE-MISMATCH",
            "断言失败",
        ),
        (
            "expr_stmt_unsupported",
            "const fn nop(x: usize) usize { x + 1usize\n return x }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<nop(1usize)>() }\n",
            "E-TYPE-MISMATCH",
            "暂只支持",
        ),
        (
            "repeat_index_oob",
            "struct Pair {\n    a: usize,\n    b: usize\n}\nconst fn mkbad() Pair { let mut a = [1usize; 2usize]\n a[2] = 3usize\n return Pair(a[0], a[1]) }\nconst PBAD: Pair = mkbad()\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<PBAD.a>() }\n",
            "E-TYPE-MISMATCH",
            "越界",
        ),
        (
            "assert_eq_false_scalar",
            "const fn bad(x: usize) usize { assert_eq(x, 5usize)\n return x }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<bad(4usize)>() }\n",
            "E-TYPE-MISMATCH",
            "断言失败",
        ),
        (
            "assert_ne_false_scalar",
            "const fn bad(x: usize) usize { assert_ne(x, 5usize)\n return x }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<bad(5usize)>() }\n",
            "E-TYPE-MISMATCH",
            "断言失败",
        ),
        (
            "assert_eq_false_aggregate",
            "struct Pair {\n    a: usize,\n    b: usize\n}\nconst fn mkbad() Pair { assert_eq(1usize, 2usize)\n return Pair(1usize, 2usize) }\nconst PB: Pair = mkbad()\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<PB.a>() }\n",
            "E-TYPE-MISMATCH",
            "断言失败",
        ),
    ];
    for (tag, body, code, needle) in cases {
        let (c, _out, err) = run(tag, body, "--check");
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "[{tag}] 应含 {code} +「{needle}」：{err}"
        );
    }
}

#[test]
fn const_generic_fn_scalar_aggregate_fallback_run() {
    let body = r#"
struct Pair {
    a: usize,
    b: usize
}
const fn sum_local() usize {
    let a: [usize; 3] = [1usize, 2usize, 3usize]
    return a[0] + a[2]
}
const fn sum_repeat(n: usize) usize {
    let a: [usize; 3] = [n, n, n]
    let mut i = 0usize
    let mut s = 0usize
    while i < 3usize {
        s = s + a[i]
        i = i + 1usize
    }
    return s
}
const fn pick_local(x: usize) usize {
    let p = Pair(x, x + 1usize)
    let mut r = 0usize
    if p.b > 3usize {
        r = p.a
    } else {
        r = p.b
    }
    return r
}
enum Maybe {
    None,
    Some(usize)
}
const fn pick_enum(x: usize) usize {
    let m = Maybe::Some(x + 1usize)
    return match m {
        Maybe::None => 0usize,
        Maybe::Some(v) => v
    }
}
const fn pick_enum_if(x: usize) usize {
    let m = Maybe::Some(x + 2usize)
    let mut r = 0usize
    if let Maybe::Some(v) = m {
        r = v
    } else {
        r = 9usize
    }
    return r
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn dflt<const N: usize = sum_local()>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    if buf::<sum_local()>([0u8; 4]) != 4i64 { return 1i64 }
    if buf::<sum_repeat(2usize)>([0u8; 6]) != 6i64 { return 2i64 }
    if buf::<pick_local(2usize)>([0u8; 3]) != 3i64 { return 3i64 }
    if buf::<pick_local(5usize)>([0u8; 5]) != 5i64 { return 4i64 }
    if buf::<pick_enum(3usize)>([0u8; 4]) != 4i64 { return 5i64 }
    if buf::<pick_enum_if(2usize)>([0u8; 4]) != 4i64 { return 6i64 }
    if dflt([0u8; 4]) != 4i64 { return 7i64 }
    if buf::<sum_local() + 3usize>([0u8; 7]) != 7i64 { return 8i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("scalar-agg-fallback", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 泛型实参/默认值里标量 const fn 的聚合回退应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_generic_const_fn_calls_run() {
    let body = r#"
struct P {
    a: usize,
    b: usize
}
const fn tw<const N: usize>(x: usize) usize { return x + N }
struct Buf<const N: usize> { data: [u8; N] }
struct Def<const N: usize = tw::<2usize>(2usize)> { data: [u8; N] }
enum K { A, B(usize) }
const fn pick(k: K) usize { return match k { K::A => 1usize, K::B(v) => v } }
const fn total(x: usize) usize { return tw::<3usize>(x) }
const fn addd<const N: usize = 2>(x: usize) usize { return x + N }
const fn usedef(x: usize) usize { return addd(x) }
const fn mulc<const N: usize, const M: usize>(x: usize) usize { return x * N + M }
const fn mulc_val() usize { return mulc::<2usize, 5usize>(1usize) }
const fn twice<const N: usize>(x: usize) usize { return tw::<N>(x) + tw::<N>(x) }
const fn twice_val() usize { return twice::<2usize>(1usize) }
const fn mkarr<const N: usize>(x: usize) (usize, usize) { return (x, x + N) }
const fn mkpair<const N: usize>() P { return P(N, N + 1usize) }
const fn arr_tail(x: usize) usize { return mkarr::<3usize>(x).1 }
const fn pair_a() usize { return mkpair::<4usize>().a }
const fn pair_b() usize { return mkpair::<4usize>().b }
const fn chain<const N: usize>(x: usize) usize { return addd::<N>(tw::<N>(x)) }
const fn chain_val() usize { return chain::<2usize>(1usize) }
const fn mixc<const N: usize, const M: i64>(x: i64) i64 { return x + N as i64 + M }
const fn mixc_val() i64 { return mixc::<2usize, -1i64>(5i64) }
const fn id<T>(x: T) T { return x }
const fn idt<T = usize>(x: usize) usize { return x }
const fn mkgen<T>(x: usize) usize { return x + 1usize }
const fn keep<T>(x: usize) usize { return x }
const fn viaarg(x: usize) usize { return id::<usize>(x) + idt(x) + mkgen::<i64>(x) }
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn i64f<const N: i64>() i64 { return N }
fn main() i64 {
    if buf::<total(4usize)>([0u8; 7]) != 7i64 { return 1i64 }
    if buf::<usedef(5usize)>([0u8; 7]) != 7i64 { return 2i64 }
    if buf::<mulc_val()>([0u8; 7]) != 7i64 { return 3i64 }
    if buf::<twice_val()>([0u8; 6]) != 6i64 { return 4i64 }
    if buf::<arr_tail(2usize)>([0u8; 5]) != 5i64 { return 5i64 }
    if buf::<pair_a()>([0u8; 4]) != 4i64 { return 6i64 }
    if buf::<chain_val()>([0u8; 5]) != 5i64 { return 7i64 }
    if i64f::<mixc_val()>() != 6i64 { return 8i64 }
    let a: [u8; total(4usize)] = [0u8; 7]
    if a[6] != 0u8 { return 9i64 }
    let b: [u8; tw::<2usize>(5usize)] = [0u8; 7]
    if b[6] != 0u8 { return 10i64 }
    let c: [u8; chain::<2usize>(1usize)] = [0u8; 5]
    if c[4] != 0u8 { return 11i64 }
    if buf::<pair_b()>([0u8; 5]) != 5i64 { return 12i64 }
    if buf::<tw::<2usize>(5usize)>([0u8; 7]) != 7i64 { return 13i64 }
    if buf::<mkarr::<3usize>(2usize).1>([0u8; 5]) != 5i64 { return 14i64 }
    if buf::<mkpair::<4usize>().b>([0u8; 5]) != 5i64 { return 15i64 }
    if size_of::<Buf<mkpair::<4usize>().a>>() != 4usize { return 16i64 }
    let d: Def = Def([0u8; 4])
    if d.data[3] != 0u8 { return 17i64 }
    if buf::<pick(K::A)>([0u8; 1]) != 1i64 { return 18i64 }
    if buf::<pick(K::B(5usize))>([0u8; 5]) != 5i64 { return 19i64 }
    if buf::<pick(K::B(2usize + 3usize))>([0u8; 5]) != 5i64 { return 20i64 }
    if buf::<(pick(K::B(6usize)) + 1usize)>([0u8; 7]) != 7i64 { return 21i64 }
    if buf::<id::<usize>(5usize)>([0u8; 5]) != 5i64 { return 22i64 }
    if buf::<mkgen::<i64>(2usize)>([0u8; 3]) != 3i64 { return 23i64 }
    if buf::<keep::<P>(3usize)>([0u8; 3]) != 3i64 { return 24i64 }
    if buf::<viaarg(1usize)>([0u8; 4]) != 4i64 { return 25i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("generic-const-fn", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 泛型实参里调用泛型 const fn（显式/默认/递归/多参/聚合返回字段）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_generic_const_fn_boundaries() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "type_param_missing",
            "const fn id<T>(x: T) T { return x }\nconst fn bad() usize { return id(1usize) }\nfn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }\nfn main() i64 { return buf::<bad()>([0u8; 1]) }\n",
            "E-TYPE-MISMATCH",
            "缺少类型实参",
        ),
        (
            "type_param_got_const",
            "const fn id<T>(x: T) T { return x }\nconst fn bad() usize { return id::<4usize>(1usize) }\nfn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }\nfn main() i64 { return buf::<bad()>([0u8; 1]) }\n",
            "E-TYPE-MISMATCH",
            "需要类型实参",
        ),
        (
            "generic_arg_kind",
            "const fn tw<const N: usize>(x: usize) usize { return x + N }\nconst fn bad() usize { return tw::<true>(1usize) }\nfn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }\nfn main() i64 { return buf::<bad()>([0u8; 1]) }\n",
            "E-TYPE-MISMATCH",
            "需要 usize 常量",
        ),
        (
            "generic_arg_arity",
            "const fn tw<const N: usize>(x: usize) usize { return x + N }\nconst fn bad() usize { return tw::<1usize, 2usize>(1usize) }\nfn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }\nfn main() i64 { return buf::<bad()>([0u8; 1]) }\n",
            "E-TYPE-MISMATCH",
            "需要 1 个泛型实参",
        ),
        (
            "bare_missing_default",
            "const fn tw<const N: usize>(x: usize) usize { return x + N }\nconst fn bad() usize { return tw(1usize) }\nfn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }\nfn main() i64 { return buf::<bad()>([0u8; 1]) }\n",
            "E-TYPE-MISMATCH",
            "缺少 const 实参",
        ),
        (
            "non_const_generic_fn",
            "fn helper<T>(x: T) T { return x }\nconst fn bad() usize { return helper::<usize>(1usize) }\nfn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }\nfn main() i64 { return buf::<bad()>([0u8; 1]) }\n",
            "E-TYPE-MISMATCH",
            "不是 const fn",
        ),
        (
            "enum_arg_div_zero",
            "enum K { A, B(usize) }\nconst fn pick(k: K) usize { return match k { K::A => 1usize, K::B(v) => v } }\nfn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }\nfn main() i64 { return buf::<pick(K::B(1usize / 0usize))>([0u8; 1]) }\n",
            "E-TYPE-MISMATCH",
            "除以 0",
        ),
    ];
    for (tag, body, code, needle) in cases {
        let (c, _out, err) = run(tag, body, "--check");
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "[{tag}] 应含 {code} +「{needle}」：{err}"
        );
    }
}

#[test]
fn const_generic_fn_reference_read_run() {
    let body = r#"
struct P {
    a: usize
}
const fn getp(x: usize) usize {
    let p = P(x)
    let q = &p
    return q.a
}
const fn deref(x: usize) usize {
    let a = x
    let q = &a
    return *q
}
const fn idx(x: usize) usize {
    let a: [usize; 2] = [x, x + 1usize]
    let q = &a
    return (*q)[1]
}
const fn viaref(x: usize) usize {
    let p = P(x)
    let q = &p
    let r = &q.a
    return *r + 1usize
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    if buf::<getp(3usize)>([0u8; 3]) != 3i64 { return 1i64 }
    if buf::<deref(4usize)>([0u8; 4]) != 4i64 { return 2i64 }
    if buf::<idx(5usize)>([0u8; 6]) != 6i64 { return 3i64 }
    if buf::<viaref(7usize)>([0u8; 8]) != 8i64 { return 4i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("ref-read", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值引用读取（字段/下标/解引用）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_deref_assign_run() {
    let body = r#"
struct P {
    a: usize
}
const fn set(x: usize) usize {
    let mut a = x
    let p = &mut a
    *p = x + 1usize
    return a
}
const fn setfield(x: usize) usize {
    let mut p = P(x)
    let q = &mut p
    q.a = x + 5usize
    return p.a
}
const fn setidx(x: usize) usize {
    let mut a: [usize; 2] = [x, x]
    let q = &mut a
    q[1] = x + 2usize
    return a[1]
}
const fn compound(x: usize) usize {
    let mut a = x
    let p = &mut a
    *p += 3usize
    return a
}
const fn readback(x: usize) usize {
    let mut a = x
    let p = &mut a
    *p = x + 2usize
    return *p + 1usize
}
const fn readfield(x: usize) usize {
    let mut s = P(x)
    let q = &mut s
    q.a = x + 5usize
    return q.a
}
const fn readidx(x: usize) usize {
    let mut a: [usize; 2] = [x, x]
    let q = &mut a
    q[1] = x + 1usize
    return q[1]
}
const fn dash(x: usize) usize {
    let a = x
    let p = &a
    let q = &p
    return **q
}
const fn reborrow(x: usize) usize {
    let mut a = x
    let p = &mut a
    let q = &mut *p
    *q = x + 6usize
    return a
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    if buf::<set(4usize)>([0u8; 5]) != 5i64 { return 1i64 }
    if buf::<setfield(2usize)>([0u8; 7]) != 7i64 { return 2i64 }
    if buf::<setidx(2usize)>([0u8; 4]) != 4i64 { return 3i64 }
    if buf::<compound(1usize)>([0u8; 4]) != 4i64 { return 4i64 }
    if buf::<readback(3usize)>([0u8; 6]) != 6i64 { return 5i64 }
    if buf::<readfield(2usize)>([0u8; 7]) != 7i64 { return 6i64 }
    if buf::<readidx(3usize)>([0u8; 4]) != 4i64 { return 7i64 }
    if buf::<dash(9usize)>([0u8; 9]) != 9i64 { return 8i64 }
    if buf::<reborrow(1usize)>([0u8; 7]) != 7i64 { return 9i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("deref-assign", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值简单解引用赋值（*p=/q.a=/q[i]=/*p+=）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_ref_param_run() {
    let body = r#"
struct P {
    a: usize,
    b: usize
}
enum K {
    A,
    B(usize)
}
const fn setunit(p: &mut usize) {
    *p = 9usize
}
const fn incunit(p: &mut usize, v: usize) {
    *p += v
}
const fn setfield(a: &mut P, v: usize) {
    a.a = v
}
const fn setidx(a: &mut [usize; 2], v: usize) {
    a[1] = v
}
const fn inc(p: &mut usize, v: usize) usize {
    *p += v
    return *p
}
const fn use_stmt(x: usize) usize {
    let mut a = x
    setunit(&mut a)
    return a
}
const fn use_let(x: usize) usize {
    let mut a = x
    let r = inc(&mut a, 3usize)
    return r + a
}
const fn use_alias(x: usize) usize {
    let mut a = x
    let p = &mut a
    setunit(p)
    return a
}
const fn use_deref_alias(x: usize) usize {
    let mut a = x
    let p = &mut a
    let q = &mut *p
    setunit(q)
    return a
}
const fn use_field(x: usize) usize {
    let mut s = P(x, x)
    setfield(&mut s, x + 2usize)
    return s.a + s.b
}
const fn use_idx(x: usize) usize {
    let mut arr: [usize; 2] = [x, x]
    setidx(&mut arr, x + 4usize)
    return arr[1]
}
const fn use_return(x: usize) usize {
    let mut a = x
    return inc(&mut a, 2usize)
}
const fn use_param_name(a: usize) usize {
    let mut b = a
    let p = &mut b
    incunit(p, 2usize)
    let mut a2 = b
    setunit(&mut a2)
    return a2
}
const fn seta(a: &mut usize) {
    *a = 7usize
}
const fn collision(x: usize) usize {
    let mut a = x
    seta(&mut a)
    return a
}
const fn inner(p: &mut usize) {
    *p += 2usize
}
const fn outer(p: &mut usize) {
    inner(p)
}
const fn nested(x: usize) usize {
    let mut a = x
    outer(&mut a)
    return a
}
const fn add2(x: usize) usize {
    let mut a = x
    let r = inc(&mut a, 2usize) + a
    return r
}
const fn ret2(x: usize) usize {
    let mut a = x
    return inc(&mut a, 2usize) + a
}
const fn cond(x: usize) usize {
    let mut a = x
    if inc(&mut a, 2usize) == 3usize {
        return 1usize
    }
    return 0usize
}
const fn wh(x: usize) usize {
    let mut a = x
    let mut n = 0usize
    while inc(&mut a, 1usize) < 3usize {
        n += 1usize
    }
    return n + a
}
const fn asg(x: usize) usize {
    let mut a = x
    let mut r = 0usize
    r = inc(&mut a, 4usize) + a
    return r
}
const fn ask(x: usize) usize {
    let mut a = x
    assert_eq(inc(&mut a, 2usize), 3usize)
    return a
}
const fn setg<const K: usize>(p: &mut usize) {
    *p += K
}
const fn incg<const K: usize>(p: &mut usize) usize {
    *p += K
    return *p
}
const fn useg(x: usize) usize {
    let mut a = x
    let r = incg::<2usize>(&mut a)
    return r + a
}
const fn useg2(x: usize) usize {
    let mut a = x
    setg::<3usize>(&mut a)
    return a
}
const fn useg3(x: usize) usize {
    let mut a = x
    return incg::<2usize>(&mut a) + a
}
const fn useg4(x: usize) usize {
    let mut a = x
    if incg::<2usize>(&mut a) == 3usize {
        return 1usize
    }
    return 0usize
}
const fn useg5(x: usize) usize {
    let mut a = x
    let r = incg::<2usize>(&mut a)
    return r
}
const fn mk(p: &mut usize, v: usize) [usize; 3] {
    *p += 1usize
    return [v, v, v]
}
const fn fe(x: usize) usize {
    let mut a = x
    let mut s = 0usize
    for e in mk(&mut a, 2usize) {
        s += e
    }
    return s + a
}
const fn pickk(p: &mut usize) K {
    *p += 1usize
    return K::B(5usize)
}
const fn ifl(x: usize) usize {
    let mut a = x
    if let K::B(v) = pickk(&mut a) {
        return v + a
    }
    return 0usize
}
const fn le(x: usize) usize {
    let mut a = x
    let K::B(v) = pickk(&mut a) else {
        return 0usize
    }
    return v + a
}
const fn ao(x: usize) usize {
    let mut a = x
    let mut s = 2usize
    s += inc(&mut a, 3usize)
    return s + a
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    if buf::<use_stmt(1usize)>([0u8; 9]) != 9i64 { return 1i64 }
    if buf::<use_let(1usize)>([0u8; 8]) != 8i64 { return 2i64 }
    if buf::<use_alias(1usize)>([0u8; 9]) != 9i64 { return 3i64 }
    if buf::<use_deref_alias(1usize)>([0u8; 9]) != 9i64 { return 4i64 }
    if buf::<use_field(2usize)>([0u8; 6]) != 6i64 { return 5i64 }
    if buf::<use_idx(1usize)>([0u8; 5]) != 5i64 { return 6i64 }
    if buf::<use_return(1usize)>([0u8; 3]) != 3i64 { return 7i64 }
    if buf::<use_param_name(1usize)>([0u8; 9]) != 9i64 { return 8i64 }
    if buf::<collision(1usize)>([0u8; 7]) != 7i64 { return 9i64 }
    if buf::<nested(1usize)>([0u8; 3]) != 3i64 { return 10i64 }
    if buf::<add2(1usize)>([0u8; 6]) != 6i64 { return 11i64 }
    if buf::<ret2(1usize)>([0u8; 6]) != 6i64 { return 12i64 }
    if buf::<cond(1usize)>([0u8; 1]) != 1i64 { return 13i64 }
    if buf::<wh(1usize)>([0u8; 4]) != 4i64 { return 14i64 }
    if buf::<asg(1usize)>([0u8; 10]) != 10i64 { return 15i64 }
    if buf::<ask(1usize)>([0u8; 3]) != 3i64 { return 16i64 }
    if buf::<useg(1usize)>([0u8; 6]) != 6i64 { return 17i64 }
    if buf::<useg2(1usize)>([0u8; 4]) != 4i64 { return 18i64 }
    if buf::<useg3(1usize)>([0u8; 6]) != 6i64 { return 19i64 }
    if buf::<useg4(1usize)>([0u8; 1]) != 1i64 { return 20i64 }
    if buf::<useg5(1usize)>([0u8; 3]) != 3i64 { return 21i64 }
    if buf::<fe(1usize)>([0u8; 8]) != 8i64 { return 22i64 }
    if buf::<ifl(1usize)>([0u8; 7]) != 7i64 { return 23i64 }
    if buf::<le(1usize)>([0u8; 7]) != 7i64 { return 24i64 }
    if buf::<ao(1usize)>([0u8; 10]) != 10i64 { return 25i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("ref-param", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值引用参数写回（&mut 实参语句/let/return、字段/下标、参数名遮蔽、嵌套调用）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_const_method_run() {
    let body = r#"
struct P {
    a: usize,
    b: usize
}
impl P {
    const fn get(&self) usize {
        return self.a + self.b
    }
    const fn set(&mut self, v: usize) {
        self.a = v
    }
    const fn bump(&mut self, v: usize) usize {
        self.a += v
        return self.a
    }
    const fn addtwo(&mut self, other: &mut usize, v: usize) {
        self.a += v
        *other += self.a
    }
    const fn new(a: usize) P {
        return P(a, 0usize)
    }
    const fn with_ref(a: &mut usize, v: usize) usize {
        *a += v
        return *a
    }
    const fn twice(&mut self, v: usize) usize {
        self.bump(v)
        self.bump(v)
        return self.get()
    }
    const fn into(self) usize { return self.a + self.b }
}
const fn use_get(x: usize) usize {
    let s = P(x, x + 1usize)
    return s.get()
}
const fn use_set(x: usize) usize {
    let mut s = P(x, x)
    s.set(7usize)
    return s.a + s.get()
}
const fn use_bump(x: usize) usize {
    let mut s = P(x, 0usize)
    let r = s.bump(2usize)
    return r + s.a
}
const fn use_refrecv(x: usize) usize {
    let mut s = P(x, x)
    let p = &mut s
    p.set(5usize)
    return s.a
}
const fn use_refarg(x: usize) usize {
    let mut s = P(x, x)
    let mut t = x
    s.addtwo(&mut t, 2usize)
    return s.a + t
}
const fn use_expr(x: usize) usize {
    let s = P(x, x)
    return s.get() + s.get()
}
const fn use_cond(x: usize) usize {
    let mut s = P(x, x)
    if s.bump(1usize) == 2usize {
        return 1usize
    }
    return 0usize
}
const fn use_assoc(x: usize) usize {
    let p = P::new(x)
    return p.get()
}
const fn use_assoc_chain(x: usize) usize {
    return P::new(x).get()
}
const fn use_assoc_ref(x: usize) usize {
    let mut a = x
    let r = P::with_ref(&mut a, 2usize)
    return r + a
}
const fn make(a: usize) P {
    return P(a, a + 1usize)
}
const fn chain(x: usize) usize {
    return make(x).get()
}
const fn bindchain(x: usize) usize {
    let p = make(x)
    return p.get()
}
const fn mkmut(a: usize) P {
    return P(a, 0usize)
}
const fn chainmut(x: usize) usize {
    let mut p = mkmut(x)
    p.set(4usize)
    return p.get()
}
const fn nested_self(x: usize) usize {
    let mut p = P(x, 1usize)
    let r = p.twice(2usize)
    return r + p.a
}
const fn value_recv(x: usize) usize {
    let p = P(x, x + 1usize)
    return p.into()
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    let r = P(1usize, 2usize)
    if r.get() != 3usize { return 99i64 }
    let q = P::new(3usize)
    if q.get() != 3usize { return 98i64 }
    if buf::<use_get(1usize)>([0u8; 3]) != 3i64 { return 1i64 }
    if buf::<use_set(1usize)>([0u8; 15]) != 15i64 { return 2i64 }
    if buf::<use_bump(1usize)>([0u8; 6]) != 6i64 { return 3i64 }
    if buf::<use_refrecv(1usize)>([0u8; 5]) != 5i64 { return 4i64 }
    if buf::<use_refarg(1usize)>([0u8; 7]) != 7i64 { return 5i64 }
    if buf::<use_expr(1usize)>([0u8; 4]) != 4i64 { return 6i64 }
    if buf::<use_cond(1usize)>([0u8; 1]) != 1i64 { return 7i64 }
    if buf::<use_assoc(4usize)>([0u8; 4]) != 4i64 { return 8i64 }
    if buf::<use_assoc_chain(5usize)>([0u8; 5]) != 5i64 { return 9i64 }
    if buf::<use_assoc_ref(1usize)>([0u8; 6]) != 6i64 { return 10i64 }
    if buf::<chain(1usize)>([0u8; 3]) != 3i64 { return 11i64 }
    if buf::<bindchain(1usize)>([0u8; 3]) != 3i64 { return 12i64 }
    if buf::<chainmut(1usize)>([0u8; 4]) != 4i64 { return 13i64 }
    if buf::<nested_self(1usize)>([0u8; 11]) != 11i64 { return 14i64 }
    if buf::<value_recv(2usize)>([0u8; 5]) != 5i64 { return 15i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("const-method", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值 const 方法调用（&self/&mut self、引用实参、表达式/条件、运行期方法调用）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_generic_method_run() {
    let body = r#"
struct W<T> {
    v: T
}
impl<T> W<T> {
    const fn get(&self) T { return self.v }
    const fn set(&mut self, x: T) { self.v = x }
    const fn new(x: T) W<T> { return W::<T>(x) }
}
const fn use_gen(x: usize) usize {
    let w: W<usize> = W::<usize>(x)
    return w.get()
}
const fn use_gen2(x: usize) usize {
    let mut w: W<usize> = W::<usize>(x)
    w.set(x + 2usize)
    return w.get()
}
const fn chain(x: usize) usize {
    return W::<usize>(x).get()
}
const fn field(x: usize) usize {
    let w: W<usize> = W::<usize>(x)
    return w.v
}
const fn newset(x: usize) usize {
    let mut w: W<usize> = W::<usize>(x)
    let r = W::<usize>(x + 1usize).get()
    w.set(r)
    return w.get()
}
const fn usenew(x: usize) usize {
    let w: W<usize> = W::<usize>::new(x)
    return w.get()
}
const fn chainnew(x: usize) usize {
    return W::<usize>::new(x + 1usize).get()
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    let w: W<usize> = W::<usize>(3usize)
    if w.get() != 3usize { return 99i64 }
    let wn: W<usize> = W::<usize>::new(3usize)
    if wn.get() != 3usize { return 98i64 }
    if buf::<use_gen(4usize)>([0u8; 4]) != 4i64 { return 1i64 }
    if buf::<use_gen2(1usize)>([0u8; 3]) != 3i64 { return 2i64 }
    if buf::<chain(6usize)>([0u8; 6]) != 6i64 { return 3i64 }
    if buf::<field(7usize)>([0u8; 7]) != 7i64 { return 4i64 }
    if buf::<newset(3usize)>([0u8; 4]) != 4i64 { return 5i64 }
    if buf::<usenew(4usize)>([0u8; 4]) != 4i64 { return 6i64 }
    if buf::<chainnew(5usize)>([0u8; 6]) != 6i64 { return 7i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("generic-method", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值泛型 impl const 方法（impl<T> W<T>、W::<usize>(x) 构造、链式/字段/方法实参内嵌）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_enum_method_run() {
    let body = r#"
enum K {
    A,
    B(usize)
}
impl K {
    const fn value(&self) usize {
        return match *self {
            K::A => 0usize,
            K::B(v) => v
        }
    }
    const fn setb(&mut self, v: usize) {
        *self = K::B(v)
    }
}
const fn zero(x: usize) usize {
    let k = K::A
    return k.value() + x
}
const fn use_enum(x: usize) usize {
    let k = K::B(x)
    return k.value()
}
const fn mutate(x: usize) usize {
    let mut k = K::A
    k.setb(x)
    return k.value()
}
const fn direct(x: usize) usize {
    return K::B(x).value()
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    let a = K::A
    if a.value() != 0usize { return 99i64 }
    let b = K::B(3usize)
    if b.value() != 3usize { return 98i64 }
    if buf::<zero(3usize)>([0u8; 3]) != 3i64 { return 1i64 }
    if buf::<use_enum(4usize)>([0u8; 4]) != 4i64 { return 2i64 }
    if buf::<mutate(5usize)>([0u8; 5]) != 5i64 { return 3i64 }
    if buf::<direct(7usize)>([0u8; 7]) != 7i64 { return 4i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("enum-method", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值枚举 const 方法（match *self、K::A/K::B 接收者、*self 赋值、链式调用）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_trait_method_run() {
    let body = r#"
trait Val {
    fn val(&self) usize
}
struct Q {
    a: usize
}
impl Val for Q {
    const fn val(&self) usize { return self.a }
}
const fn useq(x: usize) usize {
    let q = Q(x)
    return q.val()
}
const fn chainq(x: usize) usize {
    return Q(x + 1usize).val()
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    let q = Q(3usize)
    if q.val() != 3usize { return 99i64 }
    if buf::<useq(4usize)>([0u8; 4]) != 4i64 { return 1i64 }
    if buf::<chainq(6usize)>([0u8; 7]) != 7i64 { return 2i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("trait-method", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值 trait impl const 方法（impl Val for Q）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_const_param_impl_assoc_run() {
    let body = r#"
struct B<const N: usize> {
    a: usize
}
impl<const N: usize> B<N> {
    const fn make(x: usize) B<N> { return B::<N>(x) }
    const fn total(x: usize) usize { return N + x }
}
const fn mk(x: usize) usize {
    let b: B<4> = B::<4>::make(x)
    return b.a
}
const fn tot(x: usize) usize {
    return B::<4>::total(x)
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    let b: B<4> = B::<4>::make(3usize)
    if b.a != 3usize { return 99i64 }
    if buf::<mk(5usize)>([0u8; 5]) != 5i64 { return 1i64 }
    if buf::<tot(2usize)>([0u8; 6]) != 6i64 { return 2i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("const-impl-assoc", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值 impl<const N> B<N> 的 const 关联函数（B::<4>::make、N 绑定代入）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_const_param_impl_method_run() {
    let body = r#"
struct B<const N: usize> {
    a: usize
}
impl<const N: usize> B<N> {
    const fn make(x: usize) B<N> { return B::<N>(x) }
    const fn getn(&self) usize { return N + self.a }
    const fn addn(&mut self, v: usize) { self.a += N + v }
}
const fn g1(x: usize) usize {
    let b: B<4> = B::<4>(x)
    return b.getn()
}
const fn g2(x: usize) usize {
    let mut b: B<4> = B::<4>(x)
    b.addn(2usize)
    return b.getn()
}
const fn g3(x: usize) usize {
    return B::<4>(x).getn()
}
const fn g4(x: usize) usize {
    let b: B<4> = B::<4>::make(x)
    return b.getn()
}
const fn g5(x: usize) usize {
    return B::<4>::make(x).getn()
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    if buf::<g1(1usize)>([0u8; 5]) != 5i64 { return 1i64 }
    if buf::<g2(1usize)>([0u8; 11]) != 11i64 { return 2i64 }
    if buf::<g3(1usize)>([0u8; 5]) != 5i64 { return 3i64 }
    if buf::<g4(1usize)>([0u8; 5]) != 5i64 { return 4i64 }
    if buf::<g5(1usize)>([0u8; 5]) != 5i64 { return 5i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("const-impl-method", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值 impl<const N> B<N> 的 const 方法接收者（B::<4>(x).get()/b.get()/b.addn()）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_const_param_trait_method_run() {
    let body = r#"
trait Val {
    fn val(&self) usize
}
struct B<const N: usize> {
    a: usize
}
impl<const N: usize> Val for B<N> {
    const fn val(&self) usize { return N + self.a }
}
const fn useb(x: usize) usize {
    let b: B<4> = B::<4>(x)
    return b.val()
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    if buf::<useb(1usize)>([0u8; 5]) != 5i64 { return 1i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("const-trait-impl-method", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值 impl<const N> Val for B<N> 的 const 方法（b.val() 绑定 N）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_const_param_impl_ref_receiver_run() {
    let body = r#"
struct B<const N: usize> {
    a: usize
}
impl<const N: usize> B<N> {
    const fn getn(&self) usize { return N + self.a }
    const fn addn(&mut self, v: usize) { self.a += N + v }
}
const fn refrecv(x: usize) usize {
    let mut b: B<4> = B::<4>(x)
    let p = &mut b
    p.addn(2usize)
    let q = &b
    return q.getn()
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    if buf::<refrecv(1usize)>([0u8; 11]) != 11i64 { return 1i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("const-impl-ref-receiver", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值 impl<const N> B<N> 的 const 方法经引用局部接收者（p.addn/q.getn 绑定 N）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_generic_enum_method_run() {
    let body = r#"
enum Opt<T> {
    None,
    Some(T)
}
impl<T> Opt<T> {
    const fn is_some(&self) bool {
        return match *self {
            Opt::<T>::None => false,
            Opt::<T>::Some(v) => true
        }
    }
}
impl Opt<usize> {
    const fn val(&self) usize {
        return match *self {
            Opt::<usize>::None => 0usize,
            Opt::<usize>::Some(v) => v
        }
    }
}
const fn use1(x: usize) usize {
    let o: Opt<usize> = Opt::<usize>::Some(x)
    return o.val()
}
const fn use2(x: usize) usize {
    let o: Opt<usize> = Opt::<usize>::Some(x)
    if o.is_some() { return 1usize }
    return 0usize
}
const fn use3(x: usize) usize {
    let o: Opt<usize> = Opt::<usize>::None
    if o.is_some() { return 1usize }
    return 0usize
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    let o: Opt<usize> = Opt::<usize>::Some(3usize)
    if o.val() != 3usize { return 99i64 }
    if o.is_some() != true { return 98i64 }
    if buf::<use1(4usize)>([0u8; 4]) != 4i64 { return 1i64 }
    if buf::<use2(5usize)>([0u8; 1]) != 1i64 { return 2i64 }
    if buf::<use3(5usize)>([0u8; 0]) != 0i64 { return 3i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("generic-enum-method", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值泛型枚举 const 方法（Opt::<usize>::Some/None、impl<T> 与具体 impl、turbofish 模式）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_match_scrutinee_ref_run() {
    let body = r#"
const fn inc(p: &mut usize, v: usize) usize {
    *p += v
    return *p
}
const fn m1(x: usize) usize {
    let mut a = x
    return match inc(&mut a, 2usize) {
        3usize => 1usize,
        _ => 0usize
    }
}
const fn m2(x: usize) usize {
    let mut a = x
    return match inc(&mut a, 1usize) {
        2usize => a + 1usize,
        _ => 0usize
    }
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    if buf::<m1(1usize)>([0u8; 1]) != 1i64 { return 1i64 }
    if buf::<m2(1usize)>([0u8; 3]) != 3i64 { return 2i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("match-scrutinee-ref", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值 match scrutinee 中的引用实参调用（match inc(&mut a, 2) ...）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_const_param_enum_method_run() {
    let body = r#"
struct W(usize)
impl W {
    const fn get(&self) usize { return self.0 }
    const fn set(&mut self, v: usize) { self.0 = v }
}
enum E<const N: usize> {
    A,
    B(usize)
}
impl<const N: usize> E<N> {
    const fn getn(&self) usize {
        return N + match *self {
            E::<N>::A => 0usize,
            E::<N>::B(v) => v
        }
    }
}
const fn wt(x: usize) usize {
    let mut w = W(x)
    w.set(x + 2usize)
    return w.get()
}
const fn ew(x: usize) usize {
    let e: E<4> = E::<4>::B(x)
    return e.getn()
}
const fn ea(x: usize) usize {
    let e: E<4> = E::<4>::A
    return e.getn() + x
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    if buf::<wt(3usize)>([0u8; 5]) != 5i64 { return 1i64 }
    if buf::<ew(1usize)>([0u8; 5]) != 5i64 { return 2i64 }
    if buf::<ea(3usize)>([0u8; 7]) != 7i64 { return 3i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("const-param-enum-method", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值 const 形参泛型枚举 E::<4>::A/B 的方法（N + match *self）、元组结构体 W(usize) 的 const 方法应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_match_stmt_dispatch_run() {
    let body = r#"
enum K {
    A,
    B(usize)
}
const fn set(p: &mut usize, v: usize) { *p = v }
const fn dispatch(k: &K, p: &mut usize) {
    match *k {
        K::A => set(p, 1usize),
        K::B(v) => set(p, v)
    }
}
const fn run(x: usize) usize {
    let mut a = 0usize
    let k = K::B(x)
    dispatch(&k, &mut a)
    return a
}
const fn runa(x: usize) usize {
    let mut a = 0usize
    let k = K::A
    dispatch(&k, &mut a)
    return a + x
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    if buf::<run(4usize)>([0u8; 4]) != 4i64 { return 1i64 }
    if buf::<runa(3usize)>([0u8; 4]) != 4i64 { return 2i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("match-stmt-dispatch", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "const 求值 match 语句枚举 dispatch（分支内引用实参调用 void const fn）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_aggregate_const_param_run() {
    let body = r#"
struct P {
    a: usize,
    b: usize
}
enum K {
    A,
    B(usize)
}
struct Holder<const E: P> { v: usize }
struct HolderK<const E: K> { v: usize }
const X: P = P(3usize, 4usize)
const KX: K = K::B(7usize)
const fn first<const E: P>() usize { return E.a + E.b }
const fn withdefault<const E: P = P(8usize, 9usize)>() usize { return E.a + E.b }
const fn kval<const E: K>() usize {
    return match E {
        K::A => 0usize,
        K::B(v) => v
    }
}
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 {
    if buf::<first::<P(1usize, 2usize)>()>([0u8; 3]) != 3i64 { return 1i64 }
    if buf::<first::<X>()>([0u8; 7]) != 7i64 { return 2i64 }
    if buf::<withdefault()>([0u8; 17]) != 17i64 { return 3i64 }
    if buf::<kval::<K::B(5usize)>()>([0u8; 5]) != 5i64 { return 4i64 }
    if buf::<kval::<K::A>()>([0u8; 0]) != 0i64 { return 5i64 }
    if buf::<kval::<KX>()>([0u8; 7]) != 7i64 { return 6i64 }
    let h: Holder<P(1usize, 2usize)> = Holder::<P(1usize, 2usize)>(9usize)
    if h.v != 9usize { return 7i64 }
    let hx: Holder<X> = Holder::<X>(2usize)
    if hx.v != 2usize { return 8i64 }
    let hk: HolderK<K::B(3usize)> = HolderK::<K::B(3usize)>(4usize)
    if hk.v != 4usize { return 9i64 }
    let hkx: HolderK<KX> = HolderK::<KX>(5usize)
    if hkx.v != 5usize { return 10i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("aggregate-const-param", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "非标量 const 泛型参数（const E: P/K、结构体/枚举值、别名、默认值、泛型结构体）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_fn_aggregate_const_param_diagnostics() {
    let body = r#"
struct P { a: usize }
struct Q { x: usize }
const fn f<const E: P>() usize { return E.a }
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 { return buf::<f::<Q(1usize)>()>([0u8; 1]) }
"#;
    let (c, out, err) = run("aggregate-const-param-wrong", body, "--check");
    assert_ne!(c, Some(0), "错误类型的聚合 const 实参应报错：{out}{err}");
    assert!(err.contains("需要 P 常量"), "应指出需要 P 常量：{out}{err}");
    let body2 = r#"
struct P { a: usize }
const fn f<const E: P>() usize { return E.a }
fn buf<const N: usize>(x: [u8; N]) i64 { return N as i64 }
fn main() i64 { return buf::<f::<1usize>()>([0u8; 1]) }
"#;
    let (c2, out2, err2) = run("aggregate-const-param-scalar", body2, "--check");
    assert_ne!(
        c2,
        Some(0),
        "标量值传给结构体 const 参数应报错：{out2}{err2}"
    );
    assert!(
        err2.contains("需要 P 常量"),
        "应指出需要 P 常量：{out2}{err2}"
    );
}
