//! D66 H2：差分正确性 fuzz（Man O0/O2 vs C clang O0/O2，抓**静默错值**）。
//!
//! 设计（`docs/l7/fuzz-stress-plan.md` §5.1）：
//! - 生成**语义有定义**的纯整数/布尔/分支/循环程序（只用小常量 + 每步 `& 1023` 掩码，
//!   保证不溢出；除法除数恒非零；移位量 < 8；循环上界固定 → 必然终止）；
//! - 同一逻辑生成 Man 与等价 C（`long long` + `int main` 返回低 8 位）；
//! - 跑 Man `--run -O0` / `-O2`、C `clang -O0/-O2` 四个产物，**退出码必须完全一致**；
//! - 任何不一致 → 落盘 `tests/fuzz-regressions/` 供最小化。
//!
//! 默认每次 `check.cmd` 串行跑 `MAN_H2_CASES`（默认 10）例；夜间/发布前放大到 200。

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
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

/// 表达式 AST：同一份逻辑分别渲染 Man / C（避免两边各生成一次导致不等价）。
enum Expr {
    Var(usize),
    Lit(u64),
    Bin(&'static str, Box<Expr>, Box<Expr>),
    /// `(l / ((r & 7) + 1)) & 1023` —— 除数恒非零
    Div(Box<Expr>, Box<Expr>),
    /// `(l << (r & 7)) & 1023` —— 移位量合法且不溢出
    Shl(Box<Expr>, Box<Expr>),
}

fn hexpr(rng: &mut Rng, depth: u32, vars: usize) -> Expr {
    if depth == 0 || rng.chance(40) {
        return if rng.chance(55) {
            Expr::Var(rng.below(vars as u64) as usize)
        } else {
            Expr::Lit(rng.below(64))
        };
    }
    match rng.below(10) {
        0 => Expr::Div(
            Box::new(hexpr(rng, depth - 1, vars)),
            Box::new(hexpr(rng, depth - 1, vars)),
        ),
        1 => Expr::Shl(
            Box::new(hexpr(rng, depth - 1, vars)),
            Box::new(hexpr(rng, depth - 1, vars)),
        ),
        _ => {
            const OPS: [&str; 6] = ["+", "-", "*", "&", "|", "^"];
            let op = OPS[rng.below(OPS.len() as u64) as usize];
            Expr::Bin(
                op,
                Box::new(hexpr(rng, depth - 1, vars)),
                Box::new(hexpr(rng, depth - 1, vars)),
            )
        }
    }
}

impl Expr {
    fn man(&self) -> String {
        match self {
            Expr::Var(i) => format!("v{i}"),
            Expr::Lit(n) => format!("{n}i64"),
            Expr::Bin(op, l, r) => format!("(({} {op} {}) & 1023i64)", l.man(), r.man()),
            Expr::Div(l, r) => format!("(({} / (({} & 7i64) + 1i64)) & 1023i64)", l.man(), r.man()),
            Expr::Shl(l, r) => format!("(({} << ({} & 7i64)) & 1023i64)", l.man(), r.man()),
        }
    }
    fn c(&self) -> String {
        match self {
            Expr::Var(i) => format!("v{i}"),
            Expr::Lit(n) => format!("{n}LL"),
            Expr::Bin(op, l, r) => format!("(({} {op} {}) & 1023LL)", l.c(), r.c()),
            Expr::Div(l, r) => format!("(({} / (({} & 7LL) + 1LL)) & 1023LL)", l.c(), r.c()),
            Expr::Shl(l, r) => format!("(({} << ({} & 7LL)) & 1023LL)", l.c(), r.c()),
        }
    }
}

fn cond(rng: &mut Rng, vars: usize) -> (String, String) {
    const CMPS: [&str; 6] = ["<", "<=", ">", ">=", "==", "!="];
    let op = CMPS[rng.below(CMPS.len() as u64) as usize];
    let l = hexpr(rng, 2, vars);
    let r = hexpr(rng, 2, vars);
    (
        format!("{} {op} {}", l.man(), r.man()),
        format!("{} {op} {}", l.c(), r.c()),
    )
}

struct Gen {
    man: String,
    c: String,
    vars: usize,
    counters: usize,
}

impl Gen {
    fn new(rng: &mut Rng) -> Self {
        let vars = 2 + rng.below(3) as usize;
        let counters = 1 + rng.below(3) as usize;
        let mut g = Gen {
            man: String::new(),
            c: String::new(),
            vars,
            counters,
        };
        for i in 0..vars {
            let init = rng.below(16);
            g.man
                .push_str(&format!("    let mut v{i}: i64 = {init}i64\n"));
            g.c.push_str(&format!("    long long v{i} = {init};\n"));
        }
        for i in 0..counters {
            g.man.push_str(&format!("    let mut c{i}: i64 = 0i64\n"));
            g.c.push_str(&format!("    long long c{i} = 0;\n"));
        }
        g
    }

    fn stmts(&mut self, rng: &mut Rng, depth: u32) {
        let count = 1 + rng.below(4);
        for _ in 0..count {
            match rng.below(10) {
                // 赋值
                0..=5 => {
                    let i = rng.below(self.vars as u64) as usize;
                    let e = hexpr(rng, 3, self.vars);
                    self.man.push_str(&format!("    v{i} = {}\n", e.man()));
                    self.c.push_str(&format!("    v{i} = {};\n", e.c()));
                }
                // if / else
                6..=7 => {
                    let (m, c) = cond(rng, self.vars);
                    self.man.push_str(&format!("    if {m} {{\n"));
                    self.c.push_str(&format!("    if ({c}) {{\n"));
                    if depth > 0 {
                        self.stmts(rng, depth - 1);
                    } else {
                        let i = rng.below(self.vars as u64) as usize;
                        let e = hexpr(rng, 1, self.vars);
                        self.man.push_str(&format!("        v{i} = {}\n", e.man()));
                        self.c.push_str(&format!("        v{i} = {};\n", e.c()));
                    }
                    self.man.push_str("    }\n");
                    self.c.push_str("    }\n");
                    if rng.chance(40) {
                        self.man.push_str("    else {\n");
                        self.c.push_str("    else {\n");
                        if depth > 0 {
                            self.stmts(rng, depth - 1);
                        }
                        self.man.push_str("    }\n");
                        self.c.push_str("    }\n");
                    }
                }
                // while（固定上界 + 自增计数器；嵌套循环也必然终止）
                _ => {
                    let k = rng.below(self.counters as u64) as usize;
                    let bound = 1 + rng.below(3);
                    self.man
                        .push_str(&format!("    while c{k} < {bound}i64 {{\n"));
                    self.c.push_str(&format!("    while (c{k} < {bound}) {{\n"));
                    if depth > 0 {
                        self.stmts(rng, depth - 1);
                    }
                    self.man.push_str(&format!("        c{k} = c{k} + 1i64\n"));
                    self.c.push_str(&format!("        c{k} = c{k} + 1;\n"));
                    self.man.push_str("    }\n");
                    self.c.push_str("    }\n");
                }
            }
        }
    }

    fn finish(mut self) -> (String, String) {
        // 生成器用了除法/移位 → 有检查算术，必须带 panic handler
        let mut man = String::from(
            "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n",
        );
        man.push_str(&self.man);
        man.push_str("    return v0 & 255i64\n}\n");
        let mut c = String::from("int main(void) {\n");
        c.push_str(&self.c);
        c.push_str("    return (int)(v0 & 255LL);\n}\n");
        self.man.clear();
        self.c.clear();
        (man, c)
    }
}

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("man-h2-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// 跑一个命令，返回退出码；超时 20s 或启动失败返回 None。
fn run_code(cmd: &mut Command) -> Option<i32> {
    let mut child = cmd
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait().ok()? {
            Some(status) => return status.code(),
            None => {
                if start.elapsed() > Duration::from_secs(20) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }
}

fn record_failure(seed: u64, man_src: &str, c_src: &str) {
    let reg = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fuzz-regressions");
    let _ = std::fs::create_dir_all(&reg);
    let _ = std::fs::write(reg.join(format!("h2_seed_{seed}.man")), man_src);
    let _ = std::fs::write(reg.join(format!("h2_seed_{seed}.c")), c_src);
}

fn run_h2(cases: u64) {
    let Some(clang) = find_tool("clang") else {
        eprintln!("跳过 H2：PATH 里没有 clang");
        return;
    };
    let dir = temp_dir();
    let mut failures: Vec<String> = Vec::new();
    // R11：`MAN_H2_SEED_BASE`（默认 0）——种子取 `base..base+cases`，便于夜间随机起点（`scripts/fuzz-long.ps1`
    // 默认取当前 Unix 秒模 1e6 作 base；传 `-H2SeedBase N` 可复现）。H2 常驻随机种子另见 conformance
    // `man_vs_c_random_seed_differential_is_resident`（4 个非顺序种子 × 十路）。
    let base: u64 = std::env::var("MAN_H2_SEED_BASE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    for i in 0..cases {
        let seed = base.wrapping_add(i);
        let mut rng = Rng::new(seed.wrapping_mul(0x2545_F491_4F6C_DD1D).wrapping_add(7));
        let mut gen = Gen::new(&mut rng);
        let depth = rng.below(3) as u32;
        gen.stmts(&mut rng, depth);
        let (man_src, c_src) = gen.finish();
        let man_path = dir.join(format!("h2_{seed}.man"));
        let c_path = dir.join(format!("h2_{seed}.c"));
        std::fs::write(&man_path, &man_src).expect("写 man");
        std::fs::write(&c_path, &c_src).expect("写 c");

        // 1) 语义层必须过（生成器 bug 会在这里暴露）
        let check = run_code(Command::new(lanc()).arg("--check").arg(&man_path));
        if check != Some(0) {
            failures.push(format!(
                "seed={seed} Man --check 失败（退出码 {check:?}）\n--- man ---\n{man_src}"
            ));
            record_failure(seed, &man_src, &c_src);
            continue;
        }

        // 2) Man O0 / O2
        let man_o0 = run_code(Command::new(lanc()).args(["--run", "-O0"]).arg(&man_path));
        let man_o2 = run_code(Command::new(lanc()).args(["--run", "-O2"]).arg(&man_path));

        // 3) C clang -O0 / -O2
        let c_o0 = dir.join(format!("h2_{seed}_o0.exe"));
        let c_o2 = dir.join(format!("h2_{seed}_o2.exe"));
        let mut results: Vec<Option<i32>> = vec![man_o0, man_o2];
        for (opt, exe) in [("-O0", &c_o0), ("-O2", &c_o2)] {
            let built = run_code(
                Command::new(&clang)
                    .arg(opt)
                    .arg(&c_path)
                    .arg("-o")
                    .arg(exe),
            );
            if built != Some(0) {
                failures.push(format!(
                    "seed={seed} C 编译失败（clang {opt} 退出码 {built:?}）\n--- c ---\n{c_src}"
                ));
                record_failure(seed, &man_src, &c_src);
                break;
            }
            results.push(run_code(&mut Command::new(exe)));
        }
        if results.len() != 4 {
            continue;
        }
        let first = results[0];
        if first.is_none() || results.iter().any(|r| *r != first) {
            failures.push(format!(
                "seed={seed} 四路退出码不一致：Man(-O0)={:?} Man(-O2)={:?} C(-O0)={:?} C(-O2)={:?}\n--- man ---\n{man_src}\n--- c ---\n{c_src}",
                results[0], results[1], results[2], results[3]
            ));
            record_failure(seed, &man_src, &c_src);
        }
        for p in [&man_path, &c_path, &c_o0, &c_o2] {
            let _ = std::fs::remove_file(p);
        }
    }
    assert!(
        failures.is_empty(),
        "H2 差分失败 {} / {cases} 例（Man O0/O2 与 C O0/O2 退出码必须一致）：\n\n{}",
        failures.len(),
        failures.join("\n\n========\n\n")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 每次 `check.cmd` 串行跑的 H2 子集（默认 10 例；`MAN_H2_CASES` 可放大；R11 起 `MAN_H2_SEED_BASE` 可换起始种子）。
#[test]
#[ignore]
fn fuzz_h2_differential_smoke() {
    let cases: u64 = std::env::var("MAN_H2_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(10);
    run_h2(cases);
}

/// 夜间/发布前跑：默认 200 例（每例要起 2 次 Man 编译 + 2 次 clang，成本高）；`cargo test -p lanc --test fuzz_h2 -- --ignored`；`MAN_H2_CASES` 可放大。
#[test]
#[ignore]
fn fuzz_h2_differential_long() {
    let cases: u64 = std::env::var("MAN_H2_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    run_h2(cases);
}
