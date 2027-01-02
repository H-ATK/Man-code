//! GL-11b（阶段 10）补强：内核/驱动风格借用回归（NLL / GAP-29）。
//!
//! 覆盖：寄存器风格结构体的字段拆分与 `&mut` 字段重借用、方法调用前的 NLL 释放、
//! DMA 风格 `&mut [u8]`/`&[u8]` 缓冲区（循环写、共享视图传参、最后使用后写回数组）、
//! 循环内动态下标元素重借用（`&mut xs[i]` 最后使用后读 `xs[i]`）、聚合内引用传播
//! （`struct WR { p: &mut i64 }` 使用后写原变量）。
//!
//! 仍缺（如实，不声称 NLL 全精度）：函数返回借用/视图传播（v1 显式 `E-BORROW-ESCAPE`，
//! 无生命周期）、Index/Deref 精确路径（数组/Vec 下标按整容器借用的保守规则仍保留）、
//! 真实内核/硬件跑测（GL-11d）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-nll-kernel-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-nll-kernel-home-{tag}"));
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

/// 正向：内核/驱动风格的借用模式在 NLL 下应通过检查并运行得到正确结果。
#[test]
fn kernel_style_borrow_patterns_run() {
    let src = source(
        "kernel_positive.man",
        r#"#[panic_handler]
fn on_panic() ! { loop { } }

struct Regs {
    ctrl: u32,
    status: u32,
    data: [u32; 4]
}

impl Regs {
    fn set_ctrl(&mut self, v: u32) u32 {
        self.ctrl = v
        return self.ctrl
    }
}

fn dma_fill(buf: &mut [u8], n: usize) {
    let mut i = 0usize
    while i < n {
        buf[i] = (i as u8) + 1u8
        i += 1usize
    }
}

fn dma_sum(buf: &[u8], n: usize) i64 {
    let mut t = 0i64
    let mut i = 0usize
    while i < n {
        t = t + (buf[i] as i64)
        i += 1usize
    }
    return t
}

struct WR {
    p: &mut i64
}

fn main() i64 {
    // 1. 寄存器字段拆分：`&mut r.ctrl` 活跃时写另一字段 `r.status`，然后经引用写回。
    let mut r = Regs(0u32, 0u32, [0u32, 0u32, 0u32, 0u32])
    let c = &mut r.ctrl
    r.status = 7u32
    *c = 3u32
    if r.status != 7u32 || r.ctrl != 3u32 { return 1i64 }

    // 2. `&mut r.status` 存活时读另一字段 `r.ctrl`；随后 NLL 释放并调 `&mut self` 方法。
    let s = &mut r.status
    *s = r.ctrl + 1u32
    let v = r.set_ctrl(9u32)
    if v != 9u32 || r.status != 4u32 { return 2i64 }

    // 3. DMA 风格缓冲区：`&mut [u8]` 循环写 → `&[u8]` 视图传参求 sum → 视图最后使用后写回数组。
    let mut buf: [u8; 8] = [0u8; 8]
    let sl: &mut [u8] = (&mut buf) as &mut [u8]
    dma_fill(sl, 8usize)
    let rs = buf[0..8]
    let t = dma_sum(rs, 8usize)
    buf[0] = 99u8
    if t != 36i64 || buf[0] != 99u8 { return 3i64 }

    // 4. 循环内动态下标元素重借用：`&mut xs[i]` 最后使用后，同轮读回 `xs[i]`（NLL + 元素级）。
    let mut xs = [5i64, 6i64, 7i64]
    let mut chk_total = 0i64
    let mut i = 0usize
    while i < 3usize {
        let rr = &mut xs[i]
        *rr = *rr + 10i64
        let chk: i64 = xs[i]
        chk_total = chk_total + chk
        i += 1usize
    }
    if xs[0] != 15i64 || xs[1] != 16i64 || xs[2] != 17i64 { return 4i64 }
    if chk_total != 48i64 { return 5i64 }

    // 5. 聚合内引用传播：`WR { p: &mut x }` 经 `*w.p` 使用后写原变量 `x`。
    let mut x: i64 = 1i64
    let w = WR(&mut x)
    *w.p = 5i64
    let y: i64 = x
    x = 6i64
    if y != 5i64 || x != 6i64 { return 6i64 }

    return 0i64
}
"#,
    );
    let (exit, out, err) = run_in(&target_home("pos"), &["--run", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "内核/驱动风格借用正例应运行通过：{out}{err}");
}

/// 负向：内核/驱动风格下借用仍活跃时的冲突照旧拒绝（同字段写、动态下标读、共享视图写）。
#[test]
fn kernel_style_borrow_violations_are_rejected() {
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "kernel_same_field_write.man",
            "struct Regs {\n    ctrl: u32,\n    status: u32\n}\nfn main() i64 {\n    let mut r = Regs(0u32, 0u32)\n    let c = &mut r.ctrl\n    r.ctrl = 3u32\n    *c = 4u32\n    return 0i64\n}\n",
            "无法写入 `r.ctrl`",
        ),
        (
            "kernel_dynamic_index_read.man",
            "fn main() i64 {\n    let mut xs = [5i64, 6i64, 7i64]\n    let i: usize = 0usize\n    let rr = &mut xs[i]\n    let chk: i64 = xs[i]\n    *rr = chk + 1i64\n    return 0i64\n}\n",
            "无法读取 `xs[…]`",
        ),
        (
            "kernel_slice_view_write.man",
            "fn main() i64 {\n    let mut buf = [0u8, 0u8, 0u8, 0u8]\n    let s = buf[0..4]\n    buf[0] = 9u8\n    let x: u8 = s[0]\n    return 0i64\n}\n",
            "无法写入 `buf[…]`",
        ),
    ];
    for (name, body, needle) in cases {
        let src = source(name, &format!("{HDR}{body}"));
        let (exit, _out, err) = run_in(
            &target_home("neg"),
            &["--check", src.to_str().expect("utf8")],
        );
        assert_eq!(exit, Some(1), "[{name}] 应报借用冲突：{err}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应为 E-BORROW-CONFLICT：{err}"
        );
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
}

/// 设计边界锁：函数返回引用在 v1 是显式 `E-BORROW-ESCAPE`（无生命周期），不是 NLL 精度缺口。
#[test]
fn returned_reference_is_explicit_borrow_escape() {
    let src = source(
        "kernel_return_ref.man",
        &format!(
            "{HDR}fn id(x: &i64) &i64 {{\n    return x\n}}\nfn main() i64 {{\n    let x = 1i64\n    let r = id(&x)\n    return *r\n}}\n"
        ),
    );
    let (exit, _out, err) = run_in(
        &target_home("escape"),
        &["--check", src.to_str().expect("utf8")],
    );
    assert_eq!(exit, Some(1), "返回引用应被显式拒绝：{err}");
    assert!(
        err.contains("E-BORROW-ESCAPE"),
        "返回引用应为 E-BORROW-ESCAPE：{err}"
    );
    assert!(
        err.contains("函数不能返回引用"),
        "诊断应说明 v1 无生命周期：{err}"
    );
}
