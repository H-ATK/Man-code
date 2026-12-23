//! GL-11a 主线 R16（2026-12-19）：P0 GAP-03 第三刀——`Shared<T>` 支持纯数据枚举。
//!
//! 背景：第 152/155 轮 `Shared<T>` 只允许标量/裸指针/Copy 结构体/数组/元组；枚举（哪怕
//! `Color`/`Msg(i64)`/`Option<i64>` 这类纯数据枚举）一律 `E-UNSUPPORTED`。R16 放宽到
//! **纯数据枚举**：枚举值没有堆所有权（`is_copy(Enum)=false` 只是避免复制丢变体信息），
//! `shared_read` 返回整值、`shared_write` 整值替换；lower 本来就用通用 `VolatileRead/Write`，
//! codegen 按 `llvm_ty` 对枚举结构体发 `load volatile %enum.N` / `store volatile %enum.N`，
//! 无需改 MIR/codegen；本文件锁住编译、IR、负例与 QEMU 运行时读写一致。
//!
//! 边界：含 `String`/`Vec`/引用/Atomic/`CriticalSection` 等载荷的枚举仍拒绝；枚举值在
//! `Shared` 之外仍非 Copy（`is_copy=false`）；`Shared<T>` 仍非 Copy、仍需 `&CriticalSection`
//! 令牌；`Shared<Option<i64>>` 等构造时 `Option::Some` 需类型上下文（用返回 `Option<i64>` 的
//! helper 或注解），这是 `Option` 变体推断的既有规则，与本轮无关。

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-shared-enum-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

/// 纯数据枚举：unit / 载荷 / 嵌套枚举 / 结构体含枚举+数组 / Option/Result / 枚举数组。
const POSITIVE_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

enum Color {
    Red,
    Green
}

enum Msg {
    Idle,
    Move(i64),
    Pair(i64, i64)
}

enum Outer {
    C(Color),
    M(Msg)
}

struct Wrap {
    m: Msg,
    k: [i64; 2]
}

fn opt7() Option<i64> {
    return Option::Some(7i64)
}

fn ok3() Result<i64, u8> {
    return Result::Ok(3i64)
}

fn main() i64 {
    let cs = critical_section_enter()
    let mut c = shared_new(Color::Red)
    let c0 = shared_read(c, &cs)
    let n0 = match c0 {
        Color::Red => 1i64,
        Color::Green => 2i64
    }
    if n0 != 1i64 { return 1i64 }
    shared_write(c, &cs, Color::Green)
    let c1 = shared_read(c, &cs)
    let n1 = match c1 {
        Color::Red => 1i64,
        Color::Green => 2i64
    }
    if n1 != 2i64 { return 2i64 }

    let mut m = shared_new(Msg::Move(9i64))
    let m0 = shared_read(m, &cs)
    let k0 = match m0 {
        Msg::Idle => 0i64,
        Msg::Move(x) => x,
        Msg::Pair(a, b) => a + b
    }
    if k0 != 9i64 { return 3i64 }
    shared_write(m, &cs, Msg::Pair(3i64, 4i64))
    let m1 = shared_read(m, &cs)
    let k1 = match m1 {
        Msg::Idle => 0i64,
        Msg::Move(x) => x,
        Msg::Pair(a, b) => a + b
    }
    if k1 != 7i64 { return 4i64 }

    let mut sw = shared_new(Wrap(Msg::Move(5i64), [1i64, 2i64]))
    let w0 = shared_read(sw, &cs)
    let q = match w0.m {
        Msg::Idle => 0i64,
        Msg::Move(x) => x,
        Msg::Pair(a, b) => a + b
    }
    if q != 5i64 || w0.k[1] != 2i64 { return 5i64 }
    shared_write(sw, &cs, Wrap(Msg::Pair(1i64, 1i64), [7i64, 8i64]))
    let w1 = shared_read(sw, &cs)
    if w1.k[0] != 7i64 { return 6i64 }

    let mut o = shared_new(opt7())
    let o0 = shared_read(o, &cs)
    let on = match o0 {
        Option::Some(x) => x,
        Option::None => 0i64
    }
    if on != 7i64 { return 7i64 }
    shared_write(o, &cs, Option::None)
    let o1 = shared_read(o, &cs)
    let on1 = match o1 {
        Option::Some(x) => x,
        Option::None => 0i64
    }
    if on1 != 0i64 { return 8i64 }

    let mut rr = shared_new(ok3())
    let r0 = shared_read(rr, &cs)
    let rn = match r0 {
        Result::Ok(x) => x,
        Result::Err(e) => e as i64
    }
    if rn != 3i64 { return 9i64 }
    shared_write(rr, &cs, Result::Err(4u8))
    let r1 = shared_read(rr, &cs)
    let rn1 = match r1 {
        Result::Ok(x) => x,
        Result::Err(e) => e as i64
    }
    if rn1 != 4i64 { return 10i64 }

    let arr = [Color::Red, Color::Green]
    let mut sa = shared_new(arr)
    let a0 = shared_read(sa, &cs)
    let ar = match a0[1] {
        Color::Red => 10i64,
        Color::Green => 11i64
    }
    if ar != 11i64 { return 11i64 }
    shared_write(sa, &cs, [Color::Green, Color::Green])
    let a1 = shared_read(sa, &cs)
    let ar1 = match a1[0] {
        Color::Red => 10i64,
        Color::Green => 11i64
    }
    if ar1 != 11i64 { return 12i64 }

    // 嵌套枚举载荷（Outer::C(Color)/Outer::M(Msg)）
    let mut oo = shared_new(Outer::C(Color::Green))
    let oo0 = shared_read(oo, &cs)
    let oon = match oo0 {
        Outer::C(c) => match c { Color::Red => 1i64, Color::Green => 2i64 },
        Outer::M(m) => match m { Msg::Idle => 0i64, Msg::Move(x) => x, Msg::Pair(a, b) => a + b }
    }
    if oon != 2i64 { return 13i64 }
    shared_write(oo, &cs, Outer::M(Msg::Pair(2i64, 3i64)))
    let oo1 = shared_read(oo, &cs)
    let oon1 = match oo1 {
        Outer::C(c) => match c { Color::Red => 1i64, Color::Green => 2i64 },
        Outer::M(m) => match m { Msg::Idle => 0i64, Msg::Move(x) => x, Msg::Pair(a, b) => a + b }
    }
    if oon1 != 5i64 { return 14i64 }

    drop(cs)
    return 0i64
}
"#;

const KERNEL: &str = r#"
fn putc(ch: u8) {
    let port: u16 = 0x3F8
    unsafe { asm!("outb $0, $1", in(reg) ch, in("dx") port) }
}

enum Color {
    Red,
    Green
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

fn opt7() Option<i64> {
    return Option::Some(7i64)
}

fn ok3() Result<i64, u8> {
    return Result::Ok(3i64)
}

fn probe() u64 {
    let cs = critical_section_enter()
    let mut c = shared_new(Color::Red)
    let c0 = shared_read(c, &cs)
    let n0 = match c0 {
        Color::Red => 1i64,
        Color::Green => 2i64
    }
    if n0 != 1i64 { return 0u64 }
    shared_write(c, &cs, Color::Green)
    let c1 = shared_read(c, &cs)
    let n1 = match c1 {
        Color::Red => 1i64,
        Color::Green => 2i64
    }
    if n1 != 2i64 { return 0u64 }

    let mut m = shared_new(Msg::Move(9i64))
    let m0 = shared_read(m, &cs)
    let k0 = match m0 {
        Msg::Idle => 0i64,
        Msg::Move(x) => x,
        Msg::Pair(a, b) => a + b
    }
    if k0 != 9i64 { return 0u64 }
    shared_write(m, &cs, Msg::Pair(3i64, 4i64))
    let m1 = shared_read(m, &cs)
    let k1 = match m1 {
        Msg::Idle => 0i64,
        Msg::Move(x) => x,
        Msg::Pair(a, b) => a + b
    }
    if k1 != 7i64 { return 0u64 }

    let mut sw = shared_new(Wrap(Msg::Move(5i64), [1i64, 2i64]))
    let w0 = shared_read(sw, &cs)
    let q = match w0.m {
        Msg::Idle => 0i64,
        Msg::Move(x) => x,
        Msg::Pair(a, b) => a + b
    }
    if q != 5i64 || w0.k[1] != 2i64 { return 0u64 }
    shared_write(sw, &cs, Wrap(Msg::Pair(1i64, 1i64), [7i64, 8i64]))
    let w1 = shared_read(sw, &cs)
    if w1.k[0] != 7i64 { return 0u64 }

    let mut o = shared_new(opt7())
    let o0 = shared_read(o, &cs)
    let on = match o0 {
        Option::Some(x) => x,
        Option::None => 0i64
    }
    if on != 7i64 { return 0u64 }
    shared_write(o, &cs, Option::None)
    let o1 = shared_read(o, &cs)
    let on1 = match o1 {
        Option::Some(x) => x,
        Option::None => 0i64
    }
    if on1 != 0i64 { return 0u64 }

    let mut rr = shared_new(ok3())
    let r0 = shared_read(rr, &cs)
    let rn = match r0 {
        Result::Ok(x) => x,
        Result::Err(e) => e as i64
    }
    if rn != 3i64 { return 0u64 }
    shared_write(rr, &cs, Result::Err(4u8))
    let r1 = shared_read(rr, &cs)
    let rn1 = match r1 {
        Result::Ok(x) => x,
        Result::Err(e) => e as i64
    }
    if rn1 != 4i64 { return 0u64 }

    let arr = [Color::Red, Color::Green]
    let mut sa = shared_new(arr)
    let a0 = shared_read(sa, &cs)
    let ar = match a0[1] {
        Color::Red => 10i64,
        Color::Green => 11i64
    }
    if ar != 11i64 { return 0u64 }
    shared_write(sa, &cs, [Color::Green, Color::Green])
    let a1 = shared_read(sa, &cs)
    let ar1 = match a1[0] {
        Color::Red => 10i64,
        Color::Green => 11i64
    }
    if ar1 != 11i64 { return 0u64 }

    drop(cs)
    return 1u64
}

#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[entry]
fn _start() {
    if probe() == 1u64 {
        putc(0x45)   // 'E'：Shared 枚举读写一致
    } else {
        putc(0x58)   // 'X'
    }
    loop { }
}
"#;

fn compile(name: &str, text: &str) -> (bool, String) {
    let src = source(name, text);
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .output()
        .expect("跑 lanc --check");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn shared_pure_data_enums_compile_and_emit_volatile() {
    let src = source("shared_enum_pos.man", POSITIVE_SRC);
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .output()
        .expect("跑 lanc --check");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "纯数据枚举 Shared<Color/Msg/Wrap/Option/Result/[Color;2]/Outer> 应通过：{err}"
    );

    // IR：枚举整值 volatile load/store（`load volatile %enum.N`）+ 结构体/数组/令牌路径。
    let ir_out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        ir_out.status.success(),
        "{}",
        String::from_utf8_lossy(&ir_out.stderr)
    );
    let ir = String::from_utf8_lossy(&ir_out.stdout);
    assert!(
        ir.contains("load volatile %enum.") && ir.contains("store volatile %enum."),
        "Shared<Color/Msg/Option/Result> 应发枚举整值 volatile load/store：\n{ir}"
    );
    assert!(
        ir.contains("load volatile %struct.") && ir.contains("store volatile %struct."),
        "Shared<Wrap> 应发结构体整值 volatile load/store：\n{ir}"
    );
    assert!(
        ir.contains("pushfq") && ir.contains("popfq"),
        "令牌 cli/popfq 应在 IR 里"
    );

    // 令牌门控不变：无令牌读枚举 → E-TYPE-MISMATCH
    let no_token = source(
        "shared_enum_no_token.man",
        "enum Color {\n    Red,\n    Green\n}\nfn main() i64 {\n    let c = shared_new(Color::Red)\n    let x = shared_read(c, 1u64)\n    return 0i64\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&no_token)
        .output()
        .expect("跑 lanc --check");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "无令牌读 Shared<Color> 必须报错");
    assert!(err.contains("E-TYPE-MISMATCH"), "诊断码不对：{err}");

    // 写值类型不符：Shared<Color> 写 i64 → E-TYPE-MISMATCH
    let bad_write = source(
        "shared_enum_bad_write.man",
        "enum Color {\n    Red,\n    Green\n}\nfn main() i64 {\n    let c = shared_new(Color::Red)\n    let cs = critical_section_enter()\n    shared_write(c, &cs, 1i64)\n    return 0i64\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&bad_write)
        .output()
        .expect("跑 lanc --check");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "Shared<Color> 写 i64 必须报错");
    assert!(err.contains("E-TYPE-MISMATCH"), "诊断码不对：{err}");

    // 读回枚举赋给 i64 → E-TYPE-MISMATCH（枚举非整数）
    let bad_use = source(
        "shared_enum_bad_use.man",
        "enum Color {\n    Red,\n    Green\n}\nfn main() i64 {\n    let c = shared_new(Color::Red)\n    let cs = critical_section_enter()\n    let x: i64 = shared_read(c, &cs)\n    return x\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&bad_use)
        .output()
        .expect("跑 lanc --check");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "shared_read 枚举赋 i64 必须报错");
    assert!(err.contains("E-TYPE-MISMATCH"), "诊断码不对：{err}");

    // 枚举仍非 Copy（`is_copy(Enum)=false`），但 R17 起纯数据枚举按无所有权放行 for-each
    // （`Shared<Color>` 可用与 for-each 可读都来自「纯数据枚举无堆所有权」，见 enum_elements.rs）。
    let enum_foreach = source(
        "shared_enum_foreach.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nenum Color {\n    Red,\n    Green\n}\nfn main() i64 {\n    let a = [Color::Red, Color::Green]\n    let mut n = 0i64\n    for c in a {\n        n = n + match c { Color::Red => 1i64, Color::Green => 2i64 }\n    }\n    return n - 3i64\n}\n",
    );
    let (ok, err) = compile(
        "shared_enum_foreach2.man",
        &std::fs::read_to_string(&enum_foreach).unwrap_or_default(),
    );
    assert!(ok, "R17 起纯数据枚举 for-each 应通过：{err}");
}

#[test]
fn non_pure_enum_payloads_are_still_rejected() {
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "shared_enum_bad_string.man",
            "enum Bad {\n    A,\n    B(String)\n}\nfn main() i64 {\n    let s = shared_new(Bad::A)\n    return 0i64\n}\n",
            "`Bad`",
        ),
        (
            "shared_enum_bad_vec.man",
            "enum Ev {\n    V(Vec<i64>)\n}\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let s = shared_new(Ev::V(v))\n    return 0i64\n}\n",
            "`Ev`",
        ),
        (
            "shared_enum_bad_ref.man",
            "enum Er {\n    R(&u64)\n}\nfn main() i64 {\n    let x = 1u64\n    let s = shared_new(Er::R(&x))\n    return 0i64\n}\n",
            "`Er`",
        ),
        (
            "shared_enum_bad_cs.man",
            "enum Ec {\n    T(CriticalSection),\n    N\n}\nfn main() i64 {\n    let s = shared_new(Ec::T(critical_section_enter()))\n    return 0i64\n}\n",
            "`Ec`",
        ),
        (
            "shared_enum_bad_struct.man",
            "enum Bad {\n    A,\n    B(String)\n}\nstruct W {\n    b: Bad,\n    n: i64\n}\nfn main() i64 {\n    let s = shared_new(W(Bad::B(string_new()), 1i64))\n    return 0i64\n}\n",
            "`W`",
        ),
        (
            "shared_enum_bad_array.man",
            "enum Bad {\n    A,\n    B(String)\n}\nfn main() i64 {\n    let s = shared_new([Bad::A, Bad::A])\n    return 0i64\n}\n",
            "`[Bad; 2]`",
        ),
        (
            "shared_enum_bad_shared_ref.man",
            "fn main() i64 {\n    let s = shared_new(&1u64)\n    return 0i64\n}\n",
            "`&u64`",
        ),
        (
            "shared_enum_bad_shared_cs.man",
            "fn main() i64 {\n    let s = shared_new(critical_section_enter())\n    return 0i64\n}\n",
            "`$CriticalSection`",
        ),
    ];
    for (name, body, needle) in cases {
        let (ok, err) = compile(name, body);
        assert!(!ok, "[{name}] 应被拒绝：{err}");
        assert!(
            err.contains("E-UNSUPPORTED"),
            "[{name}] 应为 E-UNSUPPORTED：{err}"
        );
        assert!(
            err.contains("Shared<T>") && err.contains("纯数据") && err.contains(needle),
            "[{name}] 应说明纯数据限制并点名「{needle}」：{err}"
        );
    }
}

fn qemu() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            candidates.push(dir.join("qemu-system-x86_64.exe"));
            candidates.push(dir.join("qemu-system-x86_64"));
        }
    }
    candidates.push(PathBuf::from(
        r"C:\Program Files\qemu\qemu-system-x86_64.exe",
    ));
    candidates.push(PathBuf::from(
        r"C:\Program Files (x86)\qemu\qemu-system-x86_64.exe",
    ));
    candidates.into_iter().find(|p| p.is_file())
}

fn build_image(name: &str, text: &str) -> PathBuf {
    let src = source(name, text);
    let elf = src.with_extension("elf");
    let out = Command::new(lanc())
        .arg("--freestanding")
        .arg("-o")
        .arg(&elf)
        .arg(&src)
        .output()
        .expect("跑 lanc --freestanding");
    assert!(
        out.status.success(),
        "构建失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    elf
}

fn boot(qemu: &std::path::Path, elf: &std::path::Path, seconds: u64) -> (Vec<u8>, bool) {
    let d = dir();
    let serial = d.join("serial-shared-enum.txt");
    let _ = std::fs::remove_file(&serial);
    let mut child: Child = Command::new(qemu)
        .arg("-kernel")
        .arg(elf)
        .arg("-m")
        .arg("128")
        .arg("-serial")
        .arg(format!("file:{}", serial.display()))
        .arg("-display")
        .arg("none")
        .arg("-no-reboot")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("启动 QEMU");
    std::thread::sleep(Duration::from_secs(seconds));
    let alive = matches!(child.try_wait(), Ok(None));
    let _ = child.kill();
    let _ = child.wait();
    (std::fs::read(&serial).unwrap_or_default(), alive)
}

/// QEMU 实跑（x86_64 freestanding）：`Shared<Color/Msg/Wrap/Option/Result/[Color;2]>` 在
/// `CriticalSection` 令牌内整值 volatile 读写一致；令牌 Drop 恢复 IF 后串口 `BLE`。
#[test]
fn shared_pure_data_enums_roundtrip_in_qemu() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };
    let elf = build_image("shared_enum.man", KERNEL);
    assert!(elf.is_file(), "没有产物");
    let (serial, alive) = boot(&qemu, &elf, 5);
    let out = String::from_utf8_lossy(&serial).to_string();
    assert!(
        out.starts_with("BLE"),
        "期望 `BLE`（Shared 枚举读写一致 + 令牌析构后正常收尾），实际 {:?}；X 表示值不一致",
        out
    );
    assert!(alive, "QEMU 自己退了 = 三重故障；实际串口 {:?}", out);
}
