//! GAP-25（第 163 轮）：**错编译/安全回归探针集（第一批）**。
//!
//! 每个历史 P0 都固化成探针：**IR 标记契约 + 运行值**，并在多个优化级（`-O0`/`-O2`，部分含
//! `-O3`/`-Os`）都断言——错编译最容易"只在某个 O 级/某条路径"出现。
//!
//! 覆盖：
//! - P0-13 浮点取负 → `fneg`（不能是 `sub double 0`）；
//! - P0-19 浮点→整数 → `fptosi` + 范围/符号检查（`@l.panic` + `switch`）；
//! - P0-23 有符号减法溢出 → `sub` + `ssub.with.overflow` + panic（不能漏检；B3-R18 起改 LLVM 溢出位，旧位技巧 `icmp slt` 不再生成）；
//! - P0-26 乘法溢出 → `llvm.smul.with.overflow` + panic（所有 O 级）；
//! - P0-11 `&&`/`||` 短路 → 右侧副作用不得求值（运行级计数）；
//! - P0-14/161 数组越界检查在地点/操作数路径（`return a[i]` / `a[i] = v` / `g(a[i])`）→ `icmp`+panic；
//! - 第 163 轮 bool 变量插值 → 编译并运行（回归 `i8` vs `i1`，运行级）；
//! - 溢出/减法值探针 → 运行值正确（`5-6 == -1`、`6-5 == 1`、`7*6 == 42`）。
//!
//! 运行级程序用 `extern "C" fn exit` 作为 panic 出口：若探针回归，子进程以 9 退出而不是
//! 卡在 `panic_handler { loop {} }`（测试不会挂死）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-miscompile-probes-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

/// 取出 `@l.<name>(` 所在函数的 IR 文本（从 `define ` 到配对的 `\n}`）。
fn fn_block<'a>(ir: &'a str, name: &str) -> &'a str {
    let needle = format!("@l.{name}(");
    let hit = ir
        .find(&needle)
        .unwrap_or_else(|| panic!("IR 里没有函数 `{name}`：\n{ir}"));
    let start = ir[..hit].rfind("define ").unwrap_or(hit);
    let rest = &ir[start..];
    let end = rest.find("\n}").map(|i| i + 2).unwrap_or(rest.len());
    &rest[..end]
}

fn emit_ir(src: &std::path::Path, opt: &str) -> String {
    let out = Command::new(lanc())
        .args([opt, "--emit-ir"])
        .arg(src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "{opt} --emit-ir 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn run_exit(src: &std::path::Path, opt: &str) -> Option<i32> {
    let out = Command::new(lanc())
        .args([opt, "--run"])
        .arg(src)
        .output()
        .expect("跑 lanc --run");
    assert!(
        out.stderr.is_empty(),
        "{opt} --run 有 stderr：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.status.code()
}

/// P0-13 / P0-19：浮点取负用 `fneg`；浮点→整数用 `fptosi` 且先做范围/符号检查。
#[test]
fn float_neg_and_cast_emit_safe_ir() {
    let src = source(
        "probe_float.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn neg(x: f64) f64 {\n    return -x\n}\nfn cast(x: f64) i64 {\n    return x as i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    for opt in ["-O0", "-O2", "-O3", "-Os"] {
        let ir = emit_ir(&src, opt);
        let neg = fn_block(&ir, "neg");
        assert!(
            neg.contains("fneg double"),
            "{opt} P0-13：取负应是 fneg：\n{neg}"
        );
        assert!(
            !neg.contains("sub double 0"),
            "{opt} P0-13：不能退回 `sub double 0`：\n{neg}"
        );
        let cast = fn_block(&ir, "cast");
        assert!(
            cast.contains("fptosi double"),
            "{opt} P0-19：应发 fptosi：\n{cast}"
        );
        assert!(
            cast.contains("l.panic") && cast.contains("switch"),
            "{opt} P0-19：NaN/越界/符号检查不能丢（要有 panic+switch）：\n{cast}"
        );
    }
}

/// P0-23 / P0-26：减/乘溢出检查在 `-O0/-O2/-O3/-Os` 都不能被优化掉。
/// B3-R18（GAP-25 P0）起 `-` 与 `*` 同走 LLVM `*.with.overflow` 溢出位（旧位技巧 `icmp slt` 不再生成）——
/// 断言改为 `ssub.with.overflow` + panic + switch；乘法仍 `smul.with.overflow`。值探针（5-6=-1 等）不变。
#[test]
fn integer_overflow_probes_keep_checks_at_all_optimization_levels() {
    let src = source(
        "probe_overflow.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn sub(a: i64, b: i64) i64 {\n    return a - b\n}\nfn mul(a: i64, b: i64) i64 {\n    return a * b\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    for opt in ["-O0", "-O2", "-O3", "-Os"] {
        let ir = emit_ir(&src, opt);
        let sub = fn_block(&ir, "sub");
        assert!(
            sub.contains("sub i64"),
            "{opt} P0-23：应有 sub i64：\n{sub}"
        );
        assert!(
            sub.contains("ssub.with.overflow") && sub.contains("l.panic") && sub.contains("switch"),
            "{opt} P0-23：减法溢出检查不能丢（ssub.with.overflow + panic + switch）：\n{sub}"
        );
        let mul = fn_block(&ir, "mul");
        assert!(
            mul.contains("smul.with.overflow") && mul.contains("l.panic") && mul.contains("switch"),
            "{opt} P0-26：乘法溢出检查不能丢（smul.with.overflow + panic + switch）：\n{mul}"
        );
    }
    // 值探针：`5-6 = -1` 不能误 panic（P0-23 曾在 -O0 误 panic）；`6-5=1`、`7*6=42`。
    let val = source(
        "probe_overflow_value.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let a = 5i64\n    let b = 6i64\n    if a - b != -1i64 {\n        return 1i64\n    }\n    let c = 6i64\n    let d = 5i64\n    if c - d != 1i64 {\n        return 2i64\n    }\n    let p = 7i64\n    let q = 6i64\n    if p * q != 42i64 {\n        return 3i64\n    }\n    return 0i64\n}\n",
    );
    for opt in ["-O0", "-O2"] {
        assert_eq!(
            run_exit(&val, opt),
            Some(0),
            "{opt} 溢出值探针失败：5-6/6-5/7*6 结果不对或误 panic"
        );
    }
}

/// P0-11：`false && f()` 与 `true || f()` 不得求值右侧；`true && f()`、`false || f()` 要调用。
/// 运行级：右侧副作用计数必须正好 2。
#[test]
fn short_circuit_probes_do_not_evaluate_rhs() {
    let src = source(
        "probe_short_circuit.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nstatic mut HITS: u64 = 0\n#[unsafe(reason = \"probe short-circuit\")]\nfn bump() bool {\n    unsafe {\n        *HITS = *HITS + 1u64\n    }\n    return true\n}\n#[unsafe(reason = \"probe short-circuit\")]\nfn main() i64 {\n    let _a = false && bump()\n    let _b = true || bump()\n    let _c = true && bump()\n    let _d = false || bump()\n    unsafe {\n        if *HITS == 2u64 {\n            return 0i64\n        }\n    }\n    return 1i64\n}\n",
    );
    for opt in ["-O0", "-O2"] {
        assert_eq!(
            run_exit(&src, opt),
            Some(0),
            "{opt} 短路探针失败：`false && bump()` / `true || bump()` 求值了右侧（HITS != 2）"
        );
    }
}

/// P0-14 / 第 161 轮：数组越界检查在地点/操作数路径（`return a[i]`、`a[i] = v`、`g(a[i])`）
/// 都必须存在；不能只在 `let v = a[i]` 的表达式路径有。
#[test]
fn array_bounds_place_paths_keep_checks() {
    let src = source(
        "probe_bounds.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn take(x: i64) i64 {\n    return x\n}\nfn get(a: [i64; 4], i: usize) i64 {\n    return a[i]\n}\nfn call(a: [i64; 4], i: usize) i64 {\n    return take(a[i])\n}\nfn set(i: usize) i64 {\n    let mut a = [0i64, 0i64, 0i64, 0i64]\n    a[i] = 7i64\n    return a[0]\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    for opt in ["-O0", "-O2"] {
        let ir = emit_ir(&src, opt);
        for name in ["get", "call", "set"] {
            let b = fn_block(&ir, name);
            assert!(
                b.contains("icmp") && b.contains("l.panic") && b.contains("switch"),
                "{opt} {name}：数组下标越界检查缺失（icmp+panic+switch）：\n{b}"
            );
        }
    }
}

/// 第 163 轮 P0：bool 变量插值（i8 → i1）必须能编译并输出 true/false。
#[test]
fn bool_variable_interpolation_probe() {
    let src = source(
        "probe_bool_fmt.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let t = 1i64 < 2i64\n    let f = 2i64 < 1i64\n    print(\"@{t} @{f} \")\n    let _s = format(\"@{t}/@{f}\")\n    return 0i64\n}\n",
    );
    for opt in ["-O0", "-O2"] {
        let out = Command::new(lanc())
            .args([opt, "--run"])
            .arg(&src)
            .output()
            .expect("跑 lanc --run");
        assert!(
            out.status.success(),
            "{opt} bool 变量插值失败：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim(),
            "true false",
            "{opt} bool 变量插值输出不对"
        );
    }
}

fn check_src(src: &std::path::Path) -> (bool, String) {
    let out = Command::new(lanc())
        .arg("--check")
        .arg(src)
        .output()
        .expect("跑 lanc --check");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// P0-20：`as` 白名单——struct/enum/array 等聚合不能 `as` 成整数；
/// 合法整数宽度转换仍必须通过。
#[test]
fn as_cast_whitelist_probe_rejects_aggregate_cast() {
    let bad = source(
        "probe_cast.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct P {\n    x: i64,\n}\nfn f(p: P) i64 {\n    return p as i64\n}\n",
    );
    let (ok, err) = check_src(&bad);
    assert!(!ok, "struct as i64 必须被拒（P0-20）");
    assert!(err.contains("E-CAST-INVALID"), "诊断码不对：{err}");
    let good = source(
        "probe_cast_ok.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let x: i64 = 5i64\n    let y: i32 = x as i32\n    return y as i64\n}\n",
    );
    let (ok, err) = check_src(&good);
    assert!(ok, "合法整数 as 应通过：{err}");
}

/// P0-21：`Cap` 不能复制（`let` 会复制它）；`&Cap` 借用仍允许。
#[test]
fn cap_copy_probe_rejects_copy_and_allows_borrow() {
    let bad = source(
        "probe_cap_copy.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(c: Cap<u8>) {\n    let b = c\n    let _ = b\n}\n",
    );
    let (ok, err) = check_src(&bad);
    assert!(!ok, "Cap 复制必须被拒（P0-21）");
    assert!(err.contains("E-CAP-COPY"), "诊断码不对：{err}");
    let good = source(
        "probe_cap_borrow.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(c: &Cap<u8>) {\n    let b = c\n    let _ = b\n}\n",
    );
    let (ok, err) = check_src(&good);
    assert!(ok, "`&Cap` 借用应通过：{err}");
}

/// GAP-25 失败最小化归档：`crates/lanc/tests/regressions/` 下的最小复现必须一直保持已修状态。
///
/// 归档覆盖运行级（`-O0`/`-O2` 退出码或 stdout）与拒绝级（`--check` 诊断码）两类；
/// 完整的 IR 级契约仍在上面各探针里。归档文件由本测试常驻执行，缺文件即失败。
#[test]
fn minimized_regression_archive_stays_fixed() {
    #[derive(Clone, Copy)]
    enum ArchiveKind {
        CheckDiag(&'static str),
        RunExit(i32),
        RunStdout(&'static str),
    }

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("regressions");
    let cases: [(&str, &str, ArchiveKind); 10] = [
        (
            "p0_23_sub_overflow",
            "p0_23_sub_overflow.man",
            ArchiveKind::RunExit(0),
        ),
        (
            "p0_26_overflow_traps",
            "p0_26_overflow_traps.man",
            ArchiveKind::RunExit(9),
        ),
        (
            "p0_11_short_circuit",
            "p0_11_short_circuit.man",
            ArchiveKind::RunExit(0),
        ),
        (
            "p0_14_array_bounds_place",
            "p0_14_array_bounds_place.man",
            ArchiveKind::RunExit(9),
        ),
        (
            "p0_20_struct_as_i64",
            "p0_20_struct_as_i64.man",
            ArchiveKind::CheckDiag("E-CAST-INVALID"),
        ),
        (
            "p0_21_cap_copy",
            "p0_21_cap_copy.man",
            ArchiveKind::CheckDiag("E-CAP-COPY"),
        ),
        (
            "p0_163_method_args",
            "p0_163_method_args.man",
            ArchiveKind::RunExit(0),
        ),
        (
            "p0_163_bool_interpolation",
            "p0_163_bool_interpolation.man",
            ArchiveKind::RunStdout("true false"),
        ),
        (
            "p0_164_float_width_cast",
            "p0_164_float_width_cast.man",
            ArchiveKind::RunExit(0),
        ),
        (
            "p0_164_duplicate_struct_field",
            "p0_164_duplicate_struct_field.man",
            ArchiveKind::CheckDiag("E-RESOLVE-DUPLICATE"),
        ),
    ];

    let mut checked = 0usize;
    for (name, file, kind) in cases {
        let path = root.join(file);
        assert!(
            path.is_file(),
            "归档文件缺失：{}（{}）",
            path.display(),
            name
        );
        match kind {
            ArchiveKind::CheckDiag(code) => {
                let (ok, err) = check_src(&path);
                assert!(!ok, "{name} 必须被拒（归档期望 {code}）");
                assert!(
                    err.contains(code),
                    "{name} 诊断码不对；期望 {code}，实际：{err}"
                );
            }
            ArchiveKind::RunExit(want) => {
                for opt in ["-O0", "-O2"] {
                    assert_eq!(
                        run_exit(&path, opt),
                        Some(want),
                        "{name} {opt} 退出码不对（归档期望 {want}）"
                    );
                }
            }
            ArchiveKind::RunStdout(want) => {
                for opt in ["-O0", "-O2"] {
                    let out = Command::new(lanc())
                        .args([opt, "--run"])
                        .arg(&path)
                        .output()
                        .expect("跑 lanc --run");
                    assert!(
                        out.status.success(),
                        "{name} {opt} 运行失败：{}",
                        String::from_utf8_lossy(&out.stderr)
                    );
                    assert_eq!(
                        String::from_utf8_lossy(&out.stdout).trim(),
                        want,
                        "{name} {opt} stdout 不对"
                    );
                }
            }
        }
        checked += 1;
    }
    println!("CONFORMANCE_INVENTORY regression_cases={checked}");
}

// ---------------------------------------------------------------- B10-R5（GAP-25/GL-11j 错编译检测体系化）：B10 修复形状的多 O 级运行探针
/// B10-R5（P45/B10 第五轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化**；非 FP-only）：
/// 把 B10-R1–R4 的**允许形状**固化成运行探针，在 `-O0/-O2/-O3/-Os` 全部断言运行值一致：
/// - A40 分支各一次（R41）与提前返回守卫：`if c { r = f() } else { r = f() }` → 5；`if c { return f() } return f()` → 5；
/// - A47 只读内层闭包两次（R42）：`f=|| sa.w.inner.r.a; g=|| f()+f(); g()` → 10；
/// - A16/D10 隐式重借用（R43）：`let g: &mut Pair = sa.w.r; g.a = 7; g.a` → 7；
/// - A13 捕获后共享读（R44）：`f=|| sa.w.inner.r.a; t=sa.w.inner.r.a; f()+t` → 10。
///
/// 目的：B10 修复不仅“检查放行”，还须**不引入错编译**（各 O 级运行值一致；如某级错编译则 panic/exit 不符）。
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn b10_closure_reborrow_probes_across_opt_levels() {
    let fixture = "struct P180 {\n    a: i64,\n    b: i64\n}\nstruct Wn180 {\n    r: &mut P180,\n    s: &mut P180\n}\nstruct W2180 {\n    inner: Wn180,\n    r: &mut P180,\n    s: &mut P180\n}\nstruct SA180 {\n    arr: [W2180; 2],\n    w: W2180\n}\nfn take_w2180(x: W2180) i64 {\n    return x.inner.r.a\n}\n";
    let mk = |body: &str| {
        format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{fixture}fn main() i64 {{\n    let mut p1: P180 = P180(1i64, 2i64)\n    let mut q1: P180 = P180(3i64, 4i64)\n    let mut p2: P180 = P180(5i64, 6i64)\n    let mut q2: P180 = P180(7i64, 8i64)\n    let mut p3: P180 = P180(11i64, 12i64)\n    let mut q3: P180 = P180(13i64, 14i64)\n    let mut p4: P180 = P180(15i64, 16i64)\n    let mut q4: P180 = P180(17i64, 18i64)\n    let mut p5: P180 = P180(5i64, 22i64)\n    let mut q5: P180 = P180(23i64, 24i64)\n    let mut p6: P180 = P180(6i64, 26i64)\n    let mut q6: P180 = P180(27i64, 28i64)\n    let mut sa: SA180 = SA180([W2180(Wn180(&mut p1, &mut q1), &mut p2, &mut q2), W2180(Wn180(&mut p3, &mut q3), &mut p4, &mut q4)], W2180(Wn180(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    let cases = [
        (
            "b10_probe_a40_branch",
            mk("    let c: bool = true\n    let f = || -> i64 { return take_w2180(sa.w) }\n    let mut r: i64 = 0\n    if c { r = f() } else { r = f() }\n    return r\n"),
            5,
        ),
        (
            "b10_probe_a40_early_return",
            mk("    let c: bool = true\n    let f = || -> i64 { return take_w2180(sa.w) }\n    if c { return f() }\n    return f()\n"),
            5,
        ),
        (
            "b10_probe_a47_readonly_inner",
            mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let g = || -> i64 { let a: i64 = f()\n        let b: i64 = f()\n        return a + b }\n    return g()\n"),
            10,
        ),
        (
            "b10_probe_a16_implicit_reborrow",
            mk("    let g: &mut P180 = sa.w.r\n    g.a = 7i64\n    return g.a\n"),
            7,
        ),
        (
            "b10_probe_a13_shared_read",
            mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f()\n    return z + t\n"),
            10,
        ),
    ];
    let n_cases = cases.len();
    for (name, src, want) in cases {
        let path = source(&format!("{name}.man"), &src);
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(want),
                "{name} {opt}：B10 允许形状的运行值应恒为 {want}（错编译检测）"
            );
        }
    }
    println!("B10_OPT_PROBES cases={n_cases} opt_levels=4");
}

// ---------------------------------------------------------------- B10-R7（GAP-25/GL-11j 错编译检测体系化·批 2）：B9 闭包允许形状 + B10-R6 字段析构 多 O 级运行探针
/// B10-R7（P47/B10 第七轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 2）**；core-first）：
/// 把 B9 FN-2 修复后的**允许形状**与 B10-R6 字段析构固化成运行探针，在 `-O0/-O2/-O3/-Os` 断言运行值一致：
/// - P1 闭包别名链一次（R37/R39）：`f=|| take_w2(sa.w); g=f; g()` → 5；
/// - P2 分支别名各一次（R41）：`if c { let g=f; r=g() } else { r=f() }` → 5；
/// - P3 只读闭包别名两次（R39/R42）：`f=|| sa.w.inner.r.a; g=f; g()+g()` → 42；
/// - P4 `drop(p.s)` 字段析构（B10-R6）：`drop(p.s); p.k` → 1；
/// - P5 嵌套字段析构：`drop(o.p.s); string_len(o.z)` → 2；
/// - P6 条件字段析构：`if c { drop(p.s) }; p.k` → 7。
///
/// 目的：B9 闭包消费/别名修复与 B10-R6 字段析构不仅“编译放行”，还须**不引入错编译/重复析构/错值**（各 O 级一致）。
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn b9_b10_closure_drop_probes_across_opt_levels() {
    let fixture = "struct P181 {\n    a: i64,\n    b: i64,\n    s: String,\n    k: i64\n}\nstruct O181 {\n    p: P181,\n    z: String\n}\nstruct Wn181 {\n    r: &mut P181,\n    s: &mut P181\n}\nstruct W2181 {\n    inner: Wn181,\n    r: &mut P181,\n    s: &mut P181\n}\nstruct SA181 {\n    arr: [W2181; 2],\n    w: W2181\n}\nfn take_w2181(x: W2181) i64 {\n    return x.inner.r.a\n}\n";
    let mk = |body: &str| {
        format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{fixture}fn main() i64 {{\n    let mut p1: P181 = P181(1i64, 2i64, string_from(\"ab\"), 0i64)\n    let mut q1: P181 = P181(3i64, 4i64, string_from(\"ab\"), 0i64)\n    let mut p2: P181 = P181(5i64, 6i64, string_from(\"ab\"), 0i64)\n    let mut q2: P181 = P181(7i64, 8i64, string_from(\"ab\"), 0i64)\n    let mut p3: P181 = P181(11i64, 12i64, string_from(\"ab\"), 0i64)\n    let mut q3: P181 = P181(13i64, 14i64, string_from(\"ab\"), 0i64)\n    let mut p4: P181 = P181(15i64, 16i64, string_from(\"ab\"), 0i64)\n    let mut q4: P181 = P181(17i64, 18i64, string_from(\"ab\"), 0i64)\n    let mut p5: P181 = P181(21i64, 22i64, string_from(\"ab\"), 0i64)\n    let mut q5: P181 = P181(23i64, 24i64, string_from(\"ab\"), 0i64)\n    let mut p6: P181 = P181(25i64, 26i64, string_from(\"ab\"), 0i64)\n    let mut q6: P181 = P181(27i64, 28i64, string_from(\"ab\"), 0i64)\n    let mut sa: SA181 = SA181([W2181(Wn181(&mut p1, &mut q1), &mut p2, &mut q2), W2181(Wn181(&mut p3, &mut q3), &mut p4, &mut q4)], W2181(Wn181(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    let fixture_min = "struct P181 {\n    a: i64,\n    b: i64,\n    s: String,\n    k: i64\n}\nstruct O181 {\n    p: P181,\n    z: String\n}\n";
    let mk_min = |body: &str| {
        format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{fixture_min}fn main() i64 {{\n{body}}}\n")
    };
    let cases = [
        (
            "b10r7_chain2_once",
            mk("    let f = || -> i64 { return take_w2181(sa.w) }\n    let g = f\n    let z: i64 = g()\n    return z\n"),
            21,
        ),
        (
            "b10r7_branch_alias",
            mk("    let c: bool = true\n    let f = || -> i64 { return take_w2181(sa.w) }\n    let mut r: i64 = 0\n    if c { let g = f\n        r = g() } else { r = f() }\n    return r\n"),
            21,
        ),
        (
            "b10r7_readonly_alias",
            mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let g = f\n    let z: i64 = g() + g()\n    return z\n"),
            42,
        ),
        (
            "b10r7_drop_field",
            mk_min("    let p: P181 = P181(1i64, 2i64, string_from(\"ab\"), 1i64)\n    drop(p.s)\n    return p.k\n"),
            1,
        ),
        (
            "b10r7_drop_field_nested",
            mk_min("    let o: O181 = O181(P181(1i64, 2i64, string_from(\"ab\"), 1i64), string_from(\"cd\"))\n    drop(o.p.s)\n    let n: usize = string_len(o.z)\n    return n as i64\n"),
            2,
        ),
        (
            "b10r7_drop_field_cond",
            mk_min("    let c: bool = true\n    let p: P181 = P181(1i64, 2i64, string_from(\"ab\"), 7i64)\n    if c { drop(p.s) }\n    return p.k\n"),
            7,
        ),
    ];
    let n_cases = cases.len();
    for (name, src, want) in cases {
        let path = source(&format!("{name}.man"), &src);
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(want),
                "{name} {opt}：B9/B10 允许形状的运行值应恒为 {want}（错编译检测）"
            );
        }
    }
    println!("B9_B10_OPT_PROBES cases={n_cases} opt_levels=4");
}

// ---------------------------------------------------------------- B10-R16（GAP-25/GL-11j 错编译检测体系化·批 3）：B10-R8–R15 允许形状 多 O 级运行探针
/// B10-R16（P56/B10 第十六轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 3）**；core-first）：
/// 把 B10-R8–R15 的**允许形状**固化成运行探针，在 `-O0/-O2/-O3/-Os` 断言运行值一致：
/// - a17_read：`f=|| rd_sa(&sa)` + 外部读 `sa.arr[0].inner.r.a` → 21+1=22（R51）；
/// - a17e_read_w：外部读 `sa.w.inner.r.a` → 21+21=42（R51）；
/// - a14_nested_write：嵌套只读 `f=||{let g=|| sa.arr[0].inner.r.a; g()+1}` + 读 `sa.w` → 2+21=23（R48）；
/// - r2_nested_fmut：嵌套 FnMut 写 `sa.arr[0]` + 移 `sa.w` → 9+21=30（R48/R51）；
/// - a15_twice：FnMut 写 env 两次递增 → 2+3=5（R49）；
/// - a18b_after：只读闭包后写根 `p5.a` → 21+9=30（R52）；
/// - c1_nested_indirect：嵌套间接 `rd_sa(&sa)` + 外部读 → 22（R55）；
/// - b7_vec_extend：`vec_extend(vv, &[i64;2])` → len 2（R50）。
///
/// 目的：B10 的 FP 收窄（R48–R55）不仅“编译放行”，还须**不引入错编译/错值**（各 O 级一致）。
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn b10_closure_probes_batch3_across_opt_levels() {
    let fixture = "struct P250 {\n    a: i64,\n    b: i64\n}\nstruct Wn250 {\n    r: &mut P250,\n    s: &mut P250\n}\nstruct W2250 {\n    inner: Wn250,\n    r: &mut P250,\n    s: &mut P250\n}\nstruct SA250 {\n    arr: [W2250; 2],\n    w: W2250\n}\nfn rd_sa(x: &SA250) i64 {\n    return x.w.inner.r.a\n}\n";
    let mk = |body: &str| {
        format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{fixture}fn main() i64 {{\n    let mut p1: P250 = P250(1i64, 2i64)\n    let mut q1: P250 = P250(3i64, 4i64)\n    let mut p2: P250 = P250(5i64, 6i64)\n    let mut q2: P250 = P250(7i64, 8i64)\n    let mut p3: P250 = P250(11i64, 12i64)\n    let mut q3: P250 = P250(13i64, 14i64)\n    let mut p4: P250 = P250(15i64, 16i64)\n    let mut q4: P250 = P250(17i64, 18i64)\n    let mut p5: P250 = P250(21i64, 22i64)\n    let mut q5: P250 = P250(23i64, 24i64)\n    let mut p6: P250 = P250(25i64, 26i64)\n    let mut q6: P250 = P250(27i64, 28i64)\n    let mut sa: SA250 = SA250([W2250(Wn250(&mut p1, &mut q1), &mut p2, &mut q2), W2250(Wn250(&mut p3, &mut q3), &mut p4, &mut q4)], W2250(Wn250(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    let cases = [
        (
            "b10r16_a17_read",
            mk("    let f = || -> i64 { return rd_sa(&sa) }\n    let t: i64 = sa.arr[0].inner.r.a\n    let z: i64 = f()\n    return z + t\n"),
            22,
        ),
        (
            "b10r16_a17e_read_w",
            mk("    let f = || -> i64 { return rd_sa(&sa) }\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f()\n    return z + t\n"),
            42,
        ),
        (
            "b10r16_a14_nested_write",
            mk("    let f = || -> i64 { let g = || -> i64 { return sa.arr[0].inner.r.a }\n        return g() + 1i64 }\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f()\n    return z + t\n"),
            23,
        ),
        (
            "b10r16_r2_nested_fmut",
            mk("    let mut f = || -> i64 { let mut g = || -> i64 { sa.arr[0].inner.r.a = 9i64\n            return sa.arr[0].inner.r.a }\n        return g() }\n    let w: W2250 = sa.w\n    let z: i64 = f()\n    return z + w.inner.r.a\n"),
            30,
        ),
        (
            "b10r16_a15_twice",
            mk("    let mut f = || -> i64 { sa.arr[0].inner.r.a = sa.arr[0].inner.r.a + 1i64\n        return sa.arr[0].inner.r.a }\n    let a: i64 = f()\n    let b: i64 = f()\n    return a + b\n"),
            5,
        ),
        (
            "b10r16_a18b_after",
            mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    p5.a = 9i64\n    return z + p5.a\n"),
            30,
        ),
        (
            "b10r16_c1_nested_indirect",
            mk("    let f = || -> i64 { let g = || -> i64 { return rd_sa(&sa) }\n        return g() + 1i64 }\n    let t: i64 = sa.arr[0].inner.r.a\n    let z: i64 = f()\n    return z + t\n"),
            23,
        ),
    ];
    let n_cases = cases.len();
    for (name, src, want) in cases {
        let path = source(&format!("{name}.man"), &src);
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(want),
                "{name} {opt}：B10 允许形状的运行值应恒为 {want}（错编译检测）"
            );
        }
    }
    // B7 `vec_extend(vv, &[i64;2])`（R50）：独立最小 fixture（免未使用 sa 告警）。
    let b7 = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let mut vv: Vec<i64> = vec_new()\n    let s: [i64; 2] = [1i64, 2i64]\n    vec_extend(vv, &s)\n    return vec_len(vv) as i64\n}\n";
    let path = source("b10r16_b7_vec_extend.man", b7);
    for opt in ["-O0", "-O2", "-O3", "-Os"] {
        assert_eq!(
            run_exit(&path, opt),
            Some(2),
            "b10r16_b7_vec_extend {opt} 应为 2"
        );
    }
    println!("B10_BATCH3_OPT_PROBES cases={n_cases} opt_levels=4 (+b7)");
}

// ---------------------------------------------------------------- B10-R17（GAP-25/GL-11j 错编译检测体系化·批 4）：drop/字段/混合路径/enum 允许形状 多 O 级运行探针
/// B10-R17（P57/B10 第十七轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 4；所有权/析构侧）**）：
/// 把 B10-R6（`drop` 自有字段）、B2-R4（混合路径 drop 标志）、R31（owned enum match 绑定）等**允许形状**固化运行探针，
/// 在 `-O0/-O2/-O3/-Os` 断言运行值一致（防「编译放行但析构/值错」）：
/// - drop_field：`P { s: String, a: i64 }; drop(p.s); return p.a` → 7（B10-R6）；
/// - drop_tuple：`(String, i64)`；`drop(t.0); return t.1` → 9（B10-R6）；
/// - drop_nested：`O { p: P, x: i64 }`；`drop(o.p.s); return o.x + o.p.a` → 12（B10-R6）；
/// - mixed_path：`let mut s: String; if c { s=aa; drop(s) } else { s=bbb };` f(true)+f(false)+3 → 3（B2-R4 混合路径/标志）；
/// - enum_match_move：`Msg::Text` match 绑定 move + `string_len` → 2（R31）；
/// - enum_num：`Msg::Num(5)` match → 5（R31）；
/// - string_len：`string_from("abcd")` → 4。
///
/// 目的：所有权/析构类**允许形状**在全部优化级不出现错值/错 drop（退出码归一）。
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn b10_ownership_probes_batch4_across_opt_levels() {
    let head = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nstruct P260 {\n    s: String,\n    a: i64\n}\nstruct O260 {\n    p: P260,\n    x: i64\n}\nenum Msg260 {\n    Text(String),\n    Num(i64)\n}\n\nfn f260(c: bool) i64 {\n    let mut s: String\n    if c {\n        s = string_from(\"aa\")\n        drop(s)\n    } else {\n        s = string_from(\"bbb\")\n    }\n    return 0i64\n}\n\n";
    let mk = |body: &str| format!("{head}fn main() i64 {{\n{body}\n}}\n");
    let cases = [
        (
            "b10r17_drop_field",
            mk("    let p: P260 = P260(string_from(\"ab\"), 7i64)\n    drop(p.s)\n    return p.a"),
            7,
        ),
        (
            "b10r17_drop_tuple",
            mk("    let t: (String, i64) = (string_from(\"ab\"), 9i64)\n    drop(t.0)\n    return t.1"),
            9,
        ),
        (
            "b10r17_drop_nested",
            mk("    let o: O260 = O260(P260(string_from(\"ab\"), 7i64), 5i64)\n    drop(o.p.s)\n    return o.x + o.p.a"),
            12,
        ),
        (
            "b10r17_mixed_path",
            mk("    return f260(true) + f260(false) + 3i64"),
            3,
        ),
        (
            "b10r17_enum_match_move",
            mk("    let m: Msg260 = Msg260::Text(string_from(\"hi\"))\n    let r: String = match m {\n        Msg260::Text(x) => x,\n        Msg260::Num(_) => string_from(\"z\")\n    }\n    return string_len(r) as i64"),
            2,
        ),
        (
            "b10r17_enum_num",
            mk("    let m: Msg260 = Msg260::Num(5i64)\n    let n: i64 = match m {\n        Msg260::Text(_) => 0i64,\n        Msg260::Num(k) => k\n    }\n    return n"),
            5,
        ),
        (
            "b10r17_string_len",
            mk("    let s: String = string_from(\"abcd\")\n    return string_len(s) as i64"),
            4,
        ),
    ];
    let n_cases = cases.len();
    for (name, src, want) in cases {
        let path = source(&format!("{name}.man"), &src);
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(want),
                "{name} {opt}：所有权/析构允许形状的运行值应恒为 {want}（错编译检测）"
            );
        }
    }
    println!("B10_BATCH4_OPT_PROBES cases={n_cases} opt_levels=4");
}

// ---------------------------------------------------------------- B10-R18（GAP-25/GL-11j 错编译检测体系化·批 5）：B10-R1–R4 早期 FP 修复允许形状 多 O 级运行探针
/// B10-R18（P58/B10 第十八轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 5）**）：
/// 把 B10-R1–R4（FnOnce 路径敏感消费 A40 族 / 只读嵌套闭包两次 A47 / `&mut` 字段隐式重借用 A16-D10 /
/// 捕获后共享读 A13）的**允许形状**固化运行探针，在 `-O0/-O2/-O3/-Os` 断言运行值一致：
/// - r1_branch_once：`f=||{let w: W2 = sa.w; w.inner.r.a}`；`if c { r=f() } else { r=f() }` → 21（B10-R1）；
/// - r2_inner_twice：`f=|| sa.w.inner.r.a; g=|| f()+f(); g()` → 42（B10-R2）；
/// - r2_nested_chain：`g=|| f(); h=|| g()+g(); h()` → 42（B10-R2）；
/// - r2_alias_twice：`let x=f; x()+x()` → 42（B10-R2）；
/// - r3_reborrow_field：`let g: &mut Pair = sa.w.r; g.a=7; g.a` → 7（B10-R3）；
/// - r3_reborrow_nested：`let g: &mut Pair = sa.w.inner.r; g.a=7; g.a + sa.w.inner.s.a` → 30（B10-R3）；
/// - r4_shared_read：`f=|| sa.w.inner.r.a; t=sa.w.inner.r.a; f()+t` → 42（B10-R4）；
/// - r4_sibling_read：`f=|| sa.w.inner.r.a; t=sa.w.inner.s.a; f()+t` → 44（B10-R4）。
///
/// 目的：早期 B10 FP 收窄（R1–R4）在全部优化级不引入错值/错移出（退出码归一）。
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn b10_early_closure_probes_batch5_across_opt_levels() {
    let head = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct Pair280 {\n    a: i64,\n    b: i64\n}\nstruct Wn280 {\n    r: &mut Pair280,\n    s: &mut Pair280\n}\nstruct W2280 {\n    inner: Wn280,\n    r: &mut Pair280,\n    s: &mut Pair280\n}\nstruct SA280 {\n    arr: [W2280; 2],\n    w: W2280\n}\nfn main() i64 {\n    let mut p1: Pair280 = Pair280(1i64, 2i64)\n    let mut q1: Pair280 = Pair280(3i64, 4i64)\n    let mut p2: Pair280 = Pair280(5i64, 6i64)\n    let mut q2: Pair280 = Pair280(7i64, 8i64)\n    let mut p3: Pair280 = Pair280(11i64, 12i64)\n    let mut q3: Pair280 = Pair280(13i64, 14i64)\n    let mut p4: Pair280 = Pair280(15i64, 16i64)\n    let mut q4: Pair280 = Pair280(17i64, 18i64)\n    let mut p5: Pair280 = Pair280(21i64, 22i64)\n    let mut q5: Pair280 = Pair280(23i64, 24i64)\n    let mut p6: Pair280 = Pair280(25i64, 26i64)\n    let mut q6: Pair280 = Pair280(27i64, 28i64)\n    let mut sa: SA280 = SA280([W2280(Wn280(&mut p1, &mut q1), &mut p2, &mut q2), W2280(Wn280(&mut p3, &mut q3), &mut p4, &mut q4)], W2280(Wn280(&mut p5, &mut q5), &mut p6, &mut q6))\n";
    let mk = |body: &str| format!("{head}{body}\n}}\n");
    let cases = [
        (
            "b10r18_r1_branch_once",
            mk("    let c: bool = true\n    let f = || -> i64 { let w: W2280 = sa.w\n        return w.inner.r.a }\n    let mut r: i64 = 0\n    if c { r = f() } else { r = f() }\n    return r"),
            21,
        ),
        (
            "b10r18_r2_inner_twice",
            mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let g = || -> i64 { let a: i64 = f()\n        let b: i64 = f()\n        return a + b }\n    return g()"),
            42,
        ),
        (
            "b10r18_r2_nested_chain",
            mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let g = || -> i64 { return f() }\n    let h = || -> i64 { return g() + g() }\n    return h()"),
            42,
        ),
        (
            "b10r18_r2_alias_twice",
            mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let x = f\n    return x() + x()"),
            42,
        ),
        (
            "b10r18_r3_reborrow_field",
            mk("    let g: &mut Pair280 = sa.w.r\n    g.a = 7i64\n    return g.a"),
            7,
        ),
        (
            "b10r18_r3_reborrow_nested",
            mk("    let g: &mut Pair280 = sa.w.inner.r\n    g.a = 7i64\n    return g.a + sa.w.inner.s.a"),
            30,
        ),
        (
            "b10r18_r4_shared_read",
            mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f()\n    return z + t"),
            42,
        ),
        (
            "b10r18_r4_sibling_read",
            mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let t: i64 = sa.w.inner.s.a\n    let z: i64 = f()\n    return z + t"),
            44,
        ),
    ];
    let n_cases = cases.len();
    for (name, src, want) in cases {
        let path = source(&format!("{name}.man"), &src);
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(want),
                "{name} {opt}：B10-R1–R4 允许形状的运行值应恒为 {want}（错编译检测）"
            );
        }
    }
    println!("B10_BATCH5_OPT_PROBES cases={n_cases} opt_levels=4");
}

// ---------------------------------------------------------------- B10-R19（GAP-25/GL-11j 错编译检测体系化·批 6）：B10-R6–R15 其余允许形状 多 O 级运行探针
/// B10-R19（P59/B10 第十九轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 6；补充覆盖）**）：
/// 把批 3–5 未覆盖的 B10 允许形状固化运行探针，在 `-O0/-O2/-O3/-Os` 断言运行值一致：
/// - r1_early_return：`f=||{let w: W2 = sa.w; w.inner.r.a}`；`if c { return f() } return f()` → 21（B10-R1 C2）；
/// - r1_both_return：helper `g7` 内 `if c { return f() } else { return f() }` → 21（B10-R1 C7）；
/// - r3_array_elem：`let g: &mut Pair = sa.arr[0].r; g.a=7; g.a` → 7（B10-R3 A6 数组元素隐式重借）；
/// - r2_chain_arr：`f=|| sa.arr[0].inner.r.a; g=|| f(); h=|| g()+g(); h()` → 2（B10-R2 A47 链 + 数组元素）；
/// - a15_fmut_env：`let mut f=||{sa.arr[0].inner.r.a=9; return sa.arr[0].inner.r.a}; f() + sa.arr[0].inner.r.a` → 18（B10-R9/A15）；
/// - a14_n1_move_w：只读嵌套 `g` + 移 `sa.w` + 读 `w.inner.r.a` → 2+21=23（B10-R8/A14 N1）；
/// - a18j：FnMut 写 `sa.w` 后调用后写根 `p5.a` → 9+7=16（B10-R12/A18j）；
/// - a18f：只读闭包调用后读根 `p5.a` → 21+21=42（B10-R12/A18f）。
///
/// 目的：B10 各轮 FP/FN-DIFF 收窄的允许形状在全部优化级不引入错值（退出码归一）。
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn b10_late_closure_probes_batch6_across_opt_levels() {
    let head = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct Pair290 {\n    a: i64,\n    b: i64\n}\nstruct Wn290 {\n    r: &mut Pair290,\n    s: &mut Pair290\n}\nstruct W2290 {\n    inner: Wn290,\n    r: &mut Pair290,\n    s: &mut Pair290\n}\nstruct SA290 {\n    arr: [W2290; 2],\n    w: W2290\n}\n";
    let pre = "    let mut p1: Pair290 = Pair290(1i64, 2i64)\n    let mut q1: Pair290 = Pair290(3i64, 4i64)\n    let mut p2: Pair290 = Pair290(5i64, 6i64)\n    let mut q2: Pair290 = Pair290(7i64, 8i64)\n    let mut p3: Pair290 = Pair290(11i64, 12i64)\n    let mut q3: Pair290 = Pair290(13i64, 14i64)\n    let mut p4: Pair290 = Pair290(15i64, 16i64)\n    let mut q4: Pair290 = Pair290(17i64, 18i64)\n    let mut p5: Pair290 = Pair290(21i64, 22i64)\n    let mut q5: Pair290 = Pair290(23i64, 24i64)\n    let mut p6: Pair290 = Pair290(25i64, 26i64)\n    let mut q6: Pair290 = Pair290(27i64, 28i64)\n    let mut sa: SA290 = SA290([W2290(Wn290(&mut p1, &mut q1), &mut p2, &mut q2), W2290(Wn290(&mut p3, &mut q3), &mut p4, &mut q4)], W2290(Wn290(&mut p5, &mut q5), &mut p6, &mut q6))\n";
    let mk = |body: &str| format!("{head}fn main() i64 {{\n{pre}{body}\n}}\n");
    let cases = [
        (
            "b10r19_r1_early_return",
            mk("    let c: bool = true\n    let f = || -> i64 { let w: W2290 = sa.w\n        return w.inner.r.a }\n    if c { return f() }\n    return f()"),
            21,
        ),
        (
            "b10r19_r1_both_return",
            format!("{head}fn g7(c: bool) i64 {{\n    let f = || -> i64 {{ return 21i64 }}\n    if c {{ return f() }} else {{ return f() }}\n    return 0i64\n}}\nfn main() i64 {{\n    return g7(true)\n}}\n"),
            21,
        ),
        (
            "b10r19_r3_array_elem",
            mk("    let g: &mut Pair290 = sa.arr[0].r\n    g.a = 7i64\n    return g.a"),
            7,
        ),
        (
            "b10r19_r2_chain_arr",
            mk("    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let g = || -> i64 { return f() }\n    let h = || -> i64 { return g() + g() }\n    return h()"),
            2,
        ),
        (
            "b10r19_a15_fmut_env",
            mk("    let mut f = || -> i64 { sa.arr[0].inner.r.a = 9i64\n        return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z + sa.arr[0].inner.r.a"),
            18,
        ),
        (
            "b10r19_a14_n1_move_w",
            mk("    let f = || -> i64 { let g = || -> i64 { return sa.arr[0].inner.r.a }\n        return g() + 1i64 }\n    let w: W2290 = sa.w\n    let z: i64 = f()\n    return z + w.inner.r.a"),
            23,
        ),
        (
            "b10r19_a18j",
            mk("    let mut f = || -> i64 { sa.w.inner.r.a = 9i64\n        return sa.w.inner.r.a }\n    let z: i64 = f()\n    p5.a = 7i64\n    return z + p5.a"),
            16,
        ),
        (
            "b10r19_a18f",
            mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    let t: i64 = p5.a\n    return z + t"),
            42,
        ),
    ];
    let n_cases = cases.len();
    for (name, src, want) in cases {
        let path = source(&format!("{name}.man"), &src);
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(want),
                "{name} {opt}：B10 允许形状的运行值应恒为 {want}（错编译检测）"
            );
        }
    }
    println!("B10_BATCH6_OPT_PROBES cases={n_cases} opt_levels=4");
}

// ---------------------------------------------------------------- B10-R21（GAP-25/GL-11j 错编译检测体系化·批 7）：B10 探针归档「拒绝侧」CLI 回归（exit 1 + E-BORROW-CONFLICT + --run 同样失败）
/// B10-R21（P60/B10 第二十一轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 7；拒绝侧/错误路径）**）：
/// 批 3–6 只覆盖「允许形状的运行值」；本轮直接以 **B10 探针归档**（`docs/l9.5/p36-rust-diff-probes/b10r*/`）为输入，
/// 验证**拒绝侧**在 CLI 层的诊断契约：`--check` 与 `--run` 均 exit 1、stderr 含 `error[E-BORROW-CONFLICT]`；
/// 同时抽查**允许侧**归档回归（`--check` exit 0），确保归档与当前编译器一致（防止探针/实现漂移）。
/// - 拒绝侧（27 例）：b10r14 A18d/A18h/A18g/A18i；b10r15 C2/C3/B1/B4；b10r12 A18a/A18c/A18e；
///   b10r11 A17b/A17c；b10r8 R1/Q1/Q2/Q3/R3；b10r9 A15_5；b10r1 C4/C5/C6/C8/C9/C10/C11/C12。
/// - 允许侧（12 例）：b10r11 A17a；b10r15 C1；b10r8 R2；b10r9 A15_1；b10r12 A18b；b10r3 A1；b10r4 K3；b10r1 C1；
///   **R62/B10-R22（A55 收窄）新增**：b10r9 A15_6/A15_7、b10r15 B2/B6（不相交访问 → 允；Rust 2021 不相交捕获）。
///
/// 目的：B10 修复的「拒」不仅库级 `check()` 断言，CLI 也给出稳定错误码/退出码；归档探针可复跑回归。
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn b10_probe_archive_reject_side_batch7() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let rejects: &[(&str, &str)] = &[
        ("b10r14/A18d_fmut_arr_write_p5.man", "A18d"),
        ("b10r14/A18h_fmut_w_then_write_p5.man", "A18h"),
        ("b10r14/A18g_fmut_arr_then_read_p5.man", "A18g"),
        ("b10r14/A18i_fmut_arr_write_p5_move_w.man", "A18i"),
        ("b10r15/C2_nested_indirect_write_outside.man", "C2"),
        ("b10r15/C3_nested_indirect_move_w.man", "C3"),
        ("b10r15/B1_fmut_arr_borrow_mut_p5.man", "B1"),
        ("b10r15/B4_fmut_arr_read_p5_while.man", "B4"),
        ("b10r12/A18a_readonly_write_p5_while.man", "A18a"),
        ("b10r12/A18c_readonly_write_captured_same.man", "A18c"),
        ("b10r12/A18e_write_p5_before_capture.man", "A18e"),
        ("b10r11/A17b_write_outside.man", "A17b"),
        ("b10r11/A17c_move_w_outside.man", "A17c"),
        ("b10r8/R1_nested_fmut_write_w_move_w.man", "R1"),
        ("b10r8/Q1_nested_write_same_path.man", "Q1"),
        ("b10r8/Q2_nested_move_captured_arr0r.man", "Q2"),
        ("b10r8/Q3_direct_capture_then_move_w.man", "Q3"),
        ("b10r8/R3_nested_fmut_write_arr_read_arr.man", "R3"),
        ("b10r9/A15_5_fmut_read_outside_while.man", "A15_5"),
        ("b10r1/C4_seq_reject.man", "C4"),
        ("b10r1/C5_join_use_reject.man", "C5"),
        ("b10r1/C6_branch_then_use_reject.man", "C6"),
        ("b10r1/C8_loop_use_reject.man", "C8"),
        ("b10r1/C9_alias_each_then_reject.man", "C9"),
        ("b10r1/C10_if_then_else_use_reject.man", "C10"),
        ("b10r1/C11_if_else_once_same_branch_twice_reject.man", "C11"),
        ("b10r1/C12_alias_each_twice_branch.man", "C12"),
        // R63/B10-R23：A55 拒绝侧（b10r22 归档）
        ("b10r22/A55d_fmut_arr_read_arr.man", "A55d"),
        ("b10r22/A55e_fmut_w_write_w.man", "A55e"),
        ("b10r15/B3_fmut_w_borrow_mut_p5.man", "B3"),
        ("b10r15/B5_fmut_w_write_p5_while.man", "B5"),
        // R64/B10-R24：A17 经 &mut 函数改捕获值边界（b10r16 归档 D1–D5）
        ("b10r16/D1_mutcall_write_p5_while.man", "D1"),
        ("b10r16/D2_mutcall_borrow_mut_p5.man", "D2"),
        ("b10r16/D3_mutcall_write_sa_w.man", "D3"),
        ("b10r16/D4_mutcall_read_p5_while.man", "D4"),
        ("b10r16/D5_mutcall_move_w.man", "D5"),
    ];
    for (rel, tag) in rejects {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for args in [vec!["--check"], vec!["--run"]] {
            let out = Command::new(lanc())
                .arg(args[0])
                .arg(&path)
                .output()
                .unwrap_or_else(|e| panic!("跑 lanc {} {}：{e}", args[0], tag));
            let err = String::from_utf8_lossy(&out.stderr);
            assert_eq!(
                out.status.code(),
                Some(1),
                "{tag} {} 应 exit 1：{err}",
                args[0]
            );
            assert!(
                err.contains("error[E-BORROW-CONFLICT]"),
                "{tag} {} stderr 应含 error[E-BORROW-CONFLICT]：{err}",
                args[0]
            );
        }
    }
    let allows: &[(&str, &str)] = &[
        ("b10r11/A17a_read_outside.man", "A17a"),
        ("b10r15/C1_nested_indirect_read_outside.man", "C1"),
        ("b10r8/R2_nested_fmut_write_arr_move_w.man", "R2"),
        ("b10r9/A15_1_fmut_arr_write.man", "A15_1"),
        ("b10r12/A18b_readonly_write_p5_after.man", "A18b"),
        ("b10r3/A1_move_field_w_r.man", "A1"),
        ("b10r4/K3_shared_read_captured.man", "K3"),
        ("b10r1/C1_if_else_each_once.man", "C1"),
        // R62/B10-R22（A55 收窄）：不相交访问由拒→允（Rust 2021 不相交捕获允）
        ("b10r9/A15_6_fmut_arr_write_move_w.man", "A15_6"),
        ("b10r9/A15_7_fmut_write_then_read_w.man", "A15_7"),
        ("b10r15/B2_fmut_arr_write_sa_w_field.man", "B2"),
        ("b10r15/B6_fmut_arr_move_sa_w_then_use.man", "B6"),
        // R63/B10-R23：A55 允许侧（b10r22 归档）
        ("b10r22/A55a_fmut_arr_move_w.man", "A55a"),
        ("b10r22/A55b_fmut_arr_read_w.man", "A55b"),
        ("b10r22/A55c_fmut_w_read_arr.man", "A55c"),
    ];
    for (rel, tag) in allows {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(0),
            "允许侧 {tag} --check 应 exit 0：{err}"
        );
    }
    println!(
        "B10_BATCH7_ARCHIVE rejects={} allows={}",
        rejects.len(),
        allows.len()
    );
}

// ---------------------------------------------------------------- B10-R23（GAP-25/GL-11j 错编译检测体系化·批 8）：A55 允许形状归档 多 O 级运行值 + batch7 归档拒绝侧增补
/// B10-R23（P63/B10 第二十三轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 8；A55 运行值）**）：
/// 以 B10-R22 归档（`b10r22/`）与同族归档（`b10r9/A15_6..`、`b10r15/B2/B6`）为输入，在 `-O0/-O2/-O3/-Os`
/// 断言 A55 收窄后的**允许形状运行值**（stderr 空）：
/// - A55a 移出 `sa.w` → 30；A55b 读 `sa.w` → 30；A55c 写 `sa.w` 时读 `sa.arr` → 10（9+1，b10r22）；
/// - A15_6 移出不相交 `sa.w` → 30；A15_7 读不相交 `sa.w` → 30（b10r9）；
/// - B2 写不相交 `sa.w` → 16；B6 移 `sa.w` 后写 w → 16（b10r15）。
///
/// 同轮 `b10_probe_archive_reject_side_batch7` 增补：拒绝侧 +4（b10r22 A55d/A55e、b10r15 B3/B5）；
/// 允许侧 +3（b10r22 A55a/b/c）。
///
/// 目的：A55 的「拒→允」不仅有编译期/运行值单点证据，还在全部优化级一致（防错编译/错值）。
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn b10_a55_disjoint_probes_batch8_across_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b10r22/A55a_fmut_arr_move_w.man", 30),
        ("b10r22/A55b_fmut_arr_read_w.man", 30),
        ("b10r22/A55c_fmut_w_read_arr.man", 10),
        ("b10r9/A15_6_fmut_arr_write_move_w.man", 30),
        ("b10r9/A15_7_fmut_write_then_read_w.man", 30),
        ("b10r15/B2_fmut_arr_write_sa_w_field.man", 16),
        ("b10r15/B6_fmut_arr_move_sa_w_then_use.man", 16),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：A55 允许形状运行值应恒为 {want}（错编译检测）"
            );
        }
    }
    println!(
        "B10_BATCH8_A55_OPT_PROBES cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B10-R24（GAP-25/GL-11j 错编译检测体系化·批 9）：A17 经 &mut 函数改捕获值——unit 返回允许形状 2×4 O 级运行值；D1–D5 拒绝侧
/// B10-R24（P64/B10 第二十四轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 9；A17 &mut 调用允许形状）**）：
/// 以 b10r24 归档为输入：
/// - **允（Rust 允；unit 返回函数）**：`fn wr_sa(x: &mut SA) { x.w.inner.r.a = 9 }`；
///   `let mut f=||{wr_sa(&mut sa); 1}`；`f()` 后读 `sa.w.inner.r.a` → **10**；仅调用 → **1**（4 O 级、stderr 空）。
/// - **拒（Rust 拒；D1–D5，b10r16 归档）**：闭包存活期外部写 `p5.a`/借 `&mut p5`/写 `sa.w`/读 `p5.a`/移 `sa.w`
///   → `--check` exit 1 + `error[E-BORROW-CONFLICT]`（同时已加入 `b10_probe_archive_reject_side_batch7`）。
/// - **⚠ 同轮新发现（b10r24/A17mut_div_store_void；报 Lead 判；不写成安全）**：`fn wr_sa(..) ! { .. loop{} }`
///   的 never 返回调用出现在闭包体 → `--check` 允，但 `--run` clang 失败（`store void`；codegen bug；非静默错编译）。
///   该样本不入断言（避免把 bug 锁成期望）；记录于报告/matrix summary/P-316，报 Lead。
///
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn b10_a17mut_unit_probes_batch9_across_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let allows: &[(&str, i32)] = &[
        ("b10r24/A17mut_unit_read_after_call.man", 10),
        ("b10r24/A17mut_unit_call_only.man", 1),
    ];
    for (rel, want) in allows {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：A17 &mut 调用允许形状运行值应恒为 {want}（错编译检测）"
            );
        }
    }
    for i in 1..=5 {
        let rel = format!("D{i}_mutcall_");
        let dir = root.join("b10r16");
        let found = std::fs::read_dir(&dir)
            .expect("读 b10r16")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .find(|n| n.starts_with(&rel));
        let name = found.unwrap_or_else(|| panic!("缺少 D{i} 归档"));
        let path = dir.join(&name);
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "D{i} 应 exit 1：{err}");
        assert!(
            err.contains("error[E-BORROW-CONFLICT]"),
            "D{i} 应报 E-BORROW-CONFLICT：{err}"
        );
    }
    println!("B10_BATCH9_A17MUT_OPT_PROBES allows=2 opt_levels=4 rejects=5");
}

// ---------------------------------------------------------------- B10-R25（GAP-25/GL-11j P1 codegen 修复；Lead D382 / task-140）：闭包体 never 返回调用不再 `store void`
/// B10-R25（P65/B10 第二十五轮；**GAP-25/GL-11j P1 codegen 修复（Lead D382 判：非新 P0/IR；task-140）**）：
/// R24 新发现：闭包体内调用 `!` 返回函数（`fn wr_sa(..) ! { ..; loop{} }`；`let mut f=||{wr_sa(&mut sa); 1}`）→
/// `--check` 允，但 codegen 把 never 调用结果按普通值 `store void` → clang 报 `void type only allowed for function
/// results`、产物构建失败。R25：`l-codegen-llvm/src/emit.rs` 的 Assign 无值跳过条件由 `TyData::Unit` 扩为
/// `TyData::Unit | TyData::Never`（`llvm_ty(Never)="void"`，Never 与 Unit 同样只发 rvalue、不 store）。
/// 断言（**不运行**：probe 的 `wr_sa` 是不返回函数，运行会 hang）：归档 `b10r24/A17mut_div_store_void.man`
/// 在 `-O0/-O2/-O3/-Os` 下 `--emit-ir` 成功、IR **不含 `store void`**、含 `unreachable`（noreturn 调用后）；
/// 并对照普通 `!` 函数非闭包调用仍正常。不写成“已验证/通用安全”；待 verify。
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn b10_r25_never_call_in_closure_compiles() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let path = root.join("b10r24/A17mut_div_store_void.man");
    assert!(path.is_file(), "归档探针缺失：{}", path.display());
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&path)
        .output()
        .expect("跑 lanc --check");
    assert_eq!(
        out.status.code(),
        Some(0),
        "--check 应允：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    for opt in ["-O0", "-O2", "-O3", "-Os"] {
        let out = Command::new(lanc())
            .args([opt, "--emit-ir"])
            .arg(&path)
            .output()
            .expect("跑 lanc --emit-ir");
        assert!(
            out.status.success(),
            "{opt} --emit-ir 应成功（R25 修复前 clang 失败）：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let ir = String::from_utf8_lossy(&out.stdout);
        assert!(
            !ir.contains("store void"),
            "{opt}：IR 不应出现 `store void`（Never 赋值不 store）"
        );
        assert!(
            ir.contains("unreachable"),
            "{opt}：noreturn 调用后应有 unreachable"
        );
    }
}

// ---------------------------------------------------------------- B10-R26（GAP-25/GL-11j 错编译检测体系化·批 10）：Never/`!` 代码生成边界（R25 修复泛化：非闭包语句/if/元组/`-> !` 闭包）
/// B10-R26（P66/B10 第二十六轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 10；Never 边界）**）：
/// R25 修了「闭包体 never 返回调用 → `store void`」；本轮验证修复对 **非闭包语句调用、if 体内语句、tuple 前置语句、
/// `|| -> !` 闭包** 同样成立（`b10r26/` 归档）：4 形状 × 4 O 级 `--emit-ir` 成功、IR 无 `store void`、含 `unreachable`。
/// **不运行**：`diverge()` 不返回，运行会 hang（R24 已记录）。
/// - 同轮发现 **GAP-03 残余 A60（报 Lead；不新开 IR/P0 族；不写成安全/不写成已实现）**：Never 强制转换未实现——
///   `match` 的 never 分支、`return diverge()`、`let x: i64 = diverge()` → `--check` 报内部 `E-MIR-MISMATCH`
///   （Man 拒 / Rust 允；编译拒绝非静默；非 FN）；探针 b10r26/N3/N4/N7；不入断言（避免把缺陷锁成期望）。
///
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn b10_r26_never_codegen_boundaries() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases = [
        "b10r26/N1_stmt_call.man",
        "b10r26/N6_tuple_stmt.man",
        "b10r26/N8_stmt_in_if.man",
        "b10r26/N5b_closure_never_ann.man",
    ];
    for rel in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{rel} --check 应允：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            let out = Command::new(lanc())
                .args([opt, "--emit-ir"])
                .arg(&path)
                .output()
                .expect("跑 lanc --emit-ir");
            assert!(
                out.status.success(),
                "{rel} {opt} --emit-ir 应成功：{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let ir = String::from_utf8_lossy(&out.stdout);
            assert!(
                !ir.contains("store void"),
                "{rel} {opt}：IR 不应出现 `store void`"
            );
            assert!(
                ir.contains("unreachable"),
                "{rel} {opt}：noreturn 调用后应有 unreachable"
            );
        }
    }
    println!("B10_BATCH10_NEVER_BOUNDARIES cases={} opt_levels=4", 4);
}

// ---------------------------------------------------------------- B10-R27（GAP-03 A60 修复；R67）：Never（`!`）强制转换 → 允（match 分支 / return / let / 实参 / 闭包 return）
/// B10-R27（P67/B10 第二十七轮；**GAP-03 A60 修复（R67；FP 收窄；非新 IR/P0 族）**）：
/// R66 发现：Never 强制转换未实现——`match` never 分支/`return diverge()`/`let x:i64 = diverge()` 报内部
/// `E-MIR-MISMATCH`；无标注 `let x = match n {0=>diverge(), _=>5}` 报 `E-TYPE-MISMATCH`（Rust 均允）。
/// R67 修：① `l-mir/src/verify.rs` Assign 放行 Never→T；② `l-codegen-llvm/src/emit.rs` `llty=="void"` 不 store；
/// ③ `l-hir/src/check.rs` match 分支合并：Never arm 强转到其他 arm 类型（首/后续 arm 均支持）。
/// - **运行值（4 O 级）**：T1 match never arm → 5；T2 match never else → 7；T3 无标注 match → 5。
/// - **只编译（不运行；含 diverge）**：b10r26/N3/N4/N7、b10r27/U1（闭包 return diverge）、U2（let 推断后 return）、
///   U3（实参）→ `--check` 允、4 O 级 `--emit-ir` 成功、IR 无 `store void`。
///
/// 不写成“已验证/通用安全”；不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn b10_r27_never_coercion_a60() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let runnable: &[(&str, i32)] = &[
        ("b10r27/T1_match_never_arm_run.man", 5),
        ("b10r27/T2_match_never_else_run.man", 7),
        ("b10r27/T3_match_no_ann_run.man", 5),
    ];
    for (rel, want) in runnable {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Never 强制转换运行值应恒为 {want}"
            );
        }
    }
    let compile_only = [
        "b10r26/N3_match_expr.man",
        "b10r26/N4_return_call.man",
        "b10r26/N7_let_never.man",
        "b10r27/U1_closure_return_never.man",
        "b10r27/U2_let_infer_then_return.man",
        "b10r27/U3_arg_coerce_never.man",
    ];
    for rel in compile_only {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{rel} --check 应允：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            let out = Command::new(lanc())
                .args([opt, "--emit-ir"])
                .arg(&path)
                .output()
                .expect("跑 lanc --emit-ir");
            assert!(
                out.status.success(),
                "{rel} {opt} --emit-ir 应成功：{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let ir = String::from_utf8_lossy(&out.stdout);
            assert!(
                !ir.contains("store void"),
                "{rel} {opt}：IR 不应出现 `store void`"
            );
        }
    }
    println!("B10_R27_NEVER_COERCION run=3x4 compile_only=6x4");
}

// ---------------------------------------------------------------- B10-R28（GAP-03 A61 修复；R68）：`&&`/`||` 操作数 Never（`!`）→ bool 强制转换（短路保留）
/// B10-R28（P68/B10 第二十八轮；**GAP-03 A61 修复（R68；FP 收窄；非新 IR/P0 族）**）：
/// R67 前 `c || diverge()` / `c && diverge()` → `E-TYPE-MISMATCH`（逻辑运算两侧需要 `!`，却得到 `bool`；Rust 允）。
/// R68 修：① `l-hir/src/check.rs` `And`/`Or` 允许 Never 操作数（仍走 `lower_short_circuit` 短路）；
/// ② `l-codegen-llvm/src/emit.rs` `Rvalue::Use(p)` 对 `llvm_ty=="void"`（Never 局部）不发 `load void`
/// （初版只改 HIR 曾发 `load void` → clang 失败），返回占位值+void；Assign 的 void 跳过 store（R25/R27）。
/// - **运行值（4 O 级；短路保留）**：X1 `c=true; c || diverge()` → 1（RHS 不求值）；X2 `c=false; c && diverge()` → 2。
/// - **只编译（会发散；4 O 级 `--emit-ir`）**：X3 `c || diverge()`（c=false）、X4 `c && diverge()`（c=true）
///   → 成功、无 `load void`、无 `store void`、含 `unreachable`。
///
/// 不写成“已验证/通用安全”；不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn b10_r28_never_logical_a61() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let runnable: &[(&str, i32)] = &[
        ("b10r28/X1_or_short_true_run.man", 1),
        ("b10r28/X2_and_short_false_run.man", 2),
    ];
    for (rel, want) in runnable {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：逻辑运算 Never 强制转换运行值应恒为 {want}"
            );
        }
    }
    for rel in [
        "b10r28/X3_or_coerce_emit.man",
        "b10r28/X4_and_coerce_emit.man",
    ] {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{rel} --check 应允：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            let out = Command::new(lanc())
                .args([opt, "--emit-ir"])
                .arg(&path)
                .output()
                .expect("跑 lanc --emit-ir");
            assert!(
                out.status.success(),
                "{rel} {opt} --emit-ir 应成功：{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let ir = String::from_utf8_lossy(&out.stdout);
            assert!(
                !ir.contains("load void"),
                "{rel} {opt}：IR 不应出现 `load void`"
            );
            assert!(
                !ir.contains("store void"),
                "{rel} {opt}：IR 不应出现 `store void`"
            );
            assert!(
                ir.contains("unreachable"),
                "{rel} {opt}：noreturn 调用后应有 unreachable"
            );
        }
    }
    println!("B10_R28_NEVER_LOGICAL run=2x4 compile_only=2x4");
}

// ---------------------------------------------------------------- B11-R1（GAP-25/GL-11j 错编译检测体系化·批 11）：Never/`!` 控制流与短路运行值（A61 修复泛化）
/// B11-R1（P69/B11 第一轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 11；Never 控制流运行值）**）：
/// R68（A61）修了 `&&`/`||` 操作数 Never；本轮验证其在**嵌套短路/if 条件/while 体/闭包/match arm** 的运行值泛化：
/// Z1 a=false; a && (b || diverge()) → 2（外层短路）；Z2 a=true; a && (true || diverge()) → 1（内层短路）；
/// Z3 if c || diverge() {1}（c=true）→ 1；Z4 while c { diverge() }（c=false）→ 3；
/// Z6 闭包体内 `c || diverge()` → 1；Z7 `let b: bool = match n {1=>true, _=>diverge()}`（n=1）→ 1。
/// 4 O 级运行值一致、stderr 空；`--emit-ir` 无 `load void`/`store void`（4 O 级）。
/// 不运行任何会发散的排列；不写成“已验证/通用安全”；不新开 IR/P0 族；IR-83 保持 OPEN；B11 非 B10/B9；不预判 v57。
#[test]
fn b11_r1_never_control_flow_batch11() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b11r1/Z1_nested_and_or_short.man", 2),
        ("b11r1/Z2_nested_and_inner_or_true.man", 1),
        ("b11r1/Z3_if_cond_or_never.man", 1),
        ("b11r1/Z4_while_false_never_body.man", 3),
        ("b11r1/Z6_closure_bool_never.man", 1),
        ("b11r1/Z7_match_arm_bool_never.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Never 控制流运行值应恒为 {want}"
            );
            let out = Command::new(lanc())
                .args([opt, "--emit-ir"])
                .arg(&path)
                .output()
                .expect("跑 lanc --emit-ir");
            assert!(
                out.status.success(),
                "{rel} {opt} --emit-ir 应成功：{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let ir = String::from_utf8_lossy(&out.stdout);
            assert!(
                !ir.contains("load void"),
                "{rel} {opt}：IR 不应出现 `load void`"
            );
            assert!(
                !ir.contains("store void"),
                "{rel} {opt}：IR 不应出现 `store void`"
            );
        }
    }
    println!(
        "B11_BATCH11_NEVER_CONTROL cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B11-R5（GAP-25/GL-11j 批 12）：GL-04a drop 收窄形状（R70/R71/R72）全 O 级运行值
/// B11-R5（P73/B11 第五轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 12；GL-04a drop 收窄 4 O 级）**）：
/// R70（临时值/字段 drop）、R71（经 Box 字段 drop）、R72（`drop(*Box)`）的 13 个归档允许形状在
/// `-O0/-O2/-O3/-Os` 的运行值（stderr 空）逐一锁定——防错值/漏析构/重复析构被优化级掩盖：
/// - b11r2：T1 `drop(P(..).s)`→1；T2 `drop(O(..).p.s)`→2；T3 `drop(P(..))`→3；T4 `drop(string_from(..))`→0；
/// - b11r3：Q5 `drop(p.b.s); p.k`→2；S1 `drop(b.s); b.k`→3；S2 `drop(box_new(P(..)).s)`→4；
///   S3 `drop(p.b.s); p.b.k + p.k`→5；S6 `drop(o.p.b.s); o.p.k + o.p.b.k`→5；Q1 tuple field →1；
/// - b11r4：D1 `drop(*b)`→1；D2 `drop(*p.b); p.k`→2；D3 `drop(*box_new(Q(..)))`→4。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B11 非 B10/B9；不预判 v57。
#[test]
fn b11_r5_gl04a_drop_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b11r2/T1_drop_temp_field.man", 1),
        ("b11r2/T2_drop_temp_nested_field.man", 2),
        ("b11r2/T3_drop_temp_whole.man", 3),
        ("b11r2/T4_drop_temp_string.man", 0),
        ("b11r3/Q5_box_field_drop.man", 2),
        ("b11r3/S1_local_box_field_drop.man", 3),
        ("b11r3/S2_temp_box_field_drop.man", 4),
        ("b11r3/S3_box_field_sibling_read.man", 5),
        ("b11r3/S6_nested_boxfield.man", 5),
        ("b11r3/Q1_tuple_field_drop.man", 1),
        ("b11r4/D1_drop_box_deref_local.man", 1),
        ("b11r4/D2_drop_box_deref_field.man", 2),
        ("b11r4/D3_drop_box_deref_temp.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：GL-04a drop 收窄形状运行值应恒为 {want}（错编译检测）"
            );
        }
    }
    println!(
        "B11_BATCH12_GL04A_DROP_OPT_PROBES cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B11-R6（GAP-25/GL-11j 批 13）：嵌套 Box 解引用 drop（`drop(*b)`/`drop(**b)` on `Box<Box<Q>>`）与 Box 元组字段 drop；4 O 级
/// B11-R6（P74/B11 第六轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 13；嵌套 Box drop 4 O 级）**）：
/// R72（A64）的 Box 解引用 drop 在**嵌套 Box** 与 **Box 元组字段**上泛化验证（归档 b11r6）：
/// - **允（Rust 允；4 O 级运行值）**：P1 `b: Box<Box<Q>>; drop(*b)`→1；P2 `drop(**b)`→7；P3 `drop(*p.b); p.k`→2；
///   P4 `drop(**p.b); p.k + 1`→3；P6 `b: Box<(String,i64)>; drop(b.0); b.1`→5；N1（同 P2）→7。
/// - **拒（Rust E0382 同）**：P5 `drop(**b); b.n` → E-USE-AFTER-MOVE。
/// - **MIR 无泄漏/无重复析构**：P2 `drop(_1.*)`（内层 Box glue：析构 Q+free 内层）+ `free(copy _1)`（外层）；
///   P1 `drop(_1)`（外层 Box glue 递归 free/析构）；P3/P4 同构。
///
/// 词法边界：`p.b.*.s` 字段语法不合法（E-PARSE-TOKEN）；`*p.b`/`**p.b` 可。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B11 非 B10/B9；不预判 v57。
#[test]
fn b11_r6_nested_box_drop() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b11r6/N1_drop_double_deref_box.man", 7),
        ("b11r6/P1_drop_inner_box_only.man", 1),
        ("b11r6/P2_drop_double_deref.man", 7),
        ("b11r6/P3_drop_field_inner_box.man", 2),
        ("b11r6/P4_drop_field_double_deref.man", 3),
        ("b11r6/P6_box_tuple_field_drop.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：嵌套 Box drop 运行值应恒为 {want}"
            );
        }
    }
    let p5 = root.join("b11r6/P5_use_after_double_deref.man");
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&p5)
        .output()
        .expect("跑 lanc --check");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "P5 应 exit 1：{err}");
    assert!(
        err.contains("E-USE-AFTER-MOVE"),
        "P5 应报 E-USE-AFTER-MOVE：{err}"
    );
    println!(
        "B11_BATCH13_NESTED_BOX_DROP cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B12-R1（GAP-25/GL-11j 批 14）：`mem_replace`/`mem_swap` 目标形状 4 O 级运行值（局部/字段/*r/arr[i]/Box 字段/*b）
/// B12-R1（P75/B12 第一轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 14；mem_replace/mem_swap 4 O 级）**）：
/// `mem_replace`/`mem_swap`（BI-31/BI-32；GL-04a/GL-11c）目标形状在 `-O0/-O2/-O3/-Os` 的运行值锁定（归档 b12r1）：
/// - **允**：M1 局部→6；M2 字段→6；M3 `*r`→7；M4 `arr[i]`→6；M5 Box 字段→8；M6 `mem_swap` Box 两字段→8；
///   M7 `mem_swap` 两字段→4；M8 `mem_replace(&mut *b, Q(..))`（Box 解引用）→8。
/// - **拒**：M9 `mem_replace(&mut h.s, h.s)`（自别名；旧值与新值共享堆缓冲）→ `--check` exit 1 + `E-BORROW-CONFLICT`。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B12 非 B11/B10/B9；不预判 v57。
#[test]
fn b12_r1_mem_replace_swap_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b12r1/M1_replace_local.man", 6),
        ("b12r1/M2_replace_field.man", 6),
        ("b12r1/M3_replace_deref_ref.man", 7),
        ("b12r1/M4_replace_array_index.man", 6),
        ("b12r1/M5_replace_box_field.man", 8),
        ("b12r1/M6_swap_box_fields.man", 8),
        ("b12r1/M7_swap_fields.man", 4),
        ("b12r1/M8_replace_deref_box.man", 8),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：mem_replace/mem_swap 运行值应恒为 {want}"
            );
        }
    }
    let m9 = root.join("b12r1/M9_self_alias_replace.man");
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&m9)
        .output()
        .expect("跑 lanc --check");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "M9 应 exit 1：{err}");
    assert!(
        err.contains("E-BORROW-CONFLICT"),
        "M9 应报 E-BORROW-CONFLICT：{err}"
    );
    println!(
        "B12_BATCH14_MEM_REPLACE_SWAP cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R1（GAP-25/GL-11j 批 15）：嵌套字段链 drop（o.p.b / o.p.b.s / *o.p.b）4 O 级 + 部分移出后拒 + &mut Box 解引用拒
/// B13-R1（P76/B13 第一轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 15；嵌套字段链 drop 4 O 级）**）：
/// R70–R72 的 drop 收窄在**嵌套字段链**上的 4 O 级运行值（归档 b13r1）：
/// - **允**：O1 `drop(o.p.b); o.k`→3（`o: O{p: P{b: Box<Q>,k}, k}`）；O2 `drop(o.p.b.s); o.p.k + o.k`→5；
///   O3 `drop(*o.p.b); o.k`→3。
/// - **拒**：O5 `drop(o.p.b.s); drop(o.p.b)` / O6 `drop(o.p.b.s); drop(o)` → E-USE-AFTER-MOVE（Rust E0382 同）；
///   O7 `drop(*r)`（r: &mut Box<Q>；Rust E0507）→ E-DROP-REF。
/// - 边界：O4 `**o.p.b` → E-TYPE-MISMATCH（`o.p.b` 仅一层 Box；写法错误，非缺陷）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r1_drop_nested_chain_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r1/O1_drop_nested_boxfield.man", 3),
        ("b13r1/O2_drop_nested_boxfield_field.man", 5),
        ("b13r1/O3_drop_nested_boxfield_deref.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：嵌套字段链 drop 运行值应恒为 {want}"
            );
        }
    }
    for (rel, needle) in [
        (
            "b13r1/O5_use_after_partial_boxfield.man",
            "E-USE-AFTER-MOVE",
        ),
        (
            "b13r1/O6_use_whole_after_partial_boxfield.man",
            "E-USE-AFTER-MOVE",
        ),
        ("b13r1/O7_drop_deref_mut_box_ref.man", "E-DROP-REF"),
    ] {
        let path = root.join(rel);
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{rel} 应 exit 1：{err}");
        assert!(err.contains(needle), "{rel} 应报 {needle}：{err}");
    }
    println!(
        "B13_BATCH15_NESTED_CHAIN_DROP cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R2（GAP-25/GL-11j 批 16）：R46/B10-R6 `drop(p.s)` 自有聚合字段析构形状 4 O 级运行值
/// B13-R2（P77/B13 第二轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 16；drop 字段基础形状 4 O 级）**）：
/// R46/B10-R6 引入的 `drop(p.s)` 字段级显式析构（GL-04a）此前仅默认 `--run` 测试；本轮在 `-O0/-O2/-O3/-Os` 锁定运行值：
/// F1 `drop(p.s); p.k`→**1**；F2 `drop(o.p.s); len(o.z)`→**2**；F3 `if c { drop(p.s) }; p.k`（c=true）→**7**；
/// F4 `vec_push(v.v, 1); drop(v.v); v.k`→**7**（归档 b13r2；stderr 空）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r2_drop_field_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r2/F1_drop_field_run.man", 1),
        ("b13r2/F2_drop_nested_field_run.man", 2),
        ("b13r2/F3_cond_drop_field_run.man", 7),
        ("b13r2/F4_drop_vec_field_run.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：drop(p.s) 字段析构运行值应恒为 {want}"
            );
        }
    }
    println!("B13_BATCH16_DROP_FIELD cases={} opt_levels=4", cases.len());
}

// ---------------------------------------------------------------- B13-R4（GAP-25/GL-11j 批 17）：Box 根上的字段链 drop（drop(p.b) / drop(p.b.s) / drop(*p.b) / drop(p) on Box<P>）4 O 级
/// B13-R4（P78/B13 第四轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 17；Box 根字段链 drop 4 O 级）**）：
/// `p: Box<P>`（P{b: Box<Q>, k}）上的字段链显式 drop 在 `-O0/-O2/-O3/-Os` 的运行值（归档 b13r3）：
/// - **允**：G1 `drop(p.b); p.k`→**2**；G2 `drop(p.b.s); p.k + 1`→**3**；G3 `drop(*p.b); p.k`→**2**；G4 `drop(p)`→**5**。
/// - **拒**：G5 `drop(p.b); p.b.n` → E-USE-AFTER-MOVE（Rust E0382 同）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r3_boxroot_chain_drop_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r3/G1_drop_boxroot_field.man", 2),
        ("b13r3/G2_drop_boxroot_boxfield.man", 3),
        ("b13r3/G3_drop_deref_boxroot_boxfield.man", 2),
        ("b13r3/G4_drop_boxroot_whole.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Box 根字段链 drop 运行值应恒为 {want}"
            );
        }
    }
    let g5 = root.join("b13r3/G5_use_boxroot_after_field_drop.man");
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&g5)
        .output()
        .expect("跑 lanc --check");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "G5 应 exit 1：{err}");
    assert!(
        err.contains("E-USE-AFTER-MOVE"),
        "G5 应报 E-USE-AFTER-MOVE：{err}"
    );
    println!(
        "B13_BATCH17_BOXROOT_CHAIN cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R5（GAP-03 A65）：if/while 条件为 Never（`if dive() {}` / `while dive() {}`）→ 允（Unreachable）；短路 4 O 级
/// B13-R5（P80/B13 第五轮；**GAP-03 A65：if/while 条件 Never（`!`）→ bool 强制转换；FP 收窄；非新 IR/P0 族**）：
/// R67–R68（A60/A61）后 `if dive() {}` / `while dive() {}` HIR 放过、MIR `SwitchInt` 判别式为 `!` →
/// **E-MIR-SWITCH-NOT-INT**（Rust 允：`!` 强制为 bool）。R80：`lower_if`/`lower_while` 遇 `cond.ty == Never` →
/// `lower_operand(cond)`（发 call/副作用，条件求值即发散）后发 `Terminator::Unreachable`（分支不可达，不降级）。
/// - 编译（4 O 级 `--emit-ir`）：N1 `if dive() { return 1i64 } return 2i64`、N2 `while dive() { } return 2i64` →
///   rc 0、IR 含 `unreachable`、无 `load void` / `store void`；
/// - 运行（4 O 级、stderr 空）：R1 `c=true; if c || dive() { return 5 }`→5；R2 `c=false; if c && dive() { return 5 } return 6`→6；
///   R3 `c=true; while c || dive() { return 7 } return 0`→7（A61 短路保留）。
///
/// 边界（另记、不在本轮）：`drop(dive())` → E-DROP-COPY；`match dive()` → match 对象类型限制；
/// `(i64, dive())` 元组元素 Never 强转 → E-TYPE-MISMATCH；`loop {}`/`if` 作为表达式 → parse。
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r5_never_if_while_condition() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    for rel in [
        "b13r4/N1_if_cond_never.man",
        "b13r4/N2_while_cond_never.man",
    ] {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{rel} --check 应允：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            let ir = emit_ir(&path, opt);
            assert!(
                ir.contains("unreachable"),
                "{rel} {opt}：IR 应含 unreachable"
            );
            assert!(
                !ir.contains("load void") && !ir.contains("store void"),
                "{rel} {opt}：不得 load/store void"
            );
        }
    }
    let runnable: &[(&str, i32)] = &[
        ("b13r4/R1_if_or_never_short_circuit.man", 5),
        ("b13r4/R2_if_and_never_short_circuit.man", 6),
        ("b13r4/R3_while_or_never_returns.man", 7),
    ];
    for (rel, want) in runnable {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Never 条件短路运行值应恒为 {want}"
            );
        }
    }
    println!("B13_R5_NEVER_COND compile=2 runnable=3 opt_levels=4");
}

// ---------------------------------------------------------------- B13-R6（GAP-03 A66）：元组元素 Never 强转 → 允（let/return/实参/双 Never）；4 O 级 emit-ir + 回归
/// B13-R6（P81/B13 第六轮；**GAP-03 A66：元组元素 Never（`!`）→ 期望元素类型；FP 收窄；非新 IR/P0 族**）：
/// Rust 允 `let x: (i64, bool) = (1i64, dive())`（`!` 强制为 bool）；R67 前 Man 把该表达式类型记为 `(i64, !)`，
/// 外层 `expect(tup, exp)` 报「元组需要 (i64, bool)，却得到 (i64, !)」。R81：Tuple 推断中 `want_i` 为 Some 且
/// 元素 `actual == Never` → `e.ty = Some(want)`、元素类型记 `want`（MIR 的 Never→T 赋值由 A60 放行、emit 跳过 store）。
/// - 编译（4 O 级 `--emit-ir` rc 0；无 `load void`/`store void`/`insertvalue void`）：N7 `let x: (i64, bool) = (1i64, dive())`；
///   N11 `let x: (bool, i64) = (true, dive())`；T1 `return (1i64, dive())`；T2 `g((1i64, dive()))`；T3 `(dive(), dive())`；
/// - 运行（回归，4 O 级）：R4 `let x: (i64, bool) = (1i64, true); ...`→**2**。
///
/// 边界另记：`drop(dive())`（Rust 允；Man E-DROP-COPY 按 needs_drop 策略保守）、`match dive()`（match 对象类型限制）。
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r6_tuple_never_coercion() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    for rel in [
        "b13r5/N7_tuple_elem_never.man",
        "b13r5/N11_tuple_let_second_never.man",
        "b13r5/T1_tuple_return_never.man",
        "b13r5/T2_tuple_arg_never.man",
        "b13r5/T3_tuple_two_never.man",
    ] {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{rel} --check 应允：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            let ir = emit_ir(&path, opt);
            assert!(
                ir.contains("unreachable"),
                "{rel} {opt}：IR 应含 unreachable"
            );
            assert!(
                !ir.contains("load void")
                    && !ir.contains("store void")
                    && !ir.contains("insertvalue void"),
                "{rel} {opt}：不得出现 void 的 load/store/insertvalue"
            );
        }
    }
    let r4 = root.join("b13r5/R4_tuple_never_regression.man");
    assert!(r4.is_file(), "归档探针缺失：{}", r4.display());
    for opt in ["-O0", "-O2", "-O3", "-Os"] {
        assert_eq!(
            run_exit(&r4, opt),
            Some(2),
            "R4 {opt}：普通元组回归运行值应为 2"
        );
    }
    println!("B13_R6_TUPLE_NEVER compile=5 runnable=1 opt_levels=4");
}

// ---------------------------------------------------------------- B13-R8（GAP-03 A67）：match 对象为 Never（`match dive() { _ => 1i64 }`）→ 允（Unreachable）；literal 模式仍拒
/// B13-R8（P83/B13 第八轮；**GAP-03 A67：match 对象 Never（`!`）→ 允（保守：只允 `_` 通配臂）；FP 收窄；非新 IR/P0 族**）：
/// Rust 允 `match dive() { _ => 1i64 }`；R67 前 Man 报 E-TYPE-MISMATCH「`match` 的对象必须是枚举，或整数/`bool`/`char`」。
/// R83：`check.rs` `never_match` 允许 Never 作 match 对象（字面量模式对 `!` 仍 mismatch；无 `_` 不穷尽 → 拒）；
/// `lower.rs` `lower_match`：`raw_ty == Never` → `lower_operand(scrutinee)` 后 `Terminator::Unreachable`，不降级臂。
/// - 编译（4 O 级 `--emit-ir` rc 0、含 `unreachable`、无 `load void`/`store void`）：
///   N5 `match dive() { _ => 1i64 }; return 2i64`；K1 `let x: i64 = match dive() { _ => 1i64 }`；
///   K2 `return match dive() { _ => 7i64 }`；K3 `match dive() { _ => dive2() }`（臂也发散）。
/// - 拒（保持；保守边界）：K4 `match dive() { 0i64 => 1i64, _ => 2i64 }`、K5 `match dive() { 0i64 => 1i64 }` → E-TYPE-MISMATCH。
///
/// 边界另记：`drop(dive())`（Rust 允；Man E-DROP-COPY 按 needs_drop 策略保守）仍另记。
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r7_match_never() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    for rel in [
        "b13r6/N5_match_scrut_never.man",
        "b13r6/K1_match_never_let.man",
        "b13r6/K2_match_never_return.man",
        "b13r6/K3_match_never_dive_arm.man",
    ] {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{rel} --check 应允：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            let ir = emit_ir(&path, opt);
            assert!(
                ir.contains("unreachable"),
                "{rel} {opt}：IR 应含 unreachable"
            );
            assert!(
                !ir.contains("load void") && !ir.contains("store void"),
                "{rel} {opt}：不得 load/store void"
            );
        }
    }
    for rel in [
        "b13r6/K4_match_never_lit_and_wild.man",
        "b13r6/K5_match_never_no_wild.man",
    ] {
        let path = root.join(rel);
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{rel} 应拒（保守边界）：{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH"),
            "{rel} 应报 E-TYPE-MISMATCH：{err}"
        );
    }
    println!("B13_R8_MATCH_NEVER compile=4 reject=2 opt_levels=4");
}

// ---------------------------------------------------------------- B13-R9（GAP-03 A68）：`drop(dive())`（实参 Never）→ 允（只求值实参；不产生 Drop）；Copy/unit 仍 E-DROP-COPY
/// B13-R9（P84/B13 第九轮；**GAP-03 A68：`drop` 实参 Never（`!`）→ 允；FP 收窄；非新 IR/P0 族**）：
/// Rust 允 `drop(dive())`（rc 0；Copy 警告）；R67 前 Man `drop` 的 needs_drop 门 → E-DROP-COPY「这个类型不需要析构」。
/// R84：`check.rs` needs_drop 门对 `TyData::Never` 放行（其余 Copy/无堆资源仍 E-DROP-COPY）；
/// `lower.rs` `HirCallee::Drop`：实参类型 Never → `lower_operand(&args[0])`（发 call/副作用）后直接返回 unit，
/// **不产生 `Statement::Drop`**（Never 无值；verify 的 Drop 目标必须 needs_drop 规则不适用；无新 IR）。
/// - 编译（4 O 级 `--emit-ir` rc 0、含 `unreachable`、无 `load void`/`store void`）：N4/D1 `drop(dive()); return 2i64`；
///   D2 `let x: i64 = 7i64; drop(dive()); return x`；D3 两次 `drop(dive())`。
/// - 拒（保持；`drop` Copy 策略不变）：D4 `drop(x)`（i64）、D5 `drop(c || dive())`（bool）、D6 `drop(u())`（unit）→ E-DROP-COPY。
///
/// 边界另记：literal 模式对 Never 仍 E-TYPE-MISMATCH（R83 保守）；`drop(dive())` 运行不可测（发散）→ 编译/emit-ir 证据。
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r8_drop_never() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    for rel in [
        "b13r7/N4_drop_never.man",
        "b13r7/D1_drop_never_stmt.man",
        "b13r7/D2_drop_never_then_use.man",
        "b13r7/D3_drop_never_nested_call.man",
    ] {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{rel} --check 应允：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            let ir = emit_ir(&path, opt);
            assert!(
                ir.contains("unreachable"),
                "{rel} {opt}：IR 应含 unreachable"
            );
            assert!(
                !ir.contains("load void") && !ir.contains("store void"),
                "{rel} {opt}：不得 load/store void"
            );
        }
    }
    for rel in [
        "b13r7/D4_drop_copy_i64_reject.man",
        "b13r7/D5_drop_bool_or_never_reject.man",
        "b13r7/D6_drop_unit_reject.man",
    ] {
        let path = root.join(rel);
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(1),
            "{rel} 应拒（保持 E-DROP-COPY）：{err}"
        );
        assert!(err.contains("E-DROP-COPY"), "{rel} 应报 E-DROP-COPY：{err}");
    }
    println!("B13_R9_DROP_NEVER compile=4 reject=3 opt_levels=4");
}

// ---------------------------------------------------------------- B13-R12（C12 记录更正 + 抽验）：循环/分支重初始化组合 → Man E-BORROW-CONFLICT 与 Rust E0499/E0382 对齐；loop 无条件 break 移出一次允
/// B13-R12（P87/B13 第十二轮；**C12 记录更正（UNVERIFIED→CLOSED 对齐；D330 2C 更正）+ 抽验探针**）：
/// D330/independent 2C 已更正「循环/while 重初始化」为 Rust E0499 → Man 拒与 Rust 对齐（非 FP）；R34 test
/// `loop_reinit_and_multi_cap_closure_r34`（7 允+8 拒）已覆盖；本轮紧凑抽验（不同 p1/p3 引用、避免探针基数冲突）：
/// - 拒（Rust 拒；Man `--check` rc 1 + E-BORROW-CONFLICT）：K1 `while { sa.w = W(&mut p3,&mut q3); i+=1 }; sa.w.r.a`（Rust E0499）；
///   K2 `while { let g: W = sa.w; i+=1 }`（E0382）；K3 `while { let g = sa.w; sa.w = W(&mut p3,&mut q3); i+=1 }`（E0499）；
///   K4 `loop { sa.w = W(&mut p3,&mut q3); if c { break } }`（E0499）；K6 `if c { let g = sa.w } else { sa.w = W(..) }; sa.w.r.a`（E0382）。
/// - 允（Rust 允）：K5 `loop { let g: W = sa.w; z = g.r.a; break }; return z` → **1**（4 O 级、stderr 空）。
///
/// 诊断族名不同（Rust E0499/E0382 vs Man E-BORROW-CONFLICT）为记录，不写成“已验证/等价证明”；不新开 IR/P0 族；IR-83 保持 OPEN；
/// B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r9_c12_loop_reinit_aligned() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    for rel in [
        "b13r8/K1_while_reinit_then_use.man",
        "b13r8/K2_while_move_each_iter.man",
        "b13r8/K3_while_move_reinit.man",
        "b13r8/K4_loop_reinit_break.man",
        "b13r8/K6_if_move_else_reinit.man",
    ] {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&path)
            .output()
            .expect("跑 lanc --check");
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(1),
            "{rel} 应拒（Rust E0499/E0382 对齐）：{err}"
        );
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "{rel} 应报 E-BORROW-CONFLICT：{err}"
        );
    }
    let k5 = root.join("b13r8/K5_loop_move_once_break_allowed.man");
    assert!(k5.is_file(), "归档探针缺失：{}", k5.display());
    for opt in ["-O0", "-O2", "-O3", "-Os"] {
        assert_eq!(
            run_exit(&k5, opt),
            Some(1),
            "K5 {opt}：loop 无条件 break 移出一次并使用 g → 1（Rust 允）"
        );
    }
    println!("B13_R12_C12_ALIGNED reject=5 runnable=1 opt_levels=4");
}

// ---------------------------------------------------------------- B13-R13（GAP-25/GL-11j 批 18）：mem_replace/mem_swap 经 Box 解引用/Box 字段↔局部混合目标 4 O 级
/// B13-R13（P88/B13 第十三轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 18；mem_replace/mem_swap Box 解引用/混合目标 4 O 级）**）：
/// 批 14（b12r1）覆盖 Box 字段 replace/swap 与 `mem_replace(&mut *b, Q)`；本轮扩到 `mem_swap` 两 Box 解引用、Box 解引用↔局部、
/// Box 字段↔局部（Rust 允；归档 b13r9；4 O 级、stderr 空）：
/// S1 `mem_swap(&mut *b, &mut *c)`→**9**（Q 值交换：len 4+2 + n 2+1）；S2 `mem_swap(&mut *b, &mut q)`→**9**；
/// S3 `mem_replace(&mut p.b.s, "zz")`→**6**（old 4 + p.k 2）；S4 `mem_swap(&mut p.b.s, &mut s)`→**8**（4+2 + p.k 2）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r10_mem_swap_box_deref_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r9/S1_swap_deref_box_pair.man", 9),
        ("b13r9/S2_swap_deref_box_and_local.man", 9),
        ("b13r9/S3_replace_boxfield_from_local.man", 6),
        ("b13r9/S4_swap_boxfield_and_local.man", 8),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：mem_replace/mem_swap Box 解引用/混合目标运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH18_MEM_SWAP_BOX_DEREF cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R14（GAP-25/GL-11j 批 19）：drop-flag 混合路径（条件 drop+else 重赋值/未初始化声明/仅条件 drop/条件 move/循环 drop+重赋值/for·while 覆盖旧值）4 O 级
/// B13-R14（P89/B13 第十四轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 19；drop-flag 混合路径 4 O 级）**）：
/// 对应 init_flow.rs B2-R4/R19 混合路径测试的**运行级**形状（此前仅默认 `--run`）；本轮锁定 4 O 级（防 drop-flag 代码生成
/// 在优化级出错 → 双 free/漏析构；均 exit 0、stderr 空；归档 b13r10；Rust 对照语义：不双 drop/不漏 drop）：
/// F1 `if c { drop(s) } else { s="bb" }`（f(true)+f(false)）0；F2 `let mut s: String` 未初始化 + then 初始化+drop / else 初始化 0；
/// F3 仅 `if c { drop(s) }`（false 路径作用域末 flag 守卫补析构）0；F4 `if c { let t: String = s; ... }`（条件整根 move）0；
/// F5 `while i<3 { drop(s); s="bb"; i+=1 }` 后 len(s)==2 0；F6 `for i in 0..3 { if i==1 { s="aaa" } else { s="aa" } }`（覆盖旧值）len==2 0；
/// F7 `while i<4 { if i==2 { s="aaa" } else { s="bb" }; i+=1 }`（覆盖旧值）len==2 0。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r11_drop_flags_mixed_path_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases = [
        "b13r10/F1_drop_else_reinit.man",
        "b13r10/F2_flagged_drop_else_init.man",
        "b13r10/F3_drop_only_branch.man",
        "b13r10/F4_cond_move.man",
        "b13r10/F5_loop_drop_reinit.man",
        "b13r10/F6_for_overwrite.man",
        "b13r10/F7_while_overwrite.man",
    ];
    for rel in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(0),
                "{rel} {opt}：drop-flag 混合路径运行值应恒为 0（不双 free/不漏析构/不崩）"
            );
        }
    }
    println!("B13_BATCH19_DROP_FLAGS cases={} opt_levels=4", cases.len());
}

// ---------------------------------------------------------------- B13-R15（GAP-25/GL-11j 批 20）：owned enum 的 match 绑定/`_`/Num 变体/结构体字段/Vec/Box/显式 drop/嵌套 enum 4 O 级
/// B13-R15（P90/B13 第十五轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 20；owned enum 析构/match 绑定 4 O 级）**）：
/// 对照 `enum_drop.rs::owned_enum_payloads_are_dropped_and_moved`（此前仅默认 `--run`）；本轮锁定 4 O 级（防 enum drop glue /
/// match 绑定移出代码生成在优化级出错；归档 b13r11；4 O 级、stderr 空）：
/// E1（精简 12 项正向）→ **0**：match 绑定移出 result / `_`（scrutinee 照常 drop）/ Num 变体 / 结构体字段 `h.m` / `Vec<Msg>` 逐元素析构 /
/// `Box<Msg>` / 显式 `drop(m7)` / 嵌套 `Outer::Inner(Msg)` / 绑定后 `string_len` / `take(m10)` 移动 / 字段拆分+借用；
/// E2 `match Msg::Text("xy") { Text(x)=>string_len(x), Num(_)=>0 }`→**2**；E3 `match Msg::Num(5) { Text(_)=>0, Num(k)=>k }`→**5**；
/// E4 `match h.m { Text(x)=>x, .. }` → len + h.k − 7 → **1**。
///
/// 不写成已验证/通用安全（exit code 无法观察内存泄漏；仅覆盖不崩/值正确/无警告）；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r12_owned_enum_match_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r11/E1_owned_enum_full_positive.man", 0),
        ("b13r11/E2_owned_enum_match_len.man", 2),
        ("b13r11/E3_owned_enum_num_variant.man", 5),
        ("b13r11/E4_owned_enum_struct_field.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：owned enum match/drop 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH20_OWNED_ENUM_MATCH cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R16（GAP-25/GL-11j 批 21）：`match` 表达式（值位置）——String/调用实参/元组/结构体/fn 调用臂/嵌套 match 4 O 级
/// B13-R16（P91/B13 第十六轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 21；match 表达式值位置 4 O 级）**）：
/// `if` 非表达式（E-PARSE-EXPR；记录）；`match` 臂为块 `{ … }` 亦不支持表达式位置（E-PARSE-EXPR；记录）；本轮覆盖值位置的
/// match 表达式（4 O 级、stderr 空；归档 b13r12）：
/// G3 `let s: String = match n { 0=>string_from("aa"), _=>string_from("bbbb") }`；f(0)*10+f(1)→**24**；
/// G7 `string_len(match n { .. })`→**2**；G8 `let t: (i64,i64) = match n { 0=>(1,2), _=>(3,4) }`→t.0*10+t.1→**34**；
/// G9 `let s: S = match n { 0=>S(5,6), _=>S(7,8) }`→s.a*10+s.b→**56**；G10 臂为 fn 调用 `mk(..)`（String）→**4**；
/// G11 嵌套 `match a { 0 => match b { .. } }`→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r13_match_expr_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r12/G3_match_expr_string.man", 24),
        ("b13r12/G7_match_expr_in_call_arg.man", 2),
        ("b13r12/G8_match_expr_tuple.man", 34),
        ("b13r12/G9_match_expr_struct.man", 56),
        ("b13r12/G10_match_expr_fn_call.man", 4),
        ("b13r12/G11_match_expr_nested.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：match 表达式运行值应恒为 {want}"
            );
        }
    }
    println!("B13_BATCH21_MATCH_EXPR cases={} opt_levels=4", cases.len());
}

// ---------------------------------------------------------------- B13-R17（GAP-25/GL-11j 批 22）：Vec/String 变更操作 4 O 级——push/get/set/len、insert/remove、truncate/pop、string_push_str、string_insert/truncate、string_pop/remove
/// B13-R17（P92/B13 第十七轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 22；Vec/String 变更操作 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r13；记录：`string_reverse` 参数需 `&str`（String 实参 E-TYPE-MISMATCH）；丢弃有返回值调用 E-UNUSED-RESULT）：
/// H1 `vec_push`×3 + `vec_set(v,1,20)` + `vec_get(v,1)` + `vec_len`→**50**；H2 `vec_insert(v,1,2)`/`vec_remove(v,0)`→**33**；
/// H3 `vec_truncate(v,2)`/`vec_pop(v)`→**12**；H4 `string_push_str`→len **5**；H5 `string_insert(s,1,'x')`/`string_truncate(s,3)`→**3**；
/// H6 `string_pop`='d'/`string_remove(s,0)`='a' 后 len→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r14_vec_string_ops_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r13/H1_vec_push_get_set_len.man", 50),
        ("b13r13/H2_vec_insert_remove.man", 33),
        ("b13r13/H3_vec_truncate_pop.man", 12),
        ("b13r13/H4_string_push_str_len.man", 5),
        ("b13r13/H5_string_insert_truncate.man", 3),
        ("b13r13/H6_string_pop_remove_len.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Vec/String 变更操作运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH22_VEC_STRING_OPS cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R18（GAP-25/GL-11j 批 23）：print / format 插值 4 O 级——int/bool/&str 插值输出、format 结果 string_eq+len、负数/表达式、format len
/// B13-R18（P93/B13 第十八轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 23；print/format 插值 4 O 级）**）：
/// 4 形状×4 O 级、stderr 空（归档 b13r14；记录：`@{...}` 仅 整数/浮点/`str`/`&str`/`bool`——`@{String}` E-FORMAT-TYPE；
/// 字符串字面量类型 `&str`——`let s: str = "hi"` E-TYPE-MISMATCH）：
/// I1 `print("@{n} @{t} @{s}")`（42/true/"hi"）→ stdout `42 true hi`、exit 0；
/// I2 `format("@{n}/@{t}/@{s}")` == `"7/false/xy"`、string_len→exit **10**；
/// I3 `a=0-5; b=2+3; print("@{a} @{b}")` → stdout `-5 5`、exit 0；
/// I4 `format("v=@{n}!")` == `"v=12345!"`、string_len→exit **8**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r15_print_format_interp_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let run_capture = |path: &std::path::Path, opt: &str| -> (Option<i32>, String) {
        let out = Command::new(lanc())
            .args([opt, "--run"])
            .arg(path)
            .output()
            .expect("跑 lanc --run");
        assert!(
            out.stderr.is_empty(),
            "{} {opt}：stderr 应空：{}",
            path.display(),
            String::from_utf8_lossy(&out.stderr)
        );
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
        )
    };
    // I1：stdout 断言；exit 0
    let i1 = root.join("b13r14/I1_print_int_bool_str.man");
    assert!(i1.is_file(), "归档探针缺失：{}", i1.display());
    for opt in ["-O0", "-O2", "-O3", "-Os"] {
        let (code, stdout) = run_capture(&i1, opt);
        assert_eq!(code, Some(0), "I1 {opt}：exit 应为 0");
        assert_eq!(
            stdout.trim_end(),
            "42 true hi",
            "I1 {opt}：int/bool/&str 插值输出不对"
        );
    }
    // I3：stdout 断言；exit 0
    let i3 = root.join("b13r14/I3_print_neg_and_expr.man");
    assert!(i3.is_file(), "归档探针缺失：{}", i3.display());
    for opt in ["-O0", "-O2", "-O3", "-Os"] {
        let (code, stdout) = run_capture(&i3, opt);
        assert_eq!(code, Some(0), "I3 {opt}：exit 应为 0");
        assert_eq!(
            stdout.trim_end(),
            "-5 5",
            "I3 {opt}：负数/表达式插值输出不对"
        );
    }
    // I2/I4：format 结果经 string_eq_str 断言 + string_len 作为 exit 值
    for (rel, want) in [
        ("b13r14/I2_format_then_check.man", 10),
        ("b13r14/I4_format_len.man", 8),
    ] {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(want),
                "{rel} {opt}：format 校验后 len 应为 {want}"
            );
        }
    }
    println!("B13_BATCH23_PRINT_FORMAT cases=4 opt_levels=4");
}

// ---------------------------------------------------------------- B13-R19（GAP-25/GL-11j 批 24）：for 迭代 / 数组 / 闭包捕获 / 嵌套循环 break-continue / 元组-结构体下标 4 O 级
/// B13-R19（P94/B13 第十九轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 24；for/数组/闭包/嵌套循环 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r15；记录：`for i in 0..5` 循环变量为 **i32**——`acc + i` E-TYPE-MISMATCH，需 `i as i64`；
/// `--run` exit code = 返回值低 8 位——探针值 <256）：
/// J1 `for i in 0..5 { acc = acc + i as i64 }`→**10**；J2 `for x in v { acc = acc + x }`（Vec<i64>）→**12**；
/// J3 `let mut a: [i64;3] = [1,2,3]; a[1]=20`；`a[0]+a[1]*10+a[2]`→**204**；J4 闭包捕获 i64（k=10）`f(3)+f(7)`→**30**；
/// J5 嵌套循环 continue/break 计数→**3**；J6 `struct T { a: i64, b: (i64,i64) }` s.b.0+s.b.1*10+s.a*100→**254**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r16_for_array_closure_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r15/J1_for_range_sum.man", 10),
        ("b13r15/J2_for_vec_sum.man", 12),
        ("b13r15/J3_array_ops.man", 204),
        ("b13r15/J4_closure_capture_i64.man", 30),
        ("b13r15/J5_nested_loop_break_continue.man", 3),
        ("b13r15/J6_tuple_struct_index.man", 254),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：for/数组/闭包/嵌套循环运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH24_FOR_ARRAY_CLOSURE cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R21（GAP-25/GL-11j 批 25）：数值运算 4 O 级——算术优先级、div/mod、位运算/移位、casts、f64 算术、bool 逻辑
/// B13-R21（P95/B13 第二十一轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 25；数值运算 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r16；exit code=返回值低 8 位；值 <256）：
/// N1 `7*6+100-2`→**140**；N2 `100/7`=14、`100%7`=2 → q+r*10→**34**；N3 `(1<<4)|3`=19、`(x&15)^2`=1 → x+y*10→**29**；
/// N4 `30i32 as i64` + `40u32 as i64`→**70**；N5 `1.5*2.0+0.25`=3.25 → `as i64`→**3**；N6 `(5<7)&&(7!=0)` 真、`(5>7)||(5==0)` 假→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r17_numeric_ops_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r16/N1_arith_precedence.man", 140),
        ("b13r16/N2_div_mod.man", 34),
        ("b13r16/N3_bit_ops.man", 29),
        ("b13r16/N4_casts.man", 70),
        ("b13r16/N5_f64_arith.man", 3),
        ("b13r16/N6_bool_logic.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数值运算运行值应恒为 {want}"
            );
        }
    }
    println!("B13_BATCH25_NUMERIC_OPS cases={} opt_levels=4", cases.len());
}

// ---------------------------------------------------------------- B13-R22（GAP-25/GL-11j 批 26）：&str 比较/切片/format 4 O 级——字面量比较、s[1..4] 打印、==、切片 format、变量范围切片、切片比较
/// B13-R22（P96/B13 第二十二轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 26；&str 比较/切片/format 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r17；记录：`string_len` 参数需要 `String`——`&str` 实参 E-TYPE-MISMATCH；`&str` 用 `==`/`s[..]`/`@{t}`/`format` 均可用）：
/// P1 `let s="hello"; if s == "hello" { return 5 }`→**5**；P2 `let t="hello"[1..4]; print("@{t}")`→stdout `ell`、exit **0**；
/// P3 `"abc" == "abc"`→**1**；P4 `let t=s[1..4]; format("@{t}!") == "ell!"`；len→**4**；
/// P5 `i=1usize; j=3usize; let t=s[i..j]; t == "bc"`→**2**；P6 `s[1..4] == "ell"`→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r18_str_slice_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    // P2：stdout 断言（"ell"）；exit 0
    let p2 = root.join("b13r17/P2_str_slice_print.man");
    assert!(p2.is_file(), "归档探针缺失：{}", p2.display());
    for opt in ["-O0", "-O2", "-O3", "-Os"] {
        let out = Command::new(lanc())
            .args([opt, "--run"])
            .arg(&p2)
            .output()
            .expect("跑 lanc --run");
        assert!(
            out.stderr.is_empty(),
            "P2 {opt}：stderr 应空：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.code(), Some(0), "P2 {opt}：exit 应为 0");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim_end(),
            "ell",
            "P2 {opt}：str 切片打印应为 ell"
        );
    }
    let cases: &[(&str, i32)] = &[
        ("b13r17/P1_str_eq_literal.man", 5),
        ("b13r17/P3_str_eq_eq.man", 1),
        ("b13r17/P4_str_slice_format.man", 4),
        ("b13r17/P5_str_slice_var_range.man", 2),
        ("b13r17/P6_str_slice_eq.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：str 比较/切片运行值应恒为 {want}"
            );
        }
    }
    println!("B13_BATCH26_STR_SLICE cases=6 opt_levels=4");
}

// ---------------------------------------------------------------- B13-R23（GAP-25/GL-11j 批 27）：Vec 算法 4 O 级——vec_sort、vec_contains、vec_reverse、vec_position、vec_binary_search
/// B13-R23（P97/B13 第二十三轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 27；Vec 算法 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r18；记录：`vec_extend` 源需 `&[i64]` 切片——`Vec<i64>` 实参 E-TYPE-MISMATCH）：
/// Q1 [3,1,2] `vec_sort`→[1,2,3]；v0+v1*2+v2*3→**14**；Q2 contains(3) 真→**1**；Q3 `vec_reverse`→[3,2,1]；v0+v1*10+v2*100→**123**；
/// Q4 `vec_position(v,1)`→stdout `1`、exit 0；Q5 升序 [1,3,5] `vec_binary_search(v,5)`→stdout `2`、exit 0；Q6 contains(9) 假/contains(7) 真→**5**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r19_vec_algorithms_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    // Q4/Q5：stdout 断言（索引值）
    for (rel, want) in [
        ("b13r18/Q4_vec_position.man", "1"),
        ("b13r18/Q5_vec_binary_search.man", "2"),
    ] {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            let out = Command::new(lanc())
                .args([opt, "--run"])
                .arg(&path)
                .output()
                .expect("跑 lanc --run");
            assert!(
                out.stderr.is_empty(),
                "{rel} {opt}：stderr 应空：{}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(out.status.code(), Some(0), "{rel} {opt}：exit 应为 0");
            assert_eq!(
                String::from_utf8_lossy(&out.stdout).trim_end(),
                want,
                "{rel} {opt}：索引输出应为 {want}"
            );
        }
    }
    let cases: &[(&str, i32)] = &[
        ("b13r18/Q1_vec_sort.man", 14),
        ("b13r18/Q2_vec_contains.man", 1),
        ("b13r18/Q3_vec_reverse.man", 123),
        ("b13r18/Q6_vec_contains_branches.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Vec 算法运行值应恒为 {want}"
            );
        }
    }
    println!("B13_BATCH27_VEC_ALGS cases=6 opt_levels=4");
}

// ---------------------------------------------------------------- B13-R24（GAP-25/GL-11j 批 28）：String 变换 4 O 级——string_replace（&String/字面量/重叠/空 from）、string_reverse、string_eq
/// B13-R24（P98/B13 第二十四轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 28；String 变换 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r19；记录：`string_reverse` 参数需 `&str`（返回 String）；`string_replace` 接受 `&String` 或 `&str` 字面量；`str_eq(&String, "lit")` 可用）：
/// R1 `string_replace(&s,"-","+")`（s="a-b-c"）==`"a+b+c"` len→**5**；R2 `string_replace("banana","na","NA")`==`"baNANA"` len→**6**；
/// R3 `string_reverse("abcde")`==`"edcba"` len→**5**；R4 `string_replace("aaaa","aa","X")`==`"XX"` len→**2**；
/// R5 `string_eq("xy","xy")` 真→**1**；R6 `string_replace(&s,"","Z")`==`"abc"` len→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r20_string_transform_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r19/R1_string_replace_from.man", 5),
        ("b13r19/R2_string_replace_literal.man", 6),
        ("b13r19/R3_string_reverse.man", 5),
        ("b13r19/R4_string_replace_overlap.man", 2),
        ("b13r19/R5_string_eq_strings.man", 1),
        ("b13r19/R6_string_replace_empty_from.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：String 变换运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH28_STRING_TRANSFORM cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R25（GAP-25/GL-11j 批 29）：函数/递归 4 O 级——递归 fact/fib、互递归、早返回 clamp、元组返回、结构体返回
/// B13-R25（P99/B13 第二十五轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 29；函数/递归 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r20）：S1 `fact(5)`→**120**；S2 `fib(10)`（双递归）→**55**；S3 `is_even`/`is_odd` 互递归→**1**；
/// S4 `clamp(-3)+clamp(5)*2+clamp(20)`→**20**；S5 `divmod(23,5)` 返回 `(4,3)`；t.0+t.1*10→**34**；S6 `make(3)`→`S(3,6)`；s.a+s.b*10→**63**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r21_recursion_functions_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r20/S1_recursion_fact.man", 120),
        ("b13r20/S2_recursion_fib.man", 55),
        ("b13r20/S3_mutual_recursion.man", 1),
        ("b13r20/S4_early_return_clamp.man", 20),
        ("b13r20/S5_tuple_return_divmod.man", 34),
        ("b13r20/S6_struct_return_helper.man", 63),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：函数/递归运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH29_RECURSION_FUNCTIONS cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R26（GAP-25/GL-11j 批 30）：结构体/字段变更 4 O 级——嵌套字段赋值、&mut 参数写、Vec<struct>、数组结构体字段、Box 字段写、三元组读取
/// B13-R26（P100/B13 第二十六轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 30；结构体/字段变更 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r21；exit code=返回值低 8 位）：T1 `p.a=4; p.inner.x=5; p.inner.y=6`；`a+x*10+y`→**60**；
/// T2 `setp(&mut p)` 内 `p.a=9`；`p.a+p.inner.x`→**11**；T3 `Vec<P>` `vec_get(v,1)` → `4+5*10+6`→**60**；
/// T4 `[In;2]`；`a[1].x=9`；`a[0].x+a[1].x*10+a[1].y`→**95**；T5 `Box<In>`；`b.x=7`；`b.x+b.y*10`→**27**；
/// T6 `(1,2,3)`；`t.0+t.1*10+t.2*100`=321→exit **65**（低 8 位）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r22_struct_field_mutation_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r21/T1_nested_struct_field_assign.man", 60),
        ("b13r21/T2_mut_ref_param_write.man", 11),
        ("b13r21/T3_vec_struct_field.man", 60),
        ("b13r21/T4_array_struct_mut.man", 95),
        ("b13r21/T5_box_struct_field_write.man", 27),
        ("b13r21/T6_tuple_field_read.man", 65),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：结构体/字段变更运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH30_STRUCT_FIELD cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R27（GAP-25/GL-11j 批 31）：闭包捕获/参数/循环调用 + for 遍历 Vec<struct> 4 O 级
/// B13-R27（P101/B13 第二十七轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 31；闭包/for-struct 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r22）：U1 闭包捕获 String→**5**；U2 闭包 String 参数→**4**；U3 `while i<3 { acc += f(i) }`（f=x*2）→**6**；
/// U4 闭包捕获 `P(3,4)`；`p.a+p.b*10`→**43**；U5 `for p in v`（`Vec<P>` 两元素）；`acc += p.a+p.b`→**10**；U6 闭包两参数 `a*10+b`→**25**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r23_closures_for_struct_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r22/U1_closure_capture_string.man", 5),
        ("b13r22/U2_closure_string_param.man", 4),
        ("b13r22/U3_closure_called_in_loop.man", 6),
        ("b13r22/U4_closure_capture_struct_field.man", 43),
        ("b13r22/U5_for_vec_struct_fields.man", 10),
        ("b13r22/U6_closure_two_args.man", 25),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：闭包/for-struct 运行值应恒为 {want}"
            );
        }
    }
    println!("B13_BATCH31_CLOSURES cases={} opt_levels=4", cases.len());
}

// ---------------------------------------------------------------- B13-R28（GAP-25/GL-11j 批 32）：循环/数组 4 O 级——for break/continue、for 遍历数组、嵌套数组索引、while 求和、数组逆序循环、loop break
/// B13-R28（P102/B13 第二十八轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 32；循环/数组 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r23；exit code=返回值低 8 位）：W1 `for i in 0..6 { if i==4 { break }; if i==2 { continue }; acc += i as i64 }`→**4**；
/// W2 `for x in a`（`[i64;4]` [1,2,3,4]）→**10**；W3 `[[i64;2];2]`；a[0][0]+a[1][0]*10+a[1][1]→**35**；W4 `while i<5` 求和→**10**；
/// W5 逆序拼数 `a[3-i]`=4321→exit **225**；W6 `loop { i+=1; if i>3 { break }; acc += i }`→**6**。
/// 记录（非本轮 batch）：`Vec<String>` 的 `vec_get`/`for x in v` → E-UNSUPPORTED（非 Copy 元素双 free 风险；已知 v1 边界；`vec_truncate` 可）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r24_loops_arrays_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r23/W1_for_break_continue.man", 4),
        ("b13r23/W2_for_array_sum.man", 10),
        ("b13r23/W3_nested_array_index.man", 35),
        ("b13r23/W4_while_sum.man", 10),
        ("b13r23/W5_array_reverse_loop.man", 225),
        ("b13r23/W6_loop_break.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：循环/数组运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH32_LOOPS_ARRAYS cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R29（GAP-25/GL-11j 批 33）：Vec<&str> 排序/contains/for 等值、Vec<(i64,i64)>、vec_extend 切片源、Vec<&str> truncate+reverse 4 O 级
/// B13-R29（P103/B13 第二十九轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 33；Vec<&str>/tuple/extend 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r24；记录：`string_len` 需 String——`&str` E-TYPE-MISMATCH；`&str` 等值用 `==`；`Vec<&str>` 的 vec_get/for 可（Copy 元素），对照 B13-R28 记录 `Vec<String>` → E-UNSUPPORTED）：
/// X1 `Vec<&str>` ["bb","aa","cc"] `vec_sort`→a=="aa"、b=="bb"→**1**；X2 `vec_contains`→**1**；X3 `for s in v` 等值计数（aa/bbb/c→1/10/100）→**111**；
/// X4 `Vec<(i64,i64)>`；`vec_get(v,1)`=(3,4)；t.0*10+t.1→**34**；X5 `vec_extend(a,&b)`（b:[i64;2]）→len 3；a[1]+a[2]→**5**；X6 `Vec<&str>` truncate(2)+reverse；v[0]=="bb"→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r25_vec_str_tuple_extend_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r24/X1_vec_str_sort.man", 1),
        ("b13r24/X2_vec_str_contains.man", 1),
        ("b13r24/X3_vec_str_for_eq.man", 111),
        ("b13r24/X4_vec_tuple_copy.man", 34),
        ("b13r24/X5_vec_extend_slice.man", 5),
        ("b13r24/X6_vec_str_truncate_reverse.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Vec<&str>/tuple/extend 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH33_VEC_STR_TUPLE cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R30（GAP-25/GL-11j 批 34）：&[struct] 切片、vec_extend struct、Vec<struct> truncate+reverse、while+vec_get、&mut Vec 参数、enum 元组载荷 match 4 O 级
/// B13-R30（P104/B13 第三十轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 34；切片/Vec<struct>/enum 载荷 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r25；exit code=返回值低 8 位）：Y1 `&[In]` 切片 `for p in ps { acc += p.x }`→**4**；
/// Y2 `vec_extend(a,&b)`（b:[In;2]）→len3；a[2].x*10+a[2].y→**56**；Y3 `Vec<In>` truncate(2)+reverse；v[0]=(3,4)→**34**；
/// Y4 `while i<vec_len(v) { let p:In=vec_get(v,i); acc+=p.x+p.y; i+=1 }`→**10**；Y5 `fn push2(v:&mut Vec<i64>)`→1+2→**3**；
/// Y6 `enum E { N(i64), S(i64,i64), Z }` match→40+300+7=347→exit **91**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r26_slices_vec_struct_enum_payload_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r25/Y1_slice_struct_param.man", 4),
        ("b13r25/Y2_vec_extend_structs.man", 56),
        ("b13r25/Y3_vec_struct_truncate_reverse.man", 34),
        ("b13r25/Y4_while_vec_get.man", 10),
        ("b13r25/Y5_fn_mut_vec_param.man", 3),
        ("b13r25/Y6_enum_tuple_payload_match.man", 91),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：切片/Vec<struct>/enum 载荷运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH34_SLICES_VEC_STRUCT cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R31（GAP-25/GL-11j 批 35）：while+match enum、嵌套 match、字面量 match、str 条件链、format 浮点/bool/int、match on str== 4 O 级
/// B13-R31（P105/B13 第三十一轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 35；match/enum/format 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r26；记录：`print` 参数须带 `@` 的格式字面量——`print("x")` E-FORMAT-MISUSE；`@{String}` E-FORMAT-TYPE；`@{1.5}` 字面量浮点 E-FORMAT-TYPE、浮点/bool/int 变量可）：
/// Z1 `while i<4 { let e:E = match i%2 { 0=>E::A(i), _=>E::B(i) }; acc += match e {...}; i+=1 }`→**28**；Z2 嵌套 match→**10**；
/// Z3 字面量 match f(1)+f(2)+f(3)+f(7)→**165**；Z4 str 条件链→**1**；Z5 `format("@{x} @{b} @{n}")`=="1.5 true 7" len→**10**；Z6 match on s=="yes"→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r27_match_enum_format_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r26/Z1_while_match_enum.man", 28),
        ("b13r26/Z2_nested_match.man", 10),
        ("b13r26/Z3_literal_match.man", 165),
        ("b13r26/Z4_str_cond_chain.man", 1),
        ("b13r26/Z5_format_float_bool.man", 10),
        ("b13r26/Z6_match_on_string_eq.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：match/enum/format 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH35_MATCH_ENUM_FORMAT cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R32（GAP-25/GL-11j 批 36）：let 元组解构 4 O 级——直接解构、函数返回元组、嵌套解构、if 分支赋元组、通配解构、while 内解构
/// B13-R32（P106/B13 第三十二轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 36；`let` 元组解构 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r27；exit code=返回值低 8 位）：D1 `let (x,y)=(5,6)`；x*10+y→**56**；D2 `fn pair()` 元组；`let (a,b)=pair()`→**34**；
/// D3 嵌套 `let ((a,b),c)=((1,2),3)`；a*100+b*10+c→**123**；D4 `if c { t=(1,2) } else { t=(3,4) }`；解构 t→**12**；D5 `let (a,_)=(7,8)`→**7**；
/// D6 `while i<2 { let (a,b)=(i,i+1); acc += a*10+b; i+=1 }`→**13**。
/// 记录（v1 语法边界；E-PARSE-*；不写成已支持）：match 不支持元组/结构体模式；match 块 arm 语句位 E-PARSE-EXPR；结构体解构 let E-PARSE-EXPR；match 字符串字面量模式 E-PARSE-TOKEN。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r28_tuple_destructure_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r27/D1_let_tuple_destructure.man", 56),
        ("b13r27/D2_tuple_destructure_from_fn.man", 34),
        ("b13r27/D3_nested_tuple_destructure.man", 123),
        ("b13r27/D4_if_assign_tuple.man", 12),
        ("b13r27/D5_tuple_destructure_wildcard.man", 7),
        ("b13r27/D6_while_tuple_destructure.man", 13),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：let 元组解构运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH36_TUPLE_DESTRUCTURE cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R33（GAP-25/GL-11j 批 37）：控制流 4 O 级——函数调用作条件、早返回分级、while 内嵌套 if、for 内早返回、while+continue、布尔取反
/// B13-R33（P107/B13 第三十三轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 37；控制流 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r28；记录：if/else-if/else 各分支均 return 仍 E-MISSING-RETURN（需尾部 return）；`for i in 0..10` 循环变量为 i32；`!(a==b)` 可用）：
/// E1 `if inc(1)==2 && inc(3)==4`→**1**；E2 grade(50)=1、grade(70)=2、grade(90)=3；1+20+300→**65**；E3 while 内嵌套 if→**16**；
/// E4 for 内早返回；find(4)→**8**；E5 `while i<6 { i+=1; if i%2==1 { continue }; acc+=i }`→**12**；E6 `(a<b) && !(a==b)`→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r29_control_flow_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r28/E1_fn_calls_in_cond.man", 1),
        ("b13r28/E2_else_if_chain.man", 65),
        ("b13r28/E3_nested_if_in_while.man", 16),
        ("b13r28/E4_early_return_in_for.man", 8),
        ("b13r28/E5_while_continue.man", 12),
        ("b13r28/E6_bool_negation.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：控制流运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH37_CONTROL_FLOW cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R34（GAP-25/GL-11j 批 38）：Vec 变更循环 4 O 级——push 循环+求和、pop 循环、vec_set、循环 insert(0)、remove 循环、for &str 分发
/// B13-R34（P108/B13 第三十四轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 38；Vec 变更循环 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r29；exit code=返回值低 8 位）：P1 `while i<5 { vec_push(v, i*i) }` + 索引求和→**30**；
/// P2 push 1,2,3；`while vec_len(v)>0 { x=vec_pop(v); acc=acc*10+x }`=321→exit **65**；P3 `vec_set(v,1,9)`；1+9→**10**；
/// P4 `while i<3 { vec_insert(v,0,i as i64) }`→[2,1,0]→**210**；P5 `while vec_len(v)>0 { x=vec_remove(v,0); acc+=x }`（4+5+6）→**15**；
/// P6 `for s in v`（Vec<&str>）；add→+10、sub→+1；add,sub,add→**21**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r30_vec_mutation_loops_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r29/P1_push_loop_sum.man", 30),
        ("b13r29/P2_pop_loop.man", 65),
        ("b13r29/P3_vec_set.man", 10),
        ("b13r29/P4_insert_loop.man", 210),
        ("b13r29/P5_remove_loop_sum.man", 15),
        ("b13r29/P6_for_str_switch.man", 21),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Vec 变更循环运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH38_VEC_MUTATION_LOOPS cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R35（GAP-25/GL-11j 批 39）：Vec<&str> 排序后二分/position、String push 循环、Vec<i64> 二分索引和、replace+push 链、reverse 后 position 4 O 级
/// B13-R35（P109/B13 第三十五轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 39；搜索/String 链 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r30；exit code=返回值低 8 位）：Q1 `Vec<&str>` ["pear","apple","kiwi"] sort；`vec_binary_search(v,"pear")`→**2**；
/// Q2 未排序 `vec_position(v,"kiwi")`→**2**；Q3 `while i<3 { string_push_str(s,"ab") }`；len→**6**；
/// Q4 `Vec<i64>` [40,10,30,20] sort；bs(20)=1、bs(40)=3；1+3→**4**；Q5 `string_replace(&s,"-","+")`→"a+b"；push "!"=="a+b!"；len→**4**；
/// Q6 [1,2,3,4] reverse；`vec_position(v,2)`→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r31_vec_str_search_string_chains_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r30/Q1_vec_str_binary_search.man", 2),
        ("b13r30/Q2_vec_str_position.man", 2),
        ("b13r30/Q3_string_push_loop.man", 6),
        ("b13r30/Q4_vec_binary_search_sum.man", 4),
        ("b13r30/Q5_replace_push_chain.man", 4),
        ("b13r30/Q6_vec_i64_reverse_then_search.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：搜索/String 链运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH39_SEARCH_STRING_CHAINS cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B13-R36（GAP-25/GL-11j 批 40）：综合程序 4 O 级——排序+二分+求和、Vec<struct> 乘积和、String replace+reverse、enum+match 循环、闭包平方 for、Box 结构体循环
/// B13-R36（P110/B13 第三十六轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 40；综合程序 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b13r31；exit code=返回值低 8 位）：Z1 [5,3,1,4,2] sort；bs(4)=3；索引和 15；3*10+15→**45**；
/// Z2 `Vec<P>` (1,2),(3,4),(5,6)；for p in v；∑p.a*p.b→**44**；Z3 replace("-","+")→"a+b+c"；reverse→"c+b+a"；len→**5**；
/// Z4 while i<4：match i%2 造 E；match E 累加 0+11+4+13→**28**；Z5 闭包 f(x)=x*x；for i in 0..4；0+1+4+9→**14**；
/// Z6 `Box<P>` 循环改 a+=1,b+=2；累加 a*10+b：24+36+48→**108**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b13_r32_integrated_programs_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b13r31/Z1_sort_search_sum.man", 45),
        ("b13r31/Z2_vec_struct_product_sum.man", 44),
        ("b13r31/Z3_string_pipeline.man", 5),
        ("b13r31/Z4_enum_loop_pipeline.man", 28),
        ("b13r31/Z5_closure_squares_for.man", 14),
        ("b13r31/Z6_box_struct_loop.man", 108),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：综合程序运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B13_BATCH40_INTEGRATED_PROGRAMS cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B14-R1（GAP-25/GL-11j 批 41）：HashMap<i64,i64> 基础操作 4 O 级——insert/get/覆盖、contains/len、remove、get_or_insert、entries for 解构、clear+复插
/// B14-R1（B14 首轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 41；HashMap<i64,i64> 4 O 级）**）：
/// 6 形状×4 O 级、stderr 空（归档 b14r1；exit code=返回值低 8 位）：M1 insert(1,10),(2,20),insert(1,11)；get(1)*10+get(2)→**130**；
/// M2 3 键；len=3；contains(2) 真；contains(9) 假→**31**；M3 remove(1) 真、remove(9) 假；len*10+get(2)→**30**；
/// M4 get_or_insert(5,50)=50；get_or_insert(5,999)=50（不覆盖）；len=1；a+b+len*100→**200**；
/// M5 `for (k,v) in hashmap_entries(m)`；acc+=k*10+v（(1,10),(2,20)）→**60**；M6 insert(3,30)；clear；len=0；insert(7,70)；len*100+get(7)→**170**。
/// 记录：HashMap 仅 i64 键/值（非 i64 E-UNSUPPORTED；B18/B19 值聚合 N/A）；`hashmap_get` 缺键=有定义失败/panic（本批不取缺键）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B14 非 B12/B11/B10/B9；不预判 v57。
#[test]
fn b14_r1_hashmap_ops_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b14r1/M1_insert_get_overwrite.man", 130),
        ("b14r1/M2_contains_len.man", 31),
        ("b14r1/M3_remove_len_get.man", 30),
        ("b14r1/M4_get_or_insert.man", 200),
        ("b14r1/M5_entries_for.man", 60),
        ("b14r1/M6_clear_reinsert.man", 170),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：HashMap 运行值应恒为 {want}"
            );
        }
    }
    println!("B14_BATCH41_HASHMAP_OPS cases={} opt_levels=4", cases.len());
}

// ---------------------------------------------------------------- B14-R2（GAP-25/GL-11j 批 42）：HashMap 进阶 4 O 级——keys/values 求和、struct 持有、返回/按值传参、200 键增长、try_reserve/reserve、循环内 Drop、负/大键
/// B14-R2（B14 第二轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 42；HashMap 进阶 4 O 级）**）：
/// 7 形状×4 O 级、stderr 空（归档 b14r2；exit code=返回值低 8 位）：K1 keys 和 6 + values 和 60→**66**；
/// K2 `Holder(hashmap_new())`；insert(h.m,7,70),(1,5)；get(7)+get(1)→**75**；K3 `take(make())`（返回/按值传参 HashMap）→**70**；
/// K4 while i<200 insert(i,i*2)；len=200；get(100)→**200**；K5 `hashmap_try_reserve(m,4)` 真；reserve(16)；insert 5,6；50+60→**110**；
/// K6 while i<3 { let mut m=hashmap_new(); insert(i,i*10); acc+=get }→**30**（自动 Drop）；K7 负键 -5、大键 1000000000；55+7→**62**。
/// 记录（v1 语法边界）：结构体命名域字面量 `Holder { m: ... }` 表达式位 → E-PARSE-EXPR；位置式 `Holder(hashmap_new())` 可。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b14_r2_hashmap_advanced_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b14r2/K1_keys_values_sum.man", 66),
        ("b14r2/K2_struct_field_hashmap.man", 75),
        ("b14r2/K3_return_pass_hashmap.man", 70),
        ("b14r2/K4_growth_200_keys.man", 200),
        ("b14r2/K5_try_reserve_get.man", 110),
        ("b14r2/K6_hashmap_loop_drop.man", 30),
        ("b14r2/K7_negative_large_keys.man", 62),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：HashMap 进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B14_BATCH42_HASHMAP_ADVANCED cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B14-R3（GAP-25/GL-11j 批 43）：HashMap 综合/边界 4 O 级——entries 乘积和、with_capacity/capacity、remove 全部+复插、覆盖 len、clear 保留容量、entries==len、get_or_insert after remove
/// B14-R3（B14 第三轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 43；HashMap 综合/边界 4 O 级）**）：
/// 7 形状×4 O 级、stderr 空（归档 b14r3；exit code=返回值低 8 位）：N1 `for (k,v) in hashmap_entries(m)`；acc+=k*v（(1,2),(3,4),(5,6)）→**44**；
/// N2 `hashmap_with_capacity(10)`；len 0；capacity>=10；插 10 键 len 10→**4**；N3 insert 1,2,3；逐个 remove；len 0；insert(9,90)；len 1；get(9)→**90**；
/// N4 insert(1,1),(1,2),(1,3)；len 1；get(1)*10+len→**31**；N5 with_capacity(8)；insert 2；c1；clear；c2==c1；len 0→**7**；
/// N6 4 键；`vec_len(hashmap_entries(m))*10+hashmap_len(m)`→**44**；N7 get_or_insert(2,20)；remove(2)；get_or_insert(2,200)→**200**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b14_r3_hashmap_combined_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b14r3/N1_entries_product_sum.man", 44),
        ("b14r3/N2_with_capacity.man", 4),
        ("b14r3/N3_remove_all_reinsert.man", 90),
        ("b14r3/N4_overwrite_len.man", 31),
        ("b14r3/N5_clear_capacity_kept.man", 7),
        ("b14r3/N6_entries_len_consistency.man", 44),
        ("b14r3/N7_get_or_insert_after_remove.man", 200),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：HashMap 综合/边界运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B14_BATCH43_HASHMAP_COMBINED cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B14-R4（GAP-25/GL-11j 批 44）：HashMap 收尾/边界 4 O 级——remove 部分后 entries、增长后 remove、多表并置、enum 载荷 HashMap、循环 get_or_insert、覆盖后 entries、remove 后 keys/values
/// B14-R4（B14 第四轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 44；HashMap 收尾/边界 4 O 级）**）：
/// 7 形状×4 O 级、stderr 空（归档 b14r4；exit code=返回值低 8 位）：P1 remove(2) 后 entries 和 k*10+v→**160**；
/// P2 100 键 remove 偶数→len 50；entries 值 sum/10→**250**；P3 两表并置 get(a,2)+get(b,2)+len(a)+len(b)→**59**；
/// P4 `enum E { A(HashMap<i64,i64>), B(i64) }`；E::A(m)；match 表达式臂 get(t,1)→**10**（**match 块臂 `=> { ... }` 仍 E-PARSE-EXPR**）；
/// P6 while i<10 get_or_insert(m,i,i*3)；acc→**135**；P7 insert(1,10),(2,20),insert(1,100)；entries 值和→**120**；P8 remove(2) 后 keys 和 4 + values 和 40→**44**。
/// 记录：`for (k,v) in entries` 中 `k` 未使用 → W-UNUSED-VARIABLE（用 `k * 0i64` 消除）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b14_r4_hashmap_boundary_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b14r4/P1_remove_partial_entries.man", 160),
        ("b14r4/P2_growth_then_remove.man", 250),
        ("b14r4/P3_multi_tables.man", 59),
        ("b14r4/P4_enum_payload_hashmap.man", 10),
        ("b14r4/P6_loop_get_or_insert.man", 135),
        ("b14r4/P7_entries_after_overwrite.man", 120),
        ("b14r4/P8_keys_values_after_remove.man", 44),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：HashMap 收尾/边界运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B14_BATCH44_HASHMAP_BOUNDARY cases={} opt_levels=4",
        cases.len()
    );
}

// ---------------------------------------------------------------- B14-R8（GAP-25/GL-11j 批 45）：原子内建 4 O 级运行值——load/store seq_cst、fetch_add ×2、xchg、cmpxchg 成功/失败、u32 fetch_add、release→acquire、fetch_add acq_rel
/// B14-R8（B14 第八轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 45；原子内建 4 O 级；GL-04c M1 基线）**）：
/// 7 形状×4 O 级、stderr 空（归档 b14r8；全部 unsafe + static mut AtomicU64/AtomicU32；exit=返回值低 8 位）：
/// A1 store_u64(42,4)；load_u64(4)→**42**；A2 store(10,4)；fetch_add(5,4) 两次→10,15；x+y→**25**；
/// A3 store(7,4)；xchg(9,4)→7；load→9；old+now→**16**；A4 L32=0；cmpxchg(L,0,1,3)→0；再次→1；o1+o2*10→**10**；
/// A5 store_u32(5,0)；fetch_add(3,0)→5；load→8；old+now→**13**；A6 store_u64(77,2=release)；load_u64(1=acquire)→**77**；
/// A7 store(1,2)；fetch_add(2,3=acq_rel)→1；load(1)→3；old+now→**4**。
/// 记录：order 0=relaxed/monotonic、1=acquire、2=release、3=acq_rel、4=seq_cst；cmpxchg 返回旧值；static mut 访问需 unsafe。
///
/// 不写成已验证/通用安全/多核；不新开 IR/P0 族；IR-83 保持 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b14_r8_atomics_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b14r8/A1_store_load_seqcst.man", 42),
        ("b14r8/A2_fetch_add_twice.man", 25),
        ("b14r8/A3_xchg.man", 16),
        ("b14r8/A4_cmpxchg_success_then_fail.man", 10),
        ("b14r8/A5_u32_fetch_add.man", 13),
        ("b14r8/A6_release_acquire_pair.man", 77),
        ("b14r8/A7_fetch_add_acqrel.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：原子内建运行值应恒为 {want}"
            );
        }
    }
    println!("B14_BATCH45_ATOMICS cases={} opt_levels=4", cases.len());
}

// ---------------------------------------------------------------- B14-R12（GAP-25/GL-11j 批 46）：数值转换 4 O 级——i64↔f64、f64 截断、负数截断、i32 符号扩展、u32 零扩展、char→i64、i64→u8 截断
/// B14-R12（B14 第十二轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 46；数值转换 4 O 级）**）：
/// 7 形状×4 O 级、stderr 空（归档 b14r12；exit code=返回值低 8 位）：
/// C1 i64 7→f64→i64→**7**；C2 f64 3.9→i64（截断）→**3**；C3 f64 -2.9→i64→+10→**8**；
/// C4 i32 -5→i64（符号扩展）→+10→**5**；C5 u32 4000000000→i64（零扩展）/1e9→**4**；
/// C6 char 'A'→i64→-55→**10**；C9 i64 300→u8（截断）→i64→**44**。
/// 记录：`as` 显式转换；f64→i64 向零截断；i32→i64 符号扩展；u32→i64 零扩展；i64→u8 低位截断；char→整数值。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b14_r12_casts_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b14r12/C1_i64_f64_i64.man", 7),
        ("b14r12/C2_f64_trunc.man", 3),
        ("b14r12/C3_neg_float_cast.man", 8),
        ("b14r12/C4_i32_sign_extend.man", 5),
        ("b14r12/C5_u32_zero_extend.man", 4),
        ("b14r12/C6_char_to_i64.man", 10),
        ("b14r12/C9_u8_trunc.man", 44),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数值转换运行值应恒为 {want}"
            );
        }
    }
    println!("B14_BATCH46_CASTS cases={} opt_levels=4", cases.len());
}

// ---------------------------------------------------------------- B14-R13（GAP-25/GL-11j 批 47）：Box<T> 4 O 级——box_new/box_take（i64/u64/struct/嵌套/struct 字段/Box<Vec>/循环内自动 drop）
/// B14-R13（B14 第十三轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 47；Box<T> 4 O 级）**）：
/// 7 形状×4 O 级、stderr 空（归档 b14r13；exit code=返回值低 8 位）：B1→**7**；B2→**12**；B3→**7**；
/// B4 嵌套 Box<Box<i64>>→**9**；B5 Hold { b: Box<i64> } 字段→**5**；B6 Box<Vec<i64>>（[4,6]→len*10+get(1)）→**26**；
/// B7 while 循环内 box_new/box_take 自动 drop→**3**。
/// 记录：Box<T> 支持标量/结构体/嵌套 Box/Vec；Hold(box_new(5i64)) 位置式构造；box_take(h.b) 取字段。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b14_r13_box_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b14r13/B1_box_take_i64.man", 7),
        ("b14r13/B2_box_u64.man", 12),
        ("b14r13/B3_box_struct.man", 7),
        ("b14r13/B4_nested_box.man", 9),
        ("b14r13/B5_struct_box_field.man", 5),
        ("b14r13/B6_box_vec.man", 26),
        ("b14r13/B7_box_auto_drop.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Box 运行值应恒为 {want}"
            );
        }
    }
    println!("B14_BATCH47_BOX cases={} opt_levels=4", cases.len());
}

// ---------------------------------------------------------------- B14-R21（GAP-25/GL-11j 批 48）：数组 `[T; N]` 4 O 级——字面量/下标赋值/while usize 下标/嵌套数组/结构体数组/`[v; N]`/for + `i as usize`
/// B14-R21（B14 第二十一轮；**GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 48；数组 4 O 级）**）：
/// 7 形状×4 O 级、stderr 空（归档 b14r21；exit code=返回值低 8 位）：
/// A1 `[3,4,5]` 求和→**12**；A2 `[1,2,3]` a[1]=9 → a[1]+a[2]→**12**；A3 `[1,2,3,4]` while usize 下标求和→**10**；
/// A4 `[[1,2],[3,4]]` → m[0][1]+m[1][0]→**5**；A5 结构体数组 `[Pt(1,2),Pt(3,4)]` → ps[0].x+ps[1].y→**5**；
/// A6 `[7i64; 4]` → a[0]+a[3]→**14**；A7 `[10,20,30]` for i in 0..3：a[i as usize] 求和→**60**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b14_r21_array_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b14r21/A1_array_literal_index.man", 12),
        ("b14r21/A2_array_assign.man", 12),
        ("b14r21/A3_array_loop.man", 10),
        ("b14r21/A4_array_nested.man", 5),
        ("b14r21/A5_array_of_structs.man", 5),
        ("b14r21/A6_array_repeat.man", 14),
        ("b14r21/A7_array_sum_via_for.man", 60),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数组运行值应恒为 {want}"
            );
        }
    }
    println!("B14_BATCH48_ARRAY cases={} opt_levels=4", cases.len());
}

/// B14-R35（B14 第三十五轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 49；位运算与移位 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b14r35；exit code=返回值低 8 位）：
/// B1 `(0xF0 & 0x3C) | (0xF0 ^ 0x3C)` → **252**；B2 `1u64 << 5` + 3 → **35**；B3 `(0x1234u64 >> 4) & 0xFF` → **35**；
/// B4 `(-16i64) >> 2` = -4 → b*b → **16**；B5 `((0xFF00FF00u32 >> 8) & 0xF) + 1` → **16**；B6 flags=10、(flags & 2)!=0 → **7**；
/// B7 `((1u64 << 40) >> 33) >> 5` + 64 → **68**；B8 `-1i64 & 0xFF` → **255**（补码）；B9 XOR 交换 a=3,b=5 → 5*10+3 → **53**。
/// 注：移位/位运算需 `#[panic_handler]`（移位越界检查）；`wrapping_add/sub/mul` 方法不存在（未实现，记录）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b14_r35_bitwise_shift_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b14r35/B1_and_or_xor.man", 252),
        ("b14r35/B2_shl.man", 35),
        ("b14r35/B3_shr.man", 35),
        ("b14r35/B4_i64_neg_shift.man", 16),
        ("b14r35/B5_u32_mask.man", 16),
        ("b14r35/B6_if_bit.man", 7),
        ("b14r35/B7_shift_chain.man", 68),
        ("b14r35/B8_i64_neg_and.man", 255),
        ("b14r35/B9_xor_swap.man", 53),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：位运算/移位运行值应恒为 {want}"
            );
        }
    }
    println!("B14_BATCH49_BITWISE cases={} opt_levels=4", cases.len());
}

/// B14-R36（B14 第三十六轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 50；impl 方法/trait 静态与 dyn 分派 4 O 级））：
/// 8 形状×4 O 级、stderr 空（归档 b14r36；exit code=返回值低 8 位）：
/// M1 `P(3,2).add(4)`→**7**；M2 `p.add_to(5)`→p.x=**8**；M3 `P(10,0).consume(5)`→**15**；M4 `P::make(3)`→x+y=**9**；
/// M5 `p.mix(2)`+p.y→**8**；M6 `(&p as &dyn T).mix(3)`→**9**；M7 `apply(&p as &dyn T, 4)`→**12**；M8 `P::make(2).add(3)`→**5**。
/// 记录：`&dyn T` 须显式 `as &dyn T`（隐式 `&p` → E-TYPE-MISMATCH）；首个 impl/trait/dyn 4 O 级批（此前 P36 探针无 impl/trait 形状）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b14_r36_impl_trait_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b14r36/M1_method_read.man", 7),
        ("b14r36/M2_method_mut.man", 8),
        ("b14r36/M3_method_consume.man", 15),
        ("b14r36/M4_assoc_fn.man", 9),
        ("b14r36/M5_trait_static.man", 8),
        ("b14r36/M6_dyn_dispatch.man", 9),
        ("b14r36/M7_dyn_param.man", 12),
        ("b14r36/M8_chained.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：impl/trait 运行值应恒为 {want}"
            );
        }
    }
    println!("B14_BATCH50_IMPL_TRAIT cases={} opt_levels=4", cases.len());
}

/// B14-R38（B14 第三十八轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 51；整数宽度与符号语义 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b14r38；exit code=返回值低 8 位）：
/// W1 30000i32*20000i32→as i64/10000000→**60**；W2 -7i32/2=-3、-7%2=-1→q*10+r=-31→低 8 位 **225**；
/// W3 4000000000u32/1000000=4000→(4000-3900)&0xFF→**100**；W4 300u32 as u8→**44**；W5 -100i32 as i8→+200→**100**；
/// W6 123456789012u64/1000000000→**123**；W7 -1i32 as u32→>4000000000→**8**；W8 (-8i32)>>1=-4→+10→**6**；W9 9876543210i64%1000→**210**。
/// 记录：`-9223372036854775808i64` 字面量 E-LIT-RANGE（i64::MIN 写不出；未改）；`wrapping_*` 未实现；溢出/除零 panic 路径未测。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b14_r38_int_width_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b14r38/W1_i32_mul.man", 60),
        ("b14r38/W2_i32_neg_div_mod.man", 225),
        ("b14r38/W3_u32_div.man", 100),
        ("b14r38/W4_u8_trunc.man", 44),
        ("b14r38/W5_i8_cast.man", 100),
        ("b14r38/W6_u64_div.man", 123),
        ("b14r38/W7_u32_cast_neg.man", 8),
        ("b14r38/W8_i32_sign_shift.man", 6),
        ("b14r38/W9_i64_large_mod.man", 210),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：整数宽度/符号运行值应恒为 {want}"
            );
        }
    }
    println!("B14_BATCH51_INT_WIDTH cases={} opt_levels=4", cases.len());
}

/// B14-R39（B14 第三十九轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 52；enum/Option/Result + match 4 O 级））：
/// 10 形状×4 O 级、stderr 空（归档 b14r39；exit code=返回值低 8 位）：
/// E1 Option Some(5)→x+2→**7**；E2 None→**9**；E3 Result::Ok(3)→**3**；E4 Option<Option<i64>> Some(Some(4))→**4**；
/// E5 Color::Blue(4)→n+3→**7**；E6 Holder(Color::Green)→**20**；E7 [Red,Green,Blue(1)] cs[2]→1+3→**4**；
/// E8 match 3i64 {1=>10,2=>20,_=>30}→**30**；E9 choose(5)→Blue(5)→v+2→**7**；E10 pick(4)→Some(5)→**5**。
/// 记录：嵌套 Option 需类型注解（E-INFER-AMBIGUOUS）；match guards（`n if …`）不支持（E-PARSE-TOKEN）；整数 match 绑定模式不支持；`_` 通配可。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b14_r39_enum_match_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b14r39/E1_option_some.man", 7),
        ("b14r39/E2_option_none.man", 9),
        ("b14r39/E3_result_ok.man", 3),
        ("b14r39/E4_nested_option.man", 4),
        ("b14r39/E5_user_enum.man", 7),
        ("b14r39/E6_enum_in_struct.man", 20),
        ("b14r39/E7_enum_array.man", 4),
        ("b14r39/E8_match_wild.man", 30),
        ("b14r39/E9_enum_fn.man", 7),
        ("b14r39/E10_fn_return_option.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：enum/match 运行值应恒为 {want}"
            );
        }
    }
    println!("B14_BATCH52_ENUM_MATCH cases={} opt_levels=4", cases.len());
}

/// B15-R2（B15 第二轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 53；嵌套容器 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r2；exit code=返回值低 8 位）：
/// N2 Vec<Option<i64>> for+match→**7**；N3 Vec<Pt> for→**14**；N4 [Vec<i64>;2]→**5**；N5 Vec<(i64,i64)> for→**14**；
/// N8 Vec<Option<Pt>>→**14**；N9 Option<Vec<i64>>→**5**；N11 Vec<Pt> vec_get 索引→**7**；N12 [Option<i64>;3] for→**7**；N13 Vec<Option<i64>> while+vec_get→**7**。
/// 记录（不支持）：Vec<Vec<i64>> vec_get（owned 非 Copy）；for 遇 Vec<Vec<…>>；HashMap<i64,Vec<i64>>（第一刀仅 i64/i64）。
/// 异常观察（未定性）：首次批跑 N2 -Os 一次返回 1（未捕获 stderr）；复跑 24× -Os + 8× 其他 + 2 轮全批均 7、stderr 空；不能定性 miscompile；不登记 FN；待观察。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r2_nested_container_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r2/N2_vec_option_for.man", 7),
        ("b15r2/N3_vec_struct_for.man", 14),
        ("b15r2/N4_array_of_vec.man", 5),
        ("b15r2/N5_vec_tuple_for.man", 14),
        ("b15r2/N8_vec_option_struct.man", 14),
        ("b15r2/N9_option_vec.man", 5),
        ("b15r2/N11_vec_struct_index.man", 7),
        ("b15r2/N12_array_option_for.man", 7),
        ("b15r2/N13_vec_option_while_idx.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：嵌套容器运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH53_NESTED_CONTAINERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R3（B15 第三轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 54；Result 路径与嵌套组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r3；exit code=返回值低 8 位）：
/// R1 Result::Ok(3)→**3**；R2 Result::Err(9)→**9**；R3 f(4)→Ok(5)→**5**；R4 f(-1)→Err(100)→**100**；
/// R5 Option<Result<i64,i64>> Some(Ok(7))→**7**；R6 Result<Option<i64>,i64> Ok(Some(6))→**6**；R7 Result<Result<i64,i64>,i64> Ok(Err(8))→**8**；
/// R8 R(Result::Ok(5))→match h.r→**5**；R9 f(2)→Ok(3)→*2→**6**。
/// 记录：嵌套泛型需内层类型注解（否则 E-INFER-AMBIGUOUS）；同批 52 嵌套 Option。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r3_result_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r3/R1_ok.man", 3),
        ("b15r3/R2_err.man", 9),
        ("b15r3/R3_fn_ok.man", 5),
        ("b15r3/R4_fn_err.man", 100),
        ("b15r3/R5_option_result.man", 7),
        ("b15r3/R6_result_option.man", 6),
        ("b15r3/R7_result_result.man", 8),
        ("b15r3/R8_result_struct.man", 5),
        ("b15r3/R9_chain.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Result 路径运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH54_RESULT_PATHS cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R4（B15 第四轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 55；Box 组合 4 O 级））：
/// 8 形状×4 O 级、stderr 空（归档 b15r4；exit code=返回值低 8 位）：
/// H1 Box<Option<i64>> Some(3)→**3**；H2 Option<Box<i64>>→*b→**4**；H3 Box<Result<i64,i64>> Ok(5)→**5**；H4 Vec<Box<i64>> vec_pop→*b→**7**；
/// H6 Box<Pt>→(*b).x+(*b).y→**5**；H8 Box<[i64;3]>→a[0]+a[2]→**4**；H9 Box<(i64,i64)>→t.0+t.1→**5**；H10 Vec<i64> for 对照→**5**。
/// 记录：vec_pop 返回元素值（非 Option）；Vec<Box<i64>> vec_get 不支持；Box<Box<Option<i64>>> 移出非 Copy 值不支持。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r4_box_combinations_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r4/H1_box_option.man", 3),
        ("b15r4/H2_option_box.man", 4),
        ("b15r4/H3_box_result.man", 5),
        ("b15r4/H4_vec_box_pop.man", 7),
        ("b15r4/H6_box_pt.man", 5),
        ("b15r4/H8_box_array.man", 4),
        ("b15r4/H9_box_tuple.man", 5),
        ("b15r4/H10_vec_i64_for.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Box 组合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH55_BOX_COMBINATIONS cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R5（B15 第五轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 56；trait 对象多实现/字段/传递 4 O 级））：
/// 8 形状×4 O 级、stderr 空（归档 b15r5；exit code=返回值低 8 位）：
/// T1 A(10).run(2)→**12**；T2 B(3).run(4)→**12**；T3 Holder(&a as &dyn Op).op.run(5)→**15**；T4 apply(A,1)+apply(B,2)→**17**；
/// T5 B(5).run(2)+tag→**12**；T6 Holder(B(4)): run(3)+tag→**14**；T7 A(10) 改 a=15→dyn run(1)→**16**；T8 apply(A(10),7)→**17**。
/// 记录：&dyn T 须显式 `as &dyn T`（同 B14-R36）；trait 默认方法/泛型方法/多 trait 对象/VTable 细节未测。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r5_trait_objects_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r5/T1_a_dyn.man", 12),
        ("b15r5/T2_b_dyn.man", 12),
        ("b15r5/T3_holder_dyn.man", 15),
        ("b15r5/T4_two_calls.man", 17),
        ("b15r5/T5_two_methods.man", 12),
        ("b15r5/T6_holder_b.man", 14),
        ("b15r5/T7_inherent_mut.man", 16),
        ("b15r5/T8_dyn_param.man", 17),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：trait 对象运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH56_TRAIT_OBJECTS cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R9（B15 第九轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 57；trait 进阶 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r9；exit code=返回值低 8 位）：
/// D5 两 trait static→**30**；D6 两 trait dyn→**30**；D7 pair 多参数元组→**23**；D8 B/A dbl→**123**；D9 &dyn Pair→**23**；
/// D10 &mut self bump→**15**；D12 Holder(&dyn Base)→**6**；D13 Pair for B→**10**；D14 trait 返回 struct→**32**。
/// 记录（不支持）：trait 默认方法（E-PARSE-ITEM）；trait 关联函数（E-METHOD-NOT-FOUND）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r9_trait_advanced_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r9/D5_two_traits.man", 30),
        ("b15r9/D6_two_traits_dyn.man", 30),
        ("b15r9/D7_pair_multiarg.man", 23),
        ("b15r9/D8_b_double.man", 123),
        ("b15r9/D9_dyn_pair.man", 23),
        ("b15r9/D10_mut_self.man", 15),
        ("b15r9/D12_holder.man", 6),
        ("b15r9/D13_pair_b.man", 10),
        ("b15r9/D14_trait_returns_struct.man", 32),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：trait 进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH58_TRAIT_ADVANCED cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R11（B15 第十一轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 58；闭包进阶 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r11；exit code=返回值低 8 位）：
/// C1 两捕获→**12**；C2 两参数→**9**；C3 闭包调闭包→**8**；C4 可变捕获→**3**；C5 无参闭包→**14**；
/// C6 条件闭包→**3**；C7 String 捕获→**5**；C8 struct 捕获→**15**；C10 循环中闭包→**12**。
/// 记录（不支持）：`move |…|` 闭包（E-PARSE-EXPR）；闭包作为参数/字段类型未测。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r11_closures_advanced_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r11/C1_two_captures.man", 12),
        ("b15r11/C2_two_params.man", 9),
        ("b15r11/C3_closure_calls_closure.man", 8),
        ("b15r11/C4_mut_capture.man", 3),
        ("b15r11/C5_no_params.man", 14),
        ("b15r11/C6_cond_closure.man", 3),
        ("b15r11/C7_string_capture.man", 5),
        ("b15r11/C8_struct_capture.man", 15),
        ("b15r11/C10_closure_in_loop.man", 12),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：闭包进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH58_CLOSURES_ADVANCED cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R12（B15 第十二轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 59；方法组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r12；exit code=返回值低 8 位）：
/// M1 &mut self 调另一方法→**7**；M2 with→**15**；M3 twice→**42**；M4 Buf(Vec) push/sum→**14**；M5 add+with→**24**；
/// M6 链式 with→**103**；M7 plus(other)→**17**；M8 Pair(2,3).prod→**6**；M11 Pair swap→**92**。
/// 记录（不支持）：递归 `Box<List>`/`Box<Tree>`（Box<T> 元素不能含 Box/引用等 → E-UNSUPPORTED）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r12_method_composition_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r12/M1_add2.man", 7),
        ("b15r12/M2_with.man", 15),
        ("b15r12/M3_twice.man", 42),
        ("b15r12/M4_buf.man", 14),
        ("b15r12/M5_add_returns_struct.man", 24),
        ("b15r12/M6_nested_method_self.man", 103),
        ("b15r12/M7_plus_other.man", 17),
        ("b15r12/M8_pair_prod.man", 6),
        ("b15r12/M11_pair_swap.man", 92),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：方法组合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH59_METHOD_COMPOSITION cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R13（B15 第十三轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 60；HashMap 算法组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r13；exit code=返回值低 8 位；返回均 <256）：
/// H1 频次 Σk*c→**14**；H2 map→keys vec→**15**；H3 平方Σ→**55**；H4 合并 map→**17**；H5 Vec pairs→map→**17**；
/// H6 奇数键立方→**153**；H7 闭包 entries→**63**；H8 移除偶数键+len→**38**；H9 负/零键频次+len→**55**。
/// 记录：hashmap_remove 返回 bool；exit code 低 8 位截断（H8 初版 335→79 系截断，非错编译）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r13_hashmap_combos_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r13/H1_freq.man", 14),
        ("b15r13/H2_map_to_vec_keys.man", 15),
        ("b15r13/H3_squares_sum.man", 55),
        ("b15r13/H4_merge_maps.man", 17),
        ("b15r13/H5_vec_pairs_to_map.man", 17),
        ("b15r13/H6_odd_keys.man", 153),
        ("b15r13/H7_closure_entries.man", 63),
        ("b15r13/H8_remove_even.man", 38),
        ("b15r13/H9_negative_zero_keys.man", 55),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：HashMap 组合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH60_HASHMAP_COMBOS cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R14（B15 第十四轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 61；复合赋值 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r14；exit code=返回值低 8 位）：
/// A2 -= →**70**；A3 *= →**42**；A4 /= →**20**；A5 %= →**2**；A8 数组 +=/*= →**12**；A9 字段 +=/*= →**10**；
/// A11 += →**13**；A12 guard 内 `*g += 5; *g *= 2` →**10**；A14 数组 -=/%=/*= →**104**。
/// 不支持（记录）：`&=`/`|=`/`^=`/`<<=`/`>>=` → E-PARSE-EXPR（未实现）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r14_compound_assign_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r14/A2_sub.man", 70),
        ("b15r14/A3_mul.man", 42),
        ("b15r14/A4_div.man", 20),
        ("b15r14/A5_rem.man", 2),
        ("b15r14/A8_array.man", 12),
        ("b15r14/A9_field.man", 10),
        ("b15r14/A11_add.man", 13),
        ("b15r14/A12_guard_compound.man", 10),
        ("b15r14/A14_array_more.man", 104),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：复合赋值运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH61_COMPOUND_ASSIGN cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R15（B15 第十五轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 62；数组算法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r15；exit code=返回值低 8 位）：
/// S1 冒泡→**23**；S2 插入→**123**；S3 二分查找→**12**；S4 反转→**41**；S5 max/min→**92**；
/// S6 计数→**32**；S7 前缀和→**11**；S8 合并 Vec→**21**；S10 回文双指针→**7**。
/// 记录：usize 下标、显式 as 转换、`break`/`&&`、复合下标表达式。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r15_array_algorithms_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r15/S1_bubble_sort.man", 23),
        ("b15r15/S2_insertion_sort.man", 123),
        ("b15r15/S3_binary_search.man", 12),
        ("b15r15/S4_reverse.man", 41),
        ("b15r15/S5_max_min.man", 92),
        ("b15r15/S6_count_gt.man", 32),
        ("b15r15/S7_prefix.man", 11),
        ("b15r15/S8_merge.man", 21),
        ("b15r15/S10_palindrome.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数组算法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH62_ARRAY_ALGORITHMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R16（B15 第十六轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 63；引用参数与可变借用 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r16；exit code=返回值低 8 位）：
/// R1 inc→**7**；R2 addv→**17**；R3 bump→**12**；R4 sumref→**18**；R5 reborrow→**10**；
/// R7 swap2→**21**；R9 &S 读→**13**；R10 &mut s.n→**6**；R11 嵌套 &mut→**4**。
/// 记录：`&mut [i64;4]` 内下标访问不支持（E-TYPE-MISMATCH；R6 未入套件）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r16_reference_params_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r16/R1_inc.man", 7),
        ("b15r16/R2_addv.man", 17),
        ("b15r16/R3_bump.man", 12),
        ("b15r16/R4_sumref.man", 18),
        ("b15r16/R5_reborrow.man", 10),
        ("b15r16/R7_two_mut.man", 21),
        ("b15r16/R9_ref_struct.man", 13),
        ("b15r16/R10_field_mut.man", 6),
        ("b15r16/R11_outer.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：引用参数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH63_REFERENCE_PARAMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R17（B15 第十七轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 64；enum 上的 impl 方法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r17；exit code=返回值低 8 位）：
/// E1 Color::Green.code→**2**；E2 Blue*10+Red→**31**；E3 Sq(5).area→**25**；E4 Rect(3,7).area→**21**；
/// E5 Vec<Color> for→**6**；E6 desc+area→**34**；E7 &Color 传参→**4**；E8 Op::apply→**20**；E9 is_red→**7**。
/// 记录：enum 上的 `impl` 方法可用（无载荷/带载荷/多载荷/额外参数/bool 返回/Vec<Enum>/&Enum）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r17_enum_methods_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r17/E1_color_green.man", 2),
        ("b15r17/E2_color_blue.man", 31),
        ("b15r17/E3_shape_sq.man", 25),
        ("b15r17/E4_shape_rect.man", 21),
        ("b15r17/E5_vec_colors.man", 6),
        ("b15r17/E6_shape_match_method.man", 34),
        ("b15r17/E7_color_param.man", 4),
        ("b15r17/E8_op_apply.man", 20),
        ("b15r17/E9_is_red.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：enum 方法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH64_ENUM_METHODS cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R18（B15 第十八轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 65；嵌套元组/结构体组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r18；exit code=返回值低 8 位）：
/// T1 嵌套元组解构→**6**；T2 struct 含元组→**5**；T3 元组含 struct→**9**；T4 嵌套 struct→**18**；T5 3 元组→**123**；
/// T6 Vec<(i64,(i64,i64))> for→**21**；T7 元组字段可变→**10**；T8 [(i64,i64);2]→**10**；T9 struct 内元组可变→**15**。
/// 记录：`let ((a,b),c) = t`、`t.0.x`/`w.t.0` 访问与可变赋值可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r18_nested_tuple_struct_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r18/T1_nested_tuple.man", 6),
        ("b15r18/T2_tuple_in_struct.man", 5),
        ("b15r18/T3_struct_in_tuple.man", 9),
        ("b15r18/T4_nested_struct.man", 18),
        ("b15r18/T5_three_tuple.man", 123),
        ("b15r18/T6_vec_nested_tuple.man", 21),
        ("b15r18/T7_tuple_mut.man", 10),
        ("b15r18/T8_array_tuples.man", 10),
        ("b15r18/T9_witht_mut.man", 15),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：嵌套元组/结构体运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH65_NESTED_TUPLE_STRUCT cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R19（B15 第十九轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 66；控制流组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r19；exit code=返回值低 8 位）：
/// C1 while+continue→**25**；C2 loop+break→**10**；C3 嵌套 for 搜索→**13**；C4 for+break→**15**；C5 嵌套 while+break→**6**；
/// C6 early return→**5**；C8 for+continue→**18**；C9 嵌套 while+continue+break→**8**；C10 while &&→**21**。
/// 记录（不支持）：`if` 表达式（E-PARSE-EXPR）；C9 首次 -O2 rc=1 系瞬态（复跑 4× 各 O 全 8；非错编译；不登记 FN）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r19_control_flow_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r19/C1_while_continue.man", 25),
        ("b15r19/C2_loop_break.man", 10),
        ("b15r19/C3_nested_for_search.man", 13),
        ("b15r19/C4_for_break.man", 15),
        ("b15r19/C5_nested_while_break.man", 6),
        ("b15r19/C6_early_return.man", 5),
        ("b15r19/C8_for_continue.man", 18),
        ("b15r19/C9_nested_while_continue.man", 8),
        ("b15r19/C10_while_and.man", 21),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：控制流组合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH66_CONTROL_FLOW cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R20（B15 第二十轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 67；String 操作 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r20；exit code=返回值低 8 位）：
/// W1 len→**3**；W2 push_str→**4**；W3 reverse+eq→**7**；W4 replace+eq→**16**；W5 pop→**2**；
/// W6 truncate→**13**；W7 insert→**13**；W8 remove→**12**；W9 empty→**3**。
/// 记录：string_pop/remove 返回 char（须绑定；否则 E-UNUSED-RESULT）；string_insert 第三参数是 char；string_replace 第二/三参数 &str。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r20_string_ops_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r20/W1_len.man", 3),
        ("b15r20/W2_push_str.man", 4),
        ("b15r20/W3_reverse_eq.man", 7),
        ("b15r20/W4_replace.man", 16),
        ("b15r20/W5_pop.man", 2),
        ("b15r20/W6_truncate.man", 13),
        ("b15r20/W7_insert.man", 13),
        ("b15r20/W8_remove.man", 12),
        ("b15r20/W9_empty.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：String 操作运行值应恒为 {want}"
            );
        }
    }
    println!("B15_BATCH67_STRING_OPS cases={} opt_levels=4", cases.len());
}

/// B15-R21（B15 第二十一轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 68；const fn + static 初始化 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r21；exit code=返回值低 8 位）：
/// K1 add→**5**；K5 sq+add→**39**；K15 add(sq,sq)→**25**；K0 *N→**7**；K2e *S→**30**；K3e *SQ→**49**；
/// K4e *Q→**16**；K13 *U→**6**；K6f runtime mk + *S→**42**。
/// 记录：static 初始化器不能读取另一 static（*const i64）；`&N` → &*const i64；unsafe 块非表达式。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r21_const_fn_static_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r21/K1_runtime_add.man", 5),
        ("b15r21/K5_runtime_sq.man", 39),
        ("b15r21/K15_runtime_add_sq.man", 25),
        ("b15r21/K0_plain_static.man", 7),
        ("b15r21/K2e_static_add.man", 30),
        ("b15r21/K3e_static_sq.man", 49),
        ("b15r21/K4e_static_struct.man", 16),
        ("b15r21/K13_static_sum3.man", 6),
        ("b15r21/K6f_runtime_mk.man", 42),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：const fn/static 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH68_CONST_FN_STATIC cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R23（B15 第二十三轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 69；enum trait/dyn + owned 载荷 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r23；exit code=返回值低 8 位）：
/// X1a trait-for-enum→**3**；X1b &dyn 强转→**2**；X2c twice→**4**；X2d &Color 调 trait→**3**；
/// X3a owned Text→**104**；X3c owned Nums→**203**；X3d Box→**15**；X3e roundtrip→**112**；X3f struct 载荷→**34**。
/// 记录（不支持）：`match *self` 解引用 owned 载荷 → E-MOVE-OUT-OF-REF；`match self` 引用 owned 绑定 → E-UNSUPPORTED；
/// 泛型 `<T: Size>` → E-PARSE-TOKEN；owned Option 需 `Option::Some` 限定。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r23_enum_trait_owned_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r23/X1a_trait_color.man", 3),
        ("b15r23/X1b_dyn_coerce.man", 2),
        ("b15r23/X2c_twice.man", 4),
        ("b15r23/X2d_trait_via_ref.man", 3),
        ("b15r23/X3a_owned_text.man", 104),
        ("b15r23/X3c_owned_nums.man", 203),
        ("b15r23/X3d_boxed.man", 15),
        ("b15r23/X3e_owned_roundtrip.man", 112),
        ("b15r23/X3f_struct_payload.man", 34),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：enum trait/owned 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH69_ENUM_TRAIT_OWNED cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R24（B15 第二十四轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 70；闭包复合类型 + else-if 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r24；exit code=返回值低 8 位）：
/// G2 数组捕获→**10**；G3 tuple 返回→**56**；G4 struct 返回→**18**；G7 capture var→**31**；G8 bool 闭包→**1**；
/// G5b else-if→**34**；G9 两捕获→**89**；G10 Vec 捕获→**7**；G11 bool 参数→**30**。
/// 记录：闭包须显式 `-> T` + 块体；`else if` 语句链可用；分支 return 链 → E-MISSING-RETURN；match 元组模式不支持。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r24_closure_elseif_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r24/G2_closure_array.man", 10),
        ("b15r24/G3_closure_tuple.man", 56),
        ("b15r24/G4_closure_struct.man", 18),
        ("b15r24/G7_closure_capture_var.man", 31),
        ("b15r24/G8_closure_bool.man", 1),
        ("b15r24/G5b_elseif_stmt.man", 34),
        ("b15r24/G9_closure_2capture.man", 89),
        ("b15r24/G10_closure_vec.man", 7),
        ("b15r24/G11_closure_bool_param.man", 30),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：闭包/else-if 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH70_CLOSURE_ELSEIF cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R25（B15 第二十五轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 71；结构体数组算法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r25；exit code=返回值低 8 位）：
/// H1 max_by_field→**40**；H2 sum_ids_where→**9**；H3 swap_structs→**41**；H4 update_in_loop→**104**；H5 Vec<Item>→**60**；
/// H6 method_elem→**50**；H7 top_fn→**4**；H10 find_id→**21**；H11b bubble_structs→**201**。
/// 记录：HashMap 仅支持 `<i64,i64>`（HashMap<Item> E-UNSUPPORTED）；`vec_get(v,i)` 按值取 Vec 返回 T（非 Option）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r25_struct_array_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r25/H1_max_by_field.man", 40),
        ("b15r25/H2_sum_ids_where.man", 9),
        ("b15r25/H3_swap_structs.man", 41),
        ("b15r25/H4_update_in_loop.man", 104),
        ("b15r25/H5_vec_struct.man", 60),
        ("b15r25/H6_method_elem.man", 50),
        ("b15r25/H7_top_fn.man", 4),
        ("b15r25/H10_find_id.man", 21),
        ("b15r25/H11b_bubble_structs.man", 201),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：结构体数组算法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH71_STRUCT_ARRAY cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R26（B15 第二十六轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 72；Option/Result 容器/字段 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r26；exit code=返回值低 8 位）：
/// P1 W.get→**7**；P2 R.val→**13**；P3 [Option;3]→**15**；P4 Vec<Option>→**8**；P5 Option 字段循环→**3**；
/// P6 Vec<Result>→**16**；P7 Option 传参→**11**；P8 返回 Option→**17**；P9 Vec<W>→**14**。
/// 记录：match 须用 `Option::Some`/`Option::None`、`Result::Ok`/`Result::Err` 限定。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r26_option_result_fields_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r26/P1_option_struct.man", 7),
        ("b15r26/P2_result_struct.man", 13),
        ("b15r26/P3_array_option.man", 15),
        ("b15r26/P4_vec_option.man", 8),
        ("b15r26/P5_option_field_set.man", 3),
        ("b15r26/P6_vec_result.man", 16),
        ("b15r26/P7_option_arg.man", 11),
        ("b15r26/P8_option_return_fn.man", 17),
        ("b15r26/P9_vec_w.man", 14),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Option/Result 容器运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH72_OPTION_RESULT_FIELDS cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R27（B15 第二十七轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 73；`&mut self` 方法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r27；exit code=返回值低 8 位）：
/// M1 inc×2→**2**；M2 add→**22**；M3 reset→**3**；M4 循环 add→**10**；M5 Bag.put→**31**；
/// M6 数组元素→**25**；M7 &mut 参数→**3**；M8 inc_and_get→**56**；M10 Buf.push→**5**。
/// 记录：`&mut self` 方法可用；**match 分支体不能是块 `{...}`、arm 不能是 return**（E-PARSE-EXPR）；`s = match n {...}` 可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r27_mut_self_methods_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r27/M1_inc_twice.man", 2),
        ("b15r27/M2_add.man", 22),
        ("b15r27/M3_reset.man", 3),
        ("b15r27/M4_loop_mut.man", 10),
        ("b15r27/M5_bag_put.man", 31),
        ("b15r27/M6_array_counters.man", 25),
        ("b15r27/M7_param_mut.man", 3),
        ("b15r27/M8_mutself_return.man", 56),
        ("b15r27/M10_buf_mutself.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：&mut self 方法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH73_MUT_SELF_METHODS cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R28（B15 第二十八轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 74；String 所有权/容器 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r28；exit code=返回值低 8 位）：
/// S4 Shelf→**22**；S5 Book→**13**；S6 Option<String> Some→**14**；S7 (String,i64)→**7**；S8 返回 String→**5**；
/// S9 push_str+eq→**16**；S10 Vec<String> len→**31**；S11 Vec<String> pop→**13**；S14 Option<String> None→**7**。
/// 记录（不支持）：`for x in Vec<String>` → E-UNSUPPORTED；`vec_get` on Vec<String> → E-UNSUPPORTED（owned 复制双 free）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r28_string_ownership_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r28/S4_shelf.man", 22),
        ("b15r28/S5_book.man", 13),
        ("b15r28/S6_option_string.man", 14),
        ("b15r28/S7_tuple_string.man", 7),
        ("b15r28/S8_return_string.man", 5),
        ("b15r28/S9_string_concat_var.man", 16),
        ("b15r28/S10_vec_string_len.man", 31),
        ("b15r28/S11_vec_string_pop.man", 13),
        ("b15r28/S14_option_string_none.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：String 所有权运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH74_STRING_OWNERSHIP cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R29（B15 第二十九轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 75；普通函数递归 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r29；exit code=返回值低 8 位）：
/// R1 fact→**120**；R2 fib→**55**；R3 gcd→**6**；R4 sum_to→**55**；R5 pow→**243**；R6 ack→**9**；
/// R7 hanoi→**15**；R8 互递归→**10**；R9 递归数组求和→**10**。
/// 对照 R12：递归 Box<List>/Box<Tree> 枚举不支持；普通函数递归可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r29_recursion_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r29/R1_fact.man", 120),
        ("b15r29/R2_fib.man", 55),
        ("b15r29/R3_gcd.man", 6),
        ("b15r29/R4_sum_to.man", 55),
        ("b15r29/R5_pow.man", 243),
        ("b15r29/R6_ack.man", 9),
        ("b15r29/R7_hanoi.man", 15),
        ("b15r29/R8_mutual.man", 10),
        ("b15r29/R9_rec_array_sum.man", 10),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：递归运行值应恒为 {want}"
            );
        }
    }
    println!("B15_BATCH75_RECURSION cases={} opt_levels=4", cases.len());
}

/// B15-R30（B15 第三十轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 76；match 进阶 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r30；exit code=返回值低 8 位）：
/// Q1 负字面量→**21**；Q3 返回 tuple→**34**；Q4 arm 调用→**12**；Q5 嵌套 match→**44**；Q6 enum→**21**；
/// Q7 负值→**7**；Q2b bool(带_)→**10**；Q9 char→**11**；Q11 返回 struct→**12**。
/// 记录（限制）：bool match 不写 `_` → E-MATCH-NON-EXHAUSTIVE；String 不能作 match 对象 → E-TYPE-MISMATCH。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r30_match_patterns_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r30/Q1_match_neg.man", 21),
        ("b15r30/Q3_match_tuple_ret.man", 34),
        ("b15r30/Q4_match_arm_call.man", 12),
        ("b15r30/Q5_match_nested.man", 44),
        ("b15r30/Q6_match_enum_arm_expr.man", 21),
        ("b15r30/Q7_match_neg_val.man", 7),
        ("b15r30/Q2b_match_bool.man", 10),
        ("b15r30/Q9_match_char.man", 11),
        ("b15r30/Q11_match_struct_ret.man", 12),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：match 进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH76_MATCH_PATTERNS cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R31（B15 第三十一轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 77；按位/移位/一元负号 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r31；exit code=返回值低 8 位）：
/// B1 &→**2**；B2 |→**7**；B3 ^→**5**；B4 <<→**16**；B5 >>→**8**；B6 一元-→**5**；B7b 优先级→**14**；B8 变量移位→**14**；B9 掩码→**20**。
/// 记录：`&` 高于 `|`；`+` 高于 `<<`/`>>`；复合赋值 `&=` 等不支持（R14）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r31_bitwise_ops_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r31/B1_and.man", 2),
        ("b15r31/B2_or.man", 7),
        ("b15r31/B3_xor.man", 5),
        ("b15r31/B4_shl.man", 16),
        ("b15r31/B5_shr.man", 8),
        ("b15r31/B6_unary_minus.man", 5),
        ("b15r31/B7b_prec.man", 14),
        ("b15r31/B8_shift_var.man", 14),
        ("b15r31/B9_mask.man", 20),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：按位/移位运行值应恒为 {want}"
            );
        }
    }
    println!("B15_BATCH77_BITWISE_OPS cases={} opt_levels=4", cases.len());
}

/// B15-R32（B15 第三十二轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 78；`f64` 浮点 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r32；exit code=返回值低 8 位）：
/// F1 加→**4**；F2 乘→**6**；F3 除(截断)→**3**；F4 比较→**1**；F5 int→f64→**6**；
/// F6 struct 字段→**4**；F7 括号混合→**3**；F8 减→**6**；F9 负→**7**。
/// 记录：`as i64` 截断向零（3.5→3、6.5→6、7.5→7）；未测 NaN/Inf/f32/精度边界。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r32_float_ops_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r32/F1_f64_add.man", 4),
        ("b15r32/F2_f64_mul.man", 6),
        ("b15r32/F3_f64_div.man", 3),
        ("b15r32/F4_f64_cmp.man", 1),
        ("b15r32/F5_f64_from_int.man", 6),
        ("b15r32/F6_f64_struct.man", 4),
        ("b15r32/F7_f64_rec.man", 3),
        ("b15r32/F8_f64_sub.man", 6),
        ("b15r32/F9_f64_neg.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：f64 运行值应恒为 {want}"
            );
        }
    }
    println!("B15_BATCH78_F64_OPS cases={} opt_levels=4", cases.len());
}

/// B15-R33（B15 第三十三轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 79；定宽整数 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r33；exit code=返回值低 8 位）：
/// I1 i32 加→**8**；I2 u64 乘→**42**；I3 u8→i64→**200**；I4 i32→i64→**123**；I5 u32→**31**；
/// I6 u64 移位→**32**；I7 i16→**42**；I8 i8→**30**；I9 u16→**42**。
/// 记录：定宽整数 i8/i16/i32/u8/u16/u32/u64 可用（字面量后缀/算术/移位/除/as 转换）；未测溢出/混算。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r33_int_widths_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r33/I1_i32_add.man", 8),
        ("b15r33/I2_u64_mul.man", 42),
        ("b15r33/I3_u8_cast.man", 200),
        ("b15r33/I4_i32_to_i64.man", 123),
        ("b15r33/I5_u32_ops.man", 31),
        ("b15r33/I6_u64_shift.man", 32),
        ("b15r33/I7_i16.man", 42),
        ("b15r33/I8_i8.man", 30),
        ("b15r33/I9_u16.man", 42),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：定宽整数运行值应恒为 {want}"
            );
        }
    }
    println!("B15_BATCH79_INT_WIDTHS cases={} opt_levels=4", cases.len());
}

/// B15-R34（B15 第三十四轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 80；作用域/遮蔽 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r34；exit code=返回值低 8 位）：
/// S4b if 块内同名→**22**；S5 while 局部→**12**；S6 for 局部→**10**；S7 参数重绑→**12**；S10 while 遮蔽→**30**；
/// S11 for 遮蔽→**18**；S12 嵌套 if 局部→**11**；S14 循环体多局部→**18**；S15 嵌套 while 局部→**15**。
/// 记录（限制）：同作用域重复 `let x` → E-RESOLVE-DUPLICATE；裸块 `{...}` → E-PARSE-EXPR；循环变量被内层 let 遮蔽后赋值 → E-ASSIGN-IMMUTABLE。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r34_scope_shadow_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r34/S4b_if_local_used.man", 22),
        ("b15r34/S5_while_local.man", 12),
        ("b15r34/S6_for_local.man", 10),
        ("b15r34/S7_param_shadow.man", 12),
        ("b15r34/S10_while_shadow.man", 30),
        ("b15r34/S11_for_shadow.man", 18),
        ("b15r34/S12_nested_if_local.man", 11),
        ("b15r34/S14_block_local_fn.man", 18),
        ("b15r34/S15_nested_local.man", 15),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：作用域/遮蔽运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH80_SCOPE_SHADOW cases={} opt_levels=4",
        cases.len()
    );
}

/// B15-R35（B15 第三十五轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 81；循环 + match 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r35；exit code=返回值低 8 位）：
/// L1 整数状态机→**10**；L2 for match→**18**；L3 循环 Option→**22**；L4 break+match→**4**；L5 match+continue→**6**；
/// L6 递减 while→**30**；L7 enum 状态机→**3**；L8 bool match→**22**；L9 嵌套循环 match→**13**。
/// 记录：`c = match c` enum 状态机可用；for/while 内 break/continue+match 可用；bool match 需 `_`。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r35_loop_match_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r35/L1_state_machine.man", 10),
        ("b15r35/L2_for_match_mod.man", 18),
        ("b15r35/L3_option_loop.man", 22),
        ("b15r35/L4_break_in_match_loop.man", 4),
        ("b15r35/L5_match_then_continue.man", 6),
        ("b15r35/L6_reverse_loop.man", 30),
        ("b15r35/L7_enum_state.man", 3),
        ("b15r35/L8_bool_match_loop.man", 22),
        ("b15r35/L9_nested_loop_match.man", 13),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：循环+match 运行值应恒为 {want}"
            );
        }
    }
    println!("B15_BATCH81_LOOP_MATCH cases={} opt_levels=4", cases.len());
}

/// B15-R37（B15 第三十七轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 82；`usize` 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r37；exit code=返回值低 8 位）：
/// U1 变量下标→**40**；U2 usize 算术→**7**；U3 usize→i64→**15**；U4 i64→usize 下标→**4**；U5 Vec 变量下标→**20**；
/// U6 usize 循环求和→**10**；U7 usize 比较→**1**；U8 usize 除→**14**；U9 usize 移位→**16**。
/// 记录：`a[i]`/`v[i]` 变量下标（usize）；`i64 as usize`/`usize as i64`；usize `+ * / << == <`。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r37_usize_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r37/U1_usize_index.man", 40),
        ("b15r37/U2_usize_arith.man", 7),
        ("b15r37/U3_usize_to_i64.man", 15),
        ("b15r37/U4_i64_to_usize.man", 4),
        ("b15r37/U5_vec_index.man", 20),
        ("b15r37/U6_usize_loop.man", 10),
        ("b15r37/U7_usize_cmp.man", 1),
        ("b15r37/U8_usize_div.man", 14),
        ("b15r37/U9_usize_shift.man", 16),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：usize 运行值应恒为 {want}"
            );
        }
    }
    println!("B15_BATCH82_USIZE cases={} opt_levels=4", cases.len());
}

/// B15-R38（B15 第三十八轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 83；`str_*` 谓词 + String/Vec 容量操作 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b15r38；exit code=返回值低 8 位）：
/// T1 str_contains→**1**；T2 str_starts_with→**1**；T3 str_ends_with→**1**；T4 contains 假→**1**；T5 starts 假→**1**；
/// T6 ends 假→**1**；T7c string_push_char→len **4**；T8b string_reserve+push_str→len **5**；T9c vec_drain(0,2)→len **1**。
/// 记录：string_len 返回 u64；string_reserve 第二参 u64；vec_drain 的 start/end 需 usize；string_push_char 返回 ()；string_try_reserve 返回 bool。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B15 非 B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b15_r38_str_predicates_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b15r38/T1_str_contains.man", 1),
        ("b15r38/T2_str_starts.man", 1),
        ("b15r38/T3_str_ends.man", 1),
        ("b15r38/T4_str_contains_false.man", 1),
        ("b15r38/T5_str_starts_false.man", 1),
        ("b15r38/T6_str_ends_false.man", 1),
        ("b15r38/T7c_push_char.man", 4),
        ("b15r38/T8b_string_reserve.man", 5),
        ("b15r38/T9c_vec_drain.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：str 谓词/容量操作运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B15_BATCH83_STR_PREDICATES cases={} opt_levels=4",
        cases.len()
    );
}

/// B16-R1（B16 首轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 84；嵌套数组 2D/3D 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b16r1；exit code=返回值低 8 位）：
/// M1 2D 下标→**3**；M2 trace→**5**；M3 2×2 矩阵乘→**50**；M4 for-in 求和→**21**；M5 元素赋值→**14**；
/// M6 填充+求和→**15**；M7 转置→**7**；M8 3D 下标→**6**；M9 bool 2D→**2**。
/// 记录：`[[i64;2];2]`/`[[[i64;2];2];2]` 可用；`m[i][j]` 读写；递归 enum+Box → E-UNSUPPORTED（记录）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B16 非 B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b16_r1_nested_arrays_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b16r1/M1_2d_index.man", 3),
        ("b16r1/M2_trace.man", 5),
        ("b16r1/M3_mul.man", 50),
        ("b16r1/M4_sum.man", 21),
        ("b16r1/M5_assign.man", 14),
        ("b16r1/M6_fill_sum.man", 15),
        ("b16r1/M7_transpose.man", 7),
        ("b16r1/M8_3d.man", 6),
        ("b16r1/M9_bool_2d.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：嵌套数组运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B16_BATCH84_NESTED_ARRAYS cases={} opt_levels=4",
        cases.len()
    );
}

/// B16-R2（B16 第二轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 85；tuple 数组/解构/交换 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b16r2；exit code=返回值低 8 位）：
/// T1 `let (a,b)=t` 解构→**34**；T2 tuple 数组下标→**7**；T3 for-in tuple 数组→**66**；T4 tuple 交换→**21**；
/// T5 3-tuple→**65**（1+20+300=321 & 0xFF）；T6 嵌套 tuple→**23**；T7 struct tuple 字段→**56**；
/// T8 函数返回 tuple→**89**；T9 tuple 数组元素赋值→**98**。
/// 记录：`let (a,b)=t` 解构可用；`[(i64,i64);2]` 数组/下标/赋值/for-in 可用；嵌套 tuple 链 `t.1.0` 可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B16 非 B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b16_r2_tuple_arrays_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b16r2/T1_let_destructure.man", 34),
        ("b16r2/T2_tuple_array.man", 7),
        ("b16r2/T3_for_tuple_array.man", 66),
        ("b16r2/T4_tuple_swap.man", 21),
        ("b16r2/T5_tuple3.man", 65),
        ("b16r2/T6_nested_tuple.man", 23),
        ("b16r2/T7_tuple_struct.man", 56),
        ("b16r2/T8_tuple_fn.man", 89),
        ("b16r2/T9_tuple_array_assign.man", 98),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：tuple 数组/解构运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B16_BATCH85_TUPLE_ARRAYS cases={} opt_levels=4",
        cases.len()
    );
}

/// B16-R3（B16 第三轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 86；比较运算符与布尔组合/优先级 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b16r3；exit code=返回值低 8 位）：
/// C1 `<=`→**1**；C2 `>=`→**1**；C3 `!=`→**1**；C4 `!(a==b)`→**1**；C5 `&&` 比较链→**1**；C6 `||`→**1**；
/// C7 `a||b&&c` 优先级→**1**；C8 while `&&`→**3**；C9 `<= && !=`→**1**。
/// 记录：`&&` 优先级高于 `||`（C7 判别：a||b&&c 为 1 而非 0）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B16 非 B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b16_r3_cmp_bool_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b16r3/C1_le.man", 1),
        ("b16r3/C2_ge.man", 1),
        ("b16r3/C3_ne.man", 1),
        ("b16r3/C4_not_eq.man", 1),
        ("b16r3/C5_and_chain.man", 1),
        ("b16r3/C6_or.man", 1),
        ("b16r3/C7_precedence.man", 1),
        ("b16r3/C8_while_and.man", 3),
        ("b16r3/C9_le_ne.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：比较/布尔运行值应恒为 {want}"
            );
        }
    }
    println!("B16_BATCH86_CMP_BOOL cases={} opt_levels=4", cases.len());
}

/// B16-R4（B16 第四轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 87；早返回/嵌套循环 break/continue 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b16r4；exit code=返回值低 8 位）：
/// E1 while 早返回→**4**；E2 for 早返回→**50**；E3 嵌套 while 早返回→**12**；E4 内层 break→**8**；E5b continue→**8**；
/// E7 gcd→**6**；E8 多早返回→**9**；E10 for continue 奇数和→**9**；E11 嵌套 break+continue→**12**。
/// 记录：while/for/嵌套循环内 return 早返回可用；`for _i in` 可用；外层 break 用标志变量（E9 另验 4）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B16 非 B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b16_r4_early_return_loops_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b16r4/E1_early_while.man", 4),
        ("b16r4/E2_early_for.man", 50),
        ("b16r4/E3_return_nested.man", 12),
        ("b16r4/E4_break_inner.man", 8),
        ("b16r4/E5b_continue_nested.man", 8),
        ("b16r4/E7_gcd.man", 6),
        ("b16r4/E8_two_returns.man", 9),
        ("b16r4/E10_continue_for.man", 9),
        ("b16r4/E11_nested_break_continue.man", 12),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：早返回/循环控制运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B16_BATCH87_EARLY_RETURN cases={} opt_levels=4",
        cases.len()
    );
}

/// B16-R5（B16 第五轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 88；有符号除法/取余/负数运算 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b16r5；exit code=返回值低 8 位）：
/// D1 -7/2+10→**7**；D2 -7%2+10→**9**；D3 7/-2+10→**7**；D4 -7/-2→**3**；D5 -9%3+5→**5**；
/// D6 -10/3+10→**7**；D7 (-5)*(-3)→**15**；D8 -2<1→**1**；D9 (-1)+(-1)+10→**8**。
/// 记录：除法向零截断；`%` 符号随被除数（-7%2=-1；-7%-2=-1）；未测 MIN/-1 溢出与除零。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B16 非 B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b16_r5_signed_arith_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b16r5/D1_neg_div.man", 7),
        ("b16r5/D2_neg_mod.man", 9),
        ("b16r5/D3_pos_negdiv.man", 7),
        ("b16r5/D4_neg_negdiv.man", 3),
        ("b16r5/D5_neg_mod3.man", 5),
        ("b16r5/D6_neg_div3.man", 7),
        ("b16r5/D7_neg_mul.man", 15),
        ("b16r5/D8_neg_cmp.man", 1),
        ("b16r5/D9_neg_add.man", 8),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：有符号运算运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B16_BATCH88_SIGNED_ARITH cases={} opt_levels=4",
        cases.len()
    );
}

/// B16-R6（B16 第六轮；GAP-25/GL-11j 编译器正确性——错编译检测体系化（批 89；容器嵌套组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b16r6；exit code=返回值低 8 位）：
/// V1 Vec<Option>→**10**；V2 Option<Vec>→**20**；V3 Vec<tuple>→**10**；V4 Option<tuple>→**25**；V7 Result<Vec>→**1**；
/// W2 Result<tuple>→**23**；W3 Vec<Option> pop→**10**；W4 Vec<Result>→**105**；W5 Option<Vec<tuple>>→**15**。
/// 记录（限制）：Vec<Vec<i64>> for-in → E-UNSUPPORTED（非 Copy）；Vec<(String,i64)>/Vec<Box<i64>> → E-UNSUPPORTED；
/// Option<Option<i64>>/Result<Option<i64>,i64> → E-INFER-AMBIGUOUS。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B16 非 B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b16_r6_nested_containers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b16r6/V1_vec_option.man", 10),
        ("b16r6/V2_option_vec.man", 20),
        ("b16r6/V3_vec_tuple.man", 10),
        ("b16r6/V4_option_tuple.man", 25),
        ("b16r6/V7_result_vec.man", 1),
        ("b16r6/W2_result_tuple.man", 23),
        ("b16r6/W3_vec_option_pop.man", 10),
        ("b16r6/W4_vec_result.man", 105),
        ("b16r6/W5_option_vec_tuple.man", 15),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：容器嵌套运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B16_BATCH89_NESTED_CONTAINERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R1（B17 首轮；GAP-25/GL-11j 错编译检测体系化（批 90；String 循环构建 + 变更 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r1；exit code=返回值低 8 位）：
/// S1 循环 push_str→**8**；S2 循环 push_char→**5**；S3b reverse+eq→**1**；S4b eq→**1**；S5b truncate→**2**；
/// S6b remove→**3**；S7b insert→**5**；S8b pop+eq→**12**；S9b 交替构建→**1**。
/// 记录：string_eq 参须 String；string_reverse 参需 &str；string_truncate u64；string_remove 返回 char（须绑定）；string_insert 位置 u64。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r1_string_build_loops_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r1/S1_loop_pushstr.man", 8),
        ("b17r1/S2_loop_pushchar.man", 5),
        ("b17r1/S3b_reverse_built.man", 1),
        ("b17r1/S4b_eq_built.man", 1),
        ("b17r1/S5b_truncate_built.man", 2),
        ("b17r1/S6b_remove_built.man", 3),
        ("b17r1/S7b_insert_built.man", 5),
        ("b17r1/S8b_pop_built.man", 12),
        ("b17r1/S9b_alternate_build.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：String 循环构建运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH90_STRING_BUILD cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R2（B17 第二轮；GAP-25/GL-11j 错编译检测体系化（批 91；struct 方法组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r2；exit code=返回值低 8 位）：
/// M1 inc×3→**3**；M2 inc+add→**16**；M3 方法内 self.inc()×2→**5**；M4 is_even→**1**；M5 pair→**36**；
/// M6 while 内 inc→**5**；M7 add 两次 ×2→**18**；M8 doubled()→**10**；M9 两实例→**14**。
/// 记录：`impl` 方法体内调用 `self.inc()`/`self.get()` 可用；多实例独立状态；方法返回 tuple/带参。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r2_method_combos_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r2/M1_inc3.man", 3),
        ("b17r2/M2_two_methods.man", 16),
        ("b17r2/M3_method_calls_method.man", 5),
        ("b17r2/M4_is_even.man", 1),
        ("b17r2/M5_pair.man", 36),
        ("b17r2/M6_loop_method.man", 5),
        ("b17r2/M7_return_struct_method.man", 18),
        ("b17r2/M8_doubled_call.man", 10),
        ("b17r2/M9_two_counters.man", 14),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：struct 方法组合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH91_METHOD_COMBOS cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R3（B17 第三轮；GAP-25/GL-11j 错编译检测体系化（批 92；struct 持 Vec 字段 + 方法操作 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r3；exit code=返回值低 8 位）：
/// B1 add×3 total→**6**；B2 len→**2**；B3 first+10→**17**；B4 has→**1**；B5 loop add→**10**；
/// B6 vec_sort first→**1**；B8 self.add×2→**10**；B9 方法内 vec_pop→**18**；B10 vec_truncate 清空→**5**。
/// 记录：struct 持 Vec<i64> 字段 + impl 方法内 vec_push/vec_len/for/索引/vec_contains/vec_sort/vec_truncate 可用；
/// `vec_pop` 返回元素类型 T（Vec<i64> → i64）；vec_truncate 第二参 u64。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r3_vec_field_methods_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r3/B1_add_total.man", 6),
        ("b17r3/B2_len.man", 2),
        ("b17r3/B3_first.man", 17),
        ("b17r3/B4_has.man", 1),
        ("b17r3/B5_loop_add.man", 10),
        ("b17r3/B6_sort_first.man", 1),
        ("b17r3/B8_add_twice.man", 10),
        ("b17r3/B9_pop_val.man", 18),
        ("b17r3/B10_clear.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：struct 持 Vec 字段运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH92_VEC_FIELD_METHODS cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R4（B17 第四轮；GAP-25/GL-11j 错编译检测体系化（批 93；struct 持 String 字段 + 方法操作 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r4；exit code=返回值低 8 位）：
/// W1 add_char×3→**3**；W2 add_str×2→**4**；W3 rev+eq→**1**；W4 starts→**1**；W5 loop add_char→**4**；
/// W6 trunc→**2**；W7 pop+eq→**12**；W8 self.add_char×2→**4**；W9 `has(&str)`→**1**。
/// 记录：struct 持 String 字段 + impl 方法内 string_push_char/push_str/len/reverse(&self.s)/truncate/pop 可用；
/// 方法参数 `t: &str` 可用；`self.add_char(c)` 互调；string_reverse 参需 &str。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r4_string_field_methods_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r4/W1_chars.man", 3),
        ("b17r4/W2_add_str.man", 4),
        ("b17r4/W3_rev_eq.man", 1),
        ("b17r4/W4_starts.man", 1),
        ("b17r4/W5_loop_chars.man", 4),
        ("b17r4/W6_trunc.man", 2),
        ("b17r4/W7_pop.man", 12),
        ("b17r4/W8_add_twice.man", 4),
        ("b17r4/W9_has_method.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：struct 持 String 字段运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH93_STRING_FIELD_METHODS cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R5（B17 第五轮；GAP-25/GL-11j 错编译检测体系化（批 94；struct 持 HashMap 字段 + 方法操作 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r5；exit code=返回值低 8 位）：
/// H1 put/get→**20**；H2 len→**3**；H3 has→**1**；H4 guard+get→**17**；H5 overwrite→**99**；
/// H6 loop put→**45**；H7 remove→**21**；H8 get_or_insert→**17**；H9 has missing→**0**。
/// 记录：struct 持 HashMap<i64,i64> + impl 内 hashmap_insert/get/len/contains/remove/get_or_insert 可用；
/// hashmap_get 返回 i64（非 Option）；hashmap_remove 返回 bool；**hashmap_get 缺键=panic（有定义失败）**——
/// 不查 contains 直接 get 缺键会在 panic_handler loop 下 TIMEOUT（H4_missing 观测；非错编译）；须 contains 守护或 get_or_insert。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r5_hashmap_field_methods_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r5/H1_put_get.man", 20),
        ("b17r5/H2_len.man", 3),
        ("b17r5/H3_has.man", 1),
        ("b17r5/H4_guard_missing.man", 17),
        ("b17r5/H5_overwrite.man", 99),
        ("b17r5/H6_loop_put.man", 45),
        ("b17r5/H7_remove.man", 21),
        ("b17r5/H8_get_or_insert.man", 17),
        ("b17r5/H9_has_missing.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：struct 持 HashMap 字段运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH94_HASHMAP_FIELD_METHODS cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R6（B17 第六轮；GAP-25/GL-11j 错编译检测体系化（批 95；Option / Result 包装 String 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r6；exit code=返回值低 8 位）：
/// P1 Option Some→**3**；P2 Result Ok→**2**；P3 Err→**5**；P4 None→**7**；P5 Some+eq→**1**；
/// P7 Some→let mut String→push→**3**；P8 Holder 字段→**5**；P9 Ok→push→**5**；P10 Holder None→**9**。
/// 记录：`&self` 方法返回 Option<String> 字段 → E-MOVE-OUT-OF-REF；match 臂体不能是 if 表达式（E-PARSE-EXPR）；
/// string_push_str 首参须 let mut；Vec<Option<String>> for-in → E-UNSUPPORTED（非 Copy）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r6_option_result_string_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r6/P1_option_some.man", 3),
        ("b17r6/P2_result_ok.man", 2),
        ("b17r6/P3_result_err.man", 5),
        ("b17r6/P4_option_none.man", 7),
        ("b17r6/P5_option_eq.man", 1),
        ("b17r6/P7_option_push.man", 3),
        ("b17r6/P8_holder_field.man", 5),
        ("b17r6/P9_result_push.man", 5),
        ("b17r6/P10_holder_none.man", 9),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Option/Result<String> 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH95_OPTION_RESULT_STRING cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R7（B17 第七轮；GAP-25/GL-11j 错编译检测体系化（批 96；Box 包装组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r7；exit code=返回值低 8 位）：
/// X1 Box<Option>→**5**；X2 Box<Result>→**7**；X3 Box<tuple>→**34**；X4 Box<Option<Vec>>→**2**；
/// X5b Box<Vec>+box_take→**26**；X6b Box<String>+box_take+push→**5**；X8 Box<Box<i64>>→**7**；
/// X9 Box<Vec<Option>>→**2**；X11 Box<Option<String>>→**3**。
/// 记录：`string_push_str(*b,..)`/`vec_push(*b,..)` → E-TYPE-MISMATCH（*b 非可变位置；用 box_take）；
/// 元组模式 match 不支持（E-PARSE-TOKEN）；Box<tuple> 字段 b.0 可用；X12 另验 65。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r7_box_wrappers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r7/X1_box_option.man", 5),
        ("b17r7/X2_box_result.man", 7),
        ("b17r7/X3_box_tuple.man", 34),
        ("b17r7/X4_box_option_vec.man", 2),
        ("b17r7/X5b_box_vec_take.man", 26),
        ("b17r7/X6b_box_string_take.man", 5),
        ("b17r7/X8_box_box.man", 7),
        ("b17r7/X9_box_vec_option.man", 2),
        ("b17r7/X11_box_option_string.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Box 包装组合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH96_BOX_WRAPPERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R8（B17 第八轮；GAP-25/GL-11j 错编译检测体系化（批 97；嵌套 struct 字段 + 方法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r8；exit code=返回值低 8 位）：
/// N1 `o.inner.x`→**7**；N2 字段和→**73**；N3 `total()`→**9**；N4 `bump()`×2→**11**；N5 `inner_get()`→**9**；
/// N6 `Pair.p.0`→**23**；N7 `Arr.a[1]`→**2**；N8 `Inner::get()`→**9**；N9 `o.inner.x=5`→**15**。
/// 记录：嵌套 struct 字段链、&mut self 改 `self.inner.x`、&self 调 `self.inner.get()`、tuple/array 字段、
/// 显式 `o.inner.x = 5i64` 赋值均可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r8_nested_structs_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r8/N1_field_access.man", 7),
        ("b17r8/N2_field_sum.man", 73),
        ("b17r8/N3_method_total.man", 9),
        ("b17r8/N4_method_bump.man", 11),
        ("b17r8/N5_method_inner_get.man", 9),
        ("b17r8/N6_pair_field.man", 23),
        ("b17r8/N7_arr_field.man", 2),
        ("b17r8/N8_inner_method_direct.man", 9),
        ("b17r8/N9_nested_mut_field.man", 15),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：嵌套 struct 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH97_NESTED_STRUCTS cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R9（B17 第九轮；GAP-25/GL-11j 错编译检测体系化（批 98；struct 持 usize/bool/char/f64 字段 + 方法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r9；exit code=返回值低 8 位）：
/// U2 bool 字段→**1**；U3 char 字段→**1**；U4 `v[m.idx()]`→**30**；U5 f64 字段 as i64→**7**；U6 `pick()`→**5**；
/// U7 `is_x()`→**3**；U8 `t.xs[t.i]`→**6**；U9 usize 算术→**5**；V3 `let k=s.n; v[k]`→**20**。
/// ⚠ 缺陷候选（b17r9-defect/；待 Lead）：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR
/// （索引 lowering 成整个 struct 值；数组 `ar[s.n]`、`v[s.n+0usize]`、`let k=s.n;v[k]`、`v[m.idx()]` 正常）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r9_primitive_field_methods_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r9/U2_bool_field.man", 1),
        ("b17r9/U3_char_field.man", 1),
        ("b17r9/U4_method_idx.man", 30),
        ("b17r9/U5_f64_field.man", 7),
        ("b17r9/U6_pick_method.man", 5),
        ("b17r9/U7_is_x.man", 3),
        ("b17r9/U8_tab_index.man", 6),
        ("b17r9/U9_usize_arith.man", 5),
        ("b17r9/V3_let_workaround.man", 20),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：primitive 字段 struct 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH98_PRIMITIVE_FIELD_METHODS cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R10（B17 第十轮；GAP-25/GL-11j 错编译检测体系化（批 99；char 处理 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r10；exit code=返回值低 8 位）：
/// C1 match char→**1**；C2 `'a'<'b'`→**1**；C3 pop→match 'c'→**10**；C4 push_char→pop→match→**7**；
/// C5 `c=='z'`→**1**；C6 tuple char 字段→**5**；C7 struct char 字段 match→**3**；C8 `!=`→**2**；C9 `>=`→**1**。
/// 记录：match on char（字面量 + `_`）可用；char 比较 < == != >= 可用；string_pop/push_char 的 char 可用；
/// tuple/struct 的 char 字段可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r10_char_handling_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r10/C1_match_char_a.man", 1),
        ("b17r10/C2_char_cmp.man", 1),
        ("b17r10/C3_pop_match.man", 10),
        ("b17r10/C4_push_char_match.man", 7),
        ("b17r10/C5_char_if.man", 1),
        ("b17r10/C6_char_tuple.man", 5),
        ("b17r10/C7_char_struct.man", 3),
        ("b17r10/C8_char_ne.man", 2),
        ("b17r10/C9_char_ge.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：char 处理运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH99_CHAR_HANDLING cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R11（B17 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 100；Vec 变更组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r11；exit code=返回值低 8 位）：
/// W1 insert→**103**；W2 remove→**210**；W3 binary_search 命中→**12**；W4 未命中 -1→**1**；
/// W5 position→**21**；W6 reverse→**14**；W7 truncate→**12**；W8 drain→**13**；W9a extend(&b)→**44**。
/// 记录：vec_position/vec_binary_search 返回 i64（未找到 -1）；vec_remove 返回 i64；vec_drain 返回 unit；
/// vec_extend 对 Vec<i64> 需 &b / &[..] 切片（直接 b → E-TYPE-MISMATCH）；B6 Vec<P> 直传旧例对照。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r11_vec_mutation_combos_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r11/W1_insert.man", 103),
        ("b17r11/W2_remove.man", 210),
        ("b17r11/W3_binsearch.man", 12),
        ("b17r11/W4_binsearch_missing.man", 1),
        ("b17r11/W5_position.man", 21),
        ("b17r11/W6_reverse.man", 14),
        ("b17r11/W7_truncate.man", 12),
        ("b17r11/W8_drain.man", 13),
        ("b17r11/W9a_extend_amp.man", 44),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Vec 变更组合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH100_VEC_MUTATION_COMBOS cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R12（B17 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 101；布尔/循环中止条件状态机 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r12；exit code=返回值低 8 位）：
/// L1 while &&→**5**；L2 while ||→**5**；L3 while !done→**4**；L4 bool 表达式→**1**；
/// L5 continue→**15**；L6 偶数累加→**20**；L7 嵌套 found 标志→**23**；L8 != →**6**；L9 &&/|| 混合→**1**。
/// 记录：while 条件 &&/||/!/==/!= 可用；bool 标志须 let mut；break/continue；嵌套 break + 标志可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r12_loop_flag_boolean_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r12/L1_while_and.man", 5),
        ("b17r12/L2_while_or.man", 5),
        ("b17r12/L3_flag_break.man", 4),
        ("b17r12/L4_bool_expr.man", 1),
        ("b17r12/L5_continue.man", 15),
        ("b17r12/L6_even_sum.man", 20),
        ("b17r12/L7_nested_flag_break.man", 23),
        ("b17r12/L8_not_equal.man", 6),
        ("b17r12/L9_and_or_mix.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：布尔/循环状态机运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH101_LOOP_FLAG_BOOLEAN cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R13（B17 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 102；关联函数 `P::fn` + 方法链 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r13；exit code=返回值低 8 位）：
/// A1 `P::zero()+5`→**5**；A2 `P::new(3).sum()`→**9**；A3 `P::new(4).sum()+10`→**22**；A5 `P::plus(5)`→**15**；
/// A6 `P::from_sum(3,4)` 字段→**82**；A7 `P::is_even(4)`→**1**；A8 `P::total(v)`→**6**；A9 loop 内关联函数→**18**；
/// A10 `P::from_sum(1,2).sum()`→**5**。
/// 记录：无 self 的关联函数 `P::zero()`、`P::new(x)` 返回 struct 后方法链、关联函数互调 `P::base()`、
/// Vec 参数、bool 返回、循环内调用均可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r13_assoc_functions_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r13/A1_zero.man", 5),
        ("b17r13/A2_new_sum.man", 9),
        ("b17r13/A3_make_chain.man", 22),
        ("b17r13/A5_plus_base.man", 15),
        ("b17r13/A6_from_sum.man", 82),
        ("b17r13/A7_is_even.man", 1),
        ("b17r13/A8_total_vec.man", 6),
        ("b17r13/A9_loop_new.man", 18),
        ("b17r13/A10_nested_chain.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：关联函数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH102_ASSOC_FUNCTIONS cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R14（B17 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 103；enum payload/方法/容器 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r14；exit code=返回值低 8 位）：
/// E5 `C::B.code()`→**2**；E6 `match E::N(5)`→**10**；E7 `C::D.code()+C::A.code()`→**5**；
/// G4 `Vec<E>` for-in→**4**；G5 `Option<E>`→**6**；G6 String payload→**4**；G7 tuple payload→**34**；
/// G8 struct 字段 enum→**10**；G9 match `_` 通配→**7**。
/// 记录：enum 方法 `&self`+`match *self`、unit variant 值后方法调用、i64/String/tuple payload、
/// Vec<E>/Option<E>/struct 字段 enum、通配 `_` 可用；**enum 关联函数 `E::tag()` 不支持 → E-VARIANT-UNKNOWN**
/// （对照 struct 关联函数 P::new 可用，B17-R13）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r14_enum_payload_methods_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r14/E5_color_code.man", 2),
        ("b17r14/E6_enum_match_field.man", 10),
        ("b17r14/E7_color_chain.man", 5),
        ("b17r14/G4_enum_in_vec.man", 4),
        ("b17r14/G5_enum_option.man", 6),
        ("b17r14/G6_enum_string.man", 4),
        ("b17r14/G7_enum_tuple.man", 34),
        ("b17r14/G8_enum_in_struct.man", 10),
        ("b17r14/G9_match_wildcard.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：enum payload/方法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH103_ENUM_PAYLOAD_METHODS cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R15（B17 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 104；递归函数 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r15；exit code=返回值低 8 位）：
/// R1 fact(5)→**120**；R2 fib(10)→**55**；R3 sum_to(10)→**55**；R4 gcd(48,18)→**6**；R5 pow2(7)→**128**；
/// R6 fact(4)+fib(6)→**32**；R7 互递归 is_even(10)→**1**；R8 sum_acc(10,0)→**55**；R9 loop 内 fact→**33**。
/// 记录：自递归/互递归（is_even↔is_odd，前向引用后定义函数）/尾递归累加器/循环内递归/递归返回 bool 可用；
/// exit code 低 8 位截断（pow2(10)/4=256 观测 0）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r15_recursion_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r15/R1_fact5.man", 120),
        ("b17r15/R2_fib10.man", 55),
        ("b17r15/R3_sum10.man", 55),
        ("b17r15/R4_gcd.man", 6),
        ("b17r15/R5_pow2.man", 128),
        ("b17r15/R6_fact_sum.man", 32),
        ("b17r15/R7_mutual_even.man", 1),
        ("b17r15/R8_sum_acc.man", 55),
        ("b17r15/R9_loop_fact.man", 33),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：递归函数运行值应恒为 {want}"
            );
        }
    }
    println!("B17_BATCH104_RECURSION cases={} opt_levels=4", cases.len());
}

/// B17-R16（B17 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 105；`?` 操作符 / Result 提前返回 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r16；exit code=返回值低 8 位）：
/// Q1 Ok→**12**；Q2 Err→**99**；Q3 链式→**13**；Q5 loop 内 `?`→**18**；Q6 loop 内 Err→**99**；
/// Q7 串行 `?`→**11**；Q8 `Result<String,i64>` 的 `?`→**3**；Q9 嵌套 Err→**99**；Q10 映射→**1**。
/// 记录：`expr?`（`let v: i64 = add(x)?`）在返回 Result<_,E> 的函数内；Ok 取 T、Err 提前返回；
/// 链式/循环/嵌套/`Result<String,i64>` 可用；v1 无 From 转换。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r16_try_operator_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r16/Q1_try_ok.man", 12),
        ("b17r16/Q2_try_err.man", 99),
        ("b17r16/Q3_try_chain.man", 13),
        ("b17r16/Q5_try_loop.man", 18),
        ("b17r16/Q6_try_loop_err.man", 99),
        ("b17r16/Q7_try_serial.man", 11),
        ("b17r16/Q8_try_string.man", 3),
        ("b17r16/Q9_try_nested_err.man", 99),
        ("b17r16/Q10_try_bool_map.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：? 操作符运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH105_TRY_OPERATOR cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R17（B17 第十七轮；GAP-25/GL-11j 错编译检测体系化（批 106；const / static 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r17；exit code=返回值低 8 位）：
/// C1 const→**10**；C2 派生 const→**7**；C3 const 循环上界→**6**；C4 const bool→**1**；C5 const 算术→**15**；
/// S1 static `*X`→**5**；S4 `*X+7`→**12**；S5 static bool `*ON`→**1**；S6 两 static→**6**。
/// 记录：const i64/bool/char/f64/usize、派生、实参、Vec 下标可用；static 读须解引用 `*X`（裸 static 名是地址 →
/// E-TYPE-MISMATCH）；`unsafe { … }` 表达式块 → E-PARSE-EXPR；`if` 作表达式 → E-PARSE-EXPR；C6-C9 另验。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r17_const_static_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r17/C1_const_val.man", 10),
        ("b17r17/C2_const_derived.man", 7),
        ("b17r17/C3_const_loop.man", 6),
        ("b17r17/C4_const_bool.man", 1),
        ("b17r17/C5_const_add.man", 15),
        ("b17r17/S1_static_star.man", 5),
        ("b17r17/S4_static_add.man", 12),
        ("b17r17/S5_static_bool.man", 1),
        ("b17r17/S6_static_two.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：const/static 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH106_CONST_STATIC cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R18（B17 第十八轮；GAP-25/GL-11j 错编译检测体系化（批 107；bool 容器/字段/匹配 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r18；exit code=返回值低 8 位）：
/// B1 `Vec<bool>`→**2**；B2 `Option<bool>`→**1**；B3 `Result<bool,i64>`→**0**；B4 match bool→**1**；
/// B5 tuple bool 字段→**5**；B6 struct `Flag{on,n}`→**7**；B7 `[bool;3]`→**2**；B8 函数返回 bool→**1**；
/// B9 `!b`→**2**。
/// 记录：Vec<bool>/Option<bool>/Result<bool,i64>/match bool（true 臂 + `_`）/tuple+struct+array bool 字段/
/// 函数返回 bool/`!b` 可用；B10 `Vec<bool>` len 另验 12。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r18_bool_container_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r18/B1_vec_bool.man", 2),
        ("b17r18/B2_option_bool.man", 1),
        ("b17r18/B3_result_bool.man", 0),
        ("b17r18/B4_match_bool.man", 1),
        ("b17r18/B5_tuple_bool.man", 5),
        ("b17r18/B6_struct_bool.man", 7),
        ("b17r18/B7_arr_bool.man", 2),
        ("b17r18/B8_fn_bool.man", 1),
        ("b17r18/B9_not_bool.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：bool 容器/字段/匹配运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH107_BOOL_CONTAINER cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R19（B17 第十九轮；GAP-25/GL-11j 错编译检测体系化（批 108；栈/队列/排序/双指针 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r19；exit code=返回值低 8 位）：
/// V1 栈弹空→**15**；V2 栈顶下标→**9**；V3 冒泡排序→**14**；V4 队列出队→**6**；V5 vec_set→**99**；
/// V6 嵌套对数→**6**；V7 双指针反转→**41**；V8 while+vec_get→**18**；V9 倒计数→**15**。
/// 记录：while 弹空/`v[vec_len(v)-1usize]`/`[i64;4]` 冒泡与双指针/`vec_remove(v,0)` 队列/vec_set/vec_get 可用；
/// 函数参数默认不可变（fn fill(v: Vec<i64>) 内 vec_push → E-TYPE-MISMATCH）；无 panic_handler → E-NO-PANIC-HANDLER。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r19_algorithms_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r19/V1_stack_sum.man", 15),
        ("b17r19/V2_top_index.man", 9),
        ("b17r19/V3_bubble_sort.man", 14),
        ("b17r19/V4_queue_sum.man", 6),
        ("b17r19/V5_vec_set.man", 99),
        ("b17r19/V6_nested_pairs.man", 6),
        ("b17r19/V7_two_pointer.man", 41),
        ("b17r19/V8_while_get.man", 18),
        ("b17r19/V9_countdown.man", 15),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：栈/队列/排序/双指针运行值应恒为 {want}"
            );
        }
    }
    println!("B17_BATCH108_ALGORITHMS cases={} opt_levels=4", cases.len());
}

/// B17-R20（B17 第二十轮；GAP-25/GL-11j 错编译检测体系化（批 109；f64 运算/循环/struct 方法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r20；exit code=返回值低 8 位）：
/// F1 add→**4**；F2 mul→**3**；F3 cmp→**1**；F4 loop 累加→**10**；F5 (-7.0)/2.0 as i64→**7**；
/// F6 struct xi()→**13**；F7 eq→**1**；F8 `3i64 as f64 * 1.5`→**4**；F9 struct sumi()→**10**。
/// 记录：f64 加减乘除/比较、i64 as f64 与 f64 as i64（向零截断）、while 累加、struct f64 字段方法、
/// Option<f64> match 可用；F10 另验 2。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r20_f64_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r20/F1_add.man", 4),
        ("b17r20/F2_mul.man", 3),
        ("b17r20/F3_cmp.man", 1),
        ("b17r20/F4_loop_sum.man", 10),
        ("b17r20/F5_neg_div.man", 7),
        ("b17r20/F6_struct.man", 13),
        ("b17r20/F7_eq.man", 1),
        ("b17r20/F8_cast.man", 4),
        ("b17r20/F9_struct_sum.man", 10),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：f64 运行值应恒为 {want}"
            );
        }
    }
    println!("B17_BATCH109_F64 cases={} opt_levels=4", cases.len());
}

/// B17-R21（B17 第二十一轮；GAP-25/GL-11j 错编译检测体系化（批 110；元组解构 `let (a,b)` 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r21；exit code=返回值低 8 位）：
/// D1 `(a,b)=(3,4)`→**34**；D2 交换新名→**21**；D3 嵌套带标注→**123**；D4 函数返回解构→**56**；
/// D5 while 内解构→**9**；D6 三元组→**123**；D7 嵌套带标注 `(a,(b,c))`→**15**；D8 `_` 通配→**7**；
/// D9 无标注+带标注→**97**。
/// 记录：嵌套元组模式需显式类型标注（无标注 → E-TYPE-MISMATCH）；同作用域重名 → E-RESOLVE-DUPLICATE；
/// 块表达式 `let b = { … }` → E-PARSE-EXPR；D11 `for (k,v) in Vec<(i64,i64)>` 另验 46。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r21_tuple_destructure_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r21/D1_let_tuple.man", 34),
        ("b17r21/D2_swap_blk.man", 21),
        ("b17r21/D3_nested.man", 123),
        ("b17r21/D4_fn_ret.man", 56),
        ("b17r21/D5_loop.man", 9),
        ("b17r21/D6_triple.man", 123),
        ("b17r21/D7_nested_typed.man", 15),
        ("b17r21/D8_wildcard.man", 7),
        ("b17r21/D9_typed_after.man", 97),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：元组解构运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH110_TUPLE_DESTRUCTURE cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R22（B17 第二十二轮；GAP-25/GL-11j 错编译检测体系化（批 111；struct 值语义/容器元素 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r22；exit code=返回值低 8 位）：
/// T1 值拷贝 `b.x=9` 不影响 `a.x` → **19**；T2 `Vec<Pt>` 元素字段→**3**；T3 `v[0].x=9` 可写→**9**；
/// T4 `Option<Pt>`→**5**；T5 `Result<Pt,i64>`→**12**；T6 `[Pt;2]` 字段→**4**；T7 按值传参→**7**；
/// T8 返回 struct 后 `.x` 链→**8**；T9 tuple 内 struct `t.0.x+t.1`→**6**。
/// 记录：struct 值拷贝语义（修改拷贝不改原值）、Vec/数组/Option/Result/tuple 容器元素字段访问与写可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r22_struct_value_container_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r22/T1_copy.man", 19),
        ("b17r22/T2_vec_field.man", 3),
        ("b17r22/T3_vec_field_assign.man", 9),
        ("b17r22/T4_option_pt.man", 5),
        ("b17r22/T5_result_pt.man", 12),
        ("b17r22/T6_arr_field.man", 4),
        ("b17r22/T7_fn_param.man", 7),
        ("b17r22/T8_fn_ret_chain.man", 8),
        ("b17r22/T9_tuple_pt.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：struct 值语义/容器元素运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH111_STRUCT_VALUE_CONTAINER cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R23（B17 第二十三轮；GAP-25/GL-11j 错编译检测体系化（批 112；多参数/混合类型调用 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r23；exit code=返回值低 8 位）：
/// M1 sum8(1..8)→**36**；M2 sum9 加权 285→**29**（低 8 位）；M3 mix→**24**；M4 mix2→**103**；
/// M5 mix 全假→**7**；M6 嵌套 sum8→sum9 %100→**60**；M7 while 内 sum8→**48**；M8 负数 mix→**93**；
/// M9 sum8(…,5)→**5**。
/// 记录：8/9 个 i64 参数；混合参数（struct+tuple+bool+char+f64+i64）；嵌套调用；循环内多参调用可用；
/// exit code 低 8 位截断；局部累加须 let mut（E-ASSIGN-IMMUTABLE）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r23_many_args_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r23/M1_sum8.man", 36),
        ("b17r23/M2_sum9w.man", 29),
        ("b17r23/M3_mix.man", 24),
        ("b17r23/M4_mix2.man", 103),
        ("b17r23/M5_mix_flag_false.man", 7),
        ("b17r23/M6_nested_call.man", 60),
        ("b17r23/M7_loop_many.man", 48),
        ("b17r23/M8_mix_ret_neg.man", 93),
        ("b17r23/M9_sum8_zero.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：多参数/混合类型调用运行值应恒为 {want}"
            );
        }
    }
    println!("B17_BATCH112_MANY_ARGS cases={} opt_levels=4", cases.len());
}

/// B17-R24（B17 第二十四轮；GAP-25/GL-11j 错编译检测体系化（批 113；`loop` + 函数指针 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r24；exit code=返回值低 8 位）：
/// L1 `loop`+break→**6**；L2 `loop`+continue→**9**；L7 嵌套 loop→**6**；L9 loop 内调函数→**15**；
/// L4 局部函数指针变量→**7**；L5 函数指针传参 `twice(add3,1)`→**7**；L10 返回函数指针 `mk()`→**5**；
/// L12 `apply(mul2, add3, 1)`→**8**；L13 `apply(add3, mul2, 5)`→**13**。
/// 记录：`loop { break; continue }`、嵌套 loop、`fn(i64) -> i64` 函数指针（须写 `->`）局部/参数/返回/间接调用可用；
/// 限制：`for ..=` 不支持；match guard 不支持；`Box<List>` 递归 enum E-UNSUPPORTED；struct 字段函数指针
/// `o.f()` E-METHOD-NOT-FOUND；数组元素 `fs[i]()` E-RESOLVE-NOT-CALLABLE。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r24_loop_fnptr_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r24/L1_loop_break.man", 6),
        ("b17r24/L2_loop_continue.man", 9),
        ("b17r24/L7_loop_nested.man", 6),
        ("b17r24/L9_loop_fnptr.man", 15),
        ("b17r24/L4_fnptr_var.man", 7),
        ("b17r24/L5_fnptr_param.man", 7),
        ("b17r24/L10_fnptr_ret.man", 5),
        ("b17r24/L12_apply2.man", 8),
        ("b17r24/L13_fnptr_arg_second.man", 13),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：loop/函数指针运行值应恒为 {want}"
            );
        }
    }
    println!("B17_BATCH113_LOOP_FNPTR cases={} opt_levels=4", cases.len());
}

/// B17-R25（B17 第二十五轮；GAP-25/GL-11j 错编译检测体系化（批 114；位运算 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r25；exit code=返回值低 8 位）：
/// B1 `255 & 15`→**15**；B2 `8 | 3`→**11**；B3 `10 ^ 6`→**12**；B4 `1 << 5`→**32**；B5 `64 >> 2`→**16**；
/// B6 `(1<<4)|(1<<2)|1`→**21**；B7 while 奇数计数→**3**；B8 `(10 >> 1) & 1`→**1**；B9 `0xFF & 0x0F`→**15**。
/// 记录：i64 `&`/`|`/`^`/`<<`/`>>`、十六进制字面量、`i & 1 == 1`、位提取可用；
/// 限制：`!x` 对 i64 → E-TYPE-MISMATCH（! 须 bool）；HashMap<String,i64> → E-UNSUPPORTED（仅 HashMap<i64,i64>）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r25_bitwise_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r25/B1_and.man", 15),
        ("b17r25/B2_or.man", 11),
        ("b17r25/B3_xor.man", 12),
        ("b17r25/B4_shl.man", 32),
        ("b17r25/B5_shr.man", 16),
        ("b17r25/B6_mask.man", 21),
        ("b17r25/B7_odd_count.man", 3),
        ("b17r25/B8_bit_extract.man", 1),
        ("b17r25/B9_hex.man", 15),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：位运算运行值应恒为 {want}"
            );
        }
    }
    println!("B17_BATCH114_BITWISE cases={} opt_levels=4", cases.len());
}

/// B17-R26（B17 第二十六轮；GAP-25/GL-11j 错编译检测体系化（批 115；容器组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r26；exit code=返回值低 8 位）：
/// X1 `Vec<Option<i64>>` for-in match→**3**；X10 `Vec<Option<i64>>` vec_get→**8**；X2 `Option<Vec<i64>>`→**2**；
/// X3 `Result<Vec<i64>,i64>`→**5**；X4 struct 持 `[i64;3]`→**12**；X8 `b.a[1]=20`→**34**；X5 `[(i64,i64);2]`→**14**；
/// X6 `(Vec<i64>, i64)`→**9**；X9 函数返回 `Vec<i64>`→**9**。
/// 记录：Vec<Option<i64>>、Option<Vec<i64>>、Result<Vec<i64>,i64>、struct 数组字段读写、数组元组、tuple 含 Vec、
/// 返回 Vec 可用；限制：`Vec<Vec<i64>>` → E-UNSUPPORTED（元素非 Copy；vec_get 会双 free）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r26_container_combo_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r26/X1_vec_option.man", 3),
        ("b17r26/X10_vec_option_none.man", 8),
        ("b17r26/X2_option_vec.man", 2),
        ("b17r26/X3_result_vec.man", 5),
        ("b17r26/X4_struct_arr.man", 12),
        ("b17r26/X8_bag_arr_field.man", 34),
        ("b17r26/X5_arr_tuple.man", 14),
        ("b17r26/X6_tuple_vec.man", 9),
        ("b17r26/X9_vec_ret_method.man", 9),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：容器组合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH115_CONTAINER_COMBO cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R27（B17 第二十七轮；GAP-25/GL-11j 错编译检测体系化（批 116；嵌套循环 + 二维数组/矩阵 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r27；exit code=返回值低 8 位）：
/// N1 双 Vec for-in 交叉积→**21**；N2 嵌套范围→**22**；N3 `[[i64;2];2]` 索引→**3**；
/// N4 2×2 矩阵乘 1922→**130**（低 8 位）；N5 三重 while→**12**；N6 嵌套 for+break→**3**；
/// N7 Vec 点积→**32**；N8 内层上界依赖外层→**6**；N9 嵌套 for 解构元组→**14**。
/// 记录：双 Vec 嵌套 for-in、嵌套范围、二维数组 `[[i64;2];2]`、矩阵乘、三重 while、内层 break、
/// vec_get 点积、内层上界依赖外层、for (k,x) 解构可用；exit code 低 8 位截断（1922→130）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r27_nested_loops_matrix_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r27/N1_nested_for_vec.man", 21),
        ("b17r27/N2_nested_range.man", 22),
        ("b17r27/N3_matrix_index.man", 3),
        ("b17r27/N4_matrix_mul.man", 130),
        ("b17r27/N5_triple.man", 12),
        ("b17r27/N6_nested_break.man", 3),
        ("b17r27/N7_dot.man", 32),
        ("b17r27/N8_nested_cond.man", 6),
        ("b17r27/N9_nested_tuple.man", 14),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：嵌套循环/二维数组运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH116_NESTED_LOOPS_MATRIX cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R28（B17 第二十八轮；GAP-25/GL-11j 错编译检测体系化（批 117；Vec/String 容量·保留·交换删除 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r28；exit code=返回值低 8 位）：
/// R1 `vec_retain` 偶数→**6**；R2 `vec_swap_remove(v,1)`→**24**；R3 `vec_truncate`→**22**；
/// R4 `vec_with_capacity(8)`→**1**；R5 `vec_reserve(v,100)`→**1**；R6 `vec_clear`→**0**；
/// R7 truncate+`vec_shrink_to_fit`→**1**；R8 `vec_try_reserve(v,10)`→**1**；R9 `string_reserve`/`string_capacity`→**1**。
/// 记录：`vec_retain` 闭包须写 `|x: i64| -> bool { … }`（不写返回类型 → E-PARSE-TYPE）；swap_remove 返回被删元素；
/// truncate/with_capacity/capacity/reserve/try_reserve/clear/shrink_to_fit/string_reserve/string_capacity 可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r28_vec_string_capacity_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r28/R1_retain.man", 6),
        ("b17r28/R2_swap_remove.man", 24),
        ("b17r28/R3_truncate.man", 22),
        ("b17r28/R4_with_capacity.man", 1),
        ("b17r28/R5_reserve.man", 1),
        ("b17r28/R6_clear.man", 0),
        ("b17r28/R7_shrink.man", 1),
        ("b17r28/R8_try_reserve.man", 1),
        ("b17r28/R9_str_capacity.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Vec/String 容量/保留运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH117_VEC_STRING_CAPACITY cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R29（B17 第二十九轮；GAP-25/GL-11j 错编译检测体系化（批 118；`str_*` 搜索/裁剪 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r29；exit code=返回值低 8 位）：
/// F1 `str_find`→**6**；F2 `str_rfind`→**3**；F3 `str_contains`→**1**；F4 `str_starts_with`→**1**；
/// F5 `str_ends_with`→**1**；F6 未找到 -1→**9**；F8 find/rfind→**14**；F9 `str_trim`+`str_eq`→**1**；
/// F10 `!str_contains`→**5**。
/// 记录：str_find（未找到 -1）、str_rfind、str_contains、str_starts_with、str_ends_with、str_trim（去 ASCII 空白）、
/// str_eq 可用；限制：`str_len` 不存在 → E-RESOLVE-UNDEFINED（String 用 string_len；&str 用 str_eq 比较）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r29_str_search_trim_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r29/F1_find.man", 6),
        ("b17r29/F2_rfind.man", 3),
        ("b17r29/F3_contains.man", 1),
        ("b17r29/F4_starts.man", 1),
        ("b17r29/F5_ends.man", 1),
        ("b17r29/F6_neg.man", 9),
        ("b17r29/F8_find2.man", 14),
        ("b17r29/F9_trim_eq.man", 1),
        ("b17r29/F10_not_contains.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：str 搜索/裁剪运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH118_STR_SEARCH_TRIM cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R30（B17 第三十轮；GAP-25/GL-11j 错编译检测体系化（批 119；enum 复杂载荷 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r30；exit code=返回值低 8 位）：
/// E1 `Val::S("abc")`→**3**；E2 `Val::V([1,2])`→**12**；E3 `Val::N(7)`→**14**；E4 `EP::P(Pt)`→**34**；
/// E5 `Pair::Two("abc","de")`→**5**；E6 struct 持 `Val::S`→**14**；E7 `EP::T((5,6))`→**56**；
/// E8 match 返回 String→**4**；E9 `Mix::M(2,"hello")`→**25**。
/// 记录：enum 载荷 String/Vec<i64>/struct/tuple/多字段、match 移出载荷、match 返回 String、enum 作 struct 字段/返回值可用；
/// 限制：Vec<Val> for-in → E-UNSUPPORTED（非 Copy）；for &v + match *x → E-MOVE-OUT-OF-REF；
/// 嵌套模式 Option::Some(Val::N(n)) → E-PARSE-TOKEN；match 臂 `{}` 块 → E-PARSE-EXPR。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r30_enum_payload_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r30/E1_enum_string.man", 3),
        ("b17r30/E2_enum_vec.man", 12),
        ("b17r30/E3_enum_n.man", 14),
        ("b17r30/E4_enum_struct.man", 34),
        ("b17r30/E5_pair_strings.man", 5),
        ("b17r30/E6_holder_val.man", 14),
        ("b17r30/E7_ep_tuple.man", 56),
        ("b17r30/E8_match_string_ret.man", 4),
        ("b17r30/E9_mix.man", 25),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：enum 复杂载荷运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH119_ENUM_PAYLOAD cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R31（B17 第三十一轮；GAP-25/GL-11j 错编译检测体系化（批 120；数论/数字算法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r31；exit code=返回值低 8 位）：
/// A1 digit sum 12345→**15**；A2 反转 123→321 %100→**21**；A3 数位个数→**5**；A4 循环 gcd→**6**；
/// A5 is_prime(29)→**1**；A6 5!→**120**；A7 循环 fib(10)→**55**；A8 平方和→**30**；A9 collatz(6)→**8**。
/// 记录：while 内 `%`/`/`（i64 整除）、`d*d<=n` 试除 + break、`while b != 0` 辗转相除、3n+1、累乘/累加可用；
/// exit code 低 8 位截断（321→21）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r31_number_algorithms_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r31/A1_digit_sum.man", 15),
        ("b17r31/A2_reverse.man", 21),
        ("b17r31/A3_count_digits.man", 5),
        ("b17r31/A4_gcd_loop.man", 6),
        ("b17r31/A5_is_prime.man", 1),
        ("b17r31/A6_fact_loop.man", 120),
        ("b17r31/A7_fib_loop.man", 55),
        ("b17r31/A8_squares.man", 30),
        ("b17r31/A9_collatz.man", 8),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数论/数字算法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH120_NUMBER_ALGORITHMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R32（B17 第三十二轮；GAP-25/GL-11j 错编译检测体系化（批 121；状态机 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r32；exit code=返回值低 8 位）：
/// S1 toggle→**1**；S2 Light 7 步→**2**；S3 状态码累加→**12**；S4 Light 3 步→**1**；S5 Cnt 步数→**5**；
/// S6 Run 计数→**12**；S7 直到 Red→**21**；S8 On 次数→**3**；S9 struct 字段状态→**2**。
/// 记录：enum 状态 + `fn f(s:S) S` 转移函数（返回类型不写 `->`；写 `->` → E-PARSE-TYPE）、`while !is_done(c)`、
/// `if match s {…}`、struct 字段存 enum + `&mut self` tick、`Vec<Light>` 历史可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r32_state_machine_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r32/S1_toggle.man", 1),
        ("b17r32/S2_light7.man", 2),
        ("b17r32/S3_sum_codes.man", 12),
        ("b17r32/S4_light3.man", 1),
        ("b17r32/S5_cnt_steps.man", 5),
        ("b17r32/S6_cnt_final.man", 12),
        ("b17r32/S7_light_until_red.man", 21),
        ("b17r32/S8_sw_multi.man", 3),
        ("b17r32/S9_struct_state.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：状态机运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH121_STATE_MACHINE cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R33（B17 第三十三轮；GAP-25/GL-11j 错编译检测体系化（批 122；String 算法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r33；exit code=返回值低 8 位）：
/// T1 构建+reverse 比较→**1**；T2 回文→**1**；T3 pop 计数 'a'→**3**；T4 replace→**1**；T5 push_str→**1**；
/// T6 insert/remove→**2**；T7 reverse 两次→**1**；T8 truncate+push_char→**1**；T9 pop 计数 + 'a' 命中→**14**。
/// 记录：循环 push_char/push_str、string_reverse(&s)、string_eq、string_pop（返回值须使用，否则 W-UNUSED-VARIABLE）、
/// string_replace、string_insert/remove、string_truncate、string_len（u64 与 usize 比较）可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r33_string_algorithms_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r33/T1_build_reverse.man", 1),
        ("b17r33/T2_palindrome.man", 1),
        ("b17r33/T3_count_a.man", 3),
        ("b17r33/T4_replace.man", 1),
        ("b17r33/T5_push_str.man", 1),
        ("b17r33/T6_insert_remove.man", 2),
        ("b17r33/T7_reverse_twice.man", 1),
        ("b17r33/T8_trunc_push.man", 1),
        ("b17r33/T9_pop_count.man", 14),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：String 算法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH122_STRING_ALGORITHMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R34（B17 第三十四轮；GAP-25/GL-11j 错编译检测体系化（批 123；char→i64 转换 + 字符分类 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r34；exit code=返回值低 8 位）：
/// C1 `'a' as i64 - 90`→**7**；C2 `'z'-'a'`→**25**；C3 `'7'-'0'`→**7**；C4 char 比较→**2**；
/// C5 `'A' as i64`→**65**；C6 `'0' as i64 - 40`→**8**；C7 pop 求和→**95**；C8 数小写→**5**；C9 数数字→**3**。
/// 记录：`char as i64`、char 比较（>=/<=/==）、`string_pop` 循环内字符分类、数字字符转值可用；
/// 限制：`i64 as char` → E-CAST-INVALID（as 允许整数→整数/整数→浮点/浮点→浮点/指针→整数/指针→指针/bool,char→整数；无整数→char）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r34_char_cast_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r34/C1_char_i64.man", 7),
        ("b17r34/C2_delta.man", 25),
        ("b17r34/C3_digit.man", 7),
        ("b17r34/C4_char_cmp.man", 2),
        ("b17r34/C5_upper_val.man", 65),
        ("b17r34/C6_zero.man", 8),
        ("b17r34/C7_pop_sum.man", 95),
        ("b17r34/C8_count_lower.man", 5),
        ("b17r34/C9_count_digits.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：char→i64/字符分类运行值应恒为 {want}"
            );
        }
    }
    println!("B17_BATCH123_CHAR_CAST cases={} opt_levels=4", cases.len());
}

/// B17-R35（B17 第三十五轮；**P-462 修复回归（D429：GAP-25/GL-11j P1 codegen bug 必修）**）：
/// V1–V7（7 形×4 O 级、stderr 空；归档 `b17r35-p462/`）——**带投影的裸字段作 Vec 下标**：
/// V1 `v[s.n]`→**20**；V2 `v[tt.0]`→**20**；V3 `v[s.i.n]`→**20**；V4 `v[a[1]]`→**20**；
/// V5 `v[s.n] = 99i64` 后读→**99**；V6 `while s.n < 2` 累加 `v[s.n]`→**30**；V7 `v[s.n].x`（`Vec<Pt>`）→**20**。
/// 修前 7 形均 `--check` 通过、clang invalid IR（exit 1）；修复后 4 O 级一致。
/// 修复点：`crates/l-mir/src/lower.rs` Vec/切片下标两处改用 `lower_array_index(index)` 物化带投影下标，
/// 边界检查与 `Projection::Index.index` 用 `idx_local`（旧代码用 `idx_place.local` 根局部）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；不关 IR-83、不 waiver；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r35_p462_field_index_regression() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r35-p462/V1_simple_struct_index.man", 20),
        ("b17r35-p462/V2_tuple_field_index.man", 20),
        ("b17r35-p462/V3_nested_struct_field.man", 20),
        ("b17r35-p462/V4_array_elem_index.man", 20),
        ("b17r35-p462/V5_write_field_index.man", 99),
        ("b17r35-p462/V6_loop_field_index.man", 30),
        ("b17r35-p462/V7_struct_elem_field.man", 20),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：P-462 投影下标回归值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_R35_P462_FIELD_INDEX_REGRESSION cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R36（B17 第三十六轮；GAP-25/GL-11j 错编译检测体系化（批 124；字符串数字解析 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r36；exit code=返回值低 8 位）：
/// N1 `parse("123")`→**123**；N2 `"42"`→**42**；N3 `"9"`→**9**；N4 digit sum→**15**；
/// N5 pop 反序 123→321 %100→**21**；N6 `parse("12")+parse("34")`→**46**；N7 `"100"`→**100**；
/// N8 `"250"`→**250**；N9 `parse("42") > parse("7")`→**1**。
/// 记录：`fn parse(s: &str) i64`（返回类型不写 `->`；&str 参数接受 `&s` 与字面量）；string_from(&str)、string_pop、
/// char→i64 `-'0'`、位权累加/反序累加、parse 结果算术/比较可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r36_string_parse_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r36/N1_parse123.man", 123),
        ("b17r36/N2_parse42.man", 42),
        ("b17r36/N3_parse9.man", 9),
        ("b17r36/N4_digit_sum.man", 15),
        ("b17r36/N5_reverse.man", 21),
        ("b17r36/N6_sum_parsed.man", 46),
        ("b17r36/N7_parse100.man", 100),
        ("b17r36/N8_parse250.man", 250),
        ("b17r36/N9_compare.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：字符串数字解析运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH124_STRING_PARSE cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R37（B17 第三十七轮；GAP-25/GL-11j 错编译检测体系化（批 125；整数 match 分派 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r37；exit code=返回值低 8 位）：
/// M1 `match 2`→**30**；M2 `match -1`→**7**；M3 1..=15 取模分派→**53**；M4 10 臂→**8**；M5 `match x*2`→**2**；
/// M6 `_` 兜底→**42**；M7 bool match（带 `_`）→**11**；M8 函数内 match 循环→**132**；M9 嵌套 match→**3**。
/// 记录：负字面量模式、取模分派、10 臂、表达式 scrutinee、bool match（须 `_`）、嵌套 match 可用；
/// 限制：bool match 无 `_` → E-MATCH-NON-EXHAUSTIVE；元组模式 `(a,b) =>` → E-PARSE-TOKEN。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r37_match_dispatch_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r37/M1_match_literal.man", 30),
        ("b17r37/M2_match_negative.man", 7),
        ("b17r37/M3_fizz_dispatch.man", 53),
        ("b17r37/M4_match_ten_arms.man", 8),
        ("b17r37/M5_match_expr.man", 2),
        ("b17r37/M6_match_fallback.man", 42),
        ("b17r37/M7_match_bool.man", 11),
        ("b17r37/M8_match_fn.man", 132),
        ("b17r37/M9_nested_match.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：整数 match 分派运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH125_MATCH_DISPATCH cases={} opt_levels=4",
        cases.len()
    );
}

/// B17-R38（B17 第三十八轮；GAP-25/GL-11j 错编译检测体系化（批 126；if/else-if 链 + 嵌套条件 + 短路布尔 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r38；exit code=返回值低 8 位）：
/// I1 else-if 链→**3**；I2 else 单分支→**2**；I3 嵌套 if→**3**；I4 短路守卫 `i<2 && v[i]`（i=5，不 trap）→**9**；
/// I5 grade 链在循环→**6**；I6 `!ok`→**7**；I7 比较链→**2**；I8 while+if/else 累加→**33**；I9 5 层链→**55**。
/// 记录：赋值+末尾 return 形式的 else-if 链、嵌套 if、`&&`/`||` 短路（越界下标不求值）、`!ok`、比较链、while 内 if 可用；
/// 旧已知限制：各分支直接 return → E-MISSING-RETURN（非错编译）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r38_if_chain_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r38/I1_else_if_chain.man", 3),
        ("b17r38/I2_else_only.man", 2),
        ("b17r38/I3_nested_if.man", 3),
        ("b17r38/I4_short_circuit_guard.man", 9),
        ("b17r38/I5_chain_in_loop.man", 6),
        ("b17r38/I6_not_if.man", 7),
        ("b17r38/I7_compare_chain.man", 2),
        ("b17r38/I8_while_if_accum.man", 33),
        ("b17r38/I9_deep_chain.man", 55),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：if/else-if 链运行值应恒为 {want}"
            );
        }
    }
    println!("B17_BATCH126_IF_CHAIN cases={} opt_levels=4", cases.len());
}

/// B17-R39（B17 第三十九轮；GAP-25/GL-11j 错编译检测体系化（批 127；HashMap 算法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b17r39；exit code=返回值低 8 位）：
/// H1 频次统计→**23**；H2 len+contains→**21**；H3 remove→bool + len→**11**；H4 keys 和→**3**；
/// H5 entries 和→**33**；H6 get_or_insert→**20**；H7 两键计数→**21**；H8 remove 后 keys→**42**；H9 distinct→**3**。
/// 记录：hashmap_new/insert/get/contains/len/remove(→bool)/keys(Vec<i64>)/entries(Vec<(i64,i64)>)/get_or_insert 可用；
/// 限制：hashmap_remove 结果当 i64 用 → E-TYPE-MISMATCH（返回 bool）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B17 非 B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b17_r39_hashmap_algorithms_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b17r39/H1_freq_count.man", 23),
        ("b17r39/H2_len_contains.man", 21),
        ("b17r39/H3_remove_bool.man", 11),
        ("b17r39/H4_keys_sum.man", 3),
        ("b17r39/H5_entries_sum.man", 33),
        ("b17r39/H6_get_or_insert.man", 20),
        ("b17r39/H7_counts_two_keys.man", 21),
        ("b17r39/H8_remove_then_keys.man", 42),
        ("b17r39/H9_distinct.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：HashMap 算法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B17_BATCH127_HASHMAP_ALGORITHMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R1（B18 首轮；GAP-25/GL-11j 错编译检测体系化（批 128；Vec 排序 + 二分查找 + 查找/位置 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r1；exit code=返回值低 8 位）：
/// V1 `[5,1,4,2,3]` sort→**15**；V2 重复排序→**6**；V3 bs(8)*10+bs(2)→**30**；V4 未命中 -1→**11**；
/// V5 contains/position→**111**；V6 乱序 sort 后 bs→**30**；V7 负数排序→**115**；
/// V8 排序去重→**33**；V9 sort→reverse→sort→**34**。
/// 记录：`vec_sort`（i64 升序原地）；`vec_binary_search` → 下标或 -1；`vec_position` 首匹配或 -1；
/// `vec_contains` bool；`vec_reverse`；usize 循环变量 + `vec_len` 比较 + `v[i]` 下标可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r1_vec_sort_search_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r1/V1_sort_basic.man", 15),
        ("b18r1/V2_sort_duplicates.man", 6),
        ("b18r1/V3_binary_search_found.man", 30),
        ("b18r1/V4_binary_search_missing.man", 11),
        ("b18r1/V5_contains_position.man", 111),
        ("b18r1/V6_sort_then_bsearch.man", 30),
        ("b18r1/V7_negative_sort.man", 115),
        ("b18r1/V8_dedup_sorted.man", 33),
        ("b18r1/V9_sort_reverse_roundtrip.man", 34),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Vec 排序/二分查找运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH128_VEC_SORT_SEARCH cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R2（B18 第二轮；GAP-25/GL-11j 错编译检测体系化（批 129；Vec 插入/删除/扩展/drain/clear/pop 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r2；exit code=返回值低 8 位）：
/// E1 中间插入→**93**；E2 首插尾推→**97**；E3 remove 返回被删元素→**33**；E4 pop 循环求和→**18**；
/// E5 clear 前后 len→**50**；E6 extend(&[..])→**34**；E7 extend(&Vec)→**55**；E8 drain 区间→**15**；
/// E9 insert+remove 组合→**50**。
/// 记录：`vec_insert(v, usize, x)`；`vec_remove(v, usize)` 返回被删元素（丢弃结果 → E-UNUSED-RESULT，须 `let` 接住）；
/// `vec_extend(v, &[..])`/`vec_extend(v, &w)`（源须 `&[T]`；直接传 Vec → E-TYPE-MISMATCH）；`vec_drain(v, usize, usize)`；
/// `vec_clear`；`vec_pop` 循环求和可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r2_vec_insert_drain_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r2/E1_insert_middle.man", 93),
        ("b18r2/E2_insert_ends.man", 97),
        ("b18r2/E3_remove_middle.man", 33),
        ("b18r2/E4_pop_loop.man", 18),
        ("b18r2/E5_clear_len.man", 50),
        ("b18r2/E6_extend_array.man", 34),
        ("b18r2/E7_extend_vec.man", 55),
        ("b18r2/E8_drain_range.man", 15),
        ("b18r2/E9_insert_remove_combo.man", 50),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Vec 插入/删除/扩展/drain 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH129_VEC_INSERT_DRAIN cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R3（B18 第三轮；GAP-25/GL-11j 错编译检测体系化（批 130；HashMap values/capacity/with_capacity/clear/reserve/shrink 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r3；exit code=返回值低 8 位）：
/// M1 values 求和→**60**；M2 remove 后 values 求和→**40**；M3 with_capacity(8)+len→**35**；
/// M4 reserve(64) 后容量→**43**；M5 clear 保容量+重插→**50**；M6 shrink_to_fit→**21**；
/// M7 同键覆盖 values→**99**；M8 keys+values 求和→**60**；M9 try_reserve(32)→**12**。
/// 记录：`hashmap_values(m)`/`hashmap_keys(m)` for-in 可用；`hashmap_with_capacity(usize)`；`hashmap_capacity(m)` usize；
/// `hashmap_reserve(m,usize)`；`hashmap_try_reserve(m,usize) -> bool`；`hashmap_clear(m)` 保留容量；`hashmap_shrink_to_fit(m)`；
/// 同键 insert 覆盖、len 不变。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r3_hashmap_capacity_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r3/M1_values_sum.man", 60),
        ("b18r3/M2_values_after_remove.man", 40),
        ("b18r3/M3_with_capacity_len.man", 35),
        ("b18r3/M4_reserve_growth.man", 43),
        ("b18r3/M5_clear_reinsert.man", 50),
        ("b18r3/M6_shrink_to_fit.man", 21),
        ("b18r3/M7_overwrite_value.man", 99),
        ("b18r3/M8_keys_values_sum.man", 60),
        ("b18r3/M9_try_reserve.man", 12),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：HashMap 容量/values 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH130_HASHMAP_CAPACITY cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R4（B18 第四轮；GAP-25/GL-11j 错编译检测体系化（批 131；String 比较/替换/所有权/显式释放 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r4；exit code=返回值低 8 位）：
/// S1 `string_eq_str`→**10**；S2 `string_eq`→**10**；S3 String move→**22**；S4 `string_replace` 全量替换→**7**；
/// S5 `str_trim` 后 `string_from`→**2**；S6 `unsafe { string_free(s) }` 后 len→**33**；S7 循环内 free→**6**；
/// S8 push_str+push_char 后 eq_str→**55**；S9 replace 未命中返回原串→**33**。
/// 记录：`string_eq_str(String, &str)`；`string_eq(String, String)`；`string_replace(&s, from, to) -> String`（全量替换/未命中原串）；
/// `str_trim(&s)`→`&str`；**`string_free(s)` 必须 `unsafe { ... }`**（否则 E-UNSAFE-REQUIRED）；unsafe 块可作语句、循环内 free 可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r4_string_ownership_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r4/S1_eq_str.man", 10),
        ("b18r4/S2_eq_owned.man", 10),
        ("b18r4/S3_move.man", 22),
        ("b18r4/S4_replace_all.man", 7),
        ("b18r4/S5_trim_roundtrip.man", 2),
        ("b18r4/S6_free_len.man", 33),
        ("b18r4/S7_free_loop.man", 6),
        ("b18r4/S8_build_eq.man", 55),
        ("b18r4/S9_replace_missing.man", 33),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：String 比较/替换/所有权运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH131_STRING_OWNERSHIP cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R5（B18 第五轮；GAP-25/GL-11j 错编译检测体系化（批 132；Option/Result 组合 + `?` 链 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r5；exit code=返回值低 8 位）：
/// R1 Some match→**71**；R2 None→**5**；R3 `?` 两步链→**14**；R4 Err 提前返回 42 + Ok 路径 4→**46**；
/// R5 嵌套 `Result<Option<i64>,i64>` 两层 match→**53**；R6 struct 持 Option→**92**；R7 循环内 `?` 传播 Err(4)→**4**；
/// R8 `Vec<Option<i64>>` 统计→**41**；R9 嵌套 `?`→**19**。
/// 记录：`Option::Some/None` + match；`Result::Ok/Err` + `?`（链式/循环内/Err 提前返回）；`Result<Option<i64>, i64>` 可用；
/// 限制：直接 `Result::Ok(Option::Some(5))` 嵌套构造 → **E-INFER-AMBIGUOUS**（先 `let o: Option<i64> = Option::Some(5)` 再 `Result::Ok(o)` 可用）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r5_option_result_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r5/R1_some_match.man", 71),
        ("b18r5/R2_none_match.man", 5),
        ("b18r5/R3_result_try_chain.man", 14),
        ("b18r5/R4_err_propagate.man", 46),
        ("b18r5/R5_nested_option_result.man", 53),
        ("b18r5/R6_option_in_struct.man", 92),
        ("b18r5/R7_try_in_loop.man", 4),
        ("b18r5/R8_vec_option.man", 41),
        ("b18r5/R9_nested_try.man", 19),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Option/Result 组合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH132_OPTION_RESULT cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R6（B18 第六轮；GAP-25/GL-11j 错编译检测体系化（批 133；闭包捕获/组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r6；exit code=返回值低 8 位）：
/// L1 两参闭包→**13**；L2 捕获 struct 字段→**12**；L3 FnMut 累加（3 次 inc 求和）→**6**；
/// L4 三层 compose g/f/h→**12**；L5 嵌套闭包捕获外层参数→**6**；L6 闭包返回 tuple→**12**；
/// L7 捕获 Vec 读 len→**33**；L8 闭包调用顶层 fn+捕获→**17**；L9 FnMut 状态步进→**17**。
/// 记录：`|x: i64, y: i64| -> i64 { ... }`；捕获局部/struct/顶层 fn；`let mut inc = || -> i64 {...}` FnMut 改捕获；
/// 闭包互调/三层 compose；嵌套闭包捕获外层参数；闭包返回 `(i64,i64)`；闭包只读捕获 Vec 可多次调用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r6_closures_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r6/L1_two_params.man", 13),
        ("b18r6/L2_capture_struct.man", 12),
        ("b18r6/L3_mut_accum.man", 6),
        ("b18r6/L4_compose.man", 12),
        ("b18r6/L5_nested.man", 6),
        ("b18r6/L6_tuple_return.man", 12),
        ("b18r6/L7_capture_vec.man", 33),
        ("b18r6/L8_closure_with_fn.man", 17),
        ("b18r6/L9_state_step.man", 17),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：闭包捕获/组合运行值应恒为 {want}"
            );
        }
    }
    println!("B18_BATCH133_CLOSURES cases={} opt_levels=4", cases.len());
}

/// B18-R7（B18 第七轮；GAP-25/GL-11j 错编译检测体系化（批 134；trait 对象/动态分派 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r7；exit code=返回值低 8 位）：
/// D1 单 dyn 基本→**12**；D2 两 impl 经 `&dyn Op` 参数→**20**；D3 Holder 持 `&dyn Op` 两方法→**121**；
/// D4 dyn 直调两方法→**121**；D5 dyn 参数链式 `apply(oa, apply(oa,1))`→**21**；D6 Holder{dyn,k}→**151**；
/// D7 `&mut dyn Counter` 改 self→**36**；D8 静态+动态混调→**25**；D9 B impl 分派→**82**。
/// 记录：`trait Op { fn run(&self, x: i64) i64 }`；`impl Op for A/B`；`let oa: &dyn Op = &a as &dyn Op`；
/// `fn apply(t: &dyn Op, x: i64) i64`；struct 字段 `&dyn Op`；**`&mut dyn Counter = &mut c as &mut dyn Counter` 改 self 可用**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r7_trait_object_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r7/D1_dyn_basic.man", 12),
        ("b18r7/D2_dyn_two_impls.man", 20),
        ("b18r7/D3_dyn_holder.man", 121),
        ("b18r7/D4_dyn_two_methods.man", 121),
        ("b18r7/D5_dyn_param_chain.man", 21),
        ("b18r7/D6_holder_with_k.man", 151),
        ("b18r7/D7_dyn_mut.man", 36),
        ("b18r7/D8_static_and_dyn.man", 25),
        ("b18r7/D9_b_dispatch.man", 82),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：trait 对象/动态分派运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH134_TRAIT_OBJECT cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R8（B18 第八轮；GAP-25/GL-11j 错编译检测体系化（批 135；切片 &[i64]/&str/Vec 切片 + &[T] 参数 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r8；exit code=返回值低 8 位）：
/// A1 数组切片 &a[1..3] for-in 求和→**50**；A2 `fn sum(xs: &[i64])` 传 &a[0..3]→**60**；A3 &str 切片 s[1..4] eq→**31**；
/// A4 String 切片 `&s[1..4]` eq→**4**；A5 Vec 切片 `&v[1..3]`→**50**；A6 `vec_extend(v,&a[0..2])`→**6**；
/// A7 str 切片后 `str_find`→**4**；A8 切片 for 计数+求和→**42**；A9 两切片求和 `sum(&a[0..2])*10+sum(&a[2..5])`→**42**。
/// 记录：数组/Vec/String/&str 切片 `[start..end]` 均可用；`&[i64]` 参数 + for-in；切片下标 `s[0usize]`；
/// `vec_extend(v, &a[0..2])` 切片段可用；for-in 变量未读 → W-UNUSED-VARIABLE（须使用）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r8_slice_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r8/A1_array_slice_sum.man", 50),
        ("b18r8/A2_slice_param.man", 60),
        ("b18r8/A3_str_slice.man", 31),
        ("b18r8/A4_string_slice.man", 4),
        ("b18r8/A5_vec_slice.man", 50),
        ("b18r8/A6_extend_slice.man", 6),
        ("b18r8/A7_str_slice_find.man", 4),
        ("b18r8/A8_slice_for_count.man", 42),
        ("b18r8/A9_two_slices.man", 42),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：切片操作运行值应恒为 {want}"
            );
        }
    }
    println!("B18_BATCH135_SLICES cases={} opt_levels=4", cases.len());
}

/// B18-R9（B18 第九轮；GAP-25/GL-11j 错编译检测体系化（批 136；关联函数/构造器/方法链/多个 impl 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r9；exit code=返回值低 8 位）：
/// N1 `P::new(5)`+`sum`→**15**；N2 `new`→`from_sum` 构造链→**27**；N3 值 self 方法链 `new(1).bump().bump().sum()`→**9**；
/// N4 `checked` 构造器返回 `Result<P,i64>`（Ok→9、Err→7）→**97**；N5 关联函数互调 `P::base()+5`→**15**；
/// N6 关联函数收 Vec `P::total(v)+P::zero()`→**6**；N7 同类型两个 `impl P` 块→**12**；N8 `from_pair((3,4))`→**7**；
/// N9 关联函数递归 `P::gcd(48,18)`→**6**。
/// 记录：`impl P { fn new(x: i64) P { return P(...) } }` + `P::new(...)`；值 `self` 方法返回 P 可链；
/// 构造器可返回 `Result<P,i64>`；**同类型多个 `impl P` 块可用**；关联函数递归/互调/收 Vec 可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r9_associated_fn_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r9/N1_ctor_basic.man", 15),
        ("b18r9/N2_ctor_chain.man", 27),
        ("b18r9/N3_method_chain_value.man", 9),
        ("b18r9/N4_checked_ctor.man", 97),
        ("b18r9/N5_static_call_other.man", 15),
        ("b18r9/N6_associated_with_vec.man", 6),
        ("b18r9/N7_multiple_impl.man", 12),
        ("b18r9/N8_ctor_from_tuple.man", 7),
        ("b18r9/N9_associated_recursion.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：关联函数/构造器/方法链运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH136_ASSOCIATED_FN cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R10（B18 第十轮；GAP-25/GL-11j 错编译检测体系化（批 137；递归/记忆化 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r10；exit code=返回值低 8 位）：
/// M1 fact(5)→**120**；M2 朴素 fib(10)→**55**；M3 Ackermann(2,3)→**9**；M4 递归数位和→**15**；
/// M5 递归幂 3^5→**243**；M6 `&mut Vec<i64>` 记忆化 fib(10)→**55**；M7 互递归 even/odd→**11**；
/// M8 记忆化 stairs(6)→**13**；M9 `&[i64]` 递归求和→**10**。
/// 记录：直接递归/嵌套递归（ack）/互递归（is_even↔is_odd 前向引用可用）；`&mut Vec<i64>` 记忆化读写 `memo[n as usize]` 可用；
/// `&[i64]` 切片递归 `v[i as usize]` 可用；递归深度/大值边界未测。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r10_recursion_memo_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r10/M1_fact_rec.man", 120),
        ("b18r10/M2_fib_rec.man", 55),
        ("b18r10/M3_ackermann.man", 9),
        ("b18r10/M4_digit_sum_rec.man", 15),
        ("b18r10/M5_pow_rec.man", 243),
        ("b18r10/M6_memo_fib.man", 55),
        ("b18r10/M7_mutual_rec.man", 11),
        ("b18r10/M8_memo_stairs.man", 13),
        ("b18r10/M9_slice_sum_rec.man", 10),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：递归/记忆化运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH137_RECURSION_MEMO cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R11（B18 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 138；位运算/哈希算法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r11；exit code=返回值低 8 位）：
/// B1 popcount(0x2D)→**4**；B2 8 位反转 0xB1→**141**；B3 is_pow2（64/63/1）→**11**；B4 XOR swap 5↔9→**95**；
/// B5 String XOR 校验（pop char）→**96**；B6 Vec 滚动哈希 `(h*31+x)%1000`→**26**；B7 `0xABCD` 低/高字节 XOR→**102**；
/// B8 trailing zeros(0x60)→**5**；B9 LCG 5 步 `&0xFFFF` 后低 8 位→**50**。
/// 记录：i64 `&`/`|`/`^`/`<<`/`>>`、十六进制字面量、`(x & (x-1)) == 0`、XOR 交换；`string_pop` 返回 char→`char as i64`；
/// `vec_push`/for-in 滚动哈希；LCG 大数乘加 + `& 0xFFFF` 掩码可用。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r11_bitwise_hash_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r11/B1_popcount.man", 4),
        ("b18r11/B2_bit_reverse.man", 141),
        ("b18r11/B3_is_power_two.man", 11),
        ("b18r11/B4_xor_swap.man", 95),
        ("b18r11/B5_hash_string.man", 96),
        ("b18r11/B6_hash_vec.man", 26),
        ("b18r11/B7_bit_fields.man", 102),
        ("b18r11/B8_trailing_zeros.man", 5),
        ("b18r11/B9_lcg.man", 50),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：位运算/哈希算法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH138_BITWISE_HASH cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R12（B18 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 139；format/format_into 字符串构建 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r12；exit code=返回值低 8 位）：
/// F1 `format("v=@{n}")` i64→**41**；F2 多参 `@{n}/@{t}/@{w}`→**91**；F3 负数 format→**5**；
/// F4 f64 format `1.5`→**31**；F5 bool format `b=false`→**7**；F6 `format_into(&mut [u8;32], "x=@x")` Ok(4)→**4**；
/// F7 小缓冲 Err(need=4)→**4**；F8 成功写入字节 `buf[0]+buf[2]`=120+52→**172**；F9 format 后 push_str 再比较→**5**。
/// 记录：`format("…@{x}…") -> String` 支持 i64/f64/bool/&str；`@{c}` char → **E-FORMAT-TYPE**（不支持）；
/// **`format_into(&mut buf, "x=@x") -> Result<usize, usize>`**：Ok(写入字节数)、Err(所需长度)；`buf: [u8; 32] = [0u8; 32]`；
/// 成功后可读 `buf[i] as i64` 验证字节内容。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r12_format_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r12/F1_format_i64.man", 41),
        ("b18r12/F2_format_multi.man", 91),
        ("b18r12/F3_format_neg.man", 5),
        ("b18r12/F4_format_float.man", 31),
        ("b18r12/F5_format_bool.man", 7),
        ("b18r12/F6_format_into_len.man", 4),
        ("b18r12/F7_format_into_err.man", 4),
        ("b18r12/F8_format_into_bytes.man", 172),
        ("b18r12/F9_format_then_push.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：format/format_into 运行值应恒为 {want}"
            );
        }
    }
    println!("B18_BATCH139_FORMAT cases={} opt_levels=4", cases.len());
}

/// B18-R13（B18 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 140；struct 数组字段/嵌套 struct/数组元素 struct 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r13；exit code=返回值低 8 位）：
/// P1 `Bag { a: [i64;3] }` 写 `b.a[1]`→**24**；P2 `for x in b.a` 求和→**15**；P3 嵌套 `o.i.v*10+o.k`→**73**；
/// P4 `[Pt;2]` for-in 求和→**10**；P5 `rows: [[i64;2];2]` 写 `m.rows[1][0]=9`→**194**；
/// P6 `Outer { ps: [Pair;2] }` 访问 `o.ps[1].b`→**41**；P7 `&mut self` 方法经 `o.i.bump(d)`→**22**；
/// P8 数组元素 `make(2)/make(5)` 函数返回 struct→**26**；P9 数组元素 struct 拷贝后改副本不影响原→**19**。
/// 记录：struct 持 `[i64;3]`/`[[i64;2];2]`/`[Pair;2]` 字段；`for x in b.a` 数组字段 for-in；嵌套 struct 字段读写；
/// `&mut self` 方法经嵌套字段 `o.i.bump()`；数组元素 struct 值拷贝语义（改副本不影响原）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r13_struct_array_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r13/P1_array_field_rw.man", 24),
        ("b18r13/P2_array_field_for.man", 15),
        ("b18r13/P3_nested_struct.man", 73),
        ("b18r13/P4_struct_array.man", 10),
        ("b18r13/P5_nested_array_field.man", 194),
        ("b18r13/P6_array_of_structs.man", 41),
        ("b18r13/P7_nested_field_method.man", 22),
        ("b18r13/P8_array_from_fn.man", 26),
        ("b18r13/P9_array_elem_copy.man", 19),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：struct 数组字段/嵌套运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH140_STRUCT_ARRAY cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R14（B18 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 141；enum 载荷 + match + Result 综合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r14；exit code=返回值低 8 位）：
/// G1 `Shape::Rect(3,4)`→**12**；G2 enum 持 struct→**57**；G3 enum 持 String→**4**；G4 enum 持 Vec（helper sum）→**6**；
/// G5 `Result<E,i64>` 三层 match：T(6)*10+Err(7)+Z(1)→**68**；G6 `impl E { fn val(&self) }` `match self`→**40**；
/// G7 嵌套 enum 两层 match→**83**；G8 enum 持 `Option<i64>`（Some 11 / None 5）→**115**；G9 `Vec<Light>` Copy 枚举 for-in→**6**。
/// 记录：enum 元组/struct/String/Vec/Option 载荷 + match；`match self`（`&self` 方法）可用；`Result<E,i64>` 两层 match；
/// 限制：match 臂 `{…}` 块 → **E-PARSE-EXPR**（用 helper 函数）；嵌套模式 `Result::Ok(E::T(x))` → **E-PARSE-TOKEN**（两层 match）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r14_enum_payload_result_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r14/G1_enum_tuple_payload.man", 12),
        ("b18r14/G2_enum_struct_payload.man", 57),
        ("b18r14/G3_enum_string_payload.man", 4),
        ("b18r14/G4_enum_vec_payload.man", 6),
        ("b18r14/G5_result_enum.man", 68),
        ("b18r14/G6_enum_method.man", 40),
        ("b18r14/G7_nested_enum.man", 83),
        ("b18r14/G8_enum_option_payload.man", 115),
        ("b18r14/G9_enum_vec_copy.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：enum 载荷/match/Result 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH141_ENUM_PAYLOAD_RESULT cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R15（B18 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 142；浮点算法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r15；exit code=返回值低 8 位）：
/// Z1 均值 ==2.0→**1**；Z2 循环 1..=10 求和→**55**；Z3 Newton sqrt(2)*100→**141**；Z4 1.5^3*10→**33**；
/// Z5 `0.0 - (-2.5)` *2→**5**；Z6 fmin/fmax 差→**4**；Z7 `[f64;4]` for-in 求和*2→**15**；
/// Z8 统计 >1.5 个数→**21**；Z9 `Stat{sum:f64,n:i64}` 均值*10→**30**。
/// 记录：f64 字面量/加减乘除/`==`/`<`/`>`/循环累加/数组元素 f64 for-in/struct f64 字段；
/// `i64 as f64` 与 `f64 as i64`（截断）可用；`0.5 * (x + 2.0 / x)` Newton 迭代 4 O 级一致。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r15_float_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r15/Z1_f64_mean.man", 1),
        ("b18r15/Z2_f64_loop_sum.man", 55),
        ("b18r15/Z3_newton_sqrt2.man", 141),
        ("b18r15/Z4_f64_pow.man", 33),
        ("b18r15/Z5_f64_neg.man", 5),
        ("b18r15/Z6_minmax.man", 4),
        ("b18r15/Z7_array_sum.man", 15),
        ("b18r15/Z8_count_gt.man", 21),
        ("b18r15/Z9_struct_avg.man", 30),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：浮点算法运行值应恒为 {want}"
            );
        }
    }
    println!("B18_BATCH142_FLOAT cases={} opt_levels=4", cases.len());
}

/// B18-R16（B18 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 143；多重循环/矩阵算法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r16；exit code=返回值低 8 位）：
/// Q1 2×2 矩阵乘（三层 while）→ c00+c11=19+50=**69**；Q2 2×3 转置→**64**；Q3 行和 6*10+15→**75**；
/// Q4 列和 c0*10+c2→**59**；Q5 3×3 对角和→**15**；Q6 矩阵最大值→**9**；Q7 3×3 单位阵乘→c12=**6**；
/// Q8 嵌套 while 内层 break（每轮 2）→**8**；Q9 二维数组两层 for-in 求和→**45**。
/// 记录：`[[i64;2];2]` 等二维数组可变写 `c[i as usize][j as usize] = s`；三层 while 矩阵乘；
/// 行列求和/对角/最大；`for row in a { for x in row { ... } }` 两层 for-in 可用；内层 break。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r16_matrix_loops_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r16/Q1_matrix_mul2.man", 69),
        ("b18r16/Q2_transpose.man", 64),
        ("b18r16/Q3_row_sums.man", 75),
        ("b18r16/Q4_col_sums.man", 59),
        ("b18r16/Q5_diag_sum.man", 15),
        ("b18r16/Q6_matrix_max.man", 9),
        ("b18r16/Q7_identity_mul.man", 6),
        ("b18r16/Q8_nested_break.man", 8),
        ("b18r16/Q9_2d_for_in.man", 45),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：多重循环/矩阵算法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH143_MATRIX_LOOPS cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R17（B18 第十七轮；GAP-25/GL-11j 错编译检测体系化（批 144；`&mut` 参数/借用方法组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r17；exit code=返回值低 8 位）：
/// U1 `fn inc(p: &mut i64)` 两次→**7**；U2 `fn bump(s: &mut S, d)`→**17**；U3 `swap2(&mut x,&mut y)`→**83**；
/// U4 `push2(v: &mut Vec<i64>, x)`→**27**；U5 `append(s: &mut String, c: char)`→**4**；U6 `set(v: &mut Vec<i64>, i, x)`→**13**；
/// U7 `fn twice(s: &mut S, d)` 内调 `s.add(d)` 两次→**10**；U8 `fn fill(a: &mut [i64], x)`→**12**；
/// U9 `addboth(x: &mut i64, y: &mut i64, d)`→**75**。
/// 记录：`&mut i64` 解引用写 `*p = *p + 1`；`&mut S` 字段写 `s.n = ...`；`&mut Vec<i64>`/`&mut String`/`&mut [i64]` 参数；
/// `&mut self` 方法经 `&mut S` 参数调用可用；两个 `&mut` 参数同调可用。
/// 限制：`fn fill(a: &mut [i64; 3])` 直接 `a[i]` → **E-TYPE-MISMATCH**（改 `&mut [i64]` 切片参数或 `(*a)[i]` 可用）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r17_mut_params_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r17/U1_mut_i64_inc.man", 7),
        ("b18r17/U2_mut_struct_bump.man", 17),
        ("b18r17/U3_swap2.man", 83),
        ("b18r17/U4_mut_vec_push.man", 27),
        ("b18r17/U5_mut_string_push.man", 4),
        ("b18r17/U6_mut_vec_set.man", 13),
        ("b18r17/U7_mut_method_via_ref.man", 10),
        ("b18r17/U8_mut_array_param.man", 12),
        ("b18r17/U9_mut_two_params.man", 75),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：&mut 参数/借用方法运行值应恒为 {want}"
            );
        }
    }
    println!("B18_BATCH144_MUT_PARAMS cases={} opt_levels=4", cases.len());
}

/// B18-R18（B18 第十八轮；GAP-25/GL-11j 错编译检测体系化（批 145；const/static 组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r18；exit code=返回值低 8 位）：
/// K1 `const N: usize = 4` 作数组长度 `[i64; N]`→**10**；K2 const 推导 A→B→C→**10**；K3 `const ON: bool` 分支→**14**；
/// K4 `const K=7` 作 struct 构造实参→**14**；K5 `const GREET: &str`→**5**；K6 `static X` 在 fn 内 `*X` 两次→**10**；
/// K7 两 static 乘加→**8**；K8 `static ON/OFF: bool`→**12**；K9 `const LIM` 作 while 上界→**15**。
/// 记录：`const N: usize = 4usize` 可用作 `[i64; N]` 数组长度；const 推导/const bool 分支/const &str/const 作构造实参/循环上界；
/// `static X: i64` 经 `*X` 读；static bool 经 `*ON`/`!*OFF`；static 可在 fn 内读。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r18_const_static_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r18/K1_const_array_len.man", 10),
        ("b18r18/K2_const_derived.man", 10),
        ("b18r18/K3_const_bool_branch.man", 14),
        ("b18r18/K4_const_in_struct.man", 14),
        ("b18r18/K5_const_str.man", 5),
        ("b18r18/K6_static_in_fn.man", 10),
        ("b18r18/K7_two_statics_mul.man", 8),
        ("b18r18/K8_static_bool.man", 12),
        ("b18r18/K9_const_loop_bound.man", 15),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：const/static 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH145_CONST_STATIC cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R19（B18 第十九轮；GAP-25/GL-11j 错编译检测体系化（批 146；整数宽度/转换 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r19；exit code=返回值低 8 位）：
/// J1 `[u8;4]` for-in cast 求和→**10**；J2 u32 300+200=500 → `%256`→**244**；J3 u64 `1000000*3/1000000`→**3**；
/// J4 i32 `(-7)/3=-2` +10→**8**；J5 `usize as i64` len*10+v0→**34**；J6 `i64 as usize` 下标→**30**；
/// J7 `[u8;3]` ASCII 数字转值 2+4+8→**14**；J8 `300i64 as u8` 截断→**44**；J9 u16 `300*200=60000` 低 8 位→**96**。
/// 记录：u8/u16/u32/u64/i32/i64/usize 字面量与 `as` 转换；`i64 as u8` 截断（300→44，4 O 级一致）；
/// `[u8; N]` 数组 for-in；`usize as i64` / `i64 as usize` 双向转换；u32/u64/u16 算术。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r19_int_width_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r19/J1_u8_sum.man", 10),
        ("b18r19/J2_u32_add.man", 244),
        ("b18r19/J3_u64_mul_div.man", 3),
        ("b18r19/J4_i32_div_neg.man", 8),
        ("b18r19/J5_usize_len_i64.man", 34),
        ("b18r19/J6_i64_to_usize_index.man", 30),
        ("b18r19/J7_u8_digits.man", 14),
        ("b18r19/J8_i64_to_u8_cast.man", 44),
        ("b18r19/J9_u16_mul.man", 96),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：整数宽度/转换运行值应恒为 {want}"
            );
        }
    }
    println!("B18_BATCH146_INT_WIDTH cases={} opt_levels=4", cases.len());
}

/// B18-R20（B18 第二十轮；GAP-25/GL-11j 错编译检测体系化（批 147；手写排序算法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r20；exit code=返回值低 8 位）：
/// S1 冒泡 [5,1,4,2,3]→**15**；S2 选择 [9,3,7,1,5]→v1*10+v3=**37**；S3 插入 [5,2,4,1,3]→**34**；
/// S4 计数排序（cnt[5]）→out1*10+out4=**13**；S5 冒泡降序→**51**；S6 归并两有序 Vec→len*10+out3=**64**；
/// S7 Lomuto 划分（pivot=4）→i*10+v0=**33**；S8 有序插入 x=4→**45**；S9 逆序对计数 [5..1]→**10**。
/// 记录：`while` 嵌套、`v[j as usize]`/`v[j-1usize]` 交换、`usize` 循环变量 + `vec_len`、`[i64;5]` 计数数组、
/// 两有序 Vec 归并；**记录：`-1i64 as usize + 1usize` → usize 溢出 trap（panic_handler loop；4 O 级一致；`-1i64 as usize` 单独=255）**——
/// 插入排序改用 `usize` 索引后正常；**该 trap 是 checked-overflow 的 defined failure（非错编译）**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r20_sorting_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r20/S1_bubble_sort.man", 15),
        ("b18r20/S2_selection_sort.man", 37),
        ("b18r20/S3_insertion_sort.man", 34),
        ("b18r20/S4_counting_sort.man", 13),
        ("b18r20/S5_bubble_desc.man", 51),
        ("b18r20/S6_merge_two.man", 64),
        ("b18r20/S7_lomuto_partition.man", 33),
        ("b18r20/S8_insert_sorted.man", 45),
        ("b18r20/S9_count_inversions.man", 10),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：手写排序算法运行值应恒为 {want}"
            );
        }
    }
    println!("B18_BATCH147_SORTING cases={} opt_levels=4", cases.len());
}

/// B18-R21（B18 第二十一轮；GAP-25/GL-11j 错编译检测体系化（批 148；搜索/二分算法手写 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r21；exit code=返回值低 8 位）：
/// T1 手写二分查 8→下标**3**；T2 查 7 未命中 ans=-1 → **11**；T3 lower_bound(3)→**13**；T4 线性查 9→**29**；
/// T5 计数 2（3 次，首现 1）→**31**；T6 有序两数和 target 9 → i*10+j=**13**；T7 滑窗 k=3 最大和→**17**；
/// T8 二分找峰（[1,3,7,12,8,4]）→**42**；T9 缺数（1,2,4,5 → 3）→**3**。
/// 记录：`[i64; N]` 数组 + 手写 lo/hi 二分（`while lo <= hi`/`lo < hi`、`break`）；`(lo+hi)/2` 中点；lower_bound；
/// 线性搜索；出现次数+首现；两指针 two-sum；滑窗 max；峰查找；`n*(n+1)/2` 缺数。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r21_search_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r21/T1_bsearch_found.man", 3),
        ("b18r21/T2_bsearch_missing.man", 11),
        ("b18r21/T3_lower_bound.man", 13),
        ("b18r21/T4_linear_search.man", 29),
        ("b18r21/T5_count_occurrences.man", 31),
        ("b18r21/T6_two_sum.man", 13),
        ("b18r21/T7_window_max.man", 17),
        ("b18r21/T8_peak_find.man", 42),
        ("b18r21/T9_missing_number.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：搜索/二分算法运行值应恒为 {want}"
            );
        }
    }
    println!("B18_BATCH148_SEARCH cases={} opt_levels=4", cases.len());
}

/// B18-R22（B18 第二十二轮；GAP-25/GL-11j 错编译检测体系化（批 149；字符串算法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r22；exit code=返回值低 8 位）：
/// V1 反转（pop→push_char）→**5**；V2 回文（racecar 真/abc 假/空 真）→**11**；V3 数 'l'（2 次）*10+5→**25**；
/// V4 KMP 前缀函数 "ababab" 末值→**4**；V5 元音计数 "education"→**5**；V6 anagram（Vec<char> 排序比较）→**11**；
/// V7 空格计数+1 词数→**4**；V8 去重（Vec<char> 成员检查）→len*10+1=**31**；V9 切片左旋 `s[2..6]+s[0..2]`→**61**。
/// 记录：`string_pop` 第一参须 `let mut s`（否则 E-TYPE-MISMATCH）；`&s[i..i+1usize]` 单字符切片比较（KMP 用）；
/// `Vec<char>` + `vec_sort` + 下标比较（anagram）；`string_from(&str)` + `string_push_str` 拼接；char `==` 比较。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r22_string_algorithms_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r22/V1_reverse.man", 5),
        ("b18r22/V2_palindrome.man", 11),
        ("b18r22/V3_count_char.man", 25),
        ("b18r22/V4_kmp_prefix.man", 4),
        ("b18r22/V5_vowels.man", 5),
        ("b18r22/V6_anagram.man", 11),
        ("b18r22/V7_count_words.man", 4),
        ("b18r22/V8_unique.man", 31),
        ("b18r22/V9_rotate.man", 61),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：字符串算法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH149_STRING_ALGORITHMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R23（B18 第二十三轮；GAP-25/GL-11j 错编译检测体系化（批 150；栈/队列（Vec 实现）4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r23；exit code=返回值低 8 位）：
/// W1 push/pop→**32**；W2 括号匹配（`&s[i..i+1]` 切片遍历；`(()())` 真 +10；`(()` 假）→**10**；
/// W3 双栈队列（b 空才转移；1,2,3→enq4）→deq 1 与 2 → **12**；W4 环形队列 cap4 回绕（1..4 入，出 1,2，入 5,6，出 3,4,5,6）→**41**；
/// W5 栈反转 Vec →5*10+1→**51**；W6 最小栈两栈（min 2、pop 后 3）→**23**；W7 RPN 求值 `[3,4,+,2,*]`→**14**；
/// W8 十进制→二进制入栈（13=1101）位数和→**3**；W9 括号最大深度 `(()(()))`→**3**。
/// 记录：`Vec<i64>`/`Vec<char>` 栈；`vec_len(st)-1usize` 栈顶；双栈队列需「b 空才转移」；`[i64;4]` 环形队列 `%4` 回绕；
/// 未读局部变量 → **W-UNUSED-VARIABLE**（`e1/e2` 被使用后可消除）；括号扫描用 `&s[i..i+1]`（`string_pop` 从尾取需注意方向）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r23_stack_queue_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r23/W1_stack_push_pop.man", 32),
        ("b18r23/W2_brackets_stack.man", 10),
        ("b18r23/W3_queue_two_stacks.man", 12),
        ("b18r23/W4_ring_queue.man", 41),
        ("b18r23/W5_stack_reverse.man", 51),
        ("b18r23/W6_min_stack.man", 23),
        ("b18r23/W7_rpn_eval.man", 14),
        ("b18r23/W8_binary_stack.man", 3),
        ("b18r23/W9_max_depth.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：栈/队列运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH150_STACK_QUEUE cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R24（B18 第二十四轮；GAP-25/GL-11j 错编译检测体系化（批 151；图/邻接矩阵 BFS/DFS 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r24；exit code=返回值低 8 位）：
/// X1 BFS 距离和（0..4：0,1,1,2,3）→**7**；X2 DFS 可达数→**5**；X3 BFS 出队序和 0+1+2+3+4→**10**；
/// X4 无向边数 sum/2→**5**；X5 节点 3 度数→**3**；X6 6 节点三连通分量（0-1-2、3-4、5）→**3**；
/// X7 从 4 BFS 距离和（0,2,2,1,0）→**8**；X8 三角形计数（加边 1-2）→**2**；X9 0→4 最短距离→**3**。
/// 记录：`[[i64;5];5]` 邻接矩阵（全零字面量 + 边写 1）；`Vec<i64>` BFS 队列（head 索引）；`Vec<i64>` 栈 DFS；
/// `[bool;5]` visited；`[i64;5]` 距离（-1 未访问）；三角计数三重 while；连通分量外层扫描。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r24_graph_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r24/X1_bfs_dist.man", 7),
        ("b18r24/X2_dfs_reach.man", 5),
        ("b18r24/X3_bfs_order_sum.man", 10),
        ("b18r24/X4_edges_count.man", 5),
        ("b18r24/X5_degree.man", 3),
        ("b18r24/X6_disconnected_components.man", 3),
        ("b18r24/X7_bfs_from4.man", 8),
        ("b18r24/X8_triangles.man", 2),
        ("b18r24/X9_bfs_shortest.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：图/邻接矩阵 BFS/DFS 运行值应恒为 {want}"
            );
        }
    }
    println!("B18_BATCH151_GRAPH cases={} opt_levels=4", cases.len());
}

/// B18-R25（B18 第二十五轮；GAP-25/GL-11j 错编译检测体系化（批 152；DP 动态规划 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r25；exit code=返回值低 8 位）：
/// Y1 LCS("abcde","ace")→**3**；Y2 LCS("abc","abc")→**3**；Y3 0/1 背包（w[2,3,4,5],v[3,4,5,6],cap5）→**7**；
/// Y4 编辑距离 kitten/sitting→**3**；Y5 LIS([10,9,2,5,3,7,101,18])→**4**；Y6 硬币找零 11（1,2,5）→**3**；
/// Y7 自底向上 fib(10)→**55**；Y8 Kadane 最大子段和→**6**；Y9 3×3 唯一路径→**6**。
/// 记录：二维 `[[i64;N];M]` DP 表（LCS/编辑距离/唯一路径）；1D `[i64;N]` DP（背包倒序/硬币/斐波那契/LIS）；Kadane；
/// 字符串按 `&a[i..i+1usize]` 切片比较；`-1i64 as usize` 不可（全用非负下标）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r25_dp_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r25/Y1_lcs.man", 3),
        ("b18r25/Y2_lcs_same.man", 3),
        ("b18r25/Y3_knapsack.man", 7),
        ("b18r25/Y4_edit_distance.man", 3),
        ("b18r25/Y5_lis.man", 4),
        ("b18r25/Y6_coin_change.man", 3),
        ("b18r25/Y7_fib_dp.man", 55),
        ("b18r25/Y8_kadane.man", 6),
        ("b18r25/Y9_unique_paths.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：动态规划运行值应恒为 {want}"
            );
        }
    }
    println!("B18_BATCH152_DP cases={} opt_levels=4", cases.len());
}

/// B18-R26（B18 第二十六轮；GAP-25/GL-11j 错编译检测体系化（批 153；HashMap 排序/去重/Top-K 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r26；exit code=返回值低 8 位）：
/// D1 词频（c1*10+c3）→**31**；D2 去重（len 前后比较）→**4**；D3 最大频次→**3**；D4 众数 `bk*10+bc`→**14**；
/// D5 Top-2 键和（3+1）→**4**；D6 键排序后 `ks0*10+ks4`→**15**；D7 字符频次（`char as i64` 键，a=5）→**5**；
/// D8 两数和哈希（2+7=9）→**1**；D9 最长连续序列（1,2,3,4）→**4**。
/// 记录：**`hashmap_get` 缺键 = panic（旧已知）→ 须先 `hashmap_contains(m,k)` 或保证键存在**（本批首版 5 形全 O 级 timeout，改 contains 后通过）；
/// `HashMap` 仅支持 `<i64,i64>`（char 键/值 → E-UNSUPPORTED；`char as i64` 作键可行）；`hashmap_keys`/`hashmap_values` for-in；
/// 去重使用 `hashmap_len` 前后比较；Top-2 用 keys 遍历 + 手写 best/second；键集 `Vec<i64>` + `vec_sort`。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r26_hashmap_algorithms_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r26/D1_word_count.man", 31),
        ("b18r26/D2_dedup.man", 4),
        ("b18r26/D3_max_freq.man", 3),
        ("b18r26/D4_majority.man", 14),
        ("b18r26/D5_top2_sum.man", 4),
        ("b18r26/D6_sort_keys.man", 15),
        ("b18r26/D7_char_freq.man", 5),
        ("b18r26/D8_two_sum_hash.man", 1),
        ("b18r26/D9_longest_consecutive.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：HashMap 算法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH153_HASHMAP_ALGORITHMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R27（B18 第二十七轮；GAP-25/GL-11j 错编译检测体系化（批 154；进制转换/大数（i64）4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r27；exit code=返回值低 8 位）：
/// A1 45 的二进制 101101 中 1 的个数→**4**；A2 二进制串 101101→**45**；A3 hex 数字 [2,15]→**47**；
/// A4 255→hex 位数 2、位和 30 → 2*10+30=**50**；A5 罗马数字 "XIV"→**14**（减法规则）；A6 12345 数位和→**15**；
/// A7 大数竖式 123×456=56088 数位和→**27**；A8 快速幂 2^10 mod 1000→**24**；A9 50 的 3 进制（1212）位数 4、位和 6 → **46**。
/// 记录：`%`/`/` 进制拆分与重组；`[i64;2]` 数字数组；`fn rv(c: &str) i64` + `&s[i..i+1]` 逐字符罗马数字；
/// 学校竖式卷积 `r[i+j] += a[i]*b[j]` + 进位；快速幂 `exp%2`/`exp/2`；`base=base*base % m`。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r27_number_systems_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r27/A1_dec_to_bin_ones.man", 4),
        ("b18r27/A2_bin_to_dec.man", 45),
        ("b18r27/A3_hex_digits_to_dec.man", 47),
        ("b18r27/A4_dec_to_hex_count_sum.man", 50),
        ("b18r27/A5_roman_to_int.man", 14),
        ("b18r27/A6_digit_sum.man", 15),
        ("b18r27/A7_big_mul_digit_sum.man", 27),
        ("b18r27/A8_powmod.man", 24),
        ("b18r27/A9_base3_convert.man", 46),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：进制转换/大数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH154_NUMBER_SYSTEMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R28（B18 第二十八轮；GAP-25/GL-11j 错编译检测体系化（批 155；迭代数值算法 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r28；exit code=返回值低 8 位）：
/// B1 ≤50 素数计数（试除）→**15**；B2 ≤20 素数和→**77**；B3 整数平方根（Newton）144→**12**；
/// B4 调和数 H10*1000=2928 → 低 8 位 **112**；B5 360=2³·3²·5 质因数个数（含重数）→**6**；
/// B6 gcd(48,18)=6、lcm=144 → 6*10+4=**64**；B7 2×2 矩阵快速幂 `[[1,1],[1,0]]^5`→(r00*10+r11)=**83**；
/// B8 迭代 fib(12)=144 → **144**；B9 Collatz(27) 步数→**111**。
/// 记录：试除素数（`d*d<=n` + break）；Newton 整数 sqrt（`(x+n/x)/2`）；f64 调和级数；质因数分解；`gcd` 函数 + lcm；
/// **struct `Mat` 值语义 + 返回 struct 的 `fn mm(Mat, Mat) Mat`** 做矩阵快速幂；迭代 fib；Collatz `3n+1`。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r28_iterative_numeric_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r28/B1_primes_count.man", 15),
        ("b18r28/B2_sum_primes.man", 77),
        ("b18r28/B3_isqrt.man", 12),
        ("b18r28/B4_harmonic.man", 112),
        ("b18r28/B5_prime_factors.man", 6),
        ("b18r28/B6_gcd_lcm.man", 64),
        ("b18r28/B7_matrix_pow.man", 83),
        ("b18r28/B8_fib_iter.man", 144),
        ("b18r28/B9_collatz.man", 111),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：迭代数值算法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH155_ITERATIVE_NUMERIC cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R29（B18 第二十九轮；GAP-25/GL-11j 错编译检测体系化（批 156；状态机/控制流 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r29；exit code=返回值低 8 位）：
/// E1 红绿灯 9 次迁移→Green 计 3；E2 闸机（coin=0/push=1）→unlock 2 次×10=**20**；E3 奇偶 DFA（even 访问）→**2**；
/// E4 continue 奇数和 1..19→**100**；E5 break 三角和 >100 的最小 n→**14**；E6 嵌套 break 计数→**10**；
/// E7 重试 3 次成功 → attempts*10+1=**31**；E8 enum 载荷 Mode::Add/Mul 折叠 acc=**32**；E9 continue 跳过 3 的倍数→**75**。
/// 记录：enum 状态 `fn next(Light) Light` 返回 match 表达式；`fn is_locked(State) bool` 辅助；`if`/`else` 分支迁移；
/// `while` 中 `continue`/`break`（含内层 break）；`bool` 翻转 `!even`；`Vec<Mode>` + for-in + `acc = match m {...}` 载荷折叠。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r29_state_machine_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r29/E1_traffic_light.man", 3),
        ("b18r29/E2_turnstile.man", 20),
        ("b18r29/E3_dfa_even_ones.man", 2),
        ("b18r29/E4_continue_odd_sum.man", 100),
        ("b18r29/E5_break_triangular.man", 14),
        ("b18r29/E6_nested_break_count.man", 10),
        ("b18r29/E7_retry_attempts.man", 31),
        ("b18r29/E8_mode_accumulator.man", 32),
        ("b18r29/E9_fizzbuzz_sum.man", 75),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：状态机/控制流运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH156_STATE_MACHINE cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R30（B18 第三十轮；GAP-25/GL-11j 错编译检测体系化（批 157；多函数模块/相互调用 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r30；exit code=返回值低 8 位）：
/// F1 函数链 f→g→h(4)=**22**；F2 `clamp(x,lo,hi)` 三例 3+0+5=**8**；F3 `fn sum(v: Vec<i64>) i64`→**10**；
/// F4 `make(n) Pt`+`add(Pt,Pt) Pt`→(4,8)→**48**；F5 `classify→code` 1+2+3=**6**；F6 `safe_div→Option` 5+7=**12**；
/// F7 `dsum(fact(5))`=dsum(120)=**3**；F8 `fn arrsum(a: &[i64])` + `arrsum(&arr)`→**10**；F9 `fn minmax → (i64,i64)`→**73**。
/// 记录：多函数链式调用；多参数 helper；**Vec 按值传参**；**struct 返回/传参**；**enum 返回 + match 映射**；
/// **Option 返回 + match 解包**；`&[i64]` 切片参数接受 `&arr`（`[i64;4]` 自动借为切片）；**tuple 返回 `(i64,i64)`**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r30_helper_functions_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r30/F1_fn_chain.man", 22),
        ("b18r30/F2_clamp.man", 8),
        ("b18r30/F3_sum_vec_helper.man", 10),
        ("b18r30/F4_struct_helpers.man", 48),
        ("b18r30/F5_enum_helpers.man", 6),
        ("b18r30/F6_option_helper.man", 12),
        ("b18r30/F7_fact_dsum.man", 3),
        ("b18r30/F8_slice_helper.man", 10),
        ("b18r30/F9_tuple_return.man", 73),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：多函数模块运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH157_HELPER_FUNCTIONS cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R31（B18 第三十一轮；GAP-25/GL-11j 错编译检测体系化（批 158；结构体值语义：嵌套/Option/Result 字段 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r31；exit code=返回值低 8 位）：
/// G1 结构体拷贝语义（`let mut b = a; b.x=9` 不改 a）→**19**；G2 嵌套 struct（Outer{i:Inner,n}）→**9**；
/// G3 `Option<i64>` 字段 match（Some 5 + None→7）→**12**；G4 `Result<i64,i64>` 字段 match（10+3）→**13**；
/// G5 `Option<Pt>` Some(Pt(3,4))→**34**；G6 `Result<Pt,i64>`（Ok 12 + Err 5）→**17**；
/// G7 `Vec<Pt>` 元素 for-in 求和→**10**；G8 `Outer{ i: Pt }` 经 `o.i.shift(3,4)`（&mut self 嵌套字段）→**46**；
/// G9 按值传 struct 给 `fn swap(p: Pt) Pt`，原值不变→**12**。
/// 记录：**struct 值语义（拷贝）**；嵌套字段读写；`Option<T>`/`Result<T,E>` 作 struct 字段并 match（Copy/移动字段）；
/// `Option<Pt>`/`Result<Pt,i64>`；`Vec<Pt>` for-in；`&mut self` 经嵌套字段调用；按值传 struct 返回新 struct。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r31_struct_semantics_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r31/G1_struct_copy.man", 19),
        ("b18r31/G2_nested_struct.man", 9),
        ("b18r31/G3_option_field.man", 12),
        ("b18r31/G4_result_field.man", 13),
        ("b18r31/G5_option_struct.man", 34),
        ("b18r31/G6_result_struct.man", 17),
        ("b18r31/G7_struct_in_vec.man", 10),
        ("b18r31/G8_nested_mut_method.man", 46),
        ("b18r31/G9_struct_pass_value.man", 12),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：结构体值语义运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH158_STRUCT_SEMANTICS cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R32（B18 第三十二轮；GAP-25/GL-11j 错编译检测体系化（批 159；递归数据结构：堆式数组二叉树/BST/最小堆 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r32；exit code=返回值低 8 位）：
/// 堆式数组树 `[0,5,3,8,1,4,7,9]`（i 的子 2i/2i+1）：H1 节点和→**37**；H2 递归中序（`&mut Vec<i64>` 输出）→out[6]*10+out[0]=**91**；
/// H3 递归前序→out[0]*10+out[4]=**58**；H4 递归树高→**3**；H5 叶子数→**4**；H6 节点数→**7**；
/// H7 BST 搜索深度：depth(7)*10+depth(3)=**21**；H8 最小堆 heapify + 提取 3 次（1+3+4）→**8**；H9 最大根叶路径和（5+8+9）→**22**。
/// 记录：**递归函数收 `t: &[i64]`、`i: usize` 与 `out: &mut Vec<i64>`**（`&t` 传切片）；`2*i`/`2*i+1` 堆式索引；
/// 递归树高/叶子/节点/最大路径；BST 迭代搜索；最小堆 `sift-down`（`l<=size` 边界）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r32_tree_recursion_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r32/H1_tree_sum.man", 37),
        ("b18r32/H2_inorder.man", 91),
        ("b18r32/H3_preorder.man", 58),
        ("b18r32/H4_height.man", 3),
        ("b18r32/H5_leaves.man", 4),
        ("b18r32/H6_count_nodes.man", 7),
        ("b18r32/H7_bst_search_depth.man", 21),
        ("b18r32/H8_min_heap_extract.man", 8),
        ("b18r32/H9_max_root_leaf.man", 22),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：递归树/堆运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH159_TREE_RECURSION cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R33（B18 第三十三轮；GAP-25/GL-11j 错编译检测体系化（批 160；tuple 容器 `Vec<(i64,i64)>` 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r33；exit code=返回值低 8 位）：
/// I1 `Vec<(i64,i64)>` for-in 求和 1+2+3+4+5+6→**21**；I2 `p.0*10+p.1`→**79**；I3 `fn swap(p:(i64,i64))`→**83**；
/// I4 `[(i64,i64);3]` 数组 for-in `t.0*t.1`→**44**；I5 数 `p.0<p.1`（3 对）→**3**；I6 按和冒泡排序 pairs→f.0*10+l.1=**15**；
/// I7 `fn map_pair((i64,i64)) (i64,i64)`→**65**；I8 filter `p.1>3` 求 p.0 和→**8**；I9 对差绝对值之和→**7**。
/// 记录：tuple `(i64,i64)` 作为 Vec 元素/数组元素/函数参数/返回值；`p.0`/`p.1`；元组整体赋值 `v[j]=b`（值语义）；
/// tuple 不能直接 `<` 比较（I6 用 `a.0+a.1` 自定义键冒泡）；`vec_push(v, (x,y))`。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r33_tuple_containers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r33/I1_tuple_vec_sum.man", 21),
        ("b18r33/I2_tuple_access.man", 79),
        ("b18r33/I3_tuple_swap.man", 83),
        ("b18r33/I4_tuple_array.man", 44),
        ("b18r33/I5_pairs_count.man", 3),
        ("b18r33/I6_pair_sort_by_sum.man", 15),
        ("b18r33/I7_pair_map.man", 65),
        ("b18r33/I8_pair_filter_sum.man", 8),
        ("b18r33/I9_pair_abs_diff.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：tuple 容器运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH160_TUPLE_CONTAINERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R34（B18 第三十四轮；GAP-25/GL-11j 错编译检测体系化（批 161；综合算法：区间/贪心/拓扑/Dijkstra 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r34；exit code=返回值低 8 位）：
/// J1 区间合并（1,4）(2,6)(8,10)(9,12)→2 段、末 end=12 → 2*10+12=**32**；J2 并集长度 5+4=**9**；
/// J3 会议重叠最大并发（0-30 覆盖全部 3 个）→**3**；J4 Kahn 拓扑序长度 6 即有效→**1**；J5 5 节点 Dijkstra 距离和（0+3+1+8+11）→**23**；
/// J6 贪心找零 63（25/10/5/1）→**6** 枚；J7 活动选择（按 end 排序）→**3**；J8 买卖股票最大利润（1→6）→**5**；
/// J9 旋转有序数组找 0 → 下标**4**。
/// 记录：`Vec<(i64,i64)>` 按 start/end 冒泡；区间合并/并集长度/重叠计数；Kahn（indeg 数组 + 邻接矩阵 + 队列 Vec）；
/// O(n²) Dijkstra（`999` 为 INF、`vis` 数组、松弛）；贪心找零；活动选择；股票最大利润；旋转数组二分。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r34_advanced_algorithms_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r34/J1_interval_merge.man", 32),
        ("b18r34/J2_interval_union_len.man", 9),
        ("b18r34/J3_meeting_rooms.man", 3),
        ("b18r34/J4_topological.man", 1),
        ("b18r34/J5_dijkstra_small.man", 23),
        ("b18r34/J6_greedy_coins.man", 6),
        ("b18r34/J7_activity_selection.man", 3),
        ("b18r34/J8_buy_sell_stock.man", 5),
        ("b18r34/J9_rotated_search.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：综合算法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH161_ADVANCED_ALGORITHMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R35（B18 第三十五轮；GAP-25/GL-11j 错编译检测体系化（批 162；边界/数值边界 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r35；exit code=返回值低 8 位）：
/// K1 `-7/3=-2`、`-7%3=-1`（截断向零）→ (q+10)*10+(r+10)=**89**；K2 i64::MAX 比较→**1**；K3 i64::MIN（`-MAX-1`）比较+`m+1`→**1**；
/// K4 i32 边界 `-2147483648 < 2147483647`→**1**；K5 u64::MAX 比较→**1**；K6 `-8 >> 1 = -4`（算术右移）→**1**；
/// K7 u8 0/255 比较→**1**；K8 负模归一 `((n%m)+m)%m` = **2**；K9 手写 `abs(-42)+abs(7)-40` → **9**。
/// 记录：负被除数 `%`/`/` 截断向零（`-7%3=-1`，非 Python 模）；i64::MAX/MIN/i32::MIN/u64::MAX 字面量与比较；
/// 算术右移负数保号；u8 边界比较；负模归一技巧；`abs` 用 `0i64 - x`。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r35_numeric_boundaries_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r35/K1_neg_div_mod.man", 89),
        ("b18r35/K2_i64_max.man", 1),
        ("b18r35/K3_i64_min.man", 1),
        ("b18r35/K4_i32_bounds.man", 1),
        ("b18r35/K5_u64_max.man", 1),
        ("b18r35/K6_shift_neg.man", 1),
        ("b18r35/K7_u8_bounds.man", 1),
        ("b18r35/K8_mod_normalize.man", 2),
        ("b18r35/K9_abs.man", 9),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数值边界运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH162_NUMERIC_BOUNDARIES cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R36（B18 第三十六轮；GAP-25/GL-11j 错编译检测体系化（批 163；字符串/字符边界 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r36；exit code=返回值低 8 位）：
/// M1 空串 `string_from("")`（len 0 / `string_eq_str("")` / push_char→"x"）score→**6**；
/// M2 100 个 'a' 长串（len 100、首尾切片）→**100**；M3 insert/remove 序列 "ac"→"abc"→"abcd"→remove(1)→"acd"→insert(0,'x')→"xacd" → len*10+1=**41**；
/// M4 `string_replace("-","+")` 全量 → len 5→**5**；M5 replace 未命中保留原串 len 3→**3**；
/// M6 truncate 3 + clear + push 'z' → 3*10+1=**31**；M7 切片 `s[0..1]`/`s[5..6]`/`s[2..4]`/`s[0..6]` 4 项全真→**4**；
/// M8 `string_reverse("abcde")`→"edcba" → len*10+1=**51**；M9 `string_eq_str`+`string_eq(String,String)` 5+2+10=**17**。
/// 记录：空串 `string_eq_str(s,"")` 可用；长串 100 字符；`string_insert(s, idx, char)`/`string_remove(s, idx)->char`/`string_truncate(s, usize)`/`string_clear`；
/// `string_replace(&s, from, to)` 全量（未命中原串）；端到端切片 `&s[0..1usize]`/`&s[99..100usize]`。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r36_string_boundaries_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r36/M1_empty_string.man", 6),
        ("b18r36/M2_long_string.man", 100),
        ("b18r36/M3_insert_remove_seq.man", 41),
        ("b18r36/M4_replace_multiple.man", 5),
        ("b18r36/M5_replace_no_match.man", 3),
        ("b18r36/M6_truncate_clear.man", 31),
        ("b18r36/M7_slice_bounds.man", 4),
        ("b18r36/M8_reverse.man", 51),
        ("b18r36/M9_string_compare.man", 17),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：字符串边界运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH163_STRING_BOUNDARIES cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R37（B18 第三十七轮；GAP-25/GL-11j 错编译检测体系化（批 164；函数指针/高阶回调 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r37；exit code=返回值低 8 位）：
/// N1 `fn(i64,i64)->i64` 参数 + `apply2(add,20,22)`→**42**；N2 struct 字段 `f: fn(i64)->i64` 经 `&self` 方法调用→16；
/// N3 字段重赋值 `o.f = dbl`→**6**；N4 **`Vec<fn(i64)->i64>`** 取元素赋局部变量调用→16；N5 **`[fn(i64)->i64;3]`** 函数表→**29**；
/// N6 谓词 `fn(i64)->bool` + `&[i64]` 过滤求和→**12**；N7 高阶 fold（add/mul 两回调）→**34**；N8 `pick(bool) -> fn(i64)->i64`→**20**；
/// N9 三层链 `chain(sq,dbl,inc,2)`→**36**。
/// 记录：`fn(...) -> ...` 作参数/返回/struct 字段/Vec 元素/数组元素；**数组元素直接调用 `ops[i](x)` → E-RESOLVE-NOT-CALLABLE（「只能调用函数名」）**，
/// 须先 `let f: fn(...) = ops[i]` 再 `f(x)`；`(&self).f` 读出后赋局部变量调用可行；`fn(i64)->bool` 作谓词。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r37_fnptr_higher_order_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r37/N1_fnptr_two_args.man", 42),
        ("b18r37/N2_fnptr_struct_method.man", 16),
        ("b18r37/N3_fnptr_field_assign.man", 6),
        ("b18r37/N4_fnptr_vec_dispatch.man", 16),
        ("b18r37/N5_fnptr_array_table.man", 29),
        ("b18r37/N6_fnptr_predicate.man", 12),
        ("b18r37/N7_fnptr_fold.man", 34),
        ("b18r37/N8_fnptr_pick.man", 20),
        ("b18r37/N9_fnptr_chain3.man", 36),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：函数指针/高阶回调运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH164_FNPTR_HIGHER_ORDER cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R38（B18 第三十八轮；GAP-25/GL-11j 错编译检测体系化（批 165；错误处理组合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r38；exit code=返回值低 8 位）：
/// O1 `?` 两步链 `step1→step2→*2`（x=3）→**24**；O2 `?` 遇 Err(7) 提前返回 + Ok 路径 → 7*10+6=**76**；
/// O3 `half` Option 链（20→10→5；5→None→9）→ 5*10+9=**59**；O4 嵌套 `Result<Result<i64,i64>,i64>` 三层 match → 5+2+3=**10**；
/// O5 `Result<Option<i64>,i64>` 三层 match → 5+7+2=**14**；O6 循环内 `?` 传播（-3 → Err(3)；全正 → 6）→ 3*10+6=**36**；
/// O7 `is_ok(match)` 谓词（Ok/Err）→**7**；O8 Err 载荷（-5→5；20→120；3→6）→**131**；O9 `?` 链 + match fallback（34 + 101）→**135**。
/// 记录：`?` 链/遇错提前返回/循环内 `?`；`Result<Result<…>>`/`Result<Option<…>>` 嵌套需逐层显式标注类型（否则 E-INFER-AMBIGUOUS）；
/// `is_ok` 用 `match` 全臂返回 bool；Err 带载荷；match fallback 模式。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r38_error_handling_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r38/O1_question_chain.man", 24),
        ("b18r38/O2_question_err.man", 76),
        ("b18r38/O3_option_halve.man", 59),
        ("b18r38/O4_nested_result.man", 10),
        ("b18r38/O5_result_option.man", 14),
        ("b18r38/O6_question_in_loop.man", 36),
        ("b18r38/O7_result_is_ok.man", 7),
        ("b18r38/O8_result_err_values.man", 131),
        ("b18r38/O9_mixed_fallback.man", 135),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：错误处理组合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH165_ERROR_HANDLING cases={} opt_levels=4",
        cases.len()
    );
}

/// B18-R39（B18 第三十九轮；GAP-25/GL-11j 错编译检测体系化（批 166；综合大程序：多算法整合 4 O 级））：
/// 9 形状×4 O 级、stderr 空（归档 b18r39；exit code=返回值低 8 位）：
/// P1 库存报表（Vec<Item>、总价、贵项计数）→**126**；P2 词频统计（43 字符/8 空格/4 个 'o'）→ words*10+os=**94**；
/// P3 2×2 矩阵乘（c00*10+c11=19*10+50）→**240**；P4 购物车（小计 115>100 打 9 折）→**104**；
/// P5 成绩单（avg=372/5=74、pass=4；max=95/min=42）→**78**；P6 图书（total/10=76；maxid=2）→**76**；
/// P7 银行账户（Vec<Account> 字段写：存/取/余额不足；终值 120+70+30）→**220**；P8 字符频次（HashMap，banana 的 a=3）→**3**；
/// P9 机器人 5×5 行走（方向 0..3、越界跳过、终位 (2,1)）→**21**。
/// 记录：struct + Vec + for-in + 字段写；String 逐字符统计；二维矩阵乘；折扣分支；avg/max/min/pass；
/// HashMap<char as i64, i64> 频次；坐标模拟与越界检查。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B18 非 B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b18_r39_integrated_programs_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b18r39/P1_inventory.man", 126),
        ("b18r39/P2_word_stats.man", 94),
        ("b18r39/P3_matrix_product.man", 240),
        ("b18r39/P4_shopping_cart.man", 104),
        ("b18r39/P5_scoreboard.man", 78),
        ("b18r39/P6_library.man", 76),
        ("b18r39/P7_bank.man", 220),
        ("b18r39/P8_char_freq.man", 3),
        ("b18r39/P9_robot_walk.man", 21),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：综合大程序运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B18_BATCH166_INTEGRATED_PROGRAMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R1（B19 第一轮；GAP-25/GL-11j 错编译检测体系化（批 167；集合运算（有序并/交/差/对称差/子集判断/有序合并/多重集交/包含查询/去重） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r1；exit code=返回值低 8 位）：
/// S1 `有序并集去重求和（[1,3,5,7] ∪ [2,3,6,7,8]）→ 32`→**32**；S2 `有序交集（[1,3,5,7,9] ∩ [3,4,5,9,10]）和 17、计数 3 → 17*10+3=173`→**173**；S3 `有序差集（A\B 和 18；B\A 和 12）→ 18*10+12=192`→**192**；S4 `对称差（[1,2,3,4] △ [3,4,5,6] = {1,2,5,6}）和 14、计数 4 → 144`→**144**；S5 `子集判断（[2,4,6]⊆[1..7] 真；[1,9] 假；[3,5,7] 真）→ 2*10+1=21`→**21**；S6 `两有序数组合并入 Vec（[1,2,3,4,7,8,9]）加权和 → 176`→**176**；S7 `多重集交集（[1,1,2,3,3,3] ∩ [1,2,2,3,3] = [1,2,3,3]）和 9、计数 4 → 94`→**94**；S8 `包含查询（[5,2,9,6,7] 各查 [9,2,5,7]）：命中 4、缺失 1 → 41`→**41**；S9 `有序去重（[1,1,2,2,2,3,4,4] → [1,2,3,4]）和 10、计数 4 → 104`→**104**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r1_set_operations_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r1/S1_union.man", 32),
        ("b19r1/S2_intersection.man", 173),
        ("b19r1/S3_difference.man", 192),
        ("b19r1/S4_symmetric_diff.man", 144),
        ("b19r1/S5_subset.man", 21),
        ("b19r1/S6_sorted_merge.man", 176),
        ("b19r1/S7_multiset_intersection.man", 94),
        ("b19r1/S8_contains_queries.man", 41),
        ("b19r1/S9_dedup_sorted.man", 104),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：集合运算运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH167_SET_OPERATIONS cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R2（B19 第二轮；GAP-25/GL-11j 错编译检测体系化（批 168；前缀和与差分（区间和/前缀计数/前缀最值/差分区间加/二维前缀和/零和最长段/最低前缀） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r2；exit code=返回值低 8 位）：
/// A1 `前缀和数组，区间和 sum[1,4)=6、sum[2,5)=10 → 6*10+10=70`→**70**；A2 `多组区间和（[0,3)=8、[1,5)=11、[2,6)=19）→ 8*10+11+19=110`→**110**；A3 `前缀最值递增：4→7→9 共 3 次，新最大值和 20 → 3*10+20=50`→**50**；A4 `前缀和 [0,2,-1,0,4,2,0]：零前缀 2、正前缀 3 → 23`→**23**；A5 `差分区间加（[1,4)+5、[0,3)+2、[2,6)+1）→ 数组 [2,7,8,6,1,1] 和 25`→**25**；A6 `差分更新后区间和 [1,5)=19、总和 26 → 19*10+26=216`→**216**；A7 `二维前缀和：矩形 [0,2)×[1,3) 和 16、[1,3)×[1,3) 和 28 → 188`→**188**；A8 `前缀和 [0,1,0,2,0,3,0,4]：零和最长段 6、零前缀 3 → 63`→**63**；A9 `前缀 [0,5,3,-1,2,1,-2,0]：最低 -2、最大回撤 7 → 2*10+7=27`→**27**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r2_prefix_sums_difference_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r2/A1_prefix_range_sum.man", 70),
        ("b19r2/A2_prefix_multi_query.man", 110),
        ("b19r2/A3_prefix_max_growth.man", 50),
        ("b19r2/A4_prefix_zero_positive.man", 23),
        ("b19r2/A5_diff_range_add.man", 25),
        ("b19r2/A6_diff_range_sum.man", 216),
        ("b19r2/A7_2d_prefix_rect.man", 188),
        ("b19r2/A8_zero_sum_longest.man", 63),
        ("b19r2/A9_prefix_min_drawdown.man", 27),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：前缀和与差分运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH168_PREFIX_SUMS_DIFFERENCE cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R3（B19 第三轮；GAP-25/GL-11j 错编译检测体系化（批 169；双指针与滑动窗口（定长窗口最大和/最短覆盖子数组/最长无重复/最多翻转最长1/移零/去重/两数和/三元组计数/偶奇划分） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r3；exit code=返回值低 8 位）：
/// W1 `定长窗口 k=3 最大和（[2,1,5,1,3,2,6,1]）→ 3+2+6=11`→**11**；W2 `最短子数组和 ≥7（[2,3,1,2,4,3]）→ 长度 2、起点 4 → 24`→**24**；W3 `最长无重复子数组（[1,2,3,1,2,3,2,2]）→ 长度 3、n=8 → 38`→**38**；W4 `最多翻转 2 个 0 的最长 1 窗口（[1,0,1,0,1,1,0,1]）→ [1,0,1,1,0,1] 长 6`→**6**；W5 `原地移零（[0,1,0,3,12] → [1,3,12,0,0]）加权和 → 43`→**43**；W6 `有序数组原地去重（[1,1,2,2,3,4,4] → [1,2,3,4]）→ 4*10+10=50`→**50**；W7 `有序两数和 target=18（[2,7,11,15]）→ 1-based 下标 2,3 → 23`→**23**；W8 `三元组和 <10 计数（[1,2,3,4,5]）→ 6`→**6**；W9 `稳定偶/奇划分（[5,2,8,1,9,4] → [2,8,4,5,1,9]）加权和 → 109`→**109**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r3_two_pointers_sliding_window_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r3/W1_window_max_sum.man", 11),
        ("b19r3/W2_min_window_len.man", 24),
        ("b19r3/W3_longest_unique.man", 38),
        ("b19r3/W4_longest_ones_flip.man", 6),
        ("b19r3/W5_move_zeroes.man", 43),
        ("b19r3/W6_remove_duplicates.man", 50),
        ("b19r3/W7_two_sum_sorted.man", 23),
        ("b19r3/W8_triplet_count.man", 6),
        ("b19r3/W9_even_odd_partition.man", 109),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：双指针与滑动窗口运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH169_TWO_POINTERS_SLIDING_WINDOW cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R4（B19 第四轮；GAP-25/GL-11j 错编译检测体系化（批 170；字符串分词与词处理（词数/元音计数/首字母前缀/反序词/词长统计/回文词/公共前缀/字符计数/词频/字符分类） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r4；exit code=返回值低 8 位）：
/// T1 `词数/元音数（"the quick brown fox jumps"）→ 5*10+6=56`→**56**；T2 `首字母查询（"alpha beta gamma delta apple"）：a 开头 2、b 开头 1 → 21`→**21**；T3 `反序词（"one two three" → "three two one"）比较相等 → 31`→**31**；T4 `词长统计（"red green blue"）：和 12、最长 5 → 12*10+5=125`→**125**；T5 `回文词计数（level/civic/hello/noon/world）→ 3 个回文、5 词 → 35`→**35**；T6 `最长公共前缀（flower/flow/flight）→ 前缀长 2、3 词 → 23`→**23**；T7 `字符计数（"banana"：a=3、n=2）→ 32`→**32**；T8 `词频（go/stop/go/go/stop/up）：众数 3、不同词 3 → 33`→**33**；T9 `字符分类（"Ab3xY9!"）：大写 2、小写 2、数字 2 → 222`→**222**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r4_word_processing_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r4/T1_word_count_vowels.man", 56),
        ("b19r4/T2_word_starts_with.man", 21),
        ("b19r4/T3_reverse_word_order.man", 31),
        ("b19r4/T4_word_length_stats.man", 125),
        ("b19r4/T5_palindrome_words.man", 35),
        ("b19r4/T6_longest_common_prefix.man", 23),
        ("b19r4/T7_count_letters.man", 32),
        ("b19r4/T8_word_frequency.man", 33),
        ("b19r4/T9_char_classes.man", 222),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：字符串分词与词处理运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH170_WORD_PROCESSING cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R5（B19 第五轮；GAP-25/GL-11j 错编译检测体系化（批 171；二分答案（整数 sqrt/最小速率/分割数组/运载能力/首个坏版本/插入位置/计数≤x/旋转数组最小/峰值下标） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r5；exit code=返回值低 8 位）：
/// B1 `二分整数 sqrt(50) → 7（7²=49≤50，8²>50）`→**7**；B2 `最低吃香蕉速率（piles [3,6,7,11]、h=8）→ 速率 4、总时 8 → 48`→**48**；B3 `分割数组最小最大和（[7,2,5,10,8]、m=2）→ 18、首段 3 个 → 183`→**183**；B4 `运载能力（[1..10]、D=5）→ 容量 15、天数 5 → 155`→**155**；B5 `首个坏版本（good 1..6、bad 7..10）→ 7`→**7**；B6 `lower_bound [1,3,5,6]：target 5→2、2→1、7→4 → 2*100+1*10+4=214`→**214**；B7 `计数 ≤x（[1,2,2,3,5,8,13]：x=2→3、x=5→5）→ 35`→**35**；B8 `旋转有序数组 [4,5,6,7,0,1,2] 最小值下标 → 4`→**4**；B9 `峰值下标（[1,2,1,3,5,6,4]）→ 下标 5、值 6 → 56`→**56**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r5_binary_search_answer_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r5/B1_integer_sqrt.man", 7),
        ("b19r5/B2_min_eating_speed.man", 48),
        ("b19r5/B3_split_array.man", 183),
        ("b19r5/B4_ship_capacity.man", 155),
        ("b19r5/B5_first_bad_version.man", 7),
        ("b19r5/B6_search_insert.man", 214),
        ("b19r5/B7_count_le.man", 35),
        ("b19r5/B8_rotated_min_index.man", 4),
        ("b19r5/B9_peak_index.man", 56),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：二分答案运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH171_BINARY_SEARCH_ANSWER cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R6（B19 第六轮；GAP-25/GL-11j 错编译检测体系化（批 172；并查集（连通分量计数/冗余边检测/连通查询/合并次数/朋友圈/按大小合并/图连通分量/环检测/连通对数） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r6；exit code=返回值低 8 位）：
/// F1 `连通分量计数 n=6 边 (0,1),(1,2),(3,4) → 分量 3、合并 3 → 33`→**33**；F2 `冗余边检测（(0,1),(1,2),(2,0),(3,4)）→ 下标 2、u=2 → 22`→**22**；F3 `连通查询（n=8：0-1-2-3、5-6-7；(0,3) 是、(0,7) 否、(5,7) 是、(3,4) 否）→ 是2、否2、合并5 → 225`→**225**；F4 `合并次数（n=10、7 条边全合并）→ 分量 3、成功合并 7 → 37`→**37**；F5 `朋友圈（n=5 边 (0,1),(1,2),(3,4)）→ 圈数 2、最大 3、合并 3 → 233`→**233**；F6 `按大小合并（n=6 链式 union(0..5)）→ 根尺寸 6、合并 5 → 65`→**65**；F7 `图连通分量（n=5 边 (0,1),(2,3),(3,4)）→ 分量 2、最大 3、合并 3 → 23`→**23**；F8 `并查集环检测（(0,1),(1,2),(2,3),(3,1)）→ 冗余 1、首个下标 3 → 13`→**13**；F9 `连通对数（n=8 → 两个 4 元分量）→ 对数 12、合并 6 → 126`→**126**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r6_union_find_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r6/F1_component_count.man", 33),
        ("b19r6/F2_redundant_edge.man", 22),
        ("b19r6/F3_connectivity_queries.man", 225),
        ("b19r6/F4_merge_count.man", 37),
        ("b19r6/F5_friend_circles.man", 233),
        ("b19r6/F6_union_by_size.man", 65),
        ("b19r6/F7_graph_components.man", 23),
        ("b19r6/F8_cycle_detect.man", 13),
        ("b19r6/F9_connected_pairs.man", 126),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：并查集运行值应恒为 {want}"
            );
        }
    }
    println!("B19_BATCH172_UNION_FIND cases={} opt_levels=4", cases.len());
}

/// B19-R7（B19 第七轮；GAP-25/GL-11j 错编译检测体系化（批 173；图最短路与可达性（Floyd 全源/传递闭包/三色环检测/二分图/Kahn 拓扑/朴素 Dijkstra/Bellman-Ford/最短路计数/不可达对） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r7；exit code=返回值低 8 位）：
/// G1 `Floyd 全源最短路（4 节点）→ d[0][3]=6、d[1][3]=4 → 64`→**64**；G2 `传递闭包可达对（0→1→2→3、1→3、4→0）→ 10 对`→**10**；G3 `三色 DFS 环检测：有环图判环、无环图不判环 → 11`→**11**；G4 `二分图判定：4 环可二分、三角形不可 → 31`→**31**；G5 `Kahn 拓扑（2→0,2→1,0→3,1→3,3→4）→ 序 [2,0,1,3,4] 校验和 52`→**52**；G6 `朴素 Dijkstra（5 节点加权图，源 0）→ 距离 [0,3,1,8,11] 和 23`→**23**；G7 `Bellman-Ford 负边（4 节点 5 边）→ d[2]=1、d[3]=3 → 13`→**13**；G8 `DAG 最短路计数（6 节点 8 边）→ 路径 4 条、边 8 → 48`→**48**；G9 `可达/不可达对（4 节点仅 0→1、2→3）→ 可达 2、不可达 10 → 102`→**102**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r7_graph_shortest_paths_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r7/G1_floyd_all_pairs.man", 64),
        ("b19r7/G2_transitive_closure.man", 10),
        ("b19r7/G3_cycle_detect_three_color.man", 11),
        ("b19r7/G4_bipartite.man", 31),
        ("b19r7/G5_toposort_kahn.man", 52),
        ("b19r7/G6_dijkstra_small.man", 23),
        ("b19r7/G7_bellman_ford.man", 13),
        ("b19r7/G8_shortest_path_count.man", 48),
        ("b19r7/G9_unreachable_pairs.man", 102),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：图最短路与可达性运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH173_GRAPH_SHORTEST_PATHS cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R8（B19 第八轮；GAP-25/GL-11j 错编译检测体系化（批 174；回溯与枚举（全排列/组合/子集和/括号生成/N 皇后/网格单词搜索/组合总和/排列求和/岛屿计数） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r8；exit code=返回值低 8 位）：
/// R1 `全排列 [1,2,3] → 6 个、首元素和 12 → 6*10+12=72`→**72**；R2 `组合 C(5,2) → 10 个、元素总和 60 → 10*10+60=160`→**160**；R3 `子集和 [1..5]：和为 7 的子集 3 个、全部子集 32 → 62`→**62**；R4 `括号生成 n=3 → 5 个合法序列、总左括号 15 → 65`→**65**；R5 `N 皇后 n=4 → 2 解、n=6 → 4 解 → 24`→**24**；R6 `3×3 网格单词搜索：3 查询命中 2、未命中 1 → 21`→**21**；R7 `组合总和 [2,3,5] 目标和 8 → 3 种、硬币总数 9 → 39`→**39**；R8 `[1,2,3,4] 全排列数值总和 66660 % 256 → 100`→**100**；R9 `3×3 网格岛屿计数 → 3 个岛、最大 3 → 33`→**33**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r8_backtracking_enumeration_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r8/R1_permutations.man", 72),
        ("b19r8/R2_combinations.man", 160),
        ("b19r8/R3_subset_sums.man", 62),
        ("b19r8/R4_parentheses.man", 65),
        ("b19r8/R5_n_queens.man", 24),
        ("b19r8/R6_word_search.man", 21),
        ("b19r8/R7_combination_sum.man", 39),
        ("b19r8/R8_permutation_sum.man", 100),
        ("b19r8/R9_islands.man", 33),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：回溯与枚举运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH174_BACKTRACKING_ENUMERATION cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R9（B19 第九轮；GAP-25/GL-11j 错编译检测体系化（批 175；贪心进阶（跳跃游戏/加油站/分发饼干/区间调度/柠檬水找零/股票买卖/严格递增/分发糖果/盛水容器） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r9；exit code=返回值低 8 位）：
/// Y1 `最少跳跃次数（[2,3,1,1,4]）→ 2 跳、到末尾 4 → 24`→**24**；Y2 `加油站（gas [1,2,3,4,5]、cost [3,4,5,1,2]）→ 起点 3、总油 15 → 45`→**45**；Y3 `分发饼干（g [1,2,3]、s [1,1,2,3]）→ 满足 3 个、饼干和 6 → 36`→**36**；Y4 `活动选择（6 个区间按结束排序贪心）→ 选 3 个、终时 8 → 38`→**38**；Y5 `柠檬水找零 3 组：真、假、真 → 2*10+1=21`→**21**；Y6 `股票（[7,1,5,3,6,4]）：单次最大 5、多次合计 7 → 57`→**57**；Y7 `严格递增最少操作（[1,1,1]→3；[1,2,2]→1）→ 31`→**31**；Y8 `分发糖果（[1,0,2]→5；[1,2,2]→4）→ 5*10+4=54`→**54**；Y9 `盛水容器（[1,8,6,2,5,4,8,3,7]）→ 最大面积 7*7=49`→**49**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r9_greedy_algorithms_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r9/Y1_jump_game.man", 24),
        ("b19r9/Y2_gas_station.man", 45),
        ("b19r9/Y3_assign_cookies.man", 36),
        ("b19r9/Y4_interval_schedule.man", 38),
        ("b19r9/Y5_lemonade_change.man", 21),
        ("b19r9/Y6_stock_profit.man", 57),
        ("b19r9/Y7_strict_increasing.man", 31),
        ("b19r9/Y8_candy.man", 54),
        ("b19r9/Y9_container_water.man", 49),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：贪心进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH175_GREEDY_ALGORITHMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R10（B19 第十轮；GAP-25/GL-11j 错编译检测体系化（批 176；动态规划进阶（打家劫舍环/硬币最少/硬币组合数/编辑距离/LIS/最大乘积子数组/带障碍路径/最大正方形/最长回文子序列） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r10；exit code=返回值低 8 位）：
/// D1 `打家劫舍（[2,7,9,3,1]）：线性 12、环形 11 → 131`→**131**；D2 `硬币最少（[1,2,5]、amount 11）→ 3 枚、金额 11 → 41`→**41**；D3 `硬币组合数（[1,2,5]、amount 10，顺序无关）→ 10`→**10**；D4 `编辑距离：horse→ros=3、intention→execution=5 → 35`→**35**；D5 `最长递增子序列（[10,9,2,5,3,7,101,18]）→ 长 4、n 8 → 48`→**48**；D6 `最大乘积子数组（[2,3,-2,4]→6；[-2,0,-1]→0）→ 60`→**60**；D7 `带障碍路径（3×3，中心障碍）→ 2 条；无障碍 6 条 → 26`→**26**；D8 `最大正方形（4×4 矩阵）→ 边长 3、面积 9 → 93`→**93**；D9 `最长回文子序列：bbbab→4、cbbd→2 → 42`→**42**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r10_dp_advanced_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r10/D1_house_robber.man", 131),
        ("b19r10/D2_coin_change_min.man", 41),
        ("b19r10/D3_coin_change_ways.man", 10),
        ("b19r10/D4_edit_distance.man", 35),
        ("b19r10/D5_lis.man", 48),
        ("b19r10/D6_max_product_subarray.man", 60),
        ("b19r10/D7_unique_paths_obstacle.man", 26),
        ("b19r10/D8_maximal_square.man", 93),
        ("b19r10/D9_longest_palindrome_subseq.man", 42),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：动态规划进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH176_DP_ADVANCED cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R11（B19 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 177；字符串匹配（朴素计数/str_find/str_rfind/KMP 前缀函数/KMP 搜索/Z 函数/重叠计数/最小周期/旋转判断/变位词） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r11；exit code=返回值低 8 位）：
/// M1 `朴素匹配计数 "aba" in "abababa" → 3 次、n=7 → 37`→**37**；M2 `str_find / str_rfind "bc" in "xxabcabc" → 3 与 6 → 36`→**36**；M3 `KMP 前缀函数 "ababcabab" → pi 和 13、末值 4 → 134`→**134**；M4 `KMP 搜索 "aba" in "ababaaba" → 3 次、n=8 → 38`→**38**；M5 `Z 函数 "aabxaabx" → Z=[8,1,0,0,4,1,0,0] 和 14、z[4]=4 → 144`→**144**；M6 `重叠计数 "aa" in "aaaaa" → 4 次、n=5 → 45`→**45**；M7 `最小周期：ababab→2、abcabcabc→3 → 23`→**23**；M8 `旋转判断：abcde 是 cdeab 的旋转；不是 abced 的旋转 → 11`→**11**；M9 `变位词 3 对（listen/silent 是；abc/abd 否；aab/aba 是）→ 21`→**21**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r11_string_matching_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r11/M1_naive_count.man", 37),
        ("b19r11/M2_str_find_rfind.man", 36),
        ("b19r11/M3_kmp_prefix_fn.man", 134),
        ("b19r11/M4_kmp_search.man", 38),
        ("b19r11/M5_z_function.man", 144),
        ("b19r11/M6_overlap_count.man", 45),
        ("b19r11/M7_min_period.man", 23),
        ("b19r11/M8_rotation_check.man", 11),
        ("b19r11/M9_anagram_pairs.man", 21),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：字符串匹配运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH177_STRING_MATCHING cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R12（B19 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 178；堆与优先队列（最小堆 push/pop 排序/第 k 大/前 k 大和/三有序数组归并/两有序中位数/堆根/struct 手写堆/第 k 小/最小 k 对和） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r12；exit code=返回值低 8 位）：
/// H1 `最小堆 push [5,3,8,1,9,2] 后全 pop → [1,2,3,5,8,9] 加权和 128`→**128**；H2 `第 k 大（[3,2,1,5,6,4]、k=2）→ 5、k=2 → 52`→**52**；H3 `前 3 大之和（[1,5,3,9,7,2]）→ 9+7+5=21、个数 3 → 213`→**213**；H4 `三有序数组合并入最小堆全 pop → 1..9 周期加权和 96`→**96**；H5 `两有序数组中位数（[1,3]+[2]→2；[1,2]+[3,4]→2+3=5）→ 25`→**25**；H6 `最小堆 [9,7,5,3,1] 根 1、pop 后根 3 → 13`→**13**；H7 `struct MinHeap（数组字段 + &mut self 方法）：push 4,2,7,1；pop→1、2；len=2 → 122`→**122**；H8 `第 k 小（[7,10,4,3,20,15]、k=3）→ 7、k=3 → 73`→**73**；H9 `最小 k 对和（a [1,7,11]、b [2,4,6]、k=3）→ 3+5+7=15`→**15**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r12_heap_priority_queue_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r12/H1_min_heap_pop_order.man", 128),
        ("b19r12/H2_kth_largest.man", 52),
        ("b19r12/H3_top_k_sum.man", 213),
        ("b19r12/H4_merge_three_sorted.man", 96),
        ("b19r12/H5_median_two_sorted.man", 25),
        ("b19r12/H6_heap_root_after_pop.man", 13),
        ("b19r12/H7_struct_min_heap.man", 122),
        ("b19r12/H8_kth_smallest.man", 73),
        ("b19r12/H9_k_smallest_pairs.man", 15),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：堆与优先队列运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH178_HEAP_PRIORITY_QUEUE cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R13（B19 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 179；链表模拟（数组 next：反转/合并有序/中间节点/环检测/删倒数第 k/删值/相交/奇偶重排/回文） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r13；exit code=返回值低 8 位）：
/// L1 `数组链表反转（[1,2,3,4,5] → [5,4,3,2,1]）加权和 35`→**35**；L2 `合并两有序链表（[1,3,5]+[2,4,6]）→ 1,2,3,4,5,6 奇偶权 33`→**33**；L3 `快慢指针中间节点（6 节点→40；3 节点→20）→ 60`→**60**；L4 `Floyd 判环 + 入口（有环入口 1、无环 -1）→ 11`→**11**；L5 `删倒数第 2 个（[1,2,3,4,5]→[1,2,3,5]）→ 和 11、计数 4 → 114`→**114**；L6 `删所有值 3（[1,2,3,4,3,5]→[1,2,4,5]）→ 和 12、计数 4 → 124`→**124**；L7 `链表相交（共享节点池，交点索引 2、值 8）→ 82`→**82**；L8 `奇偶下标重排（[2,1,3,5,6,4,7]→[2,3,6,7,1,5,4]）加权和 117`→**117**；L9 `回文链表（[1,2,3,2,1] 是、[1,2,3] 否）→ 11`→**11**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r13_linked_list_via_arrays_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r13/L1_reverse_list.man", 35),
        ("b19r13/L2_merge_sorted_lists.man", 33),
        ("b19r13/L3_middle_node.man", 60),
        ("b19r13/L4_cycle_entry.man", 11),
        ("b19r13/L5_remove_nth_from_end.man", 114),
        ("b19r13/L6_remove_value.man", 124),
        ("b19r13/L7_intersection.man", 82),
        ("b19r13/L8_odd_even_reorder.man", 117),
        ("b19r13/L9_palindrome_list.man", 11),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：链表模拟（数组）运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH179_LINKED_LIST_VIA_ARRAYS cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R14（B19 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 180；树与遍历进阶（层序 BFS/最大深度/根叶路径和/直径/平衡判断/迭代中序/右视图/对称/最近公共祖先） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r14；exit code=返回值低 8 位）：
/// E1 `层序 BFS（树 [1,2,3,4,0,6,7,0,5]）→ 7 节点、末 5 → 75`→**75**；E2 `最大深度（树 [1,2,3,4,0,6,7,0,5]）→ 深 4、节点 7 → 47`→**47**；E3 `根叶路径和：5→12、6→10、7→11 → 33`→**33**；E4 `树直径（边数）→ 5、节点 7 → 57`→**57**；E5 `平衡判断：完全树真、左斜链假、单节点真 → 21`→**21**；E6 `迭代中序遍历（1,2,3,4,0,6,7,0,5）→ [4,5,2,1,6,3,7] 加权和 121`→**121**；E7 `右视图（逐层最右）：1、3、7、5 → 和 16、层数 4 → 164`→**164**；E8 `对称判断：[1,2,2,3,4,4,3] 真、[1,2,2,0,3,0,3] 假 → 11`→**11**；E9 `LCA（[1,2,3,4,5,6,7]）：(4,5)→2、(5,6)→1、(6,7)→3 → 213`→**213**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r14_tree_traversal_advanced_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r14/E1_level_order.man", 75),
        ("b19r14/E2_max_depth.man", 47),
        ("b19r14/E3_leaf_path_sum.man", 33),
        ("b19r14/E4_diameter.man", 57),
        ("b19r14/E5_is_balanced.man", 21),
        ("b19r14/E6_iterative_inorder.man", 121),
        ("b19r14/E7_right_view.man", 164),
        ("b19r14/E8_symmetric.man", 11),
        ("b19r14/E9_lca_binary_tree.man", 213),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：树与遍历进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH180_TREE_TRAVERSAL_ADVANCED cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R15（B19 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 181；BST 与有序集合（插入/查找/中序有序/高度/合法性验证/最小最大/floor-ceil/第 k 小/范围计数/前驱后继） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r15；exit code=返回值低 8 位）：
/// B1 `BST 插入 [5,3,7,1,4,6,8] 查找 4/8 命中、9 未命中 → 21`→**21**；B2 `BST 中序 [5,3,7,1,4,6,8] → [1,3,4,5,6,7,8] 加权和 167`→**167**；B3 `BST 高度（节点数）→ 3、节点 7 → 37`→**37**；B4 `BST 合法性：有效树真、左子树含 6 的树假 → 11`→**11**；B5 `BST 最小 1、最大 8 → 18`→**18**；B6 `BST floor/ceil：floor(6)=6、ceil(6)=6、floor(2)=1、ceil(2)=3 → 16`→**16**；B7 `BST 第 3 小 → 4、k=3 → 43`→**43**；B8 `BST 范围 [3,7] 计数 5、和 25 → 75`→**75**；B9 `BST 前驱/后继（5 的前驱 4、后继 6）→ 46`→**46**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r15_bst_ordered_set_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r15/B1_insert_search.man", 21),
        ("b19r15/B2_inorder_sorted.man", 167),
        ("b19r15/B3_bst_height.man", 37),
        ("b19r15/B4_validate_bst.man", 11),
        ("b19r15/B5_min_max.man", 18),
        ("b19r15/B6_floor_ceil.man", 16),
        ("b19r15/B7_kth_smallest.man", 43),
        ("b19r15/B8_range_count.man", 75),
        ("b19r15/B9_pred_succ.man", 46),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：BST 与有序集合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH181_BST_ORDERED_SET cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R16（B19 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 182；数学与组合计数（素数筛/杨辉三角/组合数/卡特兰数/欧拉函数/模逆/约数个数/完美数分类/阶乘尾零） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r16；exit code=返回值低 8 位）：
/// N1 `素数筛 ≤50 → 15 个素数、最大 47 → 197`→**197**；N2 `杨辉三角第 6 行 [1,6,15,20,15,6,1] 和 → 64`→**64**；N3 `组合数 C(6,2)=15、C(7,3)=35 → 185`→**185**；N4 `卡特兰数 C4=14、C3=5 → 145`→**145**；N5 `欧拉 φ(36)=12、φ(30)=8 → 128`→**128**；N6 `模逆 inv(3,7)=5、inv(7,15)=13 → 63`→**63**；N7 `约数个数 d(36)=9、d(60)=12 → 102`→**102**；N8 `完美/过剩/不足分类 [6,28,12,8] → 完美 2、过剩 1、不足 1 → 211`→**211**；N9 `阶乘尾零：100! → 24、25! → 6 → 246`→**246**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r16_number_theory_counting_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r16/N1_sieve_primes.man", 197),
        ("b19r16/N2_pascal_triangle.man", 64),
        ("b19r16/N3_combinations.man", 185),
        ("b19r16/N4_catalan.man", 145),
        ("b19r16/N5_euler_phi.man", 128),
        ("b19r16/N6_mod_inverse.man", 63),
        ("b19r16/N7_divisor_count.man", 102),
        ("b19r16/N8_perfect_abundant.man", 211),
        ("b19r16/N9_factorial_zeros.man", 246),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数学与组合计数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH182_NUMBER_THEORY_COUNTING cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R17（B19 第十七轮；GAP-25/GL-11j 错编译检测体系化（批 183；计算几何（曼哈顿/欧氏平方距离/圆内判断/矩形相交/鞋带面积/凸包单调链/点积叉积/直线侧/最近点对/点在三角形） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r17；exit code=返回值低 8 位）：
/// J1 `P(1,2) Q(4,6)：曼哈顿 7、欧氏平方 25 → 7*10+25=95`→**95**；J2 `圆内判断（圆心 0,0 r=3）：(2,2) 内、(1,1) 内、(3,3) 外 → 21`→**21**；J3 `矩形相交 4 例：重叠真、包含真、分离假、相切假 → 22`→**22**；J4 `鞋带面积：矩形 (0,0)(4,0)(4,3)(0,3) → 12；三角形 → 6 → 126`→**126**；J5 `单调链凸包（(0,0),(2,0),(2,2),(0,2),(1,1)）→ 4 顶点、周长 8 → 48`→**48**；J6 `向量 u(3,4)·v(1,2)：点积 11、叉积 2 → 112`→**112**；J7 `有向直线 (0,0)→(4,0)：(2,1) 左、(2,-1) 右、(3,0) 线上 → 123`→**123**；J8 `最近点对（5 点）→ 最小距离平方 5、n=5 → 55`→**55**；J9 `点在三角形 (0,0)(4,0)(0,4)：(1,1) 内→1、(2,2) 边上→2、(3,3) 外→3 → 123`→**123**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r17_geometry_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r17/J1_distances.man", 95),
        ("b19r17/J2_point_in_circle.man", 21),
        ("b19r17/J3_rect_overlap.man", 22),
        ("b19r17/J4_shoelace_area.man", 126),
        ("b19r17/J5_convex_hull.man", 48),
        ("b19r17/J6_dot_cross.man", 112),
        ("b19r17/J7_line_side.man", 123),
        ("b19r17/J8_closest_pair.man", 55),
        ("b19r17/J9_point_in_triangle.man", 123),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：计算几何运行值应恒为 {want}"
            );
        }
    }
    println!("B19_BATCH183_GEOMETRY cases={} opt_levels=4", cases.len());
}

/// B19-R18（B19 第十八轮；GAP-25/GL-11j 错编译检测体系化（批 184；日期与时间（闰年规则/月天数/年内第几天/星期推算/日期差/加天数/年龄/时分秒换算/闰年 2 月差） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r18；exit code=返回值低 8 位）：
/// C1 `闰年规则：1900 否、1996 是、2000 是、2023 否、2024 是、2100 否 → 3/6 → 36`→**36**；C2 `月天数：2024-02=29、2023-02=28、2024-04=30、2024-12=31 → 118`→**118**；C3 `年内第几天：2024-03-01=61、2023-03-01=60 → 121`→**121**；C4 `星期推算：2024-01-01 周一(1)、2024-12-25 周三(3) → 13`→**13**；C5 `日期差（当年 1/1→3/1）：2024=60、2023=59 → 119`→**119**；C6 `加天数：2023-12-25 + 10 天 → 2024-01-04 → 月*100+日=104`→**104**；C7 `年龄（生于 2000-02-29）：2024-02-28→23、02-29→24、03-01→24 → 71`→**71**；C8 `时分秒换算：1:02:03 = 3723 秒，%256 → 139`→**139**；C9 `2/28→3/1 日期差：2024 闰年 2 天、2023 平年 1 天 → 21`→**21**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r18_calendar_date_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r18/C1_leap_year.man", 36),
        ("b19r18/C2_days_in_month.man", 118),
        ("b19r18/C3_day_of_year.man", 121),
        ("b19r18/C4_weekday.man", 13),
        ("b19r18/C5_date_diff.man", 119),
        ("b19r18/C6_add_days.man", 104),
        ("b19r18/C7_age.man", 71),
        ("b19r18/C8_hms_seconds.man", 139),
        ("b19r18/C9_feb_diff.man", 21),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：日期与时间运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH184_CALENDAR_DATE cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R19（B19 第十九轮；GAP-25/GL-11j 错编译检测体系化（批 185；分数与有理数（约分/加法/减法/乘法/除法/比较/小数转分数/连分数求和/幂） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r19；exit code=返回值低 8 位）：
/// Q1 `约分 18/24 → gcd 6 → 3/4 → 34`→**34**；Q2 `分数加法 1/2 + 1/3 = 5/6 → 56`→**56**；Q3 `分数减法 3/4 - 1/6 = 7/12 → 82`→**82**；Q4 `分数乘法 2/3 × 9/4 = 3/2 → 32`→**32**；Q5 `分数除法 (3/4) ÷ (9/8) = 2/3 → 23`→**23**；Q6 `分数比较（2/3 vs 3/5 大；7/12 vs 3/5 小；1/2 vs 2/4 等）→ 123`→**123**；Q7 `小数转分数 0.75 = 75/100 → 3/4 → 34（另 0.125 → 1/8）`→**34**；Q8 `分数求和 1/2 + 1/3 + 1/4 + 1/6 = 5/4 → 54`→**54**；Q9 `分数幂 (2/3)^3 = 8/27 → 107`→**107**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r19_rational_arithmetic_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r19/Q1_reduce.man", 34),
        ("b19r19/Q2_add.man", 56),
        ("b19r19/Q3_sub.man", 82),
        ("b19r19/Q4_mul.man", 32),
        ("b19r19/Q5_div.man", 23),
        ("b19r19/Q6_compare.man", 123),
        ("b19r19/Q7_decimal_to_fraction.man", 34),
        ("b19r19/Q8_harmonic_sum.man", 54),
        ("b19r19/Q9_rational_power.man", 107),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：分数与有理数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH185_RATIONAL_ARITHMETIC cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R20（B19 第二十轮；GAP-25/GL-11j 错编译检测体系化（批 186；多项式运算（Horner 求值/加法/乘法/导数/积分系数/幂/综合除法/系数和/多点求值） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r20；exit code=返回值低 8 位）：
/// P1 `Horner 求值 2x³+3x²−x+5 在 x=2 → 16+12−2+5=31`→**31**；P2 `多项式加法 (1+2x+3x²)+(4+5x+6x²) = 5+7x+9x² → 系数和 21`→**21**；P3 `多项式乘法 (1+2x)(3+4x)=3+10x+8x² → 系数和 21、二次项 8 → 218`→**218**；P4 `导数 d/dx(5+3x+4x²+2x³)=3+8x+6x² 在 x=2 → 43`→**43**；P5 `积分系数 3+4x+6x² → 3x+2x²+2x³；x=2 → 6+8+16=30`→**30**；P6 `(1+x)^3 = 1+3x+3x²+x³ → 系数和 8、次数 3 → 83`→**83**；P7 `综合除法 (2x³−3x²+4x−5)÷(x−2) → 商 [2,1,6]、余 7 → 7*10+9=79`→**79**；P8 `系数和 p(1)=10、交错和 |p(−1)|=2 → 102`→**102**；P9 `多点求值 3x²+2x+1 在 x=0,1,2,3 → 1+6+17+34=58`→**58**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r20_polynomials_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r20/P1_horner_eval.man", 31),
        ("b19r20/P2_add.man", 21),
        ("b19r20/P3_mul.man", 218),
        ("b19r20/P4_derivative.man", 43),
        ("b19r20/P5_integral_coeff.man", 30),
        ("b19r20/P6_poly_power.man", 83),
        ("b19r20/P7_synthetic_division.man", 79),
        ("b19r20/P8_coeff_sums.man", 102),
        ("b19r20/P9_multipoint.man", 58),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：多项式运算运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH186_POLYNOMIALS cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R21（B19 第二十一轮；GAP-25/GL-11j 错编译检测体系化（批 187；统计与数值（均值/方差/标准差/中位数/众数/加权平均/滑动平均/分位数/最小二乘） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r21；exit code=返回值低 8 位）：
/// S1 `均值 [4,8,6,10,2] → 30/5=6、n=5 → 65`→**65**；S2 `总体方差 [2,4,4,4,5,5,7,9] → 均值5、方差4、n=8 → 48`→**48**；S3 `标准差 [2,4,4,4,5,5,7,9] → 方差4、标准差2 → 24`→**24**；S4 `中位数（奇 [1,1,2,3,4,5,9]→3；偶 [1,2,3,4]→2+3=5）→ 35`→**35**；S5 `众数 [1,2,2,3,3,3,4] → 众数 3、次数 3 → 33`→**33**；S6 `加权平均（分 [80,90,70] × 权 [2,3,5]）→ 780/10=78`→**78**；S7 `滑动平均窗口 3（[1..6]）→ [2,3,4,5] 和 14、4 项 → 144`→**144**；S8 `nearest-rank 分位数（[4,8,15,16,23,42]）：p25→8、p75→23 → 103`→**103**；S9 `最小二乘（(1,2),(2,3),(3,5),(4,6)）→ 斜率 1.4、截距 0.5 → 145`→**145**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r21_statistics_numerics_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r21/S1_mean.man", 65),
        ("b19r21/S2_variance.man", 48),
        ("b19r21/S3_stddev.man", 24),
        ("b19r21/S4_median.man", 35),
        ("b19r21/S5_mode.man", 33),
        ("b19r21/S6_weighted_mean.man", 78),
        ("b19r21/S7_moving_average.man", 144),
        ("b19r21/S8_percentile.man", 103),
        ("b19r21/S9_least_squares.man", 145),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：统计与数值运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH187_STATISTICS_NUMERICS cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R22（B19 第二十二轮；GAP-25/GL-11j 错编译检测体系化（批 188；编码与校验（RLE 编码/解码/Base64 三字节/十六进制/XOR 校验和/二进制补码和/奇偶统计/ISBN-10） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r22；exit code=返回值低 8 位）：
/// K1 `RLE 编码 "aaabbc" → 3 游程、编码长 6 → 36`→**36**；K2 `RLE 解码 "a3b2c1" → "aaabbc" 长 6、'a' 3 个 → 63`→**63**；K3 `Base64 三字节 "Man" → "TWFu" 比较相等 → 31`→**31**；K4 `十六进制 "Hi" → "4869" 比较相等 → 31`→**31**；K5 `Luhn：79927398713 合法、79927398710 非法 → 11`→**11**；K6 `ISBN-10：0306406152 合法、0306406153 非法 → 11`→**11**；K7 `XOR 校验和 "Man"：77 ^ 97 ^ 110 → 66`→**66**；K8 `奇 popcount 计数 1..10 → 1,2,4,7,8 共 5 个、n=10 → 60`→**60**；K9 `二进制补码和："Man" 字节和 284 → (256-28)%256=228`→**228**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r22_encoding_checksums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r22/K1_rle_encode.man", 36),
        ("b19r22/K2_rle_decode.man", 63),
        ("b19r22/K3_base64_three_bytes.man", 31),
        ("b19r22/K4_hex_encode.man", 31),
        ("b19r22/K5_luhn.man", 11),
        ("b19r22/K6_isbn10.man", 11),
        ("b19r22/K7_xor_checksum.man", 66),
        ("b19r22/K8_odd_popcount.man", 60),
        ("b19r22/K9_twos_complement_sum.man", 228),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：编码与校验运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH188_ENCODING_CHECKSUMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R23（B19 第二十三轮；GAP-25/GL-11j 错编译检测体系化（批 189；解析器与表达式求值（双栈 +−*/ 与括号/嵌套括号/CSV 求和/CSV 最值/kv 求和/json-lite/参数求和/词法计数） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r23；exit code=返回值低 8 位）：
/// X1 `双栈表达式 "12+3*4" → 24（乘法优先）`→**24**；X2 `双栈表达式 "2*(3+4)" → 14`→**14**；X3 `双栈表达式 "(1+2)*(3+4)-5" → 16`→**16**；X4 `CSV 求和 "1,2,3,4,5"（pop 右到左进位）→ 和 15、个数 5 → 155`→**155**；X5 `CSV 最值 "4,9,2,7,5" → 最大 9、最小 2 → 92`→**92**；X6 `kv 解析 "a=3;b=5;c=7" → 数字和 15、个数 3 → 153`→**153**；X7 `json-lite "{x:4,y:6}" → 值 4+6=10、2 字段 → 102`→**102**；X8 `参数 "--n=5 --k=3" → 数字和 8、个数 2 → 82`→**82**；X9 `词法计数 "12 + 34 * ( 5 - 2 )" → 9 token、4 数字 → 94`→**94**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r23_parsers_expression_eval_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r23/X1_eval_precedence.man", 24),
        ("b19r23/X2_eval_parens.man", 14),
        ("b19r23/X3_eval_nested.man", 16),
        ("b19r23/X4_csv_sum.man", 155),
        ("b19r23/X5_csv_max_min.man", 92),
        ("b19r23/X6_kv_parse.man", 153),
        ("b19r23/X7_json_lite.man", 102),
        ("b19r23/X8_args_sum.man", 82),
        ("b19r23/X9_tokenize_count.man", 94),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：解析器与表达式求值运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH189_PARSERS_EXPRESSION_EVAL cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R24（B19 第二十四轮；GAP-25/GL-11j 错编译检测体系化（批 190；矩阵进阶（转置/对称判断/单位阵判断/主副对角和/旋转 90°/矩阵加法缩放/2×2 行列式/稀疏非零计数/行最大值） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r24；exit code=返回值低 8 位）：
/// M1 `转置 2×3 → 3×2，加权校验和 → 86`→**86**；M2 `对称判断：[[1,2],[2,3]] 真、[[1,2],[3,4]] 假、[[5,0],[0,5]] 真 → 21`→**21**；M3 `单位阵判断：I3 真、换位阵假 → 11`→**11**；M4 `主对角和 16、副对角和 13（[[2,3,1],[4,5,6],[7,8,9]]）→ 173`→**173**；M5 `顺时针旋转 90°（1..9 矩阵）→ 加权校验和 225`→**225**；M6 `矩阵加法缩放 A+2B：[[1,2],[3,4]]+2[[5,6],[7,8]] → 和 62`→**62**；M7 `2×2 行列式：[[3,2],[1,4]]=10、[[5,3],[2,1]]=−1 → 10*10+|−1|=101`→**101**；M8 `稀疏矩阵 [[0,1,0],[2,0,3],[0,0,4]] → 非零 4、行和合计 10 → 50`→**50**；M9 `行最大值 [[1,5,3],[9,2,8],[4,7,6]] → 5+9+7=21、3 行 → 213`→**213**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r24_matrix_advanced_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r24/M1_transpose.man", 86),
        ("b19r24/M2_symmetric.man", 21),
        ("b19r24/M3_identity.man", 11),
        ("b19r24/M4_diagonal_sums.man", 173),
        ("b19r24/M5_rotate90.man", 225),
        ("b19r24/M6_add_scale.man", 62),
        ("b19r24/M7_determinant2x2.man", 101),
        ("b19r24/M8_sparse_row_sums.man", 50),
        ("b19r24/M9_row_maxima.man", 213),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：矩阵进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH190_MATRIX_ADVANCED cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R25（B19 第二十五轮；GAP-25/GL-11j 错编译检测体系化（批 191；字符分类与统计（类别计数/数字和/ASCII 校验/忽略大小写回文/元音辅音/空白裁剪/词数/相邻重复/最大频次） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r25；exit code=返回值低 8 位）：
/// C1 `类别计数 "aB3 !z9"：大1、小2、数2、空1、其他1 → 大*100+小*10+数=122`→**122**；C2 `数字和 "a12b34" → 1+2+3+4=10、4 个数字 → 104`→**104**；C3 `ASCII 校验和 "abc" → 97+98+99=294，%256 → 38`→**38**；C4 `忽略大小写回文："RaceCar" 是、"hello" 否 → 11`→**11**；C5 `元音/辅音 "AEIOUxyz" → 元音 5、辅音 3 → 53`→**53**；C6 `空白统计 "  ab c  "：前导 2、尾随 2、内部 1 → 221`→**221**；C7 `词数 "a bc def  ghi" → 4 词、非空字符 9 → 49`→**49**；C8 `相邻重复 "aabbccd" → 3 对、长度 7 → 37`→**37**；C9 `最大字符频次 "abracadabra" → 众数次数 5、不同字符 5 → 55`→**55**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r25_char_classification_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r25/C1_class_counts.man", 122),
        ("b19r25/C2_digit_sum.man", 104),
        ("b19r25/C3_ascii_sum.man", 38),
        ("b19r25/C4_ci_palindrome.man", 11),
        ("b19r25/C5_vowels_consonants.man", 53),
        ("b19r25/C6_trim_space_counts.man", 221),
        ("b19r25/C7_word_count.man", 49),
        ("b19r25/C8_adjacent_repeats.man", 37),
        ("b19r25/C9_max_char_frequency.man", 55),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：字符分类与统计运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH191_CHAR_CLASSIFICATION cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R26（B19 第二十六轮；GAP-25/GL-11j 错编译检测体系化（批 192；enum 模式匹配进阶（载荷面积/多载荷消息/自定义错误 Result/嵌套 enum 两层 match/enum 方法/vec Option/单位变体编码/分类返回 enum/Token 折叠） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r26；exit code=返回值低 8 位）：
/// V1 `enum Shape 面积（Circle(2)=4、Rect(3,4)=12、Square(5)=25）→ 41`→**41**；V2 `多载荷消息（Move(2,3)=5、Color(1,2,3)=6、Quit=0、Write("hi")=2）→ 13`→**13**；V3 `自定义 Err（parse(5)=5、parse(0)→NotFound=99、parse(−3)→Invalid→3）→ 107`→**107**；V4 `嵌套 enum：One(A3)=3、One(B4)=8、Two(A2,5)=7、Two(B3,4)=12 → 30`→**30**；V5 `enum 方法链：x=2 → Add(3)=5 → Mul(2)=10 → Sub(4)=6；3 步 → 63`→**63**；V6 `Vec<Option<i64>>（[Some(1), None, Some(4), Some(9)]）→ Some 和 14、None 1 → 141`→**141**；V7 `单位变体编码 [Red, Blue, Blue, Green] → 1+3+3+2=9、4 个 → 94`→**94**；V8 `分类返回 enum（[-3,0,5,0,-1,7] → 负 2、零 2、正 2）→ 222`→**222**；V9 `Token 折叠 [Num3, Plus, Num4, Minus, Num2] → 3+4−2=5、5 token → 55`→**55**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r26_enum_pattern_matching_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r26/V1_shape_area.man", 41),
        ("b19r26/V2_messages.man", 13),
        ("b19r26/V3_custom_error.man", 107),
        ("b19r26/V4_nested_enums.man", 30),
        ("b19r26/V5_enum_method_chain.man", 63),
        ("b19r26/V6_vec_option.man", 141),
        ("b19r26/V7_unit_variants.man", 94),
        ("b19r26/V8_classify_returns_enum.man", 222),
        ("b19r26/V9_token_fold.man", 55),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：enum 模式匹配进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH192_ENUM_PATTERN_MATCHING cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R27（B19 第二十七轮；GAP-25/GL-11j 错编译检测体系化（批 193；trait 对象与多态组合（Vec<&dyn>/&dyn 参数/双 trait 对象/切片聚合/String 返回/enum 实现 trait/match 选 dyn/数组 dyn/&mut dyn 累加） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r27；exit code=返回值低 8 位）：
/// W1 `Vec<&dyn Op>：A(1)+10=11、B(2)*10=20、C(3) 10−3=7 → 38`→**38**；W2 `&dyn 参数直接分派：A(5+10)=15、B(5*2)=10 → 25`→**25**；W3 `struct Pair 双 &dyn Op：x=A(5)+1=6、y=B(4)*2=8 → 68`→**68**；W4 `同一 struct 实现两 trait：P(5)=10、Q(5)=15 → 25`→**25**；W5 `trait 切片聚合：sum([3,7,2,9])=21、max=9 → 30`→**30**；W6 `trait 返回 String："alpha"(5)+"beta"(4)=9、2 个 → 92`→**92**；W7 `enum 实现 trait：Rect(3,4)=12、Sq(5)=25 → 37`→**37**；W8 `&dyn 经两层函数分派并 +1：A(8) outer(3)=12、B(2) outer(4)=9 → 21`→**21**；W9 `数组 [&dyn Op;2] → A(1)+2=3、B(3)*2=6 和 9；&mut dyn Acc 累加 10+6=16 → 9+16=25`→**25**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r27_trait_objects_polymorphism_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r27/W1_vec_dyn.man", 38),
        ("b19r27/W2_dyn_param.man", 25),
        ("b19r27/W3_pair_holder.man", 68),
        ("b19r27/W4_two_traits.man", 25),
        ("b19r27/W5_slice_agg.man", 30),
        ("b19r27/W6_string_trait.man", 92),
        ("b19r27/W7_enum_impl_trait.man", 37),
        ("b19r27/W8_dyn_two_layers.man", 21),
        ("b19r27/W9_dyn_array_mut.man", 25),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：trait 对象与多态组合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH193_TRAIT_OBJECTS_POLYMORPHISM cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R28（B19 第二十八轮；GAP-25/GL-11j 错编译检测体系化（批 194；递归与分治（归并排序/快速排序/递归二分/汉诺塔/快速幂/逆序对/最大子数组分治/递归 gcd/递归组合数） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r28；exit code=返回值低 8 位）：
/// R1 `递归归并排序 [5,2,9,1,5,6] → [1,2,5,5,6,9] 加权和 124`→**124**；R2 `递归快排 [4,7,2,9,1,8,3] → [1,2,3,4,7,8,9] 平方和 224`→**224**；R3 `递归二分：7 在下标 3、4 未命中 −1 → 3*10+(−1+1)=30`→**30**；R4 `汉诺塔步数：n=4 → 15、n=3 → 7 → 157`→**157**；R5 `递归快速幂：2^10=1024、3^5=243 → (1024%256)+(243%256)=243`→**243**；R6 `归并统计逆序对 [2,4,1,3,5] → 3 个、n=5 → 35`→**35**；R7 `分治最大子数组 [-2,1,-3,4,-1,2,1,-5,4] → 6、n=9 → 69`→**69**；R8 `递归 gcd：gcd(48,18)=6、gcd(1071,462)=21 → 81`→**81**；R9 `递归组合数：C(10,3)=120、C(8,4)=70 → 190`→**190**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r28_recursion_divide_conquer_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r28/R1_merge_sort.man", 124),
        ("b19r28/R2_quick_sort.man", 224),
        ("b19r28/R3_recursive_bsearch.man", 30),
        ("b19r28/R4_hanoi_count.man", 157),
        ("b19r28/R5_fast_power.man", 243),
        ("b19r28/R6_count_inversions.man", 35),
        ("b19r28/R7_max_subarray_divide.man", 69),
        ("b19r28/R8_recursive_gcd.man", 81),
        ("b19r28/R9_recursive_comb.man", 190),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：递归与分治运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH194_RECURSION_DIVIDE_CONQUER cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R29（B19 第二十九轮；GAP-25/GL-11j 错编译检测体系化（批 195；位运算进阶（子集枚举/格雷码/汉明距离/最高位/位掩码标志/移位链/相邻位交换/固定 popcount 计数/位打包解包） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r29；exit code=返回值低 8 位）：
/// Z1 `子集枚举 [1,2,3] 8 个子集，奇数和 4 个 → 48`→**48**；Z2 `格雷码 i^(i>>1)，i=0..4 → 0,1,3,2,6 和 12、末 6 → 126`→**126**；Z3 `汉明距离 3 对：2、4、0 → 和 6、3 对 → 63`→**63**；Z4 `最高位下标 [5,8,15,16] → 2,3,3,4 和 12、4 个 → 124`→**124**；Z5 `位掩码标志（read=1/write=2/exec=4）：5&1 有、5&2 无、7&4 有 → 21`→**21**；Z6 `移位链：1<<5=32、32>>2=8、8<<3=64 → 64+64=128`→**128**；Z7 `相邻位交换 0b1011→0b0111=7、0b1100→0b1100=12 → 82`→**82**；Z8 `0..15 中恰有 2 个 1 的数：C(4,2)=6 个、范围 0..15 → 75`→**75**；Z9 `位打包 (9<<4)|5=149 → 解包高 9、低 5 → 95`→**95**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r29_bitwise_advanced_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r29/Z1_subset_enumeration.man", 48),
        ("b19r29/Z2_gray_code.man", 126),
        ("b19r29/Z3_hamming_distance.man", 63),
        ("b19r29/Z4_highest_bit.man", 124),
        ("b19r29/Z5_bitmask_flags.man", 21),
        ("b19r29/Z6_shift_chain.man", 128),
        ("b19r29/Z7_swap_adjacent_bits.man", 82),
        ("b19r29/Z8_fixed_popcount.man", 75),
        ("b19r29/Z9_bit_pack_unpack.man", 95),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：位运算进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH195_BITWISE_ADVANCED cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R30（B19 第三十轮；GAP-25/GL-11j 错编译检测体系化（批 196；错误处理进阶（? 链/超类型 Option→Result/重试循环/错误码映射/校验链/Result Vec 收集/Result<Option> 两层/Option 值 ? 传播/Ok-Err 统计） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r30；exit code=返回值低 8 位）：
/// F1 `? 链 run(8)=Ok(4)=4、run(0)=Err(1)→10、run(5)=Err(2)→20 → 34`→**34**；F2 `Option→Result：Some(5)→Ok 5、None→Err(7) → 57`→**57**；F3 `重试循环：第 3 次成功 → 尝试 3、成功 1 → 31`→**31**；F4 `错误码映射 [1,2,3,9] → [10,20,30,0] 和 60`→**60**；F5 `校验链 [-5,50,150,7,4] → Ok 2 个（和 54）、Err 3 个 → 234`→**234**；F6 `Vec<Result> [Ok(1),Err(9),Ok(4),Ok(2)] → Ok 和 7、Err 1 → 71`→**71**；F7 `Result<Option<i64>,i64>：f(3)→3、f(−2)→None→1、f(0)→Err(5)→50 → 54`→**54**；F8 `for-in 内 ?：正例和 6、负例 Err(2)→20 → 80`→**80**；F9 `Ok-Err 统计 [Ok(1),Err(2),Ok(3),Err(4)] → Ok 2 个、Ok 和 4 → 24`→**24**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r30_error_handling_advanced_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r30/F1_question_chain.man", 34),
        ("b19r30/F2_option_to_result.man", 57),
        ("b19r30/F3_retry_loop.man", 31),
        ("b19r30/F4_error_code_map.man", 60),
        ("b19r30/F5_validate_chain.man", 234),
        ("b19r30/F6_result_vec_collect.man", 71),
        ("b19r30/F7_result_option.man", 54),
        ("b19r30/F8_question_in_for.man", 80),
        ("b19r30/F9_ok_err_stats.man", 24),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：错误处理进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH196_ERROR_HANDLING_ADVANCED cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R31（B19 第三十一轮；GAP-25/GL-11j 错编译检测体系化（批 197；struct 与方法进阶（builder 链/多 impl 块/字符串方法链/嵌套 struct &mut/结构体排序/数组字段栈/方法返回 struct/相等计数/任务过滤） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r31；exit code=返回值低 8 位）：
/// O1 `builder 链 Config::new().with_a(1).with_b(2).with_c(3) → 1*100+2*10+3=123`→**123**；O2 `多 impl 块：Pt(3,4) manhattan=7、norm2=25、scaled(2) manhattan=14 → 46`→**46**；O3 `String 字段方法链 push('a','b','c') → 长度 3、链长 1 → 31`→**31**；O4 `嵌套 struct &mut：Outer{Inner{0},k=3} 循环 4 次 inner.bump(k) → 12、4 次 → 124`→**124**；O5 `Vec<Item> 按 score 降序冒泡 → id 序 [2,4,1,3] 加权和 25、4 个 → 254`→**254**；O6 `数组字段栈 push 4,7,2 → pop 2、pop 7（和 9）、余 1 → 91`→**91**；O7 `方法返回 struct：Point(1,1) 三次 offset → (7,6) → 76`→**76**；O8 `struct 相等计数 [(1,2),(1,2),(3,4),(1,2)] → 3 对、4 个 → 34`→**34**；O9 `任务过滤：完成项 prio 5+3=8、完成 2 个 → 82`→**82**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r31_struct_methods_advanced_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r31/O1_builder_chain.man", 123),
        ("b19r31/O2_multiple_impls.man", 46),
        ("b19r31/O3_string_method_chain.man", 31),
        ("b19r31/O4_nested_mut.man", 124),
        ("b19r31/O5_sort_structs.man", 254),
        ("b19r31/O6_array_stack_struct.man", 91),
        ("b19r31/O7_point_offset.man", 76),
        ("b19r31/O8_point_eq_count.man", 34),
        ("b19r31/O9_task_filter.man", 82),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：struct 与方法进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH197_STRUCT_METHODS_ADVANCED cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R32（B19 第三十二轮；GAP-25/GL-11j 错编译检测体系化（批 198；闭包捕获进阶（数组捕获/tuple 捕获/bool 谓词/Option 返回/FnMut 捕获 Vec push/bool 翻转/闭包别名二次调用/双捕获/捕获 String 多次） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r32；exit code=返回值低 8 位）：
/// A1 `闭包捕获数组 [1,2,3] 求和 6、两次调用 → 66`→**66**；A2 `闭包捕获 tuple：(3,4)→25、(1,1)→2 → 252`→**252**；A3 `闭包谓词 is_even 统计 [1..6] 偶数 3 个、n=6 → 36`→**36**；A4 `闭包返回 Option：f(5)=Some(5)→5、f(−2)=None→10 → 15`→**15**；A5 `FnMut 闭包捕获 Vec push：add(1/2/3) 返回 1,2,3 和 6、3 次 → 63`→**63**；A6 `FnMut 翻转 bool：5 次调用返回 1,0,1,0,1 → 和 3、5 次 → 35`→**35**；A7 `闭包别名 g=f：g(1)=11、g(2)=12 → 122`→**122**；A8 `双捕获 a=3、b=4：闭包 3x+4 在 x=1,2,3 → 7+10+13=30`→**30**；A9 `闭包捕获 String "hello" 只读两次 → 5*10+5=55`→**55**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r32_closures_capture_advanced_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r32/A1_capture_array.man", 66),
        ("b19r32/A2_capture_tuple.man", 252),
        ("b19r32/A3_bool_predicate.man", 36),
        ("b19r32/A4_closure_option.man", 15),
        ("b19r32/A5_fnmut_vec_push.man", 63),
        ("b19r32/A6_bool_toggle.man", 35),
        ("b19r32/A7_closure_alias.man", 122),
        ("b19r32/A8_two_captures.man", 30),
        ("b19r32/A9_capture_string.man", 55),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：闭包捕获进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH198_CLOSURES_CAPTURE_ADVANCED cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R33（B19 第三十三轮；GAP-25/GL-11j 错编译检测体系化（批 199；哈希映射应用（两数和/同构模式/异位词分组/子数组和计数/多数元素/最长连续序列/首个唯一/交集去重/两数和计数） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r33；exit code=返回值低 8 位）：
/// H1 `两数和 [2,7,11,15] target 9 → 下标 (0,1) 1-based 1,2 → 21`→**21**；H2 `同构模式：[1,2,2,1]~[3,4,4,3] 是、[1,1,2]~[1,2,2] 否、[5,5,6,6]~[7,7,8,8] 是 → 21`→**21**；H3 `异位分组 [1,2],[2,1],[3,4],[4,3],[5,6] → 3 组、5 对 → 35`→**35**；H4 `子数组和=3（[1,2,3,-2,2]）→ 4 个、n=5 → 45`→**45**；H5 `多数元素 [2,2,1,1,1,2,2] → 2 出现 4 次 → 24`→**24**；H6 `最长连续序列 [100,4,200,1,3,2] → 长 4、n=6 → 46`→**46**；H7 `首个唯一 [2,3,2,4,3,5] → 4（下标 3）→ 43`→**43**；H8 `交集去重 [1,2,2,3]∩[2,3,3,4] → {2,3} 计数 2、和 5 → 25`→**25**；H9 `对数和=5 计数 [1,4,2,3,2,3] → 5 对、n=6 → 56`→**56**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r33_hashmap_applications_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r33/H1_two_sum.man", 21),
        ("b19r33/H2_isomorphic.man", 21),
        ("b19r33/H3_group_pairs.man", 35),
        ("b19r33/H4_subarray_sum.man", 45),
        ("b19r33/H5_majority.man", 24),
        ("b19r33/H6_longest_consecutive.man", 46),
        ("b19r33/H7_first_unique.man", 43),
        ("b19r33/H8_intersection.man", 25),
        ("b19r33/H9_pair_sum_count.man", 56),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：哈希映射应用运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH199_HASHMAP_APPLICATIONS cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R34（B19 第三十四轮；GAP-25/GL-11j 错编译检测体系化（批 200；动态规划变体（0/1 背包/完全背包/矩阵链/树形 DP/不同子序列/等和划分/目标和/最长公共子串/最小路径和） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r34；exit code=返回值低 8 位）：
/// P1 `0/1 背包 w[2,3,4,5] v[3,4,5,6] cap 5 → 最大 7 → 75`→**75**；P2 `完全背包 (2,3)(3,4)(4,5) cap 6 → 3+3+3=9 → 96`→**96**；P3 `矩阵链 [10,20,30,40] 最小代价 18000、%256 → 80`→**80**；P4 `树形 DP（打家劫舍 III）：树 [3,2,3,0,3,0,1] → 最大 7、7 节点 → 77`→**77**；P5 `不同子序列 "aba" → 含空 7、非空 6 → 63`→**63**；P6 `等和划分：[1,5,11,5] 是、[1,2,3,5] 否（奇和）、[2,2,3,3] 是 → 是2、否1 → 21`→**21**；P7 `目标和 [1,1,1,1,1] target 3 → 5 种、个数 5 → 55`→**55**；P8 `最长公共子串 "abcde"/"abfde" → 长 2、n=5 → 25`→**25**；P9 `最小路径和 [[1,3,1],[1,5,1],[4,2,1]] → 7、3 行 → 73`→**73**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r34_dp_variants_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r34/P1_knapsack01.man", 75),
        ("b19r34/P2_unbounded_knapsack.man", 96),
        ("b19r34/P3_matrix_chain.man", 80),
        ("b19r34/P4_tree_dp_rob.man", 77),
        ("b19r34/P5_distinct_subsequences.man", 63),
        ("b19r34/P6_partition_equal.man", 21),
        ("b19r34/P7_target_sum.man", 55),
        ("b19r34/P8_longest_common_substring.man", 25),
        ("b19r34/P9_min_path_sum.man", 73),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：动态规划变体运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH200_DP_VARIANTS cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R35（B19 第三十五轮；GAP-25/GL-11j 错编译检测体系化（批 201；图论综合（Kruskal MST/Prim MST/Kahn 课程表/网络延迟 Dijkstra/一维点集 MST/BFS 分量/拓扑序位置/二分图匹配/Kruskal 5 节点） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r35；exit code=返回值低 8 位）：
/// G1 `Kruskal MST 4 节点 4 边（1,2,3,4）→ 选 1+2+3=6、3 边 → 63`→**63**；G2 `Prim MST 5 节点 6 边 → 1+2+2+4=9、4 边 → 94`→**94**；G3 `Kahn 课程表：可行图可行(10)、环图判不可行(1) → 11`→**11**；G4 `网络延迟（Dijkstra 源 0）：距离 [0,1,2,3] 和 6、最远 3 → 63`→**63**；G5 `一维点集 MST [0,2,5,9] → 相邻差 2+3+4=9、4 点 → 94`→**94**；G6 `BFS 分量 n=6 边 (0,1),(1,2),(3,4) → 分量 3、最大 3 → 33`→**33**；G7 `Kahn 拓扑序 [2,0,1,3]：3 位于位置 3、n=4 → 34`→**34**；G8 `Kuhn 二分图匹配：左 3 右 3（5 条边）→ 最大匹配 3、3 点 → 33`→**33**；G9 `Kruskal 5 节点 7 边 → 选 3+4+5+8=20、4 边 → 204`→**204**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r35_graph_algorithms_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r35/G1_kruskal_mst.man", 63),
        ("b19r35/G2_prim_mst.man", 94),
        ("b19r35/G3_course_schedule.man", 11),
        ("b19r35/G4_network_delay.man", 63),
        ("b19r35/G5_points_mst.man", 94),
        ("b19r35/G6_bfs_components.man", 33),
        ("b19r35/G7_toposort_position.man", 34),
        ("b19r35/G8_bipartite_matching.man", 33),
        ("b19r35/G9_kruskal_five.man", 204),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：图论综合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH201_GRAPH_ALGORITHMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R36（B19 第三十六轮；GAP-25/GL-11j 错编译检测体系化（批 202；业务程序（多 struct：库存/银行账户/图书馆/订单折扣/工资加班/停车场/选课容量/投票计票/会议室分配） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r36；exit code=返回值低 8 位）：
/// B1 `库存 [(1,2,5),(2,0,4),(3,3,2)] → 总值 16、低库存 1 → 161`→**161**；B2 `银行：存 1（3→4）、取 1（2→1）、转账 1（4→3,1→2）→ 32`→**32**；B3 `图书馆：借 1 本、还 1 本 → 可借总数 3、3 种 → 33`→**33**；B4 `订单 [(30,2),(25,1),(10,3)] → 小计 115>100 → 115-11=104`→**104**；B5 `工资（45h×10 → 40×10+5×15=475；38h×20=760）→ 1235 % 256 = 211`→**211**；B6 `停车场：3 次进场、1 次离场 → 占用 2、票据 3 → 23`→**23**；B7 `选课容量 [2,1]，请求 [0,0,0,1,1] → 录取 3、拒绝 2 → 32`→**32**；B8 `投票 [1,2,1,3,1,2] → 1 得 3 票、2 得 2 票、3 得 1 票 → 冠军 1、3 票 → 13`→**13**；B9 `会议室分配 [(0,30),(5,10),(15,20),(25,35)] 贪心 → 2 间、4 会 → 24`→**24**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r36_business_programs_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r36/B1_inventory.man", 161),
        ("b19r36/B2_bank_accounts.man", 32),
        ("b19r36/B3_library.man", 33),
        ("b19r36/B4_order_discount.man", 104),
        ("b19r36/B5_payroll.man", 211),
        ("b19r36/B6_parking.man", 23),
        ("b19r36/B7_enrollment.man", 32),
        ("b19r36/B8_voting.man", 13),
        ("b19r36/B9_meeting_rooms.man", 24),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：业务程序（多 struct）运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH202_BUSINESS_PROGRAMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R37（B19 第三十七轮；GAP-25/GL-11j 错编译检测体系化（批 203；借用与切片组合（&mut [i64] 反转/冒泡/旋转；&mut i64 交换；&mut Vec push；&mut struct bump；&[i64] 统计；&mut String 追加；切片计数；多参数借用组合） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r37；exit code=返回值低 8 位）：
/// V1 `&mut [i64] 反转 [1,2,3,4,5] → [5,4,3,2,1] 加权和 35`→**35**；V2 `&mut [i64] 冒泡 [5,1,4,2,3] → [1,2,3,4,5] 和 15、n=5 → 155`→**155**；V3 `&mut i64 解引用交换：x=3,y=8 → 交换后 8,3 → 83`→**83**；V4 `&mut Vec push：push_twice 5、push_twice 2 → [5,5,2,2] 和 14、4 个 → 144`→**144**；V5 `&mut struct：Point(3,4) bump 2 → (5,6)、norm2 61 → 61`→**61**；V6 `&[i64] 统计 [4,9,2,7]：和 22、min 2、max 9 → 22*10+(9−2)=227`→**227**；V7 `&[i64] 计数 >4：[3,8,1,9,5] → 3 个、n=5 → 35`→**35**；V8 `&mut String 追加 'a','b','c' → 长度 3、1 个串 → 31`→**31**；V9 `&mut [i64] 左旋 2：[1,2,3,4,5] → [3,4,5,1,2] 加权和 40`→**40**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r37_borrow_slices_combinations_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r37/V1_reverse_slice.man", 35),
        ("b19r37/V2_bubble_slice.man", 155),
        ("b19r37/V3_swap_mut_refs.man", 83),
        ("b19r37/V4_push_twice.man", 144),
        ("b19r37/V5_bump_point.man", 61),
        ("b19r37/V6_slice_stats.man", 227),
        ("b19r37/V7_count_gt.man", 35),
        ("b19r37/V8_append_mut_string.man", 31),
        ("b19r37/V9_rotate_left.man", 40),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：借用与切片组合运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH203_BORROW_SLICES_COMBINATIONS cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R38（B19 第三十八轮；GAP-25/GL-11j 错编译检测体系化（批 204；字符串构建与格式化（format 拼接/多占位/format_into 缓冲/join 数字/数字串位数/浮点 bool 模板/FizzBuzz 计数/模板替换/补零） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r38；exit code=返回值低 8 位）：
/// W1 `format("v=@{n}") + "!" → "v=42!" 相等 → 31`→**31**；W2 `多占位 format("@{a}-@{b}-@{c}") → "1-2-3" 相等 → 31`→**31**；W3 `format_into 缓冲："x=@x" x=42 → Ok(4) → 41`→**41**；W4 `循环 format 拼接 "1,2,3,4,5" 相等 → 31`→**31**；W5 `数字串 12345 → 位数 5、数字和 15 → 155`→**155**；W6 `模板 bool/f64：format("@{b}/@{x}") → "true/1.5" 相等 → 31`→**31**；W7 `FizzBuzz 1..15：Fizz 计 5、Buzz（非 3 倍）计 2 → 52`→**52**；W8 `string_replace("hello NAME", "NAME", "Man") → "hello Man" → 31`→**31**；W9 `补零：n=7 → 前缀 2 个 '0' + "7" → "007" → 31`→**31**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r38_string_formatting_build_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r38/W1_format_concat.man", 31),
        ("b19r38/W2_format_multi.man", 31),
        ("b19r38/W3_format_into_buf.man", 41),
        ("b19r38/W4_join_numbers.man", 31),
        ("b19r38/W5_digit_count_sum.man", 155),
        ("b19r38/W6_format_float_bool.man", 31),
        ("b19r38/W7_fizzbuzz_counts.man", 52),
        ("b19r38/W8_template_replace.man", 31),
        ("b19r38/W9_zero_pad.man", 31),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：字符串构建与格式化运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH204_STRING_FORMATTING_BUILD cases={} opt_levels=4",
        cases.len()
    );
}

/// B19-R39（B19 第三十九轮；GAP-25/GL-11j 错编译检测体系化（批 205；综合大程序 II（学生排名/计算器/文本统计/迷宫 BFS/区间调度/购物车库存/图书馆滞纳金/阶梯税/井字棋判定） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b19r39；exit code=返回值低 8 位）：
/// P1 `学生排名（score 降序、id 升序）→ [2,4,1,3] 加权和 25、4 人 → 254`→**254**；P2 `Token 计算器 "3+4-2+5" → 10、7 token → 107`→**107**；P3 `文本统计 "the quick brown fox" → 最长词 5、词数 4 → 54`→**54**；P4 `4×4 迷宫 BFS：(0,0)→(3,3) 最短路 6、16 格 → 76`→**76**；P5 `区间调度（11 个区间按 end 贪心）→ 选 4 个、11 个 → 51`→**51**；P6 `购物车库存 [(5,2,3),(6,1,0),(4,2,2)] → 小计 18、满足 2 项 → 182`→**182**；P7 `滞纳金（days×rate，封顶 15）：(3,2)→6、(10,2)→15 和 21、2 笔 → 212`→**212**；P8 `阶梯税收入 4000：1000×0 + 2000×10% + 1000×20% = 400；%256 → 144`→**144**；P9 `井字棋：局面1 胜 1、局面3 平 0、局面2 胜 2 → 102`→**102**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B19 非 B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b19_r39_integrated_programs_ii_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b19r39/P1_student_rank.man", 254),
        ("b19r39/P2_calculator.man", 107),
        ("b19r39/P3_text_stats.man", 54),
        ("b19r39/P4_maze_bfs.man", 76),
        ("b19r39/P5_interval_schedule.man", 51),
        ("b19r39/P6_cart_stock.man", 182),
        ("b19r39/P7_library_fines.man", 212),
        ("b19r39/P8_tax_brackets.man", 144),
        ("b19r39/P9_tic_tac_toe.man", 102),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：综合大程序 II运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B19_BATCH205_INTEGRATED_PROGRAMS_II cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R1（B20 第一轮；GAP-25/GL-11j 错编译检测体系化（批 206；高精度大数（十进制位数组：大数加/减/乘/阶乘/斐波那契/比较/回文/长除/幂） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r1；exit code=返回值低 8 位）：
/// H1 `大数加 123456789 + 987654321 → 1111111110；数位和 9、位数 10 → 100`→**100**；H2 `大数减 100000000000 − 987654321 → 99012345679；数位和 55、位数 11 → (55*10+11)%256=49`→**49**；H3 `竖式大数乘 1234 × 5678 → 7006652；数位和 26、位数 7 → (26*10+7)%256=11`→**11**；H4 `大数阶乘 20! = 2432902008176640000；数位和 54、位数 19 → (54*10+19)%256=47`→**47**；H5 `大数斐波那契 F50 = 12586269025；数位和 46、位数 11 → (46*10+11)%256=215`→**215**；H6 `大数比较：999<1000 → −1；1000>999 → 1；321==321 → 0 → (c+1) 编码 = 21`→**21**；H7 `大数回文：12321/1000000001 是、123456789 否 → 2 个；reverse(12345)=54321 数位和 15 → 35`→**35**；H8 `长除 987654321 ÷ 12345 = 80004 余 4941；商数位和 12、余%256=77 → 197`→**197**；H9 `大数幂 2^100 = 1267650600228229401496703205376；数位和 115、位数 31 → (115*10+31)%256=157`→**157**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r1_big_integer_digit_arrays_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r1/H1_big_add.man", 100),
        ("b20r1/H2_big_sub.man", 49),
        ("b20r1/H3_big_mul.man", 11),
        ("b20r1/H4_factorial.man", 47),
        ("b20r1/H5_big_fib.man", 215),
        ("b20r1/H6_big_cmp.man", 21),
        ("b20r1/H7_big_pal.man", 35),
        ("b20r1/H8_big_div.man", 197),
        ("b20r1/H9_big_pow.man", 157),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：高精度大数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH206_BIG_INTEGER_DIGIT_ARRAYS cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R2（B20 第二轮；GAP-25/GL-11j 错编译检测体系化（批 207；二维网格模拟（生命游戏/旋转/螺旋/洪水填充/边界/对角/转置/机器人/扫雷） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r2；exit code=返回值低 8 位）：
/// G1 `5×5 生命游戏（交叉图案）2 代：活 12 → 16 → 12*10+16=136`→**136**；G2 `3×3 顺时针旋转 90°：[[7,4,1],[8,5,2],[9,6,3]]，主对角 753 → %256=241`→**241**；G3 `3×3 螺旋序 1,2,3,6,9,8,7,4,5 → 偶位和 1+3+9+7+5=25`→**25**；G4 `4×4 网格洪水填充：从 (0,0) 连通块 4、从 (2,2) 连通块 6 → 46`→**46**；G5 `4×4 矩阵 1..16 外边界和 = 10+36+42+14 = 102`→**102**；G6 `4×4 矩阵 1..16：主对角 1+6+11+16=34、副对角 4+7+10+13=34 → 68`→**68**；G7 `3×4 转置为 4×3 后按位权 1..12 加权和 = 584 → %256=72`→**72**；G8 `5×5 障碍网格机器人 17 条方向码：有效步 10、访问 5 格（终点 (1,1)）→ 105`→**105**；G9 `3×3 扫雷（雷 (1,1)/(0,2)/(2,0)）全部格 8 邻域雷数之和 = 14`→**14**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r2_grid_simulation_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r2/G1_life.man", 136),
        ("b20r2/G2_rotate.man", 241),
        ("b20r2/G3_spiral.man", 25),
        ("b20r2/G4_flood.man", 46),
        ("b20r2/G5_border.man", 102),
        ("b20r2/G6_diagonal.man", 68),
        ("b20r2/G7_transpose.man", 72),
        ("b20r2/G8_robot.man", 105),
        ("b20r2/G9_minesweeper.man", 14),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：二维网格模拟运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH207_GRID_SIMULATION cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R3（B20 第三轮；GAP-25/GL-11j 错编译检测体系化（批 208；排队与离散事件模拟（银行窗口/打印机/电梯/医院分诊/收费站/咖啡店/流水线/餐厅翻台/停车场） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r3；exit code=返回值低 8 位）：
/// Q1 `银行 2 窗口 5 客户：总等待 4、末完成时刻 7 → 47`→**47**；Q2 `打印机（2 页/分）作业 6/4/10 页到达 0/1/2：完成 3/5/10，和 18 → 190`→**190**；Q3 `电梯从 0 层依次到 3→1→4→2→5：总行程 13、终层 5 → 135`→**135**；Q4 `医院 3 医生 6 患者服务 5/3/4/2/6/1 → 负载 6/5/10，最大 10、总 21 → 121`→**121**；Q5 `收费站 2 车道 5 车：总等待 4、两车道末完成 7/7 → (4*100+7*10+7)%256=221`→**221**；Q6 `咖啡店单窗口到达 0/1/2/4/6 服务 2/3/1/2/1：等待和 8、等待 4 人 → 84`→**84**；Q7 `两阶段流水线 A=[2,3,1,4,2] B=[3,2,4,1,2]：makespan 14、A 完工 12 → 152`→**152**；Q8 `餐厅 3 桌 6 批客人：入座 6、等待和 3、拒绝 0 → 63`→**63**；Q9 `停车场容量 3、12 条进出事件：峰值 3、拒绝 1 → 31（终占用 3）`→**31**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r3_queue_event_simulation_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r3/Q1_bank_queue.man", 47),
        ("b20r3/Q2_printer.man", 190),
        ("b20r3/Q3_elevator.man", 135),
        ("b20r3/Q4_hospital.man", 121),
        ("b20r3/Q5_toll.man", 221),
        ("b20r3/Q6_coffee.man", 84),
        ("b20r3/Q7_factory.man", 152),
        ("b20r3/Q8_restaurant.man", 63),
        ("b20r3/Q9_parking.man", 31),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：排队与离散事件模拟运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH208_QUEUE_EVENT_SIMULATION cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R4（B20 第四轮；GAP-25/GL-11j 错编译检测体系化（批 209；手写哈希表（开放寻址/线性探测/链地址/计数/两数和/再哈希/字符串哈希/集合交/分桶） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r4；exit code=返回值低 8 位）：
/// H1 `开放寻址插入 [23,11,37,5,19,29] cap 8：探测 5 次、占用 6 → 56`→**56**；H2 `表内 [12,25,37,8,20] cap 7；查询 12/99/37/25 → 命中 3、探测 5 → 35`→**35**；H3 `链地址 5 桶键 [1,6,11,16,2,7,3]：桶长 [0,4,2,1,0]，最大 4、非空 3 → 43`→**43**；H4 `计数表 [2,5,2,7,5,2,9,7,2]：不同 4、最大频次 4 → 44`→**44**；H5 `两数之和 [2,7,11,15,3,6] target 9：2 对 (0,1)(4,5)、下标和 10 → 30`→**30**；H6 `再哈希：插入 [10,20,30,40,50,60,70] cap 4→8→16（2 次）→ (7*100+2*10+16)%256=224`→**224**；H7 `string_pop + char as i64 反向多项式哈希：abc→98274、Man→108794 → 和%256=220`→**220**；H8 `手写哈希集合交：A=[1,3,5,7,9] B=[3,4,5,9,10] → 交 3 个、和 17 → 47`→**47**；H9 `按 x%5 分桶 12 键 → 桶计数 [2,2,4,2,2]：最大 4、非空 5 → 45`→**45**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r4_handwritten_hash_table_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r4/H1_open_address.man", 56),
        ("b20r4/H2_lookup.man", 35),
        ("b20r4/H3_chaining.man", 43),
        ("b20r4/H4_count_dup.man", 44),
        ("b20r4/H5_two_sum.man", 30),
        ("b20r4/H6_rehash.man", 224),
        ("b20r4/H7_string_hash.man", 220),
        ("b20r4/H8_intersection.man", 47),
        ("b20r4/H9_buckets.man", 45),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：手写哈希表运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH209_HANDWRITTEN_HASH_TABLE cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R5（B20 第五轮；GAP-25/GL-11j 错编译检测体系化（批 210；树状数组与线段树（Fenwick 前缀/区间和/点更新/逆序对/第 k 小/区间最大/区间最小/点更新求和/懒标记区间加） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r5；exit code=返回值低 8 位）：
/// S1 `Fenwick 建 [3,1,4,1,5,9,2,6]：前缀 4=9、前缀 8=31 → 121`→**121**；S2 `Fenwick 区间和 [2,5]=11；点 4 加 3 后 [2,5]=14 → 124`→**124**；S3 `迭代段树 max：max[0,3]=8、max[4,7]=9、max[2,5]=9 → 899%256=131`→**131**；S4 `迭代段树 min：min[0,3]=2、min[4,7]=1、min[2,5]=1 → 211`→**211**；S5 `迭代段树 sum [1,6]=27；点 2 改 13 后 [1,6]=37 → (27*100+37)%256=177`→**177**；S6 `懒标记段树：[1,2,3,4,5] 加 [1,3]+3、[2,4]+2 → 总和 30、[1,3] 和 22 → 66`→**66**；S7 `Fenwick 逆序对 [2,4,1,3,5] → 3 个、n=5 → 35`→**35**；S8 `Fenwick 第 k 小（频次 1:2,2:1,3:3,5:2）：第 3=2、第 5=3、第 7=5 → 235`→**235**；S9 `段树点更新 [4,1,7,3,9,2]→idx1=8、idx4=0：max[0,2]=8、[3,5]=3、[0,5]=8 → 838%256=70`→**70**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r5_fenwick_segment_tree_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r5/S1_bit_prefix.man", 121),
        ("b20r5/S2_bit_range_update.man", 124),
        ("b20r5/S3_seg_max.man", 131),
        ("b20r5/S4_seg_min.man", 211),
        ("b20r5/S5_seg_sum_update.man", 177),
        ("b20r5/S6_seg_lazy.man", 66),
        ("b20r5/S7_bit_inversions.man", 35),
        ("b20r5/S8_bit_kth.man", 235),
        ("b20r5/S9_seg_point_updates.man", 70),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：树状数组与线段树运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH210_FENWICK_SEGMENT_TREE cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R6（B20 第六轮；GAP-25/GL-11j 错编译检测体系化（批 211；单调栈与单调队列（下一个更大/每日温度/最大矩形/滑动窗口最大/去 k 位/接雨水/下一个更小/股票跨度/子数组最小和） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r6；exit code=返回值低 8 位）：
/// M1 `下一个更大 [2,1,2,4,3] → [4,2,4,−1,−1]：和 10、找到 3 个 → 103`→**103**；M2 `每日温度 [73,74,75,71,69,72,76,73] → 等待 [1,1,4,2,1,1,0,0]：和 10、6 天 → 106`→**106**；M3 `柱状图最大矩形 heights [2,1,5,6,2,3] → 面积 10`→**10**；M4 `单调队列滑窗最大 [1,3,−1,−3,5,3,6,7] k=3 → [3,3,5,5,6,7] 和 29`→**29**；M5 `单调栈去 3 位：1432219 → 1219（数位和 13、4 位）→ 134`→**134**；M6 `接雨水 [0,1,0,2,1,0,1,3,2,1,2,1] → 6`→**6**；M7 `下一个更小 [3,1,4,1,5,9,2,6] → [1,−1,1,−1,2,2,−1,−1]：和 6、4 个 → 64`→**64**；M8 `股票跨度 [100,80,60,70,60,75,85] → [1,1,1,2,1,4,6] 和 16`→**16**；M9 `子数组最小值之和 [3,1,2,4]：各元素贡献 3+6+4+4 = 17`→**17**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r6_monotonic_stack_queue_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r6/M1_next_greater.man", 103),
        ("b20r6/M2_daily_temps.man", 106),
        ("b20r6/M3_largest_rect.man", 10),
        ("b20r6/M4_sliding_max.man", 29),
        ("b20r6/M5_remove_k_digits.man", 134),
        ("b20r6/M6_trap_rain.man", 6),
        ("b20r6/M7_next_smaller.man", 64),
        ("b20r6/M8_stock_span.man", 16),
        ("b20r6/M9_sum_subarray_mins.man", 17),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：单调栈与单调队列运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH211_MONOTONIC_STACK_QUEUE cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R7（B20 第七轮；GAP-25/GL-11j 错编译检测体系化（批 212；字典树 Trie（插入查询/前缀计数/最长公共前缀/节点数/单词拆分/二进制异或/删除/字典序/最小前缀替换） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r7；exit code=返回值低 8 位）：
/// T1 `Trie 插入 cat/car/dog/do，查询 cat/can/do/dog → 命中 3/4 → 34`→**34**；T2 `Trie 前缀计数 apple/app/apricot/banana/band/bandit：app=2 ban=3 band=2 x=0 → 和 7、命中 3 → 73`→**73**；T3 `最长公共前缀 [flower,flow,flight] → "fl" 长 2、3 词 → 23`→**23**；T4 `Trie 插入 cat/car/dog → 非根节点 7（含根 8）、单词 3 → 73`→**73**；T5 `Trie/DP 单词拆分 "applepenapple" + [apple,pen] → 可拆（dp[13]=1）、长 13 → 23`→**23**；T6 `5 位二进制 Trie 最大异或 [3,10,5,25,2,8] → 5^25=28`→**28**；T7 `Trie 插入 cat/car/dog 后删除 car：命中 2/3、删除成功 1 → 21`→**21**；T8 `Trie 字典序 DFS [abc,ab,ac,b] → ab,abc,ac,b；加权和 18、4 词 → 184`→**184**；T9 `Trie 最小前缀替换 roots cat/bat/rat：7 词中替换 3 个（cattle→cat、rattled→rat、battery→bat），前缀长和 9 → 39`→**39**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r7_trie_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r7/T1_insert_query.man", 34),
        ("b20r7/T2_prefix_count.man", 73),
        ("b20r7/T3_longest_common_prefix.man", 23),
        ("b20r7/T4_node_count.man", 73),
        ("b20r7/T5_word_break.man", 23),
        ("b20r7/T6_binary_trie_xor.man", 28),
        ("b20r7/T7_delete.man", 21),
        ("b20r7/T8_lexicographic.man", 184),
        ("b20r7/T9_min_prefix_replace.man", 39),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：字典树 Trie运行值应恒为 {want}"
            );
        }
    }
    println!("B20_BATCH212_TRIE cases={} opt_levels=4", cases.len());
}

/// B20-R8（B20 第八轮；GAP-25/GL-11j 错编译检测体系化（批 213；区间算法与扫描线（合并/插入/覆盖长度/区间交集/会议室/最大重叠/去重叠/射气球/划分字母区间） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r8；exit code=返回值低 8 位）：
/// I1 `合并区间 [[1,3],[2,6],[8,10],[15,18]] → 3 块、总长 10 → 40`→**40**；I2 `插入区间 [[1,3],[6,9]] + [2,5] → [[1,5],[6,9]] 2 块、总长 7 → 27`→**27**；I3 `区间覆盖长度 [[1,4],[2,8],[10,12]] → 覆盖 9、合并块 2 → 92`→**92**；I4 `区间交集 A=[[0,2],[5,10],[13,23],[24,25]] B=[[1,5],[8,12],[15,24],[25,26]] → 6 段、总长 11 → 71`→**71**；I5 `会议室：[[0,30],[5,10],[15,20]] → 2 间；[[7,10],[2,4]] → 1 间 → 21`→**21**；I6 `扫描线最大重叠 [[1,5],[2,4],[3,8],[9,11]] → 最大重叠 3、区间 4 → 34`→**34**；I7 `移除最少重叠区间：[[1,2],[2,3],[3,4],[1,3]] → 移 1；三个 [1,2] → 移 2 → 12`→**12**；I8 `射气球 [[10,16],[2,8],[1,6],[7,12]] 按右端点贪心 → 2 箭、4 点 → 24`→**24**；I9 `划分字母区间 "ababcbacadefegdehijhklij" → 长度 9/7/8（3 段、和 24）→ 54`→**54**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r8_intervals_sweep_line_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r8/I1_merge.man", 40),
        ("b20r8/I2_insert.man", 27),
        ("b20r8/I3_coverage.man", 92),
        ("b20r8/I4_intersection.man", 71),
        ("b20r8/I5_meeting_rooms.man", 21),
        ("b20r8/I6_max_overlap.man", 34),
        ("b20r8/I7_non_overlap.man", 12),
        ("b20r8/I8_arrows.man", 24),
        ("b20r8/I9_partition_labels.man", 54),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：区间算法与扫描线运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH213_INTERVALS_SWEEP_LINE cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R9（B20 第九轮；GAP-25/GL-11j 错编译检测体系化（批 214；排列组合与枚举（next_permutation/全排列/组合枚举/子集和/去重排列/组合总和/第 k 排列/字典序排名/排列数） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r9；exit code=返回值低 8 位）：
/// P1 `next_permutation [1,2,3] → [1,3,2] → [2,1,3]；(132*100+213)%256=101`→**101**；P2 `全排列 [1,2,3]：6 个、拼数和 1332 → %256=52`→**52**；P3 `C(5,2) 枚举：10 对、对和总和 60 → 160`→**160**；P4 `子集和 [1,2,3,4] target 5：{1,4}、{2,3} 共 2 个 / 16 子集 → 36`→**36**；P5 `去重排列 [0,0,1]：next_permutation 枚举得 3 个（001/010/100）→ 30`→**30**；P6 `组合总和 [2,3,6,7] target 7 → [7]、[2,2,3] 共 2 解、总长 4 → 24`→**24**；P7 `第 9 个排列（n=4）：2314 → %256=10`→**10**；P8 `字典序排名 [2,3,1]=4、[3,1,2]=5 → 45`→**45**；P9 `排列数 A(5,2)=20、和 120 → (20*10+120)%256=64`→**64**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r9_permutations_combinations_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r9/P1_next_permutation.man", 101),
        ("b20r9/P2_all_permutations.man", 52),
        ("b20r9/P3_combinations.man", 160),
        ("b20r9/P4_subset_sum.man", 36),
        ("b20r9/P5_unique_permutations.man", 30),
        ("b20r9/P6_combination_sum.man", 24),
        ("b20r9/P7_kth_permutation.man", 10),
        ("b20r9/P8_permutation_rank.man", 45),
        ("b20r9/P9_arrangements.man", 64),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：排列组合与枚举运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH214_PERMUTATIONS_COMBINATIONS cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R10（B20 第十轮；GAP-25/GL-11j 错编译检测体系化（批 215；状态压缩 DP（TSP/哈密顿路径/集合覆盖/等和划分/子集和计数/皇后计数/任务分配/独立集计数/最大权独立集） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r10；exit code=返回值低 8 位）：
/// D1 `TSP 4 城距离矩阵 bitmask DP → 最短回路 21`→**21**；D2 `哈密顿路径（从 0 出发，4 节点图）共 4 条、终点 3 有 2 条 → 42`→**42**；D3 `集合覆盖（6 元素、5 个集合掩码）：最小 2 个、可行对 1 组 → 21`→**21**；D4 `等和划分：[1,5,11,5] 可（half 11）、[1,2,3,5] 奇数和不可 → 10`→**10**；D5 `位掩码子集和计数 [1..5] 和为 7 → 3 个（{2,5},{3,4},{1,2,4}）、5 元素 → 35`→**35**；D6 `位掩码 N 皇后计数：n=5 → 10、n=4 → 2 → 102`→**102**；D7 `4 工人 4 任务 bitmask/枚举最小最大负载 = 2、4 任务 → 24`→**24**；D8 `C5 环位掩码独立集计数 → 11 个、5 节点 → 115`→**115**；D9 `C5 最大权独立集 权重 [3,4,5,2,7] → 12（{2,4}）、5 节点 → 125`→**125**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r10_bitmask_dp_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r10/D1_tsp.man", 21),
        ("b20r10/D2_hamilton_paths.man", 42),
        ("b20r10/D3_set_cover.man", 21),
        ("b20r10/D4_equal_partition.man", 10),
        ("b20r10/D5_subset_sum_count.man", 35),
        ("b20r10/D6_n_queens_bitmask.man", 102),
        ("b20r10/D7_task_assign.man", 24),
        ("b20r10/D8_independent_sets.man", 115),
        ("b20r10/D9_max_weight_independent.man", 125),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：状态压缩 DP运行值应恒为 {want}"
            );
        }
    }
    println!("B20_BATCH215_BITMASK_DP cases={} opt_levels=4", cases.len());
}

/// B20-R11（B20 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 216；计算几何进阶（凸包/鞋带面积/点在线段/线段相交/点在多边形内/最近点对/圆相交/矩形重叠/凸多边形判定） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r11；exit code=返回值低 8 位）：
/// G1 `Andrew 凸包 7 点 → 4 点、鞋带面积 3 → 43`→**43**；G2 `鞋带公式：4×3 矩形面积 12、直角三角形面积 6 → 126`→**126**；G3 `点在线段：线段 (1,1)–(3,3) 上 (2,2)/(1,1) 是、(2,3)/(4,4) 否 → 2/4 → 24`→**24**；G4 `线段相交 3 对：X 形交、共线不交、T 形交 → 2/3 → 23`→**23**；G5 `射线法点在正方形内：(2,2)/(1,1)/(3,3) 内、(5,2)/(2,−1) 外 → 3/5 → 35`→**35**；G6 `最近点对（5 点暴力）：最小距离平方 10 → 105`→**105**；G7 `圆相交计数：(0,0,5)/(6,0,5) → 2；(0,0,3)/(10,0,2) → 0；(0,0,5)/(3,0,2) 内切 → 1 → 201`→**201**；G8 `矩形重叠：(0,0,4,3)∩(2,1,6,5)=4、(0,0,2,2)∩(3,3,5,5)=0、(2,1,6,5)∩(5,4,7,7)=1 → 401%256=145`→**145**；G9 `凸多边形判定 [是,否,是] → 101`→**101**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r11_computational_geometry_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r11/G1_convex_hull.man", 43),
        ("b20r11/G2_shoelace.man", 126),
        ("b20r11/G3_point_on_segment.man", 24),
        ("b20r11/G4_segment_intersect.man", 23),
        ("b20r11/G5_point_in_polygon.man", 35),
        ("b20r11/G6_closest_pair.man", 105),
        ("b20r11/G7_circle_intersections.man", 201),
        ("b20r11/G8_rect_overlap.man", 145),
        ("b20r11/G9_convex_polygon.man", 101),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：计算几何进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH216_COMPUTATIONAL_GEOMETRY cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R12（B20 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 217；文本编码与字节处理（UTF-8 编码/解码、hex 解析、Base64 编码/解码、RLE、字节序、popcount、FNV-1a） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r12；exit code=返回值低 8 位）：
/// E1 `UTF-8 编码码点 [65,233,20013] → 6 字节 [41,C3,A9,E4,B8,AD]、字节和 1014 → (6*10+246)%256=50`→**50**；E2 `UTF-8 解码 [C3,A9,E4,B8,AD] → 233、20013，和 %256=22`→**22**；E3 `hex 解析 "6d616e" → 0x6d/0x61/0x6e = 109/97/110，和 316%256=60`→**60**；E4 `Base64 编码 "Man" → 六位组 [19,22,5,46]（TWFu）全部匹配 → 31`→**31**；E5 `Base64 解码 "TWFu" → 字节 77/97/110，和 284%256=28`→**28**；E6 `RLE "aaabbc" → 3 段（a×3,b×2,c×1）、解码长 6 → 36`→**36**；E7 `u32 0x12345678 小端字节 [0x78,0x56,0x34,0x12] 和 276%256=20、4 字节 → 204`→**204**；E8 `popcount 字节 [255,15,170] → 8+4+4=16、3 字节 → 163`→**163**；E9 `FNV-1a 32 位哈希 "Man" → 1319632911，%256=15`→**15**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r12_text_encoding_bytes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r12/E1_utf8_encode.man", 50),
        ("b20r12/E2_utf8_decode.man", 22),
        ("b20r12/E3_hex_decode.man", 60),
        ("b20r12/E4_base64_encode.man", 31),
        ("b20r12/E5_base64_decode.man", 28),
        ("b20r12/E6_rle.man", 36),
        ("b20r12/E7_little_endian.man", 204),
        ("b20r12/E8_popcount.man", 163),
        ("b20r12/E9_fnv1a.man", 15),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：文本编码与字节处理运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH217_TEXT_ENCODING_BYTES cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R13（B20 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 218；序列化与配置解析（CSV 字段/INI 键值/分号键值/引号字段/数字解析/数字列表/键值数字扫描/INI 注释/版本号比较） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r13；exit code=返回值低 8 位）：
/// C1 `CSV "alice,30,engineer" → 3 字段、数字字段 30 → 60`→**60**；C2 `INI "host=localhost\nport=8080\nmode=fast" → 3 键、数字和 8080%256=144 → 174`→**174**；C3 `分号键值 "a=1;b=2;c=3" → 3 对、数字和 6 → 36`→**36**；C4 `带引号 CSV a,"b,c",d → 3 字段、1 个引号字段 → 31`→**31**；C5 `数字解析 "123" + "45" → 123+45=168`→**168**；C6 `数字列表 "10,20,30,40" → 和 100`→**100**；C7 `键值数字扫描 "age:30,count:12" → 30+12=42`→**42**；C8 `INI 注释/空行：6 行中有效 3 行、数字 80 → 110`→**110**；C9 `版本号比较：1.2.10>1.2.9→1、1.10>1.9→1、2.0=2.0.0→0 → 110`→**110**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r13_serialization_config_parsing_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r13/C1_csv_fields.man", 60),
        ("b20r13/C2_ini_kv.man", 174),
        ("b20r13/C3_semicolon_kv.man", 36),
        ("b20r13/C4_quoted_fields.man", 31),
        ("b20r13/C5_parse_int.man", 168),
        ("b20r13/C6_sum_number_list.man", 100),
        ("b20r13/C7_keyvalue_scan.man", 42),
        ("b20r13/C8_ini_comments.man", 110),
        ("b20r13/C9_version_compare.man", 110),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：序列化与配置解析运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH218_SERIALIZATION_CONFIG_PARSING cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R14（B20 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 219；栈式虚拟机与字节码解释器（算术/栈操作/循环/条件跳转/CALL-RET/阶乘/后缀表达式/LOAD-STORE/取模 GCD/平方和） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r14；exit code=返回值低 8 位）：
/// V1 `VM 算术 (3+4)*5：PUSH 3/4 ADD PUSH 5 MUL HALT → 35`→**35**；V2 `VM 栈操作：PUSH2 PUSH3 SWAP SUB DUP ADD PUSH10 MUL → 20`→**20**；V3 `VM 循环（LOAD/STORE + LT/JZ/JMP）：1+2+3+4+5 → 15`→**15**；V4 `VM CALL/RET 子程序（平方）：3²+4²=25`→**25**；V5 `VM 循环阶乘 5! = 120（LOAD/STORE + MUL 累乘）`→**120**；V6 `VM 后缀表达式 3 4 + 2 * 7 − → 7`→**7**；V7 `VM 内存槽 STORE/LOAD 求和 10+20+30+40 → 100`→**100**；V8 `VM 取模欧几里得 GCD(48,18)=6（MOD/JZ/JMP 循环）`→**6**；V9 `VM 循环平方和 1²+2²+3²+4²+5² = 55（DUP/MUL/ADD）`→**55**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r14_stack_vm_bytecode_interpreter_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r14/V1_vm_arithmetic.man", 35),
        ("b20r14/V2_vm_stack_ops.man", 20),
        ("b20r14/V3_vm_loop_sum.man", 15),
        ("b20r14/V4_vm_call_ret.man", 25),
        ("b20r14/V5_vm_factorial.man", 120),
        ("b20r14/V6_vm_postfix.man", 7),
        ("b20r14/V7_vm_memory_sum.man", 100),
        ("b20r14/V8_vm_gcd.man", 6),
        ("b20r14/V9_vm_sum_squares.man", 55),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：栈式虚拟机与字节码解释器运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH219_STACK_VM_BYTECODE_INTERPRETER cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R15（B20 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 220；伪随机与模拟（LCG/xorshift32/Fisher-Yates 洗牌/蒙特卡洛/CRC-8/随机游走/抽奖去重/生日碰撞/骰子统计） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r15；exit code=返回值低 8 位）：
/// R1 `LCG seed 42 前 5 个输出之和 %256=81`→**81**；R2 `xorshift32 seed 2463534242 前 5 个输出之和 %256=220`→**220**；R3 `Fisher-Yates 洗牌 [1,2,3,4,5]（LCG 高位）→ [1,4,3,5,2]，14352%256=16`→**16**；R4 `蒙特卡洛 π（100 个 LCG 点，[0,1000)²）：圆内 81 点 → 81`→**81**；R5 `CRC-8（poly 0x07）"123456789"→244、"Man"→250，和 %256=238`→**238**；R6 `随机游走 50 步（LCG 高位奇偶）：终位 −2（+10 编码 8）、最高 +2 → 82`→**82**；R7 `抽奖 3 个不同号码（LCG 高位 %10+1）→ [3,4,7]，和 14、3 个 → 143`→**143**；R8 `生日碰撞：20 次 LCG 高位 %50 → 碰撞 4、不同 16 → 56`→**56**；R9 `骰子 100 次（LCG 高位 %6+1）：6 出现 19 次、非六 81（个位 1）→ 191`→**191**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r15_prng_simulation_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r15/R1_lcg.man", 81),
        ("b20r15/R2_xorshift32.man", 220),
        ("b20r15/R3_fisher_yates.man", 16),
        ("b20r15/R4_monte_carlo.man", 81),
        ("b20r15/R5_crc8.man", 238),
        ("b20r15/R6_random_walk.man", 82),
        ("b20r15/R7_draw_distinct.man", 143),
        ("b20r15/R8_birthday.man", 56),
        ("b20r15/R9_dice.man", 191),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：伪随机与模拟运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH220_PRNG_SIMULATION cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R16（B20 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 221；博弈与棋类（Nim/取石子 DP/取 1·3·4/两堆 Wythoff/两端取硬币/井字棋 minimax/Nim 必胜手计数/取 1·2/爬楼梯） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r16；exit code=返回值低 8 位）：
/// B1 `Nim：3^4^5=2（先手胜）、1^2^3=0（先手败）→ 20`→**20**；B2 `取 1–3 石子 DP（n=10）：1..10 中必胜 8 个、n=10 必胜 → 81`→**81**；B3 `取 {1,3,4} 石子 DP（n=15）：必胜位 11 个、n=15 必胜 → 111`→**111**；B4 `两堆取石（任意取/同取）DP：[4,5] 胜、[3,5] 败、[2,2] 胜 → 101`→**101**；B5 `两端取硬币 minimax 区间 DP：[8,15,3,7]→22、[2,2,1,2]→4 → 224`→**224**；B6 `井字棋 minimax（X 走）：胜局 +1、和局 0、负局 −1 → (s+1) 编码 210`→**210**；B7 `Nim 必胜手计数：[3,4,5] 1 个、[1,2,3] 0 个、[2,2] 0 个 → 100`→**100**；B8 `取 {1,2} 石子 DP（n=10）：必胜位 7 个、n=10 必胜 → 71`→**71**；B9 `爬楼梯（每步 1 或 2 格）n=10 方法数 DP → 89`→**89**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r16_games_combinatorial_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r16/B1_nim_xor.man", 20),
        ("b20r16/B2_take_1_2_3.man", 81),
        ("b20r16/B3_take_1_3_4.man", 111),
        ("b20r16/B4_two_pile_wythoff.man", 101),
        ("b20r16/B5_coin_row.man", 224),
        ("b20r16/B6_tictactoe_minimax.man", 210),
        ("b20r16/B7_nim_winning_moves.man", 100),
        ("b20r16/B8_take_1_2.man", 71),
        ("b20r16/B9_stair_ways.man", 89),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：博弈与棋类运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH221_GAMES_COMBINATORIAL cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R17（B20 第十七轮；GAP-25/GL-11j 错编译检测体系化（批 222；财务计算（复利/等额本金/直线折旧/折扣税费/汇率手续费/分期余额/AA 分摊/贷款余额/单复利差） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r17；exit code=返回值低 8 位）：
/// F1 `复利：本金 10000、年 5%、3 年 → 11576 → %256=56`→**56**；F2 `等额本金：12000/12 月/月息 1% → 总利息 780、总还 12780 → %256=236`→**236**；F3 `直线折旧：成本 10000、残值 1000、5 年 → 年 1800、3 年后 4600 → %256=248`→**248**；F4 `折扣+税：200 打 9 折 → 180；6% 税 → 190（截断）→ 190`→**190**；F5 `汇率：100 USD × 7.2 = 720 CNY；1% 手续费 7 → 713 → %256=201`→**201**；F6 `分期：1200 分 12 期 → 月 100；3 期后余 900 → %256=132`→**132**；F7 `AA 分摊：1000/3 → 333 余 1；最大份额 334 → %256=78`→**78**；F8 `贷款余额：借 10000、月息 1%、月还 1000 → 两期后 8191 → %256=255`→**255**；F9 `单利 1000×10%×3=300；复利 3 年 1331；差 31 → 31`→**31**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r17_finance_calculations_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r17/F1_compound.man", 56),
        ("b20r17/F2_equal_principal.man", 236),
        ("b20r17/F3_depreciation.man", 248),
        ("b20r17/F4_discount_tax.man", 190),
        ("b20r17/F5_exchange.man", 201),
        ("b20r17/F6_installment.man", 132),
        ("b20r17/F7_split_bill.man", 78),
        ("b20r17/F8_loan_balance.man", 255),
        ("b20r17/F9_simple_vs_compound.man", 31),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：财务计算运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH222_FINANCE_CALCULATIONS cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R18（B20 第十八轮；GAP-25/GL-11j 错编译检测体系化（批 223；手写动态数组与链式结构（扩容/环形缓冲/双向链表/最小栈/环形队列/数组增删/LRU/合并有序链表/Floyd 判环） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r18；exit code=返回值低 8 位）：
/// D1 `动态数组 cap 2→4→8 推 7 个（1..7）→ 容量 8、和 28 → 108`→**108**；D2 `环形缓冲 cap4 写 1..6 → 覆盖 2 次、读回 [3,4,5,6] 和 18 → 182`→**182**；D3 `双向链表：尾插 1,2,3；头插 0；删 2；尾插 9 → [0,1,3,9]，和 13、4 个 → 134`→**134**；D4 `最小栈：push 5,2,7 → min 2；pop → min 2；pop → min 5 → 225`→**225**；D5 `环形队列 cap4：入 10,20,30,40,50 → 出队 10,20,30,40,50；和 150、5 次 → 155`→**155**；D6 `动态数组：insert 99@2、remove@1、insert 7@0 → [7,1,99,3,4,5]，和 119 → 119`→**119**；D7 `LRU cap3 访问 [1,2,3,1,4,2,5] → 命中 1、未中 6 → 16`→**16**；D8 `合并两有序链表 [1,3,5]+[2,4,6] → [1..6] 和 21、6 个 → 216`→**216**；D9 `Floyd 判环：链尾→节点 3（值 30）环起点值 30；无环链 0 → 300%256=44`→**44**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r18_dynamic_arrays_linked_structures_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r18/D1_dynamic_array_grow.man", 108),
        ("b20r18/D2_ring_buffer.man", 182),
        ("b20r18/D3_doubly_linked.man", 134),
        ("b20r18/D4_min_stack.man", 225),
        ("b20r18/D5_circular_queue.man", 155),
        ("b20r18/D6_array_insert_remove.man", 119),
        ("b20r18/D7_lru_cache.man", 16),
        ("b20r18/D8_merge_sorted_lists.man", 216),
        ("b20r18/D9_floyd_cycle.man", 44),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：手写动态数组与链式结构运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH223_DYNAMIC_ARRAYS_LINKED_STRUCTURES cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R19（B20 第十九轮；GAP-25/GL-11j 错编译检测体系化（批 224；排序网络与比较器（4 输入排序网络/奇偶转置排序/插入排序比较计数/双调排序/冒泡交换计数/3 元素中位数网络/0-1 原理验证/选择 vs 插入比较数/5 输入网络） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r19；exit code=返回值低 8 位）：
/// S1 `4 输入排序网络（5 比较器）[4,1,3,2] → [1,2,3,4]，加权和 30 → 30`→**30**；S2 `奇偶转置排序 [5,1,4,2,3] → 比较 12 次、交换 6 次 → 126`→**126**；S3 `插入排序 [5,2,4,1,3]：比较 9 次、5 元素 → 95`→**95**；S4 `双调排序 8 元素 [3,7,4,8,6,2,1,5] → 排序、比较 24 次、8 个 → 248`→**248**；S5 `冒泡排序 [5,1,4,2,8]：交换次数 4（逆序对）→ 4*10+5=45`→**45**；S6 `3 元素中位数网络：[9,1,5]→5、[3,3,2]→3、[7,2,6]→6 → 536%256=24`→**24**；S7 `0-1 原理：4 输入网络对 16 个二进制输入全部有序 → 16*10+4=164`→**164**；S8 `选择排序比较 10 次 vs 插入排序 8 次（[4,2,5,1,3]）→ 108`→**108**；S9 `5 输入 9 比较器网络：反序 [5,4,3,2,1] → 升序；加权和 55 → 55`→**55**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r19_sorting_networks_comparators_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r19/S1_network4.man", 30),
        ("b20r19/S2_odd_even_transposition.man", 126),
        ("b20r19/S3_insertion_count.man", 95),
        ("b20r19/S4_bitonic_sort.man", 248),
        ("b20r19/S5_bubble_swaps.man", 45),
        ("b20r19/S6_median3_network.man", 24),
        ("b20r19/S7_zero_one_principle.man", 164),
        ("b20r19/S8_selection_vs_insertion.man", 108),
        ("b20r19/S9_network5.man", 55),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：排序网络与比较器运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH224_SORTING_NETWORKS_COMPARATORS cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R20（B20 第二十轮；GAP-25/GL-11j 错编译检测体系化（批 225；文本排版与统计（贪心折行/右对齐/词频 Top/词长统计/大小写统计/缩进/中位数均值/居中/字符直方图） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r20；exit code=返回值低 8 位）：
/// W1 `贪心折行（宽 16）"the quick brown fox jumps over the lazy dog" → 3 行、9 词 → 39`→**39**；W2 `右对齐宽 8：abc→5、hello→3、hi→6 个空格 → 和 14`→**14**；W3 `词频 [a,b,a,c,b,a] → 最高频 3（a）、不同词 3 → 33`→**33**；W4 `词长 "the quick brown fox jumps" → 均值 4、最长 5、最短 3 → (4*100+5*10+3)%256=197`→**197**；W5 `大小写统计 "Hello World Man" → 大写 3、小写 10 → 40`→**40**；W6 `缩进统计 "  a\n    b\nc" → 缩进和 6、最大 4 → 64`→**64**；W7 `有序分数 [15,20,35,40,50] → 中位数 35、均值 32 → 382%256=126`→**126**；W8 `居中宽 10：abc/hi/hello → 左 pad 总 9、右 pad 总 11 → 101`→**101**；W9 `字符直方图 "mississippi"：i 4、s 4、p 2、m 1 → 最多 4、不同 4 → 44`→**44**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r20_text_layout_statistics_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r20/W1_word_wrap.man", 39),
        ("b20r20/W2_right_align.man", 14),
        ("b20r20/W3_word_freq.man", 33),
        ("b20r20/W4_word_lengths.man", 197),
        ("b20r20/W5_case_count.man", 40),
        ("b20r20/W6_indentation.man", 64),
        ("b20r20/W7_median_mean.man", 126),
        ("b20r20/W8_center_text.man", 101),
        ("b20r20/W9_char_histogram.man", 44),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：文本排版与统计运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH225_TEXT_LAYOUT_STATISTICS cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R21（B20 第二十一轮；GAP-25/GL-11j 错编译检测体系化（批 226；矩阵与线性代数（2×2 矩阵乘/3×3 行列式/Cramer 2×2/矩阵快速幂 Fibonacci/迹与转置/矩阵平方/秩/点积范数/Cramer 3×3） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r21；exit code=返回值低 8 位）：
/// M1 `2×2 矩阵乘 [[1,2],[3,4]]×[[5,6],[7,8]] = [[19,22],[43,50]]，迹 69 → 69`→**69**；M2 `3×3 行列式 [[6,1,1],[4,−2,5],[−2,7,2]] → −228 → %256=28`→**28**；M3 `Cramer 2×2：2x+y=5、x+3y=10 → det=5 → x=1、y=3 → 13`→**13**；M4 `2×2 矩阵快速幂 [[1,1],[1,0]]^20 → F20=6765 → %256=109`→**109**；M5 `3×3 [[1..9]] 迹 15、转置加权和 261%256=5 → 155`→**155**；M6 `矩阵平方 [[1,2],[3,4]]² = [[7,10],[15,22]]，元素和 54 → 54`→**54**；M7 `平铺矩阵分数免高斯消元求秩：[[1..9]]→2、[[1,2,3],[2,4,6],[3,6,9]]→1、单位阵→3 → 213`→**213**；M8 `点积 [1,2,3]·[4,5,6]=32、平方范数 14 → (32*10+14)%256=78`→**78**；M9 `Cramer 3×3：x+2y+z=9、2x−y+3z=4、3x+y−z=8 → det 25 → x=2,y=3,z=1 → 231`→**231**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r21_matrix_linear_algebra_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r21/M1_matmul2.man", 69),
        ("b20r21/M2_det3.man", 28),
        ("b20r21/M3_cramer2.man", 13),
        ("b20r21/M4_fib_matrix_pow.man", 109),
        ("b20r21/M5_trace_transpose.man", 155),
        ("b20r21/M6_matrix_square.man", 54),
        ("b20r21/M7_rank.man", 213),
        ("b20r21/M8_dot_norm.man", 78),
        ("b20r21/M9_cramer3.man", 231),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：矩阵与线性代数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH226_MATRIX_LINEAR_ALGEBRA cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R22（B20 第二十二轮；GAP-25/GL-11j 错编译检测体系化（批 227；数据聚合与报表（分组求和/总均值/竞赛排名/分桶直方图/中位数与 p90/运行和/二维透视/移动平均/Top-3） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r22；exit code=返回值低 8 位）：
/// A1 `分组求和：A=25、B=27、C=5 → 最大 27、3 组 → 273%256=17`→**17**；A2 `总均值：A[10,20,30]、B[5,15] → 80/5=16、5 条 → 165`→**165**；A3 `竞赛排名 [90,85,85,70,95] → 秩 [2,3,3,5,1]，秩和 14、5 人 → 145`→**145**；A4 `分桶直方图 ages[12,23,35,47,18,29,55] /20 → [2,3,2] → 232`→**232**；A5 `中位数 55（(50+60)/2）、p90 下标 8 → 90 → (55*10+90)%256=128`→**128**；A6 `运行和 [3,1,4,1,5] → [3,4,8,9,14]：和 38、最大 14 → 138`→**138**；A7 `3×2 透视 [[5,7],[3,8],[6,2]]：总和 31、最大行和 12 → 322%256=66`→**66**；A8 `滑窗 3 均值 [2,4,6,8,10] → 4/6/8（3 窗）→ 18*10+3=183`→**183**；A9 `Top-3：[5,9,2,8,7,1] → 9+8+7=24、3 个 → 243`→**243**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r22_data_aggregation_reports_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r22/A1_group_sum.man", 17),
        ("b20r22/A2_group_mean.man", 165),
        ("b20r22/A3_competition_rank.man", 145),
        ("b20r22/A4_histogram_buckets.man", 232),
        ("b20r22/A5_percentile.man", 128),
        ("b20r22/A6_running_sum.man", 138),
        ("b20r22/A7_pivot.man", 66),
        ("b20r22/A8_moving_average.man", 183),
        ("b20r22/A9_top3.man", 243),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数据聚合与报表运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH227_DATA_AGGREGATION_REPORTS cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R23（B20 第二十三轮；GAP-25/GL-11j 错编译检测体系化（批 228；日期与日历 II（闰年/星期几/日期差/年内第几天/月历起始/第 100 天/次日/年龄/月份天数） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r23；exit code=返回值低 8 位）：
/// D1 `闰年 [1900,2000,2024,2100] → 2000/2024 是（2 个）、4 年 → 24`→**24**；D2 `Sakamoto：2025-01-01→三(3)、2024-02-29→四(4)、2000-01-01→六(6) → 346%256=90`→**90**；D3 `日期差：2024-01-01→03-01 为 60 天（闰）、2023 为 59 天 → 659%256=147`→**147**；D4 `年内第几天：2024-03-01→61、2023-03-01→60 → 670%256=158`→**158**；D5 `2024 年 2 月：29 天、1 日周四(4) → 294%256=38`→**38**；D6 `2024 年第 100 天 = 4-9、周二(2) → 100*10+2=1002%256=234`→**234**；D7 `次日：2024-02-28→29、2023-02-28→03-01、2024-12-31→01-01 → 日 29/1/1 → 2911%256=95`→**95**；D8 `年龄（2025-12-29）：1990-05-15→35、2000-12-31→24 → 374%256=118`→**118**；D9 `月份天数：(2024,2)=29、(2023,2)=28、(2024,4)=30 → 3210%256=138`→**138**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r23_date_calendar_ii_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r23/D1_leap_year.man", 24),
        ("b20r23/D2_day_of_week.man", 90),
        ("b20r23/D3_date_diff.man", 147),
        ("b20r23/D4_day_of_year.man", 158),
        ("b20r23/D5_month_start.man", 38),
        ("b20r23/D6_day100.man", 234),
        ("b20r23/D7_next_day.man", 95),
        ("b20r23/D8_age.man", 118),
        ("b20r23/D9_days_in_month.man", 138),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：日期与日历 II运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH228_DATE_CALENDAR_II cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R24（B20 第二十四轮；GAP-25/GL-11j 错编译检测体系化（批 229；位运算应用 II（位集并交差/格雷码/汉明距离/位反转/2 的幂/子集异或和/popcount 总和/单一数字/子集枚举） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r24；exit code=返回值低 8 位）：
/// B1 `位集 A=11(1011)、B=13(1101)：交 2 位、并 4 位、差 2 位 → 242`→**242**；B2 `格雷码 Gray(n)=n^(n>>1)，n=0..7 → 0,1,3,2,6,7,5,4 和 28 → 28`→**28**；B3 `汉明距离：pop(10^7)=3、pop(255^15)=4、pop(0^1023)=10 → 17、3 对 → 173`→**173**；B4 `8 位位反转：177→141、1→128 → 和 269%256=13`→**13**；B5 `2 的幂判定 [1,2,3,4,8,15,16]：5 个、7 元素 → 57`→**57**；B6 `所有子集异或和 [1,2,3]：8 个子集 XOR 为 0,1,2,3,3,2,1,0 → 和 12`→**12**；B7 `0..15 的 popcount 总和 → 32`→**32**；B8 `XOR 找单一数字：[4,1,2,1,2]→4、[9,3,9]→3 → 43`→**43**；B9 `子集枚举 mask=13(1101)：8 个子集、和 52 → 132`→**132**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r24_bitwise_applications_ii_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r24/B1_bitset_ops.man", 242),
        ("b20r24/B2_gray_code.man", 28),
        ("b20r24/B3_hamming_distance.man", 173),
        ("b20r24/B4_bit_reverse.man", 13),
        ("b20r24/B5_power_of_two.man", 57),
        ("b20r24/B6_subset_xor_sum.man", 12),
        ("b20r24/B7_popcount_total.man", 32),
        ("b20r24/B8_single_number.man", 43),
        ("b20r24/B9_submask_enum.man", 132),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：位运算应用 II运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH229_BITWISE_APPLICATIONS_II cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R25（B20 第二十五轮；GAP-25/GL-11j 错编译检测体系化（批 230；双指针与滑动窗口 II（三数之和/最小覆盖窗口/翻转 K 个 0/盛水容器/最长无重复/去重双指针/两数和 II/荷兰旗/最短子数组和） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r25；exit code=返回值低 8 位）：
/// W1 `三数之和计数 [-1,0,1,2,-1,−4]：下标三元组和 0 共 3 组、6 元素 → 36`→**36**；W2 `最小覆盖窗口 "ADOBECODEBANC" target "ABC" → "BANC" 长 4 → 4`→**4**；W3 `至多翻 2 个 0：[1,1,0,0,1,1,1,0,1]→7；k=1 的 [1,0,1,0,1]→3 → 73`→**73**；W4 `盛水容器 [1,8,6,2,5,4,8,3,7] → 面积 49`→**49**；W5 `最长无重复子串：abcabcbb→3、pwwkew→3、bbbbb→1 → 331%256=75`→**75**；W6 `有序去重双指针 [1,1,2,2,3,3,4] → [1,2,3,4] 4 个、和 10 → 50`→**50**；W7 `有序两数和 II [2,7,11,15] target 9 → 下标 (1,2) → 12`→**12**；W8 `荷兰旗 [2,0,2,1,1,0] → [0,0,1,1,2,2]，加权和 29 → 29`→**29**；W9 `最短子数组和 ≥7：[2,3,1,2,4,3] → [4,3] 长 2 → 2`→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r25_two_pointers_sliding_window_ii_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r25/W1_three_sum_count.man", 36),
        ("b20r25/W2_min_window.man", 4),
        ("b20r25/W3_max_ones_k_flips.man", 73),
        ("b20r25/W4_container_water.man", 49),
        ("b20r25/W5_longest_no_repeat.man", 75),
        ("b20r25/W6_remove_duplicates.man", 50),
        ("b20r25/W7_two_sum_sorted.man", 12),
        ("b20r25/W8_dutch_flag.man", 29),
        ("b20r25/W9_min_subarray_len.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：双指针与滑动窗口 II运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH230_TWO_POINTERS_SLIDING_WINDOW_II cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R26（B20 第二十六轮；GAP-25/GL-11j 错编译检测体系化（批 231；并查集应用 II（省份数量/冗余连接/等式方程/岛屿数量/连通块大小/分组权重和/离线连通时间/连通对数/冗余边统计） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r26；exit code=返回值低 8 位）：
/// U1 `省份数量（3×3 邻接矩阵 [[1,1,0],[1,1,0],[0,0,1]]）→ 2 省、3 点 → 23`→**23**；U2 `冗余连接 edges (1,2)(2,3)(3,4)(1,4)(1,5) → 首条冗余 (1,4) → 14`→**14**；U3 `等式方程可满足性：三组分别 否/是/否 → 0,1,0 → 10`→**10**；U4 `4×4 网格并查集岛屿数 3（含孤立 (3,0)）→ 3*10+4=34`→**34**；U5 `连通块大小（7 点，边 0-1、1-2、4-5）→ [3,2,1,1]：最大 3、4 块、7 点 → 91`→**91**；U6 `分组权重和：权 [3,1,4,1,5]、边 (0-1)(2-3) → 组和 4/5/5，最大 5、3 组 → 53`→**53**；U7 `离线连通时间：边 (0-1,2)(1-2,3)(0-2,10) → 0 与 2 最早在 t=3 连通 → 3`→**3**；U8 `连通对数：组大小 [2,3,5] → 1+3+10=14 对、3 组 → 143`→**143**；U9 `6 点 6 边并查集：1 分量、冗余 1 条 → 11`→**11**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r26_union_find_applications_ii_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r26/U1_provinces.man", 23),
        ("b20r26/U2_redundant_edge.man", 14),
        ("b20r26/U3_equations.man", 10),
        ("b20r26/U4_islands.man", 34),
        ("b20r26/U5_component_sizes.man", 91),
        ("b20r26/U6_group_weights.man", 53),
        ("b20r26/U7_offline_time.man", 3),
        ("b20r26/U8_connected_pairs.man", 143),
        ("b20r26/U9_components_redundant.man", 11),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：并查集应用 II运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH231_UNION_FIND_APPLICATIONS_II cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R27（B20 第二十七轮；GAP-25/GL-11j 错编译检测体系化（批 232；字符串格式化 II（表格对齐 pad/千分位/模板替换/分隔连接/压缩空白/回文排列/行程解码/相邻去重/旋转查找） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r27；exit code=返回值低 8 位）：
/// S1 `表格对齐（列宽 4/8/4；3 行 9 格）pad 总和 26 → 26`→**26**；S2 `千分位 12345678 → 12,345,678：2 逗号、8 位 → 28`→**28**；S3 `模板替换 "hello NAME, you are AGE" → "hello Man, you are 20" 相等 → 31`→**31**；S4 `分隔连接 "a,b,c,d" → "a|b|c|d" 长 7、4 段 → 74`→**74**；S5 `压缩空白 "  hello   world  " → "hello world" 长 11、2 词 → 112`→**112**；S6 `回文排列：aab 可、abc 否、aabb 可 → 101`→**101**；S7 `行程解码 a2b3 → aabbb 长 5、2 段 → 52`→**52**；S8 `相邻去重 abbaca → ca（2 字符）、6 输入 → 26`→**26**；S9 `旋转串：cdeab 在 abcdeabcde 位置 2；abced 找不到(−1) → 2*10+0=20`→**20**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r27_string_formatting_ii_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r27/S1_table_padding.man", 26),
        ("b20r27/S2_thousands.man", 28),
        ("b20r27/S3_template_replace.man", 31),
        ("b20r27/S4_split_join.man", 74),
        ("b20r27/S5_collapse_spaces.man", 112),
        ("b20r27/S6_palindrome_permutation.man", 101),
        ("b20r27/S7_rle_decode.man", 52),
        ("b20r27/S8_adjacent_dedupe.man", 26),
        ("b20r27/S9_rotation_find.man", 20),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：字符串格式化 II运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH232_STRING_FORMATTING_II cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R28（B20 第二十八轮；GAP-25/GL-11j 错编译检测体系化（批 233；数组与切片算法 II（旋转数组/合并有序数组/移除元素/二分插入/有序交集/奇偶重排/移动零/旋转查找/有序平方） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r28；exit code=返回值低 8 位）：
/// A1 `旋转数组 [1..7] 右旋 3 → [5,6,7,1,2,3,4] 加权和 98 → 98`→**98**；A2 `原地合并有序数组 [1,2,3,0,0,0]+[2,5,6] → [1,2,2,3,5,6] 和 19 → 19`→**19**；A3 `移除元素 [3,2,2,3] 删 3 → [2,2]：2 个、和 4 → 24`→**24**；A4 `二分插入位置 [1,3,5,6]：5→2、2→1、7→4、0→0，位置和 7 → 74`→**74**；A5 `有序交集 [1,2,2,3]∩[2,2,4] → [2,2]：2 个、和 4 → 24`→**24**；A6 `奇偶重排 [1,2,3,4,5] → [2,4,1,3,5] 加权和 50 → 50`→**50**；A7 `移动零 [0,1,0,3,12] → [1,3,12,0,0] 加权和 43 → 43`→**43**；A8 `旋转数组二分查找 [4,5,6,7,0,1,2]：0→4、5→1 → 41`→**41**；A9 `有序平方 [-4,-1,0,3,10] → [0,1,9,16,100] 和 126 → 126`→**126**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r28_array_slice_algorithms_ii_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r28/A1_rotate_array.man", 98),
        ("b20r28/A2_merge_sorted.man", 19),
        ("b20r28/A3_remove_element.man", 24),
        ("b20r28/A4_binary_insert.man", 74),
        ("b20r28/A5_sorted_intersection.man", 24),
        ("b20r28/A6_even_odd_reorder.man", 50),
        ("b20r28/A7_move_zeros.man", 43),
        ("b20r28/A8_rotated_search.man", 41),
        ("b20r28/A9_sorted_squares.man", 126),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数组与切片算法 II运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH233_ARRAY_SLICE_ALGORITHMS_II cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R29（B20 第二十九轮；GAP-25/GL-11j 错编译检测体系化（批 234；哈希映射应用 II（同构字符串/两数和计数/异位词分组/最长连续序列/多数元素/首个唯一/子数组和计数/最长 0-1 等长/邻近重复） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r29；exit code=返回值低 8 位）：
/// H1 `同构字符串：egg/add 是、foo/bar 否、paper/title 是 → 101`→**101**；H2 `两数和计数 [1,2,3,4,3,2] target 5 → 5 对、6 元素 → 56`→**56**；H3 `异位词分组 [eat,tea,tan,ate,nat,bat] → 3 组（3 组、6 词）→ 36`→**36**；H4 `最长连续序列 [100,4,200,1,3,2] → 长度 4、6 元素 → 46`→**46**；H5 `多数元素 [2,2,1,1,1,2,2] → 众数 2、出现 4 次、7 元素 → 247`→**247**；H6 `首个唯一元素 [4,1,2,1,2] → 4、5 元素 → 45`→**45**；H7 `子数组和 k=2：[1,1,1] → 2 个 → 22`→**22**；H8 `最长 0-1 等长 [0,1,0] → 2、3 元素 → 23`→**23**；H9 `邻近重复：[1,2,3,1] k=3 是、[1,2,3,1,2,3] k=2 否、[1,0,1,1] k=1 是 → 101`→**101**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r29_hashmap_applications_ii_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r29/H1_isomorphic.man", 101),
        ("b20r29/H2_two_sum_count.man", 56),
        ("b20r29/H3_anagram_groups.man", 36),
        ("b20r29/H4_longest_consecutive.man", 46),
        ("b20r29/H5_majority.man", 247),
        ("b20r29/H6_first_unique.man", 45),
        ("b20r29/H7_subarray_sum_k.man", 22),
        ("b20r29/H8_longest_equal_01.man", 23),
        ("b20r29/H9_dup_within_k.man", 101),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：哈希映射应用 II运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH234_HASHMAP_APPLICATIONS_II cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R30（B20 第三十轮；GAP-25/GL-11j 错编译检测体系化（批 235；图搜索应用（最大岛屿面积/岛屿数量/腐烂橘子/被围绕区域/单词搜索 DFS/迷宫最短路/01 矩阵多源 BFS/可达格子数/邻接矩阵 BFS 距离和） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r30；exit code=返回值低 8 位）：
/// G1 `最大岛屿面积 4×4 网格（岛 3/4/1）→ 最大 4、3 岛 → 43`→**43**；G2 `岛屿数量（同 4×4 网格）→ 3 岛、4×4 → 34`→**34**；G3 `腐烂橘子 [[2,1,1],[1,1,0],[0,1,1]] 多源 BFS → 4 分钟、9 格 → 49`→**49**；G4 `被围绕区域：4×4 边界全 0、内部 (1,1)/(2,2)=1 → 捕获 2 → 24`→**24**；G5 `单词搜索 3×3 网格：abc/abe/cfi/cba 4 词找到（aei 对角不可达）→ 45`→**45**；G6 `5×5 迷宫 BFS（0 通路/1 墙）：(0,0)→(4,4) 最短 8 步 → 85`→**85**；G7 `01 矩阵最近 0 距离（多源 BFS）：1 格距离 1/1/2/1 → 和 5、3×3 → 53`→**53**；G8 `迷宫 BFS 从 (0,0) 可达 19 格、5×5 → 195`→**195**；G9 `邻接矩阵 BFS（5 点，边 0-1/0-2/1-3/2-3/3-4）：0 到各点距离 [0,1,1,2,3]，和 7、5 点 → 75`→**75**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r30_graph_search_applications_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r30/G1_max_island_area.man", 43),
        ("b20r30/G2_island_count.man", 34),
        ("b20r30/G3_rotting_oranges.man", 49),
        ("b20r30/G4_surrounded_regions.man", 24),
        ("b20r30/G5_word_search.man", 45),
        ("b20r30/G6_maze_shortest.man", 85),
        ("b20r30/G7_01_matrix_sum.man", 53),
        ("b20r30/G8_reachable_cells.man", 195),
        ("b20r30/G9_adj_bfs_distance.man", 75),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：图搜索应用运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH235_GRAPH_SEARCH_APPLICATIONS cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R31（B20 第三十一轮；GAP-25/GL-11j 错编译检测体系化（批 236；字符串匹配与编辑距离 II（编辑距离/通配符匹配/最长公共前缀/最长公共子串/重复子串/atoi/回文子串计数/最长回文/字符串相乘） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r31；exit code=返回值低 8 位）：
/// P1 `编辑距离：horse→ros 为 3、intention→execution 为 5 → 35`→**35**；P2 `通配符匹配：aa/a 否、aa/* 是、cb/?a 否、adceb/*a*b 是 → 101`→**101**；P3 `最长公共前缀 [flower,flow,flight] → "fl" 长 2、3 词 → 23`→**23**；P4 `最长公共子串 abcde / abfde → 长度 2、5 字符 → 25`→**25**；P5 `重复子串：abab 是、aba 否、abcabcabc 是 → 101`→**101**；P6 `atoi："42"→42、"-13"→−13、"  -2 "→−2 → 和 27`→**27**；P7 `回文子串计数：aaa→6、abc→3 → 63`→**63**；P8 `最长回文子串：babad→3、cbbd→2 → 32`→**32**；P9 `字符串相乘 "123"×"456"=56088 → %256=24`→**24**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r31_string_matching_edit_distance_ii_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r31/P1_edit_distance.man", 35),
        ("b20r31/P2_wildcard_match.man", 101),
        ("b20r31/P3_longest_common_prefix.man", 23),
        ("b20r31/P4_longest_common_substring.man", 25),
        ("b20r31/P5_repeated_substring.man", 101),
        ("b20r31/P6_atoi_sum.man", 27),
        ("b20r31/P7_palindrome_substrings.man", 63),
        ("b20r31/P8_longest_palindrome.man", 32),
        ("b20r31/P9_multiply_strings.man", 24),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：字符串匹配与编辑距离 II运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH236_STRING_MATCHING_EDIT_DISTANCE_II cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R32（B20 第三十二轮；GAP-25/GL-11j 错编译检测体系化（批 237；约束满足与回溯（括号生成/N 皇后/子集和/组合数 Pascal 三角/第 k 个排列/数独校验/数独求解/幂集/有效括号） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r32；exit code=返回值低 8 位）：
/// C1 `括号生成计数：n=3→5、n=4→14 → 64`→**64**；C2 `子集和计数 [1,2,3,4,5] target 5 → 3 组（5/1+4/2+3）、5 元素 → 35`→**35**；C3 `组合数 Pascal：C(5,2)=10、C(6,3)=20 → 120`→**120**；C4 `第 k 个排列：[1,2,3] 第 3 个字典序（1-based）→ [2,1,3] → 213`→**213**；C5 `N 皇后计数：4→2、5→10、6→4 → 304%256=48`→**48**；C6 `数独校验：合法终盘有 9 有效行、9 有效列、9 有效宫 → 999%256=231`→**231**；C7 `数独回溯求解（经典题）→ (0,0)=5、(8,8)=9 → 59`→**59**；C8 `幂集：{1,2,3} 8 个子集、子集元素和总计 24 → 104`→**104**；C9 `有效括号：()[]{} 是、([)] 否、{[]} 是 → 101`→**101**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r32_constraint_backtracking_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r32/C1_bracket_generation.man", 64),
        ("b20r32/C2_subset_sum_count.man", 35),
        ("b20r32/C3_combinations.man", 120),
        ("b20r32/C4_kth_permutation.man", 213),
        ("b20r32/C5_n_queens.man", 48),
        ("b20r32/C6_sudoku_validate.man", 231),
        ("b20r32/C7_sudoku_solve.man", 59),
        ("b20r32/C8_power_set.man", 104),
        ("b20r32/C9_valid_brackets.man", 101),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：约束满足与回溯运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH237_CONSTRAINT_BACKTRACKING cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R33（B20 第三十三轮；GAP-25/GL-11j 错编译检测体系化（批 238；布隆过滤器与位集（位集测试/位集并交差/布隆过滤误报/计数布隆删除/popcount 总和/掩码子集/64 位布隆误报/位图去重/Jaccard） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r33；exit code=返回值低 8 位）：
/// B1 `位集 {0,2,4,6,8,10,12,14}：计数 8、test4=1、test5=0 → 810%256=42`→**42**；B2 `位集 A={0,1,3,5,7}、B={1,2,3,4,8}：交 2、并 8、异或 6、差 3 → 2863%256=47`→**47**；B3 `布隆（m=32,k=3）插 10/20/30/40/50；查 7 个：命中 4（含 1、8 误报 2）→ 42`→**42**；B4 `计数布隆：加 10/20/30、删 10 → has(10)=0、has(20)=1、has(30)=1 → 11`→**11**；B5 `0..127 的 popcount 总和 → 448 → %256=192`→**192**；B6 `掩码 45(101101) 置位 0/2/3/5：4 位、下标和 10 → 50`→**50**；B7 `64 位布隆（k=2）插 1..8；查 1..20 命中 9（含误报 12）→ 91`→**91**；B8 `位图去重 [3,1,4,1,5,9,2,6,5,3] → 7 个不同、10 输入 → 80`→**80**；B9 `Jaccard：|A∩B|=2、|A∪B|=8 → 2*100/8=25`→**25**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r33_bloom_filters_bitsets_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r33/B1_bitset_basic.man", 42),
        ("b20r33/B2_bitset_ops.man", 47),
        ("b20r33/B3_bloom_fp.man", 42),
        ("b20r33/B4_counting_bloom.man", 11),
        ("b20r33/B5_popcount_total.man", 192),
        ("b20r33/B6_mask_bits.man", 50),
        ("b20r33/B7_bloom64.man", 91),
        ("b20r33/B8_bitset_dedupe.man", 80),
        ("b20r33/B9_jaccard.man", 25),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：布隆过滤器与位集运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH238_BLOOM_FILTERS_BITSETS cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R34（B20 第三十四轮；GAP-25/GL-11j 错编译检测体系化（批 239；校验和与哈希 II（CRC32 位运算/Adler-32/FNV-1a/djb2/Fletcher-16/Luhn 校验/CRC-8/奇偶位计数/和与异或校验） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r34；exit code=返回值低 8 位）：
/// K1 `CRC32("123456789") = 0xCBF43926 → %256=38`→**38**；K2 `Adler-32("Wikipedia") = 300286872 → %256=152`→**152**；K3 `FNV-1a 32：hello→%256=171、abc→11 → 185`→**185**；K4 `djb2("hello") = 261238937 → %256=153`→**153**；K5 `Fletcher-16("abcde") = 51440 → %256=240`→**240**；K6 `Luhn：4539148803436467 是、79927398713 是、79927398710 否 → 110`→**110**；K7 `CRC-8（poly 0x07）("123456789") = 0xF4=244`→**244**；K8 `奇偶位计数："abc" 的 1 位总数 10、3 字节 → 103`→**103**；K9 `和校验 294%256=38、异或校验 96 → 3896%256=56`→**56**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r34_checksums_hashes_ii_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r34/K1_crc32.man", 38),
        ("b20r34/K2_adler32.man", 152),
        ("b20r34/K3_fnv1a.man", 185),
        ("b20r34/K4_djb2.man", 153),
        ("b20r34/K5_fletcher16.man", 240),
        ("b20r34/K6_luhn.man", 110),
        ("b20r34/K7_crc8.man", 244),
        ("b20r34/K8_parity_bits.man", 103),
        ("b20r34/K9_sum_xor.man", 56),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：校验和与哈希 II运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH239_CHECKSUMS_HASHES_II cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R35（B20 第三十五轮；GAP-25/GL-11j 错编译检测体系化（批 240；递归下降表达式求值（优先级/括号/一元负号/多位数/整除/嵌套括号/长链） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r35；exit code=返回值低 8 位）：
/// E1 `优先级："1+2*3" → 7`→**7**；E2 `括号："(1+2)*3" → 9`→**9**；E3 `减与整除："10-4/2" → 8`→**8**；E4 `嵌套括号与乘法："2*(3+4)-5" → 9`→**9**；E5 `多位数："12+34*2" → 80`→**80**；E6 `一元负号："-5+3*2" → 1`→**1**；E7 `双层嵌套括号："((1+2)*(3+4))" → 21`→**21**；E8 `整除链："100/7/2" → 7`→**7**；E9 `长链："7*(8-3)+2" → 37`→**37**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r35_recursive_descent_calculator_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r35/E1_precedence.man", 7),
        ("b20r35/E2_parens.man", 9),
        ("b20r35/E3_div_sub.man", 8),
        ("b20r35/E4_nested_parens.man", 9),
        ("b20r35/E5_multidigit.man", 80),
        ("b20r35/E6_unary_minus.man", 1),
        ("b20r35/E7_double_nested.man", 21),
        ("b20r35/E8_div_chain.man", 7),
        ("b20r35/E9_long_chain.man", 37),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：递归下降表达式求值运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH240_RECURSIVE_DESCENT_CALCULATOR cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R36（B20 第三十六轮；GAP-25/GL-11j 错编译检测体系化（批 241；动态规划 III（打家劫舍/买卖股票一次/多次/LIS/零钱兑换/零钱组合数/LCS/01 背包/三角形最小路径和） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r36；exit code=返回值低 8 位）：
/// P1 `打家劫舍：[2,7,9,3,1]→12、[2,1,1,2]→4 → 124`→**124**；P2 `买卖股票一次：[7,1,5,3,6,4]→5、[7,6,4,3,1]→0 → 50`→**50**；P3 `买卖股票多次：[7,1,5,3,6,4]→7、[1,2,3,4,5]→4 → 74`→**74**；P4 `最长递增子序列 [10,9,2,5,3,7,101,18] → 长 4、8 元素 → 48`→**48**；P5 `零钱兑换 coins[1,2,5] amount 11 → 3 枚、11 → 41`→**41**；P6 `零钱组合数 coins[1,2,5] amount 5 → 4 种、5 → 45`→**45**；P7 `LCS：abcde/ace→3、abc/def→0 → 30`→**30**；P8 `01 背包 weights[1,3,4,5] values[1,4,5,7] cap7 → 最优 9、cap 7 → 97`→**97**；P9 `三角形最小路径和 [[2],[3,4],[6,5,7],[4,1,8,3]] → 11、4 层 → 114`→**114**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r36_dynamic_programming_iii_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r36/P1_house_robber.man", 124),
        ("b20r36/P2_stock_once.man", 50),
        ("b20r36/P3_stock_multi.man", 74),
        ("b20r36/P4_lis.man", 48),
        ("b20r36/P5_coin_change_min.man", 41),
        ("b20r36/P6_coin_combinations.man", 45),
        ("b20r36/P7_lcs.man", 30),
        ("b20r36/P8_knapsack01.man", 97),
        ("b20r36/P9_triangle_min_path.man", 114),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：动态规划 III运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH241_DYNAMIC_PROGRAMMING_III cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R37（B20 第三十七轮；GAP-25/GL-11j 错编译检测体系化（批 242；综合大程序 III：库存与订单（库存扣减/订单金额税/低库存/销量排行/退货回补/加权平均成本/订单状态机/阶梯折扣/日销汇总） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r37；exit code=返回值低 8 位）：
/// S1 `库存扣减 [10,5,3]−[4,5,2]→[6,0,1]：余量和 7、缺货 1 种 → 71`→**71**；S2 `订单金额 [12,30,8]×[2,1,5]=94、税 8% 取整 7 → 101`→**101**；S3 `低库存（阈值 5）[10,5,3,8,0] → 2 种、5 种 → 25`→**25**；S4 `销量排行 [30,45,20,45] → 最大 45、首个下标 1 → 451%256=195`→**195**；S5 `退货回补：库存 [8,2,5]−售[3,2,1]=[5,0,4]，退首项 1 → [6,0,4] 和 10、3 种 → 103`→**103**；S6 `加权平均成本 (10×5+20×8)/30=7、30 件 → 100`→**100**；S7 `订单状态机 4 状态：6 转换中合法 3（0→1,1→2,2→3）、非法 3 → 33`→**33**；S8 `阶梯折扣 [80,150,300,600] → 80+142+270+510=1002 → %256=234`→**234**；S9 `日销 [120,80,200,150] → 最大 200（下标 2）→ 200*10+2=2002%256=210`→**210**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r37_inventory_order_system_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r37/S1_stock_deduct.man", 71),
        ("b20r37/S2_order_total.man", 101),
        ("b20r37/S3_low_stock.man", 25),
        ("b20r37/S4_top_seller.man", 195),
        ("b20r37/S5_return_restock.man", 103),
        ("b20r37/S6_weighted_avg_cost.man", 100),
        ("b20r37/S7_order_state_machine.man", 33),
        ("b20r37/S8_tiered_discount.man", 234),
        ("b20r37/S9_daily_sales.man", 210),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：综合大程序 III：库存与订单运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH242_INVENTORY_ORDER_SYSTEM cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R38（B20 第三十八轮；GAP-25/GL-11j 错编译检测体系化（批 243；综合大程序 IV：银行账本（存取余额/转账/手续费下限/利息结息/透支保护/交易统计/对账/最高余额/分账户利息） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r38；exit code=返回值低 8 位）：
/// B1 `余额 1000 +存 500 −取 200 → 1300 → %256=20`→**20**；B2 `转账 300：A 1000→700、B 500→800 → 700*10+800=7800%256=120`→**120**；B3 `取 200 手续费 2%→4 但下限 5 → 余额 1000−200−5=795 → %256=27`→**27**；B4 `结息：1000×2%=20 → 余额 1020 → %256=252`→**252**；B5 `透支保护：余额 1000 依次取 600/500/200 → 成功 2、拒绝 1 → 21`→**21**；B6 `交易统计：存 200+300+100、取 150+50 → 净 400、5 笔 → %256=144`→**144**；B7 `对账 expected [100,200,300] vs actual [100,250,300]：1 笔不符、差 50 → 150`→**150**；B8 `最高余额：1000 +100 −50 +200 −80 → 峰值 1250 → %256=226`→**226**；B9 `分账户利息：1000×1% + 2000×2% + 3000×3% = 10+40+90=140`→**140**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r38_bank_ledger_system_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r38/B1_deposit_withdraw.man", 20),
        ("b20r38/B2_transfer.man", 120),
        ("b20r38/B3_withdraw_fee.man", 27),
        ("b20r38/B4_interest.man", 252),
        ("b20r38/B5_overdraft_guard.man", 21),
        ("b20r38/B6_tx_stats.man", 144),
        ("b20r38/B7_reconcile.man", 150),
        ("b20r38/B8_peak_balance.man", 226),
        ("b20r38/B9_account_interests.man", 140),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：综合大程序 IV：银行账本运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH243_BANK_LEDGER_SYSTEM cases={} opt_levels=4",
        cases.len()
    );
}

/// B20-R39（B20 第三十九轮；GAP-25/GL-11j 错编译检测体系化（批 244；综合算法挑战（成绩统计/接雨水/合并区间/约瑟夫环/螺旋矩阵/区间最大重叠/灯泡开关/最长有效括号/矩阵置零） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b20r39；exit code=返回值低 8 位）：
/// T1 `成绩 [88,92,75,92,60]：均分 81、最高 92、及格 5 人 → 902%256=134`→**134**；T2 `接雨水 [0,1,0,2,1,0,1,3,2,1,2,1] → 6、12 元素 → 72`→**72**；T3 `合并区间 [[1,3],[2,6],[8,10],[15,18]] → 3 段、总长 10 → 40`→**40**；T4 `约瑟夫环 n=7、k=3 → 幸存者下标 3（0-based）→ 37`→**37**；T5 `螺旋遍历 [[1,2,3],[4,5,6],[7,8,9]] → [1,2,3,6,9,8,7,4,5]：第 5 个 9、和 45 → 135`→**135**；T6 `区间最大重叠 [[0,30],[5,10],[15,20]] → 峰值 2、3 段 → 23`→**23**；T7 `灯泡开关 n=10 → 亮灯 = 完美平方数 3 个 → 3*10+10=40`→**40**；T8 `最长有效括号："(()"→2、")()())"→4 → 24`→**24**；T9 `矩阵置零 [[1,1,1],[1,0,1],[1,1,1]] → 中心置零后 5 个 0、3×3 → 59`→**59**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B20 非 B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b20_r39_composite_algorithm_challenges_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b20r39/T1_score_stats.man", 134),
        ("b20r39/T2_trapping_rain.man", 72),
        ("b20r39/T3_merge_intervals.man", 40),
        ("b20r39/T4_josephus.man", 37),
        ("b20r39/T5_spiral_matrix.man", 135),
        ("b20r39/T6_max_overlap.man", 23),
        ("b20r39/T7_bulb_switch.man", 40),
        ("b20r39/T8_longest_valid_parens.man", 24),
        ("b20r39/T9_set_matrix_zero.man", 59),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：综合算法挑战运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B20_BATCH244_COMPOSITE_ALGORITHM_CHALLENGES cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R1（B21 第一轮；GAP-25/GL-11j 错编译检测体系化（批 245；高斯消元与线性方程组 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r1；exit code=返回值低 8 位）：
/// T1 `2×2 消元 2x+y=8、x+2y=7 → x=3,y=2 → 32`→**32**；T2 `3×3 消元 [2,1,1|7;1,3,2|13;1,1,1|6] → x=1,y=2,z=3 → 123`→**123**；T3 `零主元换行 3×3 [0,1,2|7;1,0,3|11;4,2,0|10] → x=2,y=1,z=3 → 213`→**213**；T4 `3×3 [[3,2,1],[1,2,3],[2,1,3]]：行列式 12、迹 8 → 12*10+8=128`→**128**；T5 `3×4 秩 [[1,2,3,4],[2,4,6,8],[1,0,1,2]]：row2=2*row1 → 秩 2 → 2*10+4=24`→**24**；T6 `无解判定：x+y=3,x−y=1 → x=2,y=1；x+y=2,2x+2y=5 → 无解 → 21*10+1=211`→**211**；T7 `上三角 [2,1,3|17;0,4,1|14;0,0,2|4] 回代 → x=4,y=3,z=2 → 432%256=176`→**176**；T8 `矩阵乘向量 [[2,1,3],[1,0,2],[4,1,0]]×[1,2,3] → [13,7,6] → 1376%256=96`→**96**；T9 `2×2 [[2,1],[7,4]] 高斯-约当求逆 → [[4,−1],[−7,2]]（A·A⁻¹=I）→ 4*10+2=42`→**42**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r1_gaussian_elimination_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r1/T1_two_by_two.man", 32),
        ("b21r1/T2_three_by_three.man", 123),
        ("b21r1/T3_pivot_swap.man", 213),
        ("b21r1/T4_determinant_trace.man", 128),
        ("b21r1/T5_matrix_rank.man", 24),
        ("b21r1/T6_inconsistent_system.man", 211),
        ("b21r1/T7_back_substitution.man", 176),
        ("b21r1/T8_matrix_vector.man", 96),
        ("b21r1/T9_gauss_jordan_inverse.man", 42),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：高斯消元与线性方程组运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH245_GAUSSIAN_ELIMINATION cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R2（B21 第二轮；GAP-25/GL-11j 错编译检测体系化（批 246；正则表达式与通配符匹配 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r2；exit code=返回值低 8 位）：
/// T1 `通配 '*' DP：a*b 对 aaab → 匹配 → 10+4=14`→**14**；T2 `单字符 '?'：a?c 对 abc→匹配、ac→长度不符 → 1*10+3=13`→**13**；T3 `字符类 [abc]d 对 ad、bd、ed → 命中 2/3 → 2*100+3=203`→**203**；T4 `正则 '.'/'*'：a.*c 对 abbbc→1、abbb→0 → 1*10+5=15`→**15**；T5 `锚点 ^/$：^ab 对 abc、ab$ 对 cab → 2 命中 → 2*10+3=23`→**23**；T6 `大小写忽略 he*lo 对 HELLO→1、hello!→0 → 1*10+0*100+2=12`→**12**；T7 `多模式计数 a?c、*b*、x × abc、xbc → 3 命中 → 3*10+2=32`→**32**；T8 `转义字面 \*：a\*b 对 a*b→1、aab→0、aaab→0 → 1*10+3=13`→**13**；T9 `子串通配 b*c 在 abbc 的起点 → i=1、2 命中 → 2*10+4=24`→**24**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r2_regex_wildcard_matching_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r2/T1_wildcard_star_dp.man", 14),
        ("b21r2/T2_single_char_question.man", 13),
        ("b21r2/T3_char_class.man", 203),
        ("b21r2/T4_dot_star_regex.man", 15),
        ("b21r2/T5_anchors_start_end.man", 23),
        ("b21r2/T6_case_insensitive.man", 12),
        ("b21r2/T7_multi_pattern_count.man", 32),
        ("b21r2/T8_escaped_literal.man", 13),
        ("b21r2/T9_substring_wildcard.man", 24),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：正则表达式与通配符匹配运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH246_REGEX_WILDCARD_MATCHING cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R3（B21 第三轮；GAP-25/GL-11j 错编译检测体系化（批 247；扑克牌型判定 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r3；exit code=返回值低 8 位）：
/// T1 `高牌手：点数 [0,2,4,6,8] 互异 → 对子数 0、distinct 5 → 0*10+5=5`→**5**；T2 `一对：点数 [0,2,4,6,6] → 对子组 1、distinct 4 → 1*10+4=14`→**14**；T3 `两对：点数 [0,0,3,3,8] → 对子组 2、distinct 3 → 2*10+3=23`→**23**；T4 `三条：点数 [0,0,0,2,5] → 三条 1 组、对子 0 → 1*10+0=10`→**10**；T5 `顺子窗口：点数 [0,1,2,3,4] → 顺子 1、最高 4 → 1*10+4=14`→**14**；T6 `同花：4 手中 2 手全同花色 → 2*10+4=24`→**24**；T7 `葫芦：3 手中 [0,0,0,2,2] 为葫芦 → 1 组 → 1*10+3=13`→**13**；T8 `四条：2 手中 [0,0,0,0,5] 为四条 → 1 组 → 1*10+2=12`→**12**；T9 `同花顺：3 手中仅同花 0–4 为同花顺 → 1 组 → 1*100+3=103`→**103**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r3_poker_hand_evaluation_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r3/T1_high_card_no_pair.man", 5),
        ("b21r3/T2_one_pair.man", 14),
        ("b21r3/T3_two_pair.man", 23),
        ("b21r3/T4_three_of_a_kind.man", 10),
        ("b21r3/T5_straight_window.man", 14),
        ("b21r3/T6_flush.man", 24),
        ("b21r3/T7_full_house.man", 13),
        ("b21r3/T8_four_of_a_kind.man", 12),
        ("b21r3/T9_straight_flush.man", 103),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：扑克牌型判定运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH247_POKER_HAND_EVALUATION cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R4（B21 第四轮；GAP-25/GL-11j 错编译检测体系化（批 248；霍夫曼编码 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r4；exit code=返回值低 8 位）：
/// T1 `频次统计 abracadabra：distinct 5、总 11 → 5*10+11=61`→**61**；T2 `合并代价：权重 [2,3,5,7,9] → 5+10+16+26=57`→**57**；T3 `WPL=Σw·l：w=[5,2,7,3,9]、l=[2,3,3,4,4] → 10+6+21+12+36=85`→**85**；T4 `定制前缀码位长：a=0、b=10、r=110、c=1110、d=1111 → abracadabra 共 23 位`→**23**；T5 `前缀码位流解码：0|10|110|0|1110|0|1111|0|10|110|0 → 11 符号、校验 1 → 11*10+1=111`→**111**；T6 `压缩节省：11 字符×8 位=88、编码 23 位 → 88−23=65`→**65**；T7 `等权合并：4 个 4 → 代价 32；5 个 1 → 代价 12 → 32*10+12=332 → 332%256=76`→**76**；T8 `最小堆 push 5,2,7,3,9 → pop 2、3 → push 1 → pop 1、5 → 2315%256=11`→**11**；T9 `定长 2 位码解码 hello（h=00,e=01,l=10,o=11）→ 104+101+108+108+111=532 → 532%256=20`→**20**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r4_huffman_coding_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r4/T1_char_frequencies.man", 61),
        ("b21r4/T2_merge_cost.man", 57),
        ("b21r4/T3_weighted_path_length.man", 85),
        ("b21r4/T4_code_length_sum.man", 23),
        ("b21r4/T5_decode_prefix_bits.man", 111),
        ("b21r4/T6_bit_savings.man", 65),
        ("b21r4/T7_equal_weight_merge.man", 76),
        ("b21r4/T8_min_heap_ops.man", 11),
        ("b21r4/T9_fixed_code_decode.man", 20),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：霍夫曼编码运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH248_HUFFMAN_CODING cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R5（B21 第五轮；GAP-25/GL-11j 错编译检测体系化（批 249；LRU 缓存模拟 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r5；exit code=返回值低 8 位）：
/// T1 `容量 2：put(1,10)、put(2,20)、get(1)→10、put(3,30) 淘汰 2、get(2)→−1、get(3)→30 → 命中 2、缺失 1、淘汰 1 → 211`→**211**；T2 `更新已有键不新增：put(1,10)、put(2,20)、put(1,11)、get(1)→11、get(2)→20 → 命中 2、和 31 → (31*10+2)%256=56`→**56**；T3 `LRU 顺序：cap 3，put 1/2/3、get(1) 后 put(4) 淘汰 2；get(3)→3、get(4)→4 → 命中 3、缺失 1、淘汰 1 → 311%256=55`→**55**；T4 `命中/缺失统计：cap 2，get(1)、get(2) 命中；get(3) 缺失后 put(3) 淘汰 1；get(1) 缺失 → 命中 2、缺失 2 → 22`→**22**；T5 `容量 1：put(1,5)、get(1)→5、put(2,6) 淘汰 1、get(1)→−1、get(2)→6 → 和 10、淘汰 1 → 10*10+1=101`→**101**；T6 `LeetCode 146 示例：cap 2，get 序列 [1,−1,−1,3,4] → 命中 3、缺失 2 → 3*10+2=32`→**32**；T7 `连续填满淘汰：cap 2 连续 put 5 个不同键 → 淘汰 3；get(5) 命中、get(1) 缺失 → 淘汰 3、命中 1 → 3*10+1=31`→**31**；T8 `cap 3 混合：命中 3、缺失 2、淘汰 2 → 3*100+2*10+2=322 → 322%256=66`→**66**；T9 `重复 get 刷新近期度：cap 2，get(1)、get(1)、get(2) 后 put(3) 淘汰 1；get(1)→−1、get(2)→2 → 命中 4、缺失 1 → 4*10+1=41`→**41**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r5_lru_cache_simulation_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r5/T1_basic_evict.man", 211),
        ("b21r5/T2_update_existing.man", 56),
        ("b21r5/T3_lru_order.man", 55),
        ("b21r5/T4_hit_rate_stats.man", 22),
        ("b21r5/T5_capacity_one.man", 101),
        ("b21r5/T6_leetcode_example.man", 32),
        ("b21r5/T7_fill_evictions.man", 31),
        ("b21r5/T8_eviction_and_hits.man", 66),
        ("b21r5/T9_repeated_get_recency.man", 41),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：LRU 缓存模拟运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH249_LRU_CACHE_SIMULATION cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R6（B21 第六轮；GAP-25/GL-11j 错编译检测体系化（批 250；数独与拉丁方 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r6；exit code=返回值低 8 位）：
/// T1 `行校验：合法 4×4 数独 4 行各为 1..4 → 行合法数 4 → 4*10+4=44`→**44**；T2 `列校验：合法盘 4 列各为 1..4 → 列合法数 4 → 4*10+3=43`→**43**；T3 `2×2 宫校验：合法盘 4 宫各为 1..4 → 宫合法数 4 → 4*10+2=42`→**42**；T4 `全盘合法：行 4/列 4/宫 4 → all_ok 1 → 1*10+1=11`→**11**；T5 `破坏一行：grid[0]=3 → 行 0/列 0/宫 0 冲突，其余 3 行合法 → 3*10+3=33`→**33**；T6 `拉丁方≠数独：行 4/列 4 合法但 4 宫全冲突 → latin 1、sudoku 0 → 10`→**10**；T7 `候选数：谜题 (0,1) 行缺 {2,4}、列缺 {1,2}、宫缺 {2,3} → 候选 {2} → 1*10+2=12`→**12**；T8 `空白 8 格、候选总数 8（每格唯一候选）→ 8*10+8=88`→**88**；T9 `回溯求解 4×4 数独：8 空位 → 唯一解，解后全盘合法 → 8*10+1=81`→**81**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r6_sudoku_latin_square_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r6/T1_row_check.man", 44),
        ("b21r6/T2_column_check.man", 43),
        ("b21r6/T3_box_check.man", 42),
        ("b21r6/T4_full_valid.man", 11),
        ("b21r6/T5_invalid_rows.man", 33),
        ("b21r6/T6_latin_vs_sudoku.man", 10),
        ("b21r6/T7_candidate_single.man", 12),
        ("b21r6/T8_candidate_totals.man", 88),
        ("b21r6/T9_backtrack_solve.man", 81),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数独与拉丁方运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH250_SUDOKU_LATIN_SQUARE cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R7（B21 第七轮；GAP-25/GL-11j 错编译检测体系化（批 251；多模式匹配与前缀函数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r7；exit code=返回值低 8 位）：
/// T1 `KMP 前缀函数：ababaca → pi=[0,0,1,2,3,0,1] → pi[4]*10+pi[6]=31`→**31**；T2 `KMP 搜索：abababacaba 中 aba 重叠出现 4 次 → 4*10+4=44`→**44**；T3 `多模式计数 he/she/his/hers × ushers → he@2、she@1、hers@2 → 3 命中 → 3*10+4=34`→**34**；T4 `首末位置：bc/cd/de 在 abcde → first 1、last 3、count 3 → 1*100+3*10+3=133`→**133**；T5 `重叠计数：aaaaa 中 aa 重叠出现 4 次 → 4*10+4=44`→**44**；T6 `最长匹配：a/abc/bcde 对 abcde → 最长 4、命中模式 3 → 4*10+3=43`→**43**；T7 `去重模式：ab、ab、abc、b 对 abc → distinct 3、raw 4 → 3*10+4=34`→**34**；T8 `无匹配：xy/zz/qq 对 abcabc → 命中 0 → 0*10+6=6`→**6**；T9 `命中×位置：ab/ba/aba 对 ababa → 总 6 次、起点和 8 → 6*10+8=68`→**68**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r7_multi_pattern_matching_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r7/T1_prefix_function.man", 31),
        ("b21r7/T2_kmp_count.man", 44),
        ("b21r7/T3_multi_pattern_count.man", 34),
        ("b21r7/T4_first_last_position.man", 133),
        ("b21r7/T5_overlap_count.man", 44),
        ("b21r7/T6_longest_match.man", 43),
        ("b21r7/T7_dedupe_patterns.man", 34),
        ("b21r7/T8_no_match.man", 6),
        ("b21r7/T9_weighted_positions.man", 68),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：多模式匹配与前缀函数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH251_MULTI_PATTERN_MATCHING cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R8（B21 第八轮；GAP-25/GL-11j 错编译检测体系化（批 252；最大流与二分图匹配 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r8；exit code=返回值低 8 位）：
/// T1 `Edmonds-Karp 最大流：4 节点网（0→1:3、0→2:2、1→2:1、1→3:2、2→3:3）→ 5`→**5**；T2 `二分图最大匹配（流归约）：L0{R0,R1}、L1{R0}、L2{R1,R2} → 3`→**3**；T3 `最小割：net4 最大流 5、残量可达集割容量 5（max-flow=min-cut）→ 5*10+5=55`→**55**；T4 `增广路计数：net4 用 BFS 增广 3 次（2、2、1）得流 5 → 3*10+5=35`→**35**；T5 `二分图匹配（流归约）：L0{R0}、L1{R0,R1}、L2{R1} → 2 → 2*10+3=23`→**23**；T6 `5 节点网最大流：0→1:10、0→2:10、1→2:2、1→3:4、2→3:9、2→4:8、3→4:6 → 14`→**14**；T7 `最小割边数：net4 最小割 {0}|{1,2,3} 为 0→1、0→2 两条边，容量和 5 → 2*10+5=25`→**25**；T8 `无通路：0→1:5，无 1→2 边 → 最大流 0、增广 0 次 → 0`→**0**；T9 `残量网络：net4 最大流后从 0 可达集 {0}（1 个），t 不可达 → reach_cnt=11、流 5 → 11*10+5=115`→**115**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r8_max_flow_bipartite_matching_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r8/T1_edmonds_karp_flow.man", 5),
        ("b21r8/T2_bipartite_matching.man", 3),
        ("b21r8/T3_min_cut_value.man", 55),
        ("b21r8/T4_augment_path_count.man", 35),
        ("b21r8/T5_matching_two.man", 23),
        ("b21r8/T6_five_node_flow.man", 14),
        ("b21r8/T7_min_cut_edges.man", 25),
        ("b21r8/T8_no_path_flow.man", 0),
        ("b21r8/T9_residual_reachability.man", 115),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：最大流与二分图匹配运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH252_MAX_FLOW_BIPARTITE_MATCHING cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R9（B21 第九轮；GAP-25/GL-11j 错编译检测体系化（批 253；IPv4 地址与 CIDR 计算 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r9；exit code=返回值低 8 位）：
/// T1 `解析 192.168.1.10 → 各段和 192+168+1+10=371 → 371%256=115`→**115**；T2 `合法性：192.168.1.10 合法、256.1.1.1 非法、1.2.3 非法、10.0.0.1 合法 → 2 → 2*10+4=24`→**24**；T3 `前缀 /24 → 掩码 255.255.255.0（首段 255）→ 24*10+255=495 → 495%256=239`→**239**；T4 `网络号：192.168.1.10/24 → 192.168.1.0 → 首段 192`→**192**；T5 `广播地址：192.168.1.10/24 → 192.168.1.255 → 末段 255`→**255**；T6 `同子网判定 3 对：192.168.1.10/200 /24→1；192.168.1.10/192.168.2.10 /24→0；10.0.0.1/10.0.0.2 /8→1 → 2*10+3=23`→**23**；T7 `主机数：/24 → 2^8−2=254；/30 → 2^2−2=2 → 254*10+2=2542 → 2542%256=238`→**238**；T8 `范围判定：192.168.1.130 在 /25→0、在 /24→1；10.1.2.3 在 10.1.0.0/16→1 → 2*10+3=23`→**23**；T9 `八位组校验和：10.20.30.40 → 10+20+30+40=100`→**100**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r9_ipv4_cidr_networking_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r9/T1_parse_ipv4.man", 115),
        ("b21r9/T2_valid_ipv4_count.man", 24),
        ("b21r9/T3_prefix_mask.man", 239),
        ("b21r9/T4_network_address.man", 192),
        ("b21r9/T5_broadcast_address.man", 255),
        ("b21r9/T6_same_subnet.man", 23),
        ("b21r9/T7_host_count.man", 238),
        ("b21r9/T8_ip_in_cidr.man", 23),
        ("b21r9/T9_octet_sum_checksum.man", 100),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：IPv4 地址与 CIDR 计算运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH253_IPV4_CIDR_NETWORKING cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R10（B21 第十轮；GAP-25/GL-11j 错编译检测体系化（批 254；协议帧解析与状态机 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r10；exit code=返回值低 8 位）：
/// T1 `载荷校验和：字节 [1,2,3,4] 和 10 mod 256 → 10`→**10**；T2 `合法帧 [AA,3,10,20,30,60]：len 3、sum 60=chk → valid 1、payload 和 60 → 1*100+60=160`→**160**；T3 `坏校验帧 [AA,1,9,10]：sum 9≠chk 10 → valid 0、bad 1 → 1`→**1**；T4 `流 22 字节 4 帧（3 好 1 坏）→ valid 3、bad 1 → 3*10+1=31`→**31**；T5 `状态机转移：4 帧各 4 次（IDLE→LEN→PAYLOAD→CHK→IDLE）→ 16`→**16**；T6 `载荷统计：合法帧 payload 字节 9、和 81 → 81*10+9=819 → 819%256=51`→**51**；T7 `垃圾字节重同步 [0,99,AA,2,5,6,11]：IDLE 跳过 0/99 后收 1 帧 → valid 1、和 11 → 111`→**111**；T8 `截断帧 [AA,3,10,20]：停在 payload、valid 0；状态转移 2（IDLE→LEN→PAYLOAD）→ 2`→**2**；T9 `综合：valid 3、bad 1、payload 和 81 → 3*100+1*10+(81%10)=311 → 311%256=55`→**55**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r10_protocol_frame_state_machine_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r10/T1_payload_checksum.man", 10),
        ("b21r10/T2_valid_single_frame.man", 160),
        ("b21r10/T3_bad_checksum_frame.man", 1),
        ("b21r10/T4_count_valid_frames.man", 31),
        ("b21r10/T5_state_transitions.man", 16),
        ("b21r10/T6_payload_bytes_and_sum.man", 51),
        ("b21r10/T7_junk_resync.man", 111),
        ("b21r10/T8_truncated_frame.man", 2),
        ("b21r10/T9_stream_summary.man", 55),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：协议帧解析与状态机运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH254_PROTOCOL_FRAME_STATE_MACHINE cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R11（B21 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 255；模板引擎与占位符渲染 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r11；exit code=返回值低 8 位）：
/// T1 `单占位符：Hello {{name}}! → Hello Man!（10）→ 10*10+1=101`→**101**；T2 `多占位符：{{a}}-{{b}}-{{a}} → x-yz-x（6）、替换 3 次 → 3*10+6=36`→**36**；T3 `相邻占位符：{{a}}{{b}}{{c}} → ABCD（4）、替换 3 次 → 3*10+4=34`→**34**；T4 `upper 过滤器：{{name|upper}}! 对 man → MAN!（4）、替换 1 次 → 4*10+1=41`→**41**；T5 `len 过滤器：{{name|len}} 对 hello → 5（1 字符）、替换 1 次 → 1*10+1=11`→**11**；T6 `字面花括号：set {x} and {{a}} → set {x} and V（13）、替换 1 次 → 13*10+1=131`→**131**；T7 `缺失占位符保留原文：→ 1+{{missing}}=2（15）、缺失 1 → 15*10+1=151`→**151**；T8 `过滤器组合：{{name|upper}}-{{name|len}} 对 man → MAN-3（5）、替换 2 次 → 5*10+2=52`→**52**；T9 `综合模板：Hi man, you have 5 chars in MAN.（32）、替换 3 次 → 32*10+3=323 → 323%256=67`→**67**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r11_template_engine_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r11/T1_single_placeholder.man", 101),
        ("b21r11/T2_multiple_placeholders.man", 36),
        ("b21r11/T3_adjacent_placeholders.man", 34),
        ("b21r11/T4_filter_upper.man", 41),
        ("b21r11/T5_filter_len.man", 11),
        ("b21r11/T6_literal_braces.man", 131),
        ("b21r11/T7_missing_literal.man", 151),
        ("b21r11/T8_filter_chain.man", 52),
        ("b21r11/T9_comprehensive.man", 67),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：模板引擎与占位符渲染运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH255_TEMPLATE_ENGINE cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R12（B21 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 256；电子表格公式求值 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r12；exit code=返回值低 8 位）：
/// T1 `字面与加法：A1=10、A2=20、A3=A1+A2 → 30`→**30**；T2 `SUM 范围：A1..A4=1,2,3,4、A5=SUM(A1:A4) → 10`→**10**；T3 `AVERAGE 范围：10,20,30 → 60/3=20`→**20**；T4 `依赖链：A1=2、A2=3、A3=A1*A2=6、A4=A3+A1=8、A5=A4*A3=48 → 48`→**48**；T5 `循环引用：A1=A2+1、A2=A1+1 → 未解析 2 格、eval(A1)=−1 → 2*10+(−1+1)=20`→**20**；T6 `MAX/MIN 范围：4,9,2,7,5 → MAX=9、MIN=2 → 9*10+2=92`→**92**；T7 `减法为负：A1=5、A2=9、A3=A1−A2=−4 → (−4+256)%256=252`→**252**；T8 `公式字符串 A1+A2+A3：cells=[10,20,30] → 60`→**60**；T9 `公式字符串 A1+A2*3：cells=[10,20,30] → 10+60=70（先乘后加）`→**70**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r12_spreadsheet_formula_evaluation_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r12/T1_literal_add.man", 30),
        ("b21r12/T2_sum_range.man", 10),
        ("b21r12/T3_average_range.man", 20),
        ("b21r12/T4_dependency_chain.man", 48),
        ("b21r12/T5_cycle_detection.man", 20),
        ("b21r12/T6_max_min_range.man", 92),
        ("b21r12/T7_subtract_negative.man", 252),
        ("b21r12/T8_formula_string_sum.man", 60),
        ("b21r12/T9_formula_precedence.man", 70),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：电子表格公式求值运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH256_SPREADSHEET_FORMULA_EVALUATION cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R13（B21 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 257；任务调度与优先级队列 II 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r13；exit code=返回值低 8 位）：
/// T1 `FCFS 等待和：arr=[0,0,0]、burst=[5,3,2] → 完成 5,8,10 → 等待 0+5+8=13`→**13**；T2 `FCFS 周转和：arr=[0,1,2]、burst=[3,2,4] → 完成 3,5,9 → 周转 3+4+7=14`→**14**；T3 `RR q=2：burst=[5,4,2]（arr=0）→ 完成 11,10,6 → 等待和 6+6+4=16、makespan 11 → 171`→**171**；T4 `非抢占优先级：burst=[4,3,2]、prio=[1,3,2] → 顺序 1,2,0 → 等待 0+3+5=8`→**8**；T5 `EDF：burst=[2,2,2]、deadline=[3,5,6] → 完成 2,4,6 全 ≤ deadline → 按时 3`→**3**；T6 `EDF 逾期：burst=[2,2,2]、deadline=[2,3,4] → 完成 2,4,6 → 逾期 2 个 → 2`→**2**；T7 `优先级+空闲：arr=[0,2,5]、burst=[2,2,2] → 完成 2,4,7；空闲 4–5 为 1、makespan 7 → 17`→**17**；T8 `吞吐量：FCFS burst=[2,3,1,4]（arr=0），T=6 → 完成 2,5,6,10 → 6 前完成 3 个 → 3`→**3**；T9 `SRTF：arr=[0,1,2]、burst=[6,4,2] → 完成 12,7,4 → 等待 6+2+0=8、makespan 12 → 92`→**92**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r13_task_scheduling_priority_queue_ii_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r13/T1_fcfs_wait_sum.man", 13),
        ("b21r13/T2_fcfs_turnaround.man", 14),
        ("b21r13/T3_round_robin.man", 171),
        ("b21r13/T4_priority_order.man", 8),
        ("b21r13/T5_edf_all_meet.man", 3),
        ("b21r13/T6_edf_misses.man", 2),
        ("b21r13/T7_priority_idle.man", 17),
        ("b21r13/T8_throughput_by_time.man", 3),
        ("b21r13/T9_srtf_wait_makespan.man", 92),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：任务调度与优先级队列 II运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH257_TASK_SCHEDULING_PRIORITY_QUEUE_II cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R14（B21 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 258；路径规范化与文件系统树 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r14；exit code=返回值低 8 位）：
/// T1 `规范化 /a/b/../c → /a/c：压栈 3 次（a、b、c；b 被 .. 弹出）、长度 4 → 3*10+4=34`→**34**；T2 `规范化 /a/./b/ → /a/b：长度 4、组件 2 → 4*10+2=42`→**42**；T3 `路径深度 /a/b/c → 3 组件、长度 6 → 3*10+6=36`→**36**；T4 `拼接规范化 /home/user + ../docs → /home/docs：压栈 3 次（home、user、docs；user 被弹出）、长度 10 → 3*10+10=40`→**40**；T5 `父目录 /a/b/c → /a/b：长度 4`→**4**；T6 `basename /a/b/file.txt → file.txt：长度 8`→**8**；T7 `扩展名：file.tar.gz→gz(2)、main.man→man(3)、README→0 → 合计 5`→**5**；T8 `cd 序列：/home/user → docs → .. → /tmp → . → /tmp：长度 4`→**4**；T9 `规范化 /a/b/../c → /a/c：字符码和 47+97+47+99=290 → 290%256=34`→**34**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r14_path_normalization_fs_tree_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r14/T1_parent_escape.man", 34),
        ("b21r14/T2_dot_and_slash.man", 42),
        ("b21r14/T3_path_depth.man", 36),
        ("b21r14/T4_join_and_normalize.man", 40),
        ("b21r14/T5_parent_dir.man", 4),
        ("b21r14/T6_basename_length.man", 8),
        ("b21r14/T7_extension_lengths.man", 5),
        ("b21r14/T8_cd_sequence.man", 4),
        ("b21r14/T9_normalized_checksum.man", 34),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：路径规范化与文件系统树运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH258_PATH_NORMALIZATION_FS_TREE cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R15（B21 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 259；URL 解析与查询串 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r15；exit code=返回值低 8 位）：
/// T1 `scheme 长度：https://example.com/x → 读到 : 前 5 字符 → 5`→**5**；T2 `查询参数数：a=1&b=2&c=3 → & 2 个 +1 → 3`→**3**；T3 `取参数 b：a=1&b=2&c=3 中 b= 后一位 → 2`→**2**；T4 `百分号解码：%41%42%43 → 65+66+67=198`→**198**；T5 `默认端口：http→80、https→443 → (80+443)%256=11`→**11**；T6 `路径段数：/a/b/c → 3`→**3**；T7 `端口解析：example.com:8080 → 8080 → 8080%256=144`→**144**；T8 `scheme 合法性：http://a、https://b 合法，ftp://c 非法 → 2`→**2**；T9 `查询串校验和：x=1&y=2 字符码和 %256 → 244`→**244**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r15_url_parsing_query_string_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r15/T1_scheme_length.man", 5),
        ("b21r15/T2_query_param_count.man", 3),
        ("b21r15/T3_query_get.man", 2),
        ("b21r15/T4_percent_decode.man", 198),
        ("b21r15/T5_default_ports.man", 11),
        ("b21r15/T6_path_segments.man", 3),
        ("b21r15/T7_port_parse.man", 144),
        ("b21r15/T8_scheme_valid_count.man", 2),
        ("b21r15/T9_query_checksum.man", 244),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：URL 解析与查询串运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH259_URL_PARSING_QUERY_STRING cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R16（B21 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 260；逻辑电路与加法器仿真 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r16；exit code=返回值低 8 位）：
/// T1 半加器→**1**；T2 全加器→**11**；T3 4 位行波 9+7→**100**；T4 mux4→**30**；T5 门网络→**101**；
/// T6 ALU 操作码和→**50**；T7 奇偶→**101**；T8 比较器→**7**；T9 6 位行波 40+20→**60**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r16_logic_circuits_adders_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r16/T1_half_adder.man", 1),
        ("b21r16/T2_full_adder.man", 11),
        ("b21r16/T3_ripple4.man", 100),
        ("b21r16/T4_mux4.man", 30),
        ("b21r16/T5_gate_network.man", 101),
        ("b21r16/T6_alu_opcode.man", 50),
        ("b21r16/T7_parity.man", 101),
        ("b21r16/T8_comparator.man", 7),
        ("b21r16/T9_ripple6.man", 60),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：逻辑电路与加法器运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH260_LOGIC_CIRCUITS_ADDERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R17（B21 第十七轮；GAP-25/GL-11j 错编译检测体系化（批 261；古典密码与简单加密 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r17；exit code=返回值低 8 位）：
/// T1 凯撒 +3→**47**；T2 凯撒 -3→**38**；T3 ROT13→**59**；T4 维吉尼亚→**50**；T5 Atbash→**243**；
/// T6 XOR 往返→**3**；T7 字符频次→**5**；T8 反序码和→**38**；T9 加权校验和→**222**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r17_classical_ciphers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r17/T1_caesar_encode.man", 47),
        ("b21r17/T2_caesar_decode.man", 38),
        ("b21r17/T3_rot13.man", 59),
        ("b21r17/T4_vigenere.man", 50),
        ("b21r17/T5_atbash.man", 243),
        ("b21r17/T6_xor_roundtrip.man", 3),
        ("b21r17/T7_char_freq.man", 5),
        ("b21r17/T8_reverse_sum.man", 38),
        ("b21r17/T9_weighted_checksum.man", 222),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：古典密码与简单加密运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH261_CLASSICAL_CIPHERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R18（B21 第十八轮；GAP-25/GL-11j 错编译检测体系化（批 262；图论连通性进阶 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r18；exit code=返回值低 8 位）：
/// T1 SCC 数→**2**；T2 SCC 互达对→**8**；T3 桥数→**2**；T4 割点数→**2**；T5 欧拉路径→**1**；
/// T6 欧拉回路→**10**；T7 二分图→**101**；T8 DAG 最长路→**11**；T9 有向环→**10**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r18_graph_connectivity_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r18/T1_scc_count.man", 2),
        ("b21r18/T2_scc_pairs.man", 8),
        ("b21r18/T3_bridge_count.man", 2),
        ("b21r18/T4_articulation_count.man", 2),
        ("b21r18/T5_euler_path.man", 1),
        ("b21r18/T6_euler_circuit.man", 10),
        ("b21r18/T7_bipartite.man", 101),
        ("b21r18/T8_dag_longest.man", 11),
        ("b21r18/T9_directed_cycle.man", 10),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：图论连通性进阶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH262_GRAPH_CONNECTIVITY cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R19（B21 第十九轮；GAP-25/GL-11j 错编译检测体系化（批 263；复数运算 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r19；exit code=返回值低 8 位）：
/// T1 加法→**46**；T2 减法→**34**；T3 平方→**34**；T4 范数→**25**；T5 除法→**50**；
/// T6 三次幂→**31**；T7 相等→**10**；T8 范数和→**38**；T9 点积和→**36**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r19_complex_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r19/T1_add.man", 46),
        ("b21r19/T2_sub.man", 34),
        ("b21r19/T3_mul_square.man", 34),
        ("b21r19/T4_norm.man", 25),
        ("b21r19/T5_div.man", 50),
        ("b21r19/T6_pow3.man", 31),
        ("b21r19/T7_eq.man", 10),
        ("b21r19/T8_norm_sum.man", 38),
        ("b21r19/T9_dot.man", 36),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：复数运算运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH263_COMPLEX_NUMBERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R20（B21 第二十轮；GAP-25/GL-11j 错编译检测体系化（批 264；摩尔斯电码编码/解码 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r20；exit code=返回值低 8 位）：
/// T1 编码长度→**11**；T2 点数→**6**；T3 划数→**3**；T4 解码字母数→**3**；T5 解码码和→**245**；
/// T6 "A" 编码→**21**；T7 "HELLO" 编码长度→**20**；T8 解码 "HELLO" 字母数→**5**；T9 往返相等→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r20_morse_code_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r20/T1_encode_len.man", 11),
        ("b21r20/T2_dot_count.man", 6),
        ("b21r20/T3_dash_count.man", 3),
        ("b21r20/T4_decode_count.man", 3),
        ("b21r20/T5_decode_sum.man", 245),
        ("b21r20/T6_encode_A.man", 21),
        ("b21r20/T7_encode_hello_len.man", 20),
        ("b21r20/T8_decode_hello_count.man", 5),
        ("b21r20/T9_roundtrip_eq.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：摩尔斯电码运行值应恒为 {want}"
            );
        }
    }
    println!("B21_BATCH264_MORSE_CODE cases={} opt_levels=4", cases.len());
}

/// B21-R21（B21 第二十一轮；GAP-25/GL-11j 错编译检测体系化（批 265；字符串哈希与 Rabin-Karp 子串计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r21；exit code=返回值低 8 位）：
/// T1 hash("abc")%256→**98**；T2 hash 相等→**10**；T3 "ab" in "ababab"→**3**；T4 重叠 "aa"→**3**；T5 空串→**0**；
/// T6 hash 和→**251**；T7 "a" in "banana"→**3**；T8 缺席→**0**；T9 "ll" in "hello"→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r21_rabin_karp_hash_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r21/T1_hash_abc.man", 98),
        ("b21r21/T2_hash_eq.man", 10),
        ("b21r21/T3_count_ab.man", 3),
        ("b21r21/T4_count_overlap.man", 3),
        ("b21r21/T5_hash_empty.man", 0),
        ("b21r21/T6_hash_sum.man", 251),
        ("b21r21/T7_count_single.man", 3),
        ("b21r21/T8_count_absent.man", 0),
        ("b21r21/T9_count_hello.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：字符串哈希与子串计数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH265_RABIN_KARP_HASH cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R22（B21 第二十二轮；GAP-25/GL-11j 错编译检测体系化（批 266；LZ77 令牌流解码 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r22；exit code=返回值低 8 位）：
/// T1 ABABABAB→**12**；T2 run "aaaaa"→**229**；T3 长度→**8**；T4 abc×3→**114**；T5 "aaaaab"→**71**；
/// T6 "xyxy"→**226**；T7 "ABCABCBC"→**17**；T8 8 连 a→**8**；T9 空令牌→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r22_lz77_decode_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r22/T1_decode_abababab.man", 12),
        ("b21r22/T2_decode_run_a.man", 229),
        ("b21r22/T3_decode_len.man", 8),
        ("b21r22/T4_decode_abc.man", 114),
        ("b21r22/T5_decode_aaaaab.man", 71),
        ("b21r22/T6_decode_xyxy.man", 226),
        ("b21r22/T7_decode_mixed.man", 17),
        ("b21r22/T8_decode_overlap.man", 8),
        ("b21r22/T9_decode_empty.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：LZ77 令牌流解码运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH266_LZ77_DECODE cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R23（B21 第二十三轮；GAP-25/GL-11j 错编译检测体系化（批 267；HTML 标签扫描与解析 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r23；exit code=返回值低 8 位）：
/// T1 标签数→**2**；T2 闭合→**1**；T3 属性数→**2**；T4 嵌套深度→**3**；T5 名字长度→**3**；
/// T6 属性值长度→**3**；T7 自闭合斜杠→**2**；T8 文本长度→**5**；T9 标签名长度和→**14**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r23_html_tag_parse_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r23/T1_tag_count.man", 2),
        ("b21r23/T2_close_count.man", 1),
        ("b21r23/T3_attr_count.man", 2),
        ("b21r23/T4_nesting_depth.man", 3),
        ("b21r23/T5_name_len.man", 3),
        ("b21r23/T6_attr_val_len.man", 3),
        ("b21r23/T7_self_close.man", 2),
        ("b21r23/T8_text_len.man", 5),
        ("b21r23/T9_tag_name_sum.man", 14),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：HTML 标签扫描与解析运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH267_HTML_TAG_PARSE cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R24（B21 第二十四轮；GAP-25/GL-11j 错编译检测体系化（批 268；分形与迭代 Mandelbrot/Julia 定点 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r24；exit code=返回值低 8 位）：
/// T1→**10**；T2→**3**；T3→**2**；T4→**5**；T5→**10**；T6→**2**；T7→**20**；T8→**10**；T9→**20**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r24_mandelbrot_julia_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r24/T1_mandel_origin.man", 10),
        ("b21r24/T2_mandel_c1.man", 3),
        ("b21r24/T3_mandel_c2.man", 2),
        ("b21r24/T4_mandel_c_half.man", 5),
        ("b21r24/T5_julia_origin.man", 10),
        ("b21r24/T6_julia_c_half.man", 2),
        ("b21r24/T7_escape_sum.man", 20),
        ("b21r24/T8_mandel_imag.man", 10),
        ("b21r24/T9_max_iter_bound.man", 20),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：分形与迭代运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH268_MANDELBROT_JULIA cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R25（B21 第二十五轮；GAP-25/GL-11j 错编译检测体系化（批 269；行级 diff LCS/编辑脚本/增删/相似度 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r25；exit code=返回值低 8 位）：
/// T1→**3**；T2→**2**；T3→**1**；T4→**1**；T5→**2**；T6→**0**；T7→**3**；T8→**25**；T9→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r25_line_diff_lcs_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r25/T1_lcs_len.man", 3),
        ("b21r25/T2_lcs_len2.man", 2),
        ("b21r25/T3_edit_script.man", 1),
        ("b21r25/T4_added.man", 1),
        ("b21r25/T5_removed.man", 2),
        ("b21r25/T6_identical.man", 0),
        ("b21r25/T7_empty_a.man", 3),
        ("b21r25/T8_similarity.man", 25),
        ("b21r25/T9_lcs_multi.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：行级 diff LCS 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH269_LINE_DIFF_LCS cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R26（B21 第二十六轮；GAP-25/GL-11j 错编译检测体系化（批 270；cron 字段匹配 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r26；exit code=返回值低 8 位）：
/// T1→**1**；T2→**10**；T3→**10**；T4→**10**；T5→**10**；T6→**10**；T7→**4**；T8→**4**；T9→**7**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r26_cron_field_match_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r26/T1_wildcard.man", 1),
        ("b21r26/T2_single.man", 10),
        ("b21r26/T3_range.man", 10),
        ("b21r26/T4_list.man", 10),
        ("b21r26/T5_step_wild.man", 10),
        ("b21r26/T6_range_step.man", 10),
        ("b21r26/T7_count_wild_step.man", 4),
        ("b21r26/T8_count_range_step.man", 4),
        ("b21r26/T9_count_mixed.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：cron 字段匹配运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH270_CRON_FIELD_MATCH cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R27（B21 第二十七轮；GAP-25/GL-11j 错编译检测体系化（批 271；8-puzzle 状态函数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r27；exit code=返回值低 8 位）：
/// T1→**0**；T2→**2**；T3→**2**；T4→**1**；T5→**1**；T6→**0**；T7→**4**；T8→**4**；T9→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r27_eight_puzzle_state_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r27/T1_manhattan_goal.man", 0),
        ("b21r27/T2_manhattan_b.man", 2),
        ("b21r27/T3_manhattan_c.man", 2),
        ("b21r27/T4_inversions_b.man", 1),
        ("b21r27/T5_solvable_d.man", 1),
        ("b21r27/T6_unsolvable_b.man", 0),
        ("b21r27/T7_blank_pos.man", 4),
        ("b21r27/T8_moves_center.man", 4),
        ("b21r27/T9_moves_corner.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：8-puzzle 状态函数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH271_EIGHT_PUZZLE_STATE cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R28（B21 第二十八轮；GAP-25/GL-11j 错编译检测体系化（批 272；2048 滑动合并 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r28；exit code=返回值低 8 位）：
/// T1→**40**；T2→**44**；T3→**88**；T4→**44**；T5→**44**；T6→**44**；T7→**8**；T8→**10**；T9→**48**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r28_2048_slide_merge_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r28/T1_slide_left.man", 40),
        ("b21r28/T2_merge_once.man", 44),
        ("b21r28/T3_no_double.man", 88),
        ("b21r28/T4_slide_right.man", 44),
        ("b21r28/T5_slide_up.man", 44),
        ("b21r28/T6_slide_down.man", 44),
        ("b21r28/T7_score.man", 8),
        ("b21r28/T8_game_over.man", 10),
        ("b21r28/T9_slide_left_cascade.man", 48),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：2048 滑动合并运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH272_2048_SLIDE_MERGE cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R29（B21 第二十九轮；GAP-25/GL-11j 错编译检测体系化（批 273；AVL 旋转与平衡 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r29；exit code=返回值低 8 位）：
/// T1→**3**；T2→**1**；T3→**20**；T4→**30**；T5→**20**；T6→**20**；T7→**0**；T8→**10**；T9→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r29_avl_rotations_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r29/T1_height.man", 3),
        ("b21r29/T2_balance_factor.man", 1),
        ("b21r29/T3_rotate_right.man", 20),
        ("b21r29/T4_rotate_left.man", 30),
        ("b21r29/T5_lr_rotation.man", 20),
        ("b21r29/T6_rl_rotation.man", 20),
        ("b21r29/T7_bf_after_rotate.man", 0),
        ("b21r29/T8_is_balanced.man", 10),
        ("b21r29/T9_height_after_lr.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：AVL 旋转与平衡运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH273_AVL_ROTATIONS cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R30（B21 第三十轮 / 30/40 里程碑；GAP-25/GL-11j 错编译检测体系化（批 274；关键路径 CPM 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r30；exit code=返回值低 8 位）：
/// T1→**5**；T2→**10**；T3→**12**；T4→**4**；T5→**3**；T6→**3**；T7→**3**；T8→**3**；T9→**12**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r30_critical_path_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r30/T1_es_d.man", 5),
        ("b21r30/T2_ef_e.man", 10),
        ("b21r30/T3_duration.man", 12),
        ("b21r30/T4_critical_count.man", 4),
        ("b21r30/T5_slack_b.man", 3),
        ("b21r30/T6_slack_d.man", 3),
        ("b21r30/T7_late_start_c.man", 3),
        ("b21r30/T8_late_finish_a.man", 3),
        ("b21r30/T9_critical_sum.man", 12),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：关键路径 CPM 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH274_CRITICAL_PATH cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R31（B21 第三十一轮；GAP-25/GL-11j 错编译检测体系化（批 275；跳表搜索/层遍历/高度/极值 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r31；exit code=返回值低 8 位）：
/// T1→**1**；T2→**0**；T3→**1**；T4→**8**；T5→**4**；T6→**2**；T7→**3**；T8→**10**；T9→**80**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r31_skip_list_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r31/T1_search_50.man", 1),
        ("b21r31/T2_search_absent_55.man", 0),
        ("b21r31/T3_search_steps_50.man", 1),
        ("b21r31/T4_level0_count.man", 8),
        ("b21r31/T5_level1_count.man", 4),
        ("b21r31/T6_level2_count.man", 2),
        ("b21r31/T7_height.man", 3),
        ("b21r31/T8_search_min.man", 10),
        ("b21r31/T9_search_max.man", 80),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：跳表运行值应恒为 {want}"
            );
        }
    }
    println!("B21_BATCH275_SKIP_LIST cases={} opt_levels=4", cases.len());
}

/// B21-R32（B21 第三十二轮；GAP-25/GL-11j 错编译检测体系化（批 276；图像处理基础 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r32；exit code=返回值低 8 位）：
/// T1→**5**；T2→**50**；T3→**3**；T4→**50**；T5→**40**；T6→**30**；T7→**70**；T8→**245**；T9→**80**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r32_image_ops_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r32/T1_threshold.man", 5),
        ("b21r32/T2_mean.man", 50),
        ("b21r32/T3_mode.man", 3),
        ("b21r32/T4_blur_center.man", 50),
        ("b21r32/T5_laplace_center.man", 40),
        ("b21r32/T6_flip_h.man", 30),
        ("b21r32/T7_rotate90.man", 70),
        ("b21r32/T8_invert.man", 245),
        ("b21r32/T9_max_minus_min.man", 80),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：图像处理基础运行值应恒为 {want}"
            );
        }
    }
    println!("B21_BATCH276_IMAGE_OPS cases={} opt_levels=4", cases.len());
}

/// B21-R33（B21 第三十三轮；GAP-25/GL-11j 错编译检测体系化（批 277；Boyer-Moore 字符串搜索 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r33；exit code=返回值低 8 位）：
/// T1→**3**；T2→**0**；T3→**1**；T4→**2**；T5→**0**；T6→**3**；T7→**0**；T8→**2**；T9→**4**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r33_boyer_moore_search_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r33/T1_found.man", 3),
        ("b21r33/T2_not_found.man", 0),
        ("b21r33/T3_found_start.man", 1),
        ("b21r33/T4_found_end.man", 2),
        ("b21r33/T5_pattern_longer.man", 0),
        ("b21r33/T6_last_occ.man", 3),
        ("b21r33/T7_last_occ_absent.man", 0),
        ("b21r33/T8_count_pattern.man", 2),
        ("b21r33/T9_comparisons.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Boyer-Moore 搜索运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH277_BOYER_MOORE cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R34（B21 第三十四轮；GAP-25/GL-11j 错编译检测体系化（批 278；LFU 缓存淘汰 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r34；exit code=返回值低 8 位）：
/// T1→**1**；T2→**0**；T3→**2**；T4→**3**；T5→**2**；T6→**2**；T7→**2**；T8→**1**；T9→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r34_lfu_cache_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r34/T1_hit.man", 1),
        ("b21r34/T2_miss.man", 0),
        ("b21r34/T3_evict_minfreq.man", 2),
        ("b21r34/T4_evict_order.man", 3),
        ("b21r34/T5_freq_inc.man", 2),
        ("b21r34/T6_tie_break.man", 2),
        ("b21r34/T7_hit_count.man", 2),
        ("b21r34/T8_promote.man", 1),
        ("b21r34/T9_evict_count.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：LFU 缓存淘汰运行值应恒为 {want}"
            );
        }
    }
    println!("B21_BATCH278_LFU_CACHE cases={} opt_levels=4", cases.len());
}

/// B21-R35（B21 第三十五轮；GAP-25/GL-11j 错编译检测体系化（批 279；路由表最长前缀匹配 LPM 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r35；exit code=返回值低 8 位）：
/// T1→**4**；T2→**3**；T3→**2**；T4→**1**；T5→**7**；T6→**5**；T7→**6**；T8→**1**；T9→**6**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r35_lpm_routing_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r35/T1_lpm_10_1_2_3.man", 4),
        ("b21r35/T2_lpm_10_1_9_9.man", 3),
        ("b21r35/T3_lpm_10_9_9_9.man", 2),
        ("b21r35/T4_lpm_default.man", 1),
        ("b21r35/T5_lpm_192_168_1_5.man", 7),
        ("b21r35/T6_lpm_192_168_2_5.man", 5),
        ("b21r35/T7_lpm_172_20_0_1.man", 6),
        ("b21r35/T8_lpm_172_32_0_1.man", 1),
        ("b21r35/T9_lpm_172_31_255_1.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：路由表 LPM 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH279_LPM_ROUTING cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R36（B21 第三十六轮；GAP-25/GL-11j 错编译检测体系化（批 280；一致性哈希 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r36；exit code=返回值低 8 位）：
/// T1→**1**；T2→**1**；T3→**3**；T4→**1**；T5→**3**；T6→**2**；T7→**1**；T8→**3**；T9→**235**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r36_consistent_hash_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r36/T1_key_10.man", 1),
        ("b21r36/T2_key_30.man", 1),
        ("b21r36/T3_key_45.man", 3),
        ("b21r36/T4_key_100.man", 1),
        ("b21r36/T5_key_220.man", 3),
        ("b21r36/T6_key_300.man", 2),
        ("b21r36/T7_key_350.man", 1),
        ("b21r36/T8_hash_abc.man", 3),
        ("b21r36/T9_balance_a.man", 235),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：一致性哈希运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH280_CONSISTENT_HASH cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R37（B21 第三十七轮；GAP-25/GL-11j 错编译检测体系化（批 281；K-means 聚类 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r37；exit code=返回值低 8 位）：
/// T1→**3**；T2→**2**；T3→**11**；T4→**31**；T5→**1**；T6→**2**；T7→**4**；T8→**2**；T9→**11**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r37_kmeans_1d_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r37/T1_assign_c0.man", 3),
        ("b21r37/T2_centroid_c0.man", 2),
        ("b21r37/T3_centroid_c1.man", 11),
        ("b21r37/T4_update_code.man", 31),
        ("b21r37/T5_iters.man", 1),
        ("b21r37/T6_iters_shifted.man", 2),
        ("b21r37/T7_sse.man", 4),
        ("b21r37/T8_final_c0.man", 2),
        ("b21r37/T9_final_c1.man", 11),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：K-means 运行值应恒为 {want}"
            );
        }
    }
    println!("B21_BATCH281_KMEANS_1D cases={} opt_levels=4", cases.len());
}

/// B21-R38（B21 第三十八轮；GAP-25/GL-11j 错编译检测体系化（批 282；LZW 解码 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r38；exit code=返回值低 8 位）：
/// T1→**7**；T2→**202**；T3→**1**；T4→**2**；T5→**5**；T6→**6**；T7→**5**；T8→**116**；T9→**8**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r38_lzw_decode_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r38/T1_abababa_len.man", 7),
        ("b21r38/T2_abababa_sum.man", 202),
        ("b21r38/T3_single_a.man", 1),
        ("b21r38/T4_two_ab.man", 2),
        ("b21r38/T5_a_run_len.man", 5),
        ("b21r38/T6_ababab_len.man", 6),
        ("b21r38/T7_hello_len.man", 5),
        ("b21r38/T8_hello_sum.man", 116),
        ("b21r38/T9_abcabc_len.man", 8),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：LZW 解码运行值应恒为 {want}"
            );
        }
    }
    println!("B21_BATCH282_LZW_DECODE cases={} opt_levels=4", cases.len());
}

/// B21-R39（B21 第三十九轮；GAP-25/GL-11j 错编译检测体系化（批 283；算术编码 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r39；exit code=返回值低 8 位）：
/// T1→**84**；T2→**6**；T3→**3**；T4→**27**；T5→**156**；T6→**180**；T7→**38**；T8→**54**；T9→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r39_arithmetic_coding_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r39/T1_encode_abc_low.man", 84),
        ("b21r39/T2_encode_abc_range.man", 6),
        ("b21r39/T3_decode_abc_count.man", 3),
        ("b21r39/T4_encode_aaa_range.man", 27),
        ("b21r39/T5_encode_bbb_low.man", 156),
        ("b21r39/T6_encode_ca_low.man", 180),
        ("b21r39/T7_decode_bbb_sum.man", 38),
        ("b21r39/T8_encode_ab_low.man", 54),
        ("b21r39/T9_decode_ca_count.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：算术编码运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B21_BATCH283_ARITHMETIC_CODING cases={} opt_levels=4",
        cases.len()
    );
}

/// B21-R40（B21 第四十轮 / 40/40 收口；GAP-25/GL-11j 错编译检测体系化（批 284；4 点 DFT 整数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b21r40；exit code=返回值低 8 位）：
/// T1→**10**；T2→**8**；T3→**4**；T4→**1**；T5→**1**；T6→**4**；T7→**0**；T8→**2**；T9→**120**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B21 非 B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b21_r40_dft4_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b21r40/T1_dft0_abcd.man", 10),
        ("b21r40/T2_power1_abcd.man", 8),
        ("b21r40/T3_power2_abcd.man", 4),
        ("b21r40/T4_dft0_impulse.man", 1),
        ("b21r40/T5_power1_impulse.man", 1),
        ("b21r40/T6_dft0_ones.man", 4),
        ("b21r40/T7_power2_ones.man", 0),
        ("b21r40/T8_dft0_alt.man", 2),
        ("b21r40/T9_energy_abcd.man", 120),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：4 点 DFT 运行值应恒为 {want}"
            );
        }
    }
    println!("B21_BATCH284_DFT4 cases={} opt_levels=4", cases.len());
}

/// B22-R1（B22 第一轮；GAP-25/GL-11j 错编译检测体系化（批 285；Wordle 猜词反馈 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r1；exit code=返回值低 8 位）：
/// T1→**5**；T2→**5**；T3→**1**；T4→**4**；T5→**3**；T6→**1**；T7→**7**；T8→**15**；T9→**4**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r1_wordle_feedback_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r1/T1_greens_exact.man", 5),
        ("b22r1/T2_grays_unrelated.man", 5),
        ("b22r1/T3_greens_nacre.man", 1),
        ("b22r1/T4_yellows_nacre.man", 4),
        ("b22r1/T5_greens_trace.man", 3),
        ("b22r1/T6_grays_trace.man", 1),
        ("b22r1/T7_score_nacre.man", 7),
        ("b22r1/T8_score_exact.man", 15),
        ("b22r1/T9_score_eerie.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Wordle 反馈运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH285_WORDLE_FEEDBACK cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R2（B22 第二轮；GAP-25/GL-11j 错编译检测体系化（批 286；Markdown 行内解析 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r2；exit code=返回值低 8 位）：
/// T1→**3**；T2→**5**；T3→**2**；T4→**2**；T5→**5**；T6→**2**；T7→**3**；T8→**2**；T9→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r2_markdown_inline_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r2/T1_heading_level.man", 3),
        ("b22r2/T2_heading_title_len.man", 5),
        ("b22r2/T3_bold_count.man", 2),
        ("b22r2/T4_link_count.man", 2),
        ("b22r2/T5_link_text_len.man", 5),
        ("b22r2/T6_code_span_count.man", 2),
        ("b22r2/T7_list_item_count.man", 3),
        ("b22r2/T8_italic_count.man", 2),
        ("b22r2/T9_heading_count.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Markdown 行内解析运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH286_MARKDOWN_INLINE cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R3（B22 第三轮；GAP-25/GL-11j 错编译检测体系化（批 287；语义化版本比较 semver 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r3；exit code=返回值低 8 位）：
/// T1→**0**；T2→**2**；T3→**1**；T4→**0**；T5→**2**；T6→**0**；T7→**0**；T8→**2**；T9→**10**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r3_semver_compare_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r3/T1_cmp_major.man", 0),
        ("b22r3/T2_cmp_minor_numeric.man", 2),
        ("b22r3/T3_cmp_equal.man", 1),
        ("b22r3/T4_cmp_zero.man", 0),
        ("b22r3/T5_cmp_patch.man", 2),
        ("b22r3/T6_pre_lt_release.man", 0),
        ("b22r3/T7_pre_order.man", 0),
        ("b22r3/T8_pre_gt.man", 2),
        ("b22r3/T9_max_minor.man", 10),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：semver 比较运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH287_SEMVER_COMPARE cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R4（B22 第四轮；GAP-25/GL-11j 错编译检测体系化（批 288；自动售货机状态机 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r4；exit code=返回值低 8 位）：
/// T1→**10**；T2→**15**；T3→**10**；T4→**0**；T5→**25**；T6→**25**；T7→**2**；T8→**40**；T9→**85**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r4_vending_machine_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r4/T1_insert_coin.man", 10),
        ("b22r4/T2_select_ok.man", 15),
        ("b22r4/T3_insufficient.man", 10),
        ("b22r4/T4_sold_out.man", 0),
        ("b22r4/T5_refund.man", 25),
        ("b22r4/T6_change_multi.man", 25),
        ("b22r4/T7_stock_decrement.man", 2),
        ("b22r4/T8_total_revenue.man", 40),
        ("b22r4/T9_change_85.man", 85),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：自动售货机状态机运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH288_VENDING_MACHINE cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R5（B22 第五轮；GAP-25/GL-11j 错编译检测体系化（批 289；电阻网络与欧姆定律 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r5；exit code=返回值低 8 位）：
/// T1→**30**；T2→**6**；T3→**5**；T4→**30**；T5→**80**；T6→**10**；T7→**15**；T8→**25**；T9→**20**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r5_resistor_network_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r5/T1_series.man", 30),
        ("b22r5/T2_parallel.man", 6),
        ("b22r5/T3_parallel_equal.man", 5),
        ("b22r5/T4_current_units.man", 30),
        ("b22r5/T5_voltage_div.man", 80),
        ("b22r5/T6_power.man", 10),
        ("b22r5/T7_mixed.man", 15),
        ("b22r5/T8_series_of_parallel.man", 25),
        ("b22r5/T9_current_series.man", 20),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：电阻网络运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH289_RESISTOR_NETWORK cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R6（B22 第六轮；GAP-25/GL-11j 错编译检测体系化（批 290；运动学与抛体运动 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r6；exit code=返回值低 8 位）：
/// T1→**45**；T2→**35**；T3→**6**；T4→**5**；T5→**5**；T6→**0**；T7→**2**；T8→**6**；T9→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r6_kinematics_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r6/T1_freefall_distance.man", 45),
        ("b22r6/T2_velocity.man", 35),
        ("b22r6/T3_projectile_range.man", 6),
        ("b22r6/T4_max_height.man", 5),
        ("b22r6/T5_trajectory_y_t1.man", 5),
        ("b22r6/T6_trajectory_y_t2.man", 0),
        ("b22r6/T7_land_time.man", 2),
        ("b22r6/T8_bounce1.man", 6),
        ("b22r6/T9_bounce2.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：运动学运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH290_KINEMATICS cases={} opt_levels=4", cases.len());
}

/// B22-R7（B22 第七轮；GAP-25/GL-11j 错编译检测体系化（批 291；俄罗斯方块 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r7；exit code=返回值低 8 位）：
/// T1→**25**；T2→**35**；T3→**2**；T4→**3**；T5→**3**；T6→**1**；T7→**1**；T8→**8**；T9→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r7_tetris_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r7/T1_rot_cw_idxsum.man", 25),
        ("b22r7/T2_rot_ccw_idxsum.man", 35),
        ("b22r7/T3_full_rows.man", 2),
        ("b22r7/T4_score_two.man", 3),
        ("b22r7/T5_drop_col2.man", 3),
        ("b22r7/T6_collision.man", 1),
        ("b22r7/T7_full_after_place.man", 1),
        ("b22r7/T8_score_four.man", 8),
        ("b22r7/T9_drop_col0.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：俄罗斯方块运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH291_TETRIS cases={} opt_levels=4", cases.len());
}

/// B22-R8（B22 第八轮；GAP-25/GL-11j 错编译检测体系化（批 292；化学式摩尔质量 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r8；exit code=返回值低 8 位）：
/// T1→**18**；T2→**44**；T3→**180**；T4→**58**；T5→**100**；T6→**98**；T7→**16**；T8→**32**；T9→**160**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r8_molar_mass_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r8/T1_h2o.man", 18),
        ("b22r8/T2_co2.man", 44),
        ("b22r8/T3_c6h12o6.man", 180),
        ("b22r8/T4_nacl.man", 58),
        ("b22r8/T5_caco3.man", 100),
        ("b22r8/T6_h2so4.man", 98),
        ("b22r8/T7_ch4.man", 16),
        ("b22r8/T8_o2.man", 32),
        ("b22r8/T9_fe2o3.man", 160),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：摩尔质量运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH292_MOLAR_MASS cases={} opt_levels=4", cases.len());
}

/// B22-R9（B22 第九轮；GAP-25/GL-11j 错编译检测体系化（批 293；贪吃蛇 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r9；exit code=返回值低 8 位）：
/// T1→**3**；T2→**3**；T3→**10**；T4→**4**；T5→**0**；T6→**4**；T7→**1**；T8→**3**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r9_snake_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r9/T1_len_start.man", 3),
        ("b22r9/T2_steps3.man", 3),
        ("b22r9/T3_eat_score.man", 10),
        ("b22r9/T4_eat_len.man", 4),
        ("b22r9/T5_alive_wall.man", 0),
        ("b22r9/T6_steps_wall.man", 4),
        ("b22r9/T7_alive_turn.man", 1),
        ("b22r9/T8_steps_turn_right.man", 3),
        ("b22r9/T9_alive_self_collision.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：贪吃蛇运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH293_SNAKE cases={} opt_levels=4", cases.len());
}

/// B22-R10（B22 第十轮 / 10/40 里程碑；GAP-25/GL-11j 错编译检测体系化（批 294；Bulls and Cows 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r10；exit code=返回值低 8 位）：
/// T1→**40**；T2→**0**；T3→**4**；T4→**22**；T5→**13**；T6→**10**；T7→**30**；T8→**21**；T9→**12**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r10_bulls_cows_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r10/T1_exact.man", 40),
        ("b22r10/T2_none.man", 0),
        ("b22r10/T3_all_cows.man", 4),
        ("b22r10/T4_2b2c.man", 22),
        ("b22r10/T5_1b3c.man", 13),
        ("b22r10/T6_dup_1b0c.man", 10),
        ("b22r10/T7_3b0c.man", 30),
        ("b22r10/T8_2b1c.man", 21),
        ("b22r10/T9_1b2c.man", 12),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Bulls and Cows 运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH294_BULLS_COWS cases={} opt_levels=4", cases.len());
}

/// B22-R11（B22 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 295；Blackjack / 21 点 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r11；exit code=返回值低 8 位）：
/// T1→**17**；T2→**21**；T3→**16**；T4→**21**；T5→**24**；T6→**18**；T7→**21**；T8→**26**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r11_blackjack_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r11/T1_total17.man", 17),
        ("b22r11/T2_ace21.man", 21),
        ("b22r11/T3_ace_flex16.man", 16),
        ("b22r11/T4_two_aces21.man", 21),
        ("b22r11/T5_bust24.man", 24),
        ("b22r11/T6_soft18.man", 18),
        ("b22r11/T7_dealer_draw21.man", 21),
        ("b22r11/T8_dealer_bust26.man", 26),
        ("b22r11/T9_compare_win.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Blackjack 运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH295_BLACKJACK cases={} opt_levels=4", cases.len());
}

/// B22-R12（B22 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 296；单位换算 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r12；exit code=返回值低 8 位）：
/// T1→**212**；T2→**32**；T3→**100**；T4→**0**；T5→**254**；T6→**152**；T7→**9**；T8→**227**；T9→**18**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r12_unit_conversion_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r12/T1_c2f_100.man", 212),
        ("b22r12/T2_c2f_0.man", 32),
        ("b22r12/T3_f2c_212.man", 100),
        ("b22r12/T4_f2c_32.man", 0),
        ("b22r12/T5_inch_to_mm_10.man", 254),
        ("b22r12/T6_ft_to_cm_5.man", 152),
        ("b22r12/T7_km_to_mile_16.man", 9),
        ("b22r12/T8_lb_to_kg100_5.man", 227),
        ("b22r12/T9_temp_diff_10.man", 18),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：单位换算运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH296_UNIT_CONVERSION cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R13（B22 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 297；BWT 与逆 BWT 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r13；exit code=返回值低 8 位）：
/// T1→**6**；T2→**3**；T3→**110**；T4→**98**；T5→**97**；T6→**98**；T7→**97**；T8→**110**；T9→**97**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r13_bwt_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r13/T1_bwt_len.man", 6),
        ("b22r13/T2_bwt_start.man", 3),
        ("b22r13/T3_bwt_L0.man", 110),
        ("b22r13/T4_bwt_L2.man", 98),
        ("b22r13/T5_bwt_L5.man", 97),
        ("b22r13/T6_inv_first.man", 98),
        ("b22r13/T7_inv_last.man", 97),
        ("b22r13/T8_inv_mid.man", 110),
        ("b22r13/T9_bwt_sum.man", 97),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：BWT 运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH297_BWT cases={} opt_levels=4", cases.len());
}

/// B22-R14（B22 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 298；数值方法 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r14；exit code=返回值低 8 位）：
/// T1→**141**；T2→**141**；T3→**3**；T4→**9**；T5→**5**；T6→**72**；T7→**4**；T8→**2**；T9→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r14_numeric_methods_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r14/T1_bisect_sqrt2.man", 141),
        ("b22r14/T2_newton_sqrt2.man", 141),
        ("b22r14/T3_newton_iters.man", 3),
        ("b22r14/T4_trapezoid_x2.man", 9),
        ("b22r14/T5_trapezoid_x3.man", 5),
        ("b22r14/T6_simpson_x2.man", 72),
        ("b22r14/T7_simpson_linear.man", 4),
        ("b22r14/T8_midpoint_x2.man", 2),
        ("b22r14/T9_newton_cube.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数值方法运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH298_NUMERIC_METHODS cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R15（B22 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 299；LEB128 变长整数与 zigzag 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r15；exit code=返回值低 8 位）：
/// T1→**2**；T2→**172**；T3→**2**；T4→**1**；T5→**2**；T6→**129**；T7→**44**；T8→**5**；T9→**7**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r15_varint_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r15/T1_enc_300_len.man", 2),
        ("b22r15/T2_enc_300_b0.man", 172),
        ("b22r15/T3_enc_300_b1.man", 2),
        ("b22r15/T4_enc_0_len.man", 1),
        ("b22r15/T5_enc_128_len.man", 2),
        ("b22r15/T6_dec_129.man", 129),
        ("b22r15/T7_dec_300_low.man", 44),
        ("b22r15/T8_zigzag_enc_neg3.man", 5),
        ("b22r15/T9_zigzag_decode.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：LEB128/zigzag 运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH299_VARINT cases={} opt_levels=4", cases.len());
}

/// B22-R16（B22 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 300；银行家算法 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r16；exit code=返回值低 8 位）：
/// T1→**7**；T2→**0**；T3→**1**；T4→**5**；T5→**2**；T6→**10**；T7→**5**；T8→**13**；T9→**35**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r16_banker_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r16/T1_need_p0_r0.man", 7),
        ("b22r16/T2_need_p2_r1.man", 0),
        ("b22r16/T3_safe_first.man", 1),
        ("b22r16/T4_safe_count.man", 5),
        ("b22r16/T5_safe_last.man", 2),
        ("b22r16/T6_work0.man", 10),
        ("b22r16/T7_work1.man", 5),
        ("b22r16/T8_order_code.man", 13),
        ("b22r16/T9_need_total.man", 35),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：银行家算法运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH300_BANKER cases={} opt_levels=4", cases.len());
}

/// B22-R17（B22 第十七轮；GAP-25/GL-11j 错编译检测体系化（批 301；磁盘调度 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r17；exit code=返回值低 8 位）：
/// T1→**64**；T2→**23**；T3→**29**；T4→**98**；T5→**65**；T6→**67**；T7→**65**；T8→**14**；T9→**14**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r17_disk_scheduling_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r17/T1_fcfs_total_div10.man", 64),
        ("b22r17/T2_sstf_total_div10.man", 23),
        ("b22r17/T3_scan_total_div10.man", 29),
        ("b22r17/T4_fcfs_first.man", 98),
        ("b22r17/T5_sstf_first.man", 65),
        ("b22r17/T6_sstf_second.man", 67),
        ("b22r17/T7_scan_first.man", 65),
        ("b22r17/T8_scan_last.man", 14),
        ("b22r17/T9_sstf_fourth.man", 14),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：磁盘调度运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH301_DISK_SCHED cases={} opt_levels=4", cases.len());
}

/// B22-R18（B22 第十八轮；GAP-25/GL-11j 错编译检测体系化（批 302；分页地址翻译与页表 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r18；exit code=返回值低 8 位）：
/// T1→**18**；T2→**52**；T3→**7**；T4→**52**；T5→**1**；T6→**0**；T7→**1**；T8→**5**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r18_paging_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r18/T1_vpn.man", 18),
        ("b22r18/T2_offset.man", 52),
        ("b22r18/T3_pfn.man", 7),
        ("b22r18/T4_phys_low8.man", 52),
        ("b22r18/T5_tlb_hit.man", 1),
        ("b22r18/T6_tlb_miss.man", 0),
        ("b22r18/T7_l1_index.man", 1),
        ("b22r18/T8_l2_index.man", 5),
        ("b22r18/T9_fault.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：分页地址翻译运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH302_PAGING cases={} opt_levels=4", cases.len());
}

/// B22-R19（B22 第十九轮；GAP-25/GL-11j 错编译检测体系化（批 303；页面置换 FIFO/OPT 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r19；exit code=返回值低 8 位）：
/// T1→**15**；T2→**9**；T3→**5**；T4→**11**；T5→**7**；T6→**6**；T7→**9**；T8→**7**；T9→**6**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r19_page_replacement_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r19/T1_fifo_faults_big.man", 15),
        ("b22r19/T2_opt_faults_big.man", 9),
        ("b22r19/T3_fifo_hits_big.man", 5),
        ("b22r19/T4_opt_hits_big.man", 11),
        ("b22r19/T5_first_evict.man", 7),
        ("b22r19/T6_distinct.man", 6),
        ("b22r19/T7_fifo_small.man", 9),
        ("b22r19/T8_opt_small.man", 7),
        ("b22r19/T9_fifo_evicts_small.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：页面置换运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH303_PAGE_REPLACEMENT cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R20（B22 第二十轮 / 20/40 里程碑；GAP-25/GL-11j 错编译检测体系化（批 304；文件权限位运算 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r20；exit code=返回值低 8 位）：
/// T1→**1**；T2→**0**；T3→**1**；T4→**7**；T5→**5**；T6→**5**；T7→**4**；T8→**7**；T9→**6**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r20_file_permissions_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r20/T1_owner_exec_755.man", 1),
        ("b22r20/T2_other_write_644.man", 0),
        ("b22r20/T3_group_read_640.man", 1),
        ("b22r20/T4_owner_digit_755.man", 7),
        ("b22r20/T5_group_digit_755.man", 5),
        ("b22r20/T6_other_digit_755.man", 5),
        ("b22r20/T7_umask_022.man", 4),
        ("b22r20/T8_symbolic_ux.man", 7),
        ("b22r20/T9_add_gw_644.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：文件权限位运算运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH304_FILE_PERMS cases={} opt_levels=4", cases.len());
}

/// B22-R21（B22 第二十一轮；GAP-25/GL-11j 错编译检测体系化（批 305；inode 多级索引 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r21；exit code=返回值低 8 位）：
/// T1→**12**；T2→**64**；T3→**0**；T4→**1**；T5→**2**；T6→**2**；T7→**1**；T8→**1**；T9→**14**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r21_inode_index_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r21/T1_direct_ptrs.man", 12),
        ("b22r21/T2_ptrs_per_block_div16.man", 64),
        ("b22r21/T3_level_11.man", 0),
        ("b22r21/T4_level_12.man", 1),
        ("b22r21/T5_level_1036.man", 2),
        ("b22r21/T6_single_idx_14.man", 2),
        ("b22r21/T7_double_l1_2060.man", 1),
        ("b22r21/T8_double_l2_3085.man", 1),
        ("b22r21/T9_blocks_50000.man", 14),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：inode 索引运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH305_INODE_INDEX cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R22（B22 第二十二轮；GAP-25/GL-11j 错编译检测体系化（批 306；信号量 PV 与生产者-消费者 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r22；exit code=返回值低 8 位）：
/// T1→**0**；T2→**1**；T3→**1**；T4→**0**；T5→**1**；T6→**4**；T7→**4**；T8→**1**；T9→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r22_semaphore_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r22/T1_p_from_1.man", 0),
        ("b22r22/T2_p_blocked.man", 1),
        ("b22r22/T3_sem_after_ppv.man", 1),
        ("b22r22/T4_pv_seq_sem.man", 0),
        ("b22r22/T5_pv_seq_blocked.man", 1),
        ("b22r22/T6_produced.man", 4),
        ("b22r22/T7_consumed.man", 4),
        ("b22r22/T8_full_blocks.man", 1),
        ("b22r22/T9_total_blocks.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：信号量 PV 运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH306_SEMAPHORE cases={} opt_levels=4", cases.len());
}

/// B22-R23（B22 第二十三轮；GAP-25/GL-11j 错编译检测体系化（批 307；TCP/AIMD 拥塞窗口 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r23；exit code=返回值低 8 位）：
/// T1→**8**；T2→**4**；T3→**9**；T4→**10**；T5→**4**；T6→**1**；T7→**4**；T8→**11**；T9→**5**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r23_aimd_cwnd_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r23/T1_slow_start_3rtt.man", 8),
        ("b22r23/T2_slow_start_2rtt.man", 4),
        ("b22r23/T3_ca_step_8.man", 9),
        ("b22r23/T4_ca_step_9.man", 10),
        ("b22r23/T5_fast_recovery.man", 4),
        ("b22r23/T6_timeout_cwnd.man", 1),
        ("b22r23/T7_timeout_ssthresh.man", 4),
        ("b22r23/T8_rounds_to_16.man", 11),
        ("b22r23/T9_after_timeout_3.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：AIMD 拥塞窗口运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH307_AIMD_CWND cases={} opt_levels=4", cases.len());
}

/// B22-R24（B22 第二十四轮；GAP-25/GL-11j 错编译检测体系化（批 308；模幂与 RSA 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r24；exit code=返回值低 8 位）：
/// T1→**5**；T2→**24**；T3→**195**；T4→**17**；T5→**161**；T6→**230**；T7→**65**；T8→**193**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r24_rsa_modpow_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r24/T1_pow_3_5_mod7.man", 5),
        ("b22r24/T2_pow_2_10_mod1000.man", 24),
        ("b22r24/T3_phi_div16.man", 195),
        ("b22r24/T4_e.man", 17),
        ("b22r24/T5_n_mod256.man", 161),
        ("b22r24/T6_c_mod256.man", 230),
        ("b22r24/T7_decrypt.man", 65),
        ("b22r24/T8_inv_mod256.man", 193),
        ("b22r24/T9_gcd.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：RSA/模幂运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH308_RSA_MODPOW cases={} opt_levels=4", cases.len());
}

/// B22-R25（B22 第二十五轮；GAP-25/GL-11j 错编译检测体系化（批 309；表达式树 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r25；exit code=返回值低 8 位）：
/// T1→**14**；T2→**3**；T3→**3**；T4→**14**；T5→**5**；T6→**5**；T7→**1**；T8→**29**；T9→**4**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r25_expression_tree_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r25/T1_eval_1.man", 14),
        ("b22r25/T2_height_1.man", 3),
        ("b22r25/T3_leaves_1.man", 3),
        ("b22r25/T4_eval_2.man", 14),
        ("b22r25/T5_height_2.man", 5),
        ("b22r25/T6_leaves_2.man", 5),
        ("b22r25/T7_eval_3.man", 1),
        ("b22r25/T8_eval_4.man", 29),
        ("b22r25/T9_internal_2.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：表达式树运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH309_EXPRESSION_TREE cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R26（B22 第二十六轮；GAP-25/GL-11j 错编译检测体系化（批 310；XML 扫描 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r26；exit code=返回值低 8 位）：
/// T1→**2**；T2→**2**；T3→**1**；T4→**2**；T5→**3**；T6→**1**；T7→**7**；T8→**60**；T9→**38**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r26_xml_scan_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r26/T1_opens.man", 2),
        ("b22r26/T2_closes.man", 2),
        ("b22r26/T3_selfs.man", 1),
        ("b22r26/T4_maxdepth.man", 2),
        ("b22r26/T5_textlen.man", 3),
        ("b22r26/T6_balanced.man", 1),
        ("b22r26/T7_attr_id.man", 7),
        ("b22r26/T8_entity_lt.man", 60),
        ("b22r26/T9_entity_amp.man", 38),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：XML 扫描运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH310_XML_SCAN cases={} opt_levels=4", cases.len());
}

/// B22-R27（B22 第二十七轮；GAP-25/GL-11j 错编译检测体系化（批 311；红黑树 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r27；exit code=返回值低 8 位）：
/// T1→**20**；T2→**10**；T3→**5**；T4→**2**；T5→**4**；T6→**1**；T7→**50**；T8→**0**；T9→**203**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r27_red_black_tree_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r27/T1_rootkey.man", 20),
        ("b22r27/T2_nodes.man", 10),
        ("b22r27/T3_red_count.man", 5),
        ("b22r27/T4_black_height.man", 2),
        ("b22r27/T5_height.man", 4),
        ("b22r27/T6_min.man", 1),
        ("b22r27/T7_max.man", 50),
        ("b22r27/T8_root_color.man", 0),
        ("b22r27/T9_inorder_sum.man", 203),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：红黑树运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH311_RED_BLACK_TREE cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R28（B22 第二十八轮；GAP-25/GL-11j 错编译检测体系化（批 312；RMQ 稀疏表 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r28；exit code=返回值低 8 位）：
/// T1→**1**；T2→**3**；T3→**8**；T4→**6**；T5→**3**；T6→**1**；T7→**8**；T8→**2**；T9→**4**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r28_sparse_table_rmq_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r28/T1_min_0_7.man", 1),
        ("b22r28/T2_min_2_4.man", 3),
        ("b22r28/T3_max_1_5.man", 8),
        ("b22r28/T4_min_3_3.man", 6),
        ("b22r28/T5_log2_8.man", 3),
        ("b22r28/T6_min_4_7.man", 1),
        ("b22r28/T7_max_0_3.man", 8),
        ("b22r28/T8_min_0_2.man", 2),
        ("b22r28/T9_max_6_7.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：RMQ 稀疏表运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH312_SPARSE_TABLE_RMQ cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R29（B22 第二十九轮；GAP-25/GL-11j 错编译检测体系化（批 313；分类评估指标 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r29；exit code=返回值低 8 位）：
/// T1→**70**；T2→**80**；T3→**66**；T4→**75**；T5→**72**；T6→**60**；T7→**40**；T8→**25**；T9→**33**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r29_classification_metrics_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r29/T1_accuracy.man", 70),
        ("b22r29/T2_precision.man", 80),
        ("b22r29/T3_recall.man", 66),
        ("b22r29/T4_specificity.man", 75),
        ("b22r29/T5_f1.man", 72),
        ("b22r29/T6_support_pos.man", 60),
        ("b22r29/T7_support_neg.man", 40),
        ("b22r29/T8_fpr.man", 25),
        ("b22r29/T9_fnr.man", 33),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：分类指标运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH313_CLASSIFICATION_METRICS cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R30（B22 第三十轮；GAP-25/GL-11j 错编译检测体系化（批 314；马尔可夫链 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r30；exit code=返回值低 8 位）：
/// T1→**80**；T2→**20**；T3→**72**；T4→**28**；T5→**68**；T6→**31**；T7→**67**；T8→**32**；T9→**66**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r30_markov_chain_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r30/T1_s1.man", 80),
        ("b22r30/T2_r1.man", 20),
        ("b22r30/T3_s2.man", 72),
        ("b22r30/T4_r2.man", 28),
        ("b22r30/T5_s3.man", 68),
        ("b22r30/T6_r3.man", 31),
        ("b22r30/T7_s4.man", 67),
        ("b22r30/T8_r4.man", 32),
        ("b22r30/T9_s6.man", 66),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：马尔可夫链运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH314_MARKOV_CHAIN cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R31（B22 第三十一轮；GAP-25/GL-11j 错编译检测体系化（批 315；朴素贝叶斯 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r31；exit code=返回值低 8 位）：
/// T1→**26**；T2→**4**；T3→**32**；T4→**22**；T5→**6**；T6→**19**；T7→**75**；T8→**24**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r31_naive_bayes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r31/T1_s_free.man", 26),
        ("b22r31/T2_h_free.man", 4),
        ("b22r31/T3_sdenom.man", 32),
        ("b22r31/T4_hdenom.man", 22),
        ("b22r31/T5_s_meet.man", 6),
        ("b22r31/T6_h_meet.man", 19),
        ("b22r31/T7_post_spam.man", 75),
        ("b22r31/T8_post_ham.man", 24),
        ("b22r31/T9_pred.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：朴素贝叶斯运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH315_NAIVE_BAYES cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R32（B22 第三十二轮；GAP-25/GL-11j 错编译检测体系化（批 316；Gini 不纯度与分裂增益 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r32；exit code=返回值低 8 位）：
/// T1→**48**；T2→**32**；T3→**48**；T4→**50**；T5→**48**；T6→**32**；T7→**0**；T8→**16**；T9→**33**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r32_gini_split_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r32/T1_gini_root.man", 48),
        ("b22r32/T2_gini_4_1.man", 32),
        ("b22r32/T3_gini_3_2.man", 48),
        ("b22r32/T4_gini_4_4.man", 50),
        ("b22r32/T5_weighted_a.man", 48),
        ("b22r32/T6_weighted_b.man", 32),
        ("b22r32/T7_gain_a.man", 0),
        ("b22r32/T8_gain_b.man", 16),
        ("b22r32/T9_gain_ratio.man", 33),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Gini 分裂运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH316_GINI_SPLIT cases={} opt_levels=4", cases.len());
}

/// B22-R33（B22 第三十三轮；GAP-25/GL-11j 错编译检测体系化（批 317；RC4 密钥流 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r33；exit code=返回值低 8 位）：
/// T1→**235**；T2→**159**；T3→**119**；T4→**129**；T5→**183**；T6→**52**；T7→**202**；T8→**114**；T9→**167**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r33_rc4_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r33/T1_ks0.man", 235),
        ("b22r33/T2_ks1.man", 159),
        ("b22r33/T3_ks2.man", 119),
        ("b22r33/T4_ks3.man", 129),
        ("b22r33/T5_ks4.man", 183),
        ("b22r33/T6_ks5.man", 52),
        ("b22r33/T7_ks6.man", 202),
        ("b22r33/T8_ks7.man", 114),
        ("b22r33/T9_ks8.man", 167),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：RC4 密钥流运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH317_RC4 cases={} opt_levels=4", cases.len());
}

/// B22-R34（B22 第三十四轮；GAP-25/GL-11j 错编译检测体系化（批 318；Feistel 网络 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r34；exit code=返回值低 8 位）：
/// T1→**18**；T2→**52**；T3→**52**；T4→**143**；T5→**155**；T6→**91**；T7→**142**；T8→**91**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r34_feistel_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r34/T1_L0.man", 18),
        ("b22r34/T2_R0.man", 52),
        ("b22r34/T3_L1.man", 52),
        ("b22r34/T4_R1.man", 143),
        ("b22r34/T5_R2.man", 155),
        ("b22r34/T6_R3.man", 91),
        ("b22r34/T7_cipher_R.man", 142),
        ("b22r34/T8_cipher_L.man", 91),
        ("b22r34/T9_roundtrip.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Feistel 网络运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH318_FEISTEL cases={} opt_levels=4", cases.len());
}

/// B22-R35（B22 第三十五轮；GAP-25/GL-11j 错编译检测体系化（批 319；读者-写者读写锁 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r35；exit code=返回值低 8 位）：
/// T1→**2**；T2→**1**；T3→**1**；T4→**1**；T5→**2**；T6→**1**；T7→**2**；T8→**2**；T9→**6**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r35_reader_writer_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r35/T1_readers_a2.man", 2),
        ("b22r35/T2_ww_a3.man", 1),
        ("b22r35/T3_wr_a4.man", 1),
        ("b22r35/T4_wa_a6.man", 1),
        ("b22r35/T5_gw_a9.man", 2),
        ("b22r35/T6_ww_a8.man", 1),
        ("b22r35/T7_wr_a8.man", 2),
        ("b22r35/T8_readers_a10.man", 2),
        ("b22r35/T9_total_grants.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：读者-写者运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH319_READER_WRITER cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R36（B22 第三十六轮；GAP-25/GL-11j 错编译检测体系化（批 320；RAID5 奇偶校验 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r36；exit code=返回值低 8 位）：
/// T1→**52**；T2→**12**；T3→**25**；T4→**33**；T5→**1**；T6→**1**；T7→**0**；T8→**2**；T9→**9**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r36_raid5_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r36/T1_parity.man", 52),
        ("b22r36/T2_rec0.man", 12),
        ("b22r36/T3_rec1.man", 25),
        ("b22r36/T4_rec2.man", 33),
        ("b22r36/T5_verify_ok.man", 1),
        ("b22r36/T6_detect_flip.man", 1),
        ("b22r36/T7_double_fail.man", 0),
        ("b22r36/T8_parity_disk_stripe2.man", 2),
        ("b22r36/T9_capacity.man", 9),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：RAID5 运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH320_RAID5 cases={} opt_levels=4", cases.len());
}

/// B22-R37（B22 第三十七轮；GAP-25/GL-11j 错编译检测体系化（批 321；哲学家进餐 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r37；exit code=返回值低 8 位）：
/// T1→**5**；T2→**5**；T3→**0**；T4→**5**；T5→**0**；T6→**0**；T7→**1**；T8→**0**；T9→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r37_philosophers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r37/T1_naive_held.man", 5),
        ("b22r37/T2_naive_wait.man", 5),
        ("b22r37/T3_naive_eat.man", 0),
        ("b22r37/T4_ordered_eat.man", 5),
        ("b22r37/T5_ordered_held.man", 0),
        ("b22r37/T6_ordered_wait.man", 0),
        ("b22r37/T7_naive_deadlock.man", 1),
        ("b22r37/T8_ordered_deadlock.man", 0),
        ("b22r37/T9_capacity.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：哲学家进餐运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH321_PHILOSOPHERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R38（B22 第三十八轮；GAP-25/GL-11j 错编译检测体系化（批 322；首次适应/最佳适应内存分配 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r38；exit code=返回值低 8 位）：
/// T1→**3**；T2→**50**；T3→**1**；T4→**4**；T5→**30**；T6→**0**；T7→**40**；T8→**10**；T9→**9**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r38_fit_allocation_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r38/T1_ff_allocs.man", 3),
        ("b22r38/T2_ff_firstblock.man", 50),
        ("b22r38/T3_ff_fails.man", 1),
        ("b22r38/T4_bf_allocs.man", 4),
        ("b22r38/T5_bf_firstblock.man", 30),
        ("b22r38/T6_bf_fails.man", 0),
        ("b22r38/T7_ff_remaining.man", 40),
        ("b22r38/T8_bf_remaining.man", 10),
        ("b22r38/T9_bf_firstrem.man", 9),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：动态分区分配运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B22_BATCH322_FIT_ALLOCATION cases={} opt_levels=4",
        cases.len()
    );
}

/// B22-R39（B22 第三十九轮；GAP-25/GL-11j 错编译检测体系化（批 323；B 树 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r39；exit code=返回值低 8 位）：
/// T1→**5**；T2→**3**；T3→**20**；T4→**1**；T5→**10**；T6→**5**；T7→**50**；T8→**1**；T9→**19**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r39_btree_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r39/T1_nodes.man", 5),
        ("b22r39/T2_root_nkeys.man", 3),
        ("b22r39/T3_root_key0.man", 20),
        ("b22r39/T4_height.man", 1),
        ("b22r39/T5_inorder_count.man", 10),
        ("b22r39/T6_min.man", 5),
        ("b22r39/T7_max.man", 50),
        ("b22r39/T8_search_35.man", 1),
        ("b22r39/T9_inorder_sum_mod256.man", 19),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：B 树运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH323_BTREE cases={} opt_levels=4", cases.len());
}

/// B22-R40（B22 第四十轮 / 收口轮；GAP-25/GL-11j 错编译检测体系化（批 324；Clock 页面置换 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b22r40；exit code=返回值低 8 位）：
/// T1→**9**；T2→**3**；T3→**6**；T4→**1**；T5→**12**；T6→**3**；T7→**0**；T8→**4**；T9→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B22 非 B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b22_r40_clock_replacement_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b22r40/T1_faults.man", 9),
        ("b22r40/T2_hits.man", 3),
        ("b22r40/T3_evictions.man", 6),
        ("b22r40/T4_first_evicted.man", 1),
        ("b22r40/T5_final_sum.man", 12),
        ("b22r40/T6_final_refs.man", 3),
        ("b22r40/T7_final_hand.man", 0),
        ("b22r40/T8_faults_step4.man", 4),
        ("b22r40/T9_last_evicted.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Clock 置换运行值应恒为 {want}"
            );
        }
    }
    println!("B22_BATCH324_CLOCK cases={} opt_levels=4", cases.len());
}

/// B23-R1（B23 第一轮；GAP-25/GL-11j 错编译检测体系化（批 325；点在多边形内/面积/周长 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r1；exit code=返回值低 8 位）：
/// T1→**100**；T2→**40**；T3→**1**；T4→**0**；T5→**0**；T6→**1**；T7→**0**；T8→**1**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r1_point_in_polygon_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r1/T1_area.man", 100),
        ("b23r1/T2_perimeter.man", 40),
        ("b23r1/T3_inside_5_5.man", 1),
        ("b23r1/T4_out_15_5.man", 0),
        ("b23r1/T5_out_1_5.man", 0),
        ("b23r1/T6_inside_11_11.man", 1),
        ("b23r1/T7_out_5_1.man", 0),
        ("b23r1/T8_boundary_vertex.man", 1),
        ("b23r1/T9_boundary_edge.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：点在多边形内运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH325_POINT_IN_POLYGON cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R2（B23 第二轮；GAP-25/GL-11j 错编译检测体系化（批 326；后缀自动机 SAM 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r2；exit code=返回值低 8 位）：
/// T1→**6**；T2→**9**；T3→**6**；T4→**7**；T5→**7**；T6→**2**；T7→**4**；T8→**7**；T9→**6**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r2_suffix_automaton_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r2/T1_states_ababa.man", 6),
        ("b23r2/T2_distinct_ababa.man", 9),
        ("b23r2/T3_trans_ababa.man", 6),
        ("b23r2/T4_states_abbb.man", 7),
        ("b23r2/T5_distinct_abbb.man", 7),
        ("b23r2/T6_clones_abbb.man", 2),
        ("b23r2/T7_len_last_abbb.man", 4),
        ("b23r2/T8_trans_abbb.man", 7),
        ("b23r2/T9_link_last_abbb.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：后缀自动机运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH326_SUFFIX_AUTOMATON cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R3（B23 第三轮；GAP-25/GL-11j 错编译检测体系化（批 327；推箱子 Sokoban 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r3；exit code=返回值低 8 位）：
/// T1→**1**；T2→**2**；T3→**1**；T4→**3**；T5→**3**；T6→**2**；T7→**1**；T8→**1**；T9→**9**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r3_sokoban_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r3/T1_pushes.man", 1),
        ("b23r3/T2_blocked.man", 2),
        ("b23r3/T3_player_r.man", 1),
        ("b23r3/T4_player_c.man", 3),
        ("b23r3/T5_box_r.man", 3),
        ("b23r3/T6_box_c.man", 2),
        ("b23r3/T7_on_target.man", 1),
        ("b23r3/T8_win.man", 1),
        ("b23r3/T9_moves.man", 9),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：推箱子运行值应恒为 {want}"
            );
        }
    }
    println!("B23_BATCH327_SOKOBAN cases={} opt_levels=4", cases.len());
}

/// B23-R4（B23 第四轮；GAP-25/GL-11j 错编译检测体系化（批 328；ID3 信息熵与增益 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r4；exit code=返回值低 8 位）：
/// T1→**95**；T2→**98**；T3→**0**；T4→**98**；T5→**70**；T6→**25**；T7→**79**；T8→**16**；T9→**100**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r4_id3_entropy_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r4/T1_ent_root.man", 95),
        ("b23r4/T2_ent_sunny.man", 98),
        ("b23r4/T3_ent_overcast.man", 0),
        ("b23r4/T4_ent_rain.man", 98),
        ("b23r4/T5_weighted_outlook.man", 70),
        ("b23r4/T6_gain_outlook.man", 25),
        ("b23r4/T7_weighted_humidity.man", 79),
        ("b23r4/T8_gain_humidity.man", 16),
        ("b23r4/T9_ent_10_5.man", 100),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：ID3 熵/增益运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH328_ID3_ENTROPY cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R5（B23 第五轮；GAP-25/GL-11j 错编译检测体系化（批 329；伙伴系统 allocator 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r5；exit code=返回值低 8 位）：
/// T1→**5**；T2→**3**；T3→**2**；T4→**0**；T5→**4**；T6→**8**；T7→**0**；T8→**0**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r5_buddy_allocator_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r5/T1_success.man", 5),
        ("b23r5/T2_fail.man", 3),
        ("b23r5/T3_merges.man", 2),
        ("b23r5/T4_first_addr.man", 0),
        ("b23r5/T5_second_addr.man", 4),
        ("b23r5/T6_third_addr.man", 8),
        ("b23r5/T7_after_merge_addr.man", 0),
        ("b23r5/T8_alloc16_addr.man", 0),
        ("b23r5/T9_final_freecnt.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：伙伴系统运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH329_BUDDY_ALLOCATOR cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R6（B23 第六轮；GAP-25/GL-11j 错编译检测体系化（批 330；WAV/RIFF 头解析 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r6；exit code=返回值低 8 位）：
/// T1→**1**；T2→**1**；T3→**1**；T4→**80**；T5→**16**；T6→**2**；T7→**160**；T8→**100**；T9→**62**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r6_wav_header_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r6/T1_riff_ok.man", 1),
        ("b23r6/T2_format.man", 1),
        ("b23r6/T3_channels.man", 1),
        ("b23r6/T4_sample_rate_div100.man", 80),
        ("b23r6/T5_bits.man", 16),
        ("b23r6/T6_block_align.man", 2),
        ("b23r6/T7_byte_rate_div100.man", 160),
        ("b23r6/T8_data_size_div10.man", 100),
        ("b23r6/T9_duration_ms.man", 62),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：WAV 头解析运行值应恒为 {want}"
            );
        }
    }
    println!("B23_BATCH330_WAV_HEADER cases={} opt_levels=4", cases.len());
}

/// B23-R7（B23 第七轮；GAP-25/GL-11j 错编译检测体系化（批 331；向量时钟 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r7；exit code=返回值低 8 位）：
/// T1→**2**；T2→**2**；T3→**2**；T4→**1**；T5→**0**；T6→**1**；T7→**7**；T8→**1**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r7_vector_clock_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r7/T1_c0_after_e4.man", 2),
        ("b23r7/T2_c1_after_e5_b.man", 2),
        ("b23r7/T3_c0_after_e5.man", 2),
        ("b23r7/T4_hb_e4_e5.man", 1),
        ("b23r7/T5_hb_e4_e6.man", 0),
        ("b23r7/T6_hb_e6_e7.man", 1),
        ("b23r7/T7_sum_e7.man", 7),
        ("b23r7/T8_concurrent_e4_e6.man", 1),
        ("b23r7/T9_hb_e1_e8.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：向量时钟运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH331_VECTOR_CLOCK cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R8（B23 第八轮；GAP-25/GL-11j 错编译检测体系化（批 332；电梯调度 LOOK 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r8；exit code=返回值低 8 位）：
/// T1→**14**；T2→**7**；T3→**1**；T4→**4**；T5→**3**；T6→**10**；T7→**10**；T8→**7**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r8_elevator_look_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r8/T1_total_distance.man", 14),
        ("b23r8/T2_first_stop.man", 7),
        ("b23r8/T3_last_stop.man", 1),
        ("b23r8/T4_up_stops.man", 4),
        ("b23r8/T5_down_stops.man", 3),
        ("b23r8/T6_max_floor.man", 10),
        ("b23r8/T7_turn_floor.man", 10),
        ("b23r8/T8_stops_total.man", 7),
        ("b23r8/T9_served_all.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：电梯调度运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH332_ELEVATOR_LOOK cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R9（B23 第九轮；GAP-25/GL-11j 错编译检测体系化（批 333；DNS 缓存 TTL+LRU 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r9；exit code=返回值低 8 位）：
/// T1→**3**；T2→**9**；T3→**5**；T4→**1**；T5→**3**；T6→**9**；T7→**1**；T8→**0**；T9→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r9_dns_cache_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r9/T1_hits.man", 3),
        ("b23r9/T2_misses.man", 9),
        ("b23r9/T3_evictions.man", 5),
        ("b23r9/T4_expired.man", 1),
        ("b23r9/T5_final_count.man", 3),
        ("b23r9/T6_final_ip_sum.man", 9),
        ("b23r9/T7_final_has_A.man", 1),
        ("b23r9/T8_final_has_B.man", 0),
        ("b23r9/T9_first_evicted_ip.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：DNS 缓存运行值应恒为 {want}"
            );
        }
    }
    println!("B23_BATCH333_DNS_CACHE cases={} opt_levels=4", cases.len());
}

/// B23-R10（B23 第十轮；GAP-25/GL-11j 错编译检测体系化（批 334；段页式地址翻译 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r10；exit code=返回值低 8 位）：
/// T1→**9**；T2→**11**；T3→**9**；T4→**100**；T5→**1**；T6→**1**；T7→**3**；T8→**5**；T9→**4**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r10_segmented_paging_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r10/T1_frame_seg0_p2.man", 9),
        ("b23r10/T2_frame_seg1_p7.man", 11),
        ("b23r10/T3_frame_seg1_p15.man", 9),
        ("b23r10/T4_offset_of_va.man", 100),
        ("b23r10/T5_fault_seg0_p4.man", 1),
        ("b23r10/T6_fault_seg2.man", 1),
        ("b23r10/T7_fault_count.man", 3),
        ("b23r10/T8_frame_seg0_p0.man", 5),
        ("b23r10/T9_frame_seg1_p2.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：段页式翻译运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH334_SEGMENTED_PAGING cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R11（B23 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 335；Base58 编解码 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r11；exit code=返回值低 8 位）：
/// T1→**5**；T2→**50**；T3→**88**；T4→**155**；T5→**3**；T6→**49**；T7→**7**；T8→**57**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r11_base58_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r11/T1_len_1234.man", 5),
        ("b23r11/T2_first_char_1234.man", 50),
        ("b23r11/T3_last_char_1234.man", 88),
        ("b23r11/T4_char_sum_mod256.man", 155),
        ("b23r11/T5_len_001.man", 3),
        ("b23r11/T6_first_char_001.man", 49),
        ("b23r11/T7_len_hello.man", 7),
        ("b23r11/T8_first_char_hello.man", 57),
        ("b23r11/T9_roundtrip_ok.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Base58 运行值应恒为 {want}"
            );
        }
    }
    println!("B23_BATCH335_BASE58 cases={} opt_levels=4", cases.len());
}

/// B23-R12（B23 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 336；ChaCha20 轮函数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r12；exit code=返回值低 8 位）：
/// T1→**236**；T2→**30**；T3→**52**；T4→**191**；T5→**183**；T6→**74**；T7→**73**；T8→**3**；T9→**144**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r12_chacha20_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r12/T1_qr_a.man", 236),
        ("b23r12/T2_qr_b.man", 30),
        ("b23r12/T3_qr_c.man", 52),
        ("b23r12/T4_qr_d.man", 191),
        ("b23r12/T5_col_state1.man", 183),
        ("b23r12/T6_dbl_state0.man", 74),
        ("b23r12/T7_dbl_state15.man", 73),
        ("b23r12/T8_block0.man", 3),
        ("b23r12/T9_block_sum.man", 144),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：ChaCha20 轮函数运行值应恒为 {want}"
            );
        }
    }
    println!("B23_BATCH336_CHACHA20 cases={} opt_levels=4", cases.len());
}

/// B23-R13（B23 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 337；莫队算法 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r13；exit code=返回值低 8 位）：
/// T1→**3**；T2→**4**；T3→**3**；T4→**4**；T5→**18**；T6→**3**；T7→**4**；T8→**5**；T9→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r13_mos_algorithm_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r13/T1_ans_0_3.man", 3),
        ("b23r13/T2_ans_2_6.man", 4),
        ("b23r13/T3_ans_4_7.man", 3),
        ("b23r13/T4_ans_1_5.man", 4),
        ("b23r13/T5_sum_answers.man", 18),
        ("b23r13/T6_first_sorted_r.man", 3),
        ("b23r13/T7_max_answer.man", 4),
        ("b23r13/T8_n_queries.man", 5),
        ("b23r13/T9_last_answer.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：莫队运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH337_MOS_ALGORITHM cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R14（B23 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 338；2-SAT 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r14；exit code=返回值低 8 位）：
/// T1→**6**；T2→**8**；T3→**2**；T4→**1**；T5→**2**；T6→**1**；T7→**1**；T8→**0**；T9→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r14_two_sat_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r14/T1_nodes.man", 6),
        ("b23r14/T2_edges.man", 8),
        ("b23r14/T3_scc_count.man", 2),
        ("b23r14/T4_satisfiable.man", 1),
        ("b23r14/T5_first_satisfying.man", 2),
        ("b23r14/T6_unsat_flag.man", 1),
        ("b23r14/T7_unsat_scc_count.man", 1),
        ("b23r14/T8_contradiction_sat.man", 0),
        ("b23r14/T9_scc_size0.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：2-SAT 运行值应恒为 {want}"
            );
        }
    }
    println!("B23_BATCH338_2SAT cases={} opt_levels=4", cases.len());
}

/// B23-R15（B23 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 339；两阶段提交 2PC 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r15；exit code=返回值低 8 位）：
/// T1→**2**；T2→**3**；T3→**1**；T4→**5**；T5→**7**；T6→**4**；T7→**6**；T8→**1**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r15_two_phase_commit_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r15/T1_commits.man", 2),
        ("b23r15/T2_aborts.man", 3),
        ("b23r15/T3_timeouts.man", 1),
        ("b23r15/T4_txs.man", 5),
        ("b23r15/T5_prepared.man", 7),
        ("b23r15/T6_commit_idx_sum.man", 4),
        ("b23r15/T7_abort_idx_sum.man", 6),
        ("b23r15/T8_commit_flag_tx0.man", 1),
        ("b23r15/T9_abort_flag_tx2.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：2PC 运行值应恒为 {want}"
            );
        }
    }
    println!("B23_BATCH339_2PC cases={} opt_levels=4", cases.len());
}

/// B23-R16（B23 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 340；Diffie-Hellman 密钥交换 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r16；exit code=返回值低 8 位）：
/// T1→**8**；T2→**19**；T3→**2**；T4→**2**；T5→**1**；T6→**14**；T7→**14**；T8→**11**；T9→**39**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r16_diffie_hellman_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r16/T1_A.man", 8),
        ("b23r16/T2_B.man", 19),
        ("b23r16/T3_shared_alice.man", 2),
        ("b23r16/T4_shared_bob.man", 2),
        ("b23r16/T5_shared_equal.man", 1),
        ("b23r16/T6_AB_mod_p.man", 14),
        ("b23r16/T7_g_ab_mod_p.man", 14),
        ("b23r16/T8_A2.man", 11),
        ("b23r16/T9_shared2.man", 39),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Diffie-Hellman 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH340_DIFFIE_HELLMAN cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R17（B23 第十七轮；GAP-25/GL-11j 错编译检测体系化（批 341；ElGamal 加解密 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r17；exit code=返回值低 8 位）：
/// T1→**8**；T2→**10**；T3→**6**；T4→**19**；T5→**6**；T6→**4**；T7→**7**；T8→**1**；T9→**15**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r17_elgamal_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r17/T1_y.man", 8),
        ("b23r17/T2_c1.man", 10),
        ("b23r17/T3_s.man", 6),
        ("b23r17/T4_c2.man", 19),
        ("b23r17/T5_dec_shared.man", 6),
        ("b23r17/T6_inv.man", 4),
        ("b23r17/T7_m_dec.man", 7),
        ("b23r17/T8_roundtrip_ok.man", 1),
        ("b23r17/T9_c2_second.man", 15),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：ElGamal 运行值应恒为 {want}"
            );
        }
    }
    println!("B23_BATCH341_ELGAMAL cases={} opt_levels=4", cases.len());
}

/// B23-R18（B23 第十八轮；GAP-25/GL-11j 错编译检测体系化（批 342；令牌桶限流 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r18；exit code=返回值低 8 位）：
/// T1→**7**；T2→**2**；T3→**9**；T4→**0**；T5→**26**；T6→**2**；T7→**0**；T8→**1**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r18_token_bucket_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r18/T1_allowed.man", 7),
        ("b23r18/T2_denied.man", 2),
        ("b23r18/T3_requests.man", 9),
        ("b23r18/T4_final_tokens.man", 0),
        ("b23r18/T5_consumed.man", 26),
        ("b23r18/T6_first_denied_t.man", 2),
        ("b23r18/T7_tokens_after_t4.man", 0),
        ("b23r18/T8_allowed_t6.man", 1),
        ("b23r18/T9_denied_t7.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：令牌桶运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH342_TOKEN_BUCKET cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R19（B23 第十九轮；GAP-25/GL-11j 错编译检测体系化（批 343；熔断器状态机 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r19；exit code=返回值低 8 位）：
/// T1→**2**；T2→**7**；T3→**3**；T4→**3**；T5→**2**；T6→**1**；T7→**3**；T8→**0**；T9→**12**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r19_circuit_breaker_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r19/T1_successes.man", 2),
        ("b23r19/T2_failures.man", 7),
        ("b23r19/T3_rejected.man", 3),
        ("b23r19/T4_opens.man", 3),
        ("b23r19/T5_trials.man", 2),
        ("b23r19/T6_final_state.man", 1),
        ("b23r19/T7_first_open_t.man", 3),
        ("b23r19/T8_state_after_t5.man", 0),
        ("b23r19/T9_final_open_until.man", 12),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：熔断器运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH343_CIRCUIT_BREAKER cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R20（B23 第二十轮；GAP-25/GL-11j 错编译检测体系化（批 344；Merkle 树 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r20；exit code=返回值低 8 位）：
/// T1→**76**；T2→**135**；T3→**206**；T4→**75**；T5→**1**；T6→**1**；T7→**87**；T8→**4**；T9→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r20_merkle_tree_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r20/T1_leaf0.man", 76),
        ("b23r20/T2_leaf1.man", 135),
        ("b23r20/T3_internal0.man", 206),
        ("b23r20/T4_root.man", 75),
        ("b23r20/T5_verify_proof.man", 1),
        ("b23r20/T6_tamper_detect.man", 1),
        ("b23r20/T7_tampered_root.man", 87),
        ("b23r20/T8_num_leaves.man", 4),
        ("b23r20/T9_leaf3.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Merkle 树运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH344_MERKLE_TREE cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R21（B23 第二十一轮；GAP-25/GL-11j 错编译检测体系化（批 345；死锁检测 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r21；exit code=返回值低 8 位）：
/// T1→**3**；T2→**3**；T3→**1**；T4→**2**；T5→**2**；T6→**0**；T7→**0**；T8→**3**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r21_deadlock_detection_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r21/T1_A_deadlocked.man", 3),
        ("b23r21/T2_A_cycle_len.man", 3),
        ("b23r21/T3_A_has_cycle.man", 1),
        ("b23r21/T4_B_deadlocked.man", 2),
        ("b23r21/T5_B_cycle_len.man", 2),
        ("b23r21/T6_C_has_cycle.man", 0),
        ("b23r21/T7_C_deadlocked.man", 0),
        ("b23r21/T8_A_deadlocked_sum.man", 3),
        ("b23r21/T9_B_deadlocked_sum.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：死锁检测运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH345_DEADLOCK_DETECTION cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R22（B23 第二十二轮；GAP-25/GL-11j 错编译检测体系化（批 346；桥与割点 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r22；exit code=返回值低 8 位）：
/// T1→**1**；T2→**2**；T3→**3**；T4→**2**；T5→**5**；T6→**1**；T7→**1**；T8→**0**；T9→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r22_bridges_cut_vertices_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r22/T1_bridges.man", 1),
        ("b23r22/T2_bridge_u.man", 2),
        ("b23r22/T3_bridge_v.man", 3),
        ("b23r22/T4_cut_vertices.man", 2),
        ("b23r22/T5_cut_sum.man", 5),
        ("b23r22/T6_components.man", 1),
        ("b23r22/T7_connected.man", 1),
        ("b23r22/T8_cut_vertex_0.man", 0),
        ("b23r22/T9_comps_no2.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：桥/割点运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH346_BRIDGES_CUT_VERTICES cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R23（B23 第二十三轮；GAP-25/GL-11j 错编译检测体系化（批 347；多级反馈队列 MLFQ 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r23；exit code=返回值低 8 位）：
/// T1→**11**；T2→**11**；T3→**8**；T4→**9**；T5→**4**；T6→**15**；T7→**8**；T8→**6**；T9→**6**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r23_mlfq_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r23/T1_makespan.man", 11),
        ("b23r23/T2_fin_p0.man", 11),
        ("b23r23/T3_fin_p1.man", 8),
        ("b23r23/T4_fin_p2.man", 9),
        ("b23r23/T5_fin_p3.man", 4),
        ("b23r23/T6_sum_wait.man", 15),
        ("b23r23/T7_switches.man", 8),
        ("b23r23/T8_first_run_sum.man", 6),
        ("b23r23/T9_wait_p0.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：MLFQ 运行值应恒为 {want}"
            );
        }
    }
    println!("B23_BATCH347_MLFQ cases={} opt_levels=4", cases.len());
}

/// B23-R24（B23 第二十四轮；GAP-25/GL-11j 错编译检测体系化（批 348；树的直径与中心 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r24；exit code=返回值低 8 位）：
/// T1→**4**；T2→**5**；T3→**2**；T4→**2**；T5→**1**；T6→**3**；T7→**2**；T8→**4**；T9→**11**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r24_tree_diameter_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r24/T1_diameter.man", 4),
        ("b23r24/T2_end_a.man", 5),
        ("b23r24/T3_end_b.man", 2),
        ("b23r24/T4_radius.man", 2),
        ("b23r24/T5_center.man", 1),
        ("b23r24/T6_ecc_0.man", 3),
        ("b23r24/T7_ecc_center.man", 2),
        ("b23r24/T8_n_leaves.man", 4),
        ("b23r24/T9_path_sum.man", 11),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：树直径运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH348_TREE_DIAMETER cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R25（B23 第二十五轮；GAP-25/GL-11j 错编译检测体系化（批 349；Booth 最小表示法 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r25；exit code=返回值低 8 位）：
/// T1→**1**；T2→**3**；T3→**0**；T4→**97**；T5→**98**；T6→**97**；T7→**99**；T8→**135**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r25_booth_min_rotation_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r25/T1_idx_caba.man", 1),
        ("b23r25/T2_idx_baca.man", 3),
        ("b23r25/T3_idx_aaaa.man", 0),
        ("b23r25/T4_first_caba.man", 97),
        ("b23r25/T5_second_caba.man", 98),
        ("b23r25/T6_third_caba.man", 97),
        ("b23r25/T7_fourth_caba.man", 99),
        ("b23r25/T8_sum_minrot_mod256.man", 135),
        ("b23r25/T9_check_abac.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Booth 最小表示运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH349_BOOTH_MIN_ROTATION cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R26（B23 第二十六轮；GAP-25/GL-11j 错编译检测体系化（批 350；回文自动机 Eertree 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r26；exit code=返回值低 8 位）：
/// T1→**7**；T2→**5**；T3→**5**；T4→**9**；T5→**3**；T6→**6**；T7→**4**；T8→**4**；T9→**6**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r26_eertree_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r26/T1_states_ababa.man", 7),
        ("b23r26/T2_distinct_ababa.man", 5),
        ("b23r26/T3_lnlast_ababa.man", 5),
        ("b23r26/T4_total_ababa.man", 9),
        ("b23r26/T5_link_last_len_ababa.man", 3),
        ("b23r26/T6_states_abba.man", 6),
        ("b23r26/T7_distinct_abba.man", 4),
        ("b23r26/T8_lnlast_abba.man", 4),
        ("b23r26/T9_total_abba.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Eertree 运行值应恒为 {want}"
            );
        }
    }
    println!("B23_BATCH350_EERTREE cases={} opt_levels=4", cases.len());
}

/// B23-R27（B23 第二十七轮；GAP-25/GL-11j 错编译检测体系化（批 351；稳定婚姻 Gale-Shapley 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r27；exit code=返回值低 8 位）：
/// T1→**1**；T2→**0**；T3→**2**；T4→**7**；T5→**0**；T6→**1**；T7→**4**；T8→**2**；T9→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r27_stable_matching_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r27/T1_wife_m0.man", 1),
        ("b23r27/T2_wife_m1.man", 0),
        ("b23r27/T3_wife_m2.man", 2),
        ("b23r27/T4_proposals.man", 7),
        ("b23r27/T5_blocking.man", 0),
        ("b23r27/T6_stable.man", 1),
        ("b23r27/T7_men_rank_sum.man", 4),
        ("b23r27/T8_women_rank_sum.man", 2),
        ("b23r27/T9_matched.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Gale-Shapley 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH351_STABLE_MATCHING cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R28（B23 第二十八轮；GAP-25/GL-11j 错编译检测体系化（批 352；椭圆曲线点加/倍点/标量乘 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r28；exit code=返回值低 8 位）：
/// T1→**6**；T2→**19**；T3→**3**；T4→**13**；T5→**28**；T6→**11**；T7→**3**；T8→**3**；T9→**22**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r28_elliptic_curve_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r28/T1_2G_x.man", 6),
        ("b23r28/T2_2G_y.man", 19),
        ("b23r28/T3_3G_x.man", 3),
        ("b23r28/T4_3G_y.man", 13),
        ("b23r28/T5_order.man", 28),
        ("b23r28/T6_7G_x.man", 11),
        ("b23r28/T7_7G_y.man", 3),
        ("b23r28/T8_G_plus_2G_x.man", 3),
        ("b23r28/T9_negG_y.man", 22),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：椭圆曲线运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH352_ELLIPTIC_CURVE cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R29（B23 第二十九轮；GAP-25/GL-11j 错编译检测体系化（批 353；左偏树/可并堆 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r29；exit code=返回值低 8 位）：
/// T1→**1**；T2→**6**；T3→**1**；T4→**2**；T5→**3**；T6→**5**；T7→**7**；T8→**8**；T9→**26**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r29_leftist_heap_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r29/T1_root_val.man", 1),
        ("b23r29/T2_n_nodes.man", 6),
        ("b23r29/T3_pop0.man", 1),
        ("b23r29/T4_pop1.man", 2),
        ("b23r29/T5_pop2.man", 3),
        ("b23r29/T6_pop3.man", 5),
        ("b23r29/T7_pop4.man", 7),
        ("b23r29/T8_pop5.man", 8),
        ("b23r29/T9_pop_sum.man", 26),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：左偏树运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH353_LEFTIST_HEAP cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R30（B23 第三十轮 / 30/40 里程碑；GAP-25/GL-11j 错编译检测体系化（批 354；Bresenham 直线光栅化 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r30；exit code=返回值低 8 位）：
/// T1→**8**；T2→**28**；T3→**12**；T4→**3**；T5→**1**；T6→**8**；T7→**12**；T8→**6**；T9→**8**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r30_bresenham_line_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r30/T1_n_7_3.man", 8),
        ("b23r30/T2_sumx_7_3.man", 28),
        ("b23r30/T3_sumy_7_3.man", 12),
        ("b23r30/T4_pt3_x.man", 3),
        ("b23r30/T5_pt3_y.man", 1),
        ("b23r30/T6_n_3_7.man", 8),
        ("b23r30/T7_sumx_3_7.man", 12),
        ("b23r30/T8_n_vert.man", 6),
        ("b23r30/T9_sumy_neg.man", 8),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Bresenham 运行值应恒为 {want}"
            );
        }
    }
    println!("B23_BATCH354_BRESENHAM cases={} opt_levels=4", cases.len());
}

/// B23-R31（B23 第三十一轮；GAP-25/GL-11j 错编译检测体系化（批 355；Sutherland-Hodgman 多边形裁剪 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r31；exit code=返回值低 8 位）：
/// T1→**7**；T2→**4**；T3→**0**；T4→**10**；T5→**6**；T6→**33**；T7→**33**；T8→**148**；T9→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r31_polygon_clipping_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r31/T1_n.man", 7),
        ("b23r31/T2_v0_x.man", 4),
        ("b23r31/T3_v0_y.man", 0),
        ("b23r31/T4_v2_x.man", 10),
        ("b23r31/T5_v2_y.man", 6),
        ("b23r31/T6_sumx.man", 33),
        ("b23r31/T7_sumy.man", 33),
        ("b23r31/T8_area2.man", 148),
        ("b23r31/T9_v4_x.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：多边形裁剪运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH355_POLYGON_CLIPPING cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R32（B23 第三十二轮；GAP-25/GL-11j 错编译检测体系化（批 356；中点圆光栅化 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r32；exit code=返回值低 8 位）：
/// T1→**28**；T2→**4**；T3→**5**；T4→**16**；T5→**3**；T6→**3**；T7→**4**；T8→**13**；T9→**9**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r32_midpoint_circle_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r32/T1_n_r5.man", 28),
        ("b23r32/T2_oct_len_r5.man", 4),
        ("b23r32/T3_maxx_r5.man", 5),
        ("b23r32/T4_n_r3.man", 16),
        ("b23r32/T5_oct_len_r3.man", 3),
        ("b23r32/T6_oct_last_x_r5.man", 3),
        ("b23r32/T7_oct_last_y_r5.man", 4),
        ("b23r32/T8_xgt0_r5.man", 13),
        ("b23r32/T9_xge0_r3.man", 9),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：中点圆运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH356_MIDPOINT_CIRCLE cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R33（B23 第三十三轮；GAP-25/GL-11j 错编译检测体系化（批 357；罗马数字转换 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r33；exit code=返回值低 8 位）：
/// T1→**7**；T2→**6**；T3→**2**；T4→**202**；T5→**232**；T6→**188**；T7→**1**；T8→**1**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r33_roman_numerals_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r33/T1_len_1994.man", 7),
        ("b23r33/T2_len_2024.man", 6),
        ("b23r33/T3_len_4.man", 2),
        ("b23r33/T4_from_1994_mod256.man", 202),
        ("b23r33/T5_from_2024_mod256.man", 232),
        ("b23r33/T6_from_444_mod256.man", 188),
        ("b23r33/T7_match_known.man", 1),
        ("b23r33/T8_len_match.man", 1),
        ("b23r33/T9_invalid_IIII.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：罗马数字运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH357_ROMAN_NUMERALS cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R34（B23 第三十四轮；GAP-25/GL-11j 错编译检测体系化（批 358；摩斯电码位编码 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r34；exit code=返回值低 8 位）：
/// T1→**9**；T2→**6**；T3→**3**；T4→**5**；T5→**63**；T6→**5**；T7→**16**；T8→**11**；T9→**5**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r34_morse_code_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r34/T1_sym_sos.man", 9),
        ("b23r34/T2_dots_sos.man", 6),
        ("b23r34/T3_dashes_sos.man", 3),
        ("b23r34/T4_code_A.man", 5),
        ("b23r34/T5_code_0.man", 63),
        ("b23r34/T6_len_0.man", 5),
        ("b23r34/T7_len_hello.man", 16),
        ("b23r34/T8_dots_hello.man", 11),
        ("b23r34/T9_dashes_hello.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：摩斯电码运行值应恒为 {want}"
            );
        }
    }
    println!("B23_BATCH358_MORSE_CODE cases={} opt_levels=4", cases.len());
}

/// B23-R35（B23 第三十五轮；GAP-25/GL-11j 错编译检测体系化（批 359；漏桶限流 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r35；exit code=返回值低 8 位）：
/// T1→**4**；T2→**2**；T3→**4**；T4→**9**；T5→**6**；T6→**5**；T7→**1**；T8→**3**；T9→**4**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r35_leaky_bucket_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r35/T1_accepted.man", 4),
        ("b23r35/T2_rejected.man", 2),
        ("b23r35/T3_final_water.man", 4),
        ("b23r35/T4_accepted_vol.man", 9),
        ("b23r35/T5_rejected_vol.man", 6),
        ("b23r35/T6_max_water.man", 5),
        ("b23r35/T7_first_reject_t.man", 1),
        ("b23r35/T8_water_t3.man", 3),
        ("b23r35/T9_max_water_t.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：漏桶限流运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH359_LEAKY_BUCKET cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R36（B23 第三十六轮；GAP-25/GL-11j 错编译检测体系化（批 360；Playfair 双字母密码 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r36；exit code=返回值低 8 位）：
/// T1→**12**；T2→**71**；T3→**65**；T4→**84**；T5→**65**；T6→**154**；T7→**77**；T8→**71**；T9→**6**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r36_playfair_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r36/T1_ct_len.man", 12),
        ("b23r36/T2_ct0.man", 71),
        ("b23r36/T3_ct1.man", 65),
        ("b23r36/T4_ct2.man", 84),
        ("b23r36/T5_ct_last.man", 65),
        ("b23r36/T6_ct_sum_mod256.man", 154),
        ("b23r36/T7_sq_0_0.man", 77),
        ("b23r36/T8_sq_2_2.man", 71),
        ("b23r36/T9_pairs.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Playfair 运行值应恒为 {want}"
            );
        }
    }
    println!("B23_BATCH360_PLAYFAIR cases={} opt_levels=4", cases.len());
}

/// B23-R37（B23 第三十七轮；GAP-25/GL-11j 错编译检测体系化（批 361；拜占庭将军 OM(1) 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r37；exit code=返回值低 8 位）：
/// T1→**1**；T2→**0**；T3→**1**；T4→**1**；T5→**0**；T6→**1**；T7→**1**；T8→**1**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r37_byzantine_om1_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r37/T1_A_d1.man", 1),
        ("b23r37/T2_A_d2.man", 0),
        ("b23r37/T3_A_d3.man", 1),
        ("b23r37/T4_A_loyal_agree.man", 1),
        ("b23r37/T5_A_all_agree.man", 0),
        ("b23r37/T6_B_d1.man", 1),
        ("b23r37/T7_B_d2.man", 1),
        ("b23r37/T8_B_d3.man", 1),
        ("b23r37/T9_B_all_agree.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：拜占庭 OM(1) 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH361_BYZANTINE_OM1 cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R38（B23 第三十八轮；GAP-25/GL-11j 错编译检测体系化（批 362；带权区间调度 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r38；exit code=返回值低 8 位）：
/// T1→**23**；T2→**4**；T3→**17**；T4→**24**；T5→**9**；T6→**17**；T7→**2**；T8→**3**；T9→**10**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r38_weighted_interval_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r38/T1_max_weight.man", 23),
        ("b23r38/T2_count_selected.man", 4),
        ("b23r38/T3_sum_starts_sel.man", 17),
        ("b23r38/T4_sum_ends_sel.man", 24),
        ("b23r38/T5_dp1.man", 9),
        ("b23r38/T6_dp3.man", 17),
        ("b23r38/T7_p3.man", 2),
        ("b23r38/T8_first_sel_end.man", 3),
        ("b23r38/T9_last_sel_end.man", 10),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：带权区间调度运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH362_WEIGHTED_INTERVAL cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R39（B23 第三十九轮；GAP-25/GL-11j 错编译检测体系化（批 363；蓄水池抽样 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r39；exit code=返回值低 8 位）：
/// T1→**6**；T2→**2**；T3→**2**；T4→**8**；T5→**1**；T6→**0**；T7→**113**；T8→**126**；T9→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r39_reservoir_sampling_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r39/T1_res0.man", 6),
        ("b23r39/T2_res1.man", 2),
        ("b23r39/T3_rep.man", 2),
        ("b23r39/T4_sum.man", 8),
        ("b23r39/T5_j_at_i2.man", 1),
        ("b23r39/T6_j_at_i6.man", 0),
        ("b23r39/T7_seed_last_mod256.man", 113),
        ("b23r39/T8_seed2_mod256.man", 126),
        ("b23r39/T9_res_size.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：蓄水池抽样运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH363_RESERVOIR_SAMPLING cases={} opt_levels=4",
        cases.len()
    );
}

/// B23-R40（B23 第四十轮 / 40/40 收口；GAP-25/GL-11j 错编译检测体系化（批 364；Miller-Rabin 素性测试 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b23r40；exit code=返回值低 8 位）：
/// T1→**1**；T2→**0**；T3→**0**；T4→**0**；T5→**1**；T6→**1**；T7→**1**；T8→**4**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B23 非 B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b23_r40_miller_rabin_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b23r40/T1_prime_97.man", 1),
        ("b23r40/T2_prime_561.man", 0),
        ("b23r40/T3_prime_1105.man", 0),
        ("b23r40/T4_prime_2047.man", 0),
        ("b23r40/T5_prime_1009.man", 1),
        ("b23r40/T6_fermat_561_b2.man", 1),
        ("b23r40/T7_fermat_97_b2.man", 1),
        ("b23r40/T8_witnesses_561.man", 4),
        ("b23r40/T9_prime_1729.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Miller-Rabin 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B23_BATCH364_MILLER_RABIN cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R1（B24 第一轮；GAP-25/GL-11j 错编译检测体系化（批 365；Myers diff 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r1；exit code=返回值低 8 位）：
/// T1→**5**；T2→**7**；T3→**6**；T4→**4**；T5→**4**；T6→**1**；T7→**2**；T8→**5**；T9→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r1_myers_diff_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r1/T1_D.man", 5),
        ("b24r1/T2_lenA.man", 7),
        ("b24r1/T3_lenB.man", 6),
        ("b24r1/T4_matches.man", 4),
        ("b24r1/T5_dp_edit.man", 4),
        ("b24r1/T6_v_d1_k1.man", 1),
        ("b24r1/T7_v_d2_k0.man", 2),
        ("b24r1/T8_v_d3_k1.man", 5),
        ("b24r1/T9_v_d2_k2.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Myers diff 运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH365_MYERS_DIFF cases={} opt_levels=4", cases.len());
}

/// B24-R2（B24 第二轮；GAP-25/GL-11j 错编译检测体系化（批 366；倒排索引 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r2；exit code=返回值低 8 位）：
/// T1→**5**；T2→**3**；T3→**2**；T4→**2**；T5→**1**；T6→**2**；T7→**1**；T8→**0**；T9→**9**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r2_inverted_index_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r2/T1_terms.man", 5),
        ("b24r2/T2_docs.man", 3),
        ("b24r2/T3_post_cat.man", 2),
        ("b24r2/T4_post_the.man", 2),
        ("b24r2/T5_and_cat_dog.man", 1),
        ("b24r2/T6_and_the_sat.man", 2),
        ("b24r2/T7_and_cat_sat.man", 1),
        ("b24r2/T8_first_post_cat.man", 0),
        ("b24r2/T9_total_postings.man", 9),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：倒排索引运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH366_INVERTED_INDEX cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R3（B24 第三轮；GAP-25/GL-11j 错编译检测体系化（批 367；时间轮定时器 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r3；exit code=返回值低 8 位）：
/// T1→**4**；T2→**3**；T3→**3**；T4→**10**；T5→**28**；T6→**4**；T7→**9**；T8→**12**；T9→**2**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r3_timing_wheel_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r3/T1_expired.man", 4),
        ("b24r3/T2_first_t.man", 3),
        ("b24r3/T3_first_id.man", 3),
        ("b24r3/T4_sum_id.man", 10),
        ("b24r3/T5_sum_t.man", 28),
        ("b24r3/T6_A_t.man", 4),
        ("b24r3/T7_B_t.man", 9),
        ("b24r3/T8_D_t.man", 12),
        ("b24r3/T9_slot4_count.man", 2),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：时间轮运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH367_TIMING_WHEEL cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R4（B24 第四轮；GAP-25/GL-11j 错编译检测体系化（批 368；Brainfuck 解释器 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r4；exit code=返回值低 8 位）：
/// T1→**12**；T2→**1**；T3→**32**；T4→**13**；T5→**8**；T6→**33**；T7→**0**；T8→**1**；T9→**9**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r4_brainfuck_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r4/T1_A_c1.man", 12),
        ("b24r4/T2_A_ptr.man", 1),
        ("b24r4/T3_A_steps.man", 32),
        ("b24r4/T4_A_len.man", 13),
        ("b24r4/T5_B_c1.man", 8),
        ("b24r4/T6_B_steps.man", 33),
        ("b24r4/T7_B_ptr.man", 0),
        ("b24r4/T8_C_c1.man", 1),
        ("b24r4/T9_C_steps.man", 9),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Brainfuck 运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH368_BRAINFUCK cases={} opt_levels=4", cases.len());
}

/// B24-R5（B24 第五轮；GAP-25/GL-11j 错编译检测体系化（批 369；仿射密码 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r5；exit code=返回值低 8 位）：
/// T1→**73**；T2→**72**；T3→**87**；T4→**21**；T5→**14**；T6→**1**；T7→**201**；T8→**6**；T9→**65**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r5_affine_cipher_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r5/T1_c0.man", 73),
        ("b24r5/T2_c1.man", 72),
        ("b24r5/T3_c3.man", 87),
        ("b24r5/T4_inva.man", 21),
        ("b24r5/T5_invb.man", 14),
        ("b24r5/T6_roundtrip.man", 1),
        ("b24r5/T7_ct_sum_mod256.man", 201),
        ("b24r5/T8_len.man", 6),
        ("b24r5/T9_dec_first.man", 65),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：仿射密码运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH369_AFFINE_CIPHER cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R6（B24 第六轮；GAP-25/GL-11j 错编译检测体系化（批 370；下一个排列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r6；exit code=返回值低 8 位）：
/// T1→**6**；T2→**213**；T3→**3**；T4→**1**；T5→**123**；T6→**132**；T7→**231**；T8→**1**；T9→**4**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r6_next_permutation_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r6/T1_count.man", 6),
        ("b24r6/T2_step2.man", 213),
        ("b24r6/T3_step4_first.man", 3),
        ("b24r6/T4_step5_last.man", 1),
        ("b24r6/T5_wrap_first.man", 123),
        ("b24r6/T6_step1.man", 132),
        ("b24r6/T7_step3.man", 231),
        ("b24r6/T8_wrap_flag.man", 1),
        ("b24r6/T9_rank_312.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：下一个排列运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH370_NEXT_PERMUTATION cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R7（B24 第七轮；GAP-25/GL-11j 错编译检测体系化（批 371；栅栏密码 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r7；exit code=返回值低 8 位）：
/// T1→**25**；T2→**87**；T3→**69**；T4→**84**；T5→**78**；T6→**50**；T7→**7**；T8→**12**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r7_rail_fence_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r7/T1_len.man", 25),
        ("b24r7/T2_ct0.man", 87),
        ("b24r7/T3_ct1.man", 69),
        ("b24r7/T4_ct5.man", 84),
        ("b24r7/T5_ct_last.man", 78),
        ("b24r7/T6_sum_mod256.man", 50),
        ("b24r7/T7_rail0_cnt.man", 7),
        ("b24r7/T8_rail1_cnt.man", 12),
        ("b24r7/T9_roundtrip.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：栅栏密码运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH371_RAIL_FENCE cases={} opt_levels=4", cases.len());
}

/// B24-R8（B24 第八轮；GAP-25/GL-11j 错编译检测体系化（批 372；培根密码 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r8；exit code=返回值低 8 位）：
/// T1→**25**；T2→**8**；T3→**1**；T4→**0**；T5→**2**；T6→**14**；T7→**13**；T8→**66**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r8_bacon_cipher_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r8/T1_bits_len.man", 25),
        ("b24r8/T2_ones.man", 8),
        ("b24r8/T3_code_B.man", 1),
        ("b24r8/T4_code_A.man", 0),
        ("b24r8/T5_code_C.man", 2),
        ("b24r8/T6_code_O.man", 14),
        ("b24r8/T7_code_N.man", 13),
        ("b24r8/T8_decode_first.man", 66),
        ("b24r8/T9_roundtrip.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：培根密码运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH372_BACON_CIPHER cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R9（B24 第九轮；GAP-25/GL-11j 错编译检测体系化（批 373；海明码 Hamming(7,4) 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r9；exit code=返回值低 8 位）：
/// T1→**51**；T2→**0**；T3→**1**；T4→**0**；T5→**5**；T6→**51**；T7→**11**；T8→**0**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r9_hamming_code_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r9/T1_code.man", 51),
        ("b24r9/T2_p1.man", 0),
        ("b24r9/T3_p2.man", 1),
        ("b24r9/T4_p4.man", 0),
        ("b24r9/T5_syn_flip5.man", 5),
        ("b24r9/T6_corrected.man", 51),
        ("b24r9/T7_data.man", 11),
        ("b24r9/T8_syn_none.man", 0),
        ("b24r9/T9_detected.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：海明码运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH373_HAMMING_CODE cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R10（B24 第十轮 / 10/40 里程碑；GAP-25/GL-11j 错编译检测体系化（批 374；康托展开 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r10；exit code=返回值低 8 位）：
/// T1→**13**；T2→**0**；T3→**23**；T4→**3**；T5→**1**；T6→**4**；T7→**2**；T8→**10**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r10_cantor_expansion_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r10/T1_rank_3142.man", 13),
        ("b24r10/T2_rank_1234.man", 0),
        ("b24r10/T3_rank_4321.man", 23),
        ("b24r10/T4_unrank_13_0.man", 3),
        ("b24r10/T5_unrank_13_1.man", 1),
        ("b24r10/T6_unrank_13_2.man", 4),
        ("b24r10/T7_unrank_13_3.man", 2),
        ("b24r10/T8_rank_2413.man", 10),
        ("b24r10/T9_roundtrip.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：康托展开运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH374_CANTOR_EXPANSION cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R11（B24 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 375；数根与加法持久性 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r11；exit code=返回值低 8 位）：
/// T1→**2**；T2→**3**；T3→**9**；T4→**2**；T5→**0**；T6→**0**；T7→**3**；T8→**1**；T9→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r11_digital_root_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r11/T1_dr_9875.man", 2),
        ("b24r11/T2_pers_9875.man", 3),
        ("b24r11/T3_dr_999.man", 9),
        ("b24r11/T4_pers_999.man", 2),
        ("b24r11/T5_dr_0.man", 0),
        ("b24r11/T6_pers_0.man", 0),
        ("b24r11/T7_dr_123456.man", 3),
        ("b24r11/T8_dr_199.man", 1),
        ("b24r11/T9_pers_199.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数根运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH375_DIGITAL_ROOT cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R12（B24 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 376；24 点游戏 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r12；exit code=返回值低 8 位）：
/// T1→**4**；T2→**242**；T3→**24**；T4→**100**；T5→**16**；T6→**1**；T7→**0**；T8→**0**；T9→**131**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r12_24_game_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r12/T1_cnt_3388.man", 4),
        ("b24r12/T2_cnt_1234.man", 242),
        ("b24r12/T3_cnt_5555.man", 24),
        ("b24r12/T4_cnt_2346.man", 100),
        ("b24r12/T5_cnt_7733.man", 16),
        ("b24r12/T6_cnt_1346.man", 1),
        ("b24r12/T7_cnt_1111.man", 0),
        ("b24r12/T8_cnt_9999.man", 0),
        ("b24r12/T9_total_mod256.man", 131),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：24 点游戏运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH376_24_GAME cases={} opt_levels=4", cases.len());
}

/// B24-R13（B24 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 377；快乐数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r13；exit code=返回值低 8 位）：
/// T1→**1**；T2→**4**；T3→**1**；T4→**5**；T5→**0**；T6→**1**；T7→**1**；T8→**1**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r13_happy_number_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r13/T1_happy_19.man", 1),
        ("b24r13/T2_steps_19.man", 4),
        ("b24r13/T3_happy_7.man", 1),
        ("b24r13/T4_steps_7.man", 5),
        ("b24r13/T5_happy_2.man", 0),
        ("b24r13/T6_happy_1.man", 1),
        ("b24r13/T7_happy_100.man", 1),
        ("b24r13/T8_steps_100.man", 1),
        ("b24r13/T9_happy_999.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：快乐数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH377_HAPPY_NUMBER cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R14（B24 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 378；波利比奥斯方阵 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r14；exit code=返回值低 8 位）：
/// T1→**10**；T2→**2**；T3→**3**；T4→**1**；T5→**5**；T6→**26**；T7→**23**；T8→**34**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r14_polybius_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r14/T1_len.man", 10),
        ("b24r14/T2_d0.man", 2),
        ("b24r14/T3_d1.man", 3),
        ("b24r14/T4_d2.man", 1),
        ("b24r14/T5_d3.man", 5),
        ("b24r14/T6_sum.man", 26),
        ("b24r14/T7_pair0.man", 23),
        ("b24r14/T8_last_pair.man", 34),
        ("b24r14/T9_roundtrip.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：波利比奥斯方阵运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH378_POLYBIUS cases={} opt_levels=4", cases.len());
}

/// B24-R15（B24 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 379；水仙花数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r15；exit code=返回值低 8 位）：
/// T1→**1**；T2→**1**；T3→**1**；T4→**1**；T5→**0**；T6→**4**；T7→**21**；T8→**153**；T9→**151**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r15_armstrong_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r15/T1_is_153.man", 1),
        ("b24r15/T2_is_370.man", 1),
        ("b24r15/T3_is_371.man", 1),
        ("b24r15/T4_is_407.man", 1),
        ("b24r15/T5_is_123.man", 0),
        ("b24r15/T6_count_3digit.man", 4),
        ("b24r15/T7_sum_mod256.man", 21),
        ("b24r15/T8_first.man", 153),
        ("b24r15/T9_last_mod256.man", 151),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：水仙花数运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH379_ARMSTRONG cases={} opt_levels=4", cases.len());
}

/// B24-R16（B24 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 380；卡布列克常数 6174 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r16；exit code=返回值低 8 位）：
/// T1→**3**；T2→**5**；T3→**0**；T4→**5**；T5→**7**；T6→**0**；T7→**7**；T8→**31**；T9→**7**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r16_kaprekar_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r16/T1_steps_3524.man", 3),
        ("b24r16/T2_steps_2111.man", 5),
        ("b24r16/T3_steps_6174.man", 0),
        ("b24r16/T4_steps_1000.man", 5),
        ("b24r16/T5_steps_9831.man", 7),
        ("b24r16/T6_reach_1111.man", 0),
        ("b24r16/T7_max_steps.man", 7),
        ("b24r16/T8_reach_count.man", 31),
        ("b24r16/T9_steps_2005.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：卡布列克 6174 运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH380_KAPREKAR cases={} opt_levels=4", cases.len());
}

/// B24-R17（B24 第十七轮；GAP-25/GL-11j 错编译检测体系化（批 381；Collatz 角谷序列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r17；exit code=返回值低 8 位）：
/// T1→**8**；T2→**16**；T3→**19**；T4→**111**；T5→**16**；T6→**118**；T7→**178**；T8→**0**；T9→**20**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r17_collatz_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r17/T1_steps_6.man", 8),
        ("b24r17/T2_steps_7.man", 16),
        ("b24r17/T3_steps_9.man", 19),
        ("b24r17/T4_steps_27.man", 111),
        ("b24r17/T5_peak_27_mod256.man", 16),
        ("b24r17/T6_steps_97.man", 118),
        ("b24r17/T7_steps_871.man", 178),
        ("b24r17/T8_steps_1.man", 0),
        ("b24r17/T9_peak_871_mod256.man", 20),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Collatz 运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH381_COLLATZ cases={} opt_levels=4", cases.len());
}

/// B24-R18（B24 第十八轮；GAP-25/GL-11j 错编译检测体系化（批 382；完全数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r18；exit code=返回值低 8 位）：
/// T1→**1**；T2→**1**；T3→**1**；T4→**1**；T5→**0**；T6→**4**；T7→**210**；T8→**6**；T9→**192**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r18_perfect_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r18/T1_is_6.man", 1),
        ("b24r18/T2_is_28.man", 1),
        ("b24r18/T3_is_496.man", 1),
        ("b24r18/T4_is_8128.man", 1),
        ("b24r18/T5_is_12.man", 0),
        ("b24r18/T6_count.man", 4),
        ("b24r18/T7_sum_mod256.man", 210),
        ("b24r18/T8_first.man", 6),
        ("b24r18/T9_last_mod256.man", 192),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：完全数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH382_PERFECT_NUMBERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R19（B24 第十九轮；GAP-25/GL-11j 错编译检测体系化（批 383；自守数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r19；exit code=返回值低 8 位）：
/// T1→**1**；T2→**1**；T3→**1**；T4→**1**；T5→**1**；T6→**0**；T7→**8**；T8→**250**；T9→**160**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r19_automorphic_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r19/T1_is_1.man", 1),
        ("b24r19/T2_is_5.man", 1),
        ("b24r19/T3_is_6.man", 1),
        ("b24r19/T4_is_25.man", 1),
        ("b24r19/T5_is_76.man", 1),
        ("b24r19/T6_is_10.man", 0),
        ("b24r19/T7_count.man", 8),
        ("b24r19/T8_sum_mod256.man", 250),
        ("b24r19/T9_last_mod256.man", 160),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：自守数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH383_AUTOMORPHIC cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R20（B24 第二十轮 / 20/40 里程碑；GAP-25/GL-11j 错编译检测体系化（批 384；乘法持久性 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r20；exit code=返回值低 8 位）：
/// T1→**3**；T2→**4**；T3→**5**；T4→**2**；T5→**1**；T6→**0**；T7→**11**；T8→**6**；T9→**174**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r20_multiplicative_persistence_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r20/T1_mpers_39.man", 3),
        ("b24r20/T2_mpers_77.man", 4),
        ("b24r20/T3_mpers_679.man", 5),
        ("b24r20/T4_mpers_25.man", 2),
        ("b24r20/T5_mpers_10.man", 1),
        ("b24r20/T6_mpers_0.man", 0),
        ("b24r20/T7_mpers_big.man", 11),
        ("b24r20/T8_max_10000.man", 6),
        ("b24r20/T9_sum_1_100_mod256.man", 174),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：乘法持久性运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH384_MULTIPLICATIVE_PERSISTENCE cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R21（B24 第二十一轮；GAP-25/GL-11j 错编译检测体系化（批 385；亲和数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r21；exit code=返回值低 8 位）：
/// T1→**28**；T2→**220**；T3→**186**；T4→**160**；T5→**5**；T6→**138**；T7→**220**；T8→**224**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r21_amicable_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r21/T1_sdiv220_mod256.man", 28),
        ("b24r21/T2_sdiv_284.man", 220),
        ("b24r21/T3_sdiv1184_mod256.man", 186),
        ("b24r21/T4_sdiv1210_mod256.man", 160),
        ("b24r21/T5_count_pairs.man", 5),
        ("b24r21/T6_sum_mod256.man", 138),
        ("b24r21/T7_min.man", 220),
        ("b24r21/T8_max_mod256.man", 224),
        ("b24r21/T9_amicable_220.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：亲和数运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH385_AMICABLE cases={} opt_levels=4", cases.len());
}

/// B24-R22（B24 第二十二轮；GAP-25/GL-11j 错编译检测体系化（批 386；回文素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r22；exit code=返回值低 8 位）：
/// T1→**1**；T2→**1**；T3→**1**；T4→**1**；T5→**0**；T6→**0**；T7→**20**；T8→**209**；T9→**161**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r22_palindromic_primes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r22/T1_pp_2.man", 1),
        ("b24r22/T2_pp_11.man", 1),
        ("b24r22/T3_pp_101.man", 1),
        ("b24r22/T4_pp_131.man", 1),
        ("b24r22/T5_pp_121.man", 0),
        ("b24r22/T6_pp_13.man", 0),
        ("b24r22/T7_count_1000.man", 20),
        ("b24r22/T8_sum_mod256.man", 209),
        ("b24r22/T9_last_mod256.man", 161),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：回文素数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH386_PALINDROMIC_PRIMES cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R23（B24 第二十三轮；GAP-25/GL-11j 错编译检测体系化（批 387；可逆素数 emirp 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r23；exit code=返回值低 8 位）：
/// T1→**1**；T2→**1**；T3→**1**；T4→**0**；T5→**0**；T6→**0**；T7→**8**；T8→**162**；T9→**97**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r23_emirp_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r23/T1_emirp_13.man", 1),
        ("b24r23/T2_emirp_17.man", 1),
        ("b24r23/T3_emirp_31.man", 1),
        ("b24r23/T4_emirp_11.man", 0),
        ("b24r23/T5_emirp_23.man", 0),
        ("b24r23/T6_emirp_2.man", 0),
        ("b24r23/T7_count_100.man", 8),
        ("b24r23/T8_sum_mod256.man", 162),
        ("b24r23/T9_last.man", 97),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：emirp 运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH387_EMIRP cases={} opt_levels=4", cases.len());
}

/// B24-R24（B24 第二十四轮；GAP-25/GL-11j 错编译检测体系化（批 388；卡普雷卡数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r24；exit code=返回值低 8 位）：
/// T1→**1**；T2→**1**；T3→**1**；T4→**1**；T5→**1**；T6→**0**；T7→**20**；T8→**255**；T9→**16**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r24_kaprekar_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r24/T1_kap_9.man", 1),
        ("b24r24/T2_kap_45.man", 1),
        ("b24r24/T3_kap_55.man", 1),
        ("b24r24/T4_kap_99.man", 1),
        ("b24r24/T5_kap_10.man", 1),
        ("b24r24/T6_kap_11.man", 0),
        ("b24r24/T7_count.man", 20),
        ("b24r24/T8_sum_mod256.man", 255),
        ("b24r24/T9_last_mod256.man", 16),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：卡普雷卡数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH388_KAPREKAR_NUMBERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R25（B24 第二十五轮；GAP-25/GL-11j 错编译检测体系化（批 389；阶乘和数 factorion 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r25；exit code=返回值低 8 位）：
/// T1→**1**；T2→**1**；T3→**1**；T4→**1**；T5→**0**；T6→**0**；T7→**4**；T8→**29**；T9→**137**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r25_factorion_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r25/T1_fact_145.man", 1),
        ("b24r25/T2_fact_40585.man", 1),
        ("b24r25/T3_fact_1.man", 1),
        ("b24r25/T4_fact_2.man", 1),
        ("b24r25/T5_fact_3.man", 0),
        ("b24r25/T6_fact_10.man", 0),
        ("b24r25/T7_count.man", 4),
        ("b24r25/T8_sum_mod256.man", 29),
        ("b24r25/T9_last_mod256.man", 137),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：阶乘和数运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH389_FACTORION cases={} opt_levels=4", cases.len());
}

/// B24-R26（B24 第二十六轮；GAP-25/GL-11j 错编译检测体系化（批 390；双基回文数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r26；exit code=返回值低 8 位）：
/// T1→**1**；T2→**1**；T3→**1**；T4→**0**；T5→**0**；T6→**1**；T7→**10**；T8→**236**；T9→**205**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r26_dual_base_palindrome_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r26/T1_db_585.man", 1),
        ("b24r26/T2_db_313.man", 1),
        ("b24r26/T3_db_33.man", 1),
        ("b24r26/T4_db_10.man", 0),
        ("b24r26/T5_db_100.man", 0),
        ("b24r26/T6_db_717.man", 1),
        ("b24r26/T7_count_1000.man", 10),
        ("b24r26/T8_sum_mod256.man", 236),
        ("b24r26/T9_last_mod256.man", 205),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：双基回文运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH390_DUAL_BASE_PALINDROME cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R27（B24 第二十七轮；GAP-25/GL-11j 错编译检测体系化（批 391；CSMA/CD 二进制指数退避 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r27；exit code=返回值低 8 位）：
/// T1→**0**；T2→**3**；T3→**4**；T4→**5**；T5→**10**；T6→**59**；T7→**24**；T8→**113**；T9→**196**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r27_csmacd_backoff_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r27/T1_bo_c1.man", 0),
        ("b24r27/T2_bo_c2.man", 3),
        ("b24r27/T3_bo_c3.man", 4),
        ("b24r27/T4_bo_c4.man", 5),
        ("b24r27/T5_bo_c5.man", 10),
        ("b24r27/T6_bo_c6.man", 59),
        ("b24r27/T7_bo_c7.man", 24),
        ("b24r27/T8_bo_c8.man", 113),
        ("b24r27/T9_bo_c11_cap.man", 196),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：CSMA/CD 退避运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH391_CSMACD_BACKOFF cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R28（B24 第二十八轮；GAP-25/GL-11j 错编译检测体系化（批 392；完美幂 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r28；exit code=返回值低 8 位）：
/// T1→**1**；T2→**1**；T3→**1**；T4→**0**；T5→**0**；T6→**1**；T7→**40**；T8→**249**；T9→**232**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r28_perfect_powers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r28/T1_pp_64.man", 1),
        ("b24r28/T2_pp_100.man", 1),
        ("b24r28/T3_pp_27.man", 1),
        ("b24r28/T4_pp_12.man", 0),
        ("b24r28/T5_pp_1.man", 0),
        ("b24r28/T6_pp_128.man", 1),
        ("b24r28/T7_count_1000.man", 40),
        ("b24r28/T8_sum_mod256.man", 249),
        ("b24r28/T9_last_mod256.man", 232),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：完美幂运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH392_PERFECT_POWERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R29（B24 第二十九轮；GAP-25/GL-11j 错编译检测体系化（批 393；哥德巴赫分拆数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r29；exit code=返回值低 8 位）：
/// T1→**1**；T2→**2**；T3→**2**；T4→**6**；T5→**28**；T6→**188**；T7→**52**；T8→**222**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r29_goldbach_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r29/T1_g_4.man", 1),
        ("b24r29/T2_g_10.man", 2),
        ("b24r29/T3_g_28.man", 2),
        ("b24r29/T4_g_100.man", 6),
        ("b24r29/T5_g_1000.man", 28),
        ("b24r29/T6_sum_4_100.man", 188),
        ("b24r29/T7_max_1000.man", 52),
        ("b24r29/T8_argmax_mod256.man", 222),
        ("b24r29/T9_g_2.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：哥德巴赫分拆数运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH393_GOLDBACH cases={} opt_levels=4", cases.len());
}

/// B24-R30（B24 第三十轮；GAP-25/GL-11j 错编译检测体系化（批 394；连续整数和表示数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r30；exit code=返回值低 8 位）：
/// T1→**1**；T2→**1**；T3→**3**；T4→**4**；T5→**3**；T6→**8**；T7→**16**；T8→**19**；T9→**177**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r30_consecutive_sum_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r30/T1_ways_1.man", 1),
        ("b24r30/T2_ways_8.man", 1),
        ("b24r30/T3_ways_9.man", 3),
        ("b24r30/T4_ways_15.man", 4),
        ("b24r30/T5_ways_100.man", 3),
        ("b24r30/T6_ways_105.man", 8),
        ("b24r30/T7_ways_945.man", 16),
        ("b24r30/T8_sum_1_100_mod256.man", 19),
        ("b24r30/T9_argmax_mod256.man", 177),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：连续整数和表示数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH394_CONSECUTIVE_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R31（B24 第三十一轮；GAP-25/GL-11j 错编译检测体系化（批 395；整数分拆数 DP 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r31；exit code=返回值低 8 位）：
/// T1→**1**；T2→**7**；T3→**42**；T4→**115**；T5→**228**；T6→**218**；T7→**194**；T8→**76**；T9→**153**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r31_partition_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r31/T1_p1.man", 1),
        ("b24r31/T2_p5.man", 7),
        ("b24r31/T3_p10.man", 42),
        ("b24r31/T4_p20_mod256.man", 115),
        ("b24r31/T5_p30_mod256.man", 228),
        ("b24r31/T6_p40_mod256.man", 218),
        ("b24r31/T7_p50_mod256.man", 194),
        ("b24r31/T8_p100_mod256.man", 76),
        ("b24r31/T9_sum_1_20_mod256.man", 153),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：整数分拆数运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH395_PARTITION cases={} opt_levels=4", cases.len());
}

/// B24-R32（B24 第三十二轮；GAP-25/GL-11j 错编译检测体系化（批 396；错排数 D(n) 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r32；exit code=返回值低 8 位）：
/// T1→**2**；T2→**9**；T3→**44**；T4→**62**；T5→**241**；T6→**120**；T7→**177**；T8→**233**；T9→**153**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r32_derangements_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r32/T1_D3.man", 2),
        ("b24r32/T2_D4.man", 9),
        ("b24r32/T3_D5.man", 44),
        ("b24r32/T4_D7_mod256.man", 62),
        ("b24r32/T5_D8_mod256.man", 241),
        ("b24r32/T6_D9_mod256.man", 120),
        ("b24r32/T7_D10_mod256.man", 177),
        ("b24r32/T8_D20_mod256.man", 233),
        ("b24r32/T9_sum_1_10_mod256.man", 153),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：错排数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH396_DERANGEMENTS cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R33（B24 第三十三轮；GAP-25/GL-11j 错编译检测体系化（批 397；贝尔数 B(n) 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r33；exit code=返回值低 8 位）：
/// T1→**5**；T2→**15**；T3→**52**；T4→**203**；T5→**109**；T6→**7**；T7→**209**；T8→**41**；T9→**81**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r33_bell_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r33/T1_B3.man", 5),
        ("b24r33/T2_B4.man", 15),
        ("b24r33/T3_B5.man", 52),
        ("b24r33/T4_B6.man", 203),
        ("b24r33/T5_B7_mod256.man", 109),
        ("b24r33/T6_B10_mod256.man", 7),
        ("b24r33/T7_B15_mod256.man", 209),
        ("b24r33/T8_B24_mod256.man", 41),
        ("b24r33/T9_sum_1_10_mod256.man", 81),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：贝尔数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH397_BELL_NUMBERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R34（B24 第三十四轮；GAP-25/GL-11j 错编译检测体系化（批 398；第二类斯特林数 S(n,k) 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r34；exit code=返回值低 8 位）：
/// T1→**15**；T2→**25**；T3→**31**；T4→**90**；T5→**94**；T6→**29**；T7→**132**；T8→**213**；T9→**47**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r34_stirling_second_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r34/T1_S5_2.man", 15),
        ("b24r34/T2_S5_3.man", 25),
        ("b24r34/T3_S6_2.man", 31),
        ("b24r34/T4_S6_3.man", 90),
        ("b24r34/T5_S7_4_mod256.man", 94),
        ("b24r34/T6_S10_5_mod256.man", 29),
        ("b24r34/T7_S12_6_mod256.man", 132),
        ("b24r34/T8_S15_7_mod256.man", 213),
        ("b24r34/T9_S20_10_mod256.man", 47),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：第二类斯特林数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH398_STIRLING_SECOND cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R35（B24 第三十五轮；GAP-25/GL-11j 错编译检测体系化（批 399；欧拉数 A(n,k) 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r35；exit code=返回值低 8 位）：
/// T1→**4**；T2→**11**；T3→**26**；T4→**66**；T5→**46**；T6→**112**；T7→**146**；T8→**192**；T9→**138**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r35_eulerian_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r35/T1_A3_1.man", 4),
        ("b24r35/T2_A4_1.man", 11),
        ("b24r35/T3_A5_1.man", 26),
        ("b24r35/T4_A5_2.man", 66),
        ("b24r35/T5_A6_2_mod256.man", 46),
        ("b24r35/T6_A7_3_mod256.man", 112),
        ("b24r35/T7_A10_4_mod256.man", 146),
        ("b24r35/T8_A15_7_mod256.man", 192),
        ("b24r35/T9_A20_10_mod256.man", 138),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：欧拉数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH399_EULERIAN_NUMBERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R36（B24 第三十六轮 / 批 400 里程碑；GAP-25/GL-11j 错编译检测体系化（批 400；素数筛/素数间隙 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r36；exit code=返回值低 8 位）：
/// T1→**4**；T2→**25**；T3→**168**；T4→**20**；T5→**8**；T6→**35**；T7→**36**；T8→**119**；T9→**139**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r36_prime_gaps_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r36/T1_pi_10.man", 4),
        ("b24r36/T2_pi_100.man", 25),
        ("b24r36/T3_pi_1000.man", 168),
        ("b24r36/T4_maxgap_1000.man", 20),
        ("b24r36/T5_maxgap_100.man", 8),
        ("b24r36/T6_twins_1000.man", 35),
        ("b24r36/T7_sum_primes_100_mod256.man", 36),
        ("b24r36/T8_gap20_start_mod256.man", 119),
        ("b24r36/T9_gap20_end_mod256.man", 139),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：素数筛/间隙运行值应恒为 {want}"
            );
        }
    }
    println!("B24_BATCH400_PRIME_GAPS cases={} opt_levels=4", cases.len());
}

/// B24-R37（B24 第三十七轮；GAP-25/GL-11j 错编译检测体系化（批 401；格里历复活节 computus 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r37；exit code=返回值低 8 位）：
/// T1→**105**；T2→**108**；T3→**114**；T4→**91**；T5→**110**；T6→**95**；T7→**87**；T8→**107**；T9→**115**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r37_easter_computus_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r37/T1_doy_1900.man", 105),
        ("b24r37/T2_doy_1954.man", 108),
        ("b24r37/T3_doy_2000.man", 114),
        ("b24r37/T4_doy_2024.man", 91),
        ("b24r37/T5_doy_2025.man", 110),
        ("b24r37/T6_doy_2026.man", 95),
        ("b24r37/T7_doy_2027.man", 87),
        ("b24r37/T8_doy_2028.man", 107),
        ("b24r37/T9_doy_2038.man", 115),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：复活节 computus 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH401_EASTER_COMPUTUS cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R38（B24 第三十八轮；GAP-25/GL-11j 错编译检测体系化（批 402；第一类斯特林数（无符号）4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r38；exit code=返回值低 8 位）：
/// T1→**3**；T2→**11**；T3→**50**；T4→**35**；T5→**18**；T6→**225**；T7→**88**；T8→**13**；T9→**115**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r38_stirling_first_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r38/T1_c3_2.man", 3),
        ("b24r38/T2_c4_2.man", 11),
        ("b24r38/T3_c5_2.man", 50),
        ("b24r38/T4_c5_3.man", 35),
        ("b24r38/T5_c6_2_mod256.man", 18),
        ("b24r38/T6_c6_3.man", 225),
        ("b24r38/T7_c7_3_mod256.man", 88),
        ("b24r38/T8_c10_5_mod256.man", 13),
        ("b24r38/T9_c20_10_mod256.man", 115),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：第一类斯特林数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH402_STIRLING_FIRST cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R39（B24 第三十九轮；GAP-25/GL-11j 错编译检测体系化（批 403；欧拉函数迭代深度 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r39；exit code=返回值低 8 位）：
/// T1→**0**；T2→**1**；T3→**2**；T4→**3**；T5→**4**；T6→**6**；T7→**9**；T8→**230**；T9→**129**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r39_totient_depth_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r39/T1_depth_1.man", 0),
        ("b24r39/T2_depth_2.man", 1),
        ("b24r39/T3_depth_6.man", 2),
        ("b24r39/T4_depth_5.man", 3),
        ("b24r39/T5_depth_20.man", 4),
        ("b24r39/T6_depth_100.man", 6),
        ("b24r39/T7_depth_1000.man", 9),
        ("b24r39/T8_sum_1_100_mod256.man", 230),
        ("b24r39/T9_argmax_mod256.man", 129),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：欧拉函数迭代深度运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH403_TOTIENT_DEPTH cases={} opt_levels=4",
        cases.len()
    );
}

/// B24-R40（B24 第四十轮 / B24 收口轮；GAP-25/GL-11j 错编译检测体系化（批 404；勾股数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b24r40；exit code=返回值低 8 位）：
/// T1→**2**；T2→**6**；T3→**20**；T4→**52**；T5→**16**；T6→**127**；T7→**184**；T8→**240**；T9→**100**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B24 非 B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b24_r40_pythagorean_triples_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b24r40/T1_triples_10.man", 2),
        ("b24r40/T2_triples_20.man", 6),
        ("b24r40/T3_triples_50.man", 20),
        ("b24r40/T4_triples_100.man", 52),
        ("b24r40/T5_primitive_100.man", 16),
        ("b24r40/T6_triples_200.man", 127),
        ("b24r40/T7_sum_c_100_mod256.man", 184),
        ("b24r40/T8_max_perimeter_100.man", 240),
        ("b24r40/T9_max_c_100.man", 100),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：勾股数计数运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B24_BATCH404_PYTHAGOREAN_TRIPLES cases={} opt_levels=4",
        cases.len()
    );
}

/// B25-R1（B25 第一轮；GAP-25/GL-11j 错编译检测体系化（批 405；阿克曼函数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r1；exit code=返回值低 8 位）：
/// T1→**3**；T2→**7**；T3→**9**；T4→**5**；T5→**13**；T6→**29**；T7→**61**；T8→**125**；T9→**253**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r1_ackermann_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r1/T1_A1_1.man", 3),
        ("b25r1/T2_A2_2.man", 7),
        ("b25r1/T3_A2_3.man", 9),
        ("b25r1/T4_A3_0.man", 5),
        ("b25r1/T5_A3_1.man", 13),
        ("b25r1/T6_A3_2.man", 29),
        ("b25r1/T7_A3_3.man", 61),
        ("b25r1/T8_A3_4.man", 125),
        ("b25r1/T9_A3_5.man", 253),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：阿克曼函数运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH405_ACKERMANN cases={} opt_levels=4", cases.len());
}

/// B25-R2（B25 第二轮；GAP-25/GL-11j 错编译检测体系化（批 406；Lucas 定理 C(n,k) mod p 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r2；exit code=返回值低 8 位）：
/// T1→**1**；T2→**3**；T3→**5**；T4→**4**；T5→**10**；T6→**7**；T7→**6**；T8→**3**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r2_lucas_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r2/T1_C10_3_p7.man", 1),
        ("b25r2/T2_C10_3_p13.man", 3),
        ("b25r2/T3_C20_10_p7.man", 5),
        ("b25r2/T4_C100_50_p7.man", 4),
        ("b25r2/T5_C50_25_p11.man", 10),
        ("b25r2/T6_C100_30_p13.man", 7),
        ("b25r2/T7_C123_45_p13.man", 6),
        ("b25r2/T8_C1000_500_p11.man", 3),
        ("b25r2/T9_C100_50_p13.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Lucas 定理运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH406_LUCAS cases={} opt_levels=4", cases.len());
}

/// B25-R3（B25 第三轮；GAP-25/GL-11j 错编译检测体系化（批 407；勒让德符号 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r3；exit code=返回值低 8 位）：
/// T1→**1**；T2→**6**；T3→**12**；T4→**1**；T5→**12**；T6→**1**；T7→**16**；T8→**6**；T9→**8**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r3_legendre_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r3/T1_leg_1_7.man", 1),
        ("b25r3/T2_leg_3_7.man", 6),
        ("b25r3/T3_leg_2_13.man", 12),
        ("b25r3/T4_leg_3_13.man", 1),
        ("b25r3/T5_leg_5_13.man", 12),
        ("b25r3/T6_leg_2_17.man", 1),
        ("b25r3/T7_leg_3_17.man", 16),
        ("b25r3/T8_count_res_13.man", 6),
        ("b25r3/T9_count_res_17.man", 8),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：勒让德符号运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH407_LEGENDRE cases={} opt_levels=4", cases.len());
}

/// B25-R4（B25 第四轮；GAP-25/GL-11j 错编译检测体系化（批 408；乘法阶与最小原根 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r4；exit code=返回值低 8 位）：
/// T1→**3**；T2→**6**；T3→**12**；T4→**3**；T5→**8**；T6→**16**；T7→**11**；T8→**5**；T9→**6**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r4_primitive_root_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r4/T1_ord_2_7.man", 3),
        ("b25r4/T2_ord_3_7.man", 6),
        ("b25r4/T3_ord_2_13.man", 12),
        ("b25r4/T4_ord_3_13.man", 3),
        ("b25r4/T5_ord_2_17.man", 8),
        ("b25r4/T6_ord_3_17.man", 16),
        ("b25r4/T7_ord_2_23.man", 11),
        ("b25r4/T8_primroot_23.man", 5),
        ("b25r4/T9_primroot_41.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：乘法阶/原根运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B25_BATCH408_PRIMITIVE_ROOT cases={} opt_levels=4",
        cases.len()
    );
}

/// B25-R5（B25 第五轮；GAP-25/GL-11j 错编译检测体系化（批 409；Jacobi 符号 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r5；exit code=返回值低 8 位；−1 编码为 2）：
/// T1→**1**；T2→**0**；T3→**2**；T4→**2**；T5→**1**；T6→**1**；T7→**2**；T8→**0**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r5_jacobi_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r5/T1_J2_15.man", 1),
        ("b25r5/T2_J5_15.man", 0),
        ("b25r5/T3_J7_15.man", 2),
        ("b25r5/T4_J2_21.man", 2),
        ("b25r5/T5_J3_35.man", 1),
        ("b25r5/T6_J5_21.man", 1),
        ("b25r5/T7_J11_91.man", 2),
        ("b25r5/T8_J3_9.man", 0),
        ("b25r5/T9_J2_25.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Jacobi 符号运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH409_JACOBI cases={} opt_levels=4", cases.len());
}

/// B25-R6（B25 第六轮；GAP-25/GL-11j 错编译检测体系化（批 410；Tonelli–Shanks 模平方根 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r6；exit code=返回值低 8 位）：
/// T1→**6**；T2→**8**；T3→**18**；T4→**23**；T5→**10**；T6→**22**；T7→**9**；T8→**17**；T9→**28**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r6_tonelli_shanks_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r6/T1_sqrt_2_17.man", 6),
        ("b25r6/T2_sqrt_13_17.man", 8),
        ("b25r6/T3_sqrt_5_29.man", 18),
        ("b25r6/T4_sqrt_7_29.man", 23),
        ("b25r6/T5_sqrt_13_29.man", 10),
        ("b25r6/T6_sqrt_3_37.man", 22),
        ("b25r6/T7_sqrt_7_37.man", 9),
        ("b25r6/T8_sqrt_2_41.man", 17),
        ("b25r6/T9_sqrt_5_41.man", 28),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Tonelli–Shanks 运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B25_BATCH410_TONELLI_SHANKS cases={} opt_levels=4",
        cases.len()
    );
}

/// B25-R7（B25 第七轮；GAP-25/GL-11j 错编译检测体系化（批 411；离散对数 BSGS 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r7；exit code=返回值低 8 位）：
/// T1→**4**；T2→**7**；T3→**9**；T4→**12**；T5→**16**；T6→**19**；T7→**20**；T8→**5**；T9→**14**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r7_bsgs_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r7/T1_dlog_4_5_23.man", 4),
        ("b25r7/T2_dlog_17_5_23.man", 7),
        ("b25r7/T3_dlog_11_5_23.man", 9),
        ("b25r7/T4_dlog_18_5_23.man", 12),
        ("b25r7/T5_dlog_3_5_23.man", 16),
        ("b25r7/T6_dlog_7_5_23.man", 19),
        ("b25r7/T7_dlog_12_5_23.man", 20),
        ("b25r7/T8_dlog_5_3_17.man", 5),
        ("b25r7/T9_dlog_2_3_17.man", 14),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：BSGS 离散对数运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH411_BSGS cases={} opt_levels=4", cases.len());
}

/// B25-R8（B25 第八轮；GAP-25/GL-11j 错编译检测体系化（批 412；多边形数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r8；exit code=返回值低 8 位）：
/// T1→**1**；T2→**0**；T3→**1**；T4→**0**；T5→**1**；T6→**0**；T7→**8**；T8→**32**；T9→**7**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r8_polygonal_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r8/T1_is_tri_10.man", 1),
        ("b25r8/T2_is_tri_12.man", 0),
        ("b25r8/T3_is_pent_22.man", 1),
        ("b25r8/T4_is_pent_25.man", 0),
        ("b25r8/T5_is_hex_28.man", 1),
        ("b25r8/T6_is_hex_27.man", 0),
        ("b25r8/T7_count_pent_100.man", 8),
        ("b25r8/T8_sum_pent_100_mod256.man", 32),
        ("b25r8/T9_count_hex_100.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：多边形数运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH412_POLYGONAL cases={} opt_levels=4", cases.len());
}

/// B25-R9（B25 第九轮；GAP-25/GL-11j 错编译检测体系化（批 413；莫比乌斯/Mertens 函数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r9；exit code=返回值低 8 位；μ −1 编码 2）：
/// T1→**1**；T2→**2**；T3→**1**；T4→**0**；T5→**2**；T6→**2**；T7→**255**；T8→**1**；T9→**39**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r9_mobius_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r9/T1_mu1_enc.man", 1),
        ("b25r9/T2_mu2_enc.man", 2),
        ("b25r9/T3_mu6_enc.man", 1),
        ("b25r9/T4_mu12_enc.man", 0),
        ("b25r9/T5_mu30_enc.man", 2),
        ("b25r9/T6_mu42_enc.man", 2),
        ("b25r9/T7_M10_mod256.man", 255),
        ("b25r9/T8_M100_mod256.man", 1),
        ("b25r9/T9_count_mu0_100.man", 39),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：莫比乌斯/Mertens 运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH413_MOBIUS cases={} opt_levels=4", cases.len());
}

/// B25-R10（B25 第十轮；GAP-25/GL-11j 错编译检测体系化（批 414；Stern 二原子序列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r10；exit code=返回值低 8 位）：
/// T1→**2**；T2→**3**；T3→**4**；T4→**5**；T5→**4**；T6→**6**；T7→**7**；T8→**109**；T9→**34**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r10_stern_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r10/T1_s3.man", 2),
        ("b25r10/T2_s5.man", 3),
        ("b25r10/T3_s9.man", 4),
        ("b25r10/T4_s11.man", 5),
        ("b25r10/T5_s15.man", 4),
        ("b25r10/T6_s63.man", 6),
        ("b25r10/T7_s100.man", 7),
        ("b25r10/T8_sum_1_64_mod256.man", 109),
        ("b25r10/T9_max_1_256.man", 34),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Stern 序列运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH414_STERN cases={} opt_levels=4", cases.len());
}

/// B25-R11（B25 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 415；Farey 序列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r11；exit code=返回值低 8 位）：
/// T1→**11**；T2→**33**；T3→**129**；T4→**229**；T5→**218**；T6→**109**；T7→**32**；T8→**13**；T9→**45**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r11_farey_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r11/T1_len_F5.man", 11),
        ("b25r11/T2_len_F10.man", 33),
        ("b25r11/T3_len_F20.man", 129),
        ("b25r11/T4_len_F100_mod256.man", 229),
        ("b25r11/T5_sumden_F10_mod256.man", 218),
        ("b25r11/T6_sumnum_F10_mod256.man", 109),
        ("b25r11/T7_pairs_F10.man", 32),
        ("b25r11/T8_even_den_F10.man", 13),
        ("b25r11/T9_even_den_F20.man", 45),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Farey 序列运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH415_FAREY cases={} opt_levels=4", cases.len());
}

/// B25-R12（B25 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 416；Pell 方程最小解 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r12；exit code=返回值低 8 位）：
/// T1→**3**；T2→**2**；T3→**9**；T4→**5**；T5→**8**；T6→**19**；T7→**10**；T8→**7**；T9→**15**。
/// 备注：首次批量生成时 T8 的 -O0 曾一次返回 1（重跑 10 次均 7）；见 README/P-784 瞬态记录。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r12_pell_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r12/T1_pell_x_2.man", 3),
        ("b25r12/T2_pell_x_3.man", 2),
        ("b25r12/T3_pell_x_5.man", 9),
        ("b25r12/T4_pell_x_6.man", 5),
        ("b25r12/T5_pell_x_7.man", 8),
        ("b25r12/T6_pell_x_10.man", 19),
        ("b25r12/T7_pell_x_11.man", 10),
        ("b25r12/T8_pell_x_12.man", 7),
        ("b25r12/T9_pell_x_14.man", 15),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Pell 方程最小解运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH416_PELL cases={} opt_levels=4", cases.len());
}

/// B25-R13（B25 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 417；Pisano 周期 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r13；exit code=返回值低 8 位）：
/// T1→**3**；T2→**8**；T3→**6**；T4→**20**；T5→**24**；T6→**16**；T7→**12**；T8→**60**；T9→**10**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r13_pisano_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r13/T1_pisano_2.man", 3),
        ("b25r13/T2_pisano_3.man", 8),
        ("b25r13/T3_pisano_4.man", 6),
        ("b25r13/T4_pisano_5.man", 20),
        ("b25r13/T5_pisano_6.man", 24),
        ("b25r13/T6_pisano_7.man", 16),
        ("b25r13/T7_pisano_8.man", 12),
        ("b25r13/T8_pisano_10.man", 60),
        ("b25r13/T9_pisano_11.man", 10),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Pisano 周期运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH417_PISANO cases={} opt_levels=4", cases.len());
}

/// B25-R14（B25 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 418；高合成数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r14；exit code=返回值低 8 位；840 mod 256=72）：
/// T1→**9**；T2→**15**；T3→**20**；T4→**72**；T5→**60**；T6→**16**；T7→**24**；T8→**30**；T9→**32**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r14_hcn_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r14/T1_hcn_count_100.man", 9),
        ("b25r14/T2_hcn_count_1000.man", 15),
        ("b25r14/T3_hcn_count_10000.man", 20),
        ("b25r14/T4_hcn_max_1000_mod256.man", 72),
        ("b25r14/T5_hcn_max_100.man", 60),
        ("b25r14/T6_d_120.man", 16),
        ("b25r14/T7_d_360.man", 24),
        ("b25r14/T8_d_720.man", 30),
        ("b25r14/T9_d_840.man", 32),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：高合成数运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH418_HCN cases={} opt_levels=4", cases.len());
}

/// B25-R15（B25 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 419；幻方 Siamese 构造 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r15；exit code=返回值低 8 位）：
/// T1→**15**；T2→**65**；T3→**175**；T4→**34**；T5→**5**；T6→**13**；T7→**41**；T8→**65**；T9→**175**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r15_magic_square_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r15/T1_M3.man", 15),
        ("b25r15/T2_M5.man", 65),
        ("b25r15/T3_M7.man", 175),
        ("b25r15/T4_M4.man", 34),
        ("b25r15/T5_center_3.man", 5),
        ("b25r15/T6_center_5.man", 13),
        ("b25r15/T7_center_9.man", 41),
        ("b25r15/T8_row0_sum_5.man", 65),
        ("b25r15/T9_diag_sum_7.man", 175),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：幻方运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B25_BATCH419_MAGIC_SQUARE cases={} opt_levels=4",
        cases.len()
    );
}

/// B25-R16（B25 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 420；埃及分数贪心分解 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r16；exit code=返回值低 8 位；468 mod 256=212、4070 mod 256=230）：
/// T1→**2**；T2→**2**；T3→**3**；T4→**2**；T5→**3**；T6→**4**；T7→**70**；T8→**212**；T9→**230**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r16_egyptian_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r16/T1_terms_2_3.man", 2),
        ("b25r16/T2_terms_3_4.man", 2),
        ("b25r16/T3_terms_4_5.man", 3),
        ("b25r16/T4_terms_5_6.man", 2),
        ("b25r16/T5_terms_5_7.man", 3),
        ("b25r16/T6_terms_8_11.man", 4),
        ("b25r16/T7_last_5_7.man", 70),
        ("b25r16/T8_last_4_13_mod256.man", 212),
        ("b25r16/T9_last_8_11_mod256.man", 230),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：埃及分数运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH420_EGYPTIAN cases={} opt_levels=4", cases.len());
}

/// B25-R17（B25 第十七轮；GAP-25/GL-11j 错编译检测体系化（批 421；阶乘进制 factoradic 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r17；exit code=返回值低 8 位）：
/// T1→**3**；T2→**6**；T3→**6**；T4→**9**；T5→**8**；T6→**12**；T7→**5**；T8→**3**；T9→**4**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r17_factoradic_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r17/T1_sum_10.man", 3),
        ("b25r17/T2_sum_23.man", 6),
        ("b25r17/T3_sum_100.man", 6),
        ("b25r17/T4_sum_463.man", 9),
        ("b25r17/T5_sum_1000.man", 8),
        ("b25r17/T6_sum_2024.man", 12),
        ("b25r17/T7_len_463.man", 5),
        ("b25r17/T8_top_463.man", 3),
        ("b25r17/T9_maxdigit_2024.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：阶乘进制运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH421_FACTORADIC cases={} opt_levels=4", cases.len());
}

/// B25-R18（B25 第十八轮；GAP-25/GL-11j 错编译检测体系化（批 422；最大质因数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r18；exit code=返回值低 8 位）：
/// T1→**2**；T2→**3**；T3→**7**；T4→**23**；T5→**97**；T6→**5**；T7→**37**；T8→**23**；T9→**123**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r18_lpf_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r18/T1_lpf_2.man", 2),
        ("b25r18/T2_lpf_12.man", 3),
        ("b25r18/T3_lpf_35.man", 7),
        ("b25r18/T4_lpf_46.man", 23),
        ("b25r18/T5_lpf_97.man", 97),
        ("b25r18/T6_lpf_100.man", 5),
        ("b25r18/T7_lpf_999.man", 37),
        ("b25r18/T8_lpf_2024.man", 23),
        ("b25r18/T9_sum_lpf_2_100_mod256.man", 123),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：最大质因数运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH422_LPF cases={} opt_levels=4", cases.len());
}

/// B25-R19（B25 第十九轮；GAP-25/GL-11j 错编译检测体系化（批 423；棋盘马步 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r19；exit code=返回值低 8 位；336 mod 256=80）：
/// T1→**16**；T2→**48**；T3→**96**；T4→**80**；T5→**1**；T6→**16**；T7→**2**；T8→**8**；T9→**8**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r19_knight_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r19/T1_moves_3.man", 16),
        ("b25r19/T2_moves_4.man", 48),
        ("b25r19/T3_moves_5.man", 96),
        ("b25r19/T4_moves_8_mod256.man", 80),
        ("b25r19/T5_deg8_count_5.man", 1),
        ("b25r19/T6_deg8_count_8.man", 16),
        ("b25r19/T7_corner_deg_8.man", 2),
        ("b25r19/T8_center_deg_5.man", 8),
        ("b25r19/T9_max_deg_5.man", 8),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：棋盘马步运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH423_KNIGHT cases={} opt_levels=4", cases.len());
}

/// B25-R20（B25 第二十轮 / 半程；GAP-25/GL-11j 错编译检测体系化（批 424；初等元胞自动机 Rule 30/110 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r20；exit code=返回值低 8 位）：
/// T1→**3**；T2→**6**；T3→**9**；T4→**12**；T5→**11**；T6→**73**；T7→**3**；T8→**8**；T9→**47**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r20_eca_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r20/T1_r30_ones_t1.man", 3),
        ("b25r20/T2_r30_ones_t3.man", 6),
        ("b25r20/T3_r30_ones_t5.man", 9),
        ("b25r20/T4_r30_ones_t7.man", 12),
        ("b25r20/T5_r30_ones_t10.man", 11),
        ("b25r20/T6_r30_total_0_10.man", 73),
        ("b25r20/T7_r110_ones_t2.man", 3),
        ("b25r20/T8_r110_ones_t8.man", 8),
        ("b25r20/T9_r110_total_0_10.man", 47),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：元胞自动机运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH424_ECA cases={} opt_levels=4", cases.len());
}

/// B25-R21（B25 第二十一轮；GAP-25/GL-11j 错编译检测体系化（批 425；兰顿蚂蚁 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r21；exit code=返回值低 8 位）：
/// T1→**6**；T2→**12**；T3→**20**；T4→**40**；T5→**62**；T6→**118**；T7→**2**；T8→**4**；T9→**6**。
/// 备注：最初 201×201 `[0i64; 40401]` 版本编译耗时失控（clang ~19GB/10min+），改 41×41 后正常；见 README/P-793。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r21_ant_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r21/T1_black_10.man", 6),
        ("b25r21/T2_black_50.man", 12),
        ("b25r21/T3_black_100.man", 20),
        ("b25r21/T4_black_200.man", 40),
        ("b25r21/T5_black_500.man", 62),
        ("b25r21/T6_black_1000.man", 118),
        ("b25r21/T7_absdr_200.man", 2),
        ("b25r21/T8_absdc_200.man", 4),
        ("b25r21/T9_absdr_1000.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：兰顿蚂蚁运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH425_ANT cases={} opt_levels=4", cases.len());
}

/// B25-R22（B25 第二十二轮；GAP-25/GL-11j 错编译检测体系化（批 426；图灵机 BB(3) 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r22；exit code=返回值低 8 位）：
/// T1→**14**；T2→**6**；T3→**1**；T4→**2**；T5→**3**；T6→**4**；T7→**4**；T8→**2**；T9→**4**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r22_turing_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r22/T1_steps.man", 14),
        ("b25r22/T2_ones_final.man", 6),
        ("b25r22/T3_ones_t1.man", 1),
        ("b25r22/T4_ones_t3.man", 2),
        ("b25r22/T5_ones_t4.man", 3),
        ("b25r22/T6_ones_t6.man", 4),
        ("b25r22/T7_ones_t10.man", 4),
        ("b25r22/T8_final_head_offset.man", 2),
        ("b25r22/T9_max_head_offset.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：图灵机运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH426_TURING cases={} opt_levels=4", cases.len());
}

/// B25-R23（B25 第二十三轮；GAP-25/GL-11j 错编译检测体系化（批 427；七段数码管 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r23；exit code=返回值低 8 位）：
/// T1→**49**；T2→**20**；T3→**28**；T4→**14**；T5→**3**；T6→**7**；T7→**2**；T8→**5**；T9→**28**。
/// 备注：首次批量跑 T2 的 -O2 曾一次返回 1；重跑 48/48=20 且本测试通过；见 README/P-795。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r23_seven_seg_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r23/T1_seg_sum_0_9.man", 49),
        ("b25r23/T2_seg_2024.man", 20),
        ("b25r23/T3_seg_8888.man", 28),
        ("b25r23/T4_seg_1977.man", 14),
        ("b25r23/T5_count_6seg.man", 3),
        ("b25r23/T6_max_seg.man", 7),
        ("b25r23/T7_min_seg.man", 2),
        ("b25r23/T8_trans_1_2.man", 5),
        ("b25r23/T9_trans_total_0_8.man", 28),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：七段数码管运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH427_SEVEN_SEG cases={} opt_levels=4", cases.len());
}

/// B25-R24（B25 第二十四轮；GAP-25/GL-11j 错编译检测体系化（批 428；干支/生肖 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r24；exit code=返回值低 8 位）：
/// T1→**0**；T2→**4**；T3→**4**；T4→**6**；T5→**4**；T6→**2**；T7→**6**；T8→**40**；T9→**16**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r24_ganzhi_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r24/T1_stem_2024.man", 0),
        ("b25r24/T2_branch_2024.man", 4),
        ("b25r24/T3_zodiac_2024.man", 4),
        ("b25r24/T4_stem_2000.man", 6),
        ("b25r24/T5_branch_2000.man", 4),
        ("b25r24/T6_stem_2026.man", 2),
        ("b25r24/T7_branch_2026.man", 6),
        ("b25r24/T8_sexagenary_2024.man", 40),
        ("b25r24/T9_sexagenary_2000.man", 16),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：干支运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH428_GANZHI cases={} opt_levels=4", cases.len());
}

/// B25-R25（B25 第二十五轮；GAP-25/GL-11j 错编译检测体系化（批 429；阶乘末尾零 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r25；exit code=返回值低 8 位；503→247、1249→225、1124→100）：
/// T1→**2**；T2→**6**；T3→**24**；T4→**249**；T5→**253**；T6→**247**；T7→**225**；T8→**96**；T9→**100**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r25_trailing_zero_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r25/T1_tz_10.man", 2),
        ("b25r25/T2_tz_25.man", 6),
        ("b25r25/T3_tz_100.man", 24),
        ("b25r25/T4_tz_1000.man", 249),
        ("b25r25/T5_tz_1024.man", 253),
        ("b25r25/T6_tz_2024_mod256.man", 247),
        ("b25r25/T7_tz_5000_mod256.man", 225),
        ("b25r25/T8_count_pos_1_100.man", 96),
        ("b25r25/T9_sum_tz_1_100_mod256.man", 100),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：阶乘末尾零运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B25_BATCH429_TRAILING_ZERO cases={} opt_levels=4",
        cases.len()
    );
}

/// B25-R26（B25 第二十六轮；GAP-25/GL-11j 错编译检测体系化（批 430；Zeckendorf 表示 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r26；exit code=返回值低 8 位；1597 mod 256=61、10946 mod 256=194）：
/// T1→**2**；T2→**3**；T3→**2**；T4→**5**；T5→**5**；T6→**8**；T7→**61**；T8→**194**；T9→**4**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r26_zeckendorf_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r26/T1_terms_10.man", 2),
        ("b25r26/T2_terms_100.man", 3),
        ("b25r26/T3_terms_1000.man", 2),
        ("b25r26/T4_terms_2024.man", 5),
        ("b25r26/T5_terms_12345.man", 5),
        ("b25r26/T6_terms_99999.man", 8),
        ("b25r26/T7_maxfib_2024_mod256.man", 61),
        ("b25r26/T8_maxfib_12345_mod256.man", 194),
        ("b25r26/T9_terms_123456.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Zeckendorf 运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH430_ZECKENDORF cases={} opt_levels=4", cases.len());
}

/// B25-R27（B25 第二十七轮；GAP-25/GL-11j 错编译检测体系化（批 431；梅森素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r27；exit code=返回值低 8 位；M11 mod256=255）：
/// T1→**1**；T2→**1**；T3→**0**；T4→**1**；T5→**1**；T6→**0**；T7→**1**；T8→**8**；T9→**255**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r27_mersenne_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r27/T1_mp2_prime.man", 1),
        ("b25r27/T2_mp7_prime.man", 1),
        ("b25r27/T3_mp11_prime.man", 0),
        ("b25r27/T4_mp13_prime.man", 1),
        ("b25r27/T5_mp19_prime.man", 1),
        ("b25r27/T6_mp23_prime.man", 0),
        ("b25r27/T7_mp31_prime.man", 1),
        ("b25r27/T8_count_mp_le_31.man", 8),
        ("b25r27/T9_mp11_mod256.man", 255),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：梅森素数运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH431_MERSENNE cases={} opt_levels=4", cases.len());
}

/// B25-R28（B25 第二十八轮；GAP-25/GL-11j 错编译检测体系化（批 432；威尔逊定理验算 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r28；exit code=返回值低 8 位）：
/// T1→**2**；T2→**4**；T3→**0**；T4→**6**；T5→**0**；T6→**0**；T7→**10**；T8→**12**；T9→**16**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r28_wilson_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r28/T1_w_4.man", 2),
        ("b25r28/T2_w_5.man", 4),
        ("b25r28/T3_w_6.man", 0),
        ("b25r28/T4_w_7.man", 6),
        ("b25r28/T5_w_8.man", 0),
        ("b25r28/T6_w_9.man", 0),
        ("b25r28/T7_w_11.man", 10),
        ("b25r28/T8_w_13.man", 12),
        ("b25r28/T9_w_17.man", 16),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：威尔逊验算运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH432_WILSON cases={} opt_levels=4", cases.len());
}

/// B25-R29（B25 第二十九轮；GAP-25/GL-11j 错编译检测体系化（批 433；欧几里得数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r29；exit code=返回值低 8 位；E6..E10 取 mod256）：
/// T1→**3**；T2→**7**；T3→**211**；T4→**79**；T5→**107**；T6→**135**；T7→**47**；T8→**0**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r29_euclid_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r29/T1_E1.man", 3),
        ("b25r29/T2_E2.man", 7),
        ("b25r29/T3_E4.man", 211),
        ("b25r29/T4_E6_mod256.man", 79),
        ("b25r29/T5_E8_mod256.man", 107),
        ("b25r29/T6_E9_mod256.man", 135),
        ("b25r29/T7_E10_mod256.man", 47),
        ("b25r29/T8_E6_prime.man", 0),
        ("b25r29/T9_E5_prime.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：欧几里得数运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH433_EUCLID cases={} opt_levels=4", cases.len());
}

/// B25-R30（B25 第三十轮；GAP-25/GL-11j 错编译检测体系化（批 434；算盘珠数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r30；exit code=返回值低 8 位）：
/// T1→**25**；T2→**8**；T3→**20**；T4→**10**；T5→**11**；T6→**20**；T7→**1**；T8→**3**；T9→**4**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r30_suanpan_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r30/T1_beads_0_9_sum.man", 25),
        ("b25r30/T2_beads_2024.man", 8),
        ("b25r30/T3_beads_9999.man", 20),
        ("b25r30/T4_beads_5678.man", 10),
        ("b25r30/T5_beads_12345.man", 11),
        ("b25r30/T6_beads_88888.man", 20),
        ("b25r30/T7_beads_100.man", 1),
        ("b25r30/T8_beads_555.man", 3),
        ("b25r30/T9_upper_5678.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：算盘珠数运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH434_SUANPAN cases={} opt_levels=4", cases.len());
}

/// B25-R31（B25 第三十一轮；GAP-25/GL-11j 错编译检测体系化（批 435；幸运数筛 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r31；exit code=返回值低 8 位；261→5、613→101、19249→49）：
/// T1→**4**；T2→**13**；T3→**23**；T4→**85**；T5→**153**；T6→**5**；T7→**101**；T8→**49**；T9→**79**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r31_lucky_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r31/T1_count_le_10.man", 4),
        ("b25r31/T2_count_le_50.man", 13),
        ("b25r31/T3_count_le_100.man", 23),
        ("b25r31/T4_count_le_500.man", 85),
        ("b25r31/T5_count_le_1000.man", 153),
        ("b25r31/T6_kth_50_mod256.man", 5),
        ("b25r31/T7_kth_100_mod256.man", 101),
        ("b25r31/T8_sum_le_500_mod256.man", 49),
        ("b25r31/T9_kth_20.man", 79),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：幸运数筛运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH435_LUCKY cases={} opt_levels=4", cases.len());
}

/// B25-R32（B25 第三十二轮；GAP-25/GL-11j 错编译检测体系化（批 436；欧拉多项式 n²+n+41 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r32；exit code=返回值低 8 位；461→205、971→203、1681→145）：
/// T1→**41**；T2→**43**；T3→**151**；T4→**205**；T5→**203**；T6→**145**；T7→**40**；T8→**0**；T9→**0**。
/// 备注：首次批量跑 T1 的 -O0 曾一次返回 1；重跑 48/48=41 且本测试通过；见 README/P-804（第 3 次瞬态）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r32_euler_poly_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r32/T1_p_0.man", 41),
        ("b25r32/T2_p_1.man", 43),
        ("b25r32/T3_p_10.man", 151),
        ("b25r32/T4_p_20_mod256.man", 205),
        ("b25r32/T5_p_30_mod256.man", 203),
        ("b25r32/T6_p_40_mod256.man", 145),
        ("b25r32/T7_count_primes_0_39.man", 40),
        ("b25r32/T8_isprime_40.man", 0),
        ("b25r32/T9_isprime_41.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：欧拉多项式运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH436_EULER_POLY cases={} opt_levels=4", cases.len());
}

/// B25-R33（B25 第三十三轮；GAP-25/GL-11j 错编译检测体系化（批 437；莫茨金数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r33；exit code=返回值低 8 位；323→67、835→67、2188→140、5798→166、15511→151、24871→39）：
/// T1→**9**；T2→**51**；T3→**127**；T4→**67**；T5→**67**；T6→**140**；T7→**166**；T8→**151**；T9→**39**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r33_motzkin_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r33/T1_M4.man", 9),
        ("b25r33/T2_M6.man", 51),
        ("b25r33/T3_M7.man", 127),
        ("b25r33/T4_M8_mod256.man", 67),
        ("b25r33/T5_M9_mod256.man", 67),
        ("b25r33/T6_M10_mod256.man", 140),
        ("b25r33/T7_M11_mod256.man", 166),
        ("b25r33/T8_M12_mod256.man", 151),
        ("b25r33/T9_sum_M0_12_mod256.man", 39),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：莫茨金数运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH437_MOTZKIN cases={} opt_levels=4", cases.len());
}

/// B25-R34（B25 第三十四轮；GAP-25/GL-11j 错编译检测体系化（批 438；大施罗德数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r34；exit code=返回值低 8 位；394→138、1806→14、8558→110、41586→114、206098→18、1296281→153）：
/// T1→**6**；T2→**22**；T3→**90**；T4→**138**；T5→**14**；T6→**110**；T7→**114**；T8→**18**；T9→**153**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r34_schroder_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r34/T1_S2.man", 6),
        ("b25r34/T2_S3.man", 22),
        ("b25r34/T3_S4.man", 90),
        ("b25r34/T4_S5_mod256.man", 138),
        ("b25r34/T5_S6_mod256.man", 14),
        ("b25r34/T6_S7_mod256.man", 110),
        ("b25r34/T7_S8_mod256.man", 114),
        ("b25r34/T8_S9_mod256.man", 18),
        ("b25r34/T9_sum_S0_10_mod256.man", 153),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：大施罗德数运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH438_SCHRODER cases={} opt_levels=4", cases.len());
}

/// B25-R35（B25 第三十五轮；GAP-25/GL-11j 错编译检测体系化（批 439；乌拉姆螺旋对角线素数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r35；exit code=返回值低 8 位）：
/// T1→**2**；T2→**3**；T3→**3**；T4→**5**；T5→**3**；T6→**6**；T7→**4**；T8→**6**；T9→**10**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r35_ulam_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r35/T1_main_5.man", 2),
        ("b25r35/T2_anti_5.man", 3),
        ("b25r35/T3_main_7.man", 3),
        ("b25r35/T4_anti_7.man", 5),
        ("b25r35/T5_main_9.man", 3),
        ("b25r35/T6_anti_9.man", 6),
        ("b25r35/T7_main_11.man", 4),
        ("b25r35/T8_anti_11.man", 6),
        ("b25r35/T9_total_11.man", 10),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：乌拉姆螺旋运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH439_ULAM cases={} opt_levels=4", cases.len());
}

/// B25-R36（B25 第三十六轮；GAP-25/GL-11j 错编译检测体系化（批 440；雷卡曼数列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r36；exit code=返回值低 8 位）：
/// T1→**11**；T2→**42**；T3→**45**；T4→**38**；T5→**33**；T6→**28**；T7→**164**；T8→**92**；T9→**139**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r36_recaman_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r36/T1_a_10.man", 11),
        ("b25r36/T2_a_20.man", 42),
        ("b25r36/T3_a_30.man", 45),
        ("b25r36/T4_a_40.man", 38),
        ("b25r36/T5_a_50.man", 33),
        ("b25r36/T6_a_60.man", 28),
        ("b25r36/T7_a_100.man", 164),
        ("b25r36/T8_distinct_0_100.man", 92),
        ("b25r36/T9_sum_0_49_mod256.man", 139),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：雷卡曼数列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH440_RECAMAN cases={} opt_levels=4", cases.len());
}

/// B25-R37（B25 第三十七轮；GAP-25/GL-11j 错编译检测体系化（批 441；外观数列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r37；exit code=返回值低 8 位）：
/// T1→**10**；T2→**20**；T3→**34**；T4→**62**；T5→**12**；T6→**10**；T7→**11**；T8→**32**；T9→**56**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r37_look_and_say_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r37/T1_len_8.man", 10),
        ("b25r37/T2_len_10.man", 20),
        ("b25r37/T3_len_12.man", 34),
        ("b25r37/T4_len_14.man", 62),
        ("b25r37/T5_count1_10.man", 12),
        ("b25r37/T6_count2_12.man", 10),
        ("b25r37/T7_count3_14.man", 11),
        ("b25r37/T8_sum_10.man", 32),
        ("b25r37/T9_sum_12.man", 56),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：外观数列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B25_BATCH441_LOOK_AND_SAY cases={} opt_levels=4",
        cases.len()
    );
}

/// B25-R38（B25 第三十八轮；GAP-25/GL-11j 错编译检测体系化（批 442；科拉科斯基序列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r38；exit code=返回值低 8 位）：
/// T1→**10**；T2→**25**；T3→**49**；T4→**51**；T5→**151**；T6→**225**；T7→**66**；T8→**100**；T9→**59**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r38_kolakoski_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r38/T1_ones_20.man", 10),
        ("b25r38/T2_ones_50.man", 25),
        ("b25r38/T3_ones_100.man", 49),
        ("b25r38/T4_twos_100.man", 51),
        ("b25r38/T5_sum_100.man", 151),
        ("b25r38/T6_sum_150.man", 225),
        ("b25r38/T7_runs_100.man", 66),
        ("b25r38/T8_runs_150.man", 100),
        ("b25r38/T9_pos_30th_one.man", 59),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：科拉科斯基序列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH442_KOLAKOSKI cases={} opt_levels=4", cases.len());
}

/// B25-R39（B25 第三十九轮；GAP-25/GL-11j 错编译检测体系化（批 443；戈洛姆自描述序列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b25r39；exit code=返回值低 8 位）：
/// T1→**5**；T2→**8**；T3→**10**；T4→**13**；T5→**21**；T6→**27**；T7→**32**；T8→**8**；T9→**178**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r39_golomb_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r39/T1_g_10.man", 5),
        ("b25r39/T2_g_20.man", 8),
        ("b25r39/T3_g_30.man", 10),
        ("b25r39/T4_g_50.man", 13),
        ("b25r39/T5_g_100.man", 21),
        ("b25r39/T6_g_150.man", 27),
        ("b25r39/T7_g_200.man", 32),
        ("b25r39/T8_sum_1_100.man", 8),
        ("b25r39/T9_first_ge30.man", 178),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：戈洛姆序列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH443_GOLOMB cases={} opt_levels=4", cases.len());
}

/// B25-R40（B25 第四十轮；GAP-25/GL-11j 错编译检测体系化（批 444；图厄–摩尔斯序列 4 O 级（B25 收口轮）））：
/// 9 形状×4 O 级。stderr 空（归档 b25r40；exit code=返回值低 8 位）：
/// T1→**8**；T2→**32**；T3→**50**；T4→**67**；T5→**86**；T6→**17**；T7→**16**；T8→**38**；T9→**171**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B25 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b25_r40_thue_morse_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b25r40/T1_ones_16.man", 8),
        ("b25r40/T2_ones_64.man", 32),
        ("b25r40/T3_ones_100.man", 50),
        ("b25r40/T4_runs_100.man", 67),
        ("b25r40/T5_runs_128.man", 86),
        ("b25r40/T6_pairs11_100.man", 17),
        ("b25r40/T7_pairs00_100.man", 16),
        ("b25r40/T8_pos_20th_one.man", 38),
        ("b25r40/T9_weighted_100.man", 171),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：图厄–摩尔斯序列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B25_BATCH444_THUE_MORSE cases={} opt_levels=4", cases.len());
}

/// B26-R1（B26 第一轮；GAP-25/GL-11j 错编译检测体系化（批 445；德兰诺伊数 4 O 级（B26 开批）））：
/// 9 形状×4 O 级。stderr 空（归档 b26r1；exit code=返回值低 8 位）：
/// T1→**63**；T2→**147**；T3→**29**；T4→**255**；T5→**1**；T6→**35**；T7→**173**；T8→**13**；T9→**121**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r1_delannoy_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r1/T1_D3_3.man", 63),
        ("b26r1/T2_D5_5.man", 147),
        ("b26r1/T3_D6_6.man", 29),
        ("b26r1/T4_D7_7.man", 255),
        ("b26r1/T5_D8_8.man", 1),
        ("b26r1/T6_D9_9.man", 35),
        ("b26r1/T7_D10_10.man", 173),
        ("b26r1/T8_D10_5.man", 13),
        ("b26r1/T9_odd_0_10.man", 121),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：德兰诺伊数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH445_DELANNOY cases={} opt_levels=4", cases.len());
}

/// B26-R2（B26 第二轮；GAP-25/GL-11j 错编译检测体系化（批 446；纳拉亚纳数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r2；exit code=返回值低 8 位）：
/// T1→**6**；T2→**20**；T3→**50**；T4→**175**；T5→**234**；T6→**228**；T7→**172**；T8→**150**；T9→**29**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r2_narayana_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r2/T1_N4_2.man", 6),
        ("b26r2/T2_N5_3.man", 20),
        ("b26r2/T3_N6_3.man", 50),
        ("b26r2/T4_N7_4.man", 175),
        ("b26r2/T5_N8_4.man", 234),
        ("b26r2/T6_N9_5.man", 228),
        ("b26r2/T7_N10_5.man", 172),
        ("b26r2/T8_row8_sum.man", 150),
        ("b26r2/T9_odd_count.man", 29),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：纳拉亚纳数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH446_NARAYANA cases={} opt_levels=4", cases.len());
}

/// B26-R3（B26 第三轮；GAP-25/GL-11j 错编译检测体系化（批 447；帕多瓦数列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r3；exit code=返回值低 8 位）：
/// T1→**12**；T2→**49**；T3→**200**；T4→**48**；T5→**1**；T6→**13**；T7→**109**；T8→**46**；T9→**24**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r3_padovan_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r3/T1_P10.man", 12),
        ("b26r3/T2_P15.man", 49),
        ("b26r3/T3_P20.man", 200),
        ("b26r3/T4_P25.man", 48),
        ("b26r3/T5_P30.man", 1),
        ("b26r3/T6_P35.man", 13),
        ("b26r3/T7_P40.man", 109),
        ("b26r3/T8_sum_0_20.man", 46),
        ("b26r3/T9_odd_0_40.man", 24),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：帕多瓦数列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH447_PADOVAN cases={} opt_levels=4", cases.len());
}

/// B26-R4（B26 第四轮；GAP-25/GL-11j 错编译检测体系化（批 448；佩兰数列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r4；exit code=返回值低 8 位）：
/// T1→**17**；T2→**68**；T3→**21**；T4→**106**；T5→**2**；T6→**181**；T7→**14**；T8→**104**；T9→**10**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r4_perrin_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r4/T1_q10.man", 17),
        ("b26r4/T2_q15.man", 68),
        ("b26r4/T3_q20.man", 21),
        ("b26r4/T4_q25.man", 106),
        ("b26r4/T5_q30.man", 2),
        ("b26r4/T6_q40.man", 181),
        ("b26r4/T7_q50.man", 14),
        ("b26r4/T8_sum_0_20.man", 104),
        ("b26r4/T9_divcount_2_30.man", 10),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：佩兰数列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH448_PERRIN cases={} opt_levels=4", cases.len());
}

/// B26-R5（B26 第五轮；GAP-25/GL-11j 错编译检测体系化（批 449；特里波纳契数列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r5；exit code=返回值低 8 位）：
/// T1→**81**；T2→**169**；T3→**50**；T4→**20**；T5→**127**；T6→**177**；T7→**24**；T8→**60**；T9→**15**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r5_tribonacci_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r5/T1_T10.man", 81),
        ("b26r5/T2_T15.man", 169),
        ("b26r5/T3_T20.man", 50),
        ("b26r5/T4_T25.man", 20),
        ("b26r5/T5_T30.man", 127),
        ("b26r5/T6_T35.man", 177),
        ("b26r5/T7_T40.man", 24),
        ("b26r5/T8_sum_0_20.man", 60),
        ("b26r5/T9_odd_0_30.man", 15),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：特里波纳契数列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH449_TRIBONACCI cases={} opt_levels=4", cases.len());
}

/// B26-R6（B26 第六轮；GAP-25/GL-11j 错编译检测体系化（批 450；莱昂纳多数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r6；exit code=返回值低 8 位）：
/// T1→**15**；T2→**67**；T3→**177**；T4→**181**；T5→**131**；T6→**97**；T7→**185**；T8→**30**；T9→**203**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r6_leonardo_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r6/T1_L5.man", 15),
        ("b26r6/T2_L8.man", 67),
        ("b26r6/T3_L10.man", 177),
        ("b26r6/T4_L15.man", 181),
        ("b26r6/T5_L20.man", 131),
        ("b26r6/T6_L25.man", 97),
        ("b26r6/T7_L30.man", 185),
        ("b26r6/T8_sum_0_15.man", 30),
        ("b26r6/T9_sum_0_20.man", 203),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：莱昂纳多数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH450_LEONARDO cases={} opt_levels=4", cases.len());
}

/// B26-R7（B26 第七轮；GAP-25/GL-11j 错编译检测体系化（批 451；费马数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r7；exit code=返回值低 8 位）：
/// T1→**3**；T2→**17**；T3→**155**；T4→**1**；T5→**1**；T6→**0**；T7→**0**；T8→**129**；T9→**5**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r7_fermat_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r7/T1_F0_256.man", 3),
        ("b26r7/T2_F2_256.man", 17),
        ("b26r7/T3_F4_641.man", 155),
        ("b26r7/T4_prime_F3.man", 1),
        ("b26r7/T5_prime_F4.man", 1),
        ("b26r7/T6_prime_F5.man", 0),
        ("b26r7/T7_F5_641.man", 0),
        ("b26r7/T8_F5_div641_256.man", 129),
        ("b26r7/T9_primecount_0_5.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：费马数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH451_FERMAT cases={} opt_levels=4", cases.len());
}

/// B26-R8（B26 第八轮；GAP-25/GL-11j 错编译检测体系化（批 452；卡罗尔/凯尼亚数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r8；exit code=返回值低 8 位）：
/// T1→**223**；T2→**191**；T3→**127**；T4→**255**；T5→**31**；T6→**63**；T7→**127**；T8→**6**；T9→**6**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r8_carol_kynea_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r8/T1_C4.man", 223),
        ("b26r8/T2_C5.man", 191),
        ("b26r8/T3_C6.man", 127),
        ("b26r8/T4_C7.man", 255),
        ("b26r8/T5_K4.man", 31),
        ("b26r8/T6_K5.man", 63),
        ("b26r8/T7_K6.man", 127),
        ("b26r8/T8_carol_primes_10.man", 6),
        ("b26r8/T9_kynea_primes_10.man", 6),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：卡罗尔/凯尼亚数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B26_BATCH452_CAROL_KYNEA cases={} opt_levels=4",
        cases.len()
    );
}

/// B26-R9（B26 第九轮；GAP-25/GL-11j 错编译检测体系化（批 453；伍德尔/卡伦数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r9；exit code=返回值低 8 位）：
/// T1→**23**；T2→**159**；T3→**127**；T4→**255**；T5→**65**；T6→**161**；T7→**129**；T8→**3**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r9_woodall_cullen_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r9/T1_W3.man", 23),
        ("b26r9/T2_W5.man", 159),
        ("b26r9/T3_W6.man", 127),
        ("b26r9/T4_W8.man", 255),
        ("b26r9/T5_C4.man", 65),
        ("b26r9/T6_C5.man", 161),
        ("b26r9/T7_C6.man", 129),
        ("b26r9/T8_woodall_primes_20.man", 3),
        ("b26r9/T9_cullen_primes_20.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：伍德尔/卡伦数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B26_BATCH453_WOODALL_CULLEN cases={} opt_levels=4",
        cases.len()
    );
}

/// B26-R10（B26 第十轮；GAP-25/GL-11j 错编译检测体系化（批 454；哈沙德数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r10；exit code=返回值低 8 位）：
/// T1→**33**；T2→**128**；T3→**213**；T4→**198**；T5→**100**；T6→**131**；T7→**210**；T8→**9**；T9→**158**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r10_harshad_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r10/T1_cnt_100.man", 33),
        ("b26r10/T2_cnt_500.man", 128),
        ("b26r10/T3_cnt_1000.man", 213),
        ("b26r10/T4_sum_100.man", 198),
        ("b26r10/T5_sum_500.man", 100),
        ("b26r10/T6_sum_1000.man", 131),
        ("b26r10/T7_dssum_1000.man", 210),
        ("b26r10/T8_ds10_1000.man", 9),
        ("b26r10/T9_even_1000.man", 158),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：哈沙德数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH454_HARSHAD cases={} opt_levels=4", cases.len());
}

/// B26-R11（B26 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 455；斯芬尼克数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r11；exit code=返回值低 8 位）：
/// T1→**5**；T2→**61**；T3→**135**；T4→**77**；T5→**152**；T6→**204**；T7→**222**；T8→**42**；T9→**226**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r11_sphenic_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r11/T1_cnt_100.man", 5),
        ("b26r11/T2_cnt_500.man", 61),
        ("b26r11/T3_cnt_1000.man", 135),
        ("b26r11/T4_cnt_5000_mod.man", 77),
        ("b26r11/T5_sum_1000.man", 152),
        ("b26r11/T6_sum_5000.man", 204),
        ("b26r11/T7_nth_20.man", 222),
        ("b26r11/T8_odd_1000.man", 42),
        ("b26r11/T9_max_1000_mod.man", 226),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：斯芬尼克数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH455_SPHENIC cases={} opt_levels=4", cases.len());
}

/// B26-R12（B26 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 456；无平方因子数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r12；exit code=返回值低 8 位）：
/// T1→**61**；T2→**96**；T3→**226**；T4→**228**；T5→**141**；T6→**31**；T7→**163**；T8→**148**；T9→**51**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r12_squarefree_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r12/T1_cnt_100.man", 61),
        ("b26r12/T2_cnt_1000_mod.man", 96),
        ("b26r12/T3_cnt_5000_mod.man", 226),
        ("b26r12/T4_sum_1000.man", 228),
        ("b26r12/T5_sum_5000.man", 141),
        ("b26r12/T6_nth_20.man", 31),
        ("b26r12/T7_nth_100.man", 163),
        ("b26r12/T8_odd_1000_mod.man", 148),
        ("b26r12/T9_div6_1000.man", 51),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：无平方因子数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH456_SQUAREFREE cases={} opt_levels=4", cases.len());
}

/// B26-R13（B26 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 457；强力数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r13；exit code=返回值低 8 位）：
/// T1→**14**；T2→**54**；T3→**128**；T4→**1**；T5→**45**；T6→**169**；T7→**196**；T8→**21**；T9→**31**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r13_powerful_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r13/T1_cnt_100.man", 14),
        ("b26r13/T2_cnt_1000.man", 54),
        ("b26r13/T3_cnt_5000.man", 128),
        ("b26r13/T4_sum_1000.man", 1),
        ("b26r13/T5_sum_5000.man", 45),
        ("b26r13/T6_nth_20.man", 169),
        ("b26r13/T7_nth_21.man", 196),
        ("b26r13/T8_odd_1000.man", 21),
        ("b26r13/T9_squares_1000.man", 31),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：强力数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH457_POWERFUL cases={} opt_levels=4", cases.len());
}

/// B26-R14（B26 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 458；吸血鬼数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r14；exit code=返回值低 8 位）：
/// T1→**7**；T2→**130**；T3→**236**；T4→**224**；T5→**250**；T6→**35**；T7→**139**；T8→**229**；T9→**243**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r14_vampire_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r14/T1_count.man", 7),
        ("b26r14/T2_sum_mod.man", 130),
        ("b26r14/T3_min_mod.man", 236),
        ("b26r14/T4_max_mod.man", 224),
        ("b26r14/T5_nth4_mod.man", 250),
        ("b26r14/T6_nth5_mod.man", 35),
        ("b26r14/T7_nth6_mod.man", 139),
        ("b26r14/T8_sum_a_mod.man", 229),
        ("b26r14/T9_sum_b_mod.man", 243),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：吸血鬼数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH458_VAMPIRE cases={} opt_levels=4", cases.len());
}

/// B26-R15（B26 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 459；素积数/幸运数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r15；exit code=返回值低 8 位）：
/// T1→**210**；T2→**6**；T3→**78**；T4→**46**；T5→**106**；T6→**13**；T7→**23**；T8→**61**；T9→**110**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r15_primorial_fortunate_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r15/T1_prim4_mod.man", 210),
        ("b26r15/T2_prim5_mod.man", 6),
        ("b26r15/T3_prim6_mod.man", 78),
        ("b26r15/T4_prim7_mod.man", 46),
        ("b26r15/T5_prim8_mod.man", 106),
        ("b26r15/T6_fort4.man", 13),
        ("b26r15/T7_fort5.man", 23),
        ("b26r15/T8_fort10.man", 61),
        ("b26r15/T9_sum_fort_1_8.man", 110),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：素积数/Fortunate 数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B26_BATCH459_PRIMORIAL_FORTUNATE cases={} opt_levels=4",
        cases.len()
    );
}

/// B26-R16（B26 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 460；威佐夫对/贝蒂序列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r16；exit code=返回值低 8 位）：
/// T1→**16**；T2→**32**；T3→**48**；T4→**80**；T5→**161**；T6→**26**；T7→**52**；T8→**130**；T9→**139**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r16_wythoff_beatty_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r16/T1_a10.man", 16),
        ("b26r16/T2_a20.man", 32),
        ("b26r16/T3_a30.man", 48),
        ("b26r16/T4_a50.man", 80),
        ("b26r16/T5_a100.man", 161),
        ("b26r16/T6_b10.man", 26),
        ("b26r16/T7_b20.man", 52),
        ("b26r16/T8_b50.man", 130),
        ("b26r16/T9_sum_b_1_10.man", 139),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：威佐夫对/贝蒂序列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH460_WYTHOFF cases={} opt_levels=4", cases.len());
}

/// B26-R17（B26 第十七轮；GAP-25/GL-11j 错编译检测体系化（批 461；格雷码 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r17；exit code=返回值低 8 位）：
/// T1→**7**；T2→**15**；T3→**30**；T4→**43**；T5→**86**；T6→**128**；T7→**100**；T8→**4**；T9→**120**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r17_gray_code_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r17/T1_g5.man", 7),
        ("b26r17/T2_g10.man", 15),
        ("b26r17/T3_g20.man", 30),
        ("b26r17/T4_g50.man", 43),
        ("b26r17/T5_g100.man", 86),
        ("b26r17/T6_g255.man", 128),
        ("b26r17/T7_igray_86.man", 100),
        ("b26r17/T8_popc_g100.man", 4),
        ("b26r17/T9_sum_g_0_15.man", 120),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：格雷码运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH461_GRAY_CODE cases={} opt_levels=4", cases.len());
}

/// B26-R18（B26 第十八轮；GAP-25/GL-11j 错编译检测体系化（批 462；汉诺塔 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r18；exit code=返回值低 8 位）：
/// T1→**15**；T2→**31**；T3→**63**；T4→**127**；T5→**255**；T6→**122**；T7→**49**；T8→**167**；T9→**158**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r18_tower_of_hanoi_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r18/T1_T4.man", 15),
        ("b26r18/T2_T5.man", 31),
        ("b26r18/T3_T6.man", 63),
        ("b26r18/T4_T7.man", 127),
        ("b26r18/T5_T8.man", 255),
        ("b26r18/T6_hsum5.man", 122),
        ("b26r18/T7_hsum6.man", 49),
        ("b26r18/T8_hsum7.man", 167),
        ("b26r18/T9_hsum8.man", 158),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：汉诺塔运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH462_HANOI cases={} opt_levels=4", cases.len());
}

/// B26-R19（B26 第十九轮；GAP-25/GL-11j 错编译检测体系化（批 463；Nim/减法游戏 SG 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r19；exit code=返回值低 8 位）：
/// T1→**2**；T2→**6**；T3→**7**；T4→**17**；T5→**1**；T6→**3**；T7→**11**；T8→**30**；T9→**29**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r19_nim_subtraction_sg_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r19/T1_nim_3_4_5.man", 2),
        ("b26r19/T2_nim_7_8_9.man", 6),
        ("b26r19/T3_nim_1_2_4.man", 7),
        ("b26r19/T4_nim_12_15_18.man", 17),
        ("b26r19/T5_win_3_4_5.man", 1),
        ("b26r19/T6_win_5_6_7.man", 3),
        ("b26r19/T7_xor_upto_10.man", 11),
        ("b26r19/T8_pcount_100.man", 30),
        ("b26r19/T9_g1count_100.man", 29),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Nim/减法游戏 SG 运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH463_NIM_SG cases={} opt_levels=4", cases.len());
}

/// B26-R20（B26 第二十轮；GAP-25/GL-11j 错编译检测体系化（批 464；帕斯卡三角 mod 2 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r20；exit code=返回值低 8 位）：
/// T1→**4**；T2→**16**；T3→**32**；T4→**64**；T5→**8**；T6→**128**；T7→**37**；T8→**243**；T9→**217**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r20_pascal_mod2_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r20/T1_row_10.man", 4),
        ("b26r20/T2_row_15.man", 16),
        ("b26r20/T3_row_31.man", 32),
        ("b26r20/T4_row_63.man", 64),
        ("b26r20/T5_row_100.man", 8),
        ("b26r20/T6_row_127.man", 128),
        ("b26r20/T7_tri_10.man", 37),
        ("b26r20/T8_tri_31.man", 243),
        ("b26r20/T9_tri_63_mod.man", 217),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：帕斯卡三角 mod 2 运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B26_BATCH464_PASCAL_MOD2 cases={} opt_levels=4",
        cases.len()
    );
}

/// B26-R21（B26 第二十一轮；GAP-25/GL-11j 错编译检测体系化（批 465；鲁丁–夏皮罗序列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r21；exit code=返回值低 8 位）：
/// T1→**12**；T2→**28**；T3→**44**；T4→**56**；T5→**17**；T6→**52**；T7→**16**；T8→**28**；T9→**206**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r21_rudin_shapiro_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r21/T1_ones_0_31.man", 12),
        ("b26r21/T2_ones_0_63.man", 28),
        ("b26r21/T3_ones_0_100.man", 44),
        ("b26r21/T4_ones_0_127.man", 56),
        ("b26r21/T5_runs_0_31.man", 17),
        ("b26r21/T6_runs_0_100.man", 52),
        ("b26r21/T7_ones_32_63.man", 16),
        ("b26r21/T8_ones_64_127.man", 28),
        ("b26r21/T9_isum_0_31.man", 206),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：鲁丁–夏皮罗序列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B26_BATCH465_RUDIN_SHAPIRO cases={} opt_levels=4",
        cases.len()
    );
}

/// B26-R22（B26 第二十二轮；GAP-25/GL-11j 错编译检测体系化（批 466；纸折叠序列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r22；exit code=返回值低 8 位）：
/// T1→**17**；T2→**33**；T3→**52**；T4→**64**；T5→**32**；T6→**51**；T7→**9**；T8→**240**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r22_paperfolding_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r22/T1_ones_1_32.man", 17),
        ("b26r22/T2_ones_1_64.man", 33),
        ("b26r22/T3_ones_1_100.man", 52),
        ("b26r22/T4_ones_1_127.man", 64),
        ("b26r22/T5_runs_1_63.man", 32),
        ("b26r22/T6_runs_1_100.man", 51),
        ("b26r22/T7_ones_1_16.man", 9),
        ("b26r22/T8_wsum_1_64.man", 240),
        ("b26r22/T9_pf_127.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：纸折叠序列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B26_BATCH466_PAPERFOLDING cases={} opt_levels=4",
        cases.len()
    );
}

/// B26-R23（B26 第二十三轮；GAP-25/GL-11j 错编译检测体系化（批 467；范埃克序列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r23；exit code=返回值低 8 位）：
/// T1→**6**；T2→**4**；T3→**17**；T4→**1**；T5→**23**；T6→**25**；T7→**56**；T8→**193**；T9→**24**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r23_van_eck_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r23/T1_v9.man", 6),
        ("b26r23/T2_v16.man", 4),
        ("b26r23/T3_v40.man", 17),
        ("b26r23/T4_v50.man", 1),
        ("b26r23/T5_v100.man", 23),
        ("b26r23/T6_zeros_100.man", 25),
        ("b26r23/T7_max_100.man", 56),
        ("b26r23/T8_sum_100.man", 193),
        ("b26r23/T9_distinct_100.man", 24),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：范埃克序列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH467_VAN_ECK cases={} opt_levels=4", cases.len());
}

/// B26-R24（B26 第二十四轮；GAP-25/GL-11j 错编译检测体系化（批 468；霍夫施塔特 Q 序列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r24；exit code=返回值低 8 位）：
/// T1→**6**；T2→**12**；T3→**16**；T4→**25**；T5→**40**；T6→**56**；T7→**17**；T8→**9**；T9→**32**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r24_hofstadter_q_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r24/T1_Q10.man", 6),
        ("b26r24/T2_Q20.man", 12),
        ("b26r24/T3_Q30.man", 16),
        ("b26r24/T4_Q50.man", 25),
        ("b26r24/T5_Q70.man", 40),
        ("b26r24/T6_Q100.man", 56),
        ("b26r24/T7_sum_1_30.man", 17),
        ("b26r24/T8_odd_1_30.man", 9),
        ("b26r24/T9_max_1_50.man", 32),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：霍夫施塔特 Q 序列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B26_BATCH468_HOFSTADTER_Q cases={} opt_levels=4",
        cases.len()
    );
}

/// B26-R25（B26 第二十五轮；GAP-25/GL-11j 错编译检测体系化（批 469；米安–乔拉序列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r25；exit code=返回值低 8 位）：
/// T1→**81**；T2→**204**；T3→**252**；T4→**34**；T5→**219**；T6→**54**；T7→**32**；T8→**2**；T9→**245**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r25_mian_chowla_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r25/T1_a10.man", 81),
        ("b26r25/T2_a15.man", 204),
        ("b26r25/T3_a16.man", 252),
        ("b26r25/T4_a17_mod.man", 34),
        ("b26r25/T5_a20_mod.man", 219),
        ("b26r25/T6_a25_mod.man", 54),
        ("b26r25/T7_a30_mod.man", 32),
        ("b26r25/T8_sum_1_15.man", 2),
        ("b26r25/T9_sum_1_20.man", 245),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：米安–乔拉序列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B26_BATCH469_MIAN_CHOWLA cases={} opt_levels=4",
        cases.len()
    );
}

/// B26-R26（B26 第二十六轮；GAP-25/GL-11j 错编译检测体系化（批 470；斯坦利序列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r26；exit code=返回值低 8 位）：
/// T1→**24**；T2→**64**；T3→**106**；T4→**252**；T5→**147**；T6→**28**；T7→**85**；T8→**118**；T9→**94**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r26_stanley_cantor_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r26/T1_cnt_100.man", 24),
        ("b26r26/T2_cnt_500.man", 64),
        ("b26r26/T3_cnt_1000.man", 106),
        ("b26r26/T4_sum_100.man", 252),
        ("b26r26/T5_sum_1000.man", 147),
        ("b26r26/T6_nth_10.man", 28),
        ("b26r26/T7_nth_20.man", 85),
        ("b26r26/T8_nth_30.man", 118),
        ("b26r26/T9_max_100.man", 94),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：斯坦利序列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH470_STANLEY cases={} opt_levels=4", cases.len());
}

/// B26-R27（B26 第二十七轮；GAP-25/GL-11j 错编译检测体系化（批 471；斐波那契词 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r27；exit code=返回值低 8 位）：
/// T1→**144**；T2→**55**；T3→**111**；T4→**33**；T5→**121**；T6→**144**；T7→**33**；T8→**88**；T9→**21**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r27_fibonacci_word_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r27/T1_len_10.man", 144),
        ("b26r27/T2_ones_10.man", 55),
        ("b26r27/T3_runs_10.man", 111),
        ("b26r27/T4_zz_10.man", 33),
        ("b26r27/T5_len_12.man", 121),
        ("b26r27/T6_ones_12.man", 144),
        ("b26r27/T7_runs_12.man", 33),
        ("b26r27/T8_zz_12.man", 88),
        ("b26r27/T9_ones_8.man", 21),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：斐波那契词运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH471_FIB_WORD cases={} opt_levels=4", cases.len());
}

/// B26-R28（B26 第二十八轮；GAP-25/GL-11j 错编译检测体系化（批 472；雅各布斯塔尔数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r28；exit code=返回值低 8 位）：
/// T1→**11**；T2→**43**；T3→**85**；T4→**171**；T5→**85**；T6→**85**；T7→**21**；T8→**170**；T9→**7**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r28_jacobsthal_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r28/T1_J5.man", 11),
        ("b26r28/T2_J7.man", 43),
        ("b26r28/T3_J8.man", 85),
        ("b26r28/T4_J9.man", 171),
        ("b26r28/T5_J10_mod.man", 85),
        ("b26r28/T6_J12_mod.man", 85),
        ("b26r28/T7_sum_0_5.man", 21),
        ("b26r28/T8_sum_0_8.man", 170),
        ("b26r28/T9_div3_20.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：雅各布斯塔尔数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH472_JACOBSTHAL cases={} opt_levels=4", cases.len());
}

/// B26-R29（B26 第二十九轮；GAP-25/GL-11j 错编译检测体系化（批 473；佩尔数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r29；exit code=返回值低 8 位）：
/// T1→**29**；T2→**152**；T3→**74**；T4→**36**；T5→**209**；T6→**146**；T7→**60**；T8→**219**；T9→**10**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r29_pell_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r29/T1_P5.man", 29),
        ("b26r29/T2_P8_mod.man", 152),
        ("b26r29/T3_P10_mod.man", 74),
        ("b26r29/T4_P12_mod.man", 36),
        ("b26r29/T5_P15_mod.man", 209),
        ("b26r29/T6_P18_mod.man", 146),
        ("b26r29/T7_P20_mod.man", 60),
        ("b26r29/T8_sum_0_10.man", 219),
        ("b26r29/T9_odd_0_20.man", 10),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：佩尔数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH473_PELL cases={} opt_levels=4", cases.len());
}

/// B26-R30（B26 第三十轮；GAP-25/GL-11j 错编译检测体系化（批 474；NSW 数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r30；exit code=返回值低 8 位）：
/// T1→**41**；T2→**65**；T3→**35**；T4→**145**；T5→**95**；T6→**195**；T7→**145**；T8→**109**；T9→**16**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r30_nsw_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r30/T1_S5.man", 41),
        ("b26r30/T2_S8_mod.man", 65),
        ("b26r30/T3_S10_mod.man", 35),
        ("b26r30/T4_S12_mod.man", 145),
        ("b26r30/T5_S15_mod.man", 95),
        ("b26r30/T6_S18_mod.man", 195),
        ("b26r30/T7_S20_mod.man", 145),
        ("b26r30/T8_sum_0_10.man", 109),
        ("b26r30/T9_odd_0_15.man", 16),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：NSW 数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH474_NSW cases={} opt_levels=4", cases.len());
}

/// B26-R31（B26 第三十一轮；GAP-25/GL-11j 错编译检测体系化（批 475；欧拉锯齿数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r31；exit code=返回值低 8 位）：
/// T1→**5**；T2→**16**；T3→**61**；T4→**105**；T5→**89**；T6→**173**；T7→**213**；T8→**81**；T9→**214**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r31_euler_zigzag_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r31/T1_E4.man", 5),
        ("b26r31/T2_E5.man", 16),
        ("b26r31/T3_E6.man", 61),
        ("b26r31/T4_E8_mod.man", 105),
        ("b26r31/T5_E10_mod.man", 89),
        ("b26r31/T6_E12_mod.man", 173),
        ("b26r31/T7_E14_mod.man", 213),
        ("b26r31/T8_E16_mod.man", 81),
        ("b26r31/T9_sum_0_12.man", 214),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：欧拉锯齿数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B26_BATCH475_EULER_ZIGZAG cases={} opt_levels=4",
        cases.len()
    );
}

/// B26-R32（B26 第三十二轮；GAP-25/GL-11j 错编译检测体系化（批 476；双阶乘/超阶乘/超超阶乘 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r32；exit code=返回值低 8 位）：
/// T1→**105**；T2→**177**；T3→**155**；T4→**223**；T5→**128**；T6→**203**；T7→**170**；T8→**215**；T9→**75**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r32_double_super_hyper_factorial_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r32/T1_df7.man", 105),
        ("b26r32/T2_df9.man", 177),
        ("b26r32/T3_df11.man", 155),
        ("b26r32/T4_df13.man", 223),
        ("b26r32/T5_df8.man", 128),
        ("b26r32/T6_sf6.man", 203),
        ("b26r32/T7_sf8.man", 170),
        ("b26r32/T8_sf10.man", 215),
        ("b26r32/T9_hf7.man", 75),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：双阶乘/超阶乘/超超阶乘运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH476_FACTORIALS cases={} opt_levels=4", cases.len());
}

/// B26-R33（B26 第三十三轮；GAP-25/GL-11j 错编译检测体系化（批 477；扩展欧几里得 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r33；exit code=返回值低 8 位）：
/// T1→**21**；T2→**2**；T3→**247**；T4→**47**；T5→**253**；T6→**7**；T7→**167**；T8→**143**；T9→**7**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r33_extended_gcd_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r33/T1_gcd_1071_462.man", 21),
        ("b26r33/T2_gcd_240_46.man", 2),
        ("b26r33/T3_x_240_46.man", 247),
        ("b26r33/T4_y_240_46.man", 47),
        ("b26r33/T5_x_1071_462.man", 253),
        ("b26r33/T6_y_1071_462.man", 7),
        ("b26r33/T7_inv_3_250.man", 167),
        ("b26r33/T8_inv_7_200.man", 143),
        ("b26r33/T9_sols_3_5_100.man", 7),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：扩展欧几里得运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B26_BATCH477_EXTENDED_GCD cases={} opt_levels=4",
        cases.len()
    );
}

/// B26-R34（B26 第三十四轮；GAP-25/GL-11j 错编译检测体系化（批 478；中国剩余定理 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r34；exit code=返回值低 8 位）：
/// T1→**23**；T2→**23**；T3→**187**；T4→**52**；T5→**17**；T6→**17**；T7→**57**；T8→**1**；T9→**76**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r34_crt_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r34/T1_sys1.man", 23),
        ("b26r34/T2_sys2.man", 23),
        ("b26r34/T3_sys3.man", 187),
        ("b26r34/T4_sys4.man", 52),
        ("b26r34/T5_sys5_mod.man", 17),
        ("b26r34/T6_crt2_a.man", 17),
        ("b26r34/T7_crt2_b.man", 57),
        ("b26r34/T8_sys8.man", 1),
        ("b26r34/T9_sys9_mod.man", 76),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：中国剩余定理解值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH478_CRT cases={} opt_levels=4", cases.len());
}

/// B26-R35（B26 第三十五轮；GAP-25/GL-11j 错编译检测体系化（批 479；两平方和表示计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r35；exit code=返回值低 8 位）：
/// T1→**4**；T2→**8**；T3→**12**；T4→**16**；T5→**16**；T6→**24**；T7→**43**；T8→**217**；T9→**79**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r35_sum_of_two_squares_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r35/T1_r2_1.man", 4),
        ("b26r35/T2_r2_5.man", 8),
        ("b26r35/T3_r2_25.man", 12),
        ("b26r35/T4_r2_65.man", 16),
        ("b26r35/T5_r2_125.man", 16),
        ("b26r35/T6_r2_325.man", 24),
        ("b26r35/T7_rep_100.man", 43),
        ("b26r35/T8_sumrep_100.man", 217),
        ("b26r35/T9_rep_200.man", 79),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：两平方和表示计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B26_BATCH479_TWO_SQUARES cases={} opt_levels=4",
        cases.len()
    );
}

/// B26-R36（B26 第三十六轮；GAP-25/GL-11j 错编译检测体系化（批 480；卡迈克尔数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r36；exit code=返回值低 8 位）：
/// T1→**7**；T2→**129**；T3→**49**；T4→**81**；T5→**193**；T6→**161**；T7→**5**；T8→**201**；T9→**207**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r36_carmichael_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r36/T1_cnt_10000.man", 7),
        ("b26r36/T2_sum_10000.man", 129),
        ("b26r36/T3_nth1.man", 49),
        ("b26r36/T4_nth2.man", 81),
        ("b26r36/T5_nth3.man", 193),
        ("b26r36/T6_nth4.man", 161),
        ("b26r36/T7_nth5.man", 5),
        ("b26r36/T8_nth6.man", 201),
        ("b26r36/T9_nth7.man", 207),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：卡迈克尔数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH480_CARMICHAEL cases={} opt_levels=4", cases.len());
}

/// B26-R37（B26 第三十七轮；GAP-25/GL-11j 错编译检测体系化（批 481；史密斯数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r37；exit code=返回值低 8 位）：
/// T1→**6**；T2→**20**；T3→**49**；T4→**4**；T5→**4**；T6→**85**；T7→**9**；T8→**122**；T9→**227**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r37_smith_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r37/T1_cnt_100.man", 6),
        ("b26r37/T2_cnt_500.man", 20),
        ("b26r37/T3_cnt_1000.man", 49),
        ("b26r37/T4_sum_1000.man", 4),
        ("b26r37/T5_nth1.man", 4),
        ("b26r37/T6_nth5.man", 85),
        ("b26r37/T7_nth10.man", 9),
        ("b26r37/T8_nth15.man", 122),
        ("b26r37/T9_nth20.man", 227),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：史密斯数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH481_SMITH cases={} opt_levels=4", cases.len());
}

/// B26-R38（B26 第三十八轮；GAP-25/GL-11j 错编译检测体系化（批 482；蒙乔森/杜德尼数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r38；exit code=返回值低 8 位）：
/// T1→**2**；T2→**107**；T3→**108**；T4→**6**；T5→**49**；T6→**200**；T7→**168**；T8→**227**；T9→**133**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r38_munchausen_dudeney_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r38/T1_munch_cnt.man", 2),
        ("b26r38/T2_munch_nth2_mod.man", 107),
        ("b26r38/T3_munch_sum_mod.man", 108),
        ("b26r38/T4_dud_cnt.man", 6),
        ("b26r38/T5_dud_nth3_mod.man", 49),
        ("b26r38/T6_dud_nth4_mod.man", 200),
        ("b26r38/T7_dud_nth5_mod.man", 168),
        ("b26r38/T8_dud_nth6_mod.man", 227),
        ("b26r38/T9_dud_sum_mod.man", 133),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：蒙乔森/杜德尼数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B26_BATCH482_MUNCHAUSEN_DUDENEY cases={} opt_levels=4",
        cases.len()
    );
}

/// B26-R39（B26 第三十九轮；GAP-25/GL-11j 错编译检测体系化（批 483；普洛尼克/中心多边形数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b26r39；exit code=返回值低 8 位）：
/// T1→**32**；T2→**160**；T3→**124**；T4→**18**；T5→**109**；T6→**16**；T7→**176**；T8→**14**；T9→**13**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r39_pronic_centered_polygonal_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r39/T1_pronic_cnt_1000.man", 32),
        ("b26r39/T2_pronic_sum_1000.man", 160),
        ("b26r39/T3_pronic_20th.man", 124),
        ("b26r39/T4_ctri_cnt_500.man", 18),
        ("b26r39/T5_ctri_sum_500.man", 109),
        ("b26r39/T6_csq_cnt_500.man", 16),
        ("b26r39/T7_csq_sum_500.man", 176),
        ("b26r39/T8_cpen_cnt_500.man", 14),
        ("b26r39/T9_chex_cnt_500.man", 13),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：普洛尼克/中心多边形数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B26_BATCH483_PRONIC_CENTERED cases={} opt_levels=4",
        cases.len()
    );
}

/// B26-R40（B26 第四十轮；GAP-25/GL-11j 错编译检测体系化（批 484；佩尔–卢卡斯数 4 O 级（B26 收口轮）））：
/// 9 形状×4 O 级。stderr 空（归档 b26r40；exit code=返回值低 8 位）：
/// T1→**82**；T2→**222**；T3→**130**；T4→**226**；T5→**70**；T6→**110**；T7→**178**；T8→**190**；T9→**218**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B26 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b26_r40_pell_lucas_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b26r40/T1_Q5.man", 82),
        ("b26r40/T2_Q7_mod.man", 222),
        ("b26r40/T3_Q8_mod.man", 130),
        ("b26r40/T4_Q9_mod.man", 226),
        ("b26r40/T5_Q10_mod.man", 70),
        ("b26r40/T6_Q11_mod.man", 110),
        ("b26r40/T7_Q13_mod.man", 178),
        ("b26r40/T8_Q15_mod.man", 190),
        ("b26r40/T9_sum_0_10.man", 218),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：佩尔–卢卡斯数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B26_BATCH484_PELL_LUCAS cases={} opt_levels=4", cases.len());
}

/// B27-R1（B27 第一轮；GAP-25/GL-11j 错编译检测体系化（批 485；卡特兰数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r1；exit code=返回值低 8 位）：
/// T1→**42**；T2→**156**；T3→**125**；T4→**100**；T5→**72**；T6→**162**；T7→**139**；T8→**7**；T9→**73**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r1_catalan_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r1/T1_C5.man", 42),
        ("b27r1/T2_C10.man", 156),
        ("b27r1/T3_C15.man", 125),
        ("b27r1/T4_C20.man", 100),
        ("b27r1/T5_C100.man", 72),
        ("b27r1/T6_sum_0_10.man", 162),
        ("b27r1/T7_sum_0_20.man", 139),
        ("b27r1/T8_odd_cnt_100.man", 7),
        ("b27r1/T9_mod4zero_cnt_100.man", 73),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：卡特兰数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH485_CATALAN cases={} opt_levels=4", cases.len());
}

/// B27-R2（B27 第二轮；GAP-25/GL-11j 错编译检测体系化（批 486；有序贝尔数（Fubini） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r2；exit code=返回值低 8 位）：
/// T1→**13**；T2→**29**；T3→**189**；T4→**139**；T5→**107**；T6→**157**；T7→**75**；T8→**213**；T9→**93**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r2_fubini_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r2/T1_F3.man", 13),
        ("b27r2/T2_F5.man", 29),
        ("b27r2/T3_F7.man", 189),
        ("b27r2/T4_F10.man", 139),
        ("b27r2/T5_F20.man", 107),
        ("b27r2/T6_F25.man", 157),
        ("b27r2/T7_F30.man", 75),
        ("b27r2/T8_sum_0_10.man", 213),
        ("b27r2/T9_sum_0_20.man", 93),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：有序贝尔数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH486_FUBINI cases={} opt_levels=4", cases.len());
}

/// B27-R3（B27 第三轮；GAP-25/GL-11j 错编译检测体系化（批 487；电话数（对合数） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r3；exit code=返回值低 8 位）：
/// T1→**1**；T2→**10**；T3→**252**；T4→**24**；T5→**120**；T6→**224**；T7→**160**；T8→**152**；T9→**32**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r3_telephone_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r3/T1_I0.man", 1),
        ("b27r3/T2_I4.man", 10),
        ("b27r3/T3_I8.man", 252),
        ("b27r3/T4_I10.man", 24),
        ("b27r3/T5_I12.man", 120),
        ("b27r3/T6_I15.man", 224),
        ("b27r3/T7_I20.man", 160),
        ("b27r3/T8_sum_0_12.man", 152),
        ("b27r3/T9_sum_0_20.man", 32),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：电话数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH487_TELEPHONE cases={} opt_levels=4", cases.len());
}

/// B27-R4（B27 第四轮；GAP-25/GL-11j 错编译检测体系化（批 488；约数个数 τ(n) 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r4；exit code=返回值低 8 位）：
/// T1→**30**；T2→**32**；T3→**11**；T4→**24**；T5→**226**；T6→**157**；T7→**32**；T8→**10**；T9→**168**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r4_divisor_count_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r4/T1_tau_720.man", 30),
        ("b27r4/T2_tau_840.man", 32),
        ("b27r4/T3_tau_1024.man", 11),
        ("b27r4/T4_tau_600.man", 24),
        ("b27r4/T5_sum_tau_100.man", 226),
        ("b27r4/T6_sum_tau_1000.man", 157),
        ("b27r4/T7_max_tau_1000.man", 32),
        ("b27r4/T8_odd_tau_100.man", 10),
        ("b27r4/T9_prime_cnt_1000.man", 168),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：约数个数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH488_DIVISOR_COUNT cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R5（B27 第五轮；GAP-25/GL-11j 错编译检测体系化（批 489；约数和 σ(n) 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r5；exit code=返回值低 8 位）：
/// T1→**114**；T2→**64**；T3→**36**；T4→**217**；T5→**107**；T6→**41**；T7→**83**；T8→**4**；T9→**246**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r5_divisor_sum_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r5/T1_sigma_720.man", 114),
        ("b27r5/T2_sigma_840.man", 64),
        ("b27r5/T3_sigma_1000.man", 36),
        ("b27r5/T4_sigma_100.man", 217),
        ("b27r5/T5_sum_sigma_100.man", 107),
        ("b27r5/T6_sum_sigma_1000.man", 41),
        ("b27r5/T7_even_sigma_100.man", 83),
        ("b27r5/T8_perfect_cnt_10000.man", 4),
        ("b27r5/T9_abundant_cnt_1000.man", 246),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：约数和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH489_DIVISOR_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R6（B27 第六轮；GAP-25/GL-11j 错编译检测体系化（批 490；快乐数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r6；exit code=返回值低 8 位）：
/// T1→**20**；T2→**143**；T3→**0**；T4→**231**；T5→**44**；T6→**100**；T7→**64**；T8→**123**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r6_happy_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r6/T1_cnt_100.man", 20),
        ("b27r6/T2_cnt_1000.man", 143),
        ("b27r6/T3_sum_100.man", 0),
        ("b27r6/T4_sum_1000.man", 231),
        ("b27r6/T5_nth_10.man", 44),
        ("b27r6/T6_nth_20.man", 100),
        ("b27r6/T7_nth_50.man", 64),
        ("b27r6/T8_cnt_101_1000.man", 123),
        ("b27r6/T9_is_7.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：快乐数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH490_HAPPY cases={} opt_levels=4", cases.len());
}

/// B27-R7（B27 第七轮；GAP-25/GL-11j 错编译检测体系化（批 491；水仙花数（Armstrong） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r7；exit code=返回值低 8 位）：
/// T1→**16**；T2→**13**；T3→**182**；T4→**153**；T5→**115**；T6→**98**；T7→**2**；T8→**1**；T9→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r7_armstrong_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r7/T1_cnt_10000.man", 16),
        ("b27r7/T2_cnt_1000.man", 13),
        ("b27r7/T3_sum_10000.man", 182),
        ("b27r7/T4_nth_10.man", 153),
        ("b27r7/T5_nth_12.man", 115),
        ("b27r7/T6_nth_14.man", 98),
        ("b27r7/T7_nth_16.man", 2),
        ("b27r7/T8_is_153.man", 1),
        ("b27r7/T9_cnt_4digit.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：水仙花数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH491_ARMSTRONG cases={} opt_levels=4", cases.len());
}

/// B27-R8（B27 第八轮；GAP-25/GL-11j 错编译检测体系化（批 492；邪恶数/可恶数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r8；exit code=返回值低 8 位）：
/// T1→**50**；T2→**51**；T3→**245**；T4→**244**；T5→**171**；T6→**15**；T7→**126**；T8→**150**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r8_evil_odious_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r8/T1_evil_100.man", 50),
        ("b27r8/T2_odious_100.man", 51),
        ("b27r8/T3_evil_1000.man", 245),
        ("b27r8/T4_odious_1000.man", 244),
        ("b27r8/T5_evil_sum_100.man", 171),
        ("b27r8/T6_odious_sum_100.man", 15),
        ("b27r8/T7_evil_sum_1000.man", 126),
        ("b27r8/T8_odious_sum_1000.man", 150),
        ("b27r8/T9_pc_7.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：邪恶数/可恶数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH492_EVIL_ODIOUS cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R9（B27 第九轮；GAP-25/GL-11j 错编译检测体系化（批 493；二进制 popcount 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r9；exit code=返回值低 8 位）：
/// T1→**63**；T2→**74**；T3→**101**；T4→**9**；T5→**10**；T6→**8**；T7→**10**；T8→**12**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r9_popcount_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r9/T1_sum_100.man", 63),
        ("b27r9/T2_sum_1000.man", 74),
        ("b27r9/T3_sum_10000.man", 101),
        ("b27r9/T4_max_1000.man", 9),
        ("b27r9/T5_cnt_pc1_1000.man", 10),
        ("b27r9/T6_pc_255.man", 8),
        ("b27r9/T7_pc_1023.man", 10),
        ("b27r9/T8_pc_4095.man", 12),
        ("b27r9/T9_pc_0.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：popcount 运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH493_POPCOUNT cases={} opt_levels=4", cases.len());
}

/// B27-R10（B27 第十轮；GAP-25/GL-11j 错编译检测体系化（批 494；科拉茨停时 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r10；exit code=返回值低 8 位）：
/// T1→**111**；T2→**118**；T3→**178**；T4→**12**；T5→**178**；T6→**103**；T7→**150**；T8→**0**；T9→**9**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r10_collatz_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r10/T1_cl_27.man", 111),
        ("b27r10/T2_cl_97.man", 118),
        ("b27r10/T3_cl_871.man", 178),
        ("b27r10/T4_cl_837799.man", 12),
        ("b27r10/T5_max_1000.man", 178),
        ("b27r10/T6_argmax_1000.man", 103),
        ("b27r10/T7_sum_1000.man", 150),
        ("b27r10/T8_cl_1.man", 0),
        ("b27r10/T9_cl_12.man", 9),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：科拉茨停时运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH494_COLLATZ cases={} opt_levels=4", cases.len());
}

/// B27-R11（B27 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 495；乘性持久性 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r11；exit code=返回值低 8 位）：
/// T1→**3**；T2→**4**；T3→**5**；T4→**6**；T5→**4**；T6→**5**；T7→**191**；T8→**93**；T9→**33**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r11_multiplicative_persistence_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r11/T1_mp_39.man", 3),
        ("b27r11/T2_mp_77.man", 4),
        ("b27r11/T3_mp_679.man", 5),
        ("b27r11/T4_mp_6788.man", 6),
        ("b27r11/T5_max_100.man", 4),
        ("b27r11/T6_max_1000.man", 5),
        ("b27r11/T7_sum_1000.man", 191),
        ("b27r11/T8_cnt_ge4_1000.man", 93),
        ("b27r11/T9_cnt_mp1_100.man", 33),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：乘性持久性运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH495_MULT_PERSIST cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R12（B27 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 496；加性持久性/数码根 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r12；exit code=返回值低 8 位）：
/// T1→**3**；T2→**3**；T3→**2**；T4→**6**；T5→**9**；T6→**3**；T7→**24**；T8→**211**；T9→**45**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r12_additive_persistence_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r12/T1_ap_199.man", 3),
        ("b27r12/T2_ap_1999.man", 3),
        ("b27r12/T3_ap_9999.man", 2),
        ("b27r12/T4_dr_12345.man", 6),
        ("b27r12/T5_dr_999.man", 9),
        ("b27r12/T6_max_1000.man", 3),
        ("b27r12/T7_sum_1000.man", 24),
        ("b27r12/T8_cnt_ap1_1000.man", 211),
        ("b27r12/T9_cnt_ap3_1000.man", 45),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：加性持久性运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH496_ADD_PERSIST cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R13（B27 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 497；卡普雷卡尔 6174 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r13；exit code=返回值低 8 位）：
/// T1→**3**；T2→**0**；T3→**5**；T4→**5**；T5→**5**；T6→**7**；T7→**31**；T8→**188**；T9→**81**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r13_kaprekar_6174_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r13/T1_s_3524.man", 3),
        ("b27r13/T2_s_6174.man", 0),
        ("b27r13/T3_s_2111.man", 5),
        ("b27r13/T4_s_1000.man", 5),
        ("b27r13/T5_s_9998.man", 5),
        ("b27r13/T6_max_reach.man", 7),
        ("b27r13/T7_reach_cnt_mod256.man", 31),
        ("b27r13/T8_cnt7_mod256.man", 188),
        ("b27r13/T9_sum_reach.man", 81),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：卡普雷卡尔 6174 运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH497_KAPREKAR cases={} opt_levels=4", cases.len());
}

/// B27-R14（B27 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 498；十进制回文数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r14；exit code=返回值低 8 位）：
/// T1→**18**；T2→**108**；T3→**198**；T4→**28**；T5→**120**；T6→**11**；T7→**111**；T8→**212**；T9→**158**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r14_decimal_palindromes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r14/T1_cnt_100.man", 18),
        ("b27r14/T2_cnt_1000.man", 108),
        ("b27r14/T3_cnt_10000.man", 198),
        ("b27r14/T4_sum_100.man", 28),
        ("b27r14/T5_sum_1000.man", 120),
        ("b27r14/T6_nth_10.man", 11),
        ("b27r14/T7_nth_20.man", 111),
        ("b27r14/T8_nth_30.man", 212),
        ("b27r14/T9_nth_50_mod256.man", 158),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：十进制回文数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH498_PALINDROMES cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R15（B27 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 499；四阶 Tribonacci 数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r15；exit code=返回值低 8 位）：
/// T1→**56**；T2→**210**；T3→**224**；T4→**112**；T5→**9**；T6→**50**；T7→**220**；T8→**24**；T9→**216**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r15_tetranacci_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r15/T1_T10.man", 56),
        ("b27r15/T2_T15.man", 210),
        ("b27r15/T3_T20.man", 224),
        ("b27r15/T4_T22.man", 112),
        ("b27r15/T5_T24.man", 9),
        ("b27r15/T6_T25.man", 50),
        ("b27r15/T7_T26.man", 220),
        ("b27r15/T8_sum_0_15.man", 24),
        ("b27r15/T9_sum_0_20.man", 216),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：四阶 Tribonacci 数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH499_TETRANACCI cases={} opt_levels=4", cases.len());
}

/// B27-R16（B27 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 500；中心二项式系数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r16；exit code=返回值低 8 位）：
/// T1→**252**；T2→**180**；T3→**208**；T4→**52**；T5→**120**；T6→**240**；T7→**157**；T8→**95**；T9→**5**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r16_central_binomial_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r16/T1_cb_5.man", 252),
        ("b27r16/T2_cb_10.man", 180),
        ("b27r16/T3_cb_15.man", 208),
        ("b27r16/T4_cb_20.man", 52),
        ("b27r16/T5_cb_25.man", 120),
        ("b27r16/T6_cb_30.man", 240),
        ("b27r16/T7_sum_0_15.man", 157),
        ("b27r16/T8_sum_0_20.man", 95),
        ("b27r16/T9_mod4eq2_30.man", 5),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：中心二项式系数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH500_CENTRAL_BINOM cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R17（B27 第十七轮；GAP-25/GL-11j 错编译检测体系化（批 501；阶乘末位非零数字 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r17；exit code=返回值低 8 位）：
/// T1→**2**；T2→**8**；T3→**4**；T4→**2**；T5→**4**；T6→**2**；T7→**8**；T8→**229**；T9→**28**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r17_last_nonzero_digit_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r17/T1_lzd_5.man", 2),
        ("b27r17/T2_lzd_10.man", 8),
        ("b27r17/T3_lzd_20.man", 4),
        ("b27r17/T4_lzd_50.man", 2),
        ("b27r17/T5_lzd_100.man", 4),
        ("b27r17/T6_lzd_1000.man", 2),
        ("b27r17/T7_lzd_2024.man", 8),
        ("b27r17/T8_sum_1_100.man", 229),
        ("b27r17/T9_cnt2_100.man", 28),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：阶乘末位非零数字运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH501_LAST_NONZERO cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R18（B27 第十八轮；GAP-25/GL-11j 错编译检测体系化（批 502；勒让德 v_p(n!) 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r18；exit code=返回值低 8 位）：
/// T1→**8**；T2→**4**；T3→**97**；T4→**24**；T5→**226**；T6→**242**；T7→**249**；T8→**164**；T9→**113**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r18_legendre_vp_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r18/T1_v2_10.man", 8),
        ("b27r18/T2_v3_10.man", 4),
        ("b27r18/T3_v2_100.man", 97),
        ("b27r18/T4_v5_100.man", 24),
        ("b27r18/T5_v2_1000_mod256.man", 226),
        ("b27r18/T6_v3_1000_mod256.man", 242),
        ("b27r18/T7_v5_1000.man", 249),
        ("b27r18/T8_v7_1000.man", 164),
        ("b27r18/T9_vpsum_1000.man", 113),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：勒让德 v_p(n!) 运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH502_LEGENDRE_VP cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R19（B27 第十九轮；GAP-25/GL-11j 错编译检测体系化（批 503；素数计数 π(n) 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r19；exit code=返回值低 8 位）：
/// T1→**4**；T2→**25**；T3→**168**；T4→**205**；T5→**13**；T6→**120**；T7→**36**；T8→**95**；T9→**204**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r19_prime_counting_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r19/T1_pi_10.man", 4),
        ("b27r19/T2_pi_100.man", 25),
        ("b27r19/T3_pi_1000.man", 168),
        ("b27r19/T4_pi_10000_mod256.man", 205),
        ("b27r19/T5_pi_50000_mod256.man", 13),
        ("b27r19/T6_pi_100000_mod256.man", 120),
        ("b27r19/T7_psum_100.man", 36),
        ("b27r19/T8_psum_1000.man", 95),
        ("b27r19/T9_psum_10000.man", 204),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：素数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH503_PRIME_COUNT cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R20（B27 第二十轮；GAP-25/GL-11j 错编译检测体系化（批 504；整数立方根 icbrt 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r20；exit code=返回值低 8 位）：
/// T1→**2**；T2→**3**；T3→**9**；T4→**10**；T5→**100**；T6→**232**；T7→**16**；T8→**128**；T9→**255**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r20_icbrt_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r20/T1_cbrt_26.man", 2),
        ("b27r20/T2_cbrt_27.man", 3),
        ("b27r20/T3_cbrt_999.man", 9),
        ("b27r20/T4_cbrt_1000.man", 10),
        ("b27r20/T5_cbrt_1e6.man", 100),
        ("b27r20/T6_cbrt_1e9_mod256.man", 232),
        ("b27r20/T7_cbrt_1e12_mod256.man", 16),
        ("b27r20/T8_cbrt_8e18_mod256.man", 128),
        ("b27r20/T9_cbrt_i64max_mod256.man", 255),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：整数立方根运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH504_ICBRT cases={} opt_levels=4", cases.len());
}

/// B27-R21（B27 第二十一轮；GAP-25/GL-11j 错编译检测体系化（批 505；调和数 H_n mod p 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r21；exit code=返回值低 8 位）：
/// T1→**1**；T2→**5**；T3→**93**；T4→**219**；T5→**70**；T6→**167**；T7→**1**；T8→**117**；T9→**129**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r21_harmonic_mod_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r21/T1_h_1.man", 1),
        ("b27r21/T2_h_2.man", 5),
        ("b27r21/T3_h_3.man", 93),
        ("b27r21/T4_h_5.man", 219),
        ("b27r21/T5_h_10.man", 70),
        ("b27r21/T6_h_100.man", 167),
        ("b27r21/T7_h_1000.man", 1),
        ("b27r21/T8_h_10000.man", 117),
        ("b27r21/T9_h_100000.man", 129),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：调和数 H_n mod p 运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH505_HARMONIC cases={} opt_levels=4", cases.len());
}

/// B27-R22（B27 第二十二轮；GAP-25/GL-11j 错编译检测体系化（批 506；格点圆内点数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r22；exit code=返回值低 8 位）：
/// T1→**13**；T2→**29**；T3→**81**；T4→**61**；T5→**233**；T6→**165**；T7→**185**；T8→**189**；T9→**173**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r22_gauss_circle_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r22/T1_g_2.man", 13),
        ("b27r22/T2_g_3.man", 29),
        ("b27r22/T3_g_5.man", 81),
        ("b27r22/T4_g_10_mod256.man", 61),
        ("b27r22/T5_g_20_mod256.man", 233),
        ("b27r22/T6_g_50_mod256.man", 165),
        ("b27r22/T7_g_100_mod256.man", 185),
        ("b27r22/T8_g_200_mod256.man", 189),
        ("b27r22/T9_g_1000_mod256.man", 173),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：格点圆内点数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH506_GAUSS_CIRCLE cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R23（B27 第二十三轮；GAP-25/GL-11j 错编译检测体系化（批 507；皮克定理 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r23；exit code=返回值低 8 位）：
/// T1→**12**；T2→**8**；T3→**3**；T4→**50**；T5→**20**；T6→**16**；T7→**66**；T8→**20**；T9→**24**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r23_pick_theorem_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r23/T1_p1_a2.man", 12),
        ("b27r23/T2_p1_B.man", 8),
        ("b27r23/T3_p1_I.man", 3),
        ("b27r23/T4_p2_a2.man", 50),
        ("b27r23/T5_p2_B.man", 20),
        ("b27r23/T6_p2_I.man", 16),
        ("b27r23/T7_p3_a2.man", 66),
        ("b27r23/T8_p3_B.man", 20),
        ("b27r23/T9_p3_I.man", 24),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：皮克定理运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH507_PICK cases={} opt_levels=4", cases.len());
}

/// B27-R24（B27 第二十四轮；GAP-25/GL-11j 错编译检测体系化（批 508；凯莱公式 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r24；exit code=返回值低 8 位）：
/// T1→**3**；T2→**16**；T3→**125**；T4→**16**；T5→**167**；T6→**121**；T7→**43**；T8→**0**；T9→**236**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r24_cayley_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r24/T1_c_3.man", 3),
        ("b27r24/T2_c_4.man", 16),
        ("b27r24/T3_c_5.man", 125),
        ("b27r24/T4_c_6.man", 16),
        ("b27r24/T5_c_7.man", 167),
        ("b27r24/T6_c_9.man", 121),
        ("b27r24/T7_c_11.man", 43),
        ("b27r24/T8_c_12.man", 0),
        ("b27r24/T9_sum_2_12.man", 236),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：凯莱公式运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH508_CAYLEY cases={} opt_levels=4", cases.len());
}

/// B27-R25（B27 第二十五轮；GAP-25/GL-11j 错编译检测体系化（批 509；双进制回文数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r25；exit code=返回值低 8 位）：
/// T1→**7**；T2→**157**；T3→**10**；T4→**236**；T5→**12**；T6→**52**；T7→**18**；T8→**138**；T9→**251**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r25_double_base_palindromes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r25/T1_cnt_100.man", 7),
        ("b27r25/T2_sum_100.man", 157),
        ("b27r25/T3_cnt_1000.man", 10),
        ("b27r25/T4_sum_1000.man", 236),
        ("b27r25/T5_cnt_10000.man", 12),
        ("b27r25/T6_sum_10000.man", 52),
        ("b27r25/T7_cnt_100000.man", 18),
        ("b27r25/T8_sum_100000.man", 138),
        ("b27r25/T9_sum_1e6.man", 251),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：双进制回文数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH509_DOUBLE_BASE_PAL cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R26（B27 第二十六轮；GAP-25/GL-11j 错编译检测体系化（批 510；无零数字 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r26；exit code=返回值低 8 位）：
/// T1→**9**；T2→**45**；T3→**90**；T4→**148**；T5→**51**；T6→**7**；T7→**212**；T8→**154**；T9→**125**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r26_zeroless_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r26/T1_cnt_10.man", 9),
        ("b27r26/T2_sum_10.man", 45),
        ("b27r26/T3_cnt_100.man", 90),
        ("b27r26/T4_sum_100.man", 148),
        ("b27r26/T5_cnt_1000_mod256.man", 51),
        ("b27r26/T6_sum_1000.man", 7),
        ("b27r26/T7_cnt_10000_mod256.man", 212),
        ("b27r26/T8_sum_10000.man", 154),
        ("b27r26/T9_cnt_100000_mod256.man", 125),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：无零数字运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH510_ZEROLESS cases={} opt_levels=4", cases.len());
}

/// B27-R27（B27 第二十七轮；GAP-25/GL-11j 错编译检测体系化（批 511；二进制无连续 1 计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r27；exit code=返回值低 8 位）：
/// T1→**7**；T2→**39**；T3→**33**；T4→**109**；T5→**143**；T6→**155**；T7→**74**；T8→**120**；T9→**84**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r27_no_consecutive_ones_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r27/T1_cnt_10.man", 7),
        ("b27r27/T2_sum_10.man", 39),
        ("b27r27/T3_cnt_100.man", 33),
        ("b27r27/T4_sum_100.man", 109),
        ("b27r27/T5_cnt_1000.man", 143),
        ("b27r27/T6_sum_1000.man", 155),
        ("b27r27/T7_cnt_10000_mod256.man", 74),
        ("b27r27/T8_sum_10000.man", 120),
        ("b27r27/T9_cnt_100000_mod256.man", 84),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：二进制无连续 1 计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH511_NO11 cases={} opt_levels=4", cases.len());
}

/// B27-R28（B27 第二十八轮；GAP-25/GL-11j 错编译检测体系化（批 512；回文平方数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r28；exit code=返回值低 8 位）：
/// T1→**3**；T2→**14**；T3→**6**；T4→**15**；T5→**6**；T6→**15**；T7→**13**；T8→**151**；T9→**167**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r28_palindromic_squares_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r28/T1_cnt_100.man", 3),
        ("b27r28/T2_sum_100.man", 14),
        ("b27r28/T3_cnt_1000.man", 6),
        ("b27r28/T4_sum_1000.man", 15),
        ("b27r28/T5_cnt_10000.man", 6),
        ("b27r28/T6_sum_10000.man", 15),
        ("b27r28/T7_cnt_100000.man", 13),
        ("b27r28/T8_sum_100000.man", 151),
        ("b27r28/T9_sum_1e6.man", 167),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：回文平方数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH512_PAL_SQ cases={} opt_levels=4", cases.len());
}

/// B27-R29（B27 第二十九轮；GAP-25/GL-11j 错编译检测体系化（批 513；超素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r29；exit code=返回值低 8 位）：
/// T1→**9**；T2→**61**；T3→**39**；T4→**129**；T5→**201**；T6→**19**；T7→**79**；T8→**3**；T9→**97**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r29_super_primes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r29/T1_cnt_100.man", 9),
        ("b27r29/T2_sum_100.man", 61),
        ("b27r29/T3_cnt_1000.man", 39),
        ("b27r29/T4_sum_1000.man", 129),
        ("b27r29/T5_cnt_10000_mod256.man", 201),
        ("b27r29/T6_sum_10000.man", 19),
        ("b27r29/T7_cnt_20000_mod256.man", 79),
        ("b27r29/T8_sum_20000.man", 3),
        ("b27r29/T9_kth_20_mod256.man", 97),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：超素数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH513_SUPER_PRIMES cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R30（B27 第三十轮；GAP-25/GL-11j 错编译检测体系化（批 514；安全素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r30；exit code=返回值低 8 位）：
/// T1→**7**；T2→**235**；T3→**25**；T4→**197**；T5→**115**；T6→**99**；T7→**190**；T8→**244**；T9→**179**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r30_safe_primes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r30/T1_cnt_100.man", 7),
        ("b27r30/T2_sum_100.man", 235),
        ("b27r30/T3_cnt_1000.man", 25),
        ("b27r30/T4_sum_1000.man", 197),
        ("b27r30/T5_cnt_10000.man", 115),
        ("b27r30/T6_sum_10000.man", 99),
        ("b27r30/T7_cnt_20000.man", 190),
        ("b27r30/T8_sum_20000.man", 244),
        ("b27r30/T9_kth_10.man", 179),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：安全素数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH514_SAFE_PRIMES cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R31（B27 第三十一轮；GAP-25/GL-11j 错编译检测体系化（批 515；索菲·热尔曼素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r31；exit code=返回值低 8 位）：
/// T1→**10**；T2→**83**；T3→**37**；T4→**144**；T5→**190**；T6→**155**；T7→**70**；T8→**77**；T9→**53**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r31_sophie_germain_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r31/T1_cnt_100.man", 10),
        ("b27r31/T2_sum_100.man", 83),
        ("b27r31/T3_cnt_1000.man", 37),
        ("b27r31/T4_sum_1000.man", 144),
        ("b27r31/T5_cnt_10000.man", 190),
        ("b27r31/T6_sum_10000.man", 155),
        ("b27r31/T7_cnt_20000.man", 70),
        ("b27r31/T8_sum_20000.man", 77),
        ("b27r31/T9_kth_8.man", 53),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：索菲·热尔曼素数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH515_SOPHIE_GERMAIN cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R32（B27 第三十二轮；GAP-25/GL-11j 错编译检测体系化（批 516；循环素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r32；exit code=返回值低 8 位）：
/// T1→**4**；T2→**13**；T3→**190**；T4→**25**；T5→**40**；T6→**33**；T7→**192**；T8→**43**；T9→**172**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r32_circular_primes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r32/T1_cnt_10.man", 4),
        ("b27r32/T2_cnt_100.man", 13),
        ("b27r32/T3_sum_100.man", 190),
        ("b27r32/T4_cnt_1000.man", 25),
        ("b27r32/T5_sum_1000.man", 40),
        ("b27r32/T6_cnt_10000.man", 33),
        ("b27r32/T7_sum_10000.man", 192),
        ("b27r32/T8_cnt_100000.man", 43),
        ("b27r32/T9_sum_100000.man", 172),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：循环素数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH516_CIRCULAR_PRIMES cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R33（B27 第三十三轮；GAP-25/GL-11j 错编译检测体系化（批 517；右截断素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r33；exit code=返回值低 8 位）：
/// T1→**13**；T2→**216**；T3→**27**；T4→**198**；T5→**43**；T6→**244**；T7→**58**；T8→**187**；T9→**70**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r33_right_truncatable_primes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r33/T1_cnt_100.man", 13),
        ("b27r33/T2_sum_100.man", 216),
        ("b27r33/T3_cnt_1000.man", 27),
        ("b27r33/T4_sum_1000.man", 198),
        ("b27r33/T5_cnt_10000.man", 43),
        ("b27r33/T6_sum_10000.man", 244),
        ("b27r33/T7_cnt_100000.man", 58),
        ("b27r33/T8_sum_100000.man", 187),
        ("b27r33/T9_cnt_1e6.man", 70),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：右截断素数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH517_RTRUNC_PRIMES cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R34（B27 第三十四轮；GAP-25/GL-11j 错编译检测体系化（批 518；四生素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r34；exit code=返回值低 8 位）：
/// T1→**5**；T2→**105**；T3→**12**；T4→**196**；T5→**38**；T6→**234**；T7→**166**；T8→**246**；T9→**101**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r34_prime_quadruplets_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r34/T1_cnt_1000.man", 5),
        ("b27r34/T2_sum_1000.man", 105),
        ("b27r34/T3_cnt_10000.man", 12),
        ("b27r34/T4_sum_10000.man", 196),
        ("b27r34/T5_cnt_100000.man", 38),
        ("b27r34/T6_sum_100000.man", 234),
        ("b27r34/T7_cnt_1e6.man", 166),
        ("b27r34/T8_sum_1e6.man", 246),
        ("b27r34/T9_kth_3.man", 101),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：四生素数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH518_QUADRUPLETS cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R35（B27 第三十五轮；GAP-25/GL-11j 错编译检测体系化（批 519；不同数字计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r35；exit code=返回值低 8 位）：
/// T1→**10**；T2→**55**；T3→**90**；T4→**103**；T5→**226**；T6→**199**；T7→**154**；T8→**234**；T9→**71**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r35_distinct_digits_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r35/T1_cnt_10.man", 10),
        ("b27r35/T2_sum_10.man", 55),
        ("b27r35/T3_cnt_100.man", 90),
        ("b27r35/T4_sum_100.man", 103),
        ("b27r35/T5_cnt_1000.man", 226),
        ("b27r35/T6_sum_1000.man", 199),
        ("b27r35/T7_cnt_10000.man", 154),
        ("b27r35/T8_cnt_100000.man", 234),
        ("b27r35/T9_sum_100000.man", 71),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：不同数字计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH519_DISTINCT_DIGITS cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R36（B27 第三十六轮；GAP-25/GL-11j 错编译检测体系化（批 520；素数位和统计 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r36；exit code=返回值低 8 位）：
/// T1→**214**；T2→**207**；T3→**118**；T4→**16**；T5→**17**；T6→**25**；T7→**15**；T8→**22**；T9→**239**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r36_prime_digit_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r36/T1_pds_100.man", 214),
        ("b27r36/T2_pds_1000.man", 207),
        ("b27r36/T3_pds_10000.man", 118),
        ("b27r36/T4_pds_100000.man", 16),
        ("b27r36/T5_maxds_100.man", 17),
        ("b27r36/T6_maxds_1000.man", 25),
        ("b27r36/T7_cnt_ds10_1000.man", 15),
        ("b27r36/T8_cnt_ge20_1000.man", 22),
        ("b27r36/T9_cnt_ge20_10000_mod256.man", 239),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：素数位和统计运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH520_PRIME_DIGIT_SUMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R37（B27 第三十七轮；GAP-25/GL-11j 错编译检测体系化（批 521；海伦三角形 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r37；exit code=返回值低 8 位）：
/// T1→**20**；T2→**50**；T3→**78**；T4→**14**；T5→**9**；T6→**236**；T7→**6**；T8→**12**；T9→**84**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r37_heronian_triangles_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r37/T1_cnt_P50.man", 20),
        ("b27r37/T2_sum_P50.man", 50),
        ("b27r37/T3_cnt_P100.man", 78),
        ("b27r37/T4_sum_P100.man", 14),
        ("b27r37/T5_cnt_P200_mod256.man", 9),
        ("b27r37/T6_sum_P200.man", 236),
        ("b27r37/T7_area_345.man", 6),
        ("b27r37/T8_area_556.man", 12),
        ("b27r37/T9_area_131415.man", 84),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：海伦三角形运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH521_HERON cases={} opt_levels=4", cases.len());
}

/// B27-R38（B27 第三十八轮；GAP-25/GL-11j 错编译检测体系化（批 522；数位和之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r38；exit code=返回值低 8 位）：
/// T1→**133**；T2→**189**；T3→**33**；T4→**17**；T5→**4**；T6→**6**；T7→**27**；T8→**111**；T9→**87**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r38_digit_sum_totals_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r38/T1_tot_100.man", 133),
        ("b27r38/T2_tot_1000.man", 189),
        ("b27r38/T3_tot_10000.man", 33),
        ("b27r38/T4_tot_100000.man", 17),
        ("b27r38/T5_cnt_ds1_1000.man", 4),
        ("b27r38/T6_cnt_ds2_1000.man", 6),
        ("b27r38/T7_max_1000.man", 27),
        ("b27r38/T8_mod9_1000.man", 111),
        ("b27r38/T9_mod9_10000_mod256.man", 87),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数位和统计运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH522_DIGIT_SUM_TOTALS cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R39（B27 第三十九轮；GAP-25/GL-11j 错编译检测体系化（批 523；数位积统计 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r39；exit code=返回值低 8 位）：
/// T1→**22**；T2→**11**；T3→**28**；T4→**25**；T5→**181**；T6→**3**；T7→**217**；T8→**161**；T9→**60**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r39_digit_product_stats_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r39/T1_dpsum_100.man", 22),
        ("b27r39/T2_dpsum_1000.man", 11),
        ("b27r39/T3_dpsum_10000.man", 28),
        ("b27r39/T4_dpsum_100000.man", 25),
        ("b27r39/T5_cnt0_1000.man", 181),
        ("b27r39/T6_cnt1_1000.man", 3),
        ("b27r39/T7_max_1000_mod256.man", 217),
        ("b27r39/T8_max_10000_mod256.man", 161),
        ("b27r39/T9_cnt0_10000_mod256.man", 60),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数位积统计运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B27_BATCH523_DIGIT_PRODUCT cases={} opt_levels=4",
        cases.len()
    );
}

/// B27-R40（B27 第四十轮；GAP-25/GL-11j 错编译检测体系化（批 524；整数平方根之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b27r40；exit code=返回值低 8 位）：
/// T1→**113**；T2→**135**；T3→**246**；T4→**234**；T5→**9**；T6→**10**；T7→**99**；T8→**100**；T9→**231**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B27 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b27_r40_isqrt_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b27r40/T1_isum_100.man", 113),
        ("b27r40/T2_isum_1000.man", 135),
        ("b27r40/T3_isum_10000.man", 246),
        ("b27r40/T4_isum_100000.man", 234),
        ("b27r40/T5_isq_99.man", 9),
        ("b27r40/T6_isq_100.man", 10),
        ("b27r40/T7_isq_9999.man", 99),
        ("b27r40/T8_isq_10000.man", 100),
        ("b27r40/T9_isq_999999_mod256.man", 231),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：整数平方根之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B27_BATCH524_ISQRT_SUMS cases={} opt_levels=4", cases.len());
}

/// B28-R1（B28 第一轮；GAP-25/GL-11j 错编译检测体系化（批 525；四面体数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r1；exit code=返回值低 8 位）：
/// T1→**35**；T2→**220**；T3→**4**；T4→**96**；T5→**84**；T6→**180**；T7→**203**；T8→**151**；T9→**217**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r1_tetrahedral_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r1/T1_T5.man", 35),
        ("b28r1/T2_T10.man", 220),
        ("b28r1/T3_T20_mod256.man", 4),
        ("b28r1/T4_T30_mod256.man", 96),
        ("b28r1/T5_T50_mod256.man", 84),
        ("b28r1/T6_T100_mod256.man", 180),
        ("b28r1/T7_sum_1_10.man", 203),
        ("b28r1/T8_sum_1_20.man", 151),
        ("b28r1/T9_sum_1_50.man", 217),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：四面体数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH525_TETRAHEDRAL cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R2（B28 第二轮；GAP-25/GL-11j 错编译检测体系化（批 526；平方金字塔数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r2；exit code=返回值低 8 位）：
/// T1→**55**；T2→**129**；T3→**54**；T4→**239**；T5→**173**；T6→**174**；T7→**186**；T8→**42**；T9→**94**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r2_square_pyramidal_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r2/T1_P5.man", 55),
        ("b28r2/T2_P10_mod256.man", 129),
        ("b28r2/T3_P20_mod256.man", 54),
        ("b28r2/T4_P30_mod256.man", 239),
        ("b28r2/T5_P50_mod256.man", 173),
        ("b28r2/T6_P100_mod256.man", 174),
        ("b28r2/T7_sum_1_10.man", 186),
        ("b28r2/T8_sum_1_20.man", 42),
        ("b28r2/T9_sum_1_50.man", 94),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：平方金字塔数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH526_SQ_PYRAMIDAL cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R3（B28 第三轮；GAP-25/GL-11j 错编译检测体系化（批 527；表亲素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r3；exit code=返回值低 8 位）：
/// T1→**9**；T2→**109**；T3→**41**；T4→**27**；T5→**203**；T6→**159**；T7→**192**；T8→**94**；T9→**103**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r3_cousin_primes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r3/T1_cnt_100.man", 9),
        ("b28r3/T2_sum_100.man", 109),
        ("b28r3/T3_cnt_1000.man", 41),
        ("b28r3/T4_sum_1000.man", 27),
        ("b28r3/T5_cnt_10000.man", 203),
        ("b28r3/T6_sum_10000.man", 159),
        ("b28r3/T7_cnt_100000_mod256.man", 192),
        ("b28r3/T8_sum_100000.man", 94),
        ("b28r3/T9_kth_10.man", 103),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：表亲素数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH527_COUSIN cases={} opt_levels=4", cases.len());
}

/// B28-R4（B28 第四轮；GAP-25/GL-11j 错编译检测体系化（批 528；半素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r4；exit code=返回值低 8 位）：
/// T1→**34**；T2→**171**；T3→**43**；T4→**238**；T5→**65**；T6→**146**；T7→**26**；T8→**57**；T9→**87**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r4_semiprimes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r4/T1_cnt_100.man", 34),
        ("b28r4/T2_sum_100.man", 171),
        ("b28r4/T3_cnt_1000_mod256.man", 43),
        ("b28r4/T4_sum_1000.man", 238),
        ("b28r4/T5_cnt_10000.man", 65),
        ("b28r4/T6_sum_10000.man", 146),
        ("b28r4/T7_kth_10.man", 26),
        ("b28r4/T8_kth_20.man", 57),
        ("b28r4/T9_kth_30.man", 87),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：半素数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH528_SEMIPRIME cases={} opt_levels=4", cases.len());
}

/// B28-R5（B28 第五轮；GAP-25/GL-11j 错编译检测体系化（批 529；实践数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r5；exit code=返回值低 8 位）：
/// T1→**30**；T2→**75**；T3→**198**；T4→**217**；T5→**176**；T6→**139**；T7→**1**；T8→**1**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r5_practical_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r5/T1_cnt_100.man", 30),
        ("b28r5/T2_sum_100.man", 75),
        ("b28r5/T3_cnt_1000.man", 198),
        ("b28r5/T4_sum_1000.man", 217),
        ("b28r5/T5_cnt_10000_mod256.man", 176),
        ("b28r5/T6_sum_10000.man", 139),
        ("b28r5/T7_prac_1.man", 1),
        ("b28r5/T8_prac_12.man", 1),
        ("b28r5/T9_prac_14.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：实践数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH529_PRACTICAL cases={} opt_levels=4", cases.len());
}

/// B28-R6（B28 第六轮；GAP-25/GL-11j 错编译检测体系化（批 530；丑数（汉明数） 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r6；exit code=返回值低 8 位）：
/// T1→**34**；T2→**234**；T3→**86**；T4→**35**；T5→**175**；T6→**85**；T7→**57**；T8→**54**；T9→**12**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r6_ugly_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r6/T1_cnt_100.man", 34),
        ("b28r6/T2_sum_100.man", 234),
        ("b28r6/T3_cnt_1000.man", 86),
        ("b28r6/T4_sum_1000.man", 35),
        ("b28r6/T5_cnt_10000.man", 175),
        ("b28r6/T6_sum_10000.man", 85),
        ("b28r6/T7_cnt_100000_mod256.man", 57),
        ("b28r6/T8_sum_100000.man", 54),
        ("b28r6/T9_kth_10.man", 12),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：丑数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH530_UGLY cases={} opt_levels=4", cases.len());
}

/// B28-R7（B28 第七轮；GAP-25/GL-11j 错编译检测体系化（批 531；旋转对称数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r7；exit code=返回值低 8 位）：
/// T1→**2**；T2→**9**；T3→**6**；T4→**17**；T5→**18**；T6→**225**；T7→**38**；T8→**89**；T9→**98**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r7_strobogrammatic_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r7/T1_cnt_10.man", 2),
        ("b28r7/T2_sum_10.man", 9),
        ("b28r7/T3_cnt_100.man", 6),
        ("b28r7/T4_sum_100.man", 17),
        ("b28r7/T5_cnt_1000.man", 18),
        ("b28r7/T6_sum_1000.man", 225),
        ("b28r7/T7_cnt_10000.man", 38),
        ("b28r7/T8_sum_10000.man", 89),
        ("b28r7/T9_cnt_100000.man", 98),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：旋转对称数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH531_STROBO cases={} opt_levels=4", cases.len());
}

/// B28-R8（B28 第八轮；GAP-25/GL-11j 错编译检测体系化（批 532；全循环素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r8；exit code=返回值低 8 位）：
/// T1→**6**；T2→**16**；T3→**18**；T4→**22**；T5→**28**；T6→**96**；T7→**9**；T8→**103**；T9→**60**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r8_full_reptend_primes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r8/T1_period_13.man", 6),
        ("b28r8/T2_period_17.man", 16),
        ("b28r8/T3_period_19.man", 18),
        ("b28r8/T4_period_23.man", 22),
        ("b28r8/T5_period_29.man", 28),
        ("b28r8/T6_period_97.man", 96),
        ("b28r8/T7_cnt_100.man", 9),
        ("b28r8/T8_sum_100.man", 103),
        ("b28r8/T9_cnt_1000.man", 60),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：全循环素数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH532_FULL_REPTEND cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R9（B28 第九轮；GAP-25/GL-11j 错编译检测体系化（批 533；费马伪素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r9；exit code=返回值低 8 位）：
/// T1→**3**；T2→**11**；T3→**22**；T4→**202**；T5→**78**；T6→**174**；T7→**1**；T8→**1**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r9_fermat_pseudoprimes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r9/T1_cnt_1000.man", 3),
        ("b28r9/T2_sum_1000.man", 11),
        ("b28r9/T3_cnt_10000.man", 22),
        ("b28r9/T4_sum_10000.man", 202),
        ("b28r9/T5_cnt_100000.man", 78),
        ("b28r9/T6_sum_100000.man", 174),
        ("b28r9/T7_fpp_341.man", 1),
        ("b28r9/T8_fpp_561.man", 1),
        ("b28r9/T9_fpp_15.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：费马伪素数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH533_FPP2 cases={} opt_levels=4", cases.len());
}

/// B28-R10（B28 第十轮；GAP-25/GL-11j 错编译检测体系化（批 534；平方三角数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r10；exit code=返回值低 8 位）：
/// T1→**1**；T2→**201**；T3→**89**；T4→**2**；T5→**37**；T6→**4**；T7→**126**；T8→**6**；T9→**27**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r10_square_triangular_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r10/T1_st_1.man", 1),
        ("b28r10/T2_st_3_mod256.man", 201),
        ("b28r10/T3_st_5_mod256.man", 89),
        ("b28r10/T4_cnt_100.man", 2),
        ("b28r10/T5_sum_100.man", 37),
        ("b28r10/T6_cnt_100000.man", 4),
        ("b28r10/T7_sum_100000.man", 126),
        ("b28r10/T8_cnt_1e9.man", 6),
        ("b28r10/T9_sum_1e9.man", 27),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：平方三角数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH534_SQ_TRIANGULAR cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R11（B28 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 535；三进制回文数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r11；exit code=返回值低 8 位）：
/// T1→**19**；T2→**208**；T3→**62**；T4→**230**；T5→**202**；T6→**243**；T7→**140**；T8→**215**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r11_base3_palindromes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r11/T1_cnt_100.man", 19),
        ("b28r11/T2_sum_100.man", 208),
        ("b28r11/T3_cnt_1000.man", 62),
        ("b28r11/T4_sum_1000.man", 230),
        ("b28r11/T5_cnt_10000.man", 202),
        ("b28r11/T6_sum_10000.man", 243),
        ("b28r11/T7_cnt_100000_mod256.man", 140),
        ("b28r11/T8_sum_100000.man", 215),
        ("b28r11/T9_pal_5.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：三进制回文数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH535_BASE3_PAL cases={} opt_levels=4", cases.len());
}

/// B28-R12（B28 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 536；哈夫曼编码 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r12；exit code=返回值低 8 位）：
/// T1→**132**；T2→**102**；T3→**24**；T4→**210**；T5→**224**；T6→**246**；T7→**102**；T8→**173**；T9→**220**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r12_huffman_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r12/T1_huff_0.man", 132),
        ("b28r12/T2_huff_1.man", 102),
        ("b28r12/T3_huff_2.man", 24),
        ("b28r12/T4_huff_3.man", 210),
        ("b28r12/T5_huff_4.man", 224),
        ("b28r12/T6_huff_5.man", 246),
        ("b28r12/T7_huff_6.man", 102),
        ("b28r12/T8_huff_7.man", 173),
        ("b28r12/T9_huff_8.man", 220),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：哈夫曼编码代价运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH536_HUFFMAN cases={} opt_levels=4", cases.len());
}

/// B28-R13（B28 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 537；生日悖论 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r13；exit code=返回值低 8 位）：
/// T1→**9**；T2→**123**；T3→**74**；T4→**154**；T5→**220**；T6→**255**；T7→**137**；T8→**235**；T9→**41**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r13_birthday_paradox_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r13/T1_k_10.man", 9),
        ("b28r13/T2_k_20.man", 123),
        ("b28r13/T3_k_23.man", 74),
        ("b28r13/T4_k_30.man", 154),
        ("b28r13/T5_k_40.man", 220),
        ("b28r13/T6_k_50.man", 255),
        ("b28r13/T7_k_60.man", 137),
        ("b28r13/T8_k_70.man", 235),
        ("b28r13/T9_k_80.man", 41),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：生日悖论概率运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH537_BIRTHDAY cases={} opt_levels=4", cases.len());
}

/// B28-R14（B28 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 538；三平方和表示数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r14；exit code=返回值低 8 位）：
/// T1→**6**；T2→**12**；T3→**24**；T4→**24**；T5→**48**；T6→**54**；T7→**30**；T8→**85**；T9→**162**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r14_three_squares_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r14/T1_r3_1.man", 6),
        ("b28r14/T2_r3_2.man", 12),
        ("b28r14/T3_r3_5.man", 24),
        ("b28r14/T4_r3_10.man", 24),
        ("b28r14/T5_r3_14.man", 48),
        ("b28r14/T6_r3_49.man", 54),
        ("b28r14/T7_r3_100.man", 30),
        ("b28r14/T8_cnt_100.man", 85),
        ("b28r14/T9_sum_100.man", 162),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：三平方和表示数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH538_THREE_SQUARES cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R15（B28 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 539；完全立方数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r15；exit code=返回值低 8 位）：
/// T1→**4**；T2→**100**；T3→**10**；T4→**209**；T5→**46**；T6→**177**；T7→**100**；T8→**36**；T9→**64**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r15_perfect_cubes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r15/T1_cnt_100.man", 4),
        ("b28r15/T2_sum_100.man", 100),
        ("b28r15/T3_cnt_1000.man", 10),
        ("b28r15/T4_sum_1000_mod256.man", 209),
        ("b28r15/T5_cnt_100000.man", 46),
        ("b28r15/T6_sum_100000.man", 177),
        ("b28r15/T7_cnt_1e6.man", 100),
        ("b28r15/T8_sum_1e6.man", 36),
        ("b28r15/T9_cube_100_mod256.man", 64),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：完全立方数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH539_CUBES cases={} opt_levels=4", cases.len());
}

/// B28-R16（B28 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 540；整数边三角形 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r16；exit code=返回值低 8 位）：
/// T1→**1**；T2→**0**；T3→**1**；T4→**3**；T5→**12**；T6→**52**；T7→**72**；T8→**193**；T9→**136**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r16_integer_triangles_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r16/T1_t_3.man", 1),
        ("b28r16/T2_t_4.man", 0),
        ("b28r16/T3_t_5.man", 1),
        ("b28r16/T4_t_12.man", 3),
        ("b28r16/T5_t_24.man", 12),
        ("b28r16/T6_t_50.man", 52),
        ("b28r16/T7_le_20.man", 72),
        ("b28r16/T8_le_100_mod256.man", 193),
        ("b28r16/T9_le_500_mod256.man", 136),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：整数边三角形计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH540_INT_TRIANGLES cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R17（B28 第十七轮；GAP-25/GL-11j 错编译检测体系化（批 541；数位和为素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r17；exit code=返回值低 8 位）：
/// T1→**37**；T2→**136**；T3→**84**；T4→**132**；T5→**194**；T6→**35**；T7→**127**；T8→**114**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r17_digit_sum_primes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r17/T1_cnt_100.man", 37),
        ("b28r17/T2_sum_100.man", 136),
        ("b28r17/T3_cnt_1000_mod256.man", 84),
        ("b28r17/T4_sum_1000.man", 132),
        ("b28r17/T5_cnt_10000_mod256.man", 194),
        ("b28r17/T6_sum_10000.man", 35),
        ("b28r17/T7_cnt_100000_mod256.man", 127),
        ("b28r17/T8_sum_100000.man", 114),
        ("b28r17/T9_dsp_11.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数位和为素数的数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH541_DSP cases={} opt_levels=4", cases.len());
}

/// B28-R18（B28 第十八轮；GAP-25/GL-11j 错编译检测体系化（批 542；lcm(1..n) mod 256 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r18；exit code=返回值低 8 位）：
/// T1→**1**；T2→**6**；T3→**60**；T4→**164**；T5→**216**；T6→**240**；T7→**176**；T8→**96**；T9→**192**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r18_lcm_range_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r18/T1_n_1.man", 1),
        ("b28r18/T2_n_3.man", 6),
        ("b28r18/T3_n_5.man", 60),
        ("b28r18/T4_n_7.man", 164),
        ("b28r18/T5_n_10.man", 216),
        ("b28r18/T6_n_20.man", 240),
        ("b28r18/T7_n_30.man", 176),
        ("b28r18/T8_n_50.man", 96),
        ("b28r18/T9_n_100.man", 192),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：lcm(1..n) mod 256 运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH542_LCM cases={} opt_levels=4", cases.len());
}

/// B28-R19（B28 第十九轮；GAP-25/GL-11j 错编译检测体系化（批 543；素数的幂和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r19；exit code=返回值低 8 位）：
/// T1→**226**；T2→**4**；T3→**99**；T4→**248**；T5→**171**；T6→**130**；T7→**61**；T8→**74**；T9→**191**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r19_prime_power_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r19/T1_psq_50.man", 226),
        ("b28r19/T2_psq_100.man", 4),
        ("b28r19/T3_psq_1000.man", 99),
        ("b28r19/T4_psq_10000.man", 248),
        ("b28r19/T5_psq_100000.man", 171),
        ("b28r19/T6_pcube_100.man", 130),
        ("b28r19/T7_pcube_1000.man", 61),
        ("b28r19/T8_pcube_10000.man", 74),
        ("b28r19/T9_pcube_100000.man", 191),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：素数的幂和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH543_PRIME_POWER_SUMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R20（B28 第二十轮；GAP-25/GL-11j 错编译检测体系化（批 544；项链计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r20；exit code=返回值低 8 位）：
/// T1→**130**；T2→**108**；T3→**80**；T4→**36**；T5→**147**；T6→**208**；T7→**20**；T8→**46**；T9→**96**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r20_necklaces_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r20/T1_n6_k3.man", 130),
        ("b28r20/T2_n10_k2.man", 108),
        ("b28r20/T3_n12_k3_mod256.man", 80),
        ("b28r20/T4_n8_k2.man", 36),
        ("b28r20/T5_n9_k3_mod256.man", 147),
        ("b28r20/T6_n5_k4.man", 208),
        ("b28r20/T7_n7_k2.man", 20),
        ("b28r20/T8_n10_k3_mod256.man", 46),
        ("b28r20/T9_n12_k2_mod256.man", 96),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：项链计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH544_NECKLACE cases={} opt_levels=4", cases.len());
}

/// B28-R21（B28 第二十一轮；GAP-25/GL-11j 错编译检测体系化（批 545；反序相加 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r21；exit code=返回值低 8 位）：
/// T1→**2**；T2→**24**；T3→**0**；T4→**0**；T5→**178**；T6→**24**；T7→**13**；T8→**101**；T9→**30**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r21_reverse_and_add_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r21/T1_steps_19.man", 2),
        ("b28r21/T2_steps_89.man", 24),
        ("b28r21/T3_steps_1.man", 0),
        ("b28r21/T4_steps_11.man", 0),
        ("b28r21/T5_sum_100.man", 178),
        ("b28r21/T6_max_100.man", 24),
        ("b28r21/T7_notok_1000.man", 13),
        ("b28r21/T8_sum_1000.man", 101),
        ("b28r21/T9_steps_196.man", 30),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：反序相加运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH545_RAP cases={} opt_levels=4", cases.len());
}

/// B28-R22（B28 第二十二轮；GAP-25/GL-11j 错编译检测体系化（批 546；公约数之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r22；exit code=返回值低 8 位）：
/// T1→**1**；T2→**3**；T3→**27**；T4→**40**；T5→**72**；T6→**135**；T7→**8**；T8→**145**；T9→**182**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r22_gcd_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r22/T1_g_1.man", 1),
        ("b28r22/T2_g_2.man", 3),
        ("b28r22/T3_g_10.man", 27),
        ("b28r22/T4_g_12.man", 40),
        ("b28r22/T5_g_20.man", 72),
        ("b28r22/T6_g_30.man", 135),
        ("b28r22/T7_g_100_mod256.man", 8),
        ("b28r22/T8_sum_100.man", 145),
        ("b28r22/T9_sum_1000.man", 182),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：公约数之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH546_GCD_SUMS cases={} opt_levels=4", cases.len());
}

/// B28-R23（B28 第二十三轮；GAP-25/GL-11j 错编译检测体系化（批 547；高斯整数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r23；exit code=返回值低 8 位）：
/// T1→**2**；T2→**1**；T3→**3**；T4→**4**；T5→**2**；T6→**11**；T7→**19**；T8→**212**；T9→**249**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r23_gaussian_powers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r23/T1_re_1.man", 2),
        ("b28r23/T2_im_1.man", 1),
        ("b28r23/T3_re_2.man", 3),
        ("b28r23/T4_im_2.man", 4),
        ("b28r23/T5_re_3.man", 2),
        ("b28r23/T6_im_3.man", 11),
        ("b28r23/T7_re_10.man", 19),
        ("b28r23/T8_im_10.man", 212),
        ("b28r23/T9_norm_10.man", 249),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：高斯整数幂运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH547_GAUSSIAN cases={} opt_levels=4", cases.len());
}

/// B28-R24（B28 第二十四轮；GAP-25/GL-11j 错编译检测体系化（批 548；阶乘和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r24；exit code=返回值低 8 位）：
/// T1→**1**；T2→**9**；T3→**153**；T4→**105**；T5→**25**；T6→**153**；T7→**25**；T8→**25**；T9→**25**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r24_factorial_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r24/T1_s_1.man", 1),
        ("b28r24/T2_s_3.man", 9),
        ("b28r24/T3_s_5.man", 153),
        ("b28r24/T4_s_6.man", 105),
        ("b28r24/T5_s_7.man", 25),
        ("b28r24/T6_s_8.man", 153),
        ("b28r24/T7_s_10.man", 25),
        ("b28r24/T8_s_20.man", 25),
        ("b28r24/T9_s_50.man", 25),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：阶乘和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH548_FACT_SUMS cases={} opt_levels=4", cases.len());
}

/// B28-R25（B28 第二十五轮；GAP-25/GL-11j 错编译检测体系化（批 549；三素数之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r25；exit code=返回值低 8 位）：
/// T1→**1**；T2→**2**；T3→**1**；T4→**3**；T5→**2**；T6→**5**；T7→**9**；T8→**5**；T9→**30**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r25_three_primes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r25/T1_n_7.man", 1),
        ("b28r25/T2_n_9.man", 2),
        ("b28r25/T3_n_10.man", 1),
        ("b28r25/T4_n_15.man", 3),
        ("b28r25/T5_n_20.man", 2),
        ("b28r25/T6_n_23.man", 5),
        ("b28r25/T7_n_33.man", 9),
        ("b28r25/T8_n_50.man", 5),
        ("b28r25/T9_n_99.man", 30),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：三素数之和表示数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH549_THREE_PRIMES cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R26（B28 第二十六轮；GAP-25/GL-11j 错编译检测体系化（批 550；二进制分拆 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r26；exit code=返回值低 8 位）：
/// T1→**1**；T2→**4**；T3→**14**；T4→**60**；T5→**166**；T6→**18**；T7→**100**；T8→**90**；T9→**89**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r26_binary_partitions_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r26/T1_b_1.man", 1),
        ("b28r26/T2_b_4.man", 4),
        ("b28r26/T3_b_10.man", 14),
        ("b28r26/T4_b_20.man", 60),
        ("b28r26/T5_b_30.man", 166),
        ("b28r26/T6_b_50.man", 18),
        ("b28r26/T7_b_100.man", 100),
        ("b28r26/T8_b_200.man", 90),
        ("b28r26/T9_sum_100.man", 89),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：二进制分拆运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH550_BINPART cases={} opt_levels=4", cases.len());
}

/// B28-R27（B28 第二十七轮；GAP-25/GL-11j 错编译检测体系化（批 551；素数末位数字 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r27；exit code=返回值低 8 位）：
/// T1→**5**；T2→**6**；T3→**6**；T4→**5**；T5→**40**；T6→**41**；T7→**46**；T8→**38**；T9→**50**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r27_prime_last_digits_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r27/T1_d1_100.man", 5),
        ("b28r27/T2_d3_100.man", 6),
        ("b28r27/T3_d7_100.man", 6),
        ("b28r27/T4_d9_100.man", 5),
        ("b28r27/T5_d1_1000.man", 40),
        ("b28r27/T6_d3_1000.man", 41),
        ("b28r27/T7_d7_1000.man", 46),
        ("b28r27/T8_d9_1000.man", 38),
        ("b28r27/T9_d1_10000_mod256.man", 50),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：素数末位数字统计运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH551_PRIME_LAST_DIGIT cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R28（B28 第二十八轮；GAP-25/GL-11j 错编译检测体系化（批 552；欧拉 φ 迭代链 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r28；exit code=返回值低 8 位）：
/// T1→**0**；T2→**1**；T3→**3**；T4→**6**；T5→**9**；T6→**22**；T7→**3**；T8→**230**；T9→**216**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r28_phi_chains_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r28/T1_c_1.man", 0),
        ("b28r28/T2_c_2.man", 1),
        ("b28r28/T3_c_10.man", 3),
        ("b28r28/T4_c_100.man", 6),
        ("b28r28/T5_c_1000.man", 9),
        ("b28r28/T6_sum_10.man", 22),
        ("b28r28/T7_max_10.man", 3),
        ("b28r28/T8_sum_100.man", 230),
        ("b28r28/T9_sum_1000.man", 216),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：欧拉 φ 迭代链运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH552_PHI_CHAINS cases={} opt_levels=4", cases.len());
}

/// B28-R29（B28 第二十九轮；GAP-25/GL-11j 错编译检测体系化（批 553；连续合数段 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r29；exit code=返回值低 8 位）：
/// T1→**5**；T2→**13**；T3→**7**；T4→**23**；T5→**13**；T6→**93**；T7→**35**；T8→**203**；T9→**63**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r29_consecutive_composites_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r29/T1_max_50.man", 5),
        ("b28r29/T2_runs_50.man", 13),
        ("b28r29/T3_max_100.man", 7),
        ("b28r29/T4_runs_100.man", 23),
        ("b28r29/T5_max_500.man", 13),
        ("b28r29/T6_runs_500.man", 93),
        ("b28r29/T7_max_10000.man", 35),
        ("b28r29/T8_runs_10000_mod256.man", 203),
        ("b28r29/T9_cc_cnt_1000_mod256.man", 63),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：连续合数段运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH553_CC cases={} opt_levels=4", cases.len());
}

/// B28-R30（B28 第三十轮；GAP-25/GL-11j 错编译检测体系化（批 554；平方数位和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r30；exit code=返回值低 8 位）：
/// T1→**200**；T2→**31**；T3→**105**；T4→**46**；T5→**78**；T6→**63**；T7→**1**；T8→**9**；T9→**18**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r30_square_digit_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r30/T1_sum_100.man", 200),
        ("b28r30/T2_max_100.man", 31),
        ("b28r30/T3_sum_1000.man", 105),
        ("b28r30/T4_max_1000.man", 46),
        ("b28r30/T5_sum_10000.man", 78),
        ("b28r30/T6_max_10000.man", 63),
        ("b28r30/T7_s_1.man", 1),
        ("b28r30/T8_s_12.man", 9),
        ("b28r30/T9_s_99.man", 18),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：平方数位和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH554_SQ_DIGIT_SUMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R31（B28 第三十一轮；GAP-25/GL-11j 错编译检测体系化（批 555；立方数位和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r31；exit code=返回值低 8 位）：
/// T1→**122**；T2→**44**；T3→**163**；T4→**63**；T5→**189**；T6→**82**；T7→**1**；T8→**18**；T9→**36**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r31_cube_digit_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r31/T1_sum_100.man", 122),
        ("b28r31/T2_max_100.man", 44),
        ("b28r31/T3_sum_1000.man", 163),
        ("b28r31/T4_max_1000.man", 63),
        ("b28r31/T5_sum_10000.man", 189),
        ("b28r31/T6_max_10000.man", 82),
        ("b28r31/T7_s_1.man", 1),
        ("b28r31/T8_s_12.man", 18),
        ("b28r31/T9_s_99.man", 36),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：立方数位和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH555_CUBE_DIGIT_SUMS cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R32（B28 第三十二轮；GAP-25/GL-11j 错编译检测体系化（批 556；素数倒数和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r32；exit code=返回值低 8 位）：
/// T1→**4**；T2→**88**；T3→**3**；T4→**184**；T5→**192**；T6→**139**；T7→**41**；T8→**151**；T9→**77**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r32_prime_reciprocal_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r32/T1_inv_2.man", 4),
        ("b28r32/T2_inv_3.man", 88),
        ("b28r32/T3_inv_5.man", 3),
        ("b28r32/T4_inv_7.man", 184),
        ("b28r32/T5_inv_11.man", 192),
        ("b28r32/T6_inv_13.man", 139),
        ("b28r32/T7_sum_100.man", 41),
        ("b28r32/T8_sum_1000.man", 151),
        ("b28r32/T9_sum_10000.man", 77),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：素数倒数和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH556_PRIME_RECIP cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R33（B28 第三十三轮；GAP-25/GL-11j 错编译检测体系化（批 557；四平方和表示数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r33；exit code=返回值低 8 位）：
/// T1→**8**；T2→**24**；T3→**32**；T4→**24**；T5→**48**；T6→**96**；T7→**64**；T8→**144**；T9→**232**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r33_four_squares_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r33/T1_r4_1.man", 8),
        ("b28r33/T2_r4_2.man", 24),
        ("b28r33/T3_r4_3.man", 32),
        ("b28r33/T4_r4_4.man", 24),
        ("b28r33/T5_r4_5.man", 48),
        ("b28r33/T6_r4_6.man", 96),
        ("b28r33/T7_r4_7.man", 64),
        ("b28r33/T8_r4_10.man", 144),
        ("b28r33/T9_r4_100.man", 232),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：四平方和表示数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH557_FOUR_SQUARES cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R34（B28 第三十四轮；GAP-25/GL-11j 错编译检测体系化（批 558；三次剩余 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r34；exit code=返回值低 8 位）：
/// T1→**5**；T2→**3**；T3→**11**；T4→**5**；T5→**7**；T6→**11**；T7→**13**；T8→**33**；T9→**81**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r34_cubic_residues_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r34/T1_cr_5.man", 5),
        ("b28r34/T2_cr_7.man", 3),
        ("b28r34/T3_cr_11.man", 11),
        ("b28r34/T4_cr_13.man", 5),
        ("b28r34/T5_cr_19.man", 7),
        ("b28r34/T6_cr_31.man", 11),
        ("b28r34/T7_cr_37.man", 13),
        ("b28r34/T8_cr_97.man", 33),
        ("b28r34/T9_cr_1009_mod256.man", 81),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：三次剩余计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH558_CUBIC_RES cases={} opt_levels=4", cases.len());
}

/// B28-R35（B28 第三十五轮；GAP-25/GL-11j 错编译检测体系化（批 559；不含数字 4 的数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r35；exit code=返回值低 8 位）：
/// T1→**81**；T2→**63**；T3→**217**；T4→**223**；T5→**161**；T6→**167**；T7→**169**；T8→**127**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r35_no_digit4_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r35/T1_cnt_100.man", 81),
        ("b28r35/T2_sum_100.man", 63),
        ("b28r35/T3_cnt_1000_mod256.man", 217),
        ("b28r35/T4_sum_1000.man", 223),
        ("b28r35/T5_cnt_10000_mod256.man", 161),
        ("b28r35/T6_sum_10000.man", 167),
        ("b28r35/T7_cnt_100000_mod256.man", 169),
        ("b28r35/T8_sum_100000.man", 127),
        ("b28r35/T9_has4_14.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：不含数字 4 的数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH559_NO4 cases={} opt_levels=4", cases.len());
}

/// B28-R36（B28 第三十六轮；GAP-25/GL-11j 错编译检测体系化（批 560；恰好 k 个约数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r36；exit code=返回值低 8 位）：
/// T1→**168**；T2→**11**；T3→**36**；T4→**3**；T5→**110**；T6→**180**；T7→**97**；T8→**48**；T9→**16**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r36_exactly_k_divisors_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r36/T1_k_2.man", 168),
        ("b28r36/T2_k_3.man", 11),
        ("b28r36/T3_k_4.man", 36),
        ("b28r36/T4_k_5.man", 3),
        ("b28r36/T5_k_6.man", 110),
        ("b28r36/T6_k_8.man", 180),
        ("b28r36/T7_k_12.man", 97),
        ("b28r36/T8_k_16.man", 48),
        ("b28r36/T9_k_24.man", 16),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：恰好 k 个约数的数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH560_TAU_K cases={} opt_levels=4", cases.len());
}

/// B28-R37（B28 第三十七轮；GAP-25/GL-11j 错编译检测体系化（批 561；数位和是平方数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r37；exit code=返回值低 8 位）：
/// T1→**21**；T2→**212**；T3→**149**；T4→**204**；T5→**218**；T6→**57**；T7→**1**；T8→**0**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r37_digit_sum_squares_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r37/T1_cnt_100.man", 21),
        ("b28r37/T2_sum_100.man", 212),
        ("b28r37/T3_cnt_1000.man", 149),
        ("b28r37/T4_sum_1000.man", 204),
        ("b28r37/T5_cnt_10000_mod256.man", 218),
        ("b28r37/T6_sum_10000.man", 57),
        ("b28r37/T7_ok_9.man", 1),
        ("b28r37/T8_ok_2.man", 0),
        ("b28r37/T9_ok_11.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数位和是平方数的数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B28_BATCH561_DSSQ cases={} opt_levels=4", cases.len());
}

/// B28-R38（B28 第三十八轮；GAP-25/GL-11j 错编译检测体系化（批 562；完全幂 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r38；exit code=返回值低 8 位）：
/// T1→**12**；T2→**195**；T3→**40**；T4→**249**；T5→**124**；T6→**183**；T7→**1**；T8→**0**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r38_perfect_powers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r38/T1_cnt_100.man", 12),
        ("b28r38/T2_sum_100.man", 195),
        ("b28r38/T3_cnt_1000.man", 40),
        ("b28r38/T4_sum_1000.man", 249),
        ("b28r38/T5_cnt_10000.man", 124),
        ("b28r38/T6_sum_10000.man", 183),
        ("b28r38/T7_pp_64.man", 1),
        ("b28r38/T8_pp_72.man", 0),
        ("b28r38/T9_pp_100.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：完全幂运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH562_PERFECT_POWERS cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R39（B28 第三十九轮；GAP-25/GL-11j 错编译检测体系化（批 563；popcount 之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r39；exit code=返回值低 8 位）：
/// T1→**17**；T2→**63**；T3→**74**；T4→**101**；T5→**182**；T6→**3**；T7→**8**；T8→**1**；T9→**10**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r39_sum_of_popcounts_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r39/T1_sum_10.man", 17),
        ("b28r39/T2_sum_100.man", 63),
        ("b28r39/T3_sum_1000.man", 74),
        ("b28r39/T4_sum_10000.man", 101),
        ("b28r39/T5_sum_100000.man", 182),
        ("b28r39/T6_pop_7.man", 3),
        ("b28r39/T7_pop_255.man", 8),
        ("b28r39/T8_pop_256.man", 1),
        ("b28r39/T9_pop_1023.man", 10),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：popcount 之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH563_POPCOUNT_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B28-R40（B28 第四十轮；GAP-25/GL-11j 错编译检测体系化（批 564；2 的幂数字和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b28r40；exit code=返回值低 8 位）：
/// T1→**1**；T2→**7**；T3→**31**；T4→**37**；T5→**61**；T6→**76**；T7→**82**；T8→**85**；T9→**26**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B28 非 B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b28_r40_digit_sums_powers_of_2_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b28r40/T1_k_0.man", 1),
        ("b28r40/T2_k_10.man", 7),
        ("b28r40/T3_k_20.man", 31),
        ("b28r40/T4_k_30.man", 37),
        ("b28r40/T5_k_40.man", 61),
        ("b28r40/T6_k_50.man", 76),
        ("b28r40/T7_k_60.man", 82),
        ("b28r40/T8_k_62.man", 85),
        ("b28r40/T9_sum_0_62.man", 26),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：2 的幂数字和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B28_BATCH564_POW2_DIGIT_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R1（B29 第一轮；GAP-25/GL-11j 错编译检测体系化（批 565；八面体数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r1；exit code=返回值低 8 位）：
/// T1→**1**；T2→**6**；T3→**19**；T4→**85**；T5→**158**；T6→**220**；T7→**150**；T8→**76**；T9→**30**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r1_octahedral_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r1/T1_n_1.man", 1),
        ("b29r1/T2_n_2.man", 6),
        ("b29r1/T3_n_3.man", 19),
        ("b29r1/T4_n_5.man", 85),
        ("b29r1/T5_n_10.man", 158),
        ("b29r1/T6_n_20.man", 220),
        ("b29r1/T7_n_50.man", 150),
        ("b29r1/T8_n_100.man", 76),
        ("b29r1/T9_sum_1_20.man", 30),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：八面体数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B29_BATCH565_OCTAHEDRAL cases={} opt_levels=4", cases.len());
}

/// B29-R2（B29 第二轮；GAP-25/GL-11j 错编译检测体系化（批 566；菱形十二面体数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r2；exit code=返回值低 8 位）：
/// T1→**1**；T2→**14**；T3→**55**；T4→**29**；T5→**166**；T6→**60**；T7→**158**；T8→**172**；T9→**58**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r2_rhombic_dodecahedral_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r2/T1_n_1.man", 1),
        ("b29r2/T2_n_2.man", 14),
        ("b29r2/T3_n_3.man", 55),
        ("b29r2/T4_n_5.man", 29),
        ("b29r2/T5_n_10.man", 166),
        ("b29r2/T6_n_20.man", 60),
        ("b29r2/T7_n_50.man", 158),
        ("b29r2/T8_n_100.man", 172),
        ("b29r2/T9_sum_1_20.man", 58),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：菱形十二面体数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH566_RHOMBIC_DODECAHEDRAL cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R3（B29 第三轮；GAP-25/GL-11j 错编译检测体系化（批 567；中心三项式系数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r3；exit code=返回值低 8 位）：
/// T1→**1**；T2→**3**；T3→**19**；T4→**141**；T5→**83**；T6→**249**；T7→**61**；T8→**41**；T9→**93**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r3_central_trinomial_coefficients_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r3/T1_n_0.man", 1),
        ("b29r3/T2_n_2.man", 3),
        ("b29r3/T3_n_4.man", 19),
        ("b29r3/T4_n_6.man", 141),
        ("b29r3/T5_n_8.man", 83),
        ("b29r3/T6_n_10.man", 249),
        ("b29r3/T7_n_12.man", 61),
        ("b29r3/T8_n_20.man", 41),
        ("b29r3/T9_sum_0_20.man", 93),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：中心三项式系数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH567_CENTRAL_TRINOMIAL cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R4（B29 第四轮；GAP-25/GL-11j 错编译检测体系化（批 568；Fuss–Catalan 数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r4；exit code=返回值低 8 位）：
/// T1→**1**；T2→**1**；T3→**3**；T4→**12**；T5→**55**；T6→**17**；T7→**148**；T8→**255**；T9→**130**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r4_fuss_catalan_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r4/T1_n_0.man", 1),
        ("b29r4/T2_n_1.man", 1),
        ("b29r4/T3_n_2.man", 3),
        ("b29r4/T4_n_3.man", 12),
        ("b29r4/T5_n_4.man", 55),
        ("b29r4/T6_n_5.man", 17),
        ("b29r4/T7_n_6.man", 148),
        ("b29r4/T8_n_8.man", 255),
        ("b29r4/T9_sum_0_10.man", 130),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Fuss–Catalan 数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH568_FUSS_CATALAN cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R5（B29 第五轮；GAP-25/GL-11j 错编译检测体系化（批 569；卢卡斯数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r5；exit code=返回值低 8 位）：
/// T1→**2**；T2→**1**；T3→**3**；T4→**4**；T5→**11**；T6→**123**；T7→**23**；T8→**146**；T9→**178**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r5_lucas_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r5/T1_n_0.man", 2),
        ("b29r5/T2_n_1.man", 1),
        ("b29r5/T3_n_2.man", 3),
        ("b29r5/T4_n_3.man", 4),
        ("b29r5/T5_n_5.man", 11),
        ("b29r5/T6_n_10.man", 123),
        ("b29r5/T7_n_20.man", 23),
        ("b29r5/T8_n_30.man", 146),
        ("b29r5/T9_sum_0_20.man", 178),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：卢卡斯数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B29_BATCH569_LUCAS cases={} opt_levels=4", cases.len());
}

/// B29-R6（B29 第六轮；GAP-25/GL-11j 错编译检测体系化（批 570；刘维尔函数部分和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r6；exit code=返回值低 8 位）：
/// T1→**1**；T2→**255**；T3→**1**；T4→**255**；T5→**1**；T6→**0**；T7→**254**；T8→**242**；T9→**162**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r6_liouville_summatory_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r6/T1_lam_1.man", 1),
        ("b29r6/T2_lam_2.man", 255),
        ("b29r6/T3_lam_6.man", 1),
        ("b29r6/T4_lam_12.man", 255),
        ("b29r6/T5_lam_36.man", 1),
        ("b29r6/T6_sum_10.man", 0),
        ("b29r6/T7_sum_100.man", 254),
        ("b29r6/T8_sum_1000.man", 242),
        ("b29r6/T9_sum_10000.man", 162),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：刘维尔函数部分和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B29_BATCH570_LIOUVILLE cases={} opt_levels=4", cases.len());
}

/// B29-R7（B29 第七轮；GAP-25/GL-11j 错编译检测体系化（批 571；约数个数之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r7；exit code=返回值低 8 位）：
/// T1→**1**；T2→**6**；T3→**9**；T4→**24**；T5→**30**；T6→**27**；T7→**226**；T8→**157**；T9→**228**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r7_sum_of_divisor_counts_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r7/T1_tau_1.man", 1),
        ("b29r7/T2_tau_12.man", 6),
        ("b29r7/T3_tau_100.man", 9),
        ("b29r7/T4_tau_360.man", 24),
        ("b29r7/T5_tau_720.man", 30),
        ("b29r7/T6_sum_10.man", 27),
        ("b29r7/T7_sum_100.man", 226),
        ("b29r7/T8_sum_1000.man", 157),
        ("b29r7/T9_sum_10000.man", 228),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：约数个数之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH571_DIVISOR_COUNT_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R8（B29 第八轮；GAP-25/GL-11j 错编译检测体系化（批 572；约数和之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r8；exit code=返回值低 8 位）：
/// T1→**1**；T2→**28**；T3→**217**；T4→**146**；T5→**114**；T6→**87**；T7→**107**；T8→**41**；T9→**142**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r8_sum_of_divisor_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r8/T1_sigma_1.man", 1),
        ("b29r8/T2_sigma_12.man", 28),
        ("b29r8/T3_sigma_100.man", 217),
        ("b29r8/T4_sigma_360.man", 146),
        ("b29r8/T5_sigma_720.man", 114),
        ("b29r8/T6_sum_10.man", 87),
        ("b29r8/T7_sum_100.man", 107),
        ("b29r8/T8_sum_1000.man", 41),
        ("b29r8/T9_sum_10000.man", 142),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：约数和之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH572_DIVISOR_SUM_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R9（B29 第九轮；GAP-25/GL-11j 错编译检测体系化（批 573；欧拉函数之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r9；exit code=返回值低 8 位）：
/// T1→**1**；T2→**4**；T3→**40**；T4→**96**；T5→**144**；T6→**32**；T7→**228**；T8→**64**；T9→**46**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r9_sum_of_totients_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r9/T1_phi_1.man", 1),
        ("b29r9/T2_phi_12.man", 4),
        ("b29r9/T3_phi_100.man", 40),
        ("b29r9/T4_phi_360.man", 96),
        ("b29r9/T5_phi_1000.man", 144),
        ("b29r9/T6_sum_10.man", 32),
        ("b29r9/T7_sum_100.man", 228),
        ("b29r9/T8_sum_1000.man", 64),
        ("b29r9/T9_sum_10000.man", 46),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：欧拉函数之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH573_TOTIENT_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R10（B29 第十轮；GAP-25/GL-11j 错编译检测体系化（批 574；过剩数/亏数/完全数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r10；exit code=返回值低 8 位）：
/// T1→**22**；T2→**69**；T3→**121**；T4→**246**；T5→**76**；T6→**120**；T7→**239**；T8→**2**；T9→**3**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r10_abundant_deficient_perfect_counts_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r10/T1_ab_100.man", 22),
        ("b29r10/T2_ab_300.man", 69),
        ("b29r10/T3_ab_500.man", 121),
        ("b29r10/T4_ab_1000.man", 246),
        ("b29r10/T5_def_100.man", 76),
        ("b29r10/T6_def_500.man", 120),
        ("b29r10/T7_def_1000.man", 239),
        ("b29r10/T8_perf_100.man", 2),
        ("b29r10/T9_perf_1000.man", 3),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：过剩数/亏数/完全数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH574_ABUNDANT_DEFICIENT_PERFECT cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R11（B29 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 575；数字 1 出现次数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r11；exit code=返回值低 8 位）：
/// T1→**2**；T2→**6**；T3→**15**；T4→**21**；T5→**200**；T6→**45**；T7→**196**；T8→**161**；T9→**81**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r11_count_digit_1_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r11/T1_n_10.man", 2),
        ("b29r11/T2_n_13.man", 6),
        ("b29r11/T3_n_50.man", 15),
        ("b29r11/T4_n_100.man", 21),
        ("b29r11/T5_n_500.man", 200),
        ("b29r11/T6_n_1000.man", 45),
        ("b29r11/T7_n_5000.man", 196),
        ("b29r11/T8_n_10000.man", 161),
        ("b29r11/T9_n_100000.man", 81),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数字 1 出现次数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH575_COUNT_DIGIT_1 cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R12（B29 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 576；数字 0 出现次数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r12；exit code=返回值低 8 位）：
/// T1→**1**；T2→**2**；T3→**5**；T4→**11**；T5→**91**；T6→**192**；T7→**112**；T8→**77**；T9→**238**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r12_count_digit_0_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r12/T1_n_10.man", 1),
        ("b29r12/T2_n_20.man", 2),
        ("b29r12/T3_n_50.man", 5),
        ("b29r12/T4_n_100.man", 11),
        ("b29r12/T5_n_500.man", 91),
        ("b29r12/T6_n_1000.man", 192),
        ("b29r12/T7_n_5000.man", 112),
        ("b29r12/T8_n_10000.man", 77),
        ("b29r12/T9_n_100000.man", 238),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数字 0 出现次数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH576_COUNT_DIGIT_0 cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R13（B29 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 577；数位交替和之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r13；exit code=返回值低 8 位）：
/// T1→**44**；T2→**78**；T3→**120**；T4→**1**；T5→**102**；T6→**237**；T7→**147**；T8→**207**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r13_alternating_digit_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r13/T1_n_10.man", 44),
        ("b29r13/T2_n_20.man", 78),
        ("b29r13/T3_n_50.man", 120),
        ("b29r13/T4_n_100.man", 1),
        ("b29r13/T5_n_200.man", 102),
        ("b29r13/T6_n_500.man", 237),
        ("b29r13/T7_n_1000.man", 147),
        ("b29r13/T8_n_5000.man", 207),
        ("b29r13/T9_n_10000.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数位交替和之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH577_ALT_DIGIT_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R14（B29 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 578；仅含偶数字的数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r14；exit code=返回值低 8 位）：
/// T1→**4**；T2→**24**；T3→**74**；T4→**124**；T5→**125**；T6→**118**；T7→**112**；T8→**82**；T9→**52**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r14_even_digit_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r14/T1_n_10.man", 4),
        ("b29r14/T2_n_100.man", 24),
        ("b29r14/T3_n_500.man", 74),
        ("b29r14/T4_n_1000.man", 124),
        ("b29r14/T5_n_2000.man", 125),
        ("b29r14/T6_n_5000.man", 118),
        ("b29r14/T7_n_10000.man", 112),
        ("b29r14/T8_n_50000.man", 82),
        ("b29r14/T9_n_100000.man", 52),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：仅含偶数字的数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH578_EVEN_DIGITS cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R15（B29 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 579；数位单调不减的数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r15；exit code=返回值低 8 位）：
/// T1→**9**；T2→**54**；T3→**184**；T4→**219**；T5→**128**；T6→**132**；T7→**202**；T8→**83**；T9→**209**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r15_nondecreasing_digit_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r15/T1_n_10.man", 9),
        ("b29r15/T2_n_100.man", 54),
        ("b29r15/T3_n_500.man", 184),
        ("b29r15/T4_n_1000.man", 219),
        ("b29r15/T5_n_2000.man", 128),
        ("b29r15/T6_n_5000.man", 132),
        ("b29r15/T7_n_10000.man", 202),
        ("b29r15/T8_n_50000.man", 83),
        ("b29r15/T9_n_100000.man", 209),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数位单调不减的数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH579_NONDECREASING_DIGITS cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R16（B29 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 580；数位单调不增的数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r16；exit code=返回值低 8 位）：
/// T1→**10**；T2→**64**；T3→**98**；T4→**27**；T5→**31**；T6→**96**；T7→**229**；T8→**98**；T9→**182**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r16_nonincreasing_digit_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r16/T1_n_10.man", 10),
        ("b29r16/T2_n_100.man", 64),
        ("b29r16/T3_n_500.man", 98),
        ("b29r16/T4_n_1000.man", 27),
        ("b29r16/T5_n_2000.man", 31),
        ("b29r16/T6_n_5000.man", 96),
        ("b29r16/T7_n_10000.man", 229),
        ("b29r16/T8_n_50000.man", 98),
        ("b29r16/T9_n_100000.man", 182),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数位单调不增的数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH580_NONINCREASING_DIGITS cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R17（B29 第十七轮；GAP-25/GL-11j 错编译检测体系化（批 581；数位和等于 k 的数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r17；exit code=返回值低 8 位）：
/// T1→**10**；T2→**1**；T3→**3**；T4→**55**；T5→**55**；T6→**1**；T7→**220**；T8→**158**；T9→**1**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r17_digit_sum_equals_k_counts_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r17/T1_n100_k9.man", 10),
        ("b29r17/T2_n100_k18.man", 1),
        ("b29r17/T3_n100_k1.man", 3),
        ("b29r17/T4_n1000_k9.man", 55),
        ("b29r17/T5_n1000_k18.man", 55),
        ("b29r17/T6_n1000_k27.man", 1),
        ("b29r17/T7_n10000_k9.man", 220),
        ("b29r17/T8_n10000_k18.man", 158),
        ("b29r17/T9_n10000_k36.man", 1),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数位和等于 k 的数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH581_DIGIT_SUM_K cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R18（B29 第十八轮；GAP-25/GL-11j 错编译检测体系化（批 582；阶乘的数位和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r18；exit code=返回值低 8 位）：
/// T1→**1**；T2→**2**；T3→**6**；T4→**6**；T5→**3**；T6→**27**；T7→**45**；T8→**54**；T9→**46**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r18_factorial_digit_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r18/T1_n_1.man", 1),
        ("b29r18/T2_n_2.man", 2),
        ("b29r18/T3_n_3.man", 6),
        ("b29r18/T4_n_4.man", 6),
        ("b29r18/T5_n_5.man", 3),
        ("b29r18/T6_n_10.man", 27),
        ("b29r18/T7_n_15.man", 45),
        ("b29r18/T8_n_20.man", 54),
        ("b29r18/T9_sum_1_20.man", 46),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：阶乘的数位和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH582_FACTORIAL_DIGIT_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R19（B29 第十九轮；GAP-25/GL-11j 错编译检测体系化（批 583；分拆为不同部分数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r19；exit code=返回值低 8 位）：
/// T1→**10**；T2→**64**；T3→**40**；T4→**89**；T5→**74**；T6→**128**；T7→**231**；T8→**0**；T9→**121**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r19_distinct_part_partitions_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r19/T1_n_10.man", 10),
        ("b29r19/T2_n_20.man", 64),
        ("b29r19/T3_n_30.man", 40),
        ("b29r19/T4_n_40.man", 89),
        ("b29r19/T5_n_50.man", 74),
        ("b29r19/T6_n_60.man", 128),
        ("b29r19/T7_n_70.man", 231),
        ("b29r19/T8_n_80.man", 0),
        ("b29r19/T9_n_100.man", 121),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：分拆为不同部分数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH583_DISTINCT_PARTITIONS cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R20（B29 第二十轮；GAP-25/GL-11j 错编译检测体系化（批 584；无符号拉赫数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r20；exit code=返回值低 8 位）：
/// T1→**6**；T2→**24**；T3→**36**；T4→**120**；T5→**240**；T6→**8**；T7→**176**；T8→**56**；T9→**64**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r20_unsigned_lah_numbers_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r20/T1_n3_k1.man", 6),
        ("b29r20/T2_n4_k1.man", 24),
        ("b29r20/T3_n4_k2.man", 36),
        ("b29r20/T4_n5_k1.man", 120),
        ("b29r20/T5_n5_k2.man", 240),
        ("b29r20/T6_n6_k2.man", 8),
        ("b29r20/T7_n6_k3.man", 176),
        ("b29r20/T8_n7_k3.man", 56),
        ("b29r20/T9_n8_k3.man", 64),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：无符号拉赫数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH584_UNSIGNED_LAH cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R21（B29 第二十一轮；GAP-25/GL-11j 错编译检测体系化（批 585；网格路径数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r21；exit code=返回值低 8 位）：
/// T1→**6**；T2→**20**；T3→**70**；T4→**252**；T5→**156**；T6→**70**；T7→**180**；T8→**187**；T9→**132**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r21_lattice_paths_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r21/T1_a2_b2.man", 6),
        ("b29r21/T2_a3_b3.man", 20),
        ("b29r21/T3_a4_b4.man", 70),
        ("b29r21/T4_a5_b5.man", 252),
        ("b29r21/T5_a6_b6.man", 156),
        ("b29r21/T6_a8_b8.man", 70),
        ("b29r21/T7_a10_b10.man", 180),
        ("b29r21/T8_a10_b5.man", 187),
        ("b29r21/T9_a12_b6.man", 132),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：网格路径数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH585_LATTICE_PATHS cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R22（B29 第二十二轮；GAP-25/GL-11j 错编译检测体系化（批 586；第 n 个素数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r22；exit code=返回值低 8 位）：
/// T1→**2**；T2→**3**；T3→**11**；T4→**29**；T5→**97**；T6→**29**；T7→**243**；T8→**239**；T9→**237**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r22_nth_prime_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r22/T1_k_1.man", 2),
        ("b29r22/T2_k_2.man", 3),
        ("b29r22/T3_k_5.man", 11),
        ("b29r22/T4_k_10.man", 29),
        ("b29r22/T5_k_25.man", 97),
        ("b29r22/T6_k_100.man", 29),
        ("b29r22/T7_k_500.man", 243),
        ("b29r22/T8_k_1000.man", 239),
        ("b29r22/T9_k_2000.man", 237),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：第 n 个素数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B29_BATCH586_NTH_PRIME cases={} opt_levels=4", cases.len());
}

/// B29-R23（B29 第二十三轮；GAP-25/GL-11j 错编译检测体系化（批 587；左截断素数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r23；exit code=返回值低 8 位）：
/// T1→**4**；T2→**10**；T3→**15**；T4→**36**；T5→**60**；T6→**126**；T7→**208**；T8→**123**；T9→**113**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r23_left_truncatable_primes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r23/T1_n_10.man", 4),
        ("b29r23/T2_n_50.man", 10),
        ("b29r23/T3_n_100.man", 15),
        ("b29r23/T4_n_500.man", 36),
        ("b29r23/T5_n_1000.man", 60),
        ("b29r23/T6_n_5000.man", 126),
        ("b29r23/T7_n_10000.man", 208),
        ("b29r23/T8_n_50000.man", 123),
        ("b29r23/T9_n_100000.man", 113),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：左截断素数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH587_LEFT_TRUNCATABLE cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R24（B29 第二十四轮；GAP-25/GL-11j 错编译检测体系化（批 588；素数分拆计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r24；exit code=返回值低 8 位）：
/// T1→**5**；T2→**26**；T3→**98**；T4→**46**；T5→**51**；T6→**226**；T7→**16**；T8→**19**；T9→**195**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r24_prime_partitions_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r24/T1_n_10.man", 5),
        ("b29r24/T2_n_20.man", 26),
        ("b29r24/T3_n_30.man", 98),
        ("b29r24/T4_n_40.man", 46),
        ("b29r24/T5_n_50.man", 51),
        ("b29r24/T6_n_60.man", 226),
        ("b29r24/T7_n_70.man", 16),
        ("b29r24/T8_n_80.man", 19),
        ("b29r24/T9_n_100.man", 195),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：素数分拆计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH588_PRIME_PARTITIONS cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R25（B29 第二十五轮；GAP-25/GL-11j 错编译检测体系化（批 589；四次方数位和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r25；exit code=返回值低 8 位）：
/// T1→**1**；T2→**16**；T3→**81**；T4→**161**；T5→**98**；T6→**98**；T7→**16**；T8→**2**；T9→**4**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r25_fourth_power_digit_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r25/T1_n_1.man", 1),
        ("b29r25/T2_n_2.man", 16),
        ("b29r25/T3_n_3.man", 81),
        ("b29r25/T4_n_9.man", 161),
        ("b29r25/T5_n_123.man", 98),
        ("b29r25/T6_n_1634.man", 98),
        ("b29r25/T7_n_8208.man", 16),
        ("b29r25/T8_n_9474.man", 2),
        ("b29r25/T9_count_10000.man", 4),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：四次方数位和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH589_FOURTH_POWER_DIGIT_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R26（B29 第二十六轮；GAP-25/GL-11j 错编译检测体系化（批 590；数位平方和之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r26；exit code=返回值低 8 位）：
/// T1→**1**；T2→**81**；T3→**5**；T4→**162**；T5→**14**；T6→**30**；T7→**69**；T8→**253**；T9→**33**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r26_digit_square_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r26/T1_n_1.man", 1),
        ("b29r26/T2_n_9.man", 81),
        ("b29r26/T3_n_12.man", 5),
        ("b29r26/T4_n_99.man", 162),
        ("b29r26/T5_n_123.man", 14),
        ("b29r26/T6_sum_10.man", 30),
        ("b29r26/T7_sum_100.man", 69),
        ("b29r26/T8_sum_1000.man", 253),
        ("b29r26/T9_sum_10000.man", 33),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数位平方和之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH590_DIGIT_SQUARE_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R27（B29 第二十七轮；GAP-25/GL-11j 错编译检测体系化（批 591；Fibonacci 数位和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r27；exit code=返回值低 8 位）：
/// T1→**10**；T2→**24**；T3→**17**；T4→**24**；T5→**46**；T6→**54**；T7→**62**；T8→**84**；T9→**73**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r27_fibonacci_digit_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r27/T1_n_10.man", 10),
        ("b29r27/T2_n_20.man", 24),
        ("b29r27/T3_n_30.man", 17),
        ("b29r27/T4_n_40.man", 24),
        ("b29r27/T5_n_50.man", 46),
        ("b29r27/T6_n_60.man", 54),
        ("b29r27/T7_n_70.man", 62),
        ("b29r27/T8_n_80.man", 84),
        ("b29r27/T9_n_90.man", 73),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Fibonacci 数位和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH591_FIBONACCI_DIGIT_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R28（B29 第二十八轮；GAP-25/GL-11j 错编译检测体系化（批 592；数位和小于数位积的数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r28；exit code=返回值低 8 位）：
/// T1→**63**；T2→**200**；T3→**102**；T4→**246**；T5→**167**；T6→**32**；T7→**88**；T8→**164**；T9→**98**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r28_digit_sum_less_than_product_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r28/T1_n_100.man", 63),
        ("b29r28/T2_n_300.man", 200),
        ("b29r28/T3_n_500.man", 102),
        ("b29r28/T4_n_1000.man", 246),
        ("b29r28/T5_n_2000.man", 167),
        ("b29r28/T6_n_5000.man", 32),
        ("b29r28/T7_n_10000.man", 88),
        ("b29r28/T8_n_20000.man", 164),
        ("b29r28/T9_n_50000.man", 98),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数位和小于数位积的数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH592_SUM_LT_PRODUCT cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R29（B29 第二十九轮；GAP-25/GL-11j 错编译检测体系化（批 593；模素数 p 的二次剩余计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r29；exit code=返回值低 8 位）：
/// T1→**3**；T2→**5**；T3→**6**；T4→**8**；T5→**9**；T6→**11**；T7→**14**；T8→**15**；T9→**18**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r29_quadratic_residues_mod_p_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r29/T1_p_7.man", 3),
        ("b29r29/T2_p_11.man", 5),
        ("b29r29/T3_p_13.man", 6),
        ("b29r29/T4_p_17.man", 8),
        ("b29r29/T5_p_19.man", 9),
        ("b29r29/T6_p_23.man", 11),
        ("b29r29/T7_p_29.man", 14),
        ("b29r29/T8_p_31.man", 15),
        ("b29r29/T9_p_37.man", 18),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：模素数 p 的二次剩余计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH593_QUADRATIC_RESIDUES cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R30（B29 第三十轮；GAP-25/GL-11j 错编译检测体系化（批 594；二进制回文数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r30；exit code=返回值低 8 位）：
/// T1→**5**；T2→**12**；T3→**19**；T4→**45**；T5→**61**；T6→**140**；T7→**204**；T8→**193**；T9→**132**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r30_binary_palindromes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r30/T1_n_10.man", 5),
        ("b29r30/T2_n_50.man", 12),
        ("b29r30/T3_n_100.man", 19),
        ("b29r30/T4_n_500.man", 45),
        ("b29r30/T5_n_1000.man", 61),
        ("b29r30/T6_n_5000.man", 140),
        ("b29r30/T7_n_10000.man", 204),
        ("b29r30/T8_n_50000.man", 193),
        ("b29r30/T9_n_100000.man", 132),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：二进制回文数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH594_BINARY_PALINDROME cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R31（B29 第三十一轮；GAP-25/GL-11j 错编译检测体系化（批 595；二进制 0 的个数之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r31；exit code=返回值低 8 位）：
/// T1→**12**；T2→**32**；T3→**107**；T4→**5**；T5→**240**；T6→**209**；T7→**133**；T8→**138**；T9→**219**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r31_binary_zero_bit_counts_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r31/T1_n_10.man", 12),
        ("b29r31/T2_n_20.man", 32),
        ("b29r31/T3_n_50.man", 107),
        ("b29r31/T4_n_100.man", 5),
        ("b29r31/T5_n_500.man", 240),
        ("b29r31/T6_n_1000.man", 209),
        ("b29r31/T7_n_5000.man", 133),
        ("b29r31/T8_n_10000.man", 138),
        ("b29r31/T9_n_50000.man", 219),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：二进制 0 的个数之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH595_BINARY_ZERO_BITS cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R32（B29 第三十二轮；GAP-25/GL-11j 错编译检测体系化（批 596；3 的幂的数位和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r32；exit code=返回值低 8 位）：
/// T1→**1**；T2→**3**；T3→**9**；T4→**9**；T5→**27**；T6→**45**；T7→**63**；T8→**81**；T9→**225**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r32_digit_sums_powers_of_3_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r32/T1_k_0.man", 1),
        ("b29r32/T2_k_1.man", 3),
        ("b29r32/T3_k_2.man", 9),
        ("b29r32/T4_k_3.man", 9),
        ("b29r32/T5_k_10.man", 27),
        ("b29r32/T6_k_20.man", 45),
        ("b29r32/T7_k_30.man", 63),
        ("b29r32/T8_k_39.man", 81),
        ("b29r32/T9_sum_0_20.man", 225),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：3 的幂的数位和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH596_POW3_DIGIT_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R33（B29 第三十三轮；GAP-25/GL-11j 错编译检测体系化（批 597；分拆为平方数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r33；exit code=返回值低 8 位）：
/// T1→**4**；T2→**12**；T3→**27**；T4→**55**；T5→**104**；T6→**178**；T7→**46**；T8→**220**；T9→**92**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r33_square_partitions_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r33/T1_n_10.man", 4),
        ("b29r33/T2_n_20.man", 12),
        ("b29r33/T3_n_30.man", 27),
        ("b29r33/T4_n_40.man", 55),
        ("b29r33/T5_n_50.man", 104),
        ("b29r33/T6_n_60.man", 178),
        ("b29r33/T7_n_70.man", 46),
        ("b29r33/T8_n_80.man", 220),
        ("b29r33/T9_n_100.man", 92),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：分拆为平方数的方案数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH597_SQUARE_PARTITIONS cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R34（B29 第三十四轮；GAP-25/GL-11j 错编译检测体系化（批 598；数位反转绝对差之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r34；exit code=返回值低 8 位）：
/// T1→**9**；T2→**95**；T3→**101**；T4→**104**；T5→**4**；T6→**18**；T7→**222**；T8→**42**；T9→**134**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r34_digit_reversal_abs_diff_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r34/T1_n_10.man", 9),
        ("b29r34/T2_n_20.man", 95),
        ("b29r34/T3_n_50.man", 101),
        ("b29r34/T4_n_100.man", 104),
        ("b29r34/T5_n_500.man", 4),
        ("b29r34/T6_n_1000.man", 18),
        ("b29r34/T7_n_5000.man", 222),
        ("b29r34/T8_n_10000.man", 42),
        ("b29r34/T9_n_50000.man", 134),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数位反转绝对差之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH598_DIGIT_REVERSAL_DIFF cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R35（B29 第三十五轮；GAP-25/GL-11j 错编译检测体系化（批 599；二进制最大连续 1 段长度之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r35；exit code=返回值低 8 位）：
/// T1→**14**；T2→**33**；T3→**96**；T4→**211**；T5→**13**；T6→**160**；T7→**226**；T8→**32**；T9→**36**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r35_binary_max_one_run_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r35/T1_n_10.man", 14),
        ("b29r35/T2_n_20.man", 33),
        ("b29r35/T3_n_50.man", 96),
        ("b29r35/T4_n_100.man", 211),
        ("b29r35/T5_n_500.man", 13),
        ("b29r35/T6_n_1000.man", 160),
        ("b29r35/T7_n_5000.man", 226),
        ("b29r35/T8_n_10000.man", 32),
        ("b29r35/T9_n_50000.man", 36),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：二进制最大连续 1 段长度之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH599_BINARY_MAX_ONE_RUN cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R36（B29 第三十六轮；GAP-25/GL-11j 错编译检测体系化（批 600；相邻数位差的绝对值和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r36；exit code=返回值低 8 位）：
/// T1→**1**；T2→**39**；T3→**125**；T4→**30**；T5→**250**；T6→**218**；T7→**23**；T8→**222**；T9→**54**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r36_adjacent_digit_diff_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r36/T1_n_10.man", 1),
        ("b29r36/T2_n_20.man", 39),
        ("b29r36/T3_n_50.man", 125),
        ("b29r36/T4_n_100.man", 30),
        ("b29r36/T5_n_500.man", 250),
        ("b29r36/T6_n_1000.man", 218),
        ("b29r36/T7_n_2000.man", 23),
        ("b29r36/T8_n_5000.man", 222),
        ("b29r36/T9_n_10000.man", 54),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：相邻数位差的绝对值和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH600_ADJACENT_DIGIT_DIFF cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R37（B29 第三十七轮；GAP-25/GL-11j 错编译检测体系化（批 601；回文数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r37；exit code=返回值低 8 位）：
/// T1→**9**；T2→**13**；T3→**18**；T4→**58**；T5→**108**；T6→**148**；T7→**198**；T8→**86**；T9→**74**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r37_decimal_palindrome_counts_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r37/T1_n_10.man", 9),
        ("b29r37/T2_n_50.man", 13),
        ("b29r37/T3_n_100.man", 18),
        ("b29r37/T4_n_500.man", 58),
        ("b29r37/T5_n_1000.man", 108),
        ("b29r37/T6_n_5000.man", 148),
        ("b29r37/T7_n_10000.man", 198),
        ("b29r37/T8_n_50000.man", 86),
        ("b29r37/T9_n_100000.man", 74),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：回文数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH601_DECIMAL_PALINDROMES cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R38（B29 第三十八轮；GAP-25/GL-11j 错编译检测体系化（批 602；完全平方数末位数字统计 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r38；exit code=返回值低 8 位）：
/// T1→**10**；T2→**20**；T3→**0**；T4→**0**；T5→**20**；T6→**10**；T7→**20**；T8→**0**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r38_square_last_digit_counts_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r38/T1_d_0.man", 10),
        ("b29r38/T2_d_1.man", 20),
        ("b29r38/T3_d_2.man", 0),
        ("b29r38/T4_d_3.man", 0),
        ("b29r38/T5_d_4.man", 20),
        ("b29r38/T6_d_5.man", 10),
        ("b29r38/T7_d_6.man", 20),
        ("b29r38/T8_d_7.man", 0),
        ("b29r38/T9_d_8.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：完全平方数末位数字统计运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH602_SQUARE_LAST_DIGITS cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R39（B29 第三十九轮；GAP-25/GL-11j 错编译检测体系化（批 603；西尔维斯特数列 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r39；exit code=返回值低 8 位）：
/// T1→**2**；T2→**3**；T3→**7**；T4→**43**；T5→**15**；T6→**211**；T7→**23**；T8→**251**；T9→**31**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r39_sylvester_sequence_mod_256_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r39/T1_n_0.man", 2),
        ("b29r39/T2_n_1.man", 3),
        ("b29r39/T3_n_2.man", 7),
        ("b29r39/T4_n_3.man", 43),
        ("b29r39/T5_n_4.man", 15),
        ("b29r39/T6_n_5.man", 211),
        ("b29r39/T7_n_6.man", 23),
        ("b29r39/T8_n_7.man", 251),
        ("b29r39/T9_n_8.man", 31),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：西尔维斯特数列运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH603_SYLVESTER_MOD256 cases={} opt_levels=4",
        cases.len()
    );
}

/// B29-R40（B29 第四十轮；GAP-25/GL-11j 错编译检测体系化（批 604；素数三元组计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b29r40；exit code=返回值低 8 位）：
/// T1→**4**；T2→**8**；T3→**11**；T4→**15**；T5→**24**；T6→**41**；T7→**55**；T8→**83**；T9→**160**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B29 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b29_r40_prime_triplets_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b29r40/T1_n_100.man", 4),
        ("b29r40/T2_n_300.man", 8),
        ("b29r40/T3_n_500.man", 11),
        ("b29r40/T4_n_1000.man", 15),
        ("b29r40/T5_n_2000.man", 24),
        ("b29r40/T6_n_5000.man", 41),
        ("b29r40/T7_n_10000.man", 55),
        ("b29r40/T8_n_20000.man", 83),
        ("b29r40/T9_n_50000.man", 160),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：素数三元组计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B29_BATCH604_PRIME_TRIPLETS cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R1（B30 第一轮；GAP-25/GL-11j 错编译检测体系化（批 605；素数阶乘 mod256 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r1；exit code=返回值低 8 位）：
/// T1→**2**；T2→**6**；T3→**30**；T4→**210**；T5→**6**；T6→**78**；T7→**106**；T8→**146**；T9→**146**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r1_primorial_mod_256_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r1/T1_p_2.man", 2),
        ("b30r1/T2_p_3.man", 6),
        ("b30r1/T3_p_5.man", 30),
        ("b30r1/T4_p_7.man", 210),
        ("b30r1/T5_p_11.man", 6),
        ("b30r1/T6_p_13.man", 78),
        ("b30r1/T7_p_19.man", 106),
        ("b30r1/T8_p_31.man", 146),
        ("b30r1/T9_p_47.man", 146),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：素数阶乘运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH605_PRIMORIAL_MOD256 cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R2（B30 第二轮；GAP-25/GL-11j 错编译检测体系化（批 606；含数字 0 的数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r2；exit code=返回值低 8 位）：
/// T1→**1**；T2→**2**；T3→**5**；T4→**10**；T5→**29**；T6→**86**；T7→**181**；T8→**241**；T9→**60**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r2_numbers_containing_zero_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r2/T1_n_10.man", 1),
        ("b30r2/T2_n_20.man", 2),
        ("b30r2/T3_n_50.man", 5),
        ("b30r2/T4_n_100.man", 10),
        ("b30r2/T5_n_200.man", 29),
        ("b30r2/T6_n_500.man", 86),
        ("b30r2/T7_n_1000.man", 181),
        ("b30r2/T8_n_5000.man", 241),
        ("b30r2/T9_n_10000.man", 60),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：含数字 0 的数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!("B30_BATCH606_HAS_ZERO cases={} opt_levels=4", cases.len());
}

/// B30-R3（B30 第三轮；GAP-25/GL-11j 错编译检测体系化（批 607；数位和为奇数的数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r3；exit code=返回值低 8 位）：
/// T1→**6**；T2→**10**；T3→**26**；T4→**51**；T5→**100**；T6→**251**；T7→**245**；T8→**197**；T9→**137**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r3_odd_digit_sum_counts_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r3/T1_n_10.man", 6),
        ("b30r3/T2_n_20.man", 10),
        ("b30r3/T3_n_50.man", 26),
        ("b30r3/T4_n_100.man", 51),
        ("b30r3/T5_n_200.man", 100),
        ("b30r3/T6_n_500.man", 251),
        ("b30r3/T7_n_1000.man", 245),
        ("b30r3/T8_n_5000.man", 197),
        ("b30r3/T9_n_10000.man", 137),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：数位和为奇数的数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH607_ODD_DIGIT_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R4（B30 第四轮；GAP-25/GL-11j 错编译检测体系化（批 608；平方数数位和之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r4；exit code=返回值低 8 位）：
/// T1→**70**；T2→**179**；T3→**77**；T4→**200**；T5→**40**；T6→**40**；T7→**105**；T8→**122**；T9→**78**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r4_square_digit_sum_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r4/T1_n_10.man", 70),
        ("b30r4/T2_n_20.man", 179),
        ("b30r4/T3_n_50.man", 77),
        ("b30r4/T4_n_100.man", 200),
        ("b30r4/T5_n_200.man", 40),
        ("b30r4/T6_n_500.man", 40),
        ("b30r4/T7_n_1000.man", 105),
        ("b30r4/T8_n_2000.man", 122),
        ("b30r4/T9_n_10000.man", 78),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：平方数数位和之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH608_SQUARE_DIGIT_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R5（B30 第五轮；GAP-25/GL-11j 错编译检测体系化（批 609；2 的幂末三位 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r5；exit code=返回值低 8 位）：
/// T1→**24**；T2→**64**；T3→**56**；T4→**8**；T5→**112**；T6→**208**；T7→**168**；T8→**176**；T9→**120**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r5_powers_of_2_mod_1000_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r5/T1_n_10.man", 24),
        ("b30r5/T2_n_20.man", 64),
        ("b30r5/T3_n_30.man", 56),
        ("b30r5/T4_n_40.man", 8),
        ("b30r5/T5_n_50.man", 112),
        ("b30r5/T6_n_60.man", 208),
        ("b30r5/T7_n_70.man", 168),
        ("b30r5/T8_n_80.man", 176),
        ("b30r5/T9_n_100.man", 120),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：2 的幂末三位运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH609_POW2_MOD1000 cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R6（B30 第六轮；GAP-25/GL-11j 错编译检测体系化（批 610；Fibonacci 末位数字统计 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r6；exit code=返回值低 8 位）：
/// T1→**6**；T2→**14**；T3→**6**；T4→**12**；T5→**7**；T6→**14**；T7→**6**；T8→**14**；T9→**8**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r6_fibonacci_last_digit_counts_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r6/T1_d_0.man", 6),
        ("b30r6/T2_d_1.man", 14),
        ("b30r6/T3_d_2.man", 6),
        ("b30r6/T4_d_3.man", 12),
        ("b30r6/T5_d_4.man", 7),
        ("b30r6/T6_d_5.man", 14),
        ("b30r6/T7_d_6.man", 6),
        ("b30r6/T8_d_7.man", 14),
        ("b30r6/T9_d_8.man", 8),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：Fibonacci 末位数字统计运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH610_FIB_LAST_DIGITS cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R7（B30 第七轮；GAP-25/GL-11j 错编译检测体系化（批 611；平方数约数个数之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r7；exit code=返回值低 8 位）：
/// T1→**15**；T2→**48**；T3→**132**；T4→**240**；T5→**214**；T6→**170**；T7→**140**；T8→**120**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r7_sum_tau_of_squares_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r7/T1_n_5.man", 15),
        ("b30r7/T2_n_10.man", 48),
        ("b30r7/T3_n_20.man", 132),
        ("b30r7/T4_n_30.man", 240),
        ("b30r7/T5_n_50.man", 214),
        ("b30r7/T6_n_100.man", 170),
        ("b30r7/T7_n_200.man", 140),
        ("b30r7/T8_n_300.man", 120),
        ("b30r7/T9_n_500.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：平方数约数个数之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH611_SUM_TAU_SQUARES cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R8（B30 第八轮；GAP-25/GL-11j 错编译检测体系化（批 612；杨辉三角第 n 行奇数个数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r8；exit code=返回值低 8 位）：
/// T1→**1**；T2→**2**；T3→**4**；T4→**4**；T5→**16**；T6→**32**；T7→**64**；T8→**8**；T9→**0**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r8_pascal_row_odd_counts_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r8/T1_n_0.man", 1),
        ("b30r8/T2_n_1.man", 2),
        ("b30r8/T3_n_5.man", 4),
        ("b30r8/T4_n_10.man", 4),
        ("b30r8/T5_n_15.man", 16),
        ("b30r8/T6_n_31.man", 32),
        ("b30r8/T7_n_63.man", 64),
        ("b30r8/T8_n_100.man", 8),
        ("b30r8/T9_n_255.man", 0),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：杨辉三角第 n 行奇数个数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH612_PASCAL_ROW_ODD cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R9（B30 第九轮；GAP-25/GL-11j 错编译检测体系化（批 613；二进制位长之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r9；exit code=返回值低 8 位）：
/// T1→**29**；T2→**74**；T3→**243**；T4→**68**；T5→**73**；T6→**158**；T7→**27**；T8→**246**；T9→**239**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r9_binary_bit_length_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r9/T1_n_10.man", 29),
        ("b30r9/T2_n_20.man", 74),
        ("b30r9/T3_n_50.man", 243),
        ("b30r9/T4_n_100.man", 68),
        ("b30r9/T5_n_200.man", 73),
        ("b30r9/T6_n_500.man", 158),
        ("b30r9/T7_n_1000.man", 27),
        ("b30r9/T8_n_5000.man", 246),
        ("b30r9/T9_n_10000.man", 239),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：二进制位长之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH613_BIT_LENGTH_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R10（B30 第十轮；GAP-25/GL-11j 错编译检测体系化（批 614；十进制位数之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r10；exit code=返回值低 8 位）：
/// T1→**11**；T2→**31**；T3→**91**；T4→**192**；T5→**236**；T6→**112**；T7→**77**；T8→**205**；T9→**238**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r10_decimal_digit_length_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r10/T1_n_10.man", 11),
        ("b30r10/T2_n_20.man", 31),
        ("b30r10/T3_n_50.man", 91),
        ("b30r10/T4_n_100.man", 192),
        ("b30r10/T5_n_200.man", 236),
        ("b30r10/T6_n_500.man", 112),
        ("b30r10/T7_n_1000.man", 77),
        ("b30r10/T8_n_5000.man", 205),
        ("b30r10/T9_n_10000.man", 238),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：十进制位数之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH614_DECIMAL_LENGTH_SUM cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R11（B30 第十一轮；GAP-25/GL-11j 错编译检测体系化（批 615；popcount 为奇数的数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r11；exit code=返回值低 8 位）：
/// T1→**5**；T2→**10**；T3→**26**；T4→**51**；T5→**101**；T6→**250**；T7→**244**；T8→**197**；T9→**137**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r11_odd_popcount_counts_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r11/T1_n_10.man", 5),
        ("b30r11/T2_n_20.man", 10),
        ("b30r11/T3_n_50.man", 26),
        ("b30r11/T4_n_100.man", 51),
        ("b30r11/T5_n_200.man", 101),
        ("b30r11/T6_n_500.man", 250),
        ("b30r11/T7_n_1000.man", 244),
        ("b30r11/T8_n_5000.man", 197),
        ("b30r11/T9_n_10000.man", 137),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：二进制 popcount 为奇数的数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH615_ODD_POPCOUNT cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R12（B30 第十二轮；GAP-25/GL-11j 错编译检测体系化（批 616；连续立方和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r12；exit code=返回值低 8 位）：
/// T1→**209**；T2→**68**；T3→**161**；T4→**144**；T5→**25**；T6→**164**；T7→**249**；T8→**64**；T9→**36**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r12_sum_of_cubes_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r12/T1_n_10.man", 209),
        ("b30r12/T2_n_20.man", 68),
        ("b30r12/T3_n_30.man", 161),
        ("b30r12/T4_n_40.man", 144),
        ("b30r12/T5_n_50.man", 25),
        ("b30r12/T6_n_60.man", 164),
        ("b30r12/T7_n_70.man", 249),
        ("b30r12/T8_n_80.man", 64),
        ("b30r12/T9_n_100.man", 36),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：连续立方和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH616_SUM_OF_CUBES cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R13（B30 第十三轮；GAP-25/GL-11j 错编译检测体系化（批 617；杨辉三角前 n 行奇数总个数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r13；exit code=返回值低 8 位）：
/// T1→**37**；T2→**81**；T3→**103**；T4→**211**；T5→**243**；T6→**169**；T7→**217**；T8→**235**；T9→**161**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r13_pascal_odd_prefix_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r13/T1_n_10.man", 37),
        ("b30r13/T2_n_15.man", 81),
        ("b30r13/T3_n_20.man", 103),
        ("b30r13/T4_n_30.man", 211),
        ("b30r13/T5_n_31.man", 243),
        ("b30r13/T6_n_50.man", 169),
        ("b30r13/T7_n_63.man", 217),
        ("b30r13/T8_n_100.man", 235),
        ("b30r13/T9_n_255.man", 161),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：杨辉三角前 n 行奇数总个数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH617_PASCAL_ODD_PREFIX cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R14（B30 第十四轮；GAP-25/GL-11j 错编译检测体系化（批 618；整数四次方根之和 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r14；exit code=返回值低 8 位）：
/// T1→**10**；T2→**25**；T3→**85**；T4→**205**；T5→**249**；T6→**114**；T7→**186**；T8→**3**；T9→**181**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r14_integer_fourth_root_sums_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r14/T1_n_10.man", 10),
        ("b30r14/T2_n_20.man", 25),
        ("b30r14/T3_n_50.man", 85),
        ("b30r14/T4_n_100.man", 205),
        ("b30r14/T5_n_200.man", 249),
        ("b30r14/T6_n_500.man", 114),
        ("b30r14/T7_n_1000.man", 186),
        ("b30r14/T8_n_2000.man", 3),
        ("b30r14/T9_n_10000.man", 181),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：整数四次方根之和运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH618_INT_FOURTH_ROOT cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R15（B30 第十五轮；GAP-25/GL-11j 错编译检测体系化（批 619；完全平方数与完全立方数计数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r15；exit code=返回值低 8 位）：
/// T1→**3**；T2→**10**；T3→**31**；T4→**100**；T5→**60**；T6→**2**；T7→**4**；T8→**10**；T9→**21**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r15_square_and_cube_counts_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r15/T1_sq_10.man", 3),
        ("b30r15/T2_sq_100.man", 10),
        ("b30r15/T3_sq_1000.man", 31),
        ("b30r15/T4_sq_10000.man", 100),
        ("b30r15/T5_sq_100000.man", 60),
        ("b30r15/T6_cu_10.man", 2),
        ("b30r15/T7_cu_100.man", 4),
        ("b30r15/T8_cu_1000.man", 10),
        ("b30r15/T9_cu_10000.man", 21),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：完全平方数与完全立方数计数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH619_SQUARE_CUBE_COUNTS cases={} opt_levels=4",
        cases.len()
    );
}

/// B30-R16（B30 第十六轮；GAP-25/GL-11j 错编译检测体系化（批 620；分拆为三角数 4 O 级））：
/// 9 形状×4 O 级。stderr 空（归档 b30r16；exit code=返回值低 8 位）：
/// T1→**7**；T2→**25**；T3→**81**；T4→**197**；T5→**161**；T6→**101**；T7→**118**；T8→**118**；T9→**228**。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B30 非 B28/B27/B26/B25/B24/B23/B22/B21/B20/B19/B18/B17/B16/B15/B13/B12/B11/B10/B9；不预判 v57。
#[test]
fn b30_r16_triangular_partitions_opt_levels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/l9.5/p36-rust-diff-probes");
    let cases: &[(&str, i32)] = &[
        ("b30r16/T1_n_10.man", 7),
        ("b30r16/T2_n_20.man", 25),
        ("b30r16/T3_n_30.man", 81),
        ("b30r16/T4_n_40.man", 197),
        ("b30r16/T5_n_50.man", 161),
        ("b30r16/T6_n_60.man", 101),
        ("b30r16/T7_n_70.man", 118),
        ("b30r16/T8_n_80.man", 118),
        ("b30r16/T9_n_100.man", 228),
    ];
    for (rel, want) in cases {
        let path = root.join(rel);
        assert!(path.is_file(), "归档探针缺失：{}", path.display());
        for opt in ["-O0", "-O2", "-O3", "-Os"] {
            assert_eq!(
                run_exit(&path, opt),
                Some(*want),
                "{rel} {opt}：分拆为三角数的方案数运行值应恒为运行值应恒为 {want}"
            );
        }
    }
    println!(
        "B30_BATCH620_TRIANGULAR_PARTITIONS cases={} opt_levels=4",
        cases.len()
    );
}
