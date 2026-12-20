//! D66 H3：规模压力（定红线、记录基线，不追求无限）。
//!
//! 场景（`docs/l7/fuzz-stress-plan.md` §6）：
//! 1. **10,000 个函数** —— 前端/检查/降级/IR 的线性度；
//! 2. **10,000 字段的 struct** —— 布局与类型表的规模；
//! 3. **100,000 行单函数** —— parser/HIR 的内存与速度；
//! 4. **200 层嵌套** —— 递归深度，不允许栈溢出。
//!
//! 每例跑 `lanc --emit-ir`（前端 + MIR + LLVM IR 文本；不调 LLVM），记录**耗时**与
//! **峰值工作集**（`tasklist` 轮询近似）。红线见 §6 表；超预算记录基线/优化项，
//! 但**崩溃/栈溢出/挂死一律失败**。
//!
//! 不进门禁：`cargo test -p lanc --test stress_h3 -- --ignored --test-threads=1 --nocapture`
//! （`scripts/stress-h3.ps1`）；`MAN_H3_SCALE` 可整体缩放规模做快速验证。

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn scale() -> f64 {
    std::env::var("MAN_H3_SCALE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1.0)
}

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("man-h3-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

const PANIC_HANDLER: &str = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\n";

fn gen_many_functions(n: usize) -> String {
    let mut s = String::with_capacity(n * 48 + 256);
    s.push_str(PANIC_HANDLER);
    for i in 0..n {
        s.push_str(&format!(
            "fn f{i}(x: i64) i64 {{\n    return x + {i}i64\n}}\n"
        ));
    }
    s.push_str("fn main() i64 {\n    return f0(1i64) - 1i64\n}\n");
    s
}

fn gen_wide_struct(n: usize) -> String {
    let mut s = String::with_capacity(n * 16 + 256);
    s.push_str(PANIC_HANDLER);
    s.push_str("struct S {\n");
    for i in 0..n {
        s.push_str(&format!("    f{i}: i64,\n"));
    }
    s.push_str("}\n\nfn main() i64 {\n    return 0i64\n}\n");
    s
}

fn gen_long_function(lines: usize) -> String {
    let mut s = String::with_capacity(lines * 32 + 256);
    s.push_str(PANIC_HANDLER);
    s.push_str("fn main() i64 {\n");
    for i in 0..lines {
        s.push_str(&format!("    let v{i}: i64 = {i}i64\n"));
    }
    s.push_str("    return v0\n}\n");
    s
}

/// B2-R7（GAP-25 第九刀）：**多块 + 多局部**（每个 `+` 带溢出检查 → 约 1 块/行）——H3 抓到 verify 活跃性/
/// borrow may-def 的 O(blocks × locals) 回归（readall 4k：*--check* 6.07s → 修复后 ~0.48s；40k 曾 >600s）。
fn gen_many_blocks(n: usize) -> String {
    let mut s = String::with_capacity(n * 40 + 512);
    s.push_str(PANIC_HANDLER);
    s.push_str("fn main() i64 {\n");
    for i in 0..n {
        s.push_str(&format!("    let v{i}: i64 = {i}i64\n"));
    }
    s.push_str("    let mut sum: i64 = 0i64\n");
    for i in 0..n {
        s.push_str(&format!("    sum = sum + v{i}\n"));
    }
    s.push_str("    return sum - 0i64\n}\n");
    s
}

fn gen_deep_nesting(depth: usize) -> String {
    let mut s = String::with_capacity(depth * 32 + 256);
    s.push_str(PANIC_HANDLER);
    s.push_str("fn main() i64 {\n");
    for i in 0..depth {
        for _ in 0..i {
            s.push_str("    ");
        }
        s.push_str("if 1i64 > 0i64 {\n");
    }
    for _ in 0..depth {
        s.push_str("    ");
    }
    s.push_str("let _ = 1i64\n");
    for i in (0..depth).rev() {
        for _ in 0..i {
            s.push_str("    ");
        }
        s.push_str("}\n");
    }
    s.push_str("    return 0i64\n}\n");
    s
}

/// 当前进程工作集（KB → B）；进程不存在返回 None。
fn current_ws(pid: u32) -> Option<u64> {
    let out = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .output()
        .ok()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout.lines().next()?;
    let mem = line.split("\",\"").last()?.trim_matches('"');
    let kb: u64 = mem
        .replace(',', "")
        .replace(" KB", "")
        .replace(" K", "")
        .trim()
        .parse()
        .ok()?;
    Some(kb * 1024)
}

struct Measured {
    exit: Option<i32>,
    elapsed: Duration,
    peak_ws: u64,
}

/// 跑 `lanc --emit-ir <src>`（IR 到 stdout），轮询峰值工作集；总超时 600s。
fn run_measured(src: &std::path::Path) -> Measured {
    let mut child = Command::new(lanc())
        .arg("--emit-ir")
        .arg(src)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("启动 lanc");
    let start = Instant::now();
    let mut peak_ws = 0u64;
    loop {
        match child.try_wait().expect("wait") {
            Some(status) => {
                return Measured {
                    exit: status.code(),
                    elapsed: start.elapsed(),
                    peak_ws,
                };
            }
            None => {
                if let Some(ws) = current_ws(child.id()) {
                    peak_ws = peak_ws.max(ws);
                }
                if start.elapsed() > Duration::from_secs(600) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Measured {
                        exit: None,
                        elapsed: start.elapsed(),
                        peak_ws,
                    };
                }
                std::thread::sleep(Duration::from_millis(150));
            }
        }
    }
}

struct Case {
    name: &'static str,
    source: String,
}

fn run_h3() {
    let dir = temp_dir();
    let k = scale();
    let cases = vec![
        Case {
            name: "10k-functions",
            source: gen_many_functions((10_000.0 * k) as usize),
        },
        Case {
            name: "10k-fields-struct",
            source: gen_wide_struct((10_000.0 * k) as usize),
        },
        Case {
            name: "100k-lines-fn",
            source: gen_long_function((100_000.0 * k) as usize),
        },
        Case {
            name: "200-deep-nesting",
            source: gen_deep_nesting((200.0 * k) as usize),
        },
        Case {
            name: "many-blocks-4k",
            source: gen_many_blocks((4_000.0 * k) as usize),
        },
    ];
    let mut report = String::new();
    for case in &cases {
        let src = dir.join(format!("{}.man", case.name));
        std::fs::write(&src, &case.source).expect("写压测源文件");
        let m = run_measured(&src);
        let secs = m.elapsed.as_secs_f64();
        let mb = m.peak_ws as f64 / (1024.0 * 1024.0);
        let line = format!(
            "H3 {}: exit={:?} elapsed={:.2}s peak_ws={:.1}MB src={}B",
            case.name,
            m.exit,
            secs,
            mb,
            case.source.len()
        );
        println!("{line}");
        report.push_str(&line);
        report.push('\n');
        // 红线（硬）：不许 panic(101)/超时/栈溢出；耗时 >600s 已在 run_measured 里判超时。
        assert!(
            matches!(m.exit, Some(0) | Some(1)),
            "{} 崩溃或超时（只允许 0/1，禁止 101/超时）：exit={:?} elapsed={:.2}s",
            case.name,
            m.exit,
            secs
        );
        // 目标红线（软）：超出只在报告里记录，不失败（§6 规定记录基线/优化项）。
        let (target_s, target_mb) = match case.name {
            "10k-functions" => (10.0, 1024.0),
            "10k-fields-struct" => (10.0, 512.0),
            "100k-lines-fn" => (10.0, 2048.0),
            "many-blocks-4k" => (10.0, 1024.0),
            _ => (2.0, 256.0),
        };
        if secs > target_s || mb > target_mb {
            let over = format!(
                "OVER-BUDGET {}: {:.2}s/{:.0}MB vs 目标 {:.0}s/{:.0}MB（记录为优化项）",
                case.name, secs, mb, target_s, target_mb
            );
            println!("{over}");
            report.push_str(&over);
            report.push('\n');
            // B2-R7：scale=1.0 的预算改为**硬红线**——H3 此前对 100k 行函数 42.5s 只打印 OVER-BUDGET、
            // 测试仍通过，O(n²) 回归静默漏过；现在超预算即失败（记录为回归）。scale≠1.0 仍只记录。
            if (k - 1.0).abs() < 1e-9 {
                panic!(
                    "H3 预算超限（scale=1.0 硬红线）：{} {:.2}s/{:.0}MB > 目标 {:.0}s/{:.0}MB",
                    case.name, secs, mb, target_s, target_mb
                );
            }
        }
        let _ = std::fs::remove_file(&src);
    }
    let _ = std::fs::remove_dir_all(&dir);
    // 报告落盘到系统 TEMP（不进仓库），方便复制到 21 章/§6 基线表。
    let report_path = std::env::temp_dir().join("man-h3-report.txt");
    if let Ok(mut f) = std::fs::File::create(&report_path) {
        let _ = f.write_all(report.as_bytes());
    }
    println!("H3 report: {}", report_path.display());
}

/// H3 压测（慢；不进 `check.cmd`）。`cargo test -p lanc --test stress_h3 -- --ignored --nocapture`
#[test]
#[ignore]
fn stress_h3_long() {
    run_h3();
}
