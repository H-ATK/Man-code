//! GAP-25（第 159 轮）：编译器正确性 conformance 第一刀。
//!
//! 覆盖四类证据（都在 `check.cmd` 里跑，不是 `#[ignore]` 长跑）：
//! 1. **语义 conformance 矩阵**：27 个语言特性用例，`-O0` 与 `-O2` 各跑一次，
//!    **stdout 必须与期望完全一致、退出码 0、两个优化级输出逐字节相同**；
//! 2. **Man↔C 差分 smoke**：6 个纯整数/分支/循环程序，Man `-O0/-O2` 与 clang `-O0/-O2`
//!    四路退出码必须完全一致（H2 差分的最小常驻集；H2 长跑仍是 `#[ignore]` + 夜间脚本）；
//! 3. **IR/MIR 确定性**：同一输入多次 `--emit-ir`/`--emit-mir` 输出逐字节相同
//!    （可复现构建的第一条基线）；
//! 4. **多目标 smoke**：7 个 target 在 `-O0/-O2` 都能出 IR 且含 target triple。
//!
//! 备注：这不是完整 conformance 套件（GAP-25 关闭条件还差 ≥200 例规模、错编译检测、
//! 多目标多 O 级 CI 实跑、可复现构建哈希）；本轮只落"常驻、可判定、防静默错值"的最小集。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn workdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-conformance-{tag}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建 conformance 临时目录");
    d
}

fn find_tool(name: &str) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(path) = std::env::var("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        dirs.push(PathBuf::from(&home).join("llvm").join("bin"));
    }
    for dir in dirs {
        for candidate in [dir.join(format!("{name}.exe")), dir.join(name)] {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

const HEADER: &str = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n";

/// 语义 conformance 用例：`(名字, 源码主体, 期望 stdout)`。
///
/// 每个主体都自带 `#[panic_handler]` 之后的内容（含 `main`），期望 stdout 是不带换行的值。
fn conformance_cases() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        (
            "arith_precedence",
            "fn main() i64 {\n    let a = 2i64 + 3i64 * 4i64 - 6i64 / 2i64\n    let b = a % 5i64\n    print(\"@{b}\")\n    return 0i64\n}\n",
            "1",
        ),
        (
            "while_sum",
            "fn main() i64 {\n    let mut i = 1i64\n    let mut s = 0i64\n    while i <= 10i64 {\n        s = s + i\n        i = i + 1i64\n    }\n    print(\"@{s}\")\n    return 0i64\n}\n",
            "55",
        ),
        (
            "for_range_sum",
            "fn main() i64 {\n    let mut s = 0i64\n    for i in 0i64..10i64 {\n        s = s + i\n    }\n    print(\"@{s}\")\n    return 0i64\n}\n",
            "45",
        ),
        (
            "for_continue_break",
            "fn main() i64 {\n    let mut s = 0i64\n    for i in 1i64..20i64 {\n        if i % 2i64 == 0i64 {\n            continue\n        }\n        if i > 15i64 {\n            break\n        }\n        s = s + i\n    }\n    print(\"@{s}\")\n    return 0i64\n}\n",
            "64",
        ),
        (
            "recursion_factorial",
            "fn fact(n: i64) i64 {\n    if n <= 1i64 {\n        return 1i64\n    }\n    return n * fact(n - 1i64)\n}\nfn main() i64 {\n    print(\"@{fact(6i64)}\")\n    return 0i64\n}\n",
            "720",
        ),
        (
            "fib_loop",
            "fn main() i64 {\n    let mut a = 0i64\n    let mut b = 1i64\n    let mut i = 0i64\n    while i < 10i64 {\n        let t = a + b\n        a = b\n        b = t\n        i = i + 1i64\n    }\n    print(\"@{a}\")\n    return 0i64\n}\n",
            "55",
        ),
        (
            "struct_field_mutate",
            "struct P {\n    x: i64,\n    y: i64,\n}\nfn main() i64 {\n    let mut p = P(3i64, 4i64)\n    p.x = p.x + p.y\n    print(\"@{p.x * p.y}\")\n    return 0i64\n}\n",
            "28",
        ),
        (
            "enum_match_payload",
            "enum E {\n    A,\n    B(i64),\n    C(i64, i64),\n}\nfn val(e: E) i64 {\n    return match e {\n        E::A => 1i64,\n        E::B(x) => x,\n        E::C(x, y) => x + y,\n    }\n}\nfn main() i64 {\n    print(\"@{val(E::A) + val(E::B(7i64)) + val(E::C(2i64, 3i64))}\")\n    return 0i64\n}\n",
            "13",
        ),
        (
            "array_for_each_sum",
            "fn main() i64 {\n    let a = [1i64, 2i64, 3i64, 4i64, 5i64]\n    let mut s = 0i64\n    for x in a {\n        s = s + x\n    }\n    print(\"@{s}\")\n    return 0i64\n}\n",
            "15",
        ),
        (
            "slice_param_sum",
            "fn sum(xs: &[i64]) i64 {\n    let mut s = 0i64\n    for x in xs {\n        s = s + x\n    }\n    return s\n}\nfn main() i64 {\n    let a = [1i64, 2i64, 3i64, 4i64]\n    print(\"@{sum(&a)}\")\n    return 0i64\n}\n",
            "10",
        ),
        (
            "vec_push_for_each_sum",
            "fn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 10i64)\n    vec_push(v, 20i64)\n    vec_push(v, 30i64)\n    let mut s = 0i64\n    for x in v {\n        s = s + x\n    }\n    print(\"@{s}\")\n    return 0i64\n}\n",
            "60",
        ),
        (
            "closure_capture",
            "fn main() i64 {\n    let n = 10i64\n    let c = |x: i64| -> i64 {\n        return x + n\n    }\n    print(\"@{c(5i64)}\")\n    return 0i64\n}\n",
            "15",
        ),
        (
            "fn_pointer_call",
            "fn add1(x: i64) i64 {\n    return x + 1i64\n}\nfn main() i64 {\n    let f: fn(i64) -> i64 = add1\n    print(\"@{f(41i64)}\")\n    return 0i64\n}\n",
            "42",
        ),
        (
            "trait_static_dispatch",
            "trait Area {\n    fn area(&self) i64\n}\nstruct Sq {\n    s: i64,\n}\nimpl Area for Sq {\n    fn area(&self) i64 {\n        return self.s * self.s\n    }\n}\nfn main() i64 {\n    let q = Sq(5i64)\n    print(\"@{q.area()}\")\n    return 0i64\n}\n",
            "25",
        ),
        (
            "dyn_trait_dispatch",
            "trait Shape {\n    fn area(&self) i64\n}\nstruct Circle {\n    r: i64,\n}\nimpl Shape for Circle {\n    fn area(&self) i64 {\n        return self.r * self.r\n    }\n}\nstruct Square {\n    s: i64,\n}\nimpl Shape for Square {\n    fn area(&self) i64 {\n        return self.s * self.s\n    }\n}\nfn measure(x: &dyn Shape) i64 {\n    return x.area()\n}\nfn main() i64 {\n    let c = Circle(3i64)\n    let s = Square(4i64)\n    print(\"@{measure(&c as &dyn Shape) + measure(&s as &dyn Shape)}\")\n    return 0i64\n}\n",
            "25",
        ),
        (
            "result_match",
            "fn make(ok: bool) Result<i64, i64> {\n    if ok {\n        return Result::Ok(7i64)\n    }\n    return Result::Err(9i64)\n}\nfn get(r: Result<i64, i64>) i64 {\n    return match r {\n        Result::Ok(v) => v,\n        Result::Err(e) => e,\n    }\n}\nfn main() i64 {\n    print(\"@{get(make(true)) + get(make(false))}\")\n    return 0i64\n}\n",
            "16",
        ),
        (
            "option_match",
            "fn opt(o: bool) Option<i64> {\n    if o {\n        return Option::Some(5i64)\n    }\n    return Option::None\n}\nfn get(x: Option<i64>) i64 {\n    return match x {\n        Option::Some(v) => v,\n        Option::None => 0i64,\n    }\n}\nfn main() i64 {\n    print(\"@{get(opt(true)) + get(opt(false))}\")\n    return 0i64\n}\n",
            "5",
        ),
        (
            "try_operator",
            "fn step(x: i64) Result<i64, i64> {\n    if x > 0i64 {\n        return Result::Ok(x * 2i64)\n    }\n    return Result::Err(99i64)\n}\nfn add(x: i64) Result<i64, i64> {\n    let a = step(x)?\n    let b = step(a)?\n    return Result::Ok(a + b)\n}\nfn main() i64 {\n    let ok = match add(1i64) {\n        Result::Ok(v) => v,\n        Result::Err(e) => e,\n    }\n    let bad = match add(-1i64) {\n        Result::Ok(v) => v,\n        Result::Err(e) => e,\n    }\n    print(\"@{ok} @{bad}\")\n    return 0i64\n}\n",
            "6 99",
        ),
        (
            "mut_ref_param",
            "fn inc(p: &mut i64) {\n    *p = *p + 1i64\n}\nfn main() i64 {\n    let mut x = 4i64\n    inc(&mut x)\n    print(\"@{x}\")\n    return 0i64\n}\n",
            "5",
        ),
        (
            "atomics_rmw",
            "static mut A: AtomicU64 = 0\nfn main() i64 {\n    unsafe {\n        atomic_store_u64(A, 10u64, 4u32)\n        let _ = atomic_fetch_add_u64(A, 5u64, 4u32)\n        let v = atomic_load_u64(A, 4u32)\n        print(\"@{v}\")\n    }\n    return 0i64\n}\n",
            "15",
        ),
        (
            "bitops",
            "fn main() i64 {\n    let a = (1i64 << 10i64) | 5i64\n    let b = (a ^ 3i64) & 4095i64\n    print(\"@{b}\")\n    return 0i64\n}\n",
            "1030",
        ),
        (
            "float_format_and_cast",
            "fn main() i64 {\n    let x = 1.5 + 2.25\n    let y = (3.9) as i64\n    print(\"@{x} @{y}\")\n    return 0i64\n}\n",
            "3.75 3",
        ),
        (
            "char_cast",
            "fn main() i64 {\n    let c = 'A'\n    let n = c as i64\n    print(\"@{n}\")\n    return 0i64\n}\n",
            "65",
        ),
        (
            "short_circuit_avoid_rhs",
            "static mut HIT: i64 = 0\nfn bump() bool {\n    unsafe {\n        let p = HIT as *mut i64\n        *p = *p + 1i64\n    }\n    return true\n}\nfn main() i64 {\n    let a = false && bump()\n    let b = true || bump()\n    let _ = a\n    let _ = b\n    unsafe {\n        let p = HIT as *mut i64\n        print(\"@{*p}\")\n    }\n    return 0i64\n}\n",
            "0",
        ),
        (
            "bool_and_else",
            "fn main() i64 {\n    let a = 3i64 < 5i64\n    let b = 2i64 != 2i64\n    let mut r = 0i64\n    if a && !b {\n        r = 1i64\n    } else {\n        r = 2i64\n    }\n    print(\"@{r}\")\n    return 0i64\n}\n",
            "1",
        ),
        (
            "early_returns_chain",
            "fn grade(n: i64) i64 {\n    if n >= 90i64 { return 4i64 }\n    if n >= 75i64 { return 3i64 }\n    if n >= 60i64 { return 2i64 }\n    return 1i64\n}\nfn main() i64 {\n    print(\"@{grade(95i64) + grade(80i64) + grade(60i64) + grade(10i64)}\")\n    return 0i64\n}\n",
            "10",
        ),
        (
            "array_index_write",
            "fn main() i64 {\n    let mut a = [0i64; 4]\n    let mut i = 0i64\n    while i < 4i64 {\n        a[i] = i * i\n        i = i + 1i64\n    }\n    print(\"@{a[0] + a[1] + a[2] + a[3]}\")\n    return 0i64\n}\n",
            "14",
        ),
    ]
}

/// 1) 语义 conformance 矩阵：`-O0` 与 `-O2` 都跑，stdout/退出码/两优化级一致。
#[test]
fn conformance_semantics_matrix_is_consistent_across_optimization_levels() {
    let d = workdir("matrix");
    let cases = conformance_cases();
    assert!(
        cases.len() >= 20,
        "conformance 矩阵至少要 20 例（当前 {}）",
        cases.len()
    );
    let mut checked = 0usize;
    for (name, body, expected) in &cases {
        let path = d.join(format!("{name}.man"));
        std::fs::write(&path, format!("{HEADER}{body}")).expect("写 conformance 源");
        let mut outputs: Vec<(String, Option<i32>)> = Vec::new();
        for opt in ["-O0", "-O2"] {
            let out = Command::new(lanc())
                .args([opt, "--run"])
                .arg(&path)
                .output()
                .expect("跑 lanc --run");
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let code = out.status.code();
            assert!(
                out.status.success(),
                "{name} {opt} 退出码 {code:?}，stderr={}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(
                stdout,
                *expected,
                "{name} {opt} 输出不对（stderr={}）",
                String::from_utf8_lossy(&out.stderr)
            );
            outputs.push((stdout, code));
            checked += 1;
        }
        assert_eq!(
            outputs[0], outputs[1],
            "{name}: -O0 与 -O2 输出/退出码不一致"
        );
    }
    assert_eq!(checked, cases.len() * 2);
    let _ = std::fs::remove_dir_all(&d);
}

/// 2) Man↔C 差分 smoke：纯整数/分支/循环，四路退出码（Man -O0/-O2，clang -O0/-O2）必须一致。
#[test]
fn man_vs_c_differential_smoke_matches_across_optimization_levels() {
    let Some(clang) = find_tool("clang") else {
        eprintln!("跳过：没有 clang");
        return;
    };
    // (name, Man 主体, C 主体)：两边算同一个 v0，返回 v0 & 255。
    let cases: &[(&str, &str, &str)] = &[
        (
            "sum_loop",
            "    let mut v0 = 0i64\n    let mut i = 0i64\n    while i < 100i64 {\n        v0 = (v0 + i) & 1023i64\n        i = i + 1i64\n    }\n",
            "    long long v0 = 0;\n    long long i = 0;\n    while (i < 100) {\n        v0 = (v0 + i) & 1023;\n        i = i + 1;\n    }\n",
        ),
        (
            "bit_mix",
            "    let mut v0 = (1i64 << 8i64) & 1023i64\n    v0 = (v0 ^ 77i64) & 1023i64\n    v0 = (v0 | 3i64) & 1023i64\n    v0 = (v0 << 2i64) & 1023i64\n",
            "    long long v0 = (1LL << 8) & 1023;\n    v0 = (v0 ^ 77) & 1023;\n    v0 = (v0 | 3) & 1023;\n    v0 = (v0 << 2) & 1023;\n",
        ),
        (
            "branches",
            "    let mut v0 = 0i64\n    let mut i = 0i64\n    while i < 40i64 {\n        if i % 3i64 == 0i64 {\n            v0 = (v0 + 7i64) & 1023i64\n        } else {\n            if i % 3i64 == 1i64 {\n                v0 = (v0 - 2i64) & 1023i64\n            } else {\n                v0 = (v0 * 2i64) & 1023i64\n            }\n        }\n        i = i + 1i64\n    }\n",
            "    long long v0 = 0;\n    long long i = 0;\n    while (i < 40) {\n        if (i % 3 == 0) {\n            v0 = (v0 + 7) & 1023;\n        } else {\n            if (i % 3 == 1) {\n                v0 = (v0 - 2) & 1023;\n            } else {\n                v0 = (v0 * 2) & 1023;\n            }\n        }\n        i = i + 1;\n    }\n",
        ),
        (
            "division_modulo",
            "    let mut v0 = 123i64\n    let mut i = 1i64\n    while i <= 9i64 {\n        v0 = (v0 / i + v0 % (i + 2i64)) & 1023i64\n        i = i + 1i64\n    }\n",
            "    long long v0 = 123;\n    long long i = 1;\n    while (i <= 9) {\n        v0 = (v0 / i + v0 % (i + 2)) & 1023;\n        i = i + 1;\n    }\n",
        ),
        (
            "recursion",
            "    let mut v0 = 0i64\n    let mut i = 1i64\n    while i <= 6i64 {\n        v0 = (v0 + fact(i)) & 1023i64\n        i = i + 1i64\n    }\n",
            "    long long v0 = 0;\n    long long i = 1;\n    while (i <= 6) {\n        v0 = (v0 + fact(i)) & 1023;\n        i = i + 1;\n    }\n",
        ),
        (
            "shift_mask",
            "    let mut v0 = 5i64\n    let mut i = 0i64\n    while i < 8i64 {\n        v0 = ((v0 << (i & 3i64)) ^ (v0 >> 1i64)) & 1023i64\n        i = i + 1i64\n    }\n",
            "    long long v0 = 5;\n    long long i = 0;\n    while (i < 8) {\n        v0 = ((v0 << (i & 3)) ^ (v0 >> 1)) & 1023;\n        i = i + 1;\n    }\n",
        ),
    ];
    let d = workdir("diff");
    let mut compared = 0usize;
    for (name, man_body, c_body) in cases {
        let man_src = format!(
            "{HEADER}fn fact(n: i64) i64 {{\n    if n <= 1i64 {{\n        return 1i64\n    }}\n    return (n * fact(n - 1i64)) & 1023i64\n}}\nfn main() i64 {{\n{man_body}    return v0 & 255i64\n}}\n"
        );
        let man_path = d.join(format!("{name}.man"));
        std::fs::write(&man_path, man_src).expect("写 Man 差分源");
        let c_src = format!(
            "static long long fact(long long n) {{\n    if (n <= 1) return 1;\n    return (n * fact(n - 1)) & 1023;\n}}\nint main(void) {{\n{c_body}    return (int)(v0 & 255);\n}}\n"
        );
        let c_path = d.join(format!("{name}.c"));
        std::fs::write(&c_path, c_src).expect("写 C 差分源");

        let mut codes: Vec<(&str, Option<i32>)> = Vec::new();
        for opt in ["-O0", "-O2"] {
            let out = Command::new(lanc())
                .args([opt, "--run"])
                .arg(&man_path)
                .output()
                .expect("跑 Man 差分");
            let err = String::from_utf8_lossy(&out.stderr);
            // `--run` 转发程序退出码（这里是非零的 v0 & 255），所以不能要求 status.success()；
            // 编译失败会带 "error[" 诊断，运行时 panic 会带 "panicked"，都要排除。
            assert!(
                !err.contains("error[") && !err.contains("panicked"),
                "{name}: Man {opt} 编译/运行失败：{err}"
            );
            codes.push((
                if opt == "-O0" { "man -O0" } else { "man -O2" },
                out.status.code(),
            ));
        }
        for opt in ["-O0", "-O2"] {
            let exe = d.join(format!("{name}-{opt}.exe"));
            let built = Command::new(&clang)
                .arg(opt)
                .arg(&c_path)
                .arg("-o")
                .arg(&exe)
                .output()
                .expect("跑 clang");
            assert!(
                built.status.success(),
                "{name}: clang {opt} 编译失败：{}",
                String::from_utf8_lossy(&built.stderr)
            );
            let run = Command::new(&exe).output().expect("跑 C 产物");
            codes.push((
                if opt == "-O0" {
                    "clang -O0"
                } else {
                    "clang -O2"
                },
                run.status.code(),
            ));
        }
        let first = codes[0].1;
        for (label, code) in &codes {
            assert_eq!(
                *code, first,
                "{name}: 四路退出码不一致（{label}={code:?}，基准 man -O0={first:?}）"
            );
        }
        compared += 1;
    }
    assert_eq!(compared, cases.len());
    let _ = std::fs::remove_dir_all(&d);
}

/// 3) IR/MIR 确定性：同一输入多次发射逐字节相同（可复现构建第一基线）。
#[test]
fn ir_and_mir_emission_is_deterministic() {
    let d = workdir("determinism");
    let src = d.join("sample.man");
    std::fs::write(
        &src,
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct P {\n    x: i64,\n    y: i64,\n}\nfn add(a: i64, b: i64) i64 {\n    return a + b\n}\nfn main() i64 {\n    let mut s = 0i64\n    for i in 0i64..10i64 {\n        s = add(s, i)\n    }\n    let p = P(3i64, 4i64)\n    return s + p.x * p.y\n}\n",
    )
    .expect("写确定性样例");

    let emit = |args: &[&str]| -> Vec<u8> {
        let out = Command::new(lanc())
            .args(args)
            .arg(&src)
            .output()
            .expect("跑 lanc 发射");
        assert!(
            out.status.success(),
            "lanc {args:?} 失败：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.stdout
    };

    for opt in ["-O0", "-O2"] {
        let a = emit(&[opt, "--emit-ir"]);
        let b = emit(&[opt, "--emit-ir"]);
        assert!(
            a.len() > 200,
            "{opt} --emit-ir 输出异常短：{} 字节",
            a.len()
        );
        assert_eq!(a, b, "{opt} --emit-ir 两次输出不一致（不可复现）");
    }
    let m1 = emit(&["--emit-mir"]);
    let m2 = emit(&["--emit-mir"]);
    assert!(m1.len() > 100, "--emit-mir 输出异常短：{} 字节", m1.len());
    assert_eq!(m1, m2, "--emit-mir 两次输出不一致（不可复现）");
    let _ = std::fs::remove_dir_all(&d);
}

/// 4) 多目标 smoke：7 个 target 在 `-O0/-O2` 都能出 IR（含 target triple），且可复现。
#[test]
fn cross_target_ir_smoke_across_optimization_levels() {
    let d = workdir("targets");
    let src = d.join("cross.man");
    std::fs::write(
        &src,
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn add(a: i64, b: i64) i64 {\n    return a + b\n}\nfn main() i64 {\n    let mut s = 0i64\n    for i in 0i64..10i64 {\n        s = add(s, i)\n    }\n    return s\n}\n",
    )
    .expect("写多目标样例");
    let targets = [
        "aarch64-unknown-none",
        "riscv64-unknown-none-elf",
        "riscv32-unknown-elf",
        "thumbv8m.main-none-eabi",
        "wasm32-unknown-unknown",
        "x86_64-unknown-uefi",
        "i386-unknown-none",
    ];
    let mut checked = 0usize;
    for triple in targets {
        let mut first_o2: Option<Vec<u8>> = None;
        for opt in ["-O0", "-O2"] {
            let out = Command::new(lanc())
                .args([opt, "--target", triple, "--emit-ir"])
                .arg(&src)
                .output()
                .expect("跑 lanc --target --emit-ir");
            assert!(
                out.status.success(),
                "{triple} {opt} 出 IR 失败：{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let ir = String::from_utf8_lossy(&out.stdout);
            assert!(
                ir.contains("target triple") && ir.len() > 100,
                "{triple} {opt} IR 缺 target triple/内容异常短"
            );
            if opt == "-O2" {
                first_o2 = Some(out.stdout.clone());
            }
            checked += 1;
        }
        // 同一 target 再发一次 -O2，必须逐字节一致。
        let out = Command::new(lanc())
            .args(["-O2", "--target", triple, "--emit-ir"])
            .arg(&src)
            .output()
            .expect("跑 lanc --target --emit-ir（复现）");
        assert!(out.status.success(), "{triple} 复现运行失败");
        assert_eq!(
            first_o2.as_deref(),
            Some(out.stdout.as_slice()),
            "{triple} -O2 IR 两次输出不一致"
        );
    }
    assert_eq!(checked, targets.len() * 2);
    let _ = std::fs::remove_dir_all(&d);
}
