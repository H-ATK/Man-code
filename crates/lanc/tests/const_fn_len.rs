//! 2027-01-02 GL-11a：普通数组长度/重复次数中的 `const fn` 调用（简单控制流 v1）。
//!
//! 覆盖：结构体字段长度、顶层 const 长度、数组/重复次数、组合表达式、简单 `if`/`else`、
//! `while`/`loop`/`for 整数范围`、`for` 数组遍历（数组字面量/重复/顶层 const 数组/const fn 返回数组/`&`·`&mut` 引用）、
//! 局部赋值/复合赋值、`break`/`continue`、标量 `match`
//! （字面量/`_` + 守卫，含 bool/char/i64 负字面量模式）、`let` 元组/结构体解构；聚合返回 const fn 另支持元组/结构体解构与
//! `for` 数组遍历（数组字面量/重复/顶层 const 数组，含 `&`/`&mut` 引用）；`assert(cond[, msg])`、`assert_eq(a, b[, msg])`/
//! `assert_ne(a, b[, msg])` 语句与枚举 `match`（变体/载荷绑定/守卫）亦支持；标量 const fn 函数体内
//! 局部数组/结构体/枚举（含枚举 `match`·`if let`）经聚合求值器回退亦支持（2027-01-02）；
//! 泛型 const fn 调用（全部泛型参数为 const；显式/默认实参、嵌套调用、聚合返回字段）经 mono 单态化后
//! 在长度位置可用（2027-01-02）；非 const/泛型枚举模式/循环预算/arity/未使用参数错误/递归边界显式诊断。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-fn-len-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-const-fn-len-home-{tag}"));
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
fn const_fn_calls_in_length_positions_run() {
    const SRC: &str = r#"
const fn add(a: usize, b: usize) usize {
    let c = a + b
    return c
}
const fn twice(x: usize) usize {
    return x * 2usize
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
const fn ccls(c: char) usize {
    return match c { 'a' => 1usize, _ => 2usize }
}
const fn negcls(x: i64) usize {
    return match x { -1i64 => 1usize, _ => 2usize }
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
const fn len_struct(x: usize) usize {
    let p = Pair(x, x + 1usize)
    let Pair { a, b } = p
    return a + b
}
const fn len_tuple(x: usize) usize {
    let t = (x, x + 2usize)
    let (a, b) = t
    return a + b
}
const fn len_tuple_struct(x: usize) usize {
    let t = (x, x + 3usize)
    let (a, _) = t
    return a
}
const fn mkforeach_slice(x: usize) Pair {
    let arr = [1usize, 2usize, 3usize, 4usize]
    let mut s = 0usize
    for v in arr[1..3] {
        s += v
    }
    return Pair(s + x, s)
}
const PFSL: Pair = mkforeach_slice(10usize)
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
const fn sum_slice(n: usize) usize {
    let arr = [1usize, 2usize, 3usize, 4usize]
    let mut s = 0usize
    for v in arr[1..3] {
        s += v
    }
    return s + n
}
const fn mkarrlen(x: usize) [usize; 2] {
    return [x, x + 3usize]
}
struct Buf { data: [u8; add(2usize, 3usize)] }
struct BufMax { data: [u8; maxv(3usize, 7usize)] }
struct BufLoop { data: [u8; sum_to(4usize)] }
const N: usize = twice(4usize)
const ARR: [i64; N] = [0i64; N]
fn main() i64 {
    let b: Buf = Buf([0u8; 5])
    if b.data[4] != 0u8 { return 1i64 }
    if N != 8usize { return 2i64 }
    if ARR[0] != 0i64 { return 3i64 }
    let a: [u8; add(1usize, 2usize) + 1usize] = [0u8; 4]
    if a[3] != 0u8 { return 4i64 }
    let r: [i64; twice(2usize)] = [7i64; 4]
    if r[3] != 7i64 { return 5i64 }
    let m: BufMax = BufMax([0u8; 7])
    if m.data[6] != 0u8 { return 6i64 }
    let p: [u8; pick(1usize)] = [0u8; 20]
    if p[19] != 0u8 { return 7i64 }
    let q: [i64; pick(2usize)] = [9i64; 30]
    if q[29] != 9i64 { return 8i64 }
    let bl: BufLoop = BufLoop([0u8; 6])
    if bl.data[5] != 0u8 { return 9i64 }
    let lp: [i64; sum_for(5usize)] = [4i64; 10]
    if lp[9] != 4i64 { return 10i64 }
    let lo: [u8; loop_break(3usize)] = [0u8; 1]
    if lo[0] != 0u8 { return 11i64 }
    let ba: [u8; branch_assign(1usize)] = [0u8; 7]
    if ba[6] != 0u8 { return 12i64 }
    let bc: [u8; branch_assign(0usize)] = [0u8; 9]
    if bc[8] != 0u8 { return 13i64 }
    let fg: [i64; find_ge(10usize)] = [8i64; 4]
    if fg[3] != 8i64 { return 14i64 }
    let mc: [u8; cls(1usize)] = [0u8; 20]
    if mc[19] != 0u8 { return 15i64 }
    let mg: [u8; cls_guard(1usize, true)] = [0u8; 100]
    if mg[99] != 0u8 { return 16i64 }
    let mg2: [u8; cls_guard(1usize, false)] = [0u8; 7]
    if mg2[6] != 0u8 { return 17i64 }
    let ml: [i64; letmatch(2usize)] = [6i64; 5]
    if ml[4] != 6i64 { return 18i64 }
    let mch: [u8; ccls('a')] = [0u8; 1]
    if mch[0] != 0u8 { return 19i64 }
    let mn: [u8; negcls(-1i64)] = [0u8; 1]
    if mn[0] != 0u8 { return 20i64 }
    let mn2: [u8; negcls(3i64)] = [0u8; 2]
    if mn2[1] != 0u8 { return 21i64 }
    let pa0: [u8; PA.a] = [0u8; 2]
    if pa0[1] != 0u8 { return 22i64 }
    let pa1: [u8; PA.b] = [0u8; 3]
    if pa1[2] != 0u8 { return 23i64 }
    let tu1: [u8; TU.1] = [0u8; 6]
    if tu1[5] != 0u8 { return 24i64 }
    let ptb: [u8; PT.b] = [0u8; 9]
    if ptb[8] != 0u8 { return 25i64 }
    let ar1: [u8; AR[1]] = [0u8; 8]
    if ar1[7] != 0u8 { return 26i64 }
    let pia: [u8; PI.a] = [0u8; 1]
    if pia[0] != 0u8 { return 27i64 }
    let pjb: [u8; PJ.b] = [0u8; 4]
    if pjb[3] != 0u8 { return 28i64 }
    let pma: [u8; PM.a] = [0u8; 1]
    if pma[0] != 0u8 { return 29i64 }
    let pnb: [u8; PN.b] = [0u8; 4]
    if pnb[3] != 0u8 { return 30i64 }
    let pla: [u8; PL.a] = [0u8; 6]
    if pla[5] != 0u8 { return 31i64 }
    let pfb: [u8; PF.b] = [0u8; 3]
    if pfb[2] != 0u8 { return 32i64 }
    let pxa: [u8; PX.a] = [0u8; 7]
    if pxa[6] != 0u8 { return 33i64 }
    let pxb: [u8; PX.b] = [0u8; 8]
    if pxb[7] != 0u8 { return 34i64 }
    let pta0: [u8; PTA.0] = [0u8; 1]
    if pta0[0] != 0u8 { return 35i64 }
    let pta1: [u8; PTA.1] = [0u8; 6]
    if pta1[5] != 0u8 { return 36i64 }
    let pd0: [u8; PD.a] = [0u8; 2]
    if pd0[1] != 0u8 { return 37i64 }
    let pd1: [u8; PD.b] = [0u8; 4]
    if pd1[3] != 0u8 { return 38i64 }
    let pc0: [u8; PC.a] = [0u8; 3]
    if pc0[2] != 0u8 { return 39i64 }
    let pc1: [u8; PC.b] = [0u8; 5]
    if pc1[4] != 0u8 { return 40i64 }
    let pn0: [u8; PNEST.a] = [0u8; 5]
    if pn0[4] != 0u8 { return 41i64 }
    let pn1: [u8; PNEST.b] = [0u8; 6]
    if pn1[5] != 0u8 { return 42i64 }
    let pe0: [u8; PE.a] = [0u8; 6]
    if pe0[5] != 0u8 { return 43i64 }
    let pe1: [u8; PE.b] = [0u8; 16]
    if pe1[15] != 0u8 { return 44i64 }
    let pr0: [u8; PR.a] = [0u8; 6]
    if pr0[5] != 0u8 { return 45i64 }
    let pr1: [u8; PR.b] = [0u8; 10]
    if pr1[9] != 0u8 { return 46i64 }
    let pfc0: [u8; PFC.a] = [0u8; 15]
    if pfc0[14] != 0u8 { return 47i64 }
    let pfc1: [u8; PFC.b] = [0u8; 2]
    if pfc1[1] != 0u8 { return 48i64 }
    let pfa0: [u8; PFA.a] = [0u8; 9]
    if pfa0[8] != 0u8 { return 49i64 }
    let pfa1: [u8; PFA.b] = [0u8; 10]
    if pfa1[9] != 0u8 { return 50i64 }
    let pct0: [u8; PFCtrl.a] = [0u8; 4]
    if pct0[3] != 0u8 { return 51i64 }
    let pct1: [u8; PFCtrl.b] = [0u8; 5]
    if pct1[4] != 0u8 { return 52i64 }
    let pfs0: [u8; PFS.a] = [0u8; 3]
    if pfs0[2] != 0u8 { return 53i64 }
    let pfs1: [u8; PFS.b] = [0u8; 50]
    if pfs1[49] != 0u8 { return 54i64 }
    let ck: [u8; checked(5usize)] = [0u8; 5]
    if ck[4] != 0u8 { return 55i64 }
    let pas0: [u8; PAS.a] = [0u8; 4]
    if pas0[3] != 0u8 { return 56i64 }
    let pas1: [u8; PAS.b] = [0u8; 5]
    if pas1[4] != 0u8 { return 57i64 }
    let pal0: [u8; PAL.a] = [0u8; 3]
    if pal0[2] != 0u8 { return 58i64 }
    let pal1: [u8; PAL.b] = [0u8; 4]
    if pal1[3] != 0u8 { return 59i64 }
    let prs0: [u8; PRS.a] = [0u8; 12]
    if prs0[11] != 0u8 { return 60i64 }
    let prs1: [u8; PRS.b] = [0u8; 5]
    if prs1[4] != 0u8 { return 61i64 }
    let prso0: [u8; PRSO.a] = [0u8; 8]
    if prso0[7] != 0u8 { return 62i64 }
    let prso1: [u8; PRSO.b] = [0u8; 5]
    if prso1[4] != 0u8 { return 63i64 }
    let pek0: [u8; PEK.a] = [0u8; 6]
    if pek0[5] != 0u8 { return 64i64 }
    let pek1: [u8; PEK.b] = [0u8; 7]
    if pek1[6] != 0u8 { return 65i64 }
    let peu0: [u8; PEU1.a] = [0u8; 10]
    if peu0[9] != 0u8 { return 66i64 }
    let peu1: [u8; PEU1.b] = [0u8; 20]
    if peu1[19] != 0u8 { return 67i64 }
    let peu2: [u8; PEU2.a] = [0u8; 7]
    if peu2[6] != 0u8 { return 68i64 }
    let peu3: [u8; PEU2.b] = [0u8; 8]
    if peu3[7] != 0u8 { return 69i64 }
    let pew0: [u8; PEW.a] = [0u8; 3]
    if pew0[2] != 0u8 { return 70i64 }
    let pew1: [u8; PEW.b] = [0u8; 4]
    if pew1[3] != 0u8 { return 71i64 }
    let peg0: [u8; PEG1.a] = [0u8; 5]
    if peg0[4] != 0u8 { return 72i64 }
    let peg1: [u8; PEG1.b] = [0u8; 6]
    if peg1[5] != 0u8 { return 73i64 }
    let peg2: [u8; PEG2.a] = [0u8; 1]
    if peg2[0] != 0u8 { return 74i64 }
    let peg3: [u8; PEG2.b] = [0u8; 2]
    if peg3[1] != 0u8 { return 75i64 }
    let ceq: [u8; check_eq(5usize)] = [0u8; 6]
    if ceq[5] != 0u8 { return 76i64 }
    let pae0: [u8; PAE.a] = [0u8; 5]
    if pae0[4] != 0u8 { return 77i64 }
    let pae1: [u8; PAE.b] = [0u8; 6]
    if pae1[5] != 0u8 { return 78i64 }
    let pfr0: [u8; PFR.a] = [0u8; 16]
    if pfr0[15] != 0u8 { return 79i64 }
    let pfr1: [u8; PFR.b] = [0u8; 6]
    if pfr1[5] != 0u8 { return 80i64 }
    let pfrm0: [u8; PFRM.a] = [0u8; 3]
    if pfrm0[2] != 0u8 { return 81i64 }
    let pfrm1: [u8; PFRM.b] = [0u8; 4]
    if pfrm1[3] != 0u8 { return 82i64 }
    let pfcr0: [u8; PFCR.a] = [0u8; 15]
    if pfcr0[14] != 0u8 { return 83i64 }
    let pfcr1: [u8; PFCR.b] = [0u8; 16]
    if pfcr1[15] != 0u8 { return 84i64 }
    let sf0: [u8; sum_foreach(10usize)] = [0u8; 16]
    if sf0[15] != 0u8 { return 85i64 }
    let sf1: [u8; sum_foreach_rep(1usize)] = [0u8; 7]
    if sf1[6] != 0u8 { return 86i64 }
    let sf2: [u8; sum_foreach_const()] = [0u8; 15]
    if sf2[14] != 0u8 { return 87i64 }
    let sf3: [u8; sum_foreach_ref()] = [0u8; 15]
    if sf3[14] != 0u8 { return 88i64 }
    let sf4: [u8; sum_foreach_fn(4usize)] = [0u8; 9]
    if sf4[8] != 0u8 { return 89i64 }
    let sf5: [u8; sum_foreach_ctrl()] = [0u8; 4]
    if sf5[3] != 0u8 { return 90i64 }
    let pds0: [u8; PDS.a] = [0u8; 7]
    if pds0[6] != 0u8 { return 91i64 }
    let pds1: [u8; PDS.b] = [0u8; 4]
    if pds1[3] != 0u8 { return 92i64 }
    let pdr0: [u8; PDR.a] = [0u8; 3]
    if pdr0[2] != 0u8 { return 93i64 }
    let pdr1: [u8; PDR.b] = [0u8; 4]
    if pdr1[3] != 0u8 { return 94i64 }
    let pdn0: [u8; PDN.a] = [0u8; 5]
    if pdn0[4] != 0u8 { return 95i64 }
    let pdn1: [u8; PDN.b] = [0u8; 4]
    if pdn1[3] != 0u8 { return 96i64 }
    let ls0: [u8; len_struct(3usize)] = [0u8; 7]
    if ls0[6] != 0u8 { return 97i64 }
    let ls1: [u8; len_tuple(3usize)] = [0u8; 8]
    if ls1[7] != 0u8 { return 98i64 }
    let ls2: [u8; len_tuple_struct(5usize)] = [0u8; 5]
    if ls2[4] != 0u8 { return 99i64 }
    let ss0: [u8; sum_slice(10usize)] = [0u8; 15]
    if ss0[14] != 0u8 { return 102i64 }
    let pfsl0: [u8; PFSL.a] = [0u8; 15]
    if pfsl0[14] != 0u8 { return 103i64 }
    let pfsl1: [u8; PFSL.b] = [0u8; 5]
    if pfsl1[4] != 0u8 { return 104i64 }
    let pus0: [u8; PUS.a] = [0u8; 4]
    if pus0[3] != 0u8 { return 105i64 }
    let pus1: [u8; PUS.b] = [0u8; 5]
    if pus1[4] != 0u8 { return 106i64 }
    let su0: [u8; sum_unsafe(3usize)] = [0u8; 5]
    if su0[4] != 0u8 { return 107i64 }
    let su1: [u8; sum_unsafe2(4usize)] = [0u8; 7]
    if su1[6] != 0u8 { return 108i64 }
    let cidx: [u8; mkarrlen(2usize)[1]] = [0u8; 5]
    if cidx[4] != 0u8 { return 109i64 }
    let ctup: [u8; mktup(4usize).1] = [0u8; 6]
    if ctup[5] != 0u8 { return 110i64 }
    let cpair: [u8; mkpair(3usize).b] = [0u8; 4]
    if cpair[3] != 0u8 { return 111i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("run", SRC, "--run");
    assert_eq!(
        c,
        Some(0),
        "数组长度/重复次数/const 初始值里的 const fn 调用应 exit 0：{out}{err}"
    );
}

#[test]
fn const_fn_len_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "non_const",
            "fn helper(x: usize) usize { return x }\nfn main() i64 { let a: [u8; helper(2usize)] = [0u8; 2]\n return 0i64 }\n",
            "E-UNSUPPORTED",
            "不是本文件可调用的非泛型 const fn",
        ),
        (
            "expr_stmt_unsupported",
            "const fn expr_stmt(x: usize) usize { x + 1usize\n return x }\nfn main() i64 { let a: [u8; expr_stmt(2usize)] = [0u8; 2]\n return 0i64 }\n",
            "E-UNSUPPORTED",
            "暂只支持",
        ),
        (
            "loop_budget",
            "const fn spin() usize { loop { } }\nfn main() i64 { let a: [u8; spin()] = [0u8; 1]\n return 0i64 }\n",
            "E-UNSUPPORTED",
            "超过预算",
        ),
        (
            "nonlinear_aggregate",
            "struct Pair {\n    a: usize,\n    b: usize\n}\nconst fn mknl(x: usize) Pair { x + 1usize\n return Pair(x, x) }\nconst PNL: Pair = mknl(1usize)\nfn main() i64 { let a: [u8; PNL.a] = [0u8; 1]\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "暂只支持",
        ),
        (
            "arity",
            "const fn one(x: usize) usize { return x }\nfn main() i64 { let a: [u8; one()] = [0u8; 1]\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "需要 1 个实参",
        ),
        (
            "unused_arg_error",
            "const fn ignore(x: usize) usize { return 1usize }\nfn main() i64 { let a: [u8; ignore(1usize / 0usize)] = [0u8; 1]\n return 0i64 }\n",
            "E-UNSUPPORTED",
            "除零",
        ),
        (
            "recursion",
            "const fn rec(x: usize) usize { return rec(x) }\nfn main() i64 { let a: [u8; rec(1usize)] = [0u8; 1]\n return 0i64 }\n",
            "E-UNSUPPORTED",
            "嵌套过深/存在循环",
        ),
        (
            "assert_false_scalar",
            "const fn bad(x: usize) usize { assert(x > 0usize)\n return x }\nfn main() i64 { let a: [u8; bad(0usize)] = [0u8; 1]\n return 0i64 }\n",
            "E-UNSUPPORTED",
            "断言失败",
        ),
        (
            "assert_false_aggregate",
            "struct Pair {\n    a: usize,\n    b: usize\n}\nconst fn mkbad() Pair { assert(false)\n return Pair(1usize, 2usize) }\nconst PB: Pair = mkbad()\nfn main() i64 { let a: [u8; PB.a] = [0u8; 1]\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "断言失败",
        ),
        (
            "repeat_index_oob",
            "struct Pair {\n    a: usize,\n    b: usize\n}\nconst fn mkbad() Pair { let mut a = [1usize; 2usize]\n a[2] = 3usize\n return Pair(a[0], a[1]) }\nconst PBAD: Pair = mkbad()\nfn main() i64 { let a: [u8; PBAD.a] = [0u8; 1]\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "越界",
        ),
        (
            "assert_eq_false_scalar",
            "const fn bad(x: usize) usize { assert_eq(x, 5usize)\n return x }\nfn main() i64 { let a: [u8; bad(4usize)] = [0u8; 1]\n return 0i64 }\n",
            "E-UNSUPPORTED",
            "断言失败",
        ),
        (
            "assert_ne_false_scalar",
            "const fn bad(x: usize) usize { assert_ne(x, 5usize)\n return x }\nfn main() i64 { let a: [u8; bad(5usize)] = [0u8; 1]\n return 0i64 }\n",
            "E-UNSUPPORTED",
            "断言失败",
        ),
        (
            "assert_eq_false_aggregate",
            "struct Pair {\n    a: usize,\n    b: usize\n}\nconst fn mkbad() Pair { assert_eq(1usize, 2usize)\n return Pair(1usize, 2usize) }\nconst PB: Pair = mkbad()\nfn main() i64 { let a: [u8; PB.a] = [0u8; 1]\n return 0i64 }\n",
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
fn const_fn_len_scalar_fn_aggregate_fallback_run() {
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
fn main() i64 {
    let a: [u8; sum_local()] = [0u8; 4]
    if a[3] != 0u8 { return 1i64 }
    let b: [u8; sum_repeat(2usize)] = [0u8; 6]
    if b[5] != 0u8 { return 2i64 }
    let c: [u8; pick_local(2usize)] = [0u8; 3]
    if c[2] != 0u8 { return 3i64 }
    let d: [u8; pick_local(5usize)] = [0u8; 5]
    if d[4] != 0u8 { return 4i64 }
    let e: [u8; pick_enum(3usize)] = [0u8; 4]
    if e[3] != 0u8 { return 5i64 }
    let f: [u8; pick_enum_if(2usize)] = [0u8; 4]
    if f[3] != 0u8 { return 6i64 }
    let g: [i64; pick_enum(3usize)] = [7i64; 4]
    if g[3] != 7i64 { return 7i64 }
    let h: [u8; sum_local() + 3usize] = [0u8; 7]
    if h[6] != 0u8 { return 8i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("scalar-agg-fallback", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "长度位置标量 const fn 的聚合回退（局部数组/枚举/结构体）应 exit 0：{out}{err}"
    );
}

#[test]
fn const_fn_len_generic_const_fn_calls_run() {
    let body = r#"
struct P {
    a: usize,
    b: usize
}
const fn tw<const N: usize>(x: usize) usize { return x + N }
const fn total(x: usize) usize { return tw::<3usize>(x) }
const fn addd<const N: usize = 2>(x: usize) usize { return x + N }
const fn usedef(x: usize) usize { return addd(x) }
const fn mkarr<const N: usize>(x: usize) (usize, usize) { return (x, x + N) }
const fn mkpair<const N: usize>() P { return P(N, N + 1usize) }
const fn chain<const N: usize>(x: usize) usize { return addd::<N>(tw::<N>(x)) }
struct Buf {
    data: [u8; total(4usize)]
}
fn main() i64 {
    let a: [u8; total(4usize)] = [0u8; 7]
    if a[6] != 0u8 { return 1i64 }
    let b: [u8; tw::<2usize>(5usize)] = [0u8; 7]
    if b[6] != 0u8 { return 2i64 }
    let c: [u8; usedef(5usize)] = [0u8; 7]
    if c[6] != 0u8 { return 3i64 }
    let d: [u8; mkarr::<3usize>(2usize).1] = [0u8; 5]
    if d[4] != 0u8 { return 4i64 }
    let e: [u8; mkpair::<4usize>().a] = [0u8; 4]
    if e[3] != 0u8 { return 5i64 }
    let f: [u8; mkpair::<4usize>().b] = [0u8; 5]
    if f[4] != 0u8 { return 6i64 }
    let g: [u8; chain::<2usize>(1usize)] = [0u8; 5]
    if g[4] != 0u8 { return 7i64 }
    let h: Buf = Buf([0u8; 7])
    if h.data[6] != 0u8 { return 8i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("generic-const-fn-len", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "数组长度/结构体字段长度里调用泛型 const fn（含嵌套调用与聚合字段）应 exit 0：{out}{err}"
    );
}
