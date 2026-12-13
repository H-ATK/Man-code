//! D66 H1：结构化语法 fuzz（确定性生成器，非覆盖率 fuzz）。
//!
//! 目标（`docs/l7/fuzz-stress-plan.md` §4）：
//! - 生成**类型大体正确**的 Man 程序：`if` / `while` / 嵌套块 / 函数 / 算术表达式；
//! - 混入非法 token / 未配对括号 / 超长标识符，练 parser 与检查器的**错误恢复**；
//! - 每个用例跑 `lanc --check`，退出码只允许 0/1/2；**101（panic）/ 超时 / 挂死一律失败**。
//!
//! 默认每次 `check.cmd` 跑 `MAN_H1_CASES`（默认 200）个高质用例；
//! 夜间/发布前用 `scripts/fuzz-long.ps1` 或 `MAN_H1_CASES=2000 cargo test ... --ignored` 放大。

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

/// xorshift64*：确定性，无外部依赖。
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

fn ident(rng: &mut Rng) -> String {
    // 偶尔给超长标识符：练 lexer/诊断的长度边界
    let len = if rng.chance(3) { 120 } else { 3 };
    let mut s = String::with_capacity(len + 1);
    s.push('v');
    for _ in 0..len {
        let c = (b'a' + rng.below(26) as u8) as char;
        s.push(c);
    }
    s
}

fn expr(rng: &mut Rng, depth: u32, names: &[String]) -> String {
    if depth == 0 || rng.chance(35) {
        if rng.chance(50) {
            return format!("{}i64", rng.below(1000));
        }
        let name = &names[rng.below(names.len() as u64) as usize];
        return name.clone();
    }
    const OPS: [&str; 10] = ["+", "-", "*", "/", "%", "&", "|", "^", "<<", ">>"];
    let op = OPS[rng.below(OPS.len() as u64) as usize];
    format!(
        "({} {} {})",
        expr(rng, depth - 1, names),
        op,
        expr(rng, depth - 1, names)
    )
}

fn cond(rng: &mut Rng, names: &[String]) -> String {
    const OPS: [&str; 6] = ["<", "<=", ">", ">=", "==", "!="];
    let op = OPS[rng.below(OPS.len() as u64) as usize];
    format!("({} {} {})", expr(rng, 1, names), op, expr(rng, 1, names))
}

fn indent(out: &mut String, level: usize) {
    for _ in 0..level {
        out.push_str("    ");
    }
}

/// 生成一段语句（可能嵌套 `if` / `while`）；`depth` 限制嵌套深度，避免生成太慢。
fn stmts(rng: &mut Rng, depth: u32, level: usize, names: &mut Vec<String>, out: &mut String) {
    let count = 1 + rng.below(4);
    for _ in 0..count {
        match rng.below(10) {
            // let 绑定（把新名字加入作用域）
            0..=2 => {
                let name = ident(rng);
                indent(out, level);
                out.push_str(&format!(
                    "let mut {}: i64 = {}\n",
                    name,
                    expr(rng, 2, names)
                ));
                names.push(name);
            }
            // 赋值
            3..=5 => {
                if !names.is_empty() {
                    let name = names[rng.below(names.len() as u64) as usize].clone();
                    indent(out, level);
                    out.push_str(&format!("{} = {}\n", name, expr(rng, 2, names)));
                }
            }
            // if / else（嵌套块）
            6..=7 => {
                indent(out, level);
                out.push_str(&format!("if {} {{\n", cond(rng, names)));
                if depth > 0 {
                    stmts(rng, depth - 1, level + 1, names, out);
                } else {
                    indent(out, level + 1);
                    out.push_str("let _ = 1i64\n");
                }
                indent(out, level);
                out.push_str("}\n");
                if rng.chance(40) {
                    indent(out, level);
                    out.push_str("else {\n");
                    if depth > 0 {
                        stmts(rng, depth - 1, level + 1, names, out);
                    }
                    indent(out, level);
                    out.push_str("}\n");
                }
            }
            // while：用新计数器 + 固定上界，保证能结束（虽然只 --check）
            8 => {
                let counter = ident(rng);
                indent(out, level);
                out.push_str(&format!("let mut {}: i64 = 0i64\n", counter));
                indent(out, level);
                out.push_str(&format!("while {} < {}i64 {{\n", counter, 1 + rng.below(4)));
                indent(out, level + 1);
                out.push_str(&format!("{} = {} + 1i64\n", counter, counter));
                if depth > 0 {
                    stmts(rng, depth - 1, level + 1, names, out);
                }
                indent(out, level);
                out.push_str("}\n");
            }
            // 调用局部 helper / 丢弃表达式
            _ => {
                indent(out, level);
                out.push_str(&format!("let _ = h0({})\n", expr(rng, 2, names)));
            }
        }
    }
}

fn gen_program(rng: &mut Rng) -> String {
    let mut out = String::new();
    // 可选：错误 token 注入（30%）
    if rng.chance(15) {
        out.push_str(&format!("#[bogus_attr({})]\n", rng.below(9)));
    }
    out.push_str("fn h0(x: i64) i64 {\n");
    let mut helper_names = vec!["x".to_string()];
    for _ in 0..(1 + rng.below(3)) {
        let name = ident(rng);
        out.push_str(&format!(
            "    let mut {}: i64 = {}\n",
            name,
            expr(rng, 2, &helper_names)
        ));
        helper_names.push(name);
    }
    out.push_str(&format!(
        "    return {}\n}}\n\n",
        expr(rng, 3, &helper_names)
    ));

    // 可选：enum/struct 声明，练类型层
    if rng.chance(25) {
        out.push_str("struct S {\n    a: i64,\n    b: [i64; 2],\n}\n\n");
        out.push_str("enum E {\n    A,\n    B(i64),\n}\n\n");
    }

    out.push_str("fn main() i64 {\n");
    let mut names = vec!["x".to_string()];
    let depth = rng.below(5) as u32;
    stmts(rng, depth, 1, &mut names, &mut out);
    out.push_str("    return 0i64\n}\n");

    // 错误注入：未配对括号 / 分号 / 乱码 token（练错误恢复）
    if rng.chance(30) {
        match rng.below(5) {
            0 => out.push_str("}\n"),
            1 => out.push_str("let broken = (\n"),
            2 => out.push_str("fn unterminated(\n"),
            3 => out.push_str(";\n"),
            _ => out.push_str("@@@\n"),
        }
    }
    out
}

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("man-h1-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// 跑一个用例；返回 (退出码, stderr)。超过 5s 视为挂死。
fn run_check(path: &PathBuf) -> (Option<i32>, String) {
    let mut child = Command::new(lanc())
        .arg("--check")
        .arg(path)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("启动 lanc --check");
    let start = Instant::now();
    loop {
        match child.try_wait().expect("wait") {
            Some(status) => {
                let mut err = String::new();
                if let Some(mut pipe) = child.stderr.take() {
                    use std::io::Read;
                    let _ = pipe.read_to_string(&mut err);
                }
                return (status.code(), err);
            }
            None => {
                if start.elapsed() > Duration::from_secs(5) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return (None, "TIMEOUT (>5s)".to_string());
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }
}

fn run_h1(cases: u64) {
    let dir = temp_dir();
    let mut failures: Vec<String> = Vec::new();
    for seed in 0..cases {
        let mut rng = Rng::new(seed.wrapping_mul(2_654_435_761).wrapping_add(0x1234_5678));
        let program = gen_program(&mut rng);
        let path = dir.join(format!("h1_{seed}.man"));
        std::fs::write(&path, &program).expect("写 fuzz 用例");
        let (code, err) = run_check(&path);
        let ok = matches!(code, Some(0) | Some(1) | Some(2));
        if !ok {
            failures.push(format!(
                "seed={seed} exit={code:?}\n--- stderr ---\n{err}\n--- source ---\n{program}"
            ));
            // 失败用例落盘（小文件），后续最小化后进 `tests/fuzz-regressions/`
            let reg = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests")
                .join("fuzz-regressions");
            let _ = std::fs::create_dir_all(&reg);
            let _ = std::fs::write(reg.join(format!("h1_seed_{seed}.man")), &program);
        }
        let _ = std::fs::remove_file(&path);
    }
    assert!(
        failures.is_empty(),
        "H1 结构化 fuzz 失败 {} / {cases} 例（只允许退出码 0/1/2，禁止 panic/超时）：\n\n{}",
        failures.len(),
        failures.join("\n\n========\n\n")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 每次 `check.cmd` 跑的 H1 子集（默认 120 例；`MAN_H1_CASES` 可放大）。
#[test]
#[ignore]
fn fuzz_h1_structural_smoke() {
    let cases: u64 = std::env::var("MAN_H1_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(120);
    run_h1(cases);
}

/// 夜间/发布前跑：2000 例。`cargo test -p lanc --test fuzz_h1 -- --ignored`。
#[test]
#[ignore]
fn fuzz_h1_structural_long() {
    let cases: u64 = std::env::var("MAN_H1_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2000);
    run_h1(cases);
}
