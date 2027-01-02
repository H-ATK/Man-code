//! OQ-U-06（GL-11a）：const 泛型 `const N: usize`/`const U: u8`/`const B: bool`/`const C: char`——单态化/去重/预算/mangling/类型身份。
//!
//! v1 范围：`Buffer<const N: usize> { data: [u8; N] }`、固定大小数组/缓冲区、const 参数出现在
//! 泛型 struct/enum/fn/impl；const 实参 = 整数 / 顶层 `const` 名 / 当前 `N` / `+ - * / %` 表达式。
//! 2027-01-01：const 表达式支持位运算 `& | ^`、移位 `<<`/`>>`（`>>` 须括号）、括号内比较 `== != < <= > >=` 与逻辑 `&&`/`||`（短路）、`!`、`bool` 中间值（`(N > 2) as usize`）、`as` 无符号整数转换（截断；u8/u16/u32/u64/usize）与 `(N + 1)` 括号；
//! 2027-01-02：const 参数类型扩到无符号整数 `u8`/`u16`/`u32`/`u64`、有符号整数 `i8`/`i16`/`i32`/`i64`/`isize` 与浮点 `f32`/`f64`（`i128` 等仍 E-UNSUPPORTED），见 `const_uint_params.rs`/`const_signed_params.rs`/`const_float_params.rs`/`const_isize_params.rs`。
//! 边界：const 参数支持 `usize`/`isize`/`u8`/`u16`/`u32`/`u64`/`i8`/`i16`/`i32`/`i64`/`f32`/`f64`/`bool`/`char`（2027-01-02 起含无符号/有符号整数（isize 随目标位宽）与浮点；`i128` 等仍 `E-UNSUPPORTED`）；非 const 函数调用、顶层（无括号）`<`/`<=`/`>`/`>=` 比较/`>>` 仍不支持（`==`/`!=`/`&&`/`||` 2027-01-02 已支持）；非 const 实参明确报错。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-constgen-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-constgen-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-constgen-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_env(
    home: &std::path::Path,
    extra_env: &[(&str, &str)],
    args: &[&str],
) -> (Option<i32>, String, String) {
    let mut cmd = Command::new(lanc());
    cmd.args(args).env("MAN_HOME", home);
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn prog(parts: &[&str], main_body: &str) -> String {
    format!(
        "{HDR}{}\nfn main() i64 {{\n{main_body}\n}}\n",
        parts.join("\n")
    )
}

const BUFFER: &str = r#"const LEN: usize = 3

struct Buffer<const N: usize> {
    data: [u8; N],
}
enum Arr<const N: usize> {
    Data([u8; N]),
    Empty,
}
fn zeros<const N: usize>() [u8; N] {
    return [0u8; N]
}
fn sum_buf<const N: usize>(b: &Buffer<N>) i64 {
    let mut s: i64 = 0i64
    let mut i: usize = 0usize
    while i < N {
        s = s + b.data[i] as i64
        i = i + 1usize
    }
    return s
}
impl<const N: usize> Buffer<N> {
    fn len(&self) i64 {
        return N as i64
    }
    fn fill(&mut self, v: u8) {
        let mut i: usize = 0usize
        while i < N {
            self.data[i] = v
            i = i + 1usize
        }
    }
}"#;

/// 正例：`Buffer<4>`/`Buffer<0>`/`Buffer<2+2>`/顶层 const 实参 `LEN`/泛型 fn `zeros::<3>`/
/// 泛型 enum `Arr<2>`/`impl<const N>` 方法/`N` 参与类型身份与布局/const 表达式实参。
#[test]
fn const_generics_buffer_arr_fn_impl_run() {
    prepare("pos");
    let home = target_home("pos");
    let text = prog(
        &[BUFFER],
        r#"    let mut b: Buffer<4> = Buffer::<4>([1u8, 2u8, 3u8, 4u8])
    if b.len() != 4i64 { return 11i64 }
    if sum_buf::<4>(&b) != 10i64 { return 12i64 }
    b.fill(7u8)
    if b.data[0] != 7u8 { return 13i64 }
    if b.data[3] != 7u8 { return 14i64 }
    let z: [u8; 3] = zeros::<3>()
    if z[0] != 0u8 { return 15i64 }
    let a: Arr<2> = Arr::<2>::Data([5u8, 6u8])
    let _ = a
    if size_of::<Buffer<4>>() != 4usize { return 16i64 }
    if size_of::<Buffer<0>>() != 0usize { return 17i64 }
    let b2: Buffer<2 + 2> = Buffer::<2 + 2>([0u8, 0u8, 0u8, 0u8])
    let _ = b2
    let z3: [u8; LEN] = zeros::<LEN>()
    if z3[2] != 0u8 { return 18i64 }
    return 0i64"#,
    );
    let src = source("pos", "constgen_pos.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{out}{err}");

    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    // mangling：const 实参编码 `k<值>`；类型身份不同 → 不同实例
    assert!(mir.contains("Buffer$k4"), "MIR 应含 Buffer$k4：\n{mir}");
    assert!(mir.contains("Buffer$k0"), "MIR 应含 Buffer$k0：\n{mir}");
    assert!(mir.contains("zeros$k3"), "MIR 应含 zeros$k3：\n{mir}");
    assert!(mir.contains("Arr$k2"), "MIR 应含 Arr$k2：\n{mir}");
    assert!(
        mir.contains("inherent_Buffer$k4_len"),
        "MIR 应含 const 泛型 impl 方法：\n{mir}"
    );
    assert!(
        mir.contains("sum_buf$k4"),
        "MIR 应含 const 泛型函数实例 sum_buf$k4：\n{mir}"
    );
}

/// 负例：非 const 实参（类型/运行时值/除 0 表达式）、类型位置写 const、arity 错、非 usize const 参数、
/// 类型身份不匹配（`Buffer<4>` vs `Buffer<8>`）。
#[test]
fn const_generics_negative_diagnostics() {
    prepare("neg");
    let home = target_home("neg");

    let cases: &[(&str, String, &str, &str)] = &[
        // (tag, source, expected code, expected needle)
        (
            "constgen_type_arg",
            prog(
                &[r#"struct Buffer<const N: usize> {
    data: [u8; N],
}"#],
                r#"    let b: Buffer<i64> = Buffer::<i64>([0u8, 0u8])
    return 0i64"#,
            ),
            "E-TYPE-MISMATCH",
            "需要编译期常量",
        ),
        (
            "constgen_runtime_arg",
            prog(
                &[r#"struct Buffer<const N: usize> {
    data: [u8; N],
}"#],
                r#"    let n: usize = 2usize
    let b: Buffer<n> = Buffer::<n>([0u8, 0u8])
    return 0i64"#,
            ),
            "E-TYPE-MISMATCH",
            "不是常量",
        ),
        (
            "constgen_div0",
            prog(
                &[r#"struct Buffer<const N: usize> {
    data: [u8; N],
}"#],
                r#"    let b: Buffer<4 / 0> = Buffer::<4 / 0>([0u8])
    return 0i64"#,
            ),
            "E-TYPE-MISMATCH",
            "除以 0",
        ),
        (
            "constgen_const_as_type",
            prog(
                &[r#"fn id<T>(x: T) T {
    return x
}"#],
                r#"    return id::<4>(1i64)"#,
            ),
            "E-TYPE-MISMATCH",
            "需要类型实参",
        ),
        (
            "constgen_arity",
            prog(
                &[r#"struct Buffer<const N: usize> {
    data: [u8; N],
}"#],
                r#"    let b: Buffer<4, 8> = Buffer::<4, 8>([0u8])
    return 0i64"#,
            ),
            "E-TYPE-MISMATCH",
            "需要 1 个泛型实参",
        ),
        (
            "constgen_shift_oob",
            prog(
                &[r#"struct Buffer<const N: usize> {
    data: [u8; N],
}"#],
                r#"    let b: Buffer<1 << 64> = Buffer::<1 << 64>([0u8])
    return 0i64"#,
            ),
            "E-TYPE-MISMATCH",
            "移位位数越界",
        ),
        (
            "constgen_bad_cast",
            prog(
                &[r#"struct Buffer<const N: usize> {
    data: [u8; N],
}"#],
                r#"    let b: Buffer<1 as i64> = Buffer::<1 as i64>([0u8])
    return 0i64"#,
            ),
            "E-TYPE-MISMATCH",
            "需要 usize 常量，却得到有符号整数",
        ),
    ];
    for (tag, text, code, needle) in cases {
        let src = source("neg", &format!("{tag}.man"), text);
        let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(err.contains(code), "[{tag}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{tag}] 诊断应含「{needle}」：{err}");
    }

    // 非 usize 的 const 参数：明确 E-UNSUPPORTED
    let text = prog(
        &[r#"struct S<const N: i128> {
    x: i64,
}"#],
        r#"    return 0i64"#,
    );
    let src = source("neg", "constgen_non_usize.man", &text);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "非 usize const 参数应被拒：{err}");
    assert!(err.contains("E-UNSUPPORTED"), "应为 E-UNSUPPORTED：{err}");
    assert!(
        err.contains("只支持 `usize`/`isize`/`u8`/`u16`/`u32`/`u64`/`i8`/`i16`/`i32`/`i64`/`f32`/`f64`/`bool`/`char`"),
        "应说明支持的类型：{err}"
    );

    // 类型身份：`Buffer<4>` ≠ `Buffer<8>`（参数类型不匹配 → E-TYPE-MISMATCH）
    let text = prog(
        &[r#"struct Buffer<const N: usize> {
    data: [u8; N],
}
fn need4(b: Buffer<4>) i64 {
    return b.data[0] as i64
}"#],
        r#"    let b8: Buffer<8> = Buffer::<8>([1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8])
    return need4(b8)"#,
    );
    let src = source("neg", "constgen_identity.man", &text);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(1),
        "Buffer<4> 与 Buffer<8> 类型身份不同应拒绝：{err}"
    );
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "应为 E-TYPE-MISMATCH：{err}"
    );
}

/// 去重/预算：重复 `Buffer<4>` 只生成 1 个实例（预算 1 通过）；再加 `Buffer<8>` 超预算 → E-MONO-BUDGET。
#[test]
fn const_generics_dedup_and_budget() {
    prepare("budget");
    let home = target_home("budget");
    let text = prog(
        &[r#"struct Buffer<const N: usize> {
    data: [u8; N],
}"#],
        r#"    let a: Buffer<4> = Buffer::<4>([1u8, 2u8, 3u8, 4u8])
    let b: Buffer<4> = Buffer::<4>([5u8, 6u8, 7u8, 8u8])
    if a.data[0] + b.data[0] != 6u8 { return 1i64 }
    return 0i64"#,
    );
    let src = source("budget", "constgen_dedup.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, _, err) = run_env(&home, &[], &["--check", sp]);
    assert_eq!(c, Some(0), "默认预算应通过：{err}");
    // 同 `Buffer<4>` 两次 → 去重后仅 1 个实例
    let (c, _, err) = run_env(&home, &[("MAN_MONO_MAX_INSTANCES", "1")], &["--check", sp]);
    assert_eq!(c, Some(0), "const 实参相同应去重（预算 1 通过）：{err}");

    // 再加 `Buffer<8>`：预算 1 超限；默认通过
    let text2 = prog(
        &[r#"struct Buffer<const N: usize> {
    data: [u8; N],
}"#],
        r#"    let a: Buffer<4> = Buffer::<4>([1u8, 2u8, 3u8, 4u8])
    let b: Buffer<8> = Buffer::<8>([1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8])
    if a.data[0] + b.data[0] != 2u8 { return 1i64 }
    return 0i64"#,
    );
    let src2 = source("budget", "constgen_two.man", &text2);
    let sp2 = src2.to_str().expect("utf8");
    let (c, _, err) = run_env(&home, &[], &["--check", sp2]);
    assert_eq!(c, Some(0), "默认预算应通过：{err}");
    let (c, _, err) = run_env(&home, &[("MAN_MONO_MAX_INSTANCES", "1")], &["--check", sp2]);
    assert_eq!(c, Some(1), "不同 const 值不同实例，预算 1 应失败：{err}");
    assert!(err.contains("E-MONO-BUDGET"), "应报 E-MONO-BUDGET：{err}");
}

/// 2027-01-01 OQ-U-06：const 泛型实参表达式扩展——位运算 `& | ^`、左移 `<<`、`as` 无符号整数转换（截断）
/// 与 `(N + 1)` 括号；类型实参、泛型函数内 `N`、位域宽度表达式 `N & 3` 同源求值。
#[test]
fn const_generics_bitwise_shift_cast_and_paren_expr_run() {
    prepare("ops");
    let home = target_home("ops");
    let text = prog(
        &[
            BUFFER,
            r#"struct Reg<const N: usize> {
    a: u8 : N & 3,
    b: u8 : 5,
}
fn check_ops<const N: usize>() i64 {
    if size_of::<Buffer<N & 3>>() != 1usize { return 1i64 }
    if size_of::<Buffer<(N + 1) as usize>>() != 10usize { return 2i64 }
    if size_of::<Buffer<N | 6>>() != 15usize { return 3i64 }
    if size_of::<Buffer<N ^ 3>>() != 10usize { return 4i64 }
    if size_of::<Buffer<N as u8>>() != 9usize { return 5i64 }
    if size_of::<Buffer<N << 1>>() != 18usize { return 6i64 }
    return 0i64
}"#,
        ],
        r#"    let _b1: Buffer<6 & 3> = Buffer::<6 & 3>([1u8, 2u8])
    let _b2: Buffer<2 | 4> = Buffer::<2 | 4>([1u8, 2u8, 3u8, 4u8, 5u8, 6u8])
    let _b3: Buffer<6 ^ 2> = Buffer::<6 ^ 2>([1u8, 2u8, 3u8, 4u8])
    let _b4: Buffer<1 | 2 & 3> = Buffer::<1 | 2 & 3>([1u8, 2u8, 3u8])
    let _b5: Buffer<1 + 2 << 2> = Buffer::<1 + 2 << 2>([1u8, 2u8, 3u8, 4u8, 5u8, 6u8, 7u8, 8u8, 9u8, 10u8, 11u8, 12u8])
    let _b6: Buffer<258 as u8> = Buffer::<258 as u8>([1u8, 2u8])
    let _b7: Buffer<(2 + 2)> = Buffer::<(2 + 2)>([1u8, 2u8, 3u8, 4u8])
    if size_of::<Buffer<6 & 3>>() != 2usize { return 11i64 }
    if size_of::<Buffer<2 | 4>>() != 6usize { return 12i64 }
    if size_of::<Buffer<6 ^ 2>>() != 4usize { return 13i64 }
    if size_of::<Buffer<1 | 2 & 3>>() != 3usize { return 14i64 }
    if size_of::<Buffer<1 + 2 << 2>>() != 12usize { return 15i64 }
    if size_of::<Buffer<258 as u8>>() != 2usize { return 16i64 }
    if size_of::<Buffer<(2 + 2)>>() != 4usize { return 17i64 }
    if check_ops::<9>() != 0i64 { return 18i64 }
    let r: Reg<3> = Reg::<3>(5u8, 1u8)
    if r.a != 5u8 || r.b != 1u8 { return 19i64 }
    return 0i64"#,
    );
    let src = source("ops", "constgen_ops.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "const 泛型位运算/移位/转换/括号应返回 0：{out}{err}"
    );
}

/// 2027-01-01 OQ-U-06：括号内比较（`== != < <= > >=`）、右移 `(N >> 1)`、`bool` 中间值 `(N > 2) as usize`、
/// `true as usize`、比较链 `((N == 5) == true) as usize` 与优先级（`&` 先于 `==`、`as` 先于 `+`）。
#[test]
fn const_generics_comparisons_right_shift_and_bool_values_run() {
    prepare("cmp");
    let home = target_home("cmp");
    let text = prog(
        &[
            BUFFER,
            r#"fn check_cmp<const N: usize>() i64 {
    if size_of::<Buffer<(N > 2) as usize>>() != 1usize { return 1i64 }
    if size_of::<Buffer<(N >= 5) as usize>>() != 1usize { return 2i64 }
    if size_of::<Buffer<(N < 10) as usize>>() != 1usize { return 3i64 }
    if size_of::<Buffer<(N <= 5) as usize>>() != 1usize { return 4i64 }
    if size_of::<Buffer<(N == 5) as usize>>() != 1usize { return 5i64 }
    if size_of::<Buffer<(N != 4) as usize>>() != 1usize { return 6i64 }
    if size_of::<Buffer<(N > 10) as usize>>() != 0usize { return 7i64 }
    if size_of::<Buffer<(N < 2) as usize>>() != 0usize { return 8i64 }
    if size_of::<Buffer<(N >> 1)>>() != 2usize { return 9i64 }
    if size_of::<Buffer<((N + 1) >> 1)>>() != 3usize { return 10i64 }
    if size_of::<Buffer<(N > 2) as usize + 2>>() != 3usize { return 11i64 }
    if size_of::<Buffer<(true as usize) + 1>>() != 2usize { return 12i64 }
    if size_of::<Buffer<((N == 5) == true) as usize>>() != 1usize { return 13i64 }
    if size_of::<Buffer<((N & 3) == 1) as usize>>() != 1usize { return 14i64 }
    return 0i64
}"#,
        ],
        r#"    if check_cmp::<5>() != 0i64 { return 1i64 }
    if size_of::<Buffer<(4 >> 1)>>() != 2usize { return 2i64 }
    if size_of::<Buffer<((2 + 2) >> 1)>>() != 2usize { return 3i64 }
    return 0i64"#,
    );
    let src = source("cmp", "constgen_cmp.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "const 泛型比较/右移/bool 转换应返回 0：{out}{err}"
    );

    // 顶层裸 bool 不可作 usize const 实参：明确 E-TYPE-MISMATCH（不是静默/错值）。
    let bad_bool = prog(
        &[BUFFER],
        r#"    let b: Buffer<true> = Buffer::<true>([0u8; 1])
    return 0i64"#,
    );
    let src = source("cmp", "constgen_bool_top.man", &bad_bool);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "Buffer<true> 应失败：{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "应为 E-TYPE-MISMATCH：{err}"
    );
    assert!(err.contains("布尔值"), "诊断应说明布尔值需 usize：{err}");

    // 比较两侧类型混用（整数 vs bool）：明确 E-TYPE-MISMATCH。
    let bad_mix = prog(
        &[
            BUFFER,
            r#"fn f<const N: usize>() i64 {
    let b: Buffer<(N == true) as usize> = Buffer::<(N == true) as usize>([0u8; 1])
    return 0i64
}"#,
        ],
        r#"    return f::<5>()"#,
    );
    let src = source("cmp", "constgen_cmp_mix.man", &bad_mix);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "N == true 应失败：{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "应为 E-TYPE-MISMATCH：{err}"
    );
    assert!(
        err.contains("同为整数或同为 bool"),
        "诊断应说明比较两侧类型混用：{err}"
    );
}

/// 2027-01-01 OQ-U-06：逻辑 `&&`/`||` 短路（`N == 0` 时 `(N == 0) || (10 / N > 1)` 不触发除零）、`!`
/// 布尔取反、bool 字面量与比较组合、逻辑优先级；`!N`（整数）与 `N && true`（整数左操作数）明确报错。
#[test]
fn const_generics_logical_short_circuit_and_not_run() {
    prepare("logic");
    let home = target_home("logic");
    let text = prog(
        &[
            BUFFER,
            r#"fn check_logic<const N: usize>() i64 {
    if size_of::<Buffer<((N == 0) || (10 / N > 1)) as usize>>() != 1usize { return 1i64 }
    if size_of::<Buffer<((N != 0) && (10 / N > 1)) as usize>>() != 0usize { return 2i64 }
    if size_of::<Buffer<(!(N > 2)) as usize>>() != 1usize { return 3i64 }
    if size_of::<Buffer<(!(N == 0)) as usize>>() != 0usize { return 4i64 }
    if size_of::<Buffer<((true && !false) || false) as usize>>() != 1usize { return 5i64 }
    if size_of::<Buffer<((N > 2) && (N < 5)) as usize>>() != 0usize { return 6i64 }
    if size_of::<Buffer<((N > 2) || (N <= 0)) as usize>>() != 1usize { return 7i64 }
    return 0i64
}"#,
        ],
        r#"    if check_logic::<0>() != 0i64 { return 1i64 }
    if size_of::<Buffer<((1 != 0) && (10 / 1 > 1)) as usize>>() != 1usize { return 2i64 }
    if size_of::<Buffer<((false || true) && !(2 > 3)) as usize>>() != 1usize { return 3i64 }
    return 0i64"#,
    );
    let src = source("logic", "constgen_logic.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "const 泛型逻辑/短路/! 应返回 0：{out}{err}");

    let cases: Vec<(&str, String, &str)> = vec![
        (
            "constgen_logic_not_int.man",
            prog(
                &[BUFFER],
                r#"    return 0i64"#,
            )
            .replace(
                "fn main() i64 {\n    return 0i64\n}",
                "fn f<const N: usize>() i64 {\n    if size_of::<Buffer<(!N) as usize>>() != 1usize { return 1i64 }\n    return 0i64\n}\nfn main() i64 {\n    return f::<5>()\n}",
            ),
            "`!` 只能作用于布尔操作数",
        ),
        (
            "constgen_logic_int_and.man",
            prog(
                &[BUFFER],
                r#"    return 0i64"#,
            )
            .replace(
                "fn main() i64 {\n    return 0i64\n}",
                "fn f<const N: usize>() i64 {\n    if size_of::<Buffer<(N && true) as usize>>() != 1usize { return 1i64 }\n    return 0i64\n}\nfn main() i64 {\n    return f::<5>()\n}",
            ),
            "`&&`/`||` 只能作用于布尔常量",
        ),
    ];
    for (name, text, needle) in &cases {
        let src = source("logic", name, text);
        let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "{name} 应失败：{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH"),
            "{name} 应为 E-TYPE-MISMATCH：{err}"
        );
        assert!(err.contains(needle), "{name} 应含「{needle}」：{err}");
    }
}

/// GL-11a（2027-01-01）：const 泛型实参里的聚合字段——`Buf<T.1>`/`Buf<T.0 + 1>`/`Buf<P.y>`/
/// 别名 `Buf<U.1>`/嵌套 `Buf<U2.0.1>`/`Buf<T.0>`；实例去重/类型身份/运行期长度一致。
#[test]
fn const_generic_aggregate_field_args_run() {
    const AGG_FIELD_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
struct Buf<const N: usize> { data: [u8; N] }
const T: (usize, usize) = (2usize, 4usize)
const U: (usize, usize) = T
const U2: ((usize, usize), usize) = ((2usize, 4usize), 8usize)
struct Pair { x: usize, y: usize }
const P: Pair = Pair(3usize, 5usize)
fn main() i64 {
    let a: Buf<T.1> = Buf::<T.1>([0u8; 4usize])
    let b: Buf<T.0 + 1usize> = Buf::<T.0 + 1usize>([1u8; 3usize])
    let c: Buf<P.y> = Buf::<P.y>([0u8; 5usize])
    let d: Buf<U.1> = Buf::<U.1>([0u8; 4usize])
    let e: Buf<U2.0.1> = Buf::<U2.0.1>([0u8; 4usize])
    let f: Buf<T.0> = Buf::<T.0>([0u8; 2usize])
    if size_of::<Buf<T.1>>() != 4usize { return 1i64 }
    if size_of::<Buf<T.0 + 1usize>>() != 3usize { return 2i64 }
    if size_of::<Buf<P.y>>() != 5usize { return 3i64 }
    if size_of::<Buf<U.1>>() != 4usize { return 4i64 }
    if size_of::<Buf<U2.0.1>>() != 4usize { return 5i64 }
    if size_of::<Buf<T.0>>() != 2usize { return 6i64 }
    if a.data[3] != 0u8 { return 7i64 }
    if b.data[2] != 1u8 { return 8i64 }
    if c.data[4] != 0u8 { return 9i64 }
    if d.data[3] != 0u8 { return 10i64 }
    if e.data[3] != 0u8 { return 11i64 }
    if f.data[1] != 0u8 { return 12i64 }
    return 0i64
}
"#;
    let home = target_home("aggfield");
    let src = source("aggfield", "constgen_aggfield.man", AGG_FIELD_SRC);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "const 聚合字段实参程序应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["Buf$k4", "Buf$k3", "Buf$k5", "Buf$k2"] {
        assert!(
            mir.contains(inst),
            "MIR 应含 {inst}（聚合字段实参求值/去重）：\n{mir}"
        );
    }
}

/// GL-11a：const 泛型实参里的聚合字段负例——元组越界/结构体缺字段/非聚合基/const 参数取字段。
#[test]
fn const_generic_aggregate_field_diagnostics() {
    prepare("aggneg");
    let home = target_home("aggneg");
    const HEAD: &str = "struct Buf<const N: usize> { data: [u8; N] }\nconst T: (usize, usize) = (2usize, 4usize)\nstruct Pair { x: usize, y: usize }\nconst P: Pair = Pair(3usize, 5usize)\n";
    let cases: &[(&str, String, &str)] = &[
        (
            "agg_oob",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<T.2> = Buf::<T.2>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "const 元组没有字段 `.2`（长度 2）",
        ),
        (
            "agg_missing",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<P.z> = Buf::<P.z>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "结构体 `Pair` 没有字段 `z`",
        ),
        (
            "agg_nontuple",
            format!("const N: usize = 4usize\n{HEAD}fn main() i64 {{\n    let a: Buf<N.0> = Buf::<N.0>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "基必须是元组/结构体聚合常量",
        ),
        (
            "agg_param_field",
            format!("{HEAD}fn f<const N: usize>() i64 {{\n    let a: Buf<N.0> = Buf::<N.0>([0u8; 1usize])\n    return 0i64\n}}\nfn main() i64 {{\n    return f::<4>()\n}}\n"),
            "是 const 参数（整数），不能取字段",
        ),
    ];
    for (tag, text, needle) in cases {
        let src = source("aggneg", &format!("{tag}.man"), text);
        let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH") && err.contains(needle),
            "[{tag}] 应报 E-TYPE-MISMATCH +「{needle}」：{err}"
        );
    }
}

/// GL-11a（2027-01-01）：const 泛型默认值——`struct Buf<const N: usize = 4>` 裸类型/裸构造、缺省实参
/// 用默认值；默认值可引用前面 const 参数（`const B: usize = A * 2`）与顶层 const；显式实参覆盖。
#[test]
fn const_generic_defaults_run() {
    const DEFAULT_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
struct Buf<const N: usize = 4> { data: [u8; N] }
struct Pair<const A: usize, const B: usize = A * 2> { x: [u8; A], y: [u8; B] }
struct Wrap<T, const N: usize = 2> { v: [T; N] }
const BASE: usize = 3usize
struct B<const N: usize = BASE + 1usize> { data: [u8; N] }
fn take(b: Buf) i64 {
    return size_of::<Buf>() as i64 + b.data[0] as i64
}
fn main() i64 {
    let a: Buf = Buf([0u8; 4usize])
    let b: Buf<8> = Buf::<8>([0u8; 8usize])
    let p: Pair<3> = Pair::<3>([1u8, 2u8, 3u8], [0u8; 6usize])
    let w: Wrap<i64> = Wrap::<i64>([1i64, 2i64])
    let c: B = B([0u8; 4usize])
    let d: B<BASE> = B::<BASE>([0u8; 3usize])
    if size_of::<Buf>() != 4usize { return 1i64 }
    if size_of::<Buf<8>>() != 8usize { return 2i64 }
    if size_of::<Pair<3>>() != 9usize { return 3i64 }
    if size_of::<Wrap<i64>>() != 16usize { return 4i64 }
    if size_of::<B>() != 4usize { return 5i64 }
    if size_of::<B<BASE>>() != 3usize { return 6i64 }
    if take(a) != 4i64 { return 7i64 }
    if b.data[7] != 0u8 || p.y[5] != 0u8 || w.v[1] != 2i64 || c.data[3] != 0u8 || d.data[2] != 0u8 {
        return 8i64
    }
    return 0i64
}
"#;
    let home = target_home("defaults");
    let src = source("defaults", "constgen_defaults.man", DEFAULT_SRC);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "const 泛型默认值程序应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "Buf$k4",
        "Buf$k8",
        "Pair$k3$k6",
        "Wrap$i64$k2",
        "B$k4",
        "B$k3",
    ] {
        assert!(mir.contains(inst), "MIR 应含默认值实例 {inst}：\n{mir}");
    }
}

/// GL-11a：const 泛型默认值负例——无默认值缺实参仍报 arity；bool 默认值/未知常量/默认值不尾部。
#[test]
fn const_generic_defaults_diagnostics() {
    prepare("defneg");
    let home = target_home("defneg");
    let cases: &[(&str, String, &str)] = &[
        (
            "def_none",
            "struct Buf<const N: usize> { data: [u8; N] }\nfn main() i64 {\n    let a: Buf = Buf([0u8; 1usize])\n    return 0i64\n}\n".to_string(),
            "需要 1 个泛型实参（0 类型 + 1 const），这里给了 0",
        ),
        (
            "def_bool",
            "struct B<const N: usize = (1 < 2)> { data: [u8; N] }\nfn main() i64 {\n    let b: B = B([0u8; 1usize])\n    return 0i64\n}\n".to_string(),
            "默认值需要 usize 常量，却得到布尔值",
        ),
        (
            "def_unknown",
            "struct B<const N: usize = NOPE> { data: [u8; N] }\nfn main() i64 {\n    let b: B = B([0u8; 1usize])\n    return 0i64\n}\n".to_string(),
            "默认值不是编译期常量（usize）：`NOPE` 不是 const 参数或顶层 `const` 名",
        ),
        (
            "def_nontrailing",
            "struct S<const N: usize = 4, const M: usize> { x: [u8; N], y: [u8; M] }\nfn main() i64 {\n    let s: S = S([0u8; 4usize], [0u8; 2usize])\n    return 0i64\n}\n".to_string(),
            "需要 2 个泛型实参（0 类型 + 2 const），这里给了 0",
        ),
    ];
    for (tag, text, needle) in cases {
        let src = source("defneg", &format!("{tag}.man"), text);
        let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH") && err.contains(needle),
            "[{tag}] 应报 E-TYPE-MISMATCH +「{needle}」：{err}"
        );
    }
}

/// GL-11a（2027-01-01）：const 泛型实参里的数组下标——`Buf<A[1]>`/`Buf<A[I]>`/嵌套 `NEST[1][0]`/
/// 字段后标 `H.arr[1]`/`PS[1].x[0]`/别名 `U[2]`/表达式/比较转 usize/默认值 `Dflt`/泛型函数 `A[I]`。
#[test]
fn const_generic_array_index_args_run() {
    const IDX_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
struct Buf<const N: usize> { data: [u8; N] }
struct Holder { arr: [usize; 2], k: usize }
struct Point { x: [usize; 2], y: usize }
const A: [usize; 3] = [2usize, 4usize, 6usize]
const I: usize = 2usize
const NEST: [[usize; 2]; 2] = [[1usize, 3usize], [5usize, 7usize]]
const REP: [usize; 4] = [3usize; 4]
const H: Holder = Holder([3usize, 6usize], 1usize)
const P: Point = Point([2usize, 4usize], 9usize)
const PS: [Point; 2] = [Point([1usize, 2usize], 0usize), Point([3usize, 4usize], 0usize)]
const U: [usize; 3] = A
struct Dflt<const N: usize = A[1]> { data: [u8; N] }
fn zeros<const N: usize>() [u8; N] {
    return [0u8; N]
}
fn take<const I: usize>() i64 {
    let a: Buf<A[I]> = Buf::<A[I]>([0u8; A[I]])
    return size_of::<Buf<A[I]>>() as i64 + a.data[0] as i64
}
fn main() i64 {
    let a: Buf<A[1]> = Buf::<A[1]>([0u8; 4usize])
    let b: Buf<A[I]> = Buf::<A[I]>([0u8; 6usize])
    let c: Buf<NEST[1][0]> = Buf::<NEST[1][0]>([0u8; 5usize])
    let d: Buf<REP[3]> = Buf::<REP[3]>([0u8; 3usize])
    let e: Buf<H.arr[1]> = Buf::<H.arr[1]>([0u8; 6usize])
    let f: Buf<P.x[0]> = Buf::<P.x[0]>([0u8; 2usize])
    let g: Buf<U[2]> = Buf::<U[2]>([0u8; 6usize])
    let h: Buf<PS[1].x[0]> = Buf::<PS[1].x[0]>([0u8; 3usize])
    let i: Buf<A[I - 1] + A[0]> = Buf::<A[I - 1] + A[0]>([0u8; 6usize])
    let j: Buf<A[(1 < 2) as usize]> = Buf::<A[(1 < 2) as usize]>([0u8; 4usize])
    let k: Dflt = Dflt([0u8; 4usize])
    let z: [u8; A[1]] = zeros::<A[1]>()
    if size_of::<Buf<A[1]>>() != 4usize { return 1i64 }
    if size_of::<Buf<A[I]>>() != 6usize { return 2i64 }
    if size_of::<Buf<NEST[1][0]>>() != 5usize { return 3i64 }
    if size_of::<Buf<REP[3]>>() != 3usize { return 4i64 }
    if size_of::<Buf<H.arr[1]>>() != 6usize { return 5i64 }
    if size_of::<Buf<P.x[0]>>() != 2usize { return 6i64 }
    if size_of::<Buf<U[2]>>() != 6usize { return 7i64 }
    if size_of::<Buf<PS[1].x[0]>>() != 3usize { return 8i64 }
    if size_of::<Buf<A[I - 1] + A[0]>>() != 6usize { return 9i64 }
    if size_of::<Buf<A[(1 < 2) as usize]>>() != 4usize { return 10i64 }
    if size_of::<Dflt>() != 4usize { return 11i64 }
    if take::<1>() != 4i64 { return 12i64 }
    if a.data[3] != 0u8 || b.data[5] != 0u8 || c.data[4] != 0u8 || d.data[2] != 0u8 { return 13i64 }
    if e.data[5] != 0u8 || f.data[1] != 0u8 || g.data[5] != 0u8 || h.data[2] != 0u8 { return 14i64 }
    if i.data[5] != 0u8 || j.data[3] != 0u8 || k.data[3] != 0u8 || z[3] != 0u8 { return 15i64 }
    return 0i64
}
"#;
    let home = target_home("arrindex");
    let src = source("arrindex", "constgen_arrindex.man", IDX_SRC);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "const 数组下标实参程序应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["Buf$k4", "Buf$k6", "Buf$k5", "Buf$k3", "Buf$k2", "Dflt$k4"] {
        assert!(
            mir.contains(inst),
            "MIR 应含 {inst}（数组下标实参求值/去重）：\n{mir}"
        );
    }
}

/// GL-11a：const 泛型实参里的数组下标负例——越界/常量越界/bool/负下标/非数组/别名环/元素环/`const fn` 初值/未知下标/参数越界。
#[test]
fn const_generic_array_index_args_diagnostics() {
    prepare("idxneg");
    let home = target_home("idxneg");
    const HEAD: &str = "struct Buf<const N: usize> { data: [u8; N] }\nconst A: [usize; 3] = [1usize, 2usize, 3usize]\n";
    let cases: &[(&str, String, &str)] = &[
        (
            "idx_oob",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<A[3]> = Buf::<A[3]>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "const 数组下标 3 越界（数组长度 3）",
        ),
        (
            "idx_const_oob",
            format!("{HEAD}const J: usize = 5usize\nfn main() i64 {{\n    let a: Buf<A[J]> = Buf::<A[J]>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "const 数组下标 5 越界（数组长度 3）",
        ),
        (
            "idx_bool",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<A[true]> = Buf::<A[true]>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "const 数组下标必须是整数常量（得到 bool）",
        ),
        (
            "idx_neg",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<A[-1]> = Buf::<A[-1]>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "const 表达式得到负数 `-1`",
        ),
        (
            "idx_non_array",
            format!("{HEAD}const X: usize = 4usize\nfn main() i64 {{\n    let a: Buf<X[0]> = Buf::<X[0]>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "const 数组下标的基必须是顶层 `const` 数组",
        ),
        (
            "idx_alias_cycle",
            "struct Buf<const N: usize> { data: [u8; N] }\nconst A: [usize; 2] = [1usize, 2usize]\nconst B: [usize; 2] = C\nconst C: [usize; 2] = B\nfn main() i64 {\n    let a: Buf<B[0]> = Buf::<B[0]>([0u8; 1usize])\n    return 0i64\n}\n".to_string(),
            "常量表达式嵌套过深/存在循环引用",
        ),
        (
            "idx_elem_cycle",
            "struct Buf<const N: usize> { data: [u8; N] }\nconst A: [usize; 2] = [A[0], 2usize]\nfn main() i64 {\n    let a: Buf<A[0]> = Buf::<A[0]>([0u8; 1usize])\n    return 0i64\n}\n".to_string(),
            "常量表达式嵌套过深/存在循环引用",
        ),
        (
            "idx_constfn_init",
            "struct Buf<const N: usize> { data: [u8; N] }\nfn make() [usize; 2] {\n    return [1usize, 2usize]\n}\nconst A: [usize; 2] = make()\nfn main() i64 {\n    let a: Buf<A[0]> = Buf::<A[0]>([0u8; 1usize])\n    return 0i64\n}\n".to_string(),
            "const 数组下标的基必须是顶层 `const` 数组",
        ),
        (
            "idx_unknown",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<A[NOPE]> = Buf::<A[NOPE]>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "`NOPE` 不是 const 参数或顶层 `const` 名",
        ),
        (
            "idx_param_oob",
            format!("{HEAD}fn f<const I: usize>() i64 {{\n    let a: Buf<A[I]> = Buf::<A[I]>([0u8; 1usize])\n    return 0i64\n}}\nfn main() i64 {{\n    return f::<3>()\n}}\n"),
            "const 数组下标 3 越界（数组长度 3）",
        ),
    ];
    for (tag, text, needle) in cases {
        let src = source("idxneg", &format!("{tag}.man"), text);
        let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH") && err.contains(needle),
            "[{tag}] 应报 E-TYPE-MISMATCH +「{needle}」：{err}"
        );
    }
}

/// GL-11a（2027-01-01）：`char` 常量进 const 泛型实参——`'A' as usize`/`const C: char` 转换、
/// 字符比较（`<`/`<=`/`>`/`>=`/`==`/`!=`）转 usize、`'Z' as usize` 常量、默认值含字符转换。
#[test]
fn const_generic_char_args_run() {
    const CHAR_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
struct Buf<const N: usize> { data: [u8; N] }
const C: char = 'A'
const Z: char = 'Z'
const B: bool = 'A' < 'B'
const E: bool = 'A' == 'A'
const NE: bool = 'A' != 'B'
const GE: bool = 'B' >= 'A'
const LE: bool = 'A' <= 'A'
const N: usize = 'Z' as usize
struct Dflt<const N: usize = 'B' as usize - 64> { data: [u8; N] }
struct DfltChar<const N: usize = ('A' as usize) - 64> { data: [u8; N] }
fn main() i64 {
    let a: Buf<'A' as usize - 60> = Buf::<'A' as usize - 60>([0u8; 5usize])
    let b: Buf<C as usize - 60> = Buf::<C as usize - 60>([0u8; 5usize])
    let c: Buf<B as usize> = Buf::<B as usize>([0u8; 1usize])
    let d: Buf<E as usize> = Buf::<E as usize>([0u8; 1usize])
    let e: Buf<NE as usize> = Buf::<NE as usize>([0u8; 1usize])
    let f: Buf<GE as usize> = Buf::<GE as usize>([0u8; 1usize])
    let g: Buf<LE as usize> = Buf::<LE as usize>([0u8; 1usize])
    let h: Buf<N - 85usize> = Buf::<N - 85usize>([0u8; 5usize])
    let i: Dflt = Dflt([0u8; 2usize])
    let j: DfltChar = DfltChar([0u8; 1usize])
    if size_of::<Buf<'A' as usize - 60>>() != 5usize { return 1i64 }
    if size_of::<Buf<C as usize - 60>>() != 5usize { return 2i64 }
    if size_of::<Buf<B as usize>>() != 1usize { return 3i64 }
    if size_of::<Buf<E as usize>>() != 1usize { return 4i64 }
    if size_of::<Buf<NE as usize>>() != 1usize { return 5i64 }
    if size_of::<Buf<GE as usize>>() != 1usize { return 6i64 }
    if size_of::<Buf<LE as usize>>() != 1usize { return 7i64 }
    if size_of::<Buf<N - 85usize>>() != 5usize { return 8i64 }
    if size_of::<Dflt>() != 2usize { return 9i64 }
    if size_of::<DfltChar>() != 1usize { return 10i64 }
    if a.data[4] != 0u8 || b.data[4] != 0u8 || h.data[4] != 0u8 { return 11i64 }
    if c.data[0] != 0u8 || d.data[0] != 0u8 || e.data[0] != 0u8 { return 12i64 }
    if f.data[0] != 0u8 || g.data[0] != 0u8 || i.data[1] != 0u8 || j.data[0] != 0u8 { return 13i64 }
    return 0i64
}
"#;
    let home = target_home("charargs");
    let src = source("charargs", "constgen_charargs.man", CHAR_SRC);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "字符常量 const 泛型实参程序应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["Buf$k5", "Buf$k1", "Dflt$k2", "DfltChar$k1"] {
        assert!(
            mir.contains(inst),
            "MIR 应含字符常量实参实例 {inst}：\n{mir}"
        );
    }
}

/// GL-11a：`char` 常量 const 泛型实参负例——裸字符/字符常量名/默认值裸字符/字符算术/字符与整数比较/字符下标。
#[test]
fn const_generic_char_args_diagnostics() {
    prepare("charneg");
    let home = target_home("charneg");
    const HEAD: &str = "struct Buf<const N: usize> { data: [u8; N] }\nconst C: char = 'A'\n";
    let cases: &[(&str, String, &str)] = &[
        (
            "char_bare",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<'A'> = Buf::<'A'>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "需要 usize 常量，却得到字符（可 `'A' as usize` 转换）",
        ),
        (
            "char_name",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<C> = Buf::<C>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "实参 `C` 是字符（可 `as usize` 转换）",
        ),
        (
            "char_default",
            "struct B<const N: usize = 'A'> { data: [u8; N] }\nfn main() i64 {\n    let b: B = B([0u8; 1usize])\n    return 0i64\n}\n".to_string(),
            "默认值需要 usize 常量，却得到字符（可 `'A' as usize` 转换）",
        ),
        (
            "char_arith",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<('A' + 1) as usize> = Buf::<('A' + 1) as usize>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "const 表达式算术/位运算需要整数操作数（得到字符）",
        ),
        (
            "char_int_cmp",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<('A' < 1) as usize> = Buf::<('A' < 1) as usize>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "const 表达式大小比较需要同为整数或同为字符（得到混用）",
        ),
        (
            "char_index",
            "struct Buf<const N: usize> { data: [u8; N] }\nconst A: [usize; 2] = [1usize, 2usize]\nfn main() i64 {\n    let a: Buf<A['A']> = Buf::<A['A']>([0u8; 1usize])\n    return 0i64\n}\n".to_string(),
            "const 数组下标必须是整数常量（得到字符）",
        ),
    ];
    for (tag, text, needle) in cases {
        let src = source("charneg", &format!("{tag}.man"), text);
        let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH") && err.contains(needle),
            "[{tag}] 应报 E-TYPE-MISMATCH +「{needle}」：{err}"
        );
    }
}

/// GL-11a（2027-01-01）：const 泛型实参里的浮点常量——`3.7 as usize`/`const F: f64 = 1.5 + 2.5`/算术/`%`/
/// 整数↔浮点 `as`/f32 声明宽度提示（`const F32X: f32 = 2.9`/`F32ROUND: f32 = 0.1`）/浮点比较与 NaN·inf 语义/
/// 默认值含浮点转换；`F32V` 用显式 f32 后缀算术。
#[test]
fn const_generic_float_args_run() {
    const FLOAT_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
struct Buf<const N: usize> { data: [u8; N] }
const F: f64 = 1.5 + 2.5
const F32V: f32 = 0.1f32 + 0.2f32
const FOK: f32 = 1.5
const F32X: f32 = 2.9
const F32ROUND: f32 = 0.1
const N7: usize = (F32V * 10.0f32) as usize
const N8: usize = (9.9 as f32) as usize
const N9: usize = (F32ROUND * 10.0f32) as usize
const B1: bool = 1.5 < 2.5
const B2: bool = (0.0 / 0.0) != (0.0 / 0.0)
const B3: bool = 1.0 / 0.0 > 100.0
const B4: bool = 2.5 <= 2.5
struct Dflt<const N: usize = (3.7 as usize) - 1> { data: [u8; N] }
struct DfltF<const N: usize = F as usize> { data: [u8; N] }
fn main() i64 {
    let a: Buf<3.7 as usize> = Buf::<3.7 as usize>([0u8; 3usize])
    let b: Buf<F as usize> = Buf::<F as usize>([0u8; 4usize])
    let c: Buf<(2.5 * 4.0) as usize> = Buf::<(2.5 * 4.0) as usize>([0u8; 10usize])
    let d: Buf<F32X as usize> = Buf::<F32X as usize>([0u8; 2usize])
    let e: Buf<FOK as usize> = Buf::<FOK as usize>([0u8; 1usize])
    let f: Buf<(F32V * 10.0f32) as usize> = Buf::<(F32V * 10.0f32) as usize>([0u8; 3usize])
    let g: Buf<N9> = Buf::<N9>([0u8; 1usize])
    let h: Buf<N7> = Buf::<N7>([0u8; 3usize])
    let i: Buf<N8> = Buf::<N8>([0u8; 9usize])
    let j: Buf<(10.5 / 2.0) as usize> = Buf::<(10.5 / 2.0) as usize>([0u8; 5usize])
    let k: Buf<(2 as f64) as usize> = Buf::<(2 as f64) as usize>([0u8; 2usize])
    let l: Buf<((3.7 as usize) - 1)> = Buf::<((3.7 as usize) - 1)>([0u8; 2usize])
    let m: Buf<B1 as usize> = Buf::<B1 as usize>([0u8; 1usize])
    let n: Buf<B2 as usize> = Buf::<B2 as usize>([0u8; 1usize])
    let o: Buf<B3 as usize> = Buf::<B3 as usize>([0u8; 1usize])
    let p: Buf<B4 as usize> = Buf::<B4 as usize>([0u8; 1usize])
    let q: Dflt = Dflt([0u8; 2usize])
    let r: DfltF = DfltF([0u8; 4usize])
    if size_of::<Buf<3.7 as usize>>() != 3usize { return 1i64 }
    if size_of::<Buf<F as usize>>() != 4usize { return 2i64 }
    if size_of::<Buf<(2.5 * 4.0) as usize>>() != 10usize { return 3i64 }
    if size_of::<Buf<F32X as usize>>() != 2usize { return 4i64 }
    if size_of::<Buf<FOK as usize>>() != 1usize { return 5i64 }
    if size_of::<Buf<(F32V * 10.0f32) as usize>>() != 3usize { return 6i64 }
    if size_of::<Buf<N9>>() != 1usize || size_of::<Buf<N7>>() != 3usize { return 7i64 }
    if size_of::<Buf<N8>>() != 9usize || size_of::<Buf<(10.5 / 2.0) as usize>>() != 5usize { return 8i64 }
    if size_of::<Buf<(2 as f64) as usize>>() != 2usize { return 9i64 }
    if size_of::<Buf<((3.7 as usize) - 1)>>() != 2usize { return 10i64 }
    if size_of::<Buf<B1 as usize>>() != 1usize || size_of::<Buf<B2 as usize>>() != 1usize { return 11i64 }
    if size_of::<Buf<B3 as usize>>() != 1usize || size_of::<Buf<B4 as usize>>() != 1usize { return 12i64 }
    if size_of::<Dflt>() != 2usize || size_of::<DfltF>() != 4usize { return 13i64 }
    if a.data[2] != 0u8 || b.data[3] != 0u8 || c.data[9] != 0u8 || j.data[4] != 0u8 { return 14i64 }
    if q.data[1] != 0u8 || r.data[3] != 0u8 { return 15i64 }
    return 0i64
}
"#;
    let home = target_home("floatargs");
    let src = source("floatargs", "constgen_floatargs.man", FLOAT_SRC);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "浮点常量 const 泛型实参程序应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "Buf$k3", "Buf$k4", "Buf$k10", "Buf$k2", "Buf$k1", "Buf$k9", "Buf$k5", "Dflt$k2",
        "DfltF$k4",
    ] {
        assert!(
            mir.contains(inst),
            "MIR 应含浮点常量实参实例 {inst}：\n{mir}"
        );
    }
}

/// GL-11a：const 泛型浮点实参负例——裸浮点/浮点常量名/默认值裸浮点/NaN·无穷/负值/越界转换/
/// 整数与浮点混用/宽度不一致（运算与比较）/bool→浮点/浮点位运算。
#[test]
fn const_generic_float_args_diagnostics() {
    prepare("floatneg");
    let home = target_home("floatneg");
    const HEAD: &str = "struct Buf<const N: usize> { data: [u8; N] }\nconst F: f64 = 1.5\n";
    let cases: &[(&str, String, &str)] = &[
        (
            "float_bare",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<3.7> = Buf::<3.7>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "需要 usize 常量，却得到浮点数（可 `as usize` 转换）",
        ),
        (
            "float_name",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<F> = Buf::<F>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "实参 `F` 是浮点数（可 `as usize` 转换）",
        ),
        (
            "float_default",
            "struct B<const N: usize = 3.7> { data: [u8; N] }\nfn main() i64 {\n    let b: B = B([0u8; 1usize])\n    return 0i64\n}\n".to_string(),
            "默认值需要 usize 常量，却得到浮点数（可 `as usize` 转换）",
        ),
        (
            "float_nan",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<(0.0 / 0.0) as usize> = Buf::<(0.0 / 0.0) as usize>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "常量转换：NaN/无穷大不能转成整数",
        ),
        (
            "float_inf",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<(1.0 / 0.0) as usize> = Buf::<(1.0 / 0.0) as usize>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "常量转换：NaN/无穷大不能转成整数",
        ),
        (
            "float_neg",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<(-1.0) as usize> = Buf::<(-1.0) as usize>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "常量转换越界（浮点→无符号整数为负）",
        ),
        (
            "float_u8_oob",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<(300.0) as u8 as usize> = Buf::<(300.0) as u8 as usize>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "常量转换越界（浮点→无符号整数）",
        ),
        (
            "float_mixed_int",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<(1 + 1.5) as usize> = Buf::<(1 + 1.5) as usize>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "整数与浮点不能直接混用（需要显式 `as` 转换）",
        ),
        (
            "float_mixed_widths",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<(1.5f64 + 2.5f32) as usize> = Buf::<(1.5f64 + 2.5f32) as usize>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "const 表达式浮点运算两侧宽度不一致（需要显式 `as` 转换）",
        ),
        (
            "float_cmp_widths",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<(1.5f64 < 2.5f32) as usize> = Buf::<(1.5f64 < 2.5f32) as usize>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "const 表达式比较两侧浮点宽度不一致（需要显式 `as` 转换）",
        ),
        (
            "float_bool_cast",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<((true as f64) as usize)> = Buf::<((true as f64) as usize)>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "const 泛型表达式的 `as` 不支持 bool→浮点",
        ),
        (
            "float_bitand",
            format!("{HEAD}fn main() i64 {{\n    let a: Buf<((1.5f64) & 1.0f64) as usize> = Buf::<((1.5f64) & 1.0f64) as usize>([0u8; 1usize])\n    return 0i64\n}}\n"),
            "const 表达式浮点只支持 `+ - * / %`",
        ),
    ];
    for (tag, text, needle) in cases {
        let src = source("floatneg", &format!("{tag}.man"), text);
        let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH") && err.contains(needle),
            "[{tag}] 应报 E-TYPE-MISMATCH +「{needle}」：{err}"
        );
    }
}

/// GL-11a（2027-01-01）：`bool` const 参数（`const B: bool`；OQ-U-06 v1 由 `usize` 扩到 `usize`/`bool`）——
/// `Flag<true>`/`Flag<false>` 类型身份（MIR `Flag$ktrue`/`Flag$kfalse`）、`impl<const B: bool>` 方法里
/// `return B`/`if B`、泛型函数 `pick::<true>()`/`pick::<ON>()`/`pick::<(N > 2)>()` 与 `&&`/`||`、
/// `Has<const B: bool>` 的数组长度 `[u8; B as usize]`（`size_of` 1/0，`size_has` 泛型实例）、
/// 默认值 `= true` 与引用前面 `N` 的 `= (N > 0)`、泛型 enum `Mode::<true>::On`/`Mode::<false>::Off` + match 模式。
#[test]
fn const_generic_bool_param_run() {
    const BOOL_SRC: &str = r#"#[panic_handler]
fn on_panic() ! { loop { } }

const ON: bool = true
const N: usize = 3
struct Flag<const B: bool> { v: i64 }
impl<const B: bool> Flag<B> {
    fn value(&self) i64 { return self.v }
    fn enabled(&self) bool { return B }
}
fn pick<const B: bool>() i64 {
    if B { return 10i64 }
    return 20i64
}
fn both<const A: bool, const B: bool>() i64 {
    if A && B { return 1i64 }
    if A || B { return 2i64 }
    return 3i64
}
struct Has<const B: bool> { data: [u8; B as usize] }
struct Def<const B: bool = true> { x: i64 }
struct Mix<const N: usize, const B: bool = (N > 0)> { data: [u8; N] }
enum Mode<const B: bool> { On([u8; 4]), Off([u8; 2]) }
fn size_has<const B: bool>() i64 { return size_of::<Has<B>>() as i64 }
fn main() i64 {
    let f: Flag<true> = Flag::<true>(1i64)
    let g: Flag<false> = Flag::<false>(2i64)
    if f.value() != 1i64 { return 11i64 }
    if g.value() != 2i64 { return 12i64 }
    if !f.enabled() { return 13i64 }
    if g.enabled() { return 14i64 }
    if pick::<true>() != 10i64 { return 15i64 }
    if pick::<false>() != 20i64 { return 16i64 }
    if pick::<ON>() != 10i64 { return 17i64 }
    if pick::<(N > 2)>() != 10i64 { return 18i64 }
    if both::<true, false>() != 2i64 { return 19i64 }
    if both::<false, false>() != 3i64 { return 20i64 }
    let h1: Has<true> = Has::<true>([0u8; 1usize])
    let h0: Has<false> = Has::<false>([0u8; 0usize])
    if size_of::<Has<true>>() != 1usize { return 21i64 }
    if size_of::<Has<false>>() != 0usize { return 22i64 }
    if size_has::<true>() != 1i64 { return 23i64 }
    if size_has::<false>() != 0i64 { return 24i64 }
    let d: Def = Def(5i64)
    let d2: Def<false> = Def::<false>(6i64)
    if d.x != 5i64 || d2.x != 6i64 { return 25i64 }
    let m: Mix<2> = Mix::<2>([0u8; 2usize])
    let m2: Mix<0, true> = Mix::<0, true>([0u8; 0usize])
    if size_of::<Mix<2>>() != 2usize || size_of::<Mix<0>>() != 0usize { return 26i64 }
    let e: Mode<true> = Mode::<true>::On([1u8, 2u8, 3u8, 4u8])
    let o: Mode<false> = Mode::<false>::Off([7u8, 8u8])
    let ev: i64 = match e {
        Mode::<true>::On(a) => a[0] as i64,
        Mode::<true>::Off(_) => -1i64,
    }
    let ov: i64 = match o {
        Mode::<false>::Off(a) => a[1] as i64,
        Mode::<false>::On(_) => -1i64,
    }
    if ev != 1i64 { return 27i64 }
    if ov != 8i64 { return 28i64 }
    let _ = h1
    let _ = h0
    let _ = d
    let _ = d2
    let _ = m
    let _ = m2
    return 0i64
}"#;
    let home = target_home("boolparam");
    let src = source("boolparam", "constgen_bool.man", BOOL_SRC);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "bool const 参数程序应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "Flag$ktrue",
        "Flag$kfalse",
        "inherent_Flag$ktrue_value",
        "inherent_Flag$kfalse_enabled",
        "pick$ktrue",
        "pick$kfalse",
        "both$ktrue$kfalse",
        "Has$ktrue",
        "Has$kfalse",
        "size_has$ktrue",
        "size_has$kfalse",
        "Def$ktrue",
        "Def$kfalse",
        "Mix$k2$ktrue",
        "Mix$k0$ktrue",
        "Mode$ktrue",
        "Mode$kfalse",
    ] {
        assert!(
            mir.contains(inst),
            "MIR 应含 bool const 实例 {inst}：
{mir}"
        );
    }
}

/// GL-11a：`bool` const 参数负例——`usize` 参数收 bool、`bool` 参数收整数/字符/浮点（表达式与单名）、
/// bool 默认值类型不符/未知常量、arity 缺 bool 实参、默认值 `(N > 0)` 的类型身份（`Mix<0>`=false）、
/// 其它 const 参数类型仍 `E-UNSUPPORTED`。
#[test]
fn const_generic_bool_param_diagnostics() {
    let home = target_home("boolneg");
    const HEAD: &str = "#[panic_handler]
fn on_panic() ! { loop { } }
";
    let cases: [(&str, String, &str); 14] = [
        (
            "usize_got_bool",
            format!(
                "{HEAD}struct Buf<const N: usize> {{ data: [u8; N] }}
fn main() i64 {{ let a: Buf<true> = Buf::<true>([0u8; 0usize])
 return 0i64 }}
"
            ),
            "需要 usize 常量，却得到布尔值",
        ),
        (
            "usize_got_bool_name",
            format!(
                "{HEAD}const B: bool = true
struct Buf<const N: usize> {{ data: [u8; N] }}
fn main() i64 {{ let a: Buf<B> = Buf::<B>([0u8; 0usize])
 return 0i64 }}
"
            ),
            "实参 `B` 是布尔值",
        ),
        (
            "bool_got_int",
            format!(
                "{HEAD}struct Flag<const B: bool> {{ v: i64 }}
fn main() i64 {{ let f: Flag<1> = Flag::<1>(1i64)
 return 0i64 }}
"
            ),
            "需要 bool 常量，却得到整数",
        ),
        (
            "bool_got_int_name",
            format!(
                "{HEAD}const N: usize = 2
struct Flag<const B: bool> {{ v: i64 }}
fn main() i64 {{ let f: Flag<N> = Flag::<N>(1i64)
 return 0i64 }}
"
            ),
            "实参 `N` 是整数",
        ),
        (
            "bool_got_char",
            format!(
                "{HEAD}struct Flag<const B: bool> {{ v: i64 }}
fn main() i64 {{ let f: Flag<'A'> = Flag::<'A'>(1i64)
 return 0i64 }}
"
            ),
            "需要 bool 常量，却得到字符",
        ),
        (
            "bool_got_float",
            format!(
                "{HEAD}struct Flag<const B: bool> {{ v: i64 }}
fn main() i64 {{ let f: Flag<1.5> = Flag::<1.5>(1i64)
 return 0i64 }}
"
            ),
            "需要 bool 常量，却得到浮点数",
        ),
        (
            "bool_default_int",
            format!(
                "{HEAD}struct Def<const B: bool = 1> {{ x: i64 }}
fn main() i64 {{ let d: Def = Def(1i64)
 return 0i64 }}
"
            ),
            "的默认值需要 bool 常量，却得到整数",
        ),
        (
            "bool_default_char",
            format!(
                "{HEAD}struct Def<const B: bool = 'A'> {{ x: i64 }}
fn main() i64 {{ let d: Def = Def(1i64)
 return 0i64 }}
"
            ),
            "的默认值需要 bool 常量，却得到字符",
        ),
        (
            "bool_default_float",
            format!(
                "{HEAD}struct Def<const B: bool = 1.5> {{ x: i64 }}
fn main() i64 {{ let d: Def = Def(1i64)
 return 0i64 }}
"
            ),
            "的默认值需要 bool 常量，却得到浮点数",
        ),
        (
            "bool_default_unknown",
            format!(
                "{HEAD}struct Def<const B: bool = NOPE> {{ x: i64 }}
fn main() i64 {{ let d: Def = Def(1i64)
 return 0i64 }}
"
            ),
            "的默认值不是编译期常量（bool）：`NOPE` 不是 const 参数或顶层 `const` 名",
        ),
        (
            "bool_fn_got_int",
            format!(
                "{HEAD}fn pick<const B: bool>() i64 {{ return 0i64 }}
fn main() i64 {{ return pick::<1>() }}
"
            ),
            "需要 bool 常量，却得到整数",
        ),
        (
            "bool_arity_missing",
            format!(
                "{HEAD}struct Mix<const N: usize, const B: bool> {{ data: [u8; N] }}
fn main() i64 {{ let m: Mix<2> = Mix::<2>([0u8; 2usize])
 return 0i64 }}
"
            ),
            "需要 2 个泛型实参（0 类型 + 2 const）",
        ),
        (
            "default_bool_false_identity",
            format!(
                "{HEAD}struct Mix<const N: usize, const B: bool = (N > 0)> {{ data: [u8; N] }}
fn main() i64 {{ let z: Mix<0, true> = Mix::<0>([0u8; 0usize])
 return 0i64 }}
"
            ),
            "Mix$k0$ktrue",
        ),
        (
            "bool_param_array_len_ok_but_default_true_mismatch",
            format!(
                "{HEAD}struct Mix<const N: usize, const B: bool = (N > 0)> {{ data: [u8; N] }}
fn main() i64 {{ let z: Mix<2, false> = Mix::<2>([0u8; 2usize])
 return 0i64 }}
"
            ),
            "Mix$k2$kfalse",
        ),
    ];
    for (tag, text, needle) in cases {
        let src = source("boolneg", &format!("{tag}.man"), &text);
        let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH") && err.contains(needle),
            "[{tag}] 应报 E-TYPE-MISMATCH +「{needle}」：{err}"
        );
    }
    // 其它 const 参数类型仍 E-UNSUPPORTED（i128/u128），提示支持的类型。
    for (tag, ty) in [("i128", "i128"), ("u128", "u128")] {
        let text = format!(
            "{HEAD}struct S<const C: {ty}> {{ x: i64 }}
fn main() i64 {{ return 0i64 }}
"
        );
        let src = source("boolneg", &format!("other_{tag}.man"), &text);
        let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains("E-UNSUPPORTED")
                && err.contains(
                    "只支持 `usize`/`isize`/`u8`/`u16`/`u32`/`u64`/`i8`/`i16`/`i32`/`i64`/`f32`/`f64`/`bool`/`char`"
                ),
            "[{tag}] 应报 E-UNSUPPORTED + 支持类型列表：{err}"
        );
    }
}

/// GL-11a（2027-01-01）：`char` const 参数（`const C: char`；OQ-U-06 v1 再扩到 `usize`/`bool`/`char`）——
/// `Tag<'A'>`/`Tag<'B'>` 类型身份（MIR `Tag$kc65`/`Tag$kc66`）、`impl<const C: char>` 里 `C as i64`/`C == 'A'`、
/// 泛型函数 `letter::<'A'>()`/`letter::<A>()`/`letter::<'C'>()`、char 默认值 `= 'Z'` 与引用前面 char 参数的
/// `nextc<C, D = C>`、bool 默认值引用 char 参数 `MixB<C, B = (C == 'A')>`、`Has<const C: char>` 的
/// `[u8; C as usize]` 长度（`'A'`=65、`'C'`=67）、泛型 enum `Sym::<'A'>::Lit` + match 模式。
#[test]
fn const_generic_char_param_run() {
    const CHAR_SRC: &str = r#"#[panic_handler]
fn on_panic() ! { loop { } }

const A: char = 'A'
struct Tag<const C: char> { v: i64 }
impl<const C: char> Tag<C> {
    fn code(&self) i64 { return C as i64 }
    fn is_a(&self) bool { return C == 'A' }
}
fn letter<const C: char>() i64 { return C as i64 }
fn nextc<const C: char, const D: char = C>() char { return D }
struct Has<const C: char> { bytes: [u8; C as usize] }
struct Def<const C: char = 'Z'> { x: i64 }
struct MixB<const C: char, const B: bool = (C == 'A')> { v: i64 }
enum Sym<const C: char> { Lit([u8; 1]), None }
fn main() i64 {
    let g: Tag<'A'> = Tag::<'A'>(1i64)
    let h: Tag<'B'> = Tag::<'B'>(2i64)
    if g.code() != 65i64 { return 11i64 }
    if h.code() != 66i64 { return 12i64 }
    if !g.is_a() { return 13i64 }
    if h.is_a() { return 14i64 }
    if letter::<'A'>() != 65i64 { return 15i64 }
    if letter::<A>() != 65i64 { return 16i64 }
    if letter::<'C'>() != 67i64 { return 17i64 }
    let d: Def = Def(5i64)
    let d2: Def<'Y'> = Def::<'Y'>(6i64)
    if d.x != 5i64 || d2.x != 6i64 { return 18i64 }
    let mb: MixB<'A'> = MixB::<'A'>(7i64)
    if mb.v != 7i64 { return 19i64 }
    let nb: MixB<'Z', false> = MixB::<'Z', false>(8i64)
    let has: Has<'C'> = Has::<'C'>([0u8; 67usize])
    if size_of::<Has<'C'>>() != 67usize { return 20i64 }
    if size_of::<Has<'A'>>() != 65usize { return 21i64 }
    let nc: char = nextc::<'B'>()
    if nc != 'B' { return 22i64 }
    let nc2: char = nextc::<'A', 'Z'>()
    if nc2 != 'Z' { return 23i64 }
    let e: Sym<'A'> = Sym::<'A'>::Lit([9u8])
    let val: i64 = match e {
        Sym::<'A'>::Lit(a) => a[0] as i64,
        Sym::<'A'>::None => -1i64,
    }
    if val != 9i64 { return 24i64 }
    let _ = mb
    let _ = nb
    let _ = has
    return 0i64
}"#;
    let home = target_home("charparam");
    let src = source("charparam", "constgen_char_param.man", CHAR_SRC);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &[], &["--run", sp]);
    assert_eq!(c, Some(0), "char const 参数程序应 exit 0：{out}{err}");
    let (c, mir, err) = run_env(&home, &[], &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "Tag$kc65",
        "Tag$kc66",
        "letter$kc65",
        "letter$kc67",
        "Has$kc67",
        "Def$kc89",
        "Def$kc90",
        "MixB$kc65$ktrue",
        "MixB$kc90$kfalse",
        "nextc$kc65$kc90",
        "nextc$kc66$kc66",
        "Sym$kc65",
    ] {
        assert!(
            mir.contains(inst),
            "MIR 应含 char const 实例 {inst}：
{mir}"
        );
    }
}

/// GL-11a：`char` const 参数负例——char 参数收整数/布尔/浮点（表达式与单名）、char 默认值类型不符/未知常量、
/// bool 参数收字符、usize 参数收字符（旧文案）、缺 char 实参 arity、默认值 `'A'` 与显式 `'B'` 类型身份不符、
/// 其它 const 参数类型（`u8`）仍 `E-UNSUPPORTED`。
#[test]
fn const_generic_char_param_diagnostics() {
    let home = target_home("charparam_neg");
    const HEAD: &str = "#[panic_handler]
fn on_panic() ! { loop { } }
";
    let cases: [(&str, String, &str); 12] = [
        (
            "char_got_int",
            format!(
                "{HEAD}struct Tag<const C: char> {{ v: i64 }}
fn main() i64 {{ let t: Tag<1> = Tag::<1>(1i64)
 let _ = t
 return 0i64 }}
"
            ),
            "需要 char 常量，却得到整数",
        ),
        (
            "char_got_int_name",
            format!(
                "{HEAD}const N: usize = 2
struct Tag<const C: char> {{ v: i64 }}
fn main() i64 {{ let t: Tag<N> = Tag::<N>(1i64)
 let _ = t
 return 0i64 }}
"
            ),
            "实参 `N` 是整数",
        ),
        (
            "char_got_bool",
            format!(
                "{HEAD}struct Tag<const C: char> {{ v: i64 }}
fn main() i64 {{ let t: Tag<true> = Tag::<true>(1i64)
 let _ = t
 return 0i64 }}
"
            ),
            "需要 char 常量，却得到布尔值",
        ),
        (
            "char_got_float",
            format!(
                "{HEAD}struct Tag<const C: char> {{ v: i64 }}
fn main() i64 {{ let t: Tag<1.5> = Tag::<1.5>(1i64)
 let _ = t
 return 0i64 }}
"
            ),
            "需要 char 常量，却得到浮点数",
        ),
        (
            "char_default_int",
            format!(
                "{HEAD}struct Def<const C: char = 1> {{ x: i64 }}
fn main() i64 {{ let d: Def = Def(1i64)
 let _ = d
 return 0i64 }}
"
            ),
            "的默认值需要 char 常量，却得到整数",
        ),
        (
            "char_default_bool",
            format!(
                "{HEAD}struct Def<const C: char = true> {{ x: i64 }}
fn main() i64 {{ let d: Def = Def(1i64)
 let _ = d
 return 0i64 }}
"
            ),
            "的默认值需要 char 常量，却得到布尔值",
        ),
        (
            "char_default_float",
            format!(
                "{HEAD}struct Def<const C: char = 1.5> {{ x: i64 }}
fn main() i64 {{ let d: Def = Def(1i64)
 let _ = d
 return 0i64 }}
"
            ),
            "的默认值需要 char 常量，却得到浮点数",
        ),
        (
            "char_default_unknown",
            format!(
                "{HEAD}struct Def<const C: char = NOPE> {{ x: i64 }}
fn main() i64 {{ let d: Def = Def(1i64)
 let _ = d
 return 0i64 }}
"
            ),
            "的默认值不是编译期常量（char）：`NOPE` 不是 const 参数或顶层 `const` 名",
        ),
        (
            "bool_param_got_char",
            format!(
                "{HEAD}struct F<const B: bool> {{ v: i64 }}
fn main() i64 {{ let f: F<'A'> = F::<'A'>(1i64)
 let _ = f
 return 0i64 }}
"
            ),
            "需要 bool 常量，却得到字符",
        ),
        (
            "usize_param_got_char",
            format!(
                "{HEAD}struct Buf<const N: usize> {{ data: [u8; N] }}
fn main() i64 {{ let b: Buf<'A'> = Buf::<'A'>([0u8; 65usize])
 let _ = b
 return 0i64 }}
"
            ),
            "需要 usize 常量，却得到字符（可 `'A' as usize` 转换）",
        ),
        (
            "char_arity_missing",
            format!(
                "{HEAD}struct MixC<const C: char, const B: bool> {{ v: i64 }}
fn main() i64 {{ let m: MixC<'A'> = MixC::<'A'>(1i64)
 let _ = m
 return 0i64 }}
"
            ),
            "需要 2 个泛型实参（0 类型 + 2 const）",
        ),
        (
            "char_identity_default",
            format!(
                "{HEAD}struct Def<const C: char = 'A'> {{ x: i64 }}
fn main() i64 {{ let d: Def<'B'> = Def::<'A'>(1i64)
 let _ = d
 return 0i64 }}
"
            ),
            "Def$kc66",
        ),
    ];
    for (tag, text, needle) in cases {
        let src = source("charparam_neg", &format!("{tag}.man"), &text);
        let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH") && err.contains(needle),
            "[{tag}] 应报 E-TYPE-MISMATCH +「{needle}」：{err}"
        );
    }
    // 其它 const 参数类型仍 E-UNSUPPORTED（`i128`），提示支持的类型。
    let text = format!(
        "{HEAD}struct S<const U: i128> {{ x: i64 }}
fn main() i64 {{ return 0i64 }}
"
    );
    let src = source("charparam_neg", "other_i128.man", &text);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "i128 const 参数应被拒：{err}");
    assert!(
        err.contains("E-UNSUPPORTED")
            && err.contains(
                "只支持 `usize`/`isize`/`u8`/`u16`/`u32`/`u64`/`i8`/`i16`/`i32`/`i64`/`f32`/`f64`/`bool`/`char`"
            ),
        "应报 E-UNSUPPORTED + 支持类型列表：{err}"
    );
}
