//! GL-11a 主线 R11/R12（2026-12-19）：`const fn` 最小可用形态 + 循环/赋值 + fuel。
//!
//! 语义（05/08 §5.7 的受限常量函数）：
//! - 语法 `const fn name(params) Ret { ... }`（`const` 后紧跟 `fn`；`const NAME: T = ...` 不变）；
//! - 常量求值器可**展开调用**：参数绑定 + `let`（含 `let mut`）+ 赋值/复合赋值（局部变量与字段；
//!   字段赋值 2027-01-01 起：普通字段/位域 RMW/嵌套字段链/复合赋值，仅 `Local` 根）+ `return` +
//!   `if`/`else` + `while`/`for 整数范围`/`loop` + `break`/`continue` + `assert(cond)` 语句 +
//!   嵌套/多级 `const fn` 调用（含 `const` 读取）；结果可用于 `const`/`static` 初值、`const _: () = assert(...)`；
//! - 运行期仍按普通函数调用（不改变代码生成/语义）；
//! - **边界**：非 `const fn` 调用 → `E-UNSUPPORTED`「函数调用不是常量」；**R19 起 `const fn` 可有界递归**
//!   （`fact`/`fib`/互递归；深度 ≤32 层 + 调用预算 1024 次封顶，死递归 → 「嵌套过深」）；
//!   **R20 起 `const fn` 支持局部数组/`const` 数组下标读与 `for-each`（数组迭代；`break`/`continue`；
//!   切片/Vec 迭代仍显式拒绝；下标越界 → 「const fn 的下标越界」）；
//!   **R21 起 `const fn`/`const` 支持结构体字段读**（`p.a`/`l.p.b`/`PS[1].a`/`mk().a`/局部结构体；
//!   全零结构体字段按类型还原零值；引用基字段读仍拒）；
//!   **R22 起 `match` 表达式可作常量**（枚举/`Option`/`Result` 变体 + 载荷绑定、整数/bool/char
//!   字面量、`_` 兜底；`const`/`static` 初值与 `const fn` 内皆可；arm 可读外层 `let`/参数）；
//!   `for-each` 支持数组与 `&数组`/`&mut 数组`（2027-01-01）及数组切片 `arr[a..b]`/`arr[..]`（2027-01-02）；Vec 仍拒、字段与数组下标赋值（`a[i]`/复合/嵌套/结构体数组/位域元素；2027-01-01 起）在常量求值里已支持，解引用赋值仍显式 `E-UNSUPPORTED`（运行期调用不受限）；`let ... else` 常量求值已支持（`const_fn_let_else.rs` 3 tests）；2027-01-01 起 `if let`/`while let` 常量求值也支持（`const_fn_if_let.rs` 2 tests）；
//!   **2027-01-01 起**：`unsafe { }` 按普通块求值、`unchecked { }` 内整数 `+ - *` 回绕（`const_fn_unsafe.rs` 3 tests；`unchecked` 不泄漏进被调 `const fn`）；
//!   `const fn` 调用预算 fuel=1024 次、调用嵌套上限 32 层、**循环迭代预算 fuel=4096 次**；
//!   `const fn` 结果**暂不能用于数组长度/重复次数**（resolve 层长度求值未接函数调用，后续轮）；
//!   `const fn` 里的 `assert` 失败 → `E-ASSERT-FAILED`。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-const-fn-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-fn-home-{tag}"));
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

const BASIC_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const fn add(a: i64, b: i64) i64 {
    return a + b
}

const fn pick(x: i64) i64 {
    if x < 0 {
        return -x
    }
    return x
}

const fn mixed(a: i64, b: i64) i64 {
    let s = add(a, b)
    let q = s * s
    if q > 100 {
        return q - 100
    }
    return q
}

const fn chk(x: i64) i64 {
    assert(x > 0)
    return x
}

const fn noop() {
}

const A: i64 = add(2, 3)
const B: i64 = pick(-7)
const D: i64 = mixed(2, 3)
const E: i64 = mixed(20, 1)
const F: i64 = chk(9)
const _: () = assert(add(2, 3) == 5)
const _: () = assert(pick(-4) == 4)
const _: () = assert(mixed(2, 3) == 25)
const _: () = assert(mixed(20, 1) == 341)
const _: () = assert(chk(3) == 3)
const _: () = noop()
static mut S: i64 = add(10, 20)

fn main() i64 {
    let r = add(4, 5)
    let p = pick(-9)
    if A != 5i64 || B != 7i64 || D != 25i64 || E != 341i64 || F != 9i64 {
        return 1i64
    }
    if r != 9 || p != 9 {
        return 2i64
    }
    unsafe {
        if *S != 30i64 {
            return 3i64
        }
    }
    return 0i64
}
"#;

const NESTED_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const K: i64 = 4

const fn inc(x: i64) i64 {
    return x + 1
}

const fn twice(x: i64) i64 {
    return inc(inc(x))
}

const fn choose(flag: bool, a: i64, b: i64) i64 {
    if flag {
        return a
    }
    return b
}

const fn half(x: f64) f64 {
    return x / 2.0
}

const fn with_const(x: i64) i64 {
    return x + K
}

const fn abs(x: i64) i64 {
    if x < 0 {
        return -x
    }
    return x
}

const T: i64 = twice(5)
const C: i64 = choose(true, 10, 20)
const H: f64 = half(9.0)
const W: i64 = with_const(3)
const AB: i64 = abs(-6)
const _: () = assert(twice(5) == 7)
const _: () = assert(choose(false, 10, 20) == 20)
const _: () = assert(half(8.0) == 4.0)
const _: () = assert(with_const(3) == 7)
const _: () = assert(abs(-6) == 6)

fn main() i64 {
    if T != 7i64 || C != 10i64 || W != 7i64 || AB != 6i64 {
        return 1i64
    }
    if H != 4.5 {
        return 2i64
    }
    let x = choose(true, 1i64, 2i64)
    let y = twice(3)
    if x != 1 || y != 5 {
        return 3i64
    }
    let z = with_const(1)
    if z != 5 {
        return 4i64
    }
    let k = K
    if k != 4i64 {
        return 5i64
    }
    return 0i64
}
"#;

const LOOP_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const fn sum_while(n: i64) i64 {
    let mut i = 0i64
    let mut s = 0i64
    while i < n {
        s += i
        i += 1i64
    }
    return s
}

const fn fact(n: i64) i64 {
    let mut i = 1i64
    let mut r = 1i64
    while i <= n {
        r = r * i
        i = i + 1i64
    }
    return r
}

const fn sum_for(n: i64) i64 {
    let mut s = 0i64
    for i in 0i64..n {
        s = s + i
    }
    return s
}

const fn find_first(n: i64) i64 {
    let mut i = 0i64
    loop {
        if i * i >= n {
            break
        }
        i = i + 1i64
    }
    return i
}

const fn with_break(n: i64) i64 {
    let mut i = 0i64
    let mut s = 0i64
    while i < n {
        i = i + 1i64
        if i == 3i64 {
            continue
        }
        if i > 5i64 {
            break
        }
        s = s + i
    }
    return s
}

const fn sum_assert(n: i64) i64 {
    let mut s = 0i64
    for i in 0i64..n {
        assert(i >= 0i64)
        s += i
    }
    return s
}

const S1: i64 = sum_while(10i64)
const S2: i64 = fact(5i64)
const S3: i64 = sum_for(5i64)
const S4: i64 = find_first(17i64)
const S5: i64 = with_break(10i64)
const S6: i64 = sum_assert(4i64)
const _: () = assert(sum_while(10i64) == 45i64)
const _: () = assert(fact(5i64) == 120i64)
const _: () = assert(sum_for(5i64) == 10i64)
const _: () = assert(find_first(17i64) == 5i64)
const _: () = assert(with_break(10i64) == 12i64)
const _: () = assert(sum_assert(4i64) == 6i64)

fn main() i64 {
    if S1 != 45i64 || S2 != 120i64 || S3 != 10i64 || S4 != 5i64 || S5 != 12i64 || S6 != 6i64 {
        return 1i64
    }
    if sum_while(10i64) != 45i64 || fact(5i64) != 120i64 || sum_for(5i64) != 10i64 {
        return 2i64
    }
    return 0i64
}
"#;

#[test]
fn const_fn_const_static_assert_and_runtime_run() {
    let src = source("const_fn_basic.man", BASIC_SRC);
    let home = target_home("basic");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const fn 常量/static/断言/运行期调用应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn const_fn_nested_bool_float_and_read_run() {
    let src = source("const_fn_nested.man", NESTED_SRC);
    let home = target_home("nested");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const fn 嵌套/bool/浮点/读 const 应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn const_fn_loops_assignments_and_fuel_run() {
    let src = source("const_fn_loops.man", LOOP_SRC);
    let home = target_home("loops");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const fn 循环/赋值/for/loop/break/continue 应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// R19：`const fn` 有界递归——`fact`/`fib`/互递归在编译期求值，结果可作 `const` 初值/断言；
/// 死递归与过深递归由「嵌套上限 32 层」拦住（`E-UNSUPPORTED`「嵌套过深」），不会栈溢出。
const RECURSION_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const fn fact(n: i64) i64 {
    if n <= 1i64 { return 1i64 }
    return n * fact(n - 1i64)
}

const fn fib(n: i64) i64 {
    if n < 2i64 { return n }
    return fib(n - 1i64) + fib(n - 2i64)
}

const fn is_even(n: i64) bool {
    if n == 0i64 { return true }
    return is_odd(n - 1i64)
}

const fn is_odd(n: i64) bool {
    if n == 0i64 { return false }
    return is_even(n - 1i64)
}

const F10: i64 = fact(10i64)
const FIB10: i64 = fib(10i64)
const EV: bool = is_even(10i64)
const OD: bool = is_odd(7i64)
const _: () = assert(fact(5i64) == 120i64)
const _: () = assert(fib(10i64) == 55i64)
const _: () = assert(is_even(10i64))
const _: () = assert(is_odd(7i64))

fn main() i64 {
    if F10 != 3628800i64 { return 1i64 }
    if FIB10 != 55i64 { return 2i64 }
    if EV != true { return 3i64 }
    if OD != true { return 4i64 }
    // 运行期普通调用仍走普通函数（与编译期结果一致）
    if fact(6i64) != 720i64 { return 5i64 }
    return 0i64
}
"#;

#[test]
fn const_fn_recursion_is_bounded_and_runs() {
    let src = source("const_fn_recursion.man", RECURSION_SRC);
    let home = target_home("recursion");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const fn 递归（fact/fib/互递归）应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// R20：`const fn` 局部数组/`const` 数组下标读 + `for-each`（数组迭代；嵌套/`break`/`continue`）；
/// `assert` 与 `const` 初值可用；运行期普通调用一致。
const ARRAY_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const A: [i64; 3] = [10i64, 20i64, 30i64]
const X: i64 = A[1]

const fn sum_arr() i64 {
    let mut s = 0i64
    for x in A {
        s += x
    }
    return s
}

const fn sum_local() i64 {
    let a = [1i64, 2i64, 3i64, 4i64]
    let mut s = 0i64
    for i in 0..4 {
        s += a[i]
    }
    return s
}

const fn nested() i64 {
    let m = [[1i64, 2i64], [3i64, 4i64]]
    let mut s = 0i64
    for row in m {
        for x in row {
            s += x
        }
    }
    return s
}

const fn pick(i: usize) i64 {
    let a = [7i64, 8i64, 9i64]
    return a[i]
}

const fn early_break() i64 {
    let a = [5i64, 6i64, 7i64, 8i64]
    let mut s = 0i64
    for x in a {
        if x == 7i64 { break }
        if x == 6i64 { continue }
        s += x
    }
    return s
}

const fn zero_arr() i64 {
    let z = [0i64; 5]
    return z[3] + z[4]
}

const S1: i64 = sum_arr()
const S2: i64 = sum_local()
const S3: i64 = nested()
const P1: i64 = pick(1usize)
const EB: i64 = early_break()
const Z: i64 = zero_arr()
const _: () = assert(sum_arr() == 60i64)
const _: () = assert(sum_local() == 10i64)
const _: () = assert(nested() == 10i64)
const _: () = assert(pick(1usize) == 8i64)
const _: () = assert(early_break() == 5i64)
const _: () = assert(zero_arr() == 0i64)
const _: () = assert(X == 20i64)
const _: () = assert(A[2] == 30i64)

fn main() i64 {
    if S1 != 60i64 { return 1i64 }
    if S2 != 10i64 { return 2i64 }
    if S3 != 10i64 { return 3i64 }
    if P1 != 8i64 { return 4i64 }
    if EB != 5i64 { return 5i64 }
    if Z != 0i64 { return 6i64 }
    if X != 20i64 { return 7i64 }
    if sum_local() != 10i64 { return 8i64 }
    return 0i64
}
"#;

#[test]
fn const_fn_local_arrays_index_and_foreach_run() {
    let src = source("const_fn_arrays.man", ARRAY_SRC);
    let home = target_home("arrays");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const fn 局部数组/下标/for-each 应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// R21：`const fn`/`const` 结构体字段读——`const` 结构体、嵌套字段、数组元素结构体、`const fn` 参数/
/// 局部/返回结构体、字段再索引（`W.k[1]`）、全零结构体字段零值；`assert` 与 `const` 初值可用。
const FIELD_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Pair {
    a: i64,
    b: i64
}

struct Line {
    p: Pair,
    k: i64
}

enum Msg {
    Idle,
    Move(i64),
    Pair(i64, i64)
}

struct Wrap {
    m: Msg,
    k: [i64; 2]
}

const P: Pair = Pair(1i64, 2i64)
const X: i64 = P.a
const L: Line = Line(Pair(5i64, 6i64), 7i64)
const Y: i64 = L.p.b
const W: Wrap = Wrap(Msg::Move(5i64), [1i64, 2i64])
const Z: i64 = W.k[1]
const PS: [Pair; 2] = [Pair(1i64, 2i64), Pair(3i64, 4i64)]
const Q1: i64 = PS[1].a
const Q2: i64 = PS[0].b
const ZP: Pair = Pair(0i64, 0i64)
const ZX: i64 = ZP.a + 1i64

const fn sum(p: Pair) i64 {
    return p.a + p.b
}

const fn sum_line(l: Line) i64 {
    return l.p.a + l.p.b + l.k
}

const fn mk(a: i64, b: i64) Pair {
    return Pair(a, b)
}

const fn local_pair() i64 {
    let p = Pair(11i64, 12i64)
    let l = Line(p, 13i64)
    return l.p.b + l.k
}

const S: i64 = sum(Pair(3i64, 4i64))
const S2: i64 = sum_line(L)
const S3: i64 = mk(8i64, 9i64).a
const S4: i64 = local_pair()
const _: () = assert(P.a == 1i64)
const _: () = assert(sum_line(L) == 18i64)
const _: () = assert(mk(8i64, 9i64).b == 9i64)
const _: () = assert(local_pair() == 25i64)
const _: () = assert(PS[1].a == 3i64)

fn main() i64 {
    if X != 1i64 { return 1i64 }
    if Y != 6i64 { return 2i64 }
    if Z != 2i64 { return 3i64 }
    if Q1 != 3i64 { return 4i64 }
    if Q2 != 2i64 { return 5i64 }
    if ZX != 1i64 { return 6i64 }
    if S != 7i64 { return 7i64 }
    if S2 != 18i64 { return 8i64 }
    if S3 != 8i64 { return 9i64 }
    if S4 != 25i64 { return 10i64 }
    return 0i64
}
"#;

#[test]
fn const_fn_struct_field_reads_run() {
    let src = source("const_fn_fields.man", FIELD_SRC);
    let home = target_home("fields");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const fn 结构体字段读应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// R22：`match` 常量求值——枚举变体（含载荷绑定）/`Option`/`Result`/整数字面量/bool/char/`_`；
/// `const` 初值与 `const fn` 内（arm 可读外层局部/参数）；match 返回枚举值；全零枚举（`[Msg::Idle; N]`）。
const MATCH_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

enum Color {
    Red,
    Green,
    Blue
}

enum Msg {
    Idle,
    Move(i64),
    Pair(i64, i64)
}

const C: Color = Color::Green
const M: Msg = Msg::Pair(3i64, 4i64)
const X: i64 = match C { Color::Red => 1i64, Color::Green => 2i64, Color::Blue => 3i64 }
const Y: i64 = match M { Msg::Idle => 0i64, Msg::Move(v) => v, Msg::Pair(a, b) => a + b }
const Z: i64 = match 7i64 { 0 => 10i64, 7 => 70i64, _ => 99i64 }
const B: i64 = match true { true => 1i64, _ => 0i64 }
const CH: i64 = match 'm' { 'a' => 1i64, 'm' => 2i64, _ => 3i64 }
const O: Option<i64> = Option::Some(5i64)
const ON: i64 = match O { Option::Some(v) => v + 1i64, Option::None => 0i64 }
const R: Result<i64, u8> = Result::Err(3u8)
const RN: i64 = match R { Result::Ok(v) => v, Result::Err(e) => e as i64 }
const IDLES: [Msg; 3] = [Msg::Idle; 3]

const fn cls(x: i64) i64 {
    return match x { 0 => 10i64, 1 => 20i64, _ => 30i64 }
}

const fn msg_n(m: Msg) i64 {
    return match m {
        Msg::Idle => 0i64,
        Msg::Move(v) => v,
        Msg::Pair(a, b) => a + b
    }
}

const fn with_base(m: Msg) i64 {
    let base = 100i64
    return match m {
        Msg::Idle => base,
        Msg::Move(v) => base + v,
        Msg::Pair(a, b) => base + a + b
    }
}

const fn zero_enum() i64 {
    return match IDLES[1] { Msg::Idle => 7i64, Msg::Move(v) => v, Msg::Pair(a, b) => a + b }
}

const fn second(m: Msg) i64 {
    return match m {
        Msg::Idle => 0i64,
        Msg::Move(v) => v,
        Msg::Pair(_, b) => b
    }
}

const fn next(c: Color) Color {
    return match c {
        Color::Red => Color::Green,
        Color::Green => Color::Blue,
        Color::Blue => Color::Red
    }
}

const NC: Color = next(Color::Red)
const NCN: i64 = match NC { Color::Red => 1i64, Color::Green => 2i64, Color::Blue => 3i64 }
const A1: i64 = cls(1i64)
const A2: i64 = msg_n(Msg::Move(9i64))
const A3: i64 = with_base(Msg::Pair(5i64, 6i64))
const A4: i64 = zero_enum()
const A5: i64 = second(Msg::Pair(8i64, 9i64))
const _: () = assert(X == 2i64)
const _: () = assert(Y == 7i64)
const _: () = assert(Z == 70i64)
const _: () = assert(B == 1i64)
const _: () = assert(CH == 2i64)
const _: () = assert(ON == 6i64)
const _: () = assert(RN == 3i64)
const _: () = assert(cls(0i64) == 10i64)
const _: () = assert(msg_n(Msg::Pair(1i64, 2i64)) == 3i64)
const _: () = assert(with_base(Msg::Idle) == 100i64)
const _: () = assert(zero_enum() == 7i64)
const _: () = assert(second(Msg::Pair(1i64, 2i64)) == 2i64)
const _: () = assert(NCN == 2i64)

fn main() i64 {
    if X != 2i64 { return 1i64 }
    if Y != 7i64 { return 2i64 }
    if Z != 70i64 { return 3i64 }
    if B != 1i64 { return 4i64 }
    if CH != 2i64 { return 5i64 }
    if ON != 6i64 { return 6i64 }
    if RN != 3i64 { return 7i64 }
    if A1 != 20i64 { return 8i64 }
    if A2 != 9i64 { return 9i64 }
    if A3 != 111i64 { return 10i64 }
    if A4 != 7i64 { return 11i64 }
    if A5 != 9i64 { return 12i64 }
    if NCN != 2i64 { return 13i64 }
    if cls(5i64) != 30i64 { return 14i64 }
    if msg_n(Msg::Pair(2i64, 3i64)) != 5i64 { return 15i64 }
    if second(Msg::Pair(3i64, 4i64)) != 4i64 { return 16i64 }
    return 0i64
}
"#;

#[test]
fn const_fn_match_expressions_run() {
    let src = source("const_fn_match.man", MATCH_SRC);
    let home = target_home("match");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "常量 match（枚举/字面量/Option/Result/外层局部）应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn const_fn_boundaries_are_diagnostics() {
    let mut cases: Vec<(String, String, &str, &str)> = vec![
        (
            "nonconst_call.man".to_string(),
            "fn plain() i64 { return 1 }\nconst X: i64 = plain()\nfn main() i64 { return 0i64 }\n"
                .to_string(),
            "E-UNSUPPORTED",
            "不是 `const fn`",
        ),
        (
            "const_fn_calls_nonconst.man".to_string(),
            "fn plain() i64 { return 1 }\nconst fn bad() i64 { return plain() }\nconst X: i64 = bad()\nfn main() i64 { return 0i64 }\n"
                .to_string(),
            "E-UNSUPPORTED",
            "不是 `const fn`",
        ),
        (
            // R19：递归允许但有界；无基例死递归 → 嵌套上限 32 层。
            "recursion.man".to_string(),
            "const fn rec(n: i64) i64 { return rec(n - 1i64) }\nconst X: i64 = rec(1i64)\nfn main() i64 { return 0i64 }\n"
                .to_string(),
            "E-UNSUPPORTED",
            "嵌套过深",
        ),
        (
            // R19：有基例但深度超过 32 层 → 仍拒绝（需控制在 32 层内）。
            "recursion_depth.man".to_string(),
            "const fn down(n: i64) i64 {\n    if n == 0i64 { return 0i64 }\n    return 1i64 + down(n - 1i64)\n}\nconst X: i64 = down(40i64)\nfn main() i64 { return 0i64 }\n"
                .to_string(),
            "E-UNSUPPORTED",
            "嵌套过深",
        ),
        (
            "loop_fuel.man".to_string(),
            "const fn spin() i64 {\n    let mut i = 0i64\n    while i < 100000i64 {\n        i += 1i64\n    }\n    return i\n}\nconst X: i64 = spin()\nfn main() i64 { return 0i64 }\n"
                .to_string(),
            "E-UNSUPPORTED",
            "循环迭代预算 4096",
        ),
        (
            "loop_forever.man".to_string(),
            "const fn spin() i64 {\n    loop { }\n    return 0i64\n}\nconst X: i64 = spin()\nfn main() i64 { return 0i64 }\n"
                .to_string(),
            "E-UNSUPPORTED",
            "循环迭代预算 4096",
        ),
        (
            // 2027-01-01：数组下标赋值已支持（见 `const_fn_array_index_assignments_run`）；解引用赋值仍拒绝。
            "assign_deref.man".to_string(),
            "const fn bad(p: *mut i64) i64 {\n    unsafe { *p = 1i64 }\n    return 0i64\n}\nconst X: i64 = bad(0i64 as *mut i64)\nfn main() i64 { return 0i64 }\n"
                .to_string(),
            "E-UNSUPPORTED",
            "暂不支持给解引用赋值",
        ),
        (
            // 动态下标（局部变量）绕过 checker 的静态越界检查，由常量求值器按读路径同口径报错。
            "assign_index_oob.man".to_string(),
            "const fn bad() i64 {\n    let mut a = [1i64, 2i64]\n    let n = 2i64\n    a[n] = 3i64\n    return a[0]\n}\nconst X: i64 = bad()\nfn main() i64 { return 0i64 }\n"
                .to_string(),
            "E-UNSUPPORTED",
            "const fn 的下标越界",
        ),
        (
            "assign_index_neg.man".to_string(),
            "const fn bad() i64 {\n    let mut a = [1i64, 2i64]\n    let n = -1i64\n    a[n] = 3i64\n    return a[0]\n}\nconst X: i64 = bad()\nfn main() i64 { return 0i64 }\n"
                .to_string(),
            "E-UNSUPPORTED",
            "const fn 的下标越界（下标 -1",
        ),
        (
            // R20：下标越界在编译期显式报错（不给错值/不拖到运行期）；`a[n]`（n=2，长度 2）。
            "index_oob.man".to_string(),
            "const fn bad() i64 {\n    let a = [1i64, 2i64]\n    let n = 2i64\n    return a[n]\n}\nconst X: i64 = bad()\nfn main() i64 { return 0i64 }\n"
                .to_string(),
            "E-UNSUPPORTED",
            "const fn 的下标越界",
        ),
        (
            "break_outside.man".to_string(),
            "const fn bad() i64 {\n    break\n    return 0i64\n}\nconst X: i64 = bad()\nfn main() i64 { return 0i64 }\n"
                .to_string(),
            "E-UNSUPPORTED",
            "break/continue 只能出现在循环里",
        ),
        (
            "assert_in_const_fn.man".to_string(),
            "const fn chk(x: i64) i64 {\n    assert(x > 0)\n    return x\n}\nconst X: i64 = chk(-1i64)\nfn main() i64 { return 0i64 }\n"
                .to_string(),
            "E-ASSERT-FAILED",
            "编译期断言失败",
        ),
        (
            "const_fn_in_array_len.man".to_string(),
            "enum K { A, B }\nconst fn len() usize { if let K::A = K::A { return 1usize }\n return 2usize }\nstruct S {\n    a: [u8; len()],\n}\nfn main() i64 { return 0i64 }\n"
                .to_string(),
            "E-UNSUPPORTED",
            "枚举变体模式",
        ),
    ];

    // 调用嵌套过深（40 层链 > 上限 32）。
    let mut depth = String::from("#[panic_handler]\nfn on_panic() ! { loop { } }\n\n");
    for i in 0..40 {
        if i == 39 {
            depth.push_str(&format!("const fn f{i}() i64 {{ return 1i64 }}\n"));
        } else {
            depth.push_str(&format!(
                "const fn f{i}() i64 {{ return f{}() + 1i64 }}\n",
                i + 1
            ));
        }
    }
    depth.push_str("const X: i64 = f0()\nfn main() i64 { return 0i64 }\n");
    cases.push(("depth.man".to_string(), depth, "E-UNSUPPORTED", "嵌套过深"));

    // fuel：深度 11 的满二叉树 = 2047 次 const fn 调用 > 预算 1024。
    fn tree(d: usize) -> String {
        if d == 0 {
            "1i64".to_string()
        } else {
            format!("s({}, {})", tree(d - 1), tree(d - 1))
        }
    }
    let fuel = format!(
        "#[panic_handler]\nfn on_panic() ! {{ loop {{ }} }}\n\nconst fn s(a: i64, b: i64) i64 {{ return a + b }}\nconst X: i64 = {}\nfn main() i64 {{ return 0i64 }}\n",
        tree(11)
    );
    cases.push(("fuel.man".to_string(), fuel, "E-UNSUPPORTED", "fuel"));

    for (name, text, code, needle) in &cases {
        let src = source(name, text);
        let home = target_home("neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(err.contains(code), "{name} 应含 {code}：{err}");
        assert!(err.contains(needle), "{name} 应含「{needle}」：{err}");
    }
}

/// 2027-01-01 GL-11a：`const fn` 内数组下标赋值——`a[i] = v`/`a[i] += v`（循环动态下标）、嵌套二维
/// `m[i][j]`、结构体数组字段 `p.xs[i]`/`v[i].xs[j]`、位域数组元素 RMW 截断；`const`/`const _: () = assert`/
/// `static` 初值与运行期普通调用一致；解引用赋值仍 `E-UNSUPPORTED`（见 `const_fn_boundaries_are_diagnostics`）。
#[test]
fn const_fn_array_index_assignments_run() {
    let text = r#"#[panic_handler]
fn on_panic() ! { loop { } }

struct P {
    xs: [i64; 3],
    k: i64,
}

struct Reg {
    a: u8 : 3,
    b: u8 : 5,
}

const fn fill() i64 {
    let mut a = [1i64, 2i64, 3i64]
    a[0] = 10i64
    a[1] += 5i64
    return a[0] + a[1] + a[2]
}

const fn loop_sum() i64 {
    let mut a = [0i64; 6]
    let mut i = 0i64
    while i < 6i64 {
        a[i] = i * i
        i += 1i64
    }
    let mut s = 0i64
    let mut j = 0i64
    while j < 6i64 {
        s += a[j]
        j += 1i64
    }
    return s
}

const fn nested() i64 {
    let mut m = [[1i64, 2i64], [3i64, 4i64]]
    m[1][0] = 9i64
    m[0][1] += 3i64
    return m[0][0] + m[0][1] + m[1][0] + m[1][1]
}

const fn st() i64 {
    let mut p = P([1i64, 2i64, 3i64], 4i64)
    p.xs[1] = 20i64
    p.xs[2] += 5i64
    return p.xs[0] + p.xs[1] + p.xs[2] + p.k
}

const fn arrst() i64 {
    let mut v = [P([1i64, 2i64, 3i64], 4i64), P([5i64, 6i64, 7i64], 8i64)]
    v[1].xs[0] = 50i64
    v[1].k += 1i64
    return v[0].xs[2] + v[1].xs[0] + v[1].k
}

const fn bf() u8 {
    let mut rs = [Reg(0u8, 0u8), Reg(1u8, 2u8)]
    rs[0].a = 5u8
    rs[0].b = 3u8
    rs[1].a += 7u8
    return rs[0].a + rs[0].b + rs[1].a + rs[1].b
}

const fn usize_fill() i64 {
    let mut a = [0i64; 3]
    let mut i = 0usize
    while i < 3usize {
        a[i] = (i as i64) + 10i64
        i += 1usize
    }
    return a[0] + a[2]
}

const fn alias_and_subarray() i64 {
    let mut a = [5i64, 6i64, 7i64]
    a[0] = a[1]
    let mut m = [[1i64, 2i64], [3i64, 4i64]]
    m[0] = [7i64, 8i64]
    return a[0] + m[0][0] + m[0][1]
}

const A: i64 = fill()
const _: () = assert(loop_sum() == 55i64)
const U: i64 = usize_fill()
const X: i64 = alias_and_subarray()
const N: i64 = nested()
const S: i64 = st()
const R: i64 = arrst()
const B: u8 = bf()
static L: i64 = loop_sum()

fn main() i64 {
    if A != 20i64 { return 1i64 }
    if N != 19i64 { return 2i64 }
    if S != 33i64 { return 3i64 }
    if R != 62i64 { return 4i64 }
    if B != 10u8 { return 5i64 }
    unsafe { if *L != 55i64 { return 6i64 } }
    // 运行期仍走普通函数路径，结果与编译期求值一致。
    if fill() != 20i64 { return 7i64 }
    if loop_sum() != 55i64 { return 8i64 }
    if bf() != 10u8 { return 9i64 }
    if U != 22i64 { return 10i64 }
    if X != 21i64 { return 11i64 }
    return 0i64
}
"#;
    let src = source("const_fn_index_assign.man", text);
    let home = target_home("idxassign");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const fn 数组下标赋值（静态/运行期）应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}
