//! OQ-U-05 位域（GL-11a）：S2 布局 + S3/S4 读写/构造 + S5 泛型/packed/align/边界 测试。
//!
//! 已落：
//! - S2：`field: u8 : N` 存储单元布局（同基类型连续 LSB 打包/剩余位不足开新单元/普通字段分隔/
//!   对齐/packed/align）、常量宽度求值（顶层 const/算术）、`size_of`/`align_of`、`offset_of` 拒绝。
//! - S3/S4：字段读（`(U >> off) & mask`）、写（RMW 保兄弟位域 + 截断）、构造打包、方法内
//!   `self.f`（`&self`/`&mut self`）、嵌套/数组/引用/`Box`/模式、`&s.f`/`&mut s.f` 显式拒绝、
//!   借用冲突可见（不把位域当可独立借用字段）、未初始化 RMW 拒绝。
//! - S5：泛型 struct 位域（含 const 泛型参数作位宽 `N`/`8 - N` 与泛型 impl 方法）、`#[repr(packed)]`、
//!   `#[repr(align(N))]`、u64 宽位域。
//!
//! - S6（2027-01-01）：`const`/`static`/`const fn` 位域结构体构造与读取（常量求值按物理存储单元
//!   打包：逻辑字段 → 存储单元整型；全局初值/常量聚合按物理成员落位；`const fn` 内字段赋值已支持）。
//! - S7（2027-01-01）：`Volatile<T>`/`Mmio<T>`/`Cap<Mmio<T>>` 含位域 T 的**整字** volatile 读写
//!   （`volatile_read`→值拷贝改字段→`volatile_write`；不提供位域级 volatile RMW）。
//!
//! 证据补充：C 位域布局交叉验证见 `l-types/tests/layout.rs::bitfield_layout_cross_checks_with_clang`；
//! 真实 MMIO 驱动回归见 `boot.rs::mmio_bitfield_register_driver_runs_in_qemu`（QEMU VGA 0xB8000）。
//! GAP-28/GL-11a 仍开（不写收口）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-bitfields-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-bitfields-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-bitfields-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_env(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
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

fn prog(parts: &[&str], main_body: &str) -> String {
    format!(
        "{HDR}{}\nfn main() i64 {{\n{main_body}\n}}\n",
        parts.join("\n")
    )
}

/// S2 正例：同基类型连续位域 LSB 打包 + 换基类型/普通字段开新单元 + 对齐/尾部补齐；
/// 宽度可来自顶层 const / 算术常量表达式；`size_of`/`align_of` 自动反映布局。
#[test]
fn bitfield_layout_packs_units_and_const_widths_evaluate() {
    prepare("layout");
    let home = target_home("layout");
    let text = prog(
        &[r#"const W: u8 = 3
const NB: usize = 5

struct Flags {
    a: u8 : 3,
    b: u8 : 5,
    c: u16 : 4,
    d: u16 : 12,
}

struct ConstWidths {
    x: u8 : W,
    y: u8 : NB,
    z: u8 : 1 + 1,
}

struct Mixed {
    head: u8 : 5,
    tag: u8,
    tail: u8 : 5,
}

struct Wide {
    lo: u32 : 20,
    hi: u32 : 20,
}"#],
        r#"    if size_of::<Flags>() != 4usize { return 1i64 }
    if align_of::<Flags>() != 2usize { return 2i64 }
    if size_of::<ConstWidths>() != 2usize { return 3i64 }
    if align_of::<ConstWidths>() != 1usize { return 4i64 }
    if size_of::<Mixed>() != 3usize { return 5i64 }
    if size_of::<Wide>() != 8usize { return 6i64 }
    if align_of::<Wide>() != 4usize { return 7i64 }
    return 0i64"#,
    );
    let src = source("layout", "bitfield_layout.man", &text);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "布局程序应通过 --check：{err}");
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "布局 size_of/align_of 断言应全过：{err}");
}

/// S1 负例（保留）：基类型必须是无符号整数（i64/f64/bool/usize 等拒绝）。
#[test]
fn bitfield_base_type_must_be_unsigned_int() {
    prepare("base");
    let home = target_home("base");
    let cases: &[(&str, &str)] = &[
        ("signed", "    flags: i64 : 3,"),
        ("float", "    flags: f64 : 3,"),
        ("bool", "    flags: bool : 1,"),
        ("usize", "    flags: usize : 3,"),
    ];
    for (tag, field) in cases {
        let text = prog(
            &[&format!("struct Bad {{\n{}\n}}", field)],
            "    return 0i64",
        );
        let src = source("base", &format!("bitfield_base_{tag}.man"), &text);
        let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应被拒：{err}");
        assert!(
            err.contains("基类型必须是无符号整数"),
            "[{tag}] 诊断应说明基类型限制：{err}"
        );
        assert!(
            !err.contains("E-PARSE"),
            "[{tag}] 应为语义校验而非语法错：{err}"
        );
    }
}

/// S1/S2 负例：字面量位宽 0/超宽/负值拒绝；边界合法宽度编译通过。
#[test]
fn bitfield_width_range_is_checked() {
    prepare("width");
    let home = target_home("width");
    let cases: &[(&str, &str)] = &[
        ("zero", "    f: u8 : 0,"),
        ("nine", "    f: u8 : 9,"),
        ("neg", "    f: u8 : -1,"),
        ("u16_over", "    f: u16 : 17,"),
    ];
    for (tag, field) in cases {
        let text = prog(&[&format!("struct W {{\n{}\n}}", field)], "    return 0i64");
        let src = source("width", &format!("bitfield_width_{tag}.man"), &text);
        let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应被拒：{err}");
        assert!(
            err.contains("位域") && (err.contains("宽度") || err.contains("位宽")),
            "[{tag}] 诊断应说明位宽问题：{err}"
        );
    }

    // 边界合法宽度（u8:8 / u16:16 / u64:64 / u16:1）→ 编译通过
    for (tag, field) in [
        ("u8_8", "    f: u8 : 8,"),
        ("u16_16", "    f: u16 : 16,"),
        ("u64_64", "    f: u64 : 64,"),
        ("u16_1", "    f: u16 : 1,"),
    ] {
        let text = prog(&[&format!("struct W {{\n{}\n}}", field)], "    return 0i64");
        let src = source("width", &format!("bitfield_width_ok_{tag}.man"), &text);
        let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(0), "[{tag}] 合法边界宽度应通过检查：{err}");
    }
}

/// S2 负例：位宽常量表达式（顶层 const / 算术）结果越界或引用未定义名字 → 明确诊断。
#[test]
fn bitfield_width_const_expr_is_validated() {
    prepare("widthconst");
    let home = target_home("widthconst");
    let too_wide = prog(
        &[r#"const BAD: usize = 9
struct Bad {
    f: u8 : BAD,
}"#],
        "    return 0i64",
    );
    let src = source("widthconst", "width_const_over.man", &too_wide);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "const 求值越界应被拒：{err}");
    assert!(
        err.contains("位域") && err.contains("宽度") && err.contains("1..=8"),
        "诊断应说明位宽范围：{err}"
    );

    let unknown = prog(
        &[r#"struct Bad {
    f: u8 : NOT_A_CONST,
}"#],
        "    return 0i64",
    );
    let src = source("widthconst", "width_const_unknown.man", &unknown);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "未知常量名应被拒：{err}");
    assert!(
        err.contains("找不到名字") && err.contains("NOT_A_CONST"),
        "诊断应点名未定义名字：{err}"
    );
}

/// S2 负例：`offset_of` 对位域显式拒绝（位域没有独立字节偏移）；普通字段仍可 `offset_of`。
#[test]
fn bitfield_offset_of_is_rejected() {
    prepare("off");
    let home = target_home("off");
    let text = prog(
        &[r#"struct Reg {
    flags: u8 : 3,
    mode: u8 : 5,
    count: u32,
}"#],
        r#"    let o: usize = offset_of(Reg, flags)
    return 0i64"#,
    );
    let src = source("off", "bitfield_offset_of.man", &text);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "offset_of 位域应被拒：{err}");
    assert!(
        err.contains("位域") && err.contains("offset_of") && err.contains("没有独立"),
        "诊断应说明位域没有独立偏移：{err}"
    );

    let ok = prog(
        &[r#"struct Reg {
    flags: u8 : 3,
    mode: u8 : 5,
    count: u32,
}"#],
        r#"    let o: usize = offset_of(Reg, count)
    if o != 4usize { return 1i64 }
    return 0i64"#,
    );
    let src = source("off", "bitfield_offset_of_plain.man", &ok);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "普通字段 offset_of 应正常（单元后对齐）：{err}");

    // const 初值 / 数组长度语境里的 offset_of 位域同样显式拒绝（resolve/lower 双路径）。
    let ctext = prog(
        &[r#"struct Reg {
    flags: u8 : 3,
    mode: u8 : 5,
}
const O: usize = offset_of(Reg, flags)"#],
        "    return 0i64",
    );
    let src = source("off", "bitfield_offset_of_const.man", &ctext);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "const 里的 offset_of 位域应被拒：{err}");
    assert!(
        err.contains("位域") && err.contains("offset_of"),
        "诊断应说明 offset_of 不能用于位域：{err}"
    );

    let ltext = prog(
        &[r#"struct Reg {
    flags: u8 : 3,
    mode: u8 : 5,
}"#],
        r#"    let a: [u8; offset_of(Reg, flags)] = [0u8; offset_of(Reg, flags)]
    return 0i64"#,
    );
    let src = source("off", "bitfield_offset_of_len.man", &ltext);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "数组长度里的 offset_of 位域应被拒：{err}");
    assert!(
        err.contains("位域") && err.contains("offset_of") && err.contains("没有独立"),
        "诊断应说明位域没有独立偏移：{err}"
    );
}

/// S3/S4 正例：构造打包 / 字段读（LSB 掩码移位）/ 写 RMW 保兄弟位域 / 截断 / 复合赋值。
#[test]
fn bitfield_construct_read_write_and_rmw() {
    prepare("rw");
    let home = target_home("rw");
    let text = prog(
        &[r#"struct Flags {
    a: u8 : 3,
    b: u8 : 5,
    c: u16 : 4,
    d: u16 : 12,
}"#],
        r#"    let mut f: Flags = Flags(5u8, 17u8, 9u16, 2748u16)
    if f.a != 5u8 { return 1i64 }
    if f.b != 17u8 { return 2i64 }
    if f.c != 9u16 { return 3i64 }
    if f.d != 2748u16 { return 4i64 }
    // 写 a：只改 a 的 3 位，同单元 b 保留
    f.a = 2u8
    if f.a != 2u8 { return 5i64 }
    if f.b != 17u8 { return 6i64 }
    f.b = 31u8
    if f.b != 31u8 { return 7i64 }
    if f.a != 2u8 { return 8i64 }
    // 复合赋值：读位域值 → 基类型运算 → 写回
    f.c += 3u16
    if f.c != 12u16 { return 9i64 }
    if f.d != 2748u16 { return 10i64 }
    f.d *= 1u16
    if f.d != 2748u16 { return 11i64 }
    // 构造截断：按位宽取低 w 位
    let g: Flags = Flags(255u8, 255u8, 0u16, 0u16)
    if g.a != 7u8 { return 12i64 }
    if g.b != 31u8 { return 13i64 }
    // 赋值截断：只保留低 w 位（不污染同单元兄弟）
    f.a = 254u8
    if f.a != 6u8 { return 14i64 }
    if f.b != 31u8 { return 15i64 }
    return 0i64"#,
    );
    let src = source("rw", "bitfield_rw.man", &text);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "位域读/写/RMW/截断应全过：{err}");
}

/// S3/S4/S5 正例：方法内 `self.f`（`&self`/`&mut self`）、嵌套结构体、数组元素、`&mut` 引用、
/// 值传递、`&Reg` 读、`Box<Reg>` 自动解引用、模式匹配读取值。
#[test]
fn bitfield_methods_nested_array_refs_box_and_patterns() {
    prepare("adv");
    let home = target_home("adv");
    let text = prog(
        &[r#"struct Reg {
    a: u8 : 3,
    b: u8 : 5,
}

impl Reg {
    fn set_a(&mut self, v: u8) {
        self.a = v
    }
    fn get_a(&self) u8 {
        return self.a
    }
    fn bump(&mut self) {
        self.b += 1u8
    }
}

struct Dev {
    reg: Reg,
    tag: u8,
}

fn take(r: Reg) u8 { return r.b }"#],
        r#"    let mut f: Reg = Reg(1u8, 2u8)
    f.set_a(5u8)
    if f.get_a() != 5u8 { return 1i64 }
    if f.a != 5u8 { return 2i64 }
    f.bump()
    if f.b != 3u8 { return 3i64 }
    let mut d: Dev = Dev(Reg(3u8, 4u8), 7u8)
    d.reg.a = 6u8
    if d.reg.a != 6u8 { return 4i64 }
    if d.reg.b != 4u8 { return 5i64 }
    if d.tag != 7u8 { return 6i64 }
    let mut arr: [Reg; 2] = [Reg(1u8, 2u8), Reg(3u8, 4u8)]
    arr[1].b = 9u8
    if arr[1].b != 9u8 { return 7i64 }
    if arr[1].a != 3u8 { return 8i64 }
    if arr[0].b != 2u8 { return 9i64 }
    let r: &mut Reg = &mut f
    r.a = 7u8
    if r.a != 7u8 { return 10i64 }
    if f.a != 7u8 { return 11i64 }
    let rr: &Reg = &f
    if rr.b != 3u8 { return 12i64 }
    if take(f) != 3u8 { return 13i64 }
    let m: i64 = match f.a {
        7u8 => 10i64,
        _ => 0i64,
    }
    if m != 10i64 { return 14i64 }
    let mut bx = box_new(Reg(1u8, 2u8))
    if bx.a != 1u8 { return 15i64 }
    bx.a = 6u8
    if bx.a != 6u8 { return 16i64 }
    if bx.b != 2u8 { return 17i64 }
    return 0i64"#,
    );
    let src = source("adv", "bitfield_adv.man", &text);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "方法/嵌套/数组/引用/Box/模式应全过：{err}");
}

/// S3 负例：`&s.f` / `&mut s.f` 显式拒绝（位域没有独立地址）；借用检查能看到位域读写冲突。
#[test]
fn bitfield_address_of_and_borrow_conflicts_are_rejected() {
    prepare("borrow");
    let home = target_home("borrow");

    let addr = prog(
        &[r#"struct Reg {
    a: u8 : 3,
    b: u8 : 5,
}"#],
        r#"    let mut f: Reg = Reg(1u8, 2u8)
    let p: &u8 = &f.a
    let q: &mut u8 = &mut f.b
    return 0i64"#,
    );
    let src = source("borrow", "bitfield_addr.man", &addr);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "&s.f/&mut s.f 应被拒：{err}");
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("不能对位域") && err.contains("没有独立地址"),
        "诊断应说明位域不能取址/借用：{err}"
    );
    assert!(
        err.contains("`a`") && err.contains("`b`"),
        "两个非法借用都应被点名：{err}"
    );

    // 共享借用期间写位域 → 借用冲突（借用检查把位域写当作对 f.a 的写）
    let write_conflict = prog(
        &[r#"struct Reg {
    a: u8 : 3,
    b: u8 : 5,
}"#],
        r#"    let mut f: Reg = Reg(1u8, 2u8)
    let r: &Reg = &f
    f.a = 2u8
    let x: u8 = r.a
    return 0i64"#,
    );
    let src = source("borrow", "bitfield_borrow_write.man", &write_conflict);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "借用期间写位域应冲突：{err}");
    assert!(
        err.contains("E-BORROW-CONFLICT") && err.contains("`f.a`"),
        "应报告位域写的借用冲突：{err}"
    );

    // 可变借用期间读位域 → 借用冲突
    let read_conflict = prog(
        &[r#"struct Reg {
    a: u8 : 3,
    b: u8 : 5,
}"#],
        r#"    let mut f: Reg = Reg(1u8, 2u8)
    let r: &mut Reg = &mut f
    let x: u8 = f.a
    r.a = 3u8
    return 0i64"#,
    );
    let src = source("borrow", "bitfield_borrow_read.man", &read_conflict);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "可变借用期间读位域应冲突：{err}");
    assert!(
        err.contains("E-BORROW-CONFLICT") && err.contains("`f.a`"),
        "应报告位域读的借用冲突：{err}"
    );
}

/// S4 负例：未初始化的 `let mut u: Reg` 直接写位域 → RMW 需要先读存储单元 → 显式 `E-UNINIT-USE`。
#[test]
fn bitfield_rmw_on_uninitialized_struct_is_rejected() {
    prepare("uninit");
    let home = target_home("uninit");
    let text = prog(
        &[r#"struct Reg {
    a: u8 : 3,
    b: u8 : 5,
}"#],
        r#"    let mut u: Reg
    u.a = 1u8
    return 0i64"#,
    );
    let src = source("uninit", "bitfield_uninit.man", &text);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "未初始化结构体的位域 RMW 应被拒：{err}");
    assert!(
        err.contains("E-UNINIT-USE") && err.contains("未初始化") && err.contains("`a`"),
        "诊断应说明 RMW 读取未初始化字段：{err}"
    );
}

/// S6（GL-11a 2027-01-01）：`const`/`static`/`const fn` 位域结构体构造与读取——常量打包为物理存储单元；
/// 涵盖多单元/普通字段混合、数组/枚举载荷、packed 宽位域、static mut 写回、截断语义；
/// `const fn` 字段赋值（位域 RMW/普通字段/嵌套字段链/复合赋值/循环）；数组下标赋值已支持（2027-01-01），解引用赋值仍不支持。
#[test]
fn bitfield_const_static_and_const_fn_construction_and_reads() {
    prepare("const6");
    let home = target_home("const6");
    let text = prog(
        &[r#"struct Reg {
    a: u8 : 3,
    b: u8 : 5,
}

struct Mix {
    a: u8 : 3,
    b: u8 : 2,
    pad: i64,
    c: u16 : 9,
    d: u16 : 7,
}

#[repr(packed)]
struct Wide {
    a: u64 : 33,
    b: u64 : 31,
}

enum E {
    A,
    B(Reg),
}

const C: Reg = Reg(1u8, 2u8)
const T: Reg = Reg(9u8, 33u8)
static S: Reg = Reg(3u8, 4u8)
static mut W: Reg = Reg(1u8, 2u8)
const M: Mix = Mix(5u8, 2u8, -7i64, 300u16, 100u16)
static SM: Mix = Mix(1u8, 3u8, 42i64, 7u16, 127u16)
const ARR: [Reg; 2] = [Reg(1u8, 2u8), Reg(3u8, 4u8)]
const EV: E = E::B(Reg(1u8, 2u8))
const WIDE: Wide = Wide(4294967297u64, 2147483647u64)

const fn make(x: u8, y: u8) Reg {
    return Reg(x, y)
}

const fn get_a(r: Reg) u8 {
    return r.a
}

const fn sum(r: Reg) u8 {
    return r.a + r.b
}

const fn arr_a() u8 {
    return ARR[1].a
}

const fn set_bits() Reg {
    let mut r: Reg = Reg(0u8, 0u8)
    r.a = 5u8
    r.b = 2u8
    return r
}

const fn bump() Reg {
    let mut r: Reg = Reg(7u8, 1u8)
    r.a += 1u8
    return r
}

const fn accumulate(n: u8) Reg {
    let mut r: Reg = Reg(0u8, 0u8)
    let mut i: u8 = 0u8
    while i < n {
        r.a += 1u8
        i += 1u8
    }
    return r
}

struct Outer {
    r: Reg,
    k: i64,
}

struct P {
    x: i64,
    y: i64,
}

const fn mk_outer() Outer {
    let mut o: Outer = Outer(Reg(0u8, 0u8), 5i64)
    o.r.a = 3u8
    o.r.b = 4u8
    o.k += 1i64
    return o
}

const fn mk_p() P {
    let mut p: P = P(1i64, 2i64)
    p.x = 10i64
    p.y += 5i64
    return p
}

const FN: Reg = make(2u8, 3u8)
const FA: u8 = get_a(FN)
const FS: u8 = sum(FN)
const AA: u8 = arr_a()
const SB: Reg = set_bits()
const BU: Reg = bump()
const ACC: Reg = accumulate(5u8)
const OUT: Outer = mk_outer()
const PP: P = mk_p()"#],
        r#"    print("C=@{C.a},@{C.b}\n")
    print("T=@{T.a},@{T.b}\n")
    unsafe { print("S=@{(*S).a},@{(*S).b}\n") }
    unsafe {
        (*W).a = 7u8
        (*W).b = 9u8
        print("W=@{(*W).a},@{(*W).b}\n")
    }
    print("M=@{M.a},@{M.b},@{M.pad},@{M.c},@{M.d}\n")
    unsafe { print("SM=@{(*SM).a},@{(*SM).b},@{(*SM).pad},@{(*SM).c},@{(*SM).d}\n") }
    print("ARR=@{ARR[0].a},@{ARR[0].b},@{ARR[1].a},@{ARR[1].b}\n")
    print("WIDE=@{WIDE.a},@{WIDE.b}\n")
    let x: E = EV
    let r: Reg = match x {
        E::A => Reg(0u8, 0u8),
        E::B(v) => v,
    }
    print("EV=@{r.a},@{r.b}\n")
    print("SB=@{SB.a},@{SB.b}\n")
    print("BU=@{BU.a},@{BU.b}\n")
    print("ACC=@{ACC.a},@{ACC.b}\n")
    print("OUT=@{OUT.r.a},@{OUT.r.b},@{OUT.k}\n")
    print("PP=@{PP.x},@{PP.y}\n")
    if FA != 2u8 { return 1i64 }
    if FS != 5u8 { return 2i64 }
    if AA != 3u8 { return 3i64 }
    let rt: Reg = make(4u8, 5u8)
    if rt.a != 4u8 { return 4i64 }
    if rt.b != 5u8 { return 5i64 }
    let rc: Reg = C
    if rc.a != 1u8 { return 6i64 }
    if rc.b != 2u8 { return 7i64 }
    if SB.a != 5u8 { return 8i64 }
    if SB.b != 2u8 { return 9i64 }
    if BU.a != 0u8 { return 10i64 }
    if BU.b != 1u8 { return 11i64 }
    if ACC.a != 5u8 { return 12i64 }
    if OUT.r.a != 3u8 { return 13i64 }
    if OUT.r.b != 4u8 { return 14i64 }
    if OUT.k != 6i64 { return 15i64 }
    if PP.x != 10i64 { return 16i64 }
    if PP.y != 7i64 { return 17i64 }
    return 0i64"#,
    );
    let src = source("const6", "bitfield_const6.man", &text);
    let (c, out, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "S6 位域常量程序应运行返回 0：stdout={out} stderr={err}"
    );
    let norm = out.replace("\r\n", "\n");
    for want in [
        "C=1,2",
        "T=1,1",
        "S=3,4",
        "W=7,9",
        "M=5,2,-7,300,100",
        "SM=1,3,42,7,127",
        "ARR=1,2,3,4",
        "WIDE=4294967297,2147483647",
        "EV=1,2",
        "SB=5,2",
        "BU=0,1",
        "ACC=5,0",
        "OUT=3,4,6",
        "PP=10,7",
    ] {
        assert!(norm.contains(want), "S6 输出应含 `{want}`：{norm}");
    }
}
/// S5 正例：泛型 struct 位域（mono 保留宽度 + 泛型 impl 方法）、`#[repr(packed)]`（未对齐 word+位域）、
/// `#[repr(align(8))]`、u64 宽位域、u8 剩余位不足开新单元。
#[test]
fn bitfield_generic_packed_aligned_and_wide_units() {
    prepare("s5");
    let home = target_home("s5");
    let text = prog(
        &[r#"struct Bits<T> {
    lo: u8 : 4,
    hi: u8 : 4,
    value: T,
}

impl<T> Bits<T> {
    fn lo_val(&self) u8 { return self.lo }
    fn set_hi(&mut self, v: u8) { self.hi = v }
}

#[repr(packed)]
struct PackedBits {
    tag: u8 : 3,
    next: u8 : 5,
    word: u32,
    tail: u32 : 9,
}

#[repr(align(8))]
struct AlignedBits {
    a: u8 : 3,
    b: u16 : 9,
}

struct SplitUnit {
    x: u8 : 5,
    y: u8 : 5,
}

struct Wide64 {
    lo: u64 : 40,
    hi: u64 : 24,
}"#],
        r#"    // 泛型 struct 位域（mono 实例化保留 bit_width）+ 泛型 impl 方法内 self.f
    let mut b: Bits<u16> = Bits::<u16>(3u8, 9u8, 500u16)
    if b.lo_val() != 3u8 { return 1i64 }
    if b.hi != 9u8 { return 2i64 }
    if b.value != 500u16 { return 3i64 }
    b.set_hi(12u8)
    if b.hi != 12u8 { return 4i64 }
    if b.lo != 3u8 { return 5i64 }
    if b.value != 500u16 { return 6i64 }

    // #[repr(packed)]：无填充（u8 单元 1B + u32@1 + u32 单元@5 → 9B/align 1）；
    // 未对齐 word/tail 的运行期读写 + 位域 RMW 仍正确
    if size_of::<PackedBits>() != 9usize { return 7i64 }
    if align_of::<PackedBits>() != 1usize { return 8i64 }
    let mut p: PackedBits = PackedBits(5u8, 20u8, 305419896u32, 300u32)
    if p.tag != 5u8 { return 9i64 }
    if p.next != 20u8 { return 10i64 }
    if p.word != 305419896u32 { return 11i64 }
    if p.tail != 300u32 { return 12i64 }
    p.word = 287454020u32
    p.tail += 5u32
    if p.word != 287454020u32 { return 13i64 }
    if p.tail != 305u32 { return 14i64 }
    if p.tag != 5u8 { return 15i64 }

    // #[repr(align(8))]：自然对齐 2 被抬到 8，尾部补齐到 8
    if size_of::<AlignedBits>() != 8usize { return 16i64 }
    if align_of::<AlignedBits>() != 8usize { return 17i64 }
    let a: AlignedBits = AlignedBits(5u8, 300u16)
    if a.a != 5u8 { return 18i64 }
    if a.b != 300u16 { return 19i64 }

    // u8 剩余位不足 → 开新单元（5+5 占 2 字节）
    if size_of::<SplitUnit>() != 2usize { return 20i64 }
    let mut s: SplitUnit = SplitUnit(31u8, 17u8)
    if s.x != 31u8 { return 21i64 }
    if s.y != 17u8 { return 22i64 }
    s.x = 1u8
    if s.y != 17u8 { return 23i64 }
    if s.x != 1u8 { return 24i64 }

    // u64 宽位域（40+24 同单元；构造/读/写）
    if size_of::<Wide64>() != 8usize { return 25i64 }
    if align_of::<Wide64>() != 8usize { return 26i64 }
    let mut w: Wide64 = Wide64(1099511627775u64, 16777215u64)
    if w.lo != 1099511627775u64 { return 27i64 }
    if w.hi != 16777215u64 { return 28i64 }
    w.lo = 42u64
    if w.lo != 42u64 { return 29i64 }
    if w.hi != 16777215u64 { return 30i64 }
    return 0i64"#,
    );
    let src = source("s5", "bitfield_s5.man", &text);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "泛型/packed/align/u64 宽位域应全过：{err}");
}

/// S7（GL-11a 2027-01-01）：`Volatile<T>`/`Mmio<T>`/`Cap<Mmio<T>>` 的 T 含位域——**整字** volatile 读/写
/// （`volatile_read`→值拷贝改字段→`volatile_write`；无隐藏位域 RMW）；IR 断言聚合 volatile load/store；
/// 同时保留位域结构体里普通 `Volatile<u32>`/`Mmio<u16>` 字段的整字读写正例。
#[test]
fn bitfield_volatile_mmio_whole_word_access() {
    prepare("vol7");
    let home = target_home("vol7");

    // 1) `Volatile<Reg>`：整字读 → 值拷贝改位域 → 整字写 → 读回。
    let vol = prog(
        &[r#"struct Reg {
    a: u8 : 3,
    b: u8 : 5,
}"#],
        r#"    let mut v: Volatile<Reg> = volatile_new(Reg(1u8, 2u8))
    let mut r0: Reg = Reg(0u8, 0u8)
    unsafe { r0 = volatile_read(v) }
    if r0.a != 1u8 { return 1i64 }
    if r0.b != 2u8 { return 2i64 }
    unsafe {
        let mut r: Reg = volatile_read(v)
        r.a = 5u8
        r.b = 3u8
        volatile_write(v, r)
    }
    let mut r1: Reg = Reg(0u8, 0u8)
    unsafe { r1 = volatile_read(v) }
    if r1.a != 5u8 { return 3i64 }
    if r1.b != 3u8 { return 4i64 }
    return 0i64"#,
    );
    let src = source("vol7", "bitfield_volatile.man", &vol);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "Volatile<Reg> 整字读写应返回 0：{err}");

    // 2) `Mmio<Reg>`：同上（mmio_new/mmio_read/mmio_write）。
    let mmio = prog(
        &[r#"struct Reg {
    a: u8 : 3,
    b: u8 : 5,
}"#],
        r#"    let mut m: Mmio<Reg> = mmio_new(Reg(6u8, 7u8))
    let mut m0: Reg = Reg(0u8, 0u8)
    unsafe { m0 = mmio_read(m) }
    if m0.a != 6u8 { return 1i64 }
    if m0.b != 7u8 { return 2i64 }
    unsafe {
        let mut r: Reg = mmio_read(m)
        r.a = 1u8
        r.b = 9u8
        mmio_write(m, r)
    }
    let mut m1: Reg = Reg(0u8, 0u8)
    unsafe { m1 = mmio_read(m) }
    if m1.a != 1u8 { return 3i64 }
    if m1.b != 9u8 { return 4i64 }
    return 0i64"#,
    );
    let src = source("vol7", "bitfield_mmio.man", &mmio);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "Mmio<Reg> 整字读写应返回 0：{err}");

    // 3) `Cap<Mmio<Reg>>`：在真实局部地址上整字读/写；IR 必须有聚合 volatile load/store（`%struct.N`）。
    let cap = prog(
        &[r#"struct Reg {
    a: u8 : 3,
    b: u8 : 5,
}"#],
        r#"    let mut x: Reg = Reg(2u8, 3u8)
    let addr: usize = (&mut x as *mut Reg) as usize
    unsafe {
        let c: Cap<Mmio<Reg>> = cap_from_mmio(addr)
        let r: Reg = cap_mmio_read(c, 0usize)
        if r.a != 2u8 { return 1i64 }
        if r.b != 3u8 { return 2i64 }
        cap_mmio_write(c, 0usize, Reg(5u8, 6u8))
    }
    if x.a != 5u8 { return 3i64 }
    if x.b != 6u8 { return 4i64 }
    return 0i64"#,
    );
    let src = source("vol7", "bitfield_cap_mmio.man", &cap);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "Cap<Mmio<Reg>> 整字读写应返回 0：{err}");
    let (ic, ir, ierr) = run_env(&home, &["--emit-ir", src.to_str().expect("utf8")]);
    assert_eq!(ic, Some(0), "Cap<Mmio<Reg>> --emit-ir 应成功：{ierr}");
    assert!(
        ir.contains("load volatile %struct") && ir.contains("store volatile %struct"),
        "Cap<Mmio<Reg>> 应发聚合整字 volatile load/store：\n{ir}"
    );

    // 4) 位域结构体里普通 Volatile/Mmio 字段（整字读写）照常可用；位域只走普通内存。
    let mixed = prog(
        &[r#"struct Mixed {
    flags: u8 : 3,
    ctrl: Volatile<u32>,
    io: Mmio<u16>,
}"#],
        r#"    let mut m: Mixed = Mixed(5u8, volatile_new(7u32), mmio_new(300u16))
    if m.flags != 5u8 { return 1i64 }
    m.flags = 2u8
    if m.flags != 2u8 { return 2i64 }
    let mut c: u32 = 0u32
    unsafe { c = volatile_read(m.ctrl) }
    if c != 7u32 { return 3i64 }
    unsafe { volatile_write(m.ctrl, 9u32) }
    let mut c2: u32 = 0u32
    unsafe { c2 = volatile_read(m.ctrl) }
    if c2 != 9u32 { return 4i64 }
    let mut w: u16 = 0u16
    unsafe { w = mmio_read(m.io) }
    if w != 300u16 { return 5i64 }
    unsafe { mmio_write(m.io, 400u16) }
    let mut w2: u16 = 0u16
    unsafe { w2 = mmio_read(m.io) }
    if w2 != 400u16 { return 6i64 }
    if m.flags != 2u8 { return 7i64 }
    return 0i64"#,
    );
    let src = source("vol7", "bitfield_mixed_volatile.man", &mixed);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "位域+普通 volatile/mmio 字段的整字读写应正常：{err}"
    );
}

/// S5 正例：const 泛型参数作位宽（`struct Flags<const N: usize> { a: u8 : N, b: u8 : 8 - N }`）——
/// mono 实例化时替换位宽表达式里的 const 参数（与数组长度同源）；不同实例按各自宽度布局。
#[test]
fn bitfield_const_generic_widths() {
    prepare("cg");
    let home = target_home("cg");
    let text = prog(
        &[r#"struct Flags<const N: usize> {
    a: u8 : N,
    b: u8 : 8 - N,
    tail: u16 : N + 5,
}"#],
        r#"    // Flags<3>：a=3b + b=5b 同 u8 单元 @0；tail=8b u16 单元 @2 → size 4
    if size_of::<Flags<3>>() != 4usize { return 1i64 }
    let mut f: Flags<3> = Flags::<3>(5u8, 2u8, 200u16)
    if f.a != 5u8 { return 2i64 }
    if f.b != 2u8 { return 3i64 }
    if f.tail != 200u16 { return 4i64 }
    f.a = 1u8
    if f.a != 1u8 { return 5i64 }
    if f.b != 2u8 { return 6i64 }
    if f.tail != 200u16 { return 7i64 }
    // Flags<5>：a=5b + b=3b 同 u8 单元 @0；tail=10b u16 单元 @2
    let g: Flags<5> = Flags::<5>(20u8, 3u8, 500u16)
    if g.a != 20u8 { return 8i64 }
    if g.b != 3u8 { return 9i64 }
    if g.tail != 500u16 { return 10i64 }
    return 0i64"#,
    );
    let src = source("cg", "bitfield_const_generic.man", &text);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "const 泛型位宽实例应全过：{err}");

    // 负例：实例宽度越界（N=9 → u8 容器 8 位）在 resolve 报位宽范围错。
    let bad = prog(
        &[r#"struct Bad<const N: usize> {
    f: u8 : N,
}"#],
        r#"    let b: Bad<9> = Bad::<9>(1u8)
    return 0i64"#,
    );
    let src = source("cg", "bitfield_const_generic_bad.man", &bad);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "const 泛型实例位宽越界应被拒：{err}");
    assert!(
        err.contains("位域") && err.contains("宽度") && err.contains("1..=8"),
        "诊断应说明位宽范围：{err}"
    );
}

/// 回归：普通 struct（无位域）不受影响。
#[test]
fn plain_struct_still_compiles() {
    prepare("plain");
    let home = target_home("plain");
    let text = prog(
        &[r#"struct P {
    a: i64,
    b: u8,
}"#],
        r#"    let p: P = P(7i64, 1u8)
    if p.a != 7i64 { return 1i64 }
    return 0i64"#,
    );
    let src = source("plain", "plain_struct.man", &text);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "普通 struct 应仍可运行：{err}");
}
