//! 第 266 轮（修复 AI 待修专项 3）：GL-11a 首刀遗留——需修复项回归。
//!
//! 来源：`Man语言-待修清单.md` §3.2「GL-11a 首刀遗留——需修复项」（主线 `0695dfe` 写入，修复 AI 认领）。
//! 覆盖：
//! - 二元/一元表达式的字面量期望类型传播：`let x: i64 = 2 + 3`、`-1 + 2`、`(2 + 3) * 4`、
//!   `let f: f32 = 1.0 + 2.0`、`let x: u8 = 3 + 4`、`let h: i64 = 1 << 4`；带后缀/变量仍按原规则；
//! - `const`/`static` 初值 `infer` 返回 `None` 时不再静默跳过：`static B: bool = 0`、
//!   `const B: bool = 0`（未读/读取）→ `E-TYPE-MISMATCH`；`static X: i64 = "s"` 同理；
//!   指针/原子/浮点的整数 0 零初始化仍合法；
//! - 未读 `const` 初值在声明处校验常量性：`const N: i64 = foo()`、`const N: i64 = 2i64 + 3i64`
//!   未读也报 `E-UNSUPPORTED`；`const N: i64 = 2 + 3` 完成类型传播后报「暂不支持算术/位运算常量表达式」
//!   （不再误报 `E-TYPE-MISMATCH`）；未读循环引用同样报错；读取路径不重复报同一诊断。
//!
//! 边界：`const` 常量算术/负号/转换等表达式仍不支持（主线 GL-11a §6.2）；本文件只修「遗留」三项。

use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join("lanc-const-static-repair");
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn compile(args: &[&str], src: &Path) -> (bool, String) {
    let mut cmd = Command::new(lanc());
    for a in args {
        cmd.arg(a);
    }
    cmd.arg(src);
    let out = cmd.output().expect("跑 lanc");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-repair-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_in(home: &Path, args: &[&str]) -> (Option<i32>, String, String) {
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

/// 运行一个带 `--run` 的程序，返回 (exit code, stdout, stderr)。
fn run_src(tag: &str, text: &str) -> (Option<i32>, String, String) {
    let src = source(&format!("run_{tag}.man"), text);
    let home = target_home(tag);
    run_in(&home, &["--run", src.to_str().unwrap()])
}

const PANIC: &str = "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\n";

/// 二元/一元纯字面量表达式按期望类型落位（运行验证）。
/// `let x: i64 = 2 + 3`、`-1 + 2`、`(2 + 3) * 4`、`let f: f32 = 1.0 + 2.0`、`let x: u8 = 3 + 4`、
/// `let h: i64 = 1 << 4`、`let g: i64 = 7 / 2`、`let b: bool = 1 < 2`；有变量时仍按变量的类型。
#[test]
fn binary_literal_expected_type_propagates_at_runtime() {
    let src = format!(
        "{PANIC}fn main() i64 {{\n    let a: i64 = 2 + 3\n    let b: i64 = -1 + 2\n    let c: i64 = (2 + 3) * 4\n    let d: f32 = 1.0 + 2.0\n    let n: i64 = 5\n    let e: i64 = n + 1\n    let f: u8 = 3 + 4\n    let g: i64 = 7 / 2\n    let h: i64 = 1 << 4\n    let ok: bool = 1 < 2\n    if a == 5i64 && b == 1i64 && c == 20i64 && e == 6i64 && g == 3i64 && h == 16i64 && ok {{\n        print(\"a=@{{a}} b=@{{b}} c=@{{c}} d=@{{d}} e=@{{e}} f=@{{f}} g=@{{g}} h=@{{h}} ok=@{{ok}}\")\n        return 0i64\n    }}\n    return 1i64\n}}\n"
    );
    let (code, out, err) = run_src("binary_literals", &src);
    assert_eq!(code, Some(0), "应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "a=5 b=1 c=20 d=3 e=6 f=7 g=3 h=16 ok=true",
        "字面量期望类型传播后的值不符：{out}{err}"
    );

    // 有变量/常量的一侧仍以非字面量类型为准（既有行为）。
    let src2 = format!(
        "{PANIC}const N: i64 = 5\nfn main() i64 {{\n    let n: i64 = 7\n    let x: i64 = 2 + n\n    let y: i64 = n + 2\n    let z: i64 = N + 1\n    if x == 9i64 && y == 9i64 && z == 6i64 {{\n        print(\"x=@{{x}} y=@{{y}} z=@{{z}}\")\n        return 0i64\n    }}\n    return 1i64\n}}\n"
    );
    let (code, out, err) = run_src("var_side", &src2);
    assert_eq!(code, Some(0), "应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "x=9 y=9 z=6",
        "变量/常量侧定类型不符：{out}{err}"
    );
}

/// 后缀/非纯字面量不享受期望类型传播；`let f: f32 = 1.0f64 + 2.0`、`2i32 + 3` 仍报 E-TYPE-MISMATCH。
#[test]
fn suffixed_literals_keep_their_own_type() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "lit_f32_from_f64_suffix.man",
            "fn main() i64 {\n    let f: f32 = 1.0f64 + 2.0\n    return 0i64\n}\n",
            "`f` 的初始值需要 `f32`，却得到 `f64`",
        ),
        (
            "lit_i64_from_i32_suffix.man",
            "fn main() i64 {\n    let x: i64 = 2i32 + 3\n    return 0i64\n}\n",
            "`x` 的初始值需要 `i64`，却得到 `i32`",
        ),
        (
            "lit_i64_mixed_bool.man",
            "fn main() i64 {\n    let x: i64 = 1 + true\n    return 0i64\n}\n",
            "算术运算两侧",
        ),
    ];
    for (name, text, needle) in cases {
        let src = source(name, &format!("{PANIC}{text}"));
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains("E-TYPE-MISMATCH") && stderr.contains(needle),
            "{name} 错误码/消息不对（想要 {needle}）：{stderr}"
        );
    }
}

/// `static`/`const` 初值 `infer` 返回 `None` 时必须报 `E-TYPE-MISMATCH`（不再静默到 lower 报 E-UNSUPPORTED）。
#[test]
fn static_and_const_init_none_infer_is_type_mismatch() {
    // `static B: bool = 0`（曾 check 放过、lower 报 E-UNSUPPORTED）
    let src = source(
        "static_bool_int_repair.man",
        "static B: bool = 0\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "`static B: bool = 0` 应被拒绝");
    assert!(
        stderr.contains("E-TYPE-MISMATCH")
            && stderr.contains("static 初值需要 `bool`，却得到 `i32`"),
        "错误码/消息不对：{stderr}"
    );
    assert!(
        !stderr.contains("E-UNSUPPORTED"),
        "不应再拖到 lower：{stderr}"
    );

    // `const B: bool = 0` 未读：check 必须报错（此前 --check 静默通过）
    let src = source(
        "const_bool_int_unread_repair.man",
        "const B: bool = 0\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "`const B: bool = 0`（未读）应被拒绝");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("常量初值需要 `bool`，却得到 `i32`"),
        "错误码/消息不对：{stderr}"
    );
    assert!(
        !stderr.contains("E-UNSUPPORTED"),
        "不应再拖到 lower：{stderr}"
    );

    // `const B: bool = 0` 读取：同样只报 E-TYPE-MISMATCH（check 失败后不再 lower，无重复/级联）
    let src = source(
        "const_bool_int_read_repair.man",
        "const B: bool = 0\nfn main() i64 {\n    let b: bool = B\n    if b { return 0i64 }\n    return 1i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "`const B: bool = 0`（读取）应被拒绝");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("常量初值需要 `bool`，却得到 `i32`"),
        "错误码/消息不对：{stderr}"
    );
    assert!(
        !stderr.contains("E-UNSUPPORTED"),
        "不应有 lower 级联：{stderr}"
    );

    // 字符串字面量当 static 初值：`None` → 按 `&str` 报 E-TYPE-MISMATCH（此前 lower 报 E-UNSUPPORTED）
    let src = source(
        "static_str_init_repair.man",
        "static X: i64 = \"s\"\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "`static X: i64 = \"s\"` 应被拒绝");
    assert!(
        stderr.contains("E-TYPE-MISMATCH")
            && stderr.contains("static 初值需要 `i64`，却得到 `&str`"),
        "错误码/消息不对：{stderr}"
    );

    // 二元表达式仍走正常 expect：`static B: bool = 1 + 2` → 得到 i32 → E-TYPE-MISMATCH
    let src = source(
        "static_bool_add_repair.man",
        "static B: bool = 1 + 2\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "`static B: bool = 1 + 2` 应被拒绝");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("static 初值需要 `bool`"),
        "错误码/消息不对：{stderr}"
    );
}

/// 未读 `const` 初值在声明处校验常量性：`foo()`、`2i64 + 3i64`、循环引用、`2 + 3`（类型已传播）都一致报错。
#[test]
fn unread_const_initializers_are_validated_at_declaration() {
    // 未读 const 调函数 → E-UNSUPPORTED（此前 --check 静默通过）
    let src = source(
        "const_unread_call_repair.man",
        "fn foo() i64 {\n    return 1i64\n}\nconst N: i64 = foo()\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "未读 `const N: i64 = foo()` 应被拒绝");
    assert!(
        stderr.contains("E-UNSUPPORTED")
            && stderr.contains("`const N` 的初值必须是常量")
            && stderr.contains("函数调用不是常量"),
        "错误码/消息不对：{stderr}"
    );

    // 未读 const 算术 → E-UNSUPPORTED（此前 --check 静默通过）
    let src = source(
        "const_unread_arith_repair.man",
        "const N: i64 = 2i64 + 3i64\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "未读 `const N: i64 = 2i64 + 3i64` 应被拒绝");
    assert!(
        stderr.contains("E-UNSUPPORTED")
            && stderr.contains("`const N` 的初值必须是常量")
            && stderr.contains("暂不支持算术/位运算常量表达式"),
        "错误码/消息不对：{stderr}"
    );

    // `const N: i64 = 2 + 3`：类型传播已修（不再 E-TYPE-MISMATCH），常量性仍如实 E-UNSUPPORTED；未读/读取一致。
    for (name, tail, read) in [
        (
            "const_add_unread_repair.man",
            "fn main() i64 {\n    return 0i64\n}\n",
            false,
        ),
        (
            "const_add_read_repair.man",
            "fn main() i64 {\n    print(\"@{N}\")\n    return 0i64\n}\n",
            true,
        ),
    ] {
        let src = source(name, &format!("const N: i64 = 2 + 3\n{tail}"));
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错（常量算术未支持）");
        assert!(
            stderr.contains("E-UNSUPPORTED") && stderr.contains("暂不支持算术/位运算常量表达式"),
            "{name} 应报常量算术 E-UNSUPPORTED：{stderr}"
        );
        assert!(
            !stderr.contains("E-TYPE-MISMATCH"),
            "{name} 不应再误报类型不匹配（字面量期望类型传播已修）：{stderr}"
        );
        // 读取路径不应重复报同一“初值必须是常量”诊断。
        let count = stderr.matches("的初值必须是常量").count();
        assert!(
            count <= 1,
            "{name} 读取时不应重复报同一诊断（实际 {count} 次）：{stderr}"
        );
        let _ = read;
    }

    // 未读循环引用：声明处就报（此前只在读取时 lower 才发现）
    let src = source(
        "const_cycle_unread_repair.man",
        "const A: i64 = B\nconst B: i64 = A\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "未读 const 循环引用应报错");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("循环引用"),
        "错误码/消息不对：{stderr}"
    );

    // 合法的未读 const（字面量/聚合/引用）不得被误报。
    let src = source(
        "const_valid_repair.man",
        "struct Pair { a: i64, b: i64 }\nconst N: i64 = 5\nconst BIG: [i64; 3] = [1i64, 2i64, 3i64]\nconst PAIR: Pair = Pair(7i64, 9i64)\nconst M: i64 = N\nstatic S: i64 = M\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "合法 const 不应报错：{stderr}");
}

/// 指针/原子/浮点的整数 0 零初始化仍合法（`static mut P: *mut u8 = 0`、`f64 = 0` 等），
/// 不能被新的 `None` 兜底误判为 `i32` 类型不匹配。
#[test]
fn zero_init_pointer_atomic_float_statics_still_pass() {
    let src = source(
        "zero_init_repair.man",
        "static mut PTR: *mut u8 = 0\nstatic mut F: f64 = 0\nconst P: *mut u8 = 0\nstatic B: bool = false\nstatic C: char = 'a'\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "零初始化指针/浮点与合法标量 static 应通过：{stderr}");

    // 非零整数给指针仍应报错（不能静默当零初始化）。
    let src = source(
        "ptr_nonzero_repair.man",
        "static mut PTR: *mut u8 = 1\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "`static mut PTR: *mut u8 = 1` 应被拒绝");
    assert!(
        stderr.contains("E-TYPE-MISMATCH"),
        "应报类型不匹配：{stderr}"
    );
}
