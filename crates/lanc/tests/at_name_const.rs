//! GL-04f（GAP-19 条件 1）：`@name` 亦取顶层 `const`（13 章：取局部/常量）。
//!
//! 语义（2027-01-01）：
//! - `@NAME` 解析顺序：局部/参数 → 顶层 `const` → `use` 导入的 const（与 `@{NAME}` 一致）；
//! - 前向引用可用（const 前置登记）；局部遮蔽 const 时取局部；使用普通 `@name` 纯插值；
//! - 类型矩阵同 `@{NAME}`：整数/浮点/`bool`/`str`/`&str`/`String`/`char`/裸指针可用；
//!   数组/聚合等仍 `E-FORMAT-TYPE`；未定义名仍 `E-RESOLVE-UNDEFINED`；
//! - `print`/`format`/`format_into` 共用；O0/O2 一致。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-atconst-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-atconst-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_args(tag: &str, body: &str, extra: &[&str]) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = target_home(tag);
    let mut args: Vec<&str> = extra.to_vec();
    args.push("--run");
    args.push(p.to_str().expect("utf8"));
    let out = Command::new(lanc())
        .args(&args)
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --run");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn run(tag: &str, body: &str) -> (Option<i32>, String, String) {
    run_args(tag, body, &[])
}

fn check(tag: &str, body: &str) -> (Option<i32>, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = target_home(tag);
    let out = Command::new(lanc())
        .args(["--check", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --check");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// 顶层 const（含声明在 main 之后的前向引用）、局部遮蔽、`format`/`format_into`、O2 一致。
#[test]
fn at_name_accepts_top_level_consts_and_shadowing() {
    let body = r#"
fn main() i64 {
    print("n=@N s=@S b=@B c=@C f=@F late=@LATE\n")
    let N: i64 = 7i64
    print("shadow=@N\n")
    let g: String = format("f=@N/@S")
    print("@{g}\n")
    let mut buf: [u8; 32] = [0u8; 32]
    let r: Result<usize, usize> = format_into(&mut buf, "b=@N")
    let k = match r {
        Result::Ok(k) => k,
        Result::Err(k) => k,
    }
    print("k=@{k}\n")
    return 0i64
}
const N: i64 = 5i64
const S: &str = "hi"
const B: bool = true
const C: char = 'A'
const F: f64 = 1.5f64
const LATE: i64 = 9i64
"#;
    let (c, out, err) = run("pos", body);
    assert_eq!(c, Some(0), "@const 程序应成功：{out}{err}");
    assert!(
        out.contains("n=5 s=hi b=true c=A f=1.5 late=9"),
        "const 各类型 `@name` 输出不对：{out:?}"
    );
    assert!(out.contains("shadow=7"), "局部遮蔽 const 应取局部：{out:?}");
    assert!(out.contains("f=7/hi"), "format sink 不对：{out:?}");
    assert!(out.contains("k=3"), "format_into sink 不对：{out:?}");

    let (c2, out2, err2) = run_args("pos_o2", body, &["-O2"]);
    assert_eq!(c2, Some(0), "-O2 @const 程序应成功：{out2}{err2}");
    assert!(
        out2.contains("n=5 s=hi b=true c=A f=1.5 late=9") && out2.contains("shadow=7"),
        "-O2 输出不对：{out2:?}"
    );
}

/// 类型矩阵与诊断：数组 const → `E-FORMAT-TYPE`；未定义名 → `E-RESOLVE-UNDEFINED`（help 提顶层 const）。
#[test]
fn at_name_const_type_matrix_and_diagnostics() {
    let (c, err) = check(
        "arr_const",
        "const ARR: [i64; 2] = [1i64, 2i64]\nfn main() i64 {\n    print(\"@{ARR}\\n\")\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(1), "数组 const 应报 E-FORMAT-TYPE：{err}");
    assert!(
        err.contains("E-FORMAT-TYPE"),
        "数组 const 应报 E-FORMAT-TYPE：{err}"
    );

    let (c, err) = check(
        "missing",
        "fn main() i64 {\n    print(\"@MISSING\\n\")\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(1), "未定义 @name 应报错：{err}");
    assert!(
        err.contains("E-RESOLVE-UNDEFINED") && err.contains("顶层 `const`"),
        "未定义 @name 诊断应提顶层 const：{err}"
    );
}
