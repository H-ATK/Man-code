//! L7p：发布线的**命令层**（`--version` / `env --json` / `doctor` / `new`）。
//!
//! 规格：14 章 §3.2.2（命令表）、§3.8.4（`env --json` 字段）、§3.9.9（doctor D1–D15）、
//! §18.5（`lanc new` 模板）。这里只做**能诚实交付**的部分：
//!
//! - `--version`：版本 / commit / LLVM / host 目标；
//! - `env --json`：9 个冻结字段（`schema`/`host`/`target`/`version`/`commit`/`llvm`/
//!   `home`/`std`/`pkgCache`/`targets`）；
//! - `doctor`：D1–D12 里当前**有意义**的检查（D13–D15 需要 target 包/网络/磁盘策略，先 skip 并说明）；
//! - `new`：生成 `mans.toml` + `src/main.man`，且生成物必须能过 `--check`。
//!
//! 三条纪律：
//! 1. **不允许只打一行红字**——每项要说缺什么、怎么补；
//! 2. `[FAIL]` 才影响退出码（1），`[warn]`/`[skip]` 不影响；
//! 3. **不联网**（D15 只是占位说明），不改 shell profile。

use std::io::{Read, Write};

/// 版本串（`CARGO_PKG_VERSION`）。
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 构建期注入的 commit（`MAN_COMMIT=<hash>` 构建时才有；本地 cargo build 没有）。
pub(crate) const COMMIT: &str = match option_env!("MAN_COMMIT") {
    Some(c) => c,
    None => "unknown",
};

/// 期望的 LLVM 主版本（12 章 §1：LLVM 23.x）。
const EXPECTED_LLVM: &str = "23.";

/// 运行外部工具并拿 stdout。
///
/// **用 `find_tool` 解析路径**：Windows 上 `Command::new("ld.lld")` 不一定能找到
/// `ld.lld.exe`（CreateProcess 的查找规则和 shell 不同），编译器自己的链接步骤
/// 就是走 `find_tool` 的，doctor 必须用同一套解析，否则"编译器能链接、doctor 说找不到"。
fn run_tool(program: &str, args: &[&str]) -> Option<String> {
    let path = crate::find_tool(program);
    let out = std::process::Command::new(&path).args(args).output();
    match out {
        Ok(o) if o.status.success() => Some(String::from_utf8_lossy(&o.stdout).to_string()),
        // 有些工具版本信息走 stderr（例如 clang 的 `-v`）
        Ok(o) => Some(String::from_utf8_lossy(&o.stderr).to_string()),
        Err(_) => None,
    }
}

/// 从 `llvm-as --version` 里抽版本号（“LLVM version 23.1.7” 之类）。
fn llvm_version() -> Option<String> {
    let text = run_tool("llvm-as", &["--version"])?;
    for line in text.lines() {
        let lower = line.to_lowercase();
        if let Some(pos) = lower.find("version") {
            let rest = line[pos + "version".len()..].trim();
            let token = rest
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_end_matches([',', ')']);
            if token.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                return Some(token.to_string());
            }
        }
    }
    // 兜底：扫第一个“数字.数字”形状的 token
    for token in text.split(|c: char| c.is_whitespace() || c == '(' || c == ')') {
        if token.contains('.') && token.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            return Some(token.to_string());
        }
    }
    None
}

/// `lanc` 自己的可执行文件路径。
fn self_path() -> String {
    std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "lanc".to_string())
}

/// 工具链根目录（`MAN_HOME`，缺省 `%LOCALAPPDATA%\Man` 或 `~/.man`）。
pub(crate) fn man_home() -> std::path::PathBuf {
    if let Ok(h) = std::env::var("MAN_HOME") {
        if !h.is_empty() {
            return std::path::PathBuf::from(h);
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return std::path::PathBuf::from(local).join("Man");
    }
    if let Ok(home) = std::env::var("HOME") {
        return std::path::PathBuf::from(home).join(".man");
    }
    std::path::PathBuf::from(".man")
}

pub(crate) fn man_std() -> std::path::PathBuf {
    if let Ok(s) = std::env::var("MAN_STD") {
        if !s.is_empty() {
            return std::path::PathBuf::from(s);
        }
    }
    man_home().join("lib").join("man").join("std")
}

pub(crate) fn man_pkg_cache() -> std::path::PathBuf {
    man_home().join("cache")
}

/// 支持的 target 列表（当前只有 host；12 章的 Tier 1 目标还没有交叉包）。
fn supported_targets() -> Vec<String> {
    vec![crate::host_triple().to_string()]
}

// ---------------------------------------------------------------- --version

/// `lanc --version`：三行（版本 / LLVM / host 目标）。
pub(crate) fn version() -> i32 {
    println!("lanc {VERSION} (commit {COMMIT})");
    match llvm_version() {
        Some(v) => println!("LLVM {v}"),
        None => println!("LLVM 未找到（`doctor` 的 D4 会说明怎么装）"),
    }
    println!("host {}", crate::host_triple());
    0
}

// ---------------------------------------------------------------- env --json

/// `lanc env --json`：14 章 §3.8.4 的冻结字段（**增可以，改不行**）。
pub(crate) fn env_json() -> i32 {
    let home = man_home();
    let std_dir = man_std();
    let cache = man_pkg_cache();
    let targets: Vec<String> = supported_targets()
        .iter()
        .map(|t| format!("\"{}\"", json_escape(t)))
        .collect();
    let llvm = llvm_version().unwrap_or_else(|| "unknown".to_string());
    // 字段顺序固定（人是这么读的，diff 也稳）
    println!("{{");
    println!("  \"schema\": 1,");
    println!("  \"host\": \"{}\",", json_escape(crate::host_triple()));
    // v1 的默认 target 就是 host（交叉 target 包还没交付，见 doctor D13）
    println!("  \"target\": \"{}\",", json_escape(crate::host_triple()));
    println!("  \"version\": \"{}\",", json_escape(VERSION));
    println!("  \"commit\": \"{}\",", json_escape(COMMIT));
    println!("  \"llvm\": \"{}\",", json_escape(&llvm));
    println!(
        "  \"home\": \"{}\",",
        json_escape(&home.display().to_string())
    );
    println!(
        "  \"std\": \"{}\",",
        json_escape(&std_dir.display().to_string())
    );
    // 2027-01-02 GL-08：内建 std（core/alloc 面 + host 运行时首切片）标记；`std` 路径仍是
    // MAN_HOME 下的安装目录（可为空/不存在）。新增字段不改冻结字段含义（14 章：增可以，改不行）。
    println!("  \"stdBuiltin\": true,");
    println!(
        "  \"pkgCache\": \"{}\",",
        json_escape(&cache.display().to_string())
    );
    // 2027-01-01 GL-08 G8-5a：PlatformSpec 能力投影（默认 target = host；源码不可覆盖）。
    // `stdAvailable` 只表示目标能力（has_os）；2027-01-02 起另有内建 std（core/alloc 面 +
    // host 运行时首切片）；`std` 字段仍是 MAN_HOME 下的安装目录路径（可为空/不存在）。
    let platform = l_types::PlatformSpec::from_triple(crate::host_triple(), false);
    println!("  \"platform\": {{");
    println!("    \"hasOs\": {},", platform.has_os);
    println!("    \"hasThreads\": {},", platform.has_threads);
    println!("    \"hasFs\": {},", platform.has_fs);
    println!("    \"hasAlloc\": {},", platform.has_alloc);
    println!("    \"hasStdio\": {},", platform.has_stdio);
    println!("    \"hasTime\": {},", platform.has_time);
    println!("    \"stdAvailable\": {}", platform.std_available());
    println!("  }},");
    println!("  \"targets\": [{}]", targets.join(", "));
    println!("}}");
    0
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

// ---------------------------------------------------------------- doctor

/// 一项检查的结果。
struct Check {
    id: &'static str,
    status: Status,
    code: Option<&'static str>,
    message: String,
    /// 可行动建议（`[FAIL]`/`[warn]` 必须有）
    advice: Option<String>,
}

#[derive(PartialEq, Clone, Copy)]
enum Status {
    Ok,
    Warn,
    Fail,
    Skip,
}

impl Status {
    fn tag(self) -> &'static str {
        match self {
            Status::Ok => "[ok]  ",
            Status::Warn => "[warn]",
            Status::Fail => "[FAIL]",
            Status::Skip => "[skip]",
        }
    }
    fn json(self) -> &'static str {
        match self {
            Status::Ok => "ok",
            Status::Warn => "warning",
            Status::Fail => "error",
            Status::Skip => "skip",
        }
    }
}

fn ok(id: &'static str, message: String) -> Check {
    Check {
        id,
        status: Status::Ok,
        code: None,
        message,
        advice: None,
    }
}

fn fail(id: &'static str, code: &'static str, message: String, advice: &str) -> Check {
    Check {
        id,
        status: Status::Fail,
        code: Some(code),
        message,
        advice: Some(advice.to_string()),
    }
}

fn warn(id: &'static str, code: &'static str, message: String, advice: &str) -> Check {
    Check {
        id,
        status: Status::Warn,
        code: Some(code),
        message,
        advice: Some(advice.to_string()),
    }
}

fn skip(id: &'static str, message: String) -> Check {
    Check {
        id,
        status: Status::Skip,
        code: None,
        message,
        advice: None,
    }
}

/// 目录可写（真写一个探针文件，不靠权限位猜）。
fn dir_writable(dir: &std::path::Path) -> bool {
    std::fs::create_dir_all(dir).is_ok() && {
        // 第 337 轮：探针文件名按进程隔离 `lanc-doctor-probe-<pid>`——此前固定 `.lanc-doctor-probe`，
        // 多个 `lanc doctor` 并发时（同一 MAN_HOME / 包缓存目录）互相 write/remove 同名文件：一方删除进入
        // delete-pending 时另一方的 create 失败 → D2/D9 假失败、doctor 退出 1（CI 50523152361
        // `doctor_concurrent_runs_use_isolated_temp_dirs` 失败；本地 240 并发复现 D2 FAIL）。
        let probe = dir.join(format!(".lanc-doctor-probe-{}", std::process::id()));
        let ok = std::fs::write(&probe, b"x").is_ok();
        let _ = std::fs::remove_file(&probe);
        ok
    }
}

/// `lanc doctor [--json] [--target <triple>]`
pub(crate) fn doctor(args: &[String]) -> i32 {
    let mut json = false;
    let mut target: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--target" => {
                i += 1;
                // 第 352 轮：`doctor --target` 缺值/后接 `--` 选项时此前静默当作「没给 --target」（exit 0、D8 skip）；
                // 与 `build --target`（缺值 exit 2「需要一个 triple」）不一致。现在明确报用法错误 exit 2。
                match args.get(i) {
                    Some(t) if !t.starts_with('-') => target = Some(t.clone()),
                    _ => {
                        eprintln!("错误：`doctor --target` 需要一个 triple");
                        return 2;
                    }
                }
            }
            other => {
                eprintln!("错误：`doctor` 不认识参数 `{other}`");
                return 2;
            }
        }
        i += 1;
    }

    let mut checks: Vec<Check> = Vec::new();

    // D1：自身
    let exe = self_path();
    checks.push(
        if std::path::Path::new(&exe).is_file() && !VERSION.is_empty() {
            ok("D1", format!("lanc {VERSION} @ {exe}"))
        } else {
            fail(
                "D1",
                "E-DOCTOR-SELF",
                format!("拿不到自己的路径或版本串（exe={exe}, version={VERSION}）"),
                "重装 lanc，或确认 PATH 里没有别的同名程序",
            )
        },
    );

    // D2：MAN_HOME 可写
    let home = man_home();
    checks.push(if dir_writable(&home) {
        ok("D2", format!("MAN_HOME {}", home.display()))
    } else {
        fail(
            "D2",
            "E-DOCTOR-HOME",
            format!("MAN_HOME 不可写：{}", home.display()),
            "设 `MAN_HOME` 到可写目录，或修目录权限",
        )
    });

    // D3：std —— 2027-01-02 起内建 std（core/alloc 面 + host 运行时首切片）可用；
    // MAN_HOME 下另有 std 安装目录时一并列出（可选；不 skip）。
    let std_dir = man_std();
    checks.push(if std_dir.is_dir() {
        ok(
            "D3",
            format!(
                "std 内建 core/alloc 面 + host 运行时首切片（按目标能力）；安装目录 {}",
                std_dir.display()
            ),
        )
    } else {
        ok(
            "D3",
            "std 内建 core/alloc 面 + host 运行时首切片（按目标能力）；无 MAN_HOME std 安装目录（可选）"
                .to_string(),
        )
    });

    // D4：llvm-as
    match llvm_version() {
        Some(v) if v.starts_with(EXPECTED_LLVM) => checks.push(ok(
            "D4",
            // D53：把解析到的路径打出来，用户能看出用的是系统还是随包私有 LLVM。
            format!("llvm-as {v}（{}）", crate::find_tool("llvm-as").display()),
        )),
        Some(v) => checks.push(warn(
            "D4",
            "E-DOCTOR-LLVM",
            format!("llvm-as 版本 {v}，期望 {EXPECTED_LLVM}x"),
            "装匹配的 LLVM（`scoop install llvm` / 官方安装包），或改 PATH 顺序",
        )),
        None => checks.push(fail(
            "D4",
            "E-DOCTOR-LLVM",
            "找不到 `llvm-as`".to_string(),
            "装 LLVM 23.x 并把它加进 PATH（`C:\\Users\\<u>\\llvm\\bin`）",
        )),
    }

    // D5：ld.lld
    match run_tool("ld.lld", &["--version"]) {
        Some(v) => checks.push(ok(
            "D5",
            format!(
                "ld.lld {}（{}）",
                v.trim().lines().next().unwrap_or(""),
                crate::find_tool("ld.lld").display()
            ),
        )),
        None => checks.push(fail(
            "D5",
            "E-DOCTOR-LLD",
            "找不到 `ld.lld`".to_string(),
            "LLVM 安装自带 lld；确认 `llvm\\bin` 在 PATH 里",
        )),
    }

    // D6：clang（汇编/链接用）
    match run_tool("clang", &["--version"]) {
        Some(v) => checks.push(ok(
            "D6",
            format!(
                "clang {}（{}）",
                v.trim().lines().next().unwrap_or(""),
                crate::find_tool("clang").display()
            ),
        )),
        None => checks.push(fail(
            "D6",
            "E-DOCTOR-CLANG",
            "找不到 `clang`".to_string(),
            "装 clang（LLVM 安装自带），或把它的 bin 加进 PATH",
        )),
    }

    // D7：默认 target
    checks.push(ok("D7", format!("默认 target {}", crate::host_triple())));

    // D8：--target 指定的 triple 认不认（v1 只有 host + 32 位落点）
    if let Some(t) = &target {
        let ptr = crate::target_of(t).pointer_bits;
        let host = crate::host_triple();
        checks.push(if t == host {
            ok("D8", format!("--target {t}（host，指针 {ptr} 位）"))
        } else {
            // 不是 host 也允许（能编 32 位裸机），但要**说清**"能编 ≠ 能跑"
            warn(
                "D8",
                "E-DOCTOR-TARGET",
                format!("--target {t} 按 {ptr} 位编；它不是 host（{host}），产物不能在本机直接跑"),
                "要跑起来请用 host triple；交叉 target 包见 §18.4b（未交付）",
            )
        });
    } else {
        // 第 351 轮：此前漏 `checks.push(...)` → 没给 `--target` 时 D8 整项从输出消失（doctor 只列 15 项 D1–D7/D9–D16，
        // 与帮助「D1–D16」不符；JSON 也缺 D8）。补 push：无 `--target` 时显式列 `[skip] D8`。
        checks.push(skip("D8", "没给 `--target`，跳过目标检查".to_string()));
    }

    // D9：包缓存可写
    let cache = man_pkg_cache();
    checks.push(if dir_writable(&cache) {
        ok("D9", format!("包缓存 {}", cache.display()))
    } else {
        warn(
            "D9",
            "E-DOCTOR-CACHE",
            format!("包缓存不可写：{}", cache.display()),
            "设 `MAN_HOME` 到可写目录，或修权限",
        )
    });

    // D10：`lanc lsp` 能启动并握手
    checks.push(check_lsp(&exe));

    // D11：`--check` 对内置冒烟源成功
    checks.push(check_smoke(&exe));

    // D12：当前目录有 mans.toml 就校验 lock
    checks.push(check_package(&exe));

    // D13–D15：目标包 / 磁盘 / 网络 —— 如实 skip
    checks.push(skip(
        "D13",
        "交叉 target 包（§18.4b）还没交付；host 目标已由 D7 覆盖".to_string(),
    ));
    checks.push(skip(
        "D14",
        "磁盘余量检查未实现（要先定全量包体积基线）".to_string(),
    ));
    // D16：便携包自检（我们在 `dist/package.ps1` 产出的布局）
    checks.push(check_portable(&exe));
    checks.push(skip(
        "D15",
        "doctor 默认不联网（§3.9.9）；联网检查只在 `component install` 前做".to_string(),
    ));

    let errors = checks.iter().filter(|c| c.status == Status::Fail).count();
    let warnings = checks.iter().filter(|c| c.status == Status::Warn).count();

    if json {
        let items: Vec<String> = checks
            .iter()
            .map(|c| {
                let code = match c.code {
                    Some(code) => format!("\"{}\"", json_escape(code)),
                    None => "null".to_string(),
                };
                let advice = match &c.advice {
                    Some(a) => format!("\"{}\"", json_escape(a)),
                    None => "null".to_string(),
                };
                format!(
                    "{{\"id\":\"{}\",\"status\":\"{}\",\"code\":{},\"message\":\"{}\",\"advice\":{}}}",
                    c.id,
                    c.status.json(),
                    code,
                    json_escape(&c.message),
                    advice
                )
            })
            .collect();
        println!("{{\"schema\":1,\"checks\":[{}]}}", items.join(","));
    } else {
        for c in &checks {
            // 人读的输出也必须带码：装机器上排查时，`E-DOCTOR-*` 是唯一能搜的锚点
            match c.code {
                Some(code) => println!("{} {} ({}) {}", c.status.tag(), c.id, code, c.message),
                None => println!("{} {} {}", c.status.tag(), c.id, c.message),
            }
            if let Some(a) = &c.advice {
                println!("        建议：{a}");
            }
        }
        println!();
        println!("{errors} errors, {warnings} warnings");
    }

    if errors == 0 {
        0
    } else {
        1
    }
}

/// D10：spawn 自己跑 `lsp`，发 initialize，5 秒内要收到回包。
fn check_lsp(exe: &str) -> Check {
    let mut child = match std::process::Command::new(exe)
        .arg("lsp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return fail(
                "D10",
                "E-DOCTOR-LSP",
                format!("起不了 `lanc lsp`：{e}"),
                "确认 lanc 可执行；编辑器只通过 PATH 调它",
            )
        }
    };

    let msg = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
    if let Some(stdin) = child.stdin.as_mut() {
        let _ = write!(stdin, "Content-Length: {}\r\n\r\n{}", msg.len(), msg);
    }
    // **只读一帧**：LSP 进程握手完不会关 stdout，`read_to_end` 会一直阻塞到超时
    // （第一版就这么写的，doctor 假失败）。这里按 Content-Length 帧读。
    let stdout = child.stdout.take();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let frame = match stdout {
            Some(mut out) => read_one_frame(&mut out),
            None => Vec::new(),
        };
        let _ = tx.send(frame);
    });
    let got = rx.recv_timeout(std::time::Duration::from_secs(5));
    // 第 310 轮：握手后**优雅收尾**——先关 stdin（LSP 读到 EOF → 退出并回收自己的 `man_lsp-<pid>` 临时目录），
    // 最多等 2s；仍未退出才 kill。此前直接 `child.kill()`：304 起 LSP 用按 pid 临时目录，被 kill 就留下空目录
    // （每次 `lanc doctor` 泄漏 1 个：实测 194 个 `man_lsp-<pid>`，多来自 doctor 探针/门/自检）。
    drop(child.stdin.take());
    let mut waited = 0u32;
    while waited < 2000 {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                std::thread::sleep(std::time::Duration::from_millis(20));
                waited += 20;
            }
            Err(_) => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();

    match got {
        Ok(buf) if String::from_utf8_lossy(&buf).contains("serverInfo") => ok(
            "D10",
            "`lanc lsp` 握手成功（initialize → serverInfo）".to_string(),
        ),
        _ => fail(
            "D10",
            "E-DOCTOR-LSP",
            "`lanc lsp` 5 秒内没有回 initialize".to_string(),
            "单独跑 `lanc lsp` 看 stderr；编辑器侧超时通常也是这个原因",
        ),
    }
}

/// D11：拿一个最小源码跑 `--check`，必须 exit 0。
fn check_smoke(exe: &str) -> Check {
    // 第 304 轮：冒烟临时文件用完即删（此前 `%TEMP%\lanc-doctor-smoke` 常驻残留）。
    // 第 308 轮（回归 304 引入的竞态）：目录按进程隔离 `lanc-doctor-smoke-<pid>`——304 改「用完删共享
    // 目录」后，两个 `lanc doctor` 并发时一方会删掉另一方正在用的 `smoke.man`/目录（D11 报
    // `读不到 ...\lanc-doctor-smoke\smoke.man`；R34 门第 2 次因此作废）。按 pid 隔离后各自只删自己的。
    // 第 403 轮：**先清扫死进程残留的 `lanc-doctor-smoke-<pid>`**——doctor 被强杀时自己回收不了；只删已死 PID
    // （且非自己）的目录，活进程/不可判定不碰。
    sweep_dead_doctor_smoke_dirs(std::process::id());
    let dir = std::env::temp_dir().join(format!("lanc-doctor-smoke-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let src = dir.join("smoke.man");
    let body = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    return 0\n}\n";
    if std::fs::write(&src, body).is_err() {
        return fail(
            "D11",
            "E-DOCTOR-SMOKE",
            "写不了冒烟源（临时目录不可写）".to_string(),
            "检查 %TEMP% 权限",
        );
    }
    let out = std::process::Command::new(exe)
        .arg("--check")
        .arg(&src)
        .output();
    let result = match out {
        Ok(o) if o.status.success() => ok("D11", "`--check` 冒烟源通过".to_string()),
        Ok(o) => fail(
            "D11",
            "E-DOCTOR-SMOKE",
            format!(
                "`--check` 冒烟源失败：{}",
                String::from_utf8_lossy(&o.stderr).trim()
            ),
            "把这段 stderr 贴出来——它说明前端/语义层本身有问题",
        ),
        Err(e) => fail(
            "D11",
            "E-DOCTOR-SMOKE",
            format!("跑不起来 `{exe} --check`：{e}"),
            "确认 lanc 可执行",
        ),
    };
    // 第 304/308 轮：冒烟临时文件用完即删；按 pid 目录只删自己的（不再有共享 `lanc-doctor-smoke` 并发竞态）。
    let _ = std::fs::remove_dir_all(&dir);
    result
}

/// D12：当前目录有 `mans.toml` 才校验；包外 skip。
fn check_package(exe: &str) -> Check {
    let manifest = std::path::Path::new("mans.toml");
    if !manifest.is_file() {
        return skip("D12", "当前目录没有 mans.toml（包外），跳过".to_string());
    }
    match std::process::Command::new(exe)
        .args(["pkg", "verify"])
        .output()
    {
        Ok(o) if o.status.success() => ok("D12", "mans.toml / mans.lock 一致".to_string()),
        Ok(o) => fail(
            "D12",
            "E-DOCTOR-PKG",
            format!(
                "`pkg verify` 失败：{}",
                String::from_utf8_lossy(&o.stderr).trim()
            ),
            "跑 `lanc pkg lock` 重新生成 lock，再提交",
        ),
        Err(e) => fail(
            "D12",
            "E-DOCTOR-PKG",
            format!("跑不起来 `pkg verify`：{e}"),
            "确认 lanc 可执行",
        ),
    }
}

// ---------------------------------------------------------------- new

/// `lanc new <name>`：生成 `mans.toml` + `src/main.man`（§18.5）。
pub(crate) fn new_project(args: &[String]) -> i32 {
    let Some(name) = args.first() else {
        eprintln!("用法：lanc new <项目名>");
        return 2;
    };
    if args.len() > 1 {
        eprintln!("错误：`new` 只接受一个项目名");
        return 2;
    }
    // 第 353 轮：`new --bogus` 此前被当成项目名 → 在 cwd 建出 `--bogus/` 目录（假选项被吞）；`new ""` 也通过
    // 字符检查（`all()` 对空串为真）→ 空名项目。现在拒绝空名与 `-` 开头（选项形）。
    if name.is_empty() {
        eprintln!("错误：项目名不能为空");
        return 2;
    }
    if name.starts_with('-') {
        eprintln!("错误：项目名不能以 `-` 开头（看起来像选项；用法：lanc new <名字>）");
        return 2;
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        eprintln!("错误：项目名只能包含字母、数字、`_`、`-`（TOML 键与小写包名约定）");
        return 2;
    }
    // 第 405 轮：Windows 保留设备名（CON/PRN/AUX/NUL/COM1–9/LPT1–9）不能当项目名/目录名——旧 `lanc new con` 走到底
    // 才报「建目录失败：参数错误。(os error 87)」（纯 OS 错误，看不出原因）。现在提前、明确拒绝（跨平台一致拒，
    // 这些名字在 Windows 上不可移植）。
    if crate::pkg::is_windows_reserved_device_name(name) {
        eprintln!(
            "错误：`{name}` 是 Windows 保留设备名（CON/PRN/AUX/NUL/COM1–9/LPT1–9），不能用作项目名/目录名；换一个名字"
        );
        return 2;
    }
    let dir = std::path::Path::new(name);
    if dir.exists() {
        eprintln!("错误：`{name}` 已存在");
        return 1;
    }
    let src_dir = dir.join("src");
    if let Err(e) = std::fs::create_dir_all(&src_dir) {
        eprintln!("错误：建目录失败：{e}");
        return 1;
    }

    let manifest = format!(
        r#"[package]
name = "{name}"
version = "0.1.0"
edition = "1"

[dependencies]
"#
    );
    let main_man = format!(
        r#"// {name} —— 由 `lanc new` 生成
//
// `lanc run` 编译并运行；`lanc --check` 只做诊断。

fn main() i64 {{
    return 0
}}
"#
    );
    if let Err(e) = std::fs::write(dir.join("mans.toml"), manifest) {
        eprintln!("错误：写 mans.toml 失败：{e}");
        return 1;
    }
    if let Err(e) = std::fs::write(src_dir.join("main.man"), main_man) {
        eprintln!("错误：写 src/main.man 失败：{e}");
        return 1;
    }
    // 第 400 轮：`lanc new` 旧**不生成 `mans.lock`**——新建项目跑 `lanc doctor` 立刻 D12 FAIL
    // （`pkg verify` 报 E-PKG-LOCK「mans.lock 与当前依赖树不一致，请重跑 pkg lock」，exit 1）：出厂就不自洽。
    // 现在同时写 0 依赖的 `mans.lock`（文本与 `lanc pkg lock` 逐字节一致）→ `doctor` 绿、`pkg verify` 过、`pkg lock` 幂等。
    if let Err(e) = std::fs::write(dir.join("mans.lock"), crate::pkg::render_lock(&[])) {
        eprintln!("错误：写 mans.lock 失败：{e}");
        return 1;
    }

    println!("已创建 `{name}/`：");
    println!("  mans.toml");
    println!("  mans.lock");
    println!("  src/main.man");
    println!();
    println!("下一步：");
    println!("  cd {name}");
    println!("  lanc --check src/main.man     # 只诊断");
    println!("  lanc --run   src/main.man     # 编译并运行");
    0
}

/// 按 `Content-Length` 读一帧（LSP 帧格式），带上限防跑飞。
fn read_one_frame(out: &mut impl Read) -> Vec<u8> {
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    // 读到空行为止（`\r\n\r\n`）
    loop {
        if out.read_exact(&mut byte).is_err() {
            return Vec::new();
        }
        head.push(byte[0]);
        if head.ends_with(b"\r\n\r\n") || head.ends_with(b"\n\n") {
            break;
        }
        if head.len() > 8192 {
            return Vec::new();
        }
    }
    let text = String::from_utf8_lossy(&head);
    let len = text
        .lines()
        .find_map(|l| {
            let l = l.trim();
            l.strip_prefix("Content-Length:")
                .map(|v| v.trim().to_string())
        })
        .and_then(|v| v.parse::<usize>().ok());
    let Some(len) = len else {
        return head;
    };
    if len > 1 << 20 {
        return Vec::new();
    }
    let mut body = vec![0u8; len];
    if out.read_exact(&mut body).is_err() {
        return Vec::new();
    }
    body
}

// ---------------------------------------------------------------- 用法

/// 用法文本（**只维护这一份**）：`lanc --help` 打到 stdout，无参数打到 stderr。
///
/// 为什么不放在 `main.rs`：`--help`、无参数、以及各子命令的错误提示都要引用它，
/// 散在 `eprintln!` 里必然漂移（之前就已经漂过一次：`doc` 加进去了、
/// `build`/`run` 忘了加）。
pub(crate) fn usage_text() -> String {
    let mut out = String::new();
    out.push_str("用法：lanc [--emit-ir|--emit-mir|--emit-asm] [-o 输出] [--run] [--loop-vec-width N|auto] <文件.man>\n");
    out.push_str(
        "      lanc --boot-image [-o 输出.elf] <文件.man> —— Man 内核 + 32 位加载器 → 可启动镜像\n",
    );
    out.push_str("      lanc --freestanding [--kernel-only] [-o 输出] <文件.man>\n");
    out.push_str("           x86_64 上默认产可启动镜像（M5：默认值必须能启动）\n");
    out.push_str("           --kernel-only：只要内核 ELF（嵌入/检查用，不套加载器）\n");
    out.push_str(
        "      可选：--overflow-checks=on|off（默认所有 -O 级别都检查溢出（D70；F-4 已撤销）；=off 显式回绕；unchecked {} 仍 nsw/nuw）\n",
    );
    // 第 375 轮：**补齐单文件模式已有选项**（此前 help 只写 emit/run/loop-vec-width；`--check`/`--diag-format`/
    // `-g`/`--target`/`--hover`/`--hints`/`--image-base`/`--param-attrs` 等在 main.rs 都支持却不在 `--help` 里）。
    out.push_str("      单文件选项：-O0..-O3|-Os（默认 -O0）；--target T（交叉出码）；--check（只诊断不产出；有诊断 exit 1）；\n");
    out.push_str("                  -o <输出>：编译产物 / --emit-ir / --emit-mir / --emit-asm 的输出路径（IR/MIR 无 -o 打 stdout；--check/--hover/--hints 不能配 -o）；\n");
    out.push_str("                  --diag-format json|human（机器可读诊断）；-g / --debug-info（DWARF 行表，`lanc dap` 前置）；\n");
    out.push_str("                  --hover --at <字节偏移> / --hints（LSP hover/inlayHint 后端；偏移处没有符号 → exit 1 + 说明）；\n");
    out.push_str("                  --image-base 0x<地址>（裸机加载地址）；--param-attrs=on|off（GAP-02 实验性借用参数属性，默认 off）\n");
    // 第 384 轮：模式互斥说明（此前同时给会静默忽略其中一个；现已报错 exit 2）。
    out.push_str("      互斥：--check / --run / --emit-ir / --emit-mir / --emit-asm / --hover / --hints 一次只能选一个；\n");
    out.push_str("            -o 不能配 --check/--hover/--hints；--at 只配 --hover；--run -o <相对文件名> 会运行该产物\n");
    out.push_str("            --run 只跑宿主目标；--freestanding/--kernel-only 与 --target 交叉目标不能 --run（请在 QEMU/目标机跑）\n");
    out.push('\n');
    out.push_str("包与工程：\n");
    out.push_str("      lanc new <名字>                     —— 生成 mans.toml + mans.lock + src/main.man（名字只能含字母/数字/_/-；不能为空、不能以 - 开头）\n");
    out.push_str("      lanc build [--target T] [-O0..-O3|-Os] [--freestanding] [--overflow-checks=on|off]\n");
    out.push_str("                                          —— 编当前包（向上找 mans.toml）→ target/<name>；包构建默认 -O2\n");
    out.push_str("      lanc run   同上，编完直接执行产物（透传退出码）；默认 -O2\n");
    out.push_str("      lanc pkg lock [目录]                —— 解析 mans.toml，写 mans.lock\n");
    out.push_str("      lanc pkg verify [目录]              —— 校验 mans.lock 与当前树一致\n");
    out.push_str(
        "      lanc target list | add <triple> | add --file <目录|.tar> | remove <triple>\n",
    );
    out.push_str("                                          —— 交叉目标登记 / 离线装目标包（含 target.toml）\n");
    out.push('\n');
    out.push_str("工具：\n");
    out.push_str("      lanc fmt [--check] <文件.man>       —— 只动空白的格式化（L6e）\n");
    out.push_str("      lanc doc [--out 目录] [--format html|md] <文件.man> —— 从 /// 生成文档（解析出错仍出残缺文档但 exit 1）\n");
    out.push_str("      lanc lsp                            —— LSP 服务端（stdio JSON-RPC；详见 `lanc lsp --help`）\n");
    out.push_str("      lanc dap                            —— DAP 服务端（stdio；Windows x64 断点/单步/pause/变量；详见 `lanc dap --help`）\n");
    out.push_str(
        "      lanc test [--list] [--filter <子串>] [--exact] [--jobs <N>] [--timeout <秒>] [--retry <N>] [--shuffle[=<种子>]] [--fail-fast] <文件或目录>... —— 跑 `#[test]` 函数（返回 i64 或 ()；i64 0 / () = 通过）；断言 `assert`/`assert_eq`/`assert_ne`（标量、`&str`/`String` 值、标量元素数组/切片/`Vec`；失败 exit 9；详见 `lanc test --help`）；目录递归发现含 `#[test]` 的 `.man`；失败时显示 stdout/stderr；单测超时默认 60s（0=不限）；`--fail-fast` 首个失败后不再启动新测试；`--retry <N>` 失败测试最多 N 次尝试（默认 1 = 不重试）\n",
    );
    out.push_str("      lanc edit <文件.man> [--script <命令文件> | --keys <按键文件>] —— 编辑器核心（脚本驱动/按键记录；全屏前端未接入）\n");
    out.push_str("      lanc audit unsafe <文件.man>        —— unsafe 账本（unsafe 块/Cap 构造/用户地址/用户拷贝；缺理由 E-UNSAFE-REASON）\n");
    out.push('\n');
    out.push_str("发布线（L7p）：\n");
    out.push_str("      lanc --version                      —— 版本 / LLVM / host\n");
    out.push_str("      lanc env --json                     —— 给编辑器/IDE 读的环境（--json 可省，始终输出 JSON）\n");
    out.push_str("      lanc doctor [--json] [--target T]   —— 自检（D1–D16）\n");
    out.push_str("      lanc termcheck                      —— 终端能力探针（输出终端类型/尺寸/颜色/Unicode；只读；详见 `lanc termcheck --help`）\n");
    out.push('\n');
    out.push_str("帮助：\n");
    out.push_str(
        "      lanc <子命令> --help               —— 子命令用法（new/build/run/pkg/target/fmt/doc/edit/audit/doctor/env/lsp/dap；test 用 `lanc test --help`）\n",
    );
    out
}

/// 第 309 轮：子命令级帮助（`lanc <子命令> --help|-h` 与 `lanc help <子命令>`）。
///
/// 统一在此维护（与 `usage_text` 一样只维护一份）：打印到 stdout、退出 0、**不执行子命令**。
/// 此前各子命令各自为政：`new --help` 把 `--help` 当项目名建目录（副作用！）；`build/run/fmt/doc/edit/audit/doctor --help`
/// 报「不认识的参数/选项」；`pkg --help` 去读 mans.toml；`target --help` 退出 2；`env --help` 打 JSON；
/// `lsp/dap --help` 直接起服务等 stdin。`test --help` 由 `test_runner` 打详细选项（不在本表，避免改变既有输出）。
pub(crate) fn subcommand_help(cmd: &str) -> Option<&'static str> {
    Some(match cmd {
        "new" => "用法：lanc new <名字>\n      在当前目录生成 mans.toml + mans.lock + src/main.man（名字用作目录名/包名；只能含字母、数字、`_`、`-`；不能为空、不能以 `-` 开头）。\n",
        "build" => "用法：lanc build [--target T] [-O0..-O3|-Os] [--freestanding] [--overflow-checks=on|off]\n      编当前包（向上找 mans.toml）→ target/<name><后缀>；后缀：host 平台、`--freestanding` 无 `--target` 或 `*-none*` → `.elf`、`*-windows-*` → `.exe`；包构建默认 -O2。\n",
        "run" => "用法：lanc run [同 lanc build 的选项]\n      编当前包并直接执行产物（透传退出码）；默认 -O2。\n",
        "pkg" => "用法：lanc pkg lock|verify [目录]\n      lock   解析 mans.toml，写 mans.lock\n      verify 校验 mans.lock 与当前树一致（不一致非零退出）\n",
        "target" => "用法：lanc target list|add|remove\n      list                   看 host 与已装目标\n      add <triple>           登记编译器已支持的目标\n      add --file <目录|.tar> 离线安装目标包（含 target.toml）\n      remove <triple>        移除已装目标\n",
        "fmt" => "用法：lanc fmt [--check] <文件.man>\n      只动空白的格式化（L6e）；--check 只检查不写文件\n",
        "doc" => "用法：lanc doc [--out 目录] [--format html|md] <文件.man>\n      从 /// 生成文档（默认写 target/doc/<包>/）；`--format md` 打到 stdout，不能和 `--out` 一起用；解析出错仍出残缺文档但 exit 1\n",
        "lsp" => "用法：lanc lsp\n      LSP 服务端（stdio JSON-RPC）。`--help` 只打印用法，不启动服务。\n      已实现：initialize / initialized / shutdown / exit；textDocument/didOpen、textDocument/didChange、textDocument/didClose（清该文件诊断）、textDocument/hover、textDocument/inlayHint（按请求 range 过滤）；服务端推送 textDocument/publishDiagnostics。\n",
        "dap" => "用法：lanc dap\n      DAP 服务端（stdio JSON-RPC；Windows x64）。`--help` 只打印用法，不启动服务；其它参数报错（exit 2）。\n      请求：initialize / launch / configurationDone / setBreakpoints / threads / stackTrace / scopes / variables / evaluate / next / stepIn / stepOut / continue / pause / terminate / disconnect / exceptionInfo。\n      运行中请求：pause / terminate / disconnect / setBreakpoints / threads 即时应答；stackTrace / scopes / variables / evaluate 返回「目标正在运行」；异常停住（reason=exception，含第二次机会）可用 exceptionInfo。\n      调试目标 stdout/stderr：在停点/退出时以 `output` 事件转发（category=stdout/stderr；不实时流式；不继承 DAP 协议管道）。\n      语义：断点（setBreakpoints 仅普通行断点、只支持本次调试的主源文件——其它文件 verified=false + 说明；带 condition/hitCondition/logMessage 的项**不支持**，返回 verified=false + 说明，不静默当普通断点）；stackTrace（startFrame/levels 分页；totalFrames=完整帧数；帧 id 仍为完整栈序号）；单步（stepIn 进调用；next/stepOut 越过调用，返回地址临时断点）；运行中 pause（reason=pause；暂停时清理未决步进）；scopes/variables/evaluate（`-g`）；terminate 结束目标；disconnect(terminateDebuggee=false) 保活脱离（含 pause/断点/单步停住时解冻放行）。\n",
        "edit" => "用法：lanc edit <文件.man> [--script <命令文件> | --keys <按键文件>]\n      编辑器核心（脚本驱动/按键记录；全屏前端未接入）\n",
        "termcheck" => "用法：lanc termcheck\n      终端能力探针：打印终端类型/尺寸/颜色/Unicode 等能力（只读、无副作用；用于诊断/自动化）。\n      `--help` 只打印用法，不执行探针。\n",
        "audit" => "用法：lanc audit unsafe <文件.man>\n      unsafe 账本：列每个函数的 unsafe 块 / Cap 构造 / 用户地址 / 用户拷贝边界；\n      缺 #[unsafe(reason = \"...\")] 即失败（E-UNSAFE-REASON）。\n",
        "doctor" => "用法：lanc doctor [--json] [--target T]\n      自检（D1–D16）；--json 机器读；默认不联网\n",
        "env" => "用法：lanc env --json\n      给编辑器/IDE 读的环境（JSON；`--json` 可省，始终输出 JSON）\n",
        _ => return None,
    })
}

/// D16：如果 lanc 处在**便携包布局**（`bin/lanc` + 同级 `../manifest.json`），
/// 就按 manifest 里的 sha256 逐个校验——回答"包有没有被改坏/改过"。
///
/// 不是签名：只证明**内容没变**，不证明"谁做的"。签名是后续工作。
fn check_portable(exe: &str) -> Check {
    let exe_path = std::path::Path::new(exe);
    let Some(bin_dir) = exe_path.parent() else {
        return skip("D16", "拿不到可执行文件所在目录".to_string());
    };
    let root = match bin_dir.parent() {
        Some(p) => p,
        None => {
            return skip(
                "D16",
                "可执行文件不在 `bin/` 里（不是便携布局）".to_string(),
            )
        }
    };
    let manifest_path = root.join("manifest.json");
    if !manifest_path.is_file() {
        return skip(
            "D16",
            format!(
                "{} 处没有 manifest.json（不是便携包，跳过）",
                root.display()
            ),
        );
    }
    let text = match std::fs::read_to_string(&manifest_path) {
        Ok(t) => t,
        Err(e) => {
            return fail(
                "D16",
                "E-DOCTOR-MANIFEST",
                format!("读不了 manifest.json：{e}"),
                "重装便携包",
            )
        }
    };
    // 容忍 BOM：`Set-Content -Encoding utf8`（Windows PowerShell 5.1）会写 BOM，
    // 记事本/VS 也一样；manifest 是我们自己产的，但不该因为一个 BOM 就判"坏了"。
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let Some(json) = crate::lsp::parse_json(text) else {
        return fail(
            "D16",
            "E-DOCTOR-MANIFEST",
            "manifest.json 不是合法 JSON".to_string(),
            "重装便携包（manifest 坏了就没法校验完整性）",
        );
    };
    let Some(crate::lsp::Json::Arr(files)) = json.get("files") else {
        return fail(
            "D16",
            "E-DOCTOR-MANIFEST",
            "manifest.json 缺 `files` 数组".to_string(),
            "重装便携包",
        );
    };
    // 第 361 轮：`files` 为空数组旧会 `ok("便携包完整（校验 0 个文件）")`——空清单等于「什么都没校验」，
    // 不该报完整；明确 error（便携包清单必须列出文件）。
    if files.is_empty() {
        return fail(
            "D16",
            "E-DOCTOR-MANIFEST",
            "manifest 的 `files` 为空（没有可校验的文件）".to_string(),
            "重装便携包；如果是自己改的，重跑 `dist/package.ps1` 生成新 manifest",
        );
    }
    let mut bad: Vec<String> = Vec::new();
    let mut checked = 0usize;
    // 第 396 轮：记录已列路径（重复条目 → 报「manifest 条目重复」）；同时用于扫描**未列入 manifest 的额外文件**。
    let mut listed: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for f in files {
        // 第 360 轮：**畸形/越界条目不得静默跳过**——此前缺 `path`/`sha256` 的条目 `continue` 静默忽略
        // （清单里把某文件的 sha256 删掉，它就不被校验、D16 仍 `[ok]`；`../x` 路径还能读到包外文件并「校验通过」）。
        let (Some(rel), Some(want)) = (
            f.get("path").and_then(|p| p.as_str()),
            f.get("sha256").and_then(|s| s.as_str()),
        ) else {
            bad.push("manifest 条目缺 path 或 sha256".to_string());
            continue;
        };
        // 第 398 轮：**rooted 路径**（`/tmp/x`、`\tmp\x`）在 Windows 上 `is_absolute()` 为 **false**（无盘符前缀），
        // `root.join("/tmp/x")` 却会跳到当前盘根 `C:\tmp\x`——实测 manifest 写 `/tmp/…/outside.txt` 时 D16 读包外
        // 文件并 `[ok]`（360 的「路径越界/绝对」检查只拦了 `..` 与带盘符/Unix 绝对）。现在 `has_root()`/前导 `/`\
        // 一律按「条目非法」拒绝。
        if rel.is_empty()
            || rel.contains("..")
            || rel.starts_with('/')
            || rel.starts_with('\\')
            || std::path::Path::new(rel).is_absolute()
            || std::path::Path::new(rel).has_root()
            || want.len() != 64
            || !want.chars().all(|c| c.is_ascii_hexdigit())
        {
            bad.push(format!(
                "{rel}（条目非法：路径越界/绝对，或 sha256 不是 64 位十六进制）"
            ));
            continue;
        }
        // 第 410 轮：**manifest 路径用 Windows 反斜杠**（手写清单 `sub\\data.txt`）——旧代码 `listed` 存原样
        // `sub\data.txt`，而额外文件扫描把磁盘相对路径统一成 `sub/data.txt` → 读文件/sha 都对，却报
        // 「未列入 manifest 的额外文件：sub/data.txt」（误报）。现在两种分隔符统一成 `/` 再比较（读文件仍用原始 rel，
        // 让 Windows 的反斜杠路径照常 join；Linux 上反斜杠清单本就非标准，保持现状）。
        let rel_key = rel.replace('\\', "/");
        // 第 418 轮：**Windows 文件系统大小写不敏感**——手写 manifest 写成 `README.MD`/`Bin\\Lanc.exe` 时 `root.join(rel)`
        // 照常读到（sha 也对），但旧 `listed` 存原样大小写、额外文件扫描用磁盘实际大小写（`README.md`/`bin/lanc.exe`）
        // → 同一文件两边 key 不同，既校验通过又报「未列入 manifest 的额外文件」（误报；与 410 反斜杠同类）。
        // 现在 Windows 上比较前统一 ASCII 小写（仅 `cfg(windows)`；Linux 大小写敏感，保持原样）。
        #[cfg(windows)]
        let rel_key = rel_key.to_ascii_lowercase();
        // 第 396 轮：同 path 列两次（manifest 重复条目）旧代码两条各自校验、都过就 [ok]；现在报重复。
        if !listed.insert(rel_key) {
            bad.push(format!("{rel}（manifest 条目重复）"));
            continue;
        }
        let path = root.join(rel);
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(_) => {
                bad.push(format!("{rel}（文件不见了）"));
                continue;
            }
        };
        let got = crate::sha256::hex_digest(&bytes);
        checked += 1;
        // 第 376 轮：**校验 manifest 的 `bytes` 字段**（`dist/package.ps1` / `package.sh` 都会写）——
        // 此前只校 sha256，清单里 bytes 写错/陈旧（例如打包脚本 bug）不会被发现；现在：`bytes` 存在时必须是
        // 非负整数且等于实际大小，否则该条 error；缺 `bytes` 仍只校 sha（兼容手写/旧清单）。
        let mut entry_bad: Vec<String> = Vec::new();
        if let Some(b) = f.get("bytes") {
            let n = b.as_f64();
            let ok_int = n
                .map(|x| {
                    x.is_finite() && x >= 0.0 && x.fract() == 0.0 && x <= 9_007_199_254_740_992.0
                })
                .unwrap_or(false);
            if !ok_int {
                entry_bad.push(format!("{rel}（bytes 字段非法：应为非负整数）"));
            } else {
                let want_bytes = n.unwrap_or(0.0) as u64;
                if want_bytes != bytes.len() as u64 {
                    entry_bad.push(format!(
                        "{rel}（bytes 不符：manifest {want_bytes} vs 实际 {}）",
                        bytes.len()
                    ));
                }
            }
        }
        // 不与 bytes 互斥：bytes 与 sha 可同时不符，两条都报（360 的「哈希不符」回归仍可见 sha256 不符）。
        if got != want.to_ascii_lowercase() {
            entry_bad.push(format!("{rel}（sha256 不符）"));
        }
        bad.extend(entry_bad);
    }
    // 第 396 轮：**额外文件检测**——旧 D16 只校 manifest 列出的文件：往包里塞 `bin/evil.dll` 或改名残留都不会被发现，
    // 仍 `[ok]「便携包完整」`。`dist/package.ps1/sh` 的 manifest 覆盖包内全部文件（先枚举 stage 再写 manifest.json、
    // SBOM 也回填进 files），唯二例外 = `manifest.json` 自身与**正在运行的 `bin/lanc(.exe)` 本体**（测试清单常只列
    // README；运行中的 exe 不可自校验其哈希也合理）。
    let exe_rel = {
        let norm = |p: &std::path::Path| p.canonicalize().ok();
        match (norm(exe_path), norm(root)) {
            (Some(e), Some(r)) => e
                .strip_prefix(&r)
                .ok()
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_default(),
            _ => String::new(),
        }
    };
    let mut extra: Vec<String> = Vec::new();
    collect_unlisted_files(root, root, &listed, &exe_rel, &mut extra);
    extra.sort();
    let total_extra = extra.len();
    for rel in extra.into_iter().take(5) {
        bad.push(format!("{rel}（未列入 manifest 的额外文件）"));
    }
    if total_extra > 5 {
        bad.push(format!(
            "…另有 {} 个未列入 manifest 的额外文件",
            total_extra - 5
        ));
    }
    if bad.is_empty() {
        ok("D16", format!("便携包完整（校验 {checked} 个文件）"))
    } else {
        fail(
            "D16",
            "E-DOCTOR-MANIFEST",
            format!("便携包内容与 manifest 不一致：{}", bad.join("、")),
            "重装便携包；如果是自己改的，重跑 `dist/package.ps1` 生成新 manifest",
        )
    }
}

/// 第 396 轮：收集包内**未列入 manifest** 的文件（D16 完整性扫描；跳过 `manifest.json` 与正在运行的 exe 本体）。
/// 目录递归；只收普通文件；相对路径统一用 `/` 与 manifest 口径一致。
fn collect_unlisted_files(
    dir: &std::path::Path,
    root: &std::path::Path,
    listed: &std::collections::BTreeSet<String>,
    exe_rel: &str,
    out: &mut Vec<String>,
) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            collect_unlisted_files(&path, root, listed, exe_rel, out);
        } else if ft.is_file() {
            let Ok(rel) = path.strip_prefix(root) else {
                continue;
            };
            let rel = rel.to_string_lossy().replace('\\', "/");
            // 第 404 轮：**安装器生成/自带的文件不算「包里多出的文件」**——Inno 安装目录里有 `install-manifest.json`（D61
            // 安装清单，inno.iss [Code] 安装后写）、`manifest-helper.ps1`/`manifest-helper.log`（inno.iss 的 D61 辅助
            // 脚本与日志，不属于便携包 manifest）与 `unins000.dat`/`unins000.exe`（Inno 卸载器）；Linux `install.sh` 也写
            // `install-manifest.json`。396 的额外文件检查没排除它们 → 真实 Inno 验收的 `doctor` 报 D16「未列入 manifest 的
            // 额外文件」（release `9398316` windows-full 的 FULL Inno acceptance 因此失败）。排除后仍然抓真正的塞文件/残留。
            // 第 418 轮：Windows 上 `listed` 用 ASCII 小写 key → 这里比较也要小写（Linux 保持原样，大小写敏感）。
            #[cfg(windows)]
            let listed_key = rel.to_ascii_lowercase();
            #[cfg(not(windows))]
            let listed_key = rel.clone();
            if rel == "manifest.json"
                || rel == exe_rel
                || rel == "install-manifest.json"
                || rel == "manifest-helper.ps1"
                || rel == "manifest-helper.log"
                || (rel.starts_with("unins") && !rel.contains('/'))
                || listed.contains(&listed_key)
            {
                continue;
            }
            out.push(rel);
        }
    }
}

/// 第 403 轮：`lanc doctor` 启动时清扫死进程留下的 `lanc-doctor-smoke-<pid>` 目录（只删已死 PID、非自己）。
fn sweep_dead_doctor_smoke_dirs(my_pid: u32) {
    let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        let Some(rest) = name.strip_prefix("lanc-doctor-smoke-") else {
            continue;
        };
        let Ok(pid) = rest.parse::<u32>() else {
            continue;
        };
        if pid == my_pid || crate::lsp::pid_alive(pid) {
            continue;
        }
        let _ = std::fs::remove_dir_all(ent.path());
    }
}
