//! OQ-U-06（GL-11a）：const 泛型 `const N: usize`——单态化/去重/预算/mangling/类型身份。
//!
//! v1 范围：`Buffer<const N: usize> { data: [u8; N] }`、固定大小数组/缓冲区、const 参数出现在
//! 泛型 struct/enum/fn/impl；const 实参 = 整数 / 顶层 `const` 名 / 当前 `N` / `+ - * / %` 表达式。
//! 边界：只支持 `usize`；不支持 const 表达式中的类型转换/比较/位运算；非 const 实参明确报错。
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
        &[r#"struct S<const N: i64> {
    x: i64,
}"#],
        r#"    return 0i64"#,
    );
    let src = source("neg", "constgen_non_usize.man", &text);
    let (c, _, err) = run_env(&home, &[], &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "非 usize const 参数应被拒：{err}");
    assert!(err.contains("E-UNSUPPORTED"), "应为 E-UNSUPPORTED：{err}");
    assert!(err.contains("只支持 `usize`"), "应说明只支持 usize：{err}");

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
