//! GAP-13 / 主线新一批 R20：**真实负载基准**（排序 / HashMap / 字节解析 / 文本构建 / 矩阵乘 / 分配 churn）。
//!
//! 规则（01 §4.3 / D73–D75 / GAP-13）：证据必须是**真实负载**，不许微基准充数；Man 与 C 基线同算法、同数据、
//! 同确定性校验和（`CHECKSUM=...`），逐位一致才算数；性能目标 = **与 C 同量级**，不承诺全面超越。
//!
//! 本文件（进 `scripts\check.cmd`）只验证**正确性/可复现性/负载目录契约**，不设时间阈值（计时证据由
//! `scripts\real-bench.ps1` 采集到 `docs/l9.5/real-bench-report.json`，避免机器负载导致假警报）：
//! - 6 个 Man 负载：`lanc --check` 通过、`lanc -O2` 构建、运行输出 == `bench/real/workloads.json` 的
//!   `expected_checksum`、两次运行逐字节一致；
//! - C 基线（若找到 clang）：`clang -O2` 构建、运行输出与 Man **相同**（无 clang 环境跳过，仅打提示）；
//! - 目录契约：≥6 个负载、覆盖 sort/hashmap/parse/text/numeric/alloc、Man/C 源都在、规模字段非空、
//!   报告 `docs/l9.5/real-bench-report.json` 结构与“全部校验和一致”标记。
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .canonicalize()
        .expect("定位仓库根")
}

fn home(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-real-bench-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn run_capture(mut cmd: Command) -> (Option<i32>, String, String) {
    let out = cmd.output().expect("启动子进程");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn find_clang() -> Option<PathBuf> {
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Ok(llvm) = std::env::var("MAN_LLVM") {
        cands.push(Path::new(&llvm).join("bin").join("clang.exe"));
        cands.push(Path::new(&llvm).join("bin").join("clang"));
    }
    cands.push(PathBuf::from(r"C:\Users\20823\llvm\bin\clang.exe"));
    for c in cands {
        if c.is_file() {
            return Some(c);
        }
    }
    // PATH 里的 clang
    let ok = Command::new("clang")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if ok {
        return Some(PathBuf::from("clang"));
    }
    None
}

/// 读 `bench/real/workloads.json`（不引第三方 JSON 依赖：仓库测试只用 std；这里用最小解析：
/// 逐对象抓 `name`/`kind`/`man`/`c`/`scale`/`expected_checksum` 字段）。返回 (字段表行)。
fn load_catalog(root: &Path) -> Vec<Vec<(String, String)>> {
    let text = std::fs::read_to_string(root.join("bench").join("real").join("workloads.json"))
        .expect("读 bench/real/workloads.json");
    let mut rows: Vec<Vec<(String, String)>> = Vec::new();
    let mut cur: Option<Vec<(String, String)>> = None;
    for line in text.lines() {
        let l = line.trim();
        for key in ["name", "kind", "man", "c", "scale", "expected_checksum"] {
            let pat = format!("\"{key}\": \"");
            if let Some(rest) = l.strip_prefix(&pat) {
                if let Some(v) = rest.strip_suffix("\",") {
                    if key == "name" {
                        if let Some(r) = cur.take() {
                            rows.push(r);
                        }
                        cur = Some(Vec::new());
                    }
                    cur.as_mut()
                        .expect("workload 字段")
                        .push((key.to_string(), v.to_string()));
                } else if let Some(v) = rest.strip_suffix('"') {
                    cur.as_mut()
                        .expect("workload 字段")
                        .push((key.to_string(), v.to_string()));
                }
            }
        }
    }
    if let Some(r) = cur.take() {
        rows.push(r);
    }
    rows
}

fn field<'a>(row: &'a [(String, String)], key: &str) -> &'a str {
    row.iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
        .unwrap_or_else(|| panic!("workloads.json 缺字段 {key}"))
}

/// 6 个真实负载：Man `--check` / `-O2` 构建 / 运行 == 目录期望校验和 / 两次运行一致；C 若可用必须同输出。
#[test]
fn real_workloads_match_expected_checksums_and_c_baseline() {
    let root = repo_root();
    let dir = home("run");
    let lanc = env!("CARGO_BIN_EXE_lanc");
    let catalog = load_catalog(&root);
    assert!(
        catalog.len() >= 6,
        "真实负载至少 6 个（排序/HashMap/解析/文本/数值/分配），实际 {}",
        catalog.len()
    );
    let clang = find_clang();
    if clang.is_none() {
        eprintln!("[real-bench] 未找到 clang：跳过 C 基线对照（仅校验 Man 校验和；CI 无 clang 时同样跳过）");
    }
    for row in &catalog {
        let name = field(row, "name");
        let man = root.join(field(row, "man"));
        let csrc = root.join(field(row, "c"));
        let expected = field(row, "expected_checksum");
        assert!(man.is_file(), "[{name}] 缺 Man 源 {:?}", man);
        assert!(csrc.is_file(), "[{name}] 缺 C 源 {:?}", csrc);
        // 1) --check 必须通过
        let (code, out, err) = run_capture({
            let mut c = Command::new(lanc);
            c.arg("--check").arg(&man);
            c
        });
        assert_eq!(code, Some(0), "[{name}] --check 应通过：{out}{err}");
        // 2) -O2 构建
        let exe: PathBuf = dir.join(format!("{name}.exe"));
        let (bcode, bout, berr) = run_capture({
            let mut c = Command::new(lanc);
            c.arg("-O2").arg("-o").arg(&exe).arg(&man);
            c
        });
        assert_eq!(bcode, Some(0), "[{name}] -O2 构建失败：{bout}{berr}");
        assert!(exe.is_file(), "[{name}] 未生成可执行文件 {:?}", exe);
        // 3) 运行两次：== 期望校验和，且两次一致（确定性）
        let (r1, o1, e1) = run_capture({
            let mut c = Command::new(&exe);
            c.env("MAN_HOME", dir.join("man-home"));
            c
        });
        assert_eq!(r1, Some(0), "[{name}] 运行应 exit 0：{o1}{e1}");
        let o1 = o1.trim().to_string();
        assert_eq!(o1, expected, "[{name}] Man 输出校验和应等于目录期望");
        assert!(
            o1.starts_with("CHECKSUM="),
            "[{name}] 输出应为 CHECKSUM=...：{o1}"
        );
        let (r2, o2, e2) = run_capture({
            let mut c = Command::new(&exe);
            c.env("MAN_HOME", dir.join("man-home"));
            c
        });
        assert_eq!(r2, Some(0), "[{name}] 第二次运行应 exit 0：{o2}{e2}");
        assert_eq!(o1, o2.trim(), "[{name}] 两次运行输出应逐字节一致（确定性）");
        // 4) C 基线：同算法/同数据 → 必须同校验和
        if let Some(ref cl) = clang {
            let cexe: PathBuf = dir.join(format!("{name}.c.exe"));
            let (cc, cout, cerr) = run_capture({
                let mut c = Command::new(cl);
                c.arg("-O2").arg("-o").arg(&cexe).arg(&csrc);
                c
            });
            assert_eq!(cc, Some(0), "[{name}] C 基线编译失败：{cout}{cerr}");
            let (cr, co, ce) = run_capture(Command::new(&cexe));
            assert_eq!(cr, Some(0), "[{name}] C 基线运行应 exit 0：{co}{ce}");
            assert_eq!(
                o1,
                co.trim(),
                "[{name}] Man 与 C 基线校验和必须逐位一致（同算法/同数据）"
            );
        }
    }
}

/// 真实负载目录/报告契约：≥6 项、六类负载齐全、Man/C 源在、规模非空；报告存在且全部校验和一致、
/// 中位比为正（计时只作证据，无门限）；脚本存在（UTF-8 BOM 由仓库规则检查）。
#[test]
fn real_workload_catalog_and_report_contract() {
    let root = repo_root();
    let catalog = load_catalog(&root);
    assert!(
        catalog.len() >= 6,
        "真实负载应 ≥6 项，实际 {}",
        catalog.len()
    );
    let mut kinds: Vec<&str> = catalog.iter().map(|r| field(r, "kind")).collect();
    kinds.sort_unstable();
    kinds.dedup();
    for need in ["alloc", "hashmap", "numeric", "parse", "sort", "text"] {
        assert!(
            kinds.contains(&need),
            "真实负载应覆盖 `{need}` 类（实际 {kinds:?}）"
        );
    }
    for row in &catalog {
        let name = field(row, "name");
        assert!(!field(row, "scale").is_empty(), "[{name}] 应有规模说明");
        assert!(
            root.join(field(row, "man")).is_file(),
            "[{name}] Man 源缺失"
        );
        assert!(root.join(field(row, "c")).is_file(), "[{name}] C 源缺失");
        assert!(
            field(row, "expected_checksum").starts_with("CHECKSUM="),
            "[{name}] expected_checksum 应为 CHECKSUM=..."
        );
    }
    // 脚本与报告
    assert!(
        root.join("scripts").join("real-bench.ps1").is_file(),
        "缺 scripts/real-bench.ps1（计时采集脚本）"
    );
    let report_path = root
        .join("docs")
        .join("l9.5")
        .join("real-bench-report.json");
    assert!(
        report_path.is_file(),
        "缺 docs/l9.5/real-bench-report.json（真实负载计时报告）"
    );
    let report = std::fs::read_to_string(&report_path).expect("读真实负载报告");
    assert!(
        report.contains("man-real-bench-report/v1"),
        "报告应有 schema man-real-bench-report/v1：{}",
        &report[..report.len().min(200)]
    );
    assert!(
        report.contains("\"all_checksum_match\":  true")
            || report.contains("\"all_checksum_match\": true"),
        "报告应标记全部校验和一致"
    );
    assert!(
        report.contains("\"median_c_over_man\""),
        "报告应含中位 C/Man 速度比"
    );
    // R21（独立评审 P2）：**真中位**数值校验 + 每行 checksum_match/正计时（旧测试只查 key 存在）。
    let mut speeds: Vec<f64> = Vec::new();
    for row in &catalog {
        let name = field(row, "name");
        let row_start = report
            .find(&format!("\"name\":  \"{name}\""))
            .unwrap_or_else(|| panic!("报告应含负载 `{name}`"));
        let rest = &report[row_start..];
        let next_name = rest[1..]
            .find("\"name\":")
            .map(|i| i + 1)
            .unwrap_or(rest.len());
        let row_txt = &rest[..next_name];
        assert!(
            row_txt.contains("\"checksum_match\":  true")
                || row_txt.contains("\"checksum_match\": true"),
            "报告 `{name}` 应标记 checksum_match=true：{row_txt}"
        );
        assert!(
            report.contains(&format!("\"name\":  \"{name}\"")),
            "报告应含负载 `{name}`"
        );
        let key = "\"speed_c_over_man\":  ";
        let sp = row_txt
            .find(key)
            .unwrap_or_else(|| panic!("`{name}` 缺 speed_c_over_man：{row_txt}"));
        let val: f64 = row_txt[sp + key.len()..]
            .split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .next()
            .unwrap_or("")
            .parse()
            .unwrap_or_else(|_| panic!("`{name}` speed 不是数字：{row_txt}"));
        assert!(val > 0.0, "`{name}` speed 应 > 0：{row_txt}");
        speeds.push(val);
        assert!(
            report.contains(field(row, "expected_checksum")),
            "报告应含 `{name}` 的校验和证据"
        );
    }
    speeds.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!(speeds.len() >= 6, "应有 ≥6 个 C/Man 速度比：{speeds:?}");
    let n = speeds.len();
    let expect_median = if n % 2 == 1 {
        speeds[n / 2]
    } else {
        (speeds[n / 2 - 1] + speeds[n / 2]) / 2.0
    };
    let mk = "\"median_c_over_man\":  ";
    let mi = report
        .find(mk)
        .unwrap_or_else(|| panic!("报告缺 median_c_over_man"));
    let got_median: f64 = report[mi + mk.len()..]
        .split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .next()
        .unwrap_or("")
        .parse()
        .unwrap_or_else(|_| panic!("median 不是数字：{}", &report[mi..mi + 60]));
    assert!(
        (got_median - expect_median).abs() <= 0.002,
        "报告 median_c_over_man={got_median} 应为真中位 {expect_median}（R21：旧为上中位 0.88）：{speeds:?}"
    );
    assert!(
        report.contains("\"median_definition\""),
        "报告应声明 median 定义（真中位）"
    );
    assert!(
        report.contains("\"man_samples_ms\"") && report.contains("\"c_samples_ms\""),
        "报告应保留原始计时样本（R21 评审：可复核）"
    );
    for row in &catalog {
        let name = field(row, "name");
        assert!(
            report.contains(&format!("\"name\":  \"{name}\"")),
            "报告应含负载 `{name}`"
        );
        assert!(
            report.contains(field(row, "expected_checksum")),
            "报告应含 `{name}` 的校验和证据"
        );
    }
}

/// R20 回归：循环内的**内联 alloca**（format 缓冲、数组/聚合/切片字面量、StrToOwned 结果槽）已提升到
/// **函数入口块**（每调用一次分配、循环复用）→ ① IR 里 main 的 `alloca` 全在 `bb0:` 之前；② 长循环
/// `format`/数组字面量不再随迭代累积栈（修复前 `format` 4 万行 ~1MB 栈 → `0xC00000FD` 栈溢出）。
#[test]
fn loop_inline_allocas_are_hoisted_to_entry_block() {
    let root = repo_root();
    let dir = home("alloca");
    let lanc = env!("CARGO_BIN_EXE_lanc");
    // 循环里同时出现 format 槽（24B）、数组字面量、聚合（`[i64; 4]`/元组/结构体不需要：数组+format 已覆盖
    // entry_alloca 两类声明）与 StrToOwned 结果槽（`format_into` 不需要；用 `string_from` 不占内联槽）。
    let src = dir.join("loop_alloca.man");
    let text = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let mut i: i64 = 0i64
    let mut acc: i64 = 0i64
    while i < 60000i64 {
        let s: String = format("n=@{i}")
        acc = (acc + string_len(s) as i64) & 1073741823i64
        let arr: [i64; 4] = [i, i + 1i64, i + 2i64, i + 3i64]
        acc = (acc + arr[0usize] + arr[3usize]) & 1073741823i64
        i = i + 1i64
    }
    print("ACC=@{acc}")
    return acc & 0i64
}
"#;
    std::fs::write(&src, text).expect("写程序");
    // 1) IR：main 内所有 `alloca` 必须在入口块（`bb0:` 之前），循环体块里不得再有 alloca。
    let (c, ir, e) = run_capture({
        let mut cmd = Command::new(lanc);
        cmd.arg("--emit-ir").arg(&src);
        cmd
    });
    assert_eq!(c, Some(0), "loop_alloca --emit-ir 应成功：{e}");
    let main_start = ir.find("define i64 @main(").expect("IR 应有 @main");
    let main_rest = &ir[main_start..];
    let main_end = main_rest
        .find("\n}\n")
        .map(|i| i + 3)
        .unwrap_or(main_rest.len());
    let main_ir = &main_rest[..main_end];
    let bb0 = main_ir.find("bb0:").expect("main 应有 bb0");
    let prologue = &main_ir[..bb0];
    let body = &main_ir[bb0..];
    assert!(
        prologue.contains("alloca { i8*, i64, i64 }")
            || prologue.contains("alloca [4 x i64]")
            || prologue.contains("alloca { [4 x i64] }")
            || prologue.matches("alloca").count() >= 5,
        "入口块应包含 format 槽/数组字面量槽的 alloca（实际 prologue allocas={}）：{prologue}",
        prologue.matches("alloca").count()
    );
    assert!(
        !body.contains("= alloca "),
        "循环体/后续块不得再内联 alloca（必须提升到入口块）：{body}"
    );
    // 2) 运行：6 万轮 format + 数组字面量（修复前 format 4 万轮即栈溢出 0xC00000FD）→ exit 0 且有输出。
    let exe = dir.join("loop_alloca.exe");
    let (bc, bout, berr) = run_capture({
        let mut cmd = Command::new(lanc);
        cmd.arg("-O2").arg("-o").arg(&exe).arg(&src);
        cmd
    });
    assert_eq!(bc, Some(0), "loop_alloca -O2 构建失败：{bout}{berr}");
    let (rc, out, err) = run_capture({
        let mut cmd = Command::new(&exe);
        cmd.env("MAN_HOME", dir.join("man-home"));
        cmd
    });
    assert_eq!(
        rc,
        Some(0),
        "6 万轮循环内 format+数组字面量应正常退出（修复前 4 万轮即栈溢出 -1073741571）：{out}{err}"
    );
    assert!(out.trim().starts_with("ACC="), "应有输出：{out}");
    let _ = root;
}

/// R21（独立评审 P6）：入口块提升加 **4KB 上限**——≤4KB 的小槽（format/聚合/小数组字面量）提升到入口块
/// （循环复用、不累积栈）；>4KB 的大槽（大数组字面量）保持执行点内联 alloca（避免冷分支大字面量把栈常驻）。
/// 断言：循环内 `[i64; 64]`（512B）字面量槽在入口块且 2 万轮循环 `-O0`/`-O2` 均 exit 0；冷分支 `[i64; 1000]`
/// （8KB）字面量槽在 `bb0:` 之后（内联）且 `-O0` 运行 exit 0。
#[test]
fn alloca_hoist_cap_keeps_large_slots_out_of_entry_block() {
    let dir = home("allocacap");
    let lanc = env!("CARGO_BIN_EXE_lanc");
    let src = dir.join("alloc_cap.man");
    let text = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let mut acc: i64 = 0i64
    let mut i: i64 = 0i64
    while i < 20000i64 {
        let a: [i64; 64] = [0i64; 64]
        acc = (acc + a[0usize] + i) & 1073741823i64
        i = i + 1i64
    }
    let c: bool = false
    if c {
        let b: [i64; 1000] = [0i64; 1000]
        let x: i64 = b[0usize]
        print("X=@{x}")
    }
    print("ACC=@{acc}")
    return 0i64
}
"#;
    std::fs::write(&src, text).expect("写程序");
    // IR：小槽（[64 x i64] = 512B）提升（入口块 2 个：局部 + 字面量槽；bb0 后 0 个）；
    //     大槽（[1000 x i64] = 8KB）内联（入口块只 1 个局部；bb0 后 1 个字面量槽）。
    let (c, ir, e) = run_capture({
        let mut cmd = Command::new(lanc);
        cmd.arg("--emit-ir").arg(&src);
        cmd
    });
    assert_eq!(c, Some(0), "alloc_cap --emit-ir 应成功：{e}");
    let main_start = ir.find("define i64 @main(").expect("IR 应有 @main");
    let rest = &ir[main_start..];
    let bb0 = rest.find("bb0:").expect("main 应有 bb0");
    let (prologue, body) = (&rest[..bb0], &rest[bb0..]);
    assert_eq!(
        prologue.matches("alloca [64 x i64]").count(),
        2,
        "512B 的 [i64; 64] 字面量槽应提升到入口块（局部 + 字面量槽）：{prologue}"
    );
    assert_eq!(
        body.matches("alloca [64 x i64]").count(),
        0,
        "bb0 之后不应再有 [i64; 64] 内联 alloca：{body}"
    );
    assert_eq!(
        prologue.matches("alloca [1000 x i64]").count(),
        1,
        "8KB 的 [i64; 1000] 字面量槽不应提升（入口块只局部）：{prologue}"
    );
    assert_eq!(
        body.matches("alloca [1000 x i64]").count(),
        1,
        "8KB 字面量槽应保持执行点内联 alloca（bb0 之后）：{body}"
    );
    // 运行：-O0（大字面量只在冷分支，不走；小字面量循环 2 万轮复用入口槽）与 -O2 均 exit 0。
    for opt in ["-O0", "-O2"] {
        let exe = dir.join(format!("alloc_cap{opt}.exe"));
        let (bc, bout, berr) = run_capture({
            let mut cmd = Command::new(lanc);
            cmd.arg(opt).arg("-o").arg(&exe).arg(&src);
            cmd
        });
        assert_eq!(bc, Some(0), "alloc_cap {opt} 构建失败：{bout}{berr}");
        let (rc, out, err) = run_capture({
            let mut cmd = Command::new(&exe);
            cmd.env("MAN_HOME", dir.join("man-home"));
            cmd
        });
        assert_eq!(rc, Some(0), "alloc_cap {opt} 运行应 exit 0：{out}{err}");
        assert!(out.trim().starts_with("ACC="), "应有 ACC 输出：{out}");
    }
}

/// B2-R7（GAP-25 第九刀）：真实负载报告**峰值 RSS** 证据——`docs/l9.5/real-bench-report.json`（debug lanc）与
/// `real-bench-report-release.json`（release lanc）都须含 `rss_definition`；每个负载的 `man_rss_kb`/`c_rss_kb`
/// 为正且合理（> 512KB 且 < 2GB），并保留 `man_rss_samples_kb`/`c_rss_samples_kb` 样本；仍声明单机口径。
#[test]
fn real_bench_reports_record_peak_rss() {
    let root = repo_root();
    let catalog = load_catalog(&root);
    for file in ["real-bench-report.json", "real-bench-report-release.json"] {
        let path = root.join("docs").join("l9.5").join(file);
        assert!(path.is_file(), "缺 RSS 证据报告 {}", path.display());
        let report = std::fs::read_to_string(&path).expect("读真实负载报告");
        assert!(
            report.contains("\"rss_definition\""),
            "{file} 应含 rss_definition（峰值工作集测法/口径）"
        );
        assert!(
            report.contains("PeakWorkingSet64"),
            "{file} 的 rss_definition 应说明 Windows PeakWorkingSet64 测法"
        );
        assert!(
            report.contains("单机") || report.contains("single-host"),
            "{file} 应声明仍为单机口径（无多机/多核扩展性证据）"
        );
        for row in &catalog {
            let name = field(row, "name");
            let start = report
                .find(&format!("\"name\":  \"{name}\""))
                .unwrap_or_else(|| panic!("{file} 应含负载 `{name}`"));
            let rest = &report[start..];
            let next = rest[1..]
                .find("\"name\":")
                .map(|i| i + 1)
                .unwrap_or(rest.len());
            let row_txt = &rest[..next];
            for key in ["man_rss_kb", "c_rss_kb"] {
                let pat = format!("\"{key}\":");
                let pos = row_txt
                    .find(&pat)
                    .unwrap_or_else(|| panic!("{file} `{name}` 缺 {key}：{row_txt}"));
                let num: String = row_txt[pos + pat.len()..]
                    .trim_start()
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.')
                    .collect();
                let v: f64 = num
                    .parse()
                    .unwrap_or_else(|_| panic!("{file} `{name}` {key} 不是数字：{num:?}"));
                assert!(
                    v > 512.0 && v < 2_097_152.0,
                    "{file} `{name}` {key}={v} 应在 (512KB, 2GB) 合理范围（峰值工作集，含运行时映射页）"
                );
            }
            for key in ["man_rss_samples_kb", "c_rss_samples_kb"] {
                assert!(
                    row_txt.contains(&format!("\"{key}\"")),
                    "{file} `{name}` 应保留 {key} 原始样本（可复核）"
                );
            }
        }
    }
}
