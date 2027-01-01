//! `lanc dap` 的端到端回归（Windows x64）。
//!
//! 用真正的 stdio DAP 帧驱动：编译一个 Man 程序，设行断点，跑过去，
//! 查栈帧行号，再继续到退出。比单测 `LineTable` 更能抓住
//! "协议通了但实际断点打不中" 这类问题。

#![cfg(windows)]

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn add(a: i64, b: i64) i64 {
    return a + b
}

fn main() i64 {
    let x = add(1i64, 2i64)
    let y = x + 3i64
    return y
}
";

fn json_path(path: &Path) -> String {
    format!(
        "\"{}\"",
        path.to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
    )
}

/// GL-11e：从 DAP `variables` 响应里取指定变量/寄存器名的 `value` 字符串（`"name":"x","value":"…"`）。
fn dap_var_value(msg: &str, name: &str) -> String {
    let pat = format!("\"name\":\"{name}\",\"value\":\"");
    let i = msg
        .find(&pat)
        .unwrap_or_else(|| panic!("DAP 响应里应有变量/寄存器 {name}：{msg}"))
        + pat.len();
    msg[i..].split('"').next().unwrap_or("").to_string()
}

/// GL-11e（ISS-06 子项 1）：从 `variables` 响应里取指定变量的 `variablesReference`（0 = 不可展开）。
fn dap_var_ref(msg: &str, name: &str) -> u64 {
    let pat = format!("\"name\":\"{name}\",\"value\":\"");
    let i = msg
        .find(&pat)
        .unwrap_or_else(|| panic!("DAP 响应里应有变量 {name}：{msg}"))
        + pat.len();
    let rest = &msg[i..];
    let end = rest
        .find("\"variablesReference\":")
        .unwrap_or_else(|| panic!("变量 {name} 缺 variablesReference：{msg}"));
    rest[end + "\"variablesReference\":".len()..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap_or(0)
}

/// GL-11e（ISS-06 ②b）：从 `variables` 响应里取指定变量的 `declarationLocationReference`（无则 None）。
fn dap_decl_ref(msg: &str, name: &str) -> Option<u64> {
    let pat = format!("\"name\":\"{name}\"");
    let i = msg.find(&pat)?;
    let rest = &msg[i + pat.len()..];
    let next_name = rest.find("\"name\":\"").unwrap_or(rest.len());
    let seg = &rest[..next_name];
    let p = "\"declarationLocationReference\":";
    let j = seg.find(p)? + p.len();
    seg[j..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse()
        .ok()
}

/// 第 299 轮：测试临时目录守卫——测试 panic / 提前返回时也在 Drop 里删除，避免失败运行把
/// `%TEMP%\man-dap-*` 留下（此前失败/中断运行累积 5,000+ 个目录 / 6.86 GB 的根因）。
struct TempDir(PathBuf);

/// 第 368 轮：**清扫陈旧 `man-dap-*` 目录**（只删 mtime 早于 10 分钟的；不碰当前/并发 run 的新鲜目录）。
/// 367 轮全量 dap（102 测试并行）后残留 16 个 `man-dap-*-<pid>`（~19MB，无孤儿进程）：并行高负载下
/// Windows 文件锁/Defender 让删除失败超过 `TempDir::drop` 的 2s 重试。现在：重试放宽到 5s + 启动清扫兜底。
fn sweep_stale_man_dap_dirs() {
    let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    let cutoff = std::time::SystemTime::now() - std::time::Duration::from_secs(10 * 60);
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        if !name.starts_with("man-dap-") {
            continue;
        }
        let Ok(md) = ent.metadata() else { continue };
        if !md.is_dir() {
            continue;
        }
        if md.modified().map(|m| m < cutoff).unwrap_or(false) {
            let _ = std::fs::remove_dir_all(ent.path());
        }
    }
}

impl TempDir {
    fn new(tag: &str) -> Self {
        static SWEEP: std::sync::OnceLock<()> = std::sync::OnceLock::new();
        SWEEP.get_or_init(sweep_stale_man_dap_dirs);
        let p = std::env::temp_dir().join(format!("{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).expect("建测试临时目录");
        Self(p)
    }
}

impl std::ops::Deref for TempDir {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for TempDir {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // 第 310 轮：重试回收——调试目标/子进程 exe 短暂仍被占用时单次 remove 会静默失败（实测 22:09–23:04
        // 残留 12 个 `man-dap-*`）；与 299 `Adapter::drop` 同策略（最多 ~2s）。
        // 第 368 轮：并行全量 dap 时 2s 不够（367 实测 16 个目录残留）；放宽到 5s。
        for _ in 0..100 {
            if std::fs::remove_dir_all(&self.0).is_ok() || !self.0.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
}

/// 第 466 轮：DAP 测试「等一条消息」的超时（默认 60s，可用 `MAN_DAP_RECV_TIMEOUT_SECS` 覆盖）。
///
/// 旧值固定 20s：在满载门/并行测试（107 个 dap 测试 + QEMU + 其它 crate 同时跑）下，
/// `dap_exception_step_in_then_continue_ends_process` 与
/// `dap_pause_during_step_in_into_long_call_then_continue` 偶发 `recv_timeout(20s)` 超时
/// （待修「DAP 测试偶发超时 flake」；非产品逻辑错误——适配器侧无 20s 等待，只有 20ms 轮询）。
/// 提到 60s 并允许环境变量覆盖；失败消息带实际秒数，便于区分"真卡死"与"负载慢"。
fn recv_timeout_secs() -> u64 {
    std::env::var("MAN_DAP_RECV_TIMEOUT_SECS")
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|s| *s > 0)
        .unwrap_or(60)
}

struct Dap {
    child: Child,
    stdin: ChildStdin,
    rx: Receiver<String>,
    seq: i64,
}

impl Dap {
    fn spawn(lanc: &Path) -> Self {
        let mut child = Command::new(lanc)
            .arg("dap")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("启动 lanc dap");
        let stdin = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                let mut len = 0usize;
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        return;
                    }
                    let t = line.trim_end();
                    if t.is_empty() {
                        break;
                    }
                    if let Some(rest) = t.strip_prefix("Content-Length:") {
                        len = rest.trim().parse().unwrap_or(0);
                    }
                }
                if len == 0 {
                    return;
                }
                let mut buf = vec![0u8; len];
                if reader.read_exact(&mut buf).is_err() {
                    return;
                }
                if tx.send(String::from_utf8_lossy(&buf).to_string()).is_err() {
                    return;
                }
            }
        });
        Self {
            child,
            stdin,
            rx,
            seq: 0,
        }
    }

    fn send(&mut self, command: &str, args: &str) {
        self.seq += 1;
        let body = format!(
            "{{\"seq\":{},\"type\":\"request\",\"command\":\"{}\",\"arguments\":{}}}",
            self.seq, command, args
        );
        write!(self.stdin, "Content-Length: {}\r\n\r\n{}", body.len(), body).unwrap();
        self.stdin.flush().unwrap();
    }

    fn recv(&self) -> String {
        let secs = recv_timeout_secs();
        self.rx
            .recv_timeout(Duration::from_secs(secs))
            .unwrap_or_else(|_| {
                panic!("等 DAP 消息超时（{secs}s；可用 MAN_DAP_RECV_TIMEOUT_SECS 覆盖）")
            })
    }

    /// 一直读到包含 `needle` 的消息；中间的消息（事件/别的响应）丢掉。
    fn wait_for(&self, needle: &str) -> String {
        for _ in 0..40 {
            let msg = self.recv();
            if msg.contains(needle) {
                return msg;
            }
        }
        panic!("等不到包含 `{needle}` 的 DAP 消息");
    }

    fn response(&self, seq: i64) -> String {
        self.wait_for(&format!("\"request_seq\":{seq}"))
    }

    /// 第 302 轮：等 DAP 子进程退出（最多 `ms` 毫秒）；返回是否已退出。
    fn wait_exit(&mut self, ms: u64) -> bool {
        let mut waited = 0;
        while waited < ms {
            match self.child.try_wait() {
                Ok(Some(_)) => return true,
                _ => {
                    std::thread::sleep(Duration::from_millis(50));
                    waited += 50;
                }
            }
        }
        false
    }
}

impl Drop for Dap {
    fn drop(&mut self) {
        let pid = self.child.id();
        let _ = self.child.kill();
        let _ = self.child.wait();
        // 第 423 轮：测试强杀 `lanc dap` 时 Adapter::drop 不会跑 → 清掉它的输出捕获日志
        // `%TEMP%\lanc-dap-<adapter-pid>.{stdout,stderr}.log`（正常 disconnect/退出由 Adapter::drop 删；
        // 崩溃遗留由 403 清扫按死 PID 兜底）。
        for name in ["stdout.log", "stderr.log"] {
            let _ =
                std::fs::remove_file(std::env::temp_dir().join(format!("lanc-dap-{pid}.{name}")));
        }
    }
}

#[test]
fn dap_hits_a_line_breakpoint_and_reports_the_frame() {
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-it");
    let src = dir.join("d.man");
    let exe = dir.join("d.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");

    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":12}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 12 行应该能下断点：{bps}"
    );

    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );

    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"reason\":\"breakpoint\"") && stopped.contains("\"line\":12"),
        "没有停在第 12 行：{stopped}"
    );

    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(5);
    assert!(
        stack.contains("\"name\":\"main\"") && stack.contains("\"line\":12"),
        "栈帧不对：{stack}"
    );

    dap.send("scopes", "{\"frameId\":1}");
    let scopes = dap.response(6);
    assert!(scopes.contains("\"Registers\""), "scopes 不对：{scopes}");
    dap.send("variables", "{\"variablesReference\":1}");
    let vars = dap.response(7);
    assert!(vars.contains("\"name\":\"rip\""), "寄存器不对：{vars}");

    dap.send("next", "{\"threadId\":1}");
    dap.response(8);
    let stepped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stepped.contains("\"reason\":\"step\"") && stepped.contains("\"line\":13"),
        "next 应停在下一行 13：{stepped}"
    );

    // 第 174 轮：DAP evaluate 支持当前帧标量局部变量/参数名 + 整数/布尔字面量。
    dap.send(
        "evaluate",
        "{\"expression\":\"x\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ex = dap.response(9);
    assert!(
        ex.contains("\"success\":true")
            && ex.contains("\"result\":\"3\"")
            && ex.contains("\"type\":\"i64\""),
        "evaluate x: {ex}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"y\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ey = dap.response(10);
    assert!(
        ey.contains("\"success\":true") && ey.contains("\"result\":\"6\""),
        "evaluate y: {ey}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"0x2a\",\"context\":\"watch\"}",
    );
    let el = dap.response(11);
    assert!(
        el.contains("\"result\":\"42\"") && el.contains("\"type\":\"i64\""),
        "evaluate 0x2a: {el}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"true\",\"context\":\"watch\"}",
    );
    let eb = dap.response(12);
    assert!(
        eb.contains("\"result\":\"true\"") && eb.contains("\"type\":\"bool\""),
        "evaluate true: {eb}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"missing\",\"context\":\"watch\"}",
    );
    let em = dap.response(13);
    assert!(
        em.contains("\"success\":false"),
        "未知变量 evaluate 应失败：{em}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(14);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":6"),
        "main 应返回 1+2+3=6：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 175 轮：`stopOnEntry` 必须停在 prologue 之后的第一条语句（RSP 已调整），
/// 否则基于 RSP 的 `DW_OP_fbreg` 局部变量会读到未调整栈顶的垃圾。
#[test]
fn dap_stop_on_entry_lands_after_prologue_and_reads_locals() {
    const ENTRY_SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let x = 7i64
    let y = x + 1i64
    return y
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-entry");
    let src = dir.join("e.man");
    let exe = dir.join("e.exe");
    std::fs::write(&src, ENTRY_SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":true}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");

    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );

    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"reason\":\"entry\"") && stopped.contains("\"line\":7"),
        "stopOnEntry 应停在 prologue 后第 7 行（不是函数声明行 6）：{stopped}"
    );

    dap.send("next", "{\"threadId\":1}");
    dap.response(4);
    let stepped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stepped.contains("\"line\":8"),
        "next 应停在 let y（第 8 行）：{stepped}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"x\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ex = dap.response(5);
    assert!(
        ex.contains("\"success\":true") && ex.contains("\"result\":\"7\""),
        "prologue 后应能读到 x=7：{ex}"
    );

    dap.send("next", "{\"threadId\":1}");
    dap.response(6);
    let stepped2 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stepped2.contains("\"line\":9"),
        "next 应停在 return y（第 9 行）：{stepped2}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"y\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ey = dap.response(7);
    assert!(
        ey.contains("\"success\":true") && ey.contains("\"result\":\"8\""),
        "应能读到 y=8：{ey}"
    );

    // 第 176 轮：evaluate 支持整数/bool 标量表达式（优先级/括号/比较/逻辑）。
    dap.send(
        "evaluate",
        "{\"expression\":\"x + y * 2\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ee = dap.response(8);
    assert!(
        ee.contains("\"success\":true")
            && ee.contains("\"result\":\"23\"")
            && ee.contains("\"type\":\"i64\""),
        "evaluate x + y * 2 应为 23：{ee}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(9);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":8"),
        "main 应返回 7+1=8：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 177 轮：DAP Locals/evaluate 显示指针局部变量（`T *` + 地址）。
#[test]
fn dap_shows_pointer_local_address() {
    const PTR_SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let x = 7i64
    let p: *const i64 = (&x) as *const i64
    let y = x + 1i64
    let a = p as usize
    return y + (a as i64) * 0i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-ptr");
    let src = dir.join("p.man");
    let exe = dir.join("p.exe");
    std::fs::write(&src, PTR_SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":11}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 11 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"line\":11"),
        "应停在第 11 行（return）：{stopped}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"p\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ep = dap.response(5);
    assert!(
        ep.contains("\"success\":true")
            && ep.contains("\"type\":\"i64 *\"")
            && ep.contains("\"result\":\"0x"),
        "evaluate p 应显示 i64 * 地址：{ep}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"x\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ex = dap.response(6);
    assert!(
        ex.contains("\"success\":true") && ex.contains("\"result\":\"7\""),
        "evaluate x: {ex}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(7);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":8"),
        "main 应返回 7+1=8：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 216 轮：`evaluate *p` 标量指针解引用（`*const i64` 读值）；非指针明确报错；
/// 第 221 轮：聚合 pointee（`*const Point`→`Point *`）也真实发 baseType，`*pp` 解引用为 `Point` 摘要。
#[test]
fn dap_evaluates_pointer_deref() {
    const DEREF_SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

fn main() i64 {
    let x = 7i64
    let p: *const i64 = (&x) as *const i64
    let pt = Point(3i64, 4i64)
    let pp: *const Point = (&pt) as *const Point
    let y = x + 1i64
    let a = p as usize
    let b = pp as usize
    return y + (a as i64) * 0i64 + (b as i64) * 0i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-deref");
    let src = dir.join("d.man");
    let exe = dir.join("d.exe");
    std::fs::write(&src, DEREF_SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":19}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 19 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"line\":19"),
        "应停在第 19 行（return）：{stopped}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"*p\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let dp = dap.response(5);
    assert!(
        dp.contains("\"success\":true")
            && dp.contains("\"type\":\"i64\"")
            && dp.contains("\"result\":\"7\""),
        "evaluate *p 应显示 7（i64）：{dp}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"*pp\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let dpp = dap.response(6);
    // 第 221 轮：聚合 pointee 指针现在发真实 baseType（`Point *`），`*pp` 可解引用。
    assert!(
        dpp.contains("\"success\":true")
            && dpp.contains("\"type\":\"Point\"")
            && dpp.contains("Point { x: 3, y: 4 }"),
        "evaluate *pp 应解引用聚合 `Point`：{dpp}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"*x\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let dx = dap.response(7);
    assert!(
        dx.contains("\"success\":false") && dx.contains("不是指针"),
        "evaluate *x 应报“不是指针”：{dx}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"p\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ep = dap.response(8);
    assert!(
        ep.contains("\"success\":true")
            && ep.contains("\"type\":\"i64 *\"")
            && ep.contains("\"result\":\"0x"),
        "evaluate p 仍显示地址：{ep}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(9);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":8"), "main 应返回 8：{exited}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 178 轮：DAP 显示结构体局部变量摘要（`Point { x: 1, y: 2 }`；暂不展开子变量）。
#[test]
fn dap_shows_struct_local_summary() {
    const STRUCT_SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

fn main() i64 {
    let p = Point(1i64, 2i64)
    let q = p.x + p.y
    return q
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-struct");
    let src = dir.join("s.man");
    let exe = dir.join("s.exe");
    std::fs::write(&src, STRUCT_SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":14}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 14 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"line\":14"),
        "应停在第 14 行（return）：{stopped}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"p\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ep = dap.response(5);
    assert!(
        ep.contains("\"success\":true")
            && ep.contains("\"result\":\"Point { x: 1, y: 2 }\"")
            && ep.contains("\"type\":\"Point\""),
        "evaluate p 应显示结构体摘要：{ep}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"q\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let eq = dap.response(6);
    assert!(
        eq.contains("\"success\":true") && eq.contains("\"result\":\"3\""),
        "evaluate q 应为 3：{eq}"
    );

    // 第 179 轮：结构体子变量展开（Locals ref=2 → 结构体 ref=1000 → 字段 x/y）。
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(7);
    assert!(
        locals.contains("\"name\":\"p\"") && locals.contains("\"variablesReference\":1000"),
        "Locals 里 p 应带结构体引用 1000：{locals}"
    );
    dap.send("variables", "{\"variablesReference\":1000}");
    let fields = dap.response(8);
    assert!(
        fields.contains("\"name\":\"x\"")
            && fields.contains("\"value\":\"1\"")
            && fields.contains("\"name\":\"y\"")
            && fields.contains("\"value\":\"2\""),
        "展开 p 应得到 x=1、y=2：{fields}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(9);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":3"),
        "main 应返回 1+2=3：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 180/181/182 轮：DAP 显示 String/Vec 聚合（ptr/len/cap）并可展开字段；`String` 读内容；`Vec<i64>` 读前 8 个标量元素。
#[test]
fn dap_shows_string_and_vec_aggregates() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let mut s = string_new()
    string_push_str(s, \"hi\")
    let sl = string_len(s)
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    vec_push(v, 2i64)
    let n = (sl as i64) + (vec_len(v) as i64)
    return n
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-strvec");
    let src = dir.join("sv.man");
    let exe = dir.join("sv.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":14}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 14 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"line\":14"),
        "应停在第 14 行（return）：{stopped}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"s\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let es = dap.response(5);
    assert!(
        es.contains("\"success\":true")
            && es.contains("\"type\":\"String\"")
            && es.contains("\"result\":\"\\\"hi\\\"\""),
        "evaluate s 应显示 String 内容 \"hi\"：{es}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"v\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ev = dap.response(6);
    assert!(
        ev.contains("\"success\":true")
            && ev.contains("\"type\":\"Vec<i64>\"")
            && ev.contains("\"result\":\"Vec<i64> { ptr: 0x")
            && ev.contains("len: 2")
            && ev.contains("elems: [1, 2]"),
        "evaluate v 应显示 Vec<i64> 元素值：{ev}"
    );

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(7);
    assert!(
        locals.contains("\"name\":\"s\"")
            && locals.contains("\"value\":\"\\\"hi\\\"\"")
            && locals.contains("\"variablesReference\":1000"),
        "Locals 里 s 应显示内容并带结构体引用 1000：{locals}"
    );
    assert!(
        locals.contains("\"name\":\"v\"")
            && locals.contains("elems: [1, 2]")
            && locals.contains("\"variablesReference\":1001"),
        "Locals 里 v 应带元素值与结构体引用 1001：{locals}"
    );
    dap.send("variables", "{\"variablesReference\":1001}");
    let vfields = dap.response(8);
    assert!(
        vfields.contains("\"name\":\"len\"")
            && vfields.contains("\"value\":\"2\"")
            && vfields.contains("\"name\":\"ptr\"")
            && vfields.contains("\"value\":\"0x"),
        "展开 v 应得到 ptr/len=2/cap：{vfields}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(9);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":4"),
        "main 应返回 2+2=4：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 183 轮：DAP 显示固定数组局部变量（`[i64; 3]` 摘要 + 字段 0/1/2 展开；≤32 元素）。
#[test]
fn dap_shows_fixed_array_locals() {
    const ARR_SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let a = [1i64, 2i64, 3i64]
    let x = a[0] + a[2]
    return x
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-arr");
    let src = dir.join("arr.man");
    let exe = dir.join("arr.exe");
    std::fs::write(&src, ARR_SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":9}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 9 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"line\":9"),
        "应停在第 9 行（return）：{stopped}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"a\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ea = dap.response(5);
    assert!(
        ea.contains("\"success\":true")
            && ea.contains("\"type\":\"[i64; 3]\"")
            && ea.contains("\"result\":\"[i64; 3] { 0: 1, 1: 2, 2: 3 }\""),
        "evaluate a 应显示数组摘要：{ea}"
    );

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(6);
    assert!(
        locals.contains("\"name\":\"a\"") && locals.contains("\"variablesReference\":1000"),
        "Locals 里 a 应带引用 1000：{locals}"
    );
    dap.send("variables", "{\"variablesReference\":1000}");
    let fields = dap.response(7);
    assert!(
        fields.contains("\"name\":\"0\"")
            && fields.contains("\"value\":\"1\"")
            && fields.contains("\"name\":\"1\"")
            && fields.contains("\"value\":\"2\"")
            && fields.contains("\"name\":\"2\"")
            && fields.contains("\"value\":\"3\""),
        "展开 a 应得到 0=1/1=2/2=3：{fields}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(8);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":4"),
        "main 应返回 1+3=4：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// GL-11e（ISS-20270101-06 子项 1）：`Box<T>`/`HashMap<K,V>` 局部现在有 DWARF 类型/变量 DIE
/// （合成 `Box<T> { ptr }` / `HashMap<K, V> { ptr, len, cap }`）；DAP Locals 可见、`evaluate` 可用、可展开字段。
#[test]
fn dap_shows_box_and_hashmap_locals() {
    const BOXHM_SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let b: Box<i64> = box_new(42i64)
    let bv = *b
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, 7i64, 70i64)
    let mv = hashmap_get(m, 7i64)
    return bv + mv
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-boxhm");
    let src = dir.join("boxhm.man");
    let exe = dir.join("boxhm.exe");
    std::fs::write(&src, BOXHM_SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":12}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 12 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"line\":12"),
        "应停在第 12 行（return）：{stopped}"
    );

    // evaluate b：Box<i64> 合成聚合摘要（ptr 为堆地址，不解引用）。
    dap.send(
        "evaluate",
        "{\"expression\":\"b\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let eb = dap.response(5);
    assert!(
        eb.contains("\"success\":true")
            && eb.contains("\"type\":\"Box<i64>\"")
            && eb.contains("Box<i64> { ptr: 0x"),
        "evaluate b 应显示 Box<i64> 摘要：{eb}"
    );

    // evaluate m：HashMap<i64, i64> 元数据（insert 后 len=1）。
    dap.send(
        "evaluate",
        "{\"expression\":\"m\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let em = dap.response(6);
    assert!(
        em.contains("\"success\":true")
            && em.contains("\"type\":\"HashMap<i64, i64>\"")
            && em.contains("HashMap<i64, i64> { ptr: 0x")
            && em.contains("len: 1"),
        "evaluate m 应显示 HashMap 摘要（len=1）：{em}"
    );

    // Locals 列出 b/m，且两者都可展开（variablesReference >= 1000）。
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(7);
    assert!(
        locals.contains("\"name\":\"b\"") && locals.contains("\"type\":\"Box<i64>\""),
        "Locals 应列出 b/Box<i64>：{locals}"
    );
    assert!(
        locals.contains("\"name\":\"m\"") && locals.contains("\"type\":\"HashMap<i64, i64>\""),
        "Locals 应列出 m/HashMap<i64, i64>：{locals}"
    );
    let bref = dap_var_ref(&locals, "b");
    let mref = dap_var_ref(&locals, "m");
    assert!(
        bref >= 1000 && mref >= 1000,
        "b/m 应可展开：b={bref} m={mref} locals={locals}"
    );

    dap.send("variables", &format!("{{\"variablesReference\":{bref}}}"));
    let bfields = dap.response(8);
    assert!(
        bfields.contains("\"name\":\"ptr\"") && bfields.contains("\"value\":\"0x"),
        "展开 b 应列出 ptr 地址：{bfields}"
    );

    dap.send("variables", &format!("{{\"variablesReference\":{mref}}}"));
    let mfields = dap.response(9);
    assert!(
        mfields.contains("\"name\":\"ptr\"")
            && mfields.contains("\"name\":\"len\"")
            && mfields.contains("\"name\":\"cap\"")
            && mfields.contains("\"value\":\"1\""),
        "展开 m 应列出 ptr/len=1/cap：{mfields}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(10);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":112"),
        "main 应返回 42+70=112：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// GL-11e（ISS-20270101-06 子项 3 复核）：`print(...)` 调用行在 `-g` 行表有独立行（`!DILocation` line 与
/// `llvm-dwarfdump --debug-line` 行覆盖 print 调用）；断点设在该行可解析并停在该行（不再归到前一行）。
#[test]
fn dap_breakpoint_on_print_line_hits() {
    const PRINT_SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let used = 7i64
    print(\"in=@{used}\\n\")
    return 0i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-printline");
    let src = dir.join("printline.man");
    let exe = dir.join("printline.exe");
    std::fs::write(&src, PRINT_SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":7}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "print 行（第 7 行）应能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"line\":7"),
        "应停在 print 行（第 7 行），不是前一行 6：{stopped}"
    );
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(5);
    assert!(
        locals.contains("\"name\":\"used\"") && locals.contains("\"value\":\"7\""),
        "print 行 Locals 应可见 used=7：{locals}"
    );
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(6);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":0"),
        "main 应 exit 0：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 184 轮：DAP 显示切片参数 `&[i64]` 的 `ptr/len` 与前 8 个标量/指针元素（`elems: [...]`）。
#[test]
fn dap_shows_slice_elements() {
    const SLICE_SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn sum(xs: &[i64]) i64 {
    let n = xs[0] + xs[1] + xs[2]
    return n
}

fn main() i64 {
    let a: [i64; 3] = [1i64, 2i64, 3i64]
    return sum(&a)
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-slice");
    let src = dir.join("sl.man");
    let exe = dir.join("sl.exe");
    std::fs::write(&src, SLICE_SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":8}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 8 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"line\":8"),
        "应停在第 8 行（return）：{stopped}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"xs\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ex = dap.response(5);
    assert!(
        ex.contains("\"success\":true")
            && ex.contains("\"type\":\"&[i64]\"")
            && ex.contains("\"result\":\"&[i64] { ptr: 0x")
            && ex.contains("len: 3")
            && ex.contains("elems: [1, 2, 3]"),
        "evaluate xs 应显示切片元素：{ex}"
    );

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(6);
    assert!(
        locals.contains("\"name\":\"xs\"")
            && locals.contains("elems: [1, 2, 3]")
            && locals.contains("\"variablesReference\":1000"),
        "Locals 里 xs 应带元素与引用 1000：{locals}"
    );
    dap.send("variables", "{\"variablesReference\":1000}");
    let fields = dap.response(7);
    assert!(
        fields.contains("\"name\":\"len\"") && fields.contains("\"value\":\"3\""),
        "展开 xs 应得到 len=3：{fields}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(8);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":6"),
        "main 应返回 1+2+3=6：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 184 轮：DAP 显示 `&str` 参数内容（读 `ptr+len`；此前只测过 `String` 局部变量）。
#[test]
fn dap_shows_str_param_content() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn slen(s: &str) i64 {
    let n = 2i64
    return n
}

fn main() i64 {
    return slen(\"hi\")
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-strparam");
    let src = dir.join("sp.man");
    let exe = dir.join("sp.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":8}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 8 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"line\":8"),
        "应停在第 8 行（return）：{stopped}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"s\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let es = dap.response(5);
    assert!(
        es.contains("\"success\":true")
            && es.contains("\"type\":\"&str\"")
            && es.contains("\"result\":\"\\\"hi\\\"\""),
        "evaluate s 应显示 &str 内容 \"hi\"：{es}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(6);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":2"), "main 应返回 2：{exited}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 185 轮：DAP 显示单位变体枚举参数（`Color::Green`；未知 tag 显示 `Color(tag)`）。
#[test]
fn dap_shows_unit_enum_param() {
    const ENUM_SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

enum Color {
    Red,
    Green,
    Blue,
}

fn pick(c: Color) i64 {
    return match c {
        Color::Red => 1i64,
        Color::Green => 2i64,
        Color::Blue => 3i64,
    }
}

fn main() i64 {
    let c = Color::Green
    return pick(c)
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-enum");
    let src = dir.join("en.man");
    let exe = dir.join("en.exe");
    std::fs::write(&src, ENUM_SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":13}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 13 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"line\":13"),
        "应停在第 13 行（return match）：{stopped}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"c\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ec = dap.response(5);
    assert!(
        ec.contains("\"success\":true")
            && ec.contains("\"type\":\"Color\"")
            && ec.contains("\"result\":\"Color::Green\""),
        "evaluate c 应显示 Color::Green：{ec}"
    );

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(6);
    assert!(
        locals.contains("\"name\":\"c\"") && locals.contains("\"value\":\"Color::Green\""),
        "Locals 里 c 应为 Color::Green：{locals}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(7);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":2"), "main 应返回 2：{exited}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 186 轮：`evaluate` 支持成员/下标路径（`p.x`、`a[1]`、`a.len`、`v[1]`、`v.len`；只观察）。
#[test]
fn dap_evaluates_member_and_index_paths() {
    const PATH_SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

fn main() i64 {
    let p = Point(7i64, 8i64)
    let a = [1i64, 2i64, 3i64]
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 4i64)
    vec_push(v, 5i64)
    let n = (p.x + a[1]) + (vec_len(v) as i64)
    return n
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-path");
    let src = dir.join("pa.man");
    let exe = dir.join("pa.exe");
    std::fs::write(&src, PATH_SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":18}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 18 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"line\":18"),
        "应停在第 18 行（return n）：{stopped}"
    );

    for (seq, expr, result, ty) in [
        (5i64, "p.x", "7", "i64"),
        (6, "p.y", "8", "i64"),
        (7, "a[1]", "2", "i64"),
        (8, "a.len", "3", "usize"),
        (9, "v[1]", "5", "i64"),
        (10, "v.len", "2", "u64"),
    ] {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let r = dap.response(seq);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{result}\""))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "evaluate {expr} 应得到 {result} / {ty}：{r}"
        );
    }

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(11);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":11"),
        "main 应返回 7+2+2=11：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 188/269 轮：>32 元素固定数组——摘要仍显示前 32 个字段 + `... (N total)`；`.len` 取真实长度；
/// 第 269 轮起 `a[32]`/`a[39]` 可求值（直接按元素步长读内存）、展开列出 0..39、越界 `a[40]` 明确报错。
#[test]
fn dap_shows_large_array_locals() {
    const LARGE_SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let a: [i64; 40] = [7i64; 40]
    let n = a[0] + a[39]
    return n
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-large");
    let src = dir.join("la.man");
    let exe = dir.join("la.exe");
    std::fs::write(&src, LARGE_SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":9}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 9 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"line\":9"),
        "应停在第 9 行（return n）：{stopped}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"a\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ea = dap.response(5);
    assert!(
        ea.contains("\"success\":true")
            && ea.contains("\"type\":\"[i64; 40]\"")
            && ea.contains("... (40 total)"),
        "evaluate a 应显示 [i64; 40] 截断摘要：{ea}"
    );
    for (seq, expr, result, ty) in [
        (6i64, "a.len", "40", "usize"),
        (7, "a[0]", "7", "i64"),
        (8, "a[31]", "7", "i64"),
        (9, "a[32]", "7", "i64"),
        (10, "a[39]", "7", "i64"),
    ] {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let r = dap.response(seq);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{result}\""))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "evaluate {expr} 应得到 {result} / {ty}：{r}"
        );
    }
    // 第 269 轮：>32 下标不再受“仅前 32 个”限制；越界仍明确报错。
    dap.send(
        "evaluate",
        "{\"expression\":\"a[40]\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let outside = dap.response(11);
    assert!(
        !outside.contains("\"success\":true") && outside.contains("越界（数组长度 40）"),
        "a[40] 应报越界：{outside}"
    );

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(12);
    assert!(
        locals.contains("\"name\":\"a\"")
            && locals.contains("... (40 total)")
            && locals.contains("\"variablesReference\":1000"),
        "Locals 里 a 应截断显示并带引用 1000：{locals}"
    );
    dap.send("variables", "{\"variablesReference\":1000}");
    let fields = dap.response(13);
    assert!(
        fields.contains("\"name\":\"0\"")
            && fields.contains("\"name\":\"31\"")
            && fields.contains("\"name\":\"32\"")
            && fields.contains("\"name\":\"39\"")
            && fields.contains("\"value\":\"7\"")
            && !fields.contains("... (40 total)"),
        "展开 a 应列出 0..39（全部 40 个），不再只有 0..31：{fields}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(14);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":14"),
        "main 应返回 7+7=14：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 191 轮：带载荷枚举显示变体名（`Msg::Move`）；第 197 轮起显示/展开 payload 值（`Msg::Move(9)`）。
#[test]
fn dap_shows_payload_enum_variant() {
    const PAYLOAD_SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

enum Msg {
    Quit,
    Move(i64),
}

fn pick(m: Msg) i64 {
    return match m {
        Msg::Quit => 1i64,
        Msg::Move(x) => x,
    }
}

fn main() i64 {
    let m = Msg::Move(9i64)
    return pick(m)
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-payload");
    let src = dir.join("pl.man");
    let exe = dir.join("pl.exe");
    std::fs::write(&src, PAYLOAD_SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":12}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 12 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"line\":12"),
        "应停在第 12 行（return match）：{stopped}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"m\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let em = dap.response(5);
    assert!(
        em.contains("\"success\":true")
            && em.contains("\"type\":\"Msg\"")
            && em.contains("\"result\":\"Msg::Move(9)\""),
        "evaluate m 应显示 Msg::Move(9)：{em}"
    );

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(6);
    assert!(
        locals.contains("\"name\":\"m\"")
            && locals.contains("\"value\":\"Msg::Move(9)\"")
            && locals.contains("\"variablesReference\":1000"),
        "Locals 里 m 应为 Msg::Move(9) 且可展开：{locals}"
    );

    // 第 197 轮：payload 字段展开（位置字段名 "0"）与 evaluate 路径 `m.0` / `m[0]`。
    dap.send("variables", "{\"variablesReference\":1000}");
    let payload = dap.response(7);
    assert!(
        payload.contains("\"name\":\"0\"")
            && payload.contains("\"value\":\"9\"")
            && payload.contains("\"type\":\"i64\""),
        "payload 展开应显示 0 = 9：{payload}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"m.0\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let e0 = dap.response(8);
    assert!(
        e0.contains("\"success\":true") && e0.contains("\"result\":\"9\""),
        "evaluate m.0 应为 9：{e0}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"m[0]\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let e1 = dap.response(9);
    assert!(
        e1.contains("\"success\":true") && e1.contains("\"result\":\"9\""),
        "evaluate m[0] 应为 9：{e1}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(10);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");

    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":9"), "main 应返回 9：{exited}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 199 轮：结构体字段里的枚举（`Holder { color: Color, msg: Msg }`）、`Vec<Msg>` 元素与下标、
/// 枚举 DIE 真实大小（`Vec<Enum>` 步长）。
#[test]
fn dap_shows_enum_fields_and_vec_elements() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

enum Color {
    Red,
    Green,
    Blue,
}

enum Msg {
    Quit,
    Move(i64),
}

struct Holder {
    color: Color,
    msg: Msg,
}

fn main() i64 {
    let h = Holder(Color::Green, Msg::Move(7i64))
    let mut v: Vec<Msg> = vec_new()
    vec_push(v, Msg::Move(9i64))
    vec_push(v, Msg::Quit)
    let n = vec_len(v) as i64
    let hc = match h.color {
        Color::Red => 0i64,
        Color::Green => 1i64,
        Color::Blue => 2i64,
    }
    return n + hc
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-enum-fields");
    let src = dir.join("ef.man");
    let exe = dir.join("ef.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":33}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 33 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":33"), "应停在第 33 行：{stopped}");

    dap.send(
        "evaluate",
        "{\"expression\":\"h\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let eh = dap.response(5);
    assert!(
        eh.contains("\"success\":true")
            && eh.contains("\"type\":\"Holder\"")
            && eh.contains("\"result\":\"Holder { color: Color::Green, msg: Msg::Move(7) }\""),
        "evaluate h 应显示结构体里的枚举字段：{eh}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"v\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ev = dap.response(6);
    assert!(
        ev.contains("\"success\":true")
            && ev.contains("\"type\":\"Vec<Msg>\"")
            && ev.contains("elems: [Msg::Move(9), Msg::Quit]"),
        "evaluate v 应显示 Vec<Msg> 元素：{ev}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"v[0]\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ev0 = dap.response(7);
    assert!(
        ev0.contains("\"success\":true") && ev0.contains("\"result\":\"Msg::Move(9)\""),
        "evaluate v[0] 应为 Msg::Move(9)：{ev0}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"v[1]\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ev1 = dap.response(8);
    assert!(
        ev1.contains("\"success\":true") && ev1.contains("\"result\":\"Msg::Quit\""),
        "evaluate v[1] 应为 Msg::Quit：{ev1}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"h.color\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ec = dap.response(9);
    assert!(
        ec.contains("\"success\":true") && ec.contains("\"result\":\"Color::Green\""),
        "evaluate h.color 应为 Color::Green：{ec}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"h.msg\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let em = dap.response(10);
    assert!(
        em.contains("\"success\":true") && em.contains("\"result\":\"Msg::Move(7)\""),
        "evaluate h.msg 应为 Msg::Move(7)：{em}"
    );

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(11);
    assert!(
        locals.contains("\"name\":\"h\"")
            && locals.contains("\"value\":\"Holder { color: Color::Green, msg: Msg::Move(7) }\"")
            && locals.contains("\"variablesReference\":1000")
            && locals.contains("\"name\":\"v\"")
            && locals.contains("elems: [Msg::Move(9), Msg::Quit]")
            && locals.contains("\"variablesReference\":1001"),
        "Locals 里 h/v 应显示枚举字段/元素：{locals}"
    );

    dap.send("variables", "{\"variablesReference\":1000}");
    let hf = dap.response(12);
    assert!(
        hf.contains("\"name\":\"color\"")
            && hf.contains("\"value\":\"Color::Green\"")
            && hf.contains("\"name\":\"msg\"")
            && hf.contains("\"value\":\"Msg::Move(7)\""),
        "Holder 展开应显示枚举字段值：{hf}"
    );

    dap.send("variables", "{\"variablesReference\":1001}");
    let vf = dap.response(13);
    assert!(
        vf.contains("\"name\":\"ptr\"")
            && vf.contains("\"name\":\"len\"")
            && vf.contains("\"value\":\"2\""),
        "Vec<Msg> 展开仍应有 ptr/len/cap（len=2）：{vf}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(14);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":3"), "main 应返回 3：{exited}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 197 轮：多字段 payload（`Line(i64, i64)`）与结构体 payload（`Box(Point)`）的显示/展开/求值。
#[test]
fn dap_shows_payload_enum_fields_and_struct_payload() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

enum Shape {
    Dot,
    Line(i64, i64),
    Box(Point),
}

fn score(s: Shape, t: Shape) i64 {
    return match s {
        Shape::Dot => 0i64,
        Shape::Line(a, b) => a * 10i64 + b,
        Shape::Box(p) => p.x + p.y,
    } + match t {
        Shape::Dot => 1i64,
        Shape::Line(a, b) => a + b,
        Shape::Box(p) => p.x + p.y,
    }
}

fn main() i64 {
    let s = Shape::Line(3i64, 4i64)
    let t = Shape::Box(Point(1i64, 2i64))
    return score(s, t)
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-payload-fields");
    let src = dir.join("pf.man");
    let exe = dir.join("pf.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":18}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 18 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":18"), "应停在第 18 行：{stopped}");

    // s = Line(3, 4)，t = Box(Point(1, 2))
    dap.send(
        "evaluate",
        "{\"expression\":\"s\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let es = dap.response(5);
    assert!(
        es.contains("\"success\":true") && es.contains("\"result\":\"Shape::Line(3, 4)\""),
        "evaluate s 应为 Shape::Line(3, 4)：{es}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"t\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let et = dap.response(6);
    assert!(
        et.contains("\"success\":true")
            && et.contains("\"result\":\"Shape::Box(Point { x: 1, y: 2 })\""),
        "evaluate t 应为 Shape::Box(Point {{ x: 1, y: 2 }})：{et}"
    );

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(7);
    assert!(
        locals.contains("\"name\":\"s\"")
            && locals.contains("\"value\":\"Shape::Line(3, 4)\"")
            && locals.contains("\"name\":\"t\"")
            && locals.contains("\"value\":\"Shape::Box(Point { x: 1, y: 2 })\""),
        "Locals 里 s/t 应带 payload：{locals}"
    );

    dap.send("variables", "{\"variablesReference\":1000}");
    let ps = dap.response(8);
    assert!(
        ps.contains("\"name\":\"0\"")
            && ps.contains("\"value\":\"3\"")
            && ps.contains("\"name\":\"1\"")
            && ps.contains("\"value\":\"4\""),
        "s 的 payload 展开应为 0=3、1=4：{ps}"
    );

    dap.send("variables", "{\"variablesReference\":1001}");
    let pt = dap.response(9);
    assert!(
        pt.contains("\"name\":\"0\"")
            && pt.contains("\"value\":\"Point { x: 1, y: 2 }\"")
            && pt.contains("\"type\":\"Point\""),
        "t 的 payload 展开应为 0=Point {{ x: 1, y: 2 }}：{pt}"
    );

    dap.send("variables", "{\"variablesReference\":1002}");
    let pt_fields = dap.response(10);
    assert!(
        pt_fields.contains("\"name\":\"x\"")
            && pt_fields.contains("\"value\":\"1\"")
            && pt_fields.contains("\"name\":\"y\"")
            && pt_fields.contains("\"value\":\"2\""),
        "Point payload 字段应可继续展开：{pt_fields}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"s.0\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let e0 = dap.response(11);
    assert!(
        e0.contains("\"success\":true") && e0.contains("\"result\":\"3\""),
        "evaluate s.0 应为 3：{e0}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"s[1]\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let e1 = dap.response(12);
    assert!(
        e1.contains("\"success\":true") && e1.contains("\"result\":\"4\""),
        "evaluate s[1] 应为 4：{e1}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"t.0\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let e2 = dap.response(13);
    assert!(
        e2.contains("\"success\":true") && e2.contains("\"result\":\"Point { x: 1, y: 2 }\""),
        "evaluate t.0 应为 Point {{ x: 1, y: 2 }}：{e2}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(14);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":37"),
        "main 应返回 37：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 201 轮：`Vec<结构体>`/`Vec<String>` 元素显示（`elems: [Point { x: 1, y: 2 }, ...]`、
/// `elems: ["hi", "yo"]`）与下标求值（`pts[0]`、`names[1]`）。
#[test]
fn dap_shows_vec_of_structs_and_strings() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

fn main() i64 {
    let mut pts: Vec<Point> = vec_new()
    vec_push(pts, Point(1i64, 2i64))
    vec_push(pts, Point(3i64, 4i64))
    let mut names: Vec<String> = vec_new()
    let a = string_from(\"hi\")
    vec_push(names, a)
    let b = string_from(\"yo\")
    vec_push(names, b)
    let p = Point(5i64, 6i64)
    let s = string_from(\"hold\")
    let n = (vec_len(pts) as i64) + (vec_len(names) as i64)
    let m = p.x + (string_len(s) as i64)
    return n + m
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-vec-agg");
    let src = dir.join("va.man");
    let exe = dir.join("va.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":24}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 24 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":24"), "应停在第 24 行：{stopped}");

    dap.send(
        "evaluate",
        "{\"expression\":\"pts\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ep = dap.response(5);
    assert!(
        ep.contains("\"success\":true")
            && ep.contains("\"type\":\"Vec<Point>\"")
            && ep.contains("elems: [Point { x: 1, y: 2 }, Point { x: 3, y: 4 }]"),
        "evaluate pts 应显示 Vec<Point> 元素：{ep}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"names\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let en = dap.response(6);
    assert!(
        en.contains("\"success\":true")
            && en.contains("\"type\":\"Vec<String>\"")
            && en.contains("elems: [\\\"hi\\\", \\\"yo\\\"]"),
        "evaluate names 应显示 Vec<String> 元素：{en}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"pts[0]\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ep0 = dap.response(7);
    assert!(
        ep0.contains("\"success\":true") && ep0.contains("\"result\":\"Point { x: 1, y: 2 }\""),
        "evaluate pts[0] 应为 Point {{ x: 1, y: 2 }}：{ep0}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"names[1]\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let en1 = dap.response(8);
    assert!(
        en1.contains("\"success\":true") && en1.contains("\"result\":\"\\\"yo\\\"\""),
        "evaluate names[1] 应为 \"yo\"：{en1}"
    );

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(9);
    assert!(
        locals.contains("\"name\":\"pts\"")
            && locals.contains("elems: [Point { x: 1, y: 2 }, Point { x: 3, y: 4 }]")
            && locals.contains("\"name\":\"names\"")
            && locals.contains("elems: [\\\"hi\\\", \\\"yo\\\"]"),
        "Locals 里 pts/names 应显示聚合元素：{locals}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(10);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":13"),
        "main 应返回 13：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 217 轮：`Vec<&str>` 元素显示内容（类型名 `Vec<&str>`、`elems: ["hi", "yo"]`、`evaluate v[0]`），
/// 不再把 16 字节 `&str` 矮引用误当 8 字节指针（`Vec<str *>`）。
#[test]
fn dap_shows_vec_of_str_refs() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let a = string_from(\"hi\")
    let b = string_from(\"yo\")
    let mut v: Vec<&str> = vec_new()
    vec_push(v, &a)
    vec_push(v, &b)
    let arr = [1i64, 2i64, 3i64]
    let mut vs: Vec<&[i64]> = vec_new()
    vec_push(vs, &arr as &[i64])
    let n = vec_len(v)
    let m = vec_len(vs)
    let mut total = 0i64
    for x in v {
        total = total + (x.len as i64)
    }
    return (n as i64) * 10i64 + total + (m as i64) * 100i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-vec-str");
    let src = dir.join("vs.man");
    let exe = dir.join("vs.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":21}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 21 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":21"), "应停在第 21 行：{stopped}");

    dap.send(
        "evaluate",
        "{\"expression\":\"v\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ev = dap.response(5);
    assert!(
        ev.contains("\"success\":true")
            && ev.contains("\"type\":\"Vec<&str>\"")
            && ev.contains("elems: [\\\"hi\\\", \\\"yo\\\"]"),
        "evaluate v 应显示 Vec<&str> 与字符串元素：{ev}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"v[0]\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let e0 = dap.response(6);
    assert!(
        e0.contains("\"success\":true") && e0.contains("\"result\":\"\\\"hi\\\"\""),
        "evaluate v[0] 应为 \"hi\"：{e0}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"vs\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let es = dap.response(7);
    assert!(
        es.contains("\"success\":true")
            && es.contains("\"type\":\"Vec<&[i64]>\"")
            && es.contains("elems: [1, 2, 3]"),
        "evaluate vs 应显示 Vec<&[i64]> 与切片元素：{es}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"vs[0]\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let es0 = dap.response(8);
    assert!(
        es0.contains("\"success\":true")
            && es0.contains("&[i64] {")
            && es0.contains("elems: [1, 2, 3]"),
        "evaluate vs[0] 应为 &[i64] {{ ... elems: [1, 2, 3] }}：{es0}"
    );

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(9);
    assert!(
        locals.contains("\"name\":\"v\"")
            && locals.contains("Vec<&str>")
            && locals.contains("elems: [\\\"hi\\\", \\\"yo\\\"]")
            && locals.contains("\"name\":\"vs\"")
            && locals.contains("Vec<&[i64]>")
            && locals.contains("elems: [1, 2, 3]"),
        "Locals 里 v/vs 应显示 Vec<&str>/Vec<&[i64]> 与元素：{locals}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(10);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":124"),
        "main 应返回 2*10+(2+2)+1*100=124：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 220 轮：`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>` 元素解引用显示（`elems: ["hi", "yo"]`、
/// `Point { x: 3, y: 4 }`、`Msg::Move(9)`），`v[0]`/`vp[0].x`/`vm[0].0` 路径可用。
#[test]
fn dap_shows_vec_of_aggregate_refs() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

enum Msg {
    Move(i64),
    Quit,
}

fn main() i64 {
    let a = string_from(\"hi\")
    let b = string_from(\"yo\")
    let mut vs: Vec<&String> = vec_new()
    vec_push(vs, &a)
    vec_push(vs, &b)
    let p = Point(3i64, 4i64)
    let mut vp: Vec<&Point> = vec_new()
    vec_push(vp, &p)
    let m = Msg::Move(9i64)
    let mut vm: Vec<&Msg> = vec_new()
    vec_push(vm, &m)
    let n = vec_len(vs)
    let k = vec_len(vp)
    let j = vec_len(vm)
    return (n as i64) * 10i64 + (k as i64) * 100i64 + (j as i64) * 1000i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-vec-aggref");
    let src = dir.join("va.man");
    let exe = dir.join("va.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":31}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 31 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":31"), "应停在第 31 行：{stopped}");

    dap.send(
        "evaluate",
        "{\"expression\":\"vs\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ev = dap.response(5);
    assert!(
        ev.contains("\"success\":true")
            && ev.contains("\"type\":\"Vec<String *>\"")
            && ev.contains("elems: [\\\"hi\\\", \\\"yo\\\"]"),
        "evaluate vs 应解引用显示 Vec<&String> 内容：{ev}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"vs[0]\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let e0 = dap.response(6);
    assert!(
        e0.contains("\"success\":true") && e0.contains("\"result\":\"\\\"hi\\\"\""),
        "evaluate vs[0] 应为 \"hi\"：{e0}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"vp\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ep = dap.response(7);
    assert!(
        ep.contains("\"success\":true")
            && ep.contains("\"type\":\"Vec<Point *>\"")
            && ep.contains("elems: [Point { x: 3, y: 4 }]"),
        "evaluate vp 应解引用显示 Vec<&Point>：{ep}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"vp[0].x\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let epx = dap.response(8);
    assert!(
        epx.contains("\"success\":true") && epx.contains("\"result\":\"3\""),
        "evaluate vp[0].x 应为 3：{epx}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"vm\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let em = dap.response(9);
    assert!(
        em.contains("\"success\":true")
            && em.contains("\"type\":\"Vec<Msg *>\"")
            && em.contains("elems: [Msg::Move(9)]"),
        "evaluate vm 应解引用显示 Vec<&Msg>：{em}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"vm[0].0\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let em0 = dap.response(10);
    assert!(
        em0.contains("\"success\":true") && em0.contains("\"result\":\"9\""),
        "evaluate vm[0].0 应为 9：{em0}"
    );

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(11);
    assert!(
        locals.contains("\"name\":\"vs\"")
            && locals.contains("elems: [\\\"hi\\\", \\\"yo\\\"]")
            && locals.contains("\"name\":\"vp\"")
            && locals.contains("elems: [Point { x: 3, y: 4 }]")
            && locals.contains("\"name\":\"vm\"")
            && locals.contains("elems: [Msg::Move(9)]"),
        "Locals 里 vs/vp/vm 应解引用显示元素：{locals}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(12);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":1120"),
        "main 应返回 2*10+1*100+1*1000=1120：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 221/222 轮：聚合 pointee 指针真实 DWARF baseType——`*const Point`/`*const Msg`/`&String`
/// 的类型名是 `Point *`/`Msg *`/`String *`，`*p` 可解引用（结构体摘要/枚举变体+payload/字符串内容）；
/// 自引用 `struct Node { next: *const Node }` 的 `next` 是 `Node *`（前向引用），`*node.next` 可解引用。
#[test]
fn dap_derefs_aggregate_pointers() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

enum Msg {
    Move(i64),
    Quit,
}

struct Node {
    val: i64,
    next: *const Node,
}

fn main() i64 {
    let pt = Point(3i64, 4i64)
    let pp: *const Point = (&pt) as *const Point
    let m = Msg::Move(9i64)
    let mp: *const Msg = (&m) as *const Msg
    let s = string_from(\"hi\")
    let sp: &String = &s
    let mut node = Node(1i64, (&pt) as *const Point as *const Node)
    node.next = &node as *const Node
    let y = pt.x + 1i64
    let a = pp as usize
    let b = mp as usize
    let c = sp as usize
    let d = node.val
    return y + (a as i64) * 0i64 + (b as i64) * 0i64 + (c as i64) * 0i64 + d * 0i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-aggptr");
    let src = dir.join("ap.man");
    let exe = dir.join("ap.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":35}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 35 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":35"), "应停在第 35 行：{stopped}");

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };

    let e_pp = eval(&mut dap, "pp");
    assert!(
        e_pp.contains("\"success\":true")
            && e_pp.contains("\"type\":\"Point *\"")
            && e_pp.contains("\"result\":\"0x"),
        "pp 应是 `Point *` 地址（不再是 void *）：{e_pp}"
    );
    let e_dpp = eval(&mut dap, "*pp");
    assert!(
        e_dpp.contains("\"success\":true")
            && e_dpp.contains("\"type\":\"Point\"")
            && e_dpp.contains("Point { x: 3, y: 4 }"),
        "*pp 应解引用为 Point 摘要：{e_dpp}"
    );
    let e_mp = eval(&mut dap, "mp");
    assert!(
        e_mp.contains("\"success\":true") && e_mp.contains("\"type\":\"Msg *\""),
        "mp 应是 `Msg *`：{e_mp}"
    );
    let e_dmp = eval(&mut dap, "*mp");
    assert!(
        e_dmp.contains("\"success\":true")
            && e_dmp.contains("\"type\":\"Msg\"")
            && e_dmp.contains("Msg::Move(9)"),
        "*mp 应解引用为枚举变体+payload：{e_dmp}"
    );
    let e_sp = eval(&mut dap, "sp");
    assert!(
        e_sp.contains("\"success\":true") && e_sp.contains("\"type\":\"String *\""),
        "sp 应是 `String *`：{e_sp}"
    );
    let e_dsp = eval(&mut dap, "*sp");
    assert!(
        e_dsp.contains("\"success\":true")
            && e_dsp.contains("\"type\":\"String\"")
            && e_dsp.contains("\"result\":\"\\\"hi\\\"\""),
        "*sp 应解引用为字符串内容 \"hi\"：{e_dsp}"
    );
    let e_node = eval(&mut dap, "node");
    assert!(
        e_node.contains("\"success\":true") && e_node.contains("Node { val: 1, next: 0x"),
        "自引用 struct 的 next 应显示地址：{e_node}"
    );
    let e_nv = eval(&mut dap, "node.next");
    assert!(
        e_nv.contains("\"success\":true")
            && e_nv.contains("\"type\":\"Node *\"")
            && e_nv.contains("\"result\":\"0x"),
        "node.next（自引用）应为 `Node *` 地址：{e_nv}"
    );
    let e_dn = eval(&mut dap, "*node.next");
    assert!(
        e_dn.contains("\"success\":true")
            && e_dn.contains("\"type\":\"Node\"")
            && e_dn.contains("Node { val: 1, next: 0x"),
        "*node.next 应解引用为 Node 摘要（值 1）：{e_dn}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(14);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":4"), "main 应返回 4：{exited}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 222 轮：`evaluate *<路径>` —— `*h.p` 先求路径（指针字段）再解引用；非指针路径/局部明确报错。
#[test]
fn dap_derefs_pointer_paths() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

struct Holder {
    p: *const Point,
    tag: i64,
}

fn main() i64 {
    let pt = Point(5i64, 6i64)
    let h = Holder((&pt) as *const Point, 7i64)
    let y = pt.x + 1i64
    let e = h.p as usize
    return y + (e as i64) * 0i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-ptrpath");
    let src = dir.join("pp.man");
    let exe = dir.join("pp.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":21}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 21 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":21"), "应停在第 21 行：{stopped}");

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let e_hp = eval(&mut dap, "h.p");
    assert!(
        e_hp.contains("\"success\":true")
            && e_hp.contains("\"type\":\"Point *\"")
            && e_hp.contains("\"result\":\"0x"),
        "h.p 应是 `Point *` 地址：{e_hp}"
    );
    let e_dhp = eval(&mut dap, "*h.p");
    assert!(
        e_dhp.contains("\"success\":true")
            && e_dhp.contains("\"type\":\"Point\"")
            && e_dhp.contains("Point { x: 5, y: 6 }"),
        "*h.p 应先求路径再解引用为 Point 摘要：{e_dhp}"
    );
    let e_pt = eval(&mut dap, "*pt");
    assert!(
        e_pt.contains("\"success\":false") && e_pt.contains("不是指针"),
        "*pt（非指针）应明确报错：{e_pt}"
    );
    let e_h = eval(&mut dap, "h");
    assert!(
        e_h.contains("\"success\":true")
            && e_h.contains("Holder { p: 0x")
            && e_h.contains("tag: 7"),
        "h 摘要应显示 p 地址与 tag=7：{e_h}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let seq = dap.seq;
    let cont = dap.response(seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":6"), "main 应返回 6：{exited}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 228 轮：指针指向指针——`*const *const i64` / `&*const i64` 发真实 DWARF baseType
///（内层指针 DIE），`evaluate **pp` 逐层解引用到 7；`*pp` 得到 `i64 *` 地址；`***pp`/`**p`/`**x` 明确报错。
#[test]
fn dap_derefs_pointer_to_pointer() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let x = 7i64
    let p: *const i64 = (&x) as *const i64
    let pp: &*const i64 = &p
    let y = **pp
    let z = *p
    return y + z
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-pp");
    let src = dir.join("pp2.man");
    let exe = dir.join("pp2.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":11}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 11 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":11"), "应停在第 11 行：{stopped}");

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let e_x = eval(&mut dap, "x");
    assert!(
        e_x.contains("\"success\":true") && e_x.contains("\"type\":\"i64\""),
        "x 应是 i64：{e_x}"
    );
    let e_p = eval(&mut dap, "p");
    assert!(
        e_p.contains("\"success\":true")
            && e_p.contains("\"type\":\"i64 *\"")
            && e_p.contains("\"result\":\"0x"),
        "p 应是 `i64 *` 地址：{e_p}"
    );
    let e_pp = eval(&mut dap, "pp");
    assert!(
        e_pp.contains("\"success\":true")
            && e_pp.contains("i64")
            && e_pp.contains("**")
            && e_pp.contains("\"result\":\"0x"),
        "pp 应是指针的指针（dwarfdump 合成名 `i64 **`）+ 地址：{e_pp}"
    );
    let e_dpp = eval(&mut dap, "*pp");
    assert!(
        e_dpp.contains("\"success\":true")
            && e_dpp.contains("\"type\":\"i64 *\"")
            && e_dpp.contains("\"result\":\"0x"),
        "*pp 应解一层得到 `i64 *` 地址（p 的值）：{e_dpp}"
    );
    let e_ddpp = eval(&mut dap, "**pp");
    assert!(
        e_ddpp.contains("\"success\":true")
            && e_ddpp.contains("\"type\":\"i64\"")
            && e_ddpp.contains("\"result\":\"7\""),
        "**pp 应逐层解引用为 7：{e_ddpp}"
    );
    let e_dp = eval(&mut dap, "*p");
    assert!(
        e_dp.contains("\"success\":true")
            && e_dp.contains("\"type\":\"i64\"")
            && e_dp.contains("\"result\":\"7\""),
        "*p 应为 7：{e_dp}"
    );
    let e_ddp = eval(&mut dap, "**p");
    assert!(
        e_ddp.contains("\"success\":false") && e_ddp.contains("不是指针"),
        "**p（第二层已不是指针）应明确报错：{e_ddp}"
    );
    let e_dddpp = eval(&mut dap, "***pp");
    assert!(
        e_dddpp.contains("\"success\":false") && e_dddpp.contains("不是指针"),
        "***pp（第三层已不是指针）应明确报错：{e_dddpp}"
    );
    let e_ddx = eval(&mut dap, "**x");
    assert!(
        e_ddx.contains("\"success\":false") && e_ddx.contains("不是指针"),
        "**x（x 不是指针）应明确报错：{e_ddx}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let seq = dap.seq;
    let cont = dap.response(seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":14"),
        "main 应返回 14：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 231 轮：复合指针表达式——`(*pp).x`/`(**pp).x` 括号解引用后接成员/下标；`*p + 1` 解引用值参与
/// 标量表达式；`p.x`/`h.p.x`/`*h.p.x` 路径中指针自动解一层；非指针/层数过多明确报错。
#[test]
fn dap_evaluates_compound_pointer_expressions() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Point {
    x: i64,
    y: i64,
}
struct Inner {
    x: *const i64,
}
struct Holder {
    p: *const Inner,
}
fn main() i64 {
    let x = 7i64
    let pt = Point(3i64, 4i64)
    let pp: *const Point = (&pt) as *const Point
    let p: *const i64 = (&x) as *const i64
    let inner = Inner((&x) as *const i64)
    let h = Holder((&inner) as *const Inner)
    let y = pt.x + 1i64
    let a = pp as usize
    let b = p as usize
    let c = inner.x as usize
    let d = h.p as usize
    return y + (a as i64) * 0i64 + (b as i64) * 0i64 + (c as i64) * 0i64 + (d as i64) * 0i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-compound");
    let src = dir.join("cp.man");
    let exe = dir.join("cp.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":27}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 27 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":27"), "应停在第 27 行：{stopped}");

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let e_paren = eval(&mut dap, "(*pp).x");
    assert!(
        e_paren.contains("\"success\":true")
            && e_paren.contains("\"type\":\"i64\"")
            && e_paren.contains("\"result\":\"3\""),
        "(*pp).x 应为 3：{e_paren}"
    );
    let e_paren_y = eval(&mut dap, "(*pp).y");
    assert!(
        e_paren_y.contains("\"success\":true") && e_paren_y.contains("\"result\":\"4\""),
        "(*pp).y 应为 4：{e_paren_y}"
    );
    let e_paren_all = eval(&mut dap, "(*pp)");
    assert!(
        e_paren_all.contains("\"success\":true")
            && e_paren_all.contains("\"type\":\"Point\"")
            && e_paren_all.contains("Point { x: 3, y: 4 }"),
        "(*pp) 应为 Point 摘要：{e_paren_all}"
    );
    let e_auto = eval(&mut dap, "pp.x");
    assert!(
        e_auto.contains("\"success\":true")
            && e_auto.contains("\"type\":\"i64\"")
            && e_auto.contains("\"result\":\"3\""),
        "pp.x 应自动解一层指针取字段 3：{e_auto}"
    );
    let e_add = eval(&mut dap, "*p + 1");
    assert!(
        e_add.contains("\"success\":true")
            && e_add.contains("\"type\":\"i64\"")
            && e_add.contains("\"result\":\"8\""),
        "*p + 1 应为 8：{e_add}"
    );
    let e_mul = eval(&mut dap, "*p * 2");
    assert!(
        e_mul.contains("\"success\":true") && e_mul.contains("\"result\":\"14\""),
        "*p * 2 应为 14：{e_mul}"
    );
    let e_cmp = eval(&mut dap, "*p == 7");
    assert!(
        e_cmp.contains("\"success\":true")
            && e_cmp.contains("\"type\":\"bool\"")
            && e_cmp.contains("\"result\":\"true\""),
        "*p == 7 应为 true：{e_cmp}"
    );
    let e_chain = eval(&mut dap, "*h.p.x");
    assert!(
        e_chain.contains("\"success\":true")
            && e_chain.contains("\"type\":\"i64\"")
            && e_chain.contains("\"result\":\"7\""),
        "*h.p.x 应按路径 h.p.x 自动解 Inner 再解指针字段得 7：{e_chain}"
    );
    let e_hpx = eval(&mut dap, "h.p.x");
    assert!(
        e_hpx.contains("\"success\":true")
            && e_hpx.contains("\"type\":\"i64 *\"")
            && e_hpx.contains("\"result\":\"0x"),
        "h.p.x 应是 `i64 *` 地址（指针字段）：{e_hpx}"
    );
    let e_dhpx = eval(&mut dap, "(*h.p).x");
    assert!(
        e_dhpx.contains("\"success\":true")
            && e_dhpx.contains("\"type\":\"i64 *\"")
            && e_dhpx.contains("\"result\":\"0x"),
        "(*h.p).x 应是 `i64 *` 地址（先解 h.p 再取指针字段）：{e_dhpx}"
    );
    let e_not_ptr = eval(&mut dap, "*pt");
    assert!(
        e_not_ptr.contains("\"success\":false") && e_not_ptr.contains("不是指针"),
        "*pt 应明确报不是指针：{e_not_ptr}"
    );
    let e_bad_field = eval(&mut dap, "p.x");
    assert!(
        e_bad_field.contains("\"success\":false") && e_bad_field.contains("没有字段"),
        "p.x（p: *const i64 → 解一层是 i64）应报没有字段：{e_bad_field}"
    );
    let e_pp_deref = eval(&mut dap, "**pp");
    assert!(
        e_pp_deref.contains("\"success\":false") && e_pp_deref.contains("不是指针"),
        "**pp（解一层是 Point，不是指针）应报错：{e_pp_deref}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let seq = dap.seq;
    let cont = dap.response(seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":4"), "main 应返回 4：{exited}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 235 轮：DAP 复合指针算术——`(*pp).x + 1`/`(*pp).x * 2 + 1`/`(*pp).x + *q`（括号解引用
/// 后再接成员/下标并参与标量表达式）、`*p + *q`/`*p * *q`/`*p == *q`（右侧也是解引用）；
/// 非标量左侧/非指针右侧明确报错、不崩溃。
///
/// 第 249 轮起：`*p + 1 + *q`、`(*p + 1)`、`*p + 2 * 3`、`*p + (*pp).x` 等链式解引用表达式
/// 已支持（`expand_dap_derefs`）；本测试的 `*p + 1 + *q` 改为期望成功（= 7 + 1 + 3 = 11）。
#[test]
fn dap_evaluates_pointer_arithmetic_combinations() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Point {
    x: i64,
    y: i64,
}
fn main() i64 {
    let x = 7i64
    let z = 3i64
    let pt = Point(3i64, 4i64)
    let pp: *const Point = (&pt) as *const Point
    let p: *const i64 = (&x) as *const i64
    let q: *const i64 = (&z) as *const i64
    let y = pt.x + 1i64
    let a = pp as usize
    let b = p as usize
    let c = q as usize
    return y + (a as i64) * 0i64 + (b as i64) * 0i64 + (c as i64) * 0i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-ptrarith");
    let src = dir.join("pa.man");
    let exe = dir.join("pa.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":16}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 16 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":16"), "应停在第 16 行：{stopped}");

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let cases: &[(&str, &str, &str)] = &[
        ("(*pp).x + 1", "i64", "4"),
        ("(*pp).x * 2 + 1", "i64", "7"),
        ("(*pp).x - 1", "i64", "2"),
        ("(*pp).x + *q", "i64", "6"),
        ("*p + *q", "i64", "10"),
        ("*p * *q", "i64", "21"),
    ];
    for (expr, ty, val) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"type\":\"{ty}\""))
                && r.contains(&format!("\"result\":\"{val}\"")),
            "{expr} 应为 {ty} {val}：{r}"
        );
    }
    let e_eq = eval(&mut dap, "(*pp).x == 3");
    assert!(
        e_eq.contains("\"success\":true")
            && e_eq.contains("\"type\":\"bool\"")
            && e_eq.contains("\"result\":\"true\""),
        "(*pp).x == 3 应为 true：{e_eq}"
    );
    let e_neq = eval(&mut dap, "*p == *q");
    assert!(
        e_neq.contains("\"success\":true")
            && e_neq.contains("\"type\":\"bool\"")
            && e_neq.contains("\"result\":\"false\""),
        "*p == *q 应为 false：{e_neq}"
    );
    let e_struct = eval(&mut dap, "(*pp) + 1");
    assert!(
        e_struct.contains("\"success\":false") && e_struct.contains("不能参与标量表达式"),
        "结构体 + 1 应明确报错：{e_struct}"
    );
    let e_notptr = eval(&mut dap, "*p + *pt");
    assert!(
        e_notptr.contains("\"success\":false") && e_notptr.contains("不是指针"),
        "右侧非指针应报不是指针：{e_notptr}"
    );
    // 第 249 轮：链式解引用表达式（`*p + 1 + *q` = 7 + 1 + 3 = 11）现已支持。
    let e_mixed = eval(&mut dap, "*p + 1 + *q");
    assert!(
        e_mixed.contains("\"success\":true")
            && e_mixed.contains("\"type\":\"i64\"")
            && e_mixed.contains("\"result\":\"11\""),
        "*p + 1 + *q 应为 11：{e_mixed}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let seq = dap.seq;
    let cont = dap.response(seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":4"), "main 应返回 4：{exited}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 202 轮：结构体字段里的切片 `&[i64]`（依赖 `&[T;N] as &[T]` 显式强转修复）：
/// 摘要/Locals 展开 `&[i64] { ptr, len, elems }`，`evaluate v.xs`/`v.xs[1]` 可用。
#[test]
fn dap_shows_struct_field_slice() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct View {
    xs: &[i64],
    n: i64,
}

fn main() i64 {
    let a: [i64; 3] = [10i64, 20i64, 30i64]
    let xs: &[i64] = &a as &[i64]
    let v = View(xs, 7i64)
    let s = v.xs[0] + v.n
    return s
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-slicefield");
    let src = dir.join("sf.man");
    let exe = dir.join("sf.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":16}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 16 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":16"), "应停在第 16 行：{stopped}");

    dap.send(
        "evaluate",
        "{\"expression\":\"v\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ev = dap.response(5);
    assert!(
        ev.contains("\"success\":true")
            && ev.contains("\"type\":\"View\"")
            && ev.contains("xs: &[i64] { ptr: 0x")
            && ev.contains("len: 3")
            && ev.contains("elems: [10, 20, 30]")
            && ev.contains("n: 7"),
        "evaluate v 应显示结构体字段切片：{ev}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"v.xs\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ex = dap.response(6);
    assert!(
        ex.contains("\"success\":true")
            && ex.contains("\"type\":\"&[i64]\"")
            && ex.contains("len: 3")
            && ex.contains("elems: [10, 20, 30]"),
        "evaluate v.xs 应显示切片内容：{ex}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"v.xs[1]\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ex1 = dap.response(7);
    assert!(
        ex1.contains("\"success\":true") && ex1.contains("\"result\":\"20\""),
        "evaluate v.xs[1] 应为 20：{ex1}"
    );

    dap.send(
        "evaluate",
        "{\"expression\":\"v.n\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let en = dap.response(8);
    assert!(
        en.contains("\"success\":true") && en.contains("\"result\":\"7\""),
        "evaluate v.n 应为 7：{en}"
    );

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(9);
    assert!(
        locals.contains("\"name\":\"v\"")
            && locals.contains("xs: &[i64] { ptr: 0x")
            && locals.contains("elems: [10, 20, 30]"),
        "Locals 里 v 应显示字段切片：{locals}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(10);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":17"),
        "main 应返回 17：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 204 轮：展开 `Vec<T>`/`&[T]` 的 Locals 引用时追加前 8 个元素子项 `[0]`…；
/// 结构体/String 元素带子 ref（可继续展开字段），标量/枚举元素只显示值。
#[test]
fn dap_expands_vec_elements_with_sub_refs() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

fn main() i64 {
    let mut pts: Vec<Point> = vec_new()
    vec_push(pts, Point(1i64, 2i64))
    vec_push(pts, Point(3i64, 4i64))
    let mut nums: Vec<i64> = vec_new()
    vec_push(nums, 7i64)
    vec_push(nums, 8i64)
    let mut names: Vec<String> = vec_new()
    vec_push(names, string_from(\"hi\"))
    vec_push(names, string_from(\"yo\"))
    let p = Point(5i64, 6i64)
    let s = string_from(\"keep\")
    let n = (vec_len(pts) as i64) + (vec_len(nums) as i64) + (vec_len(names) as i64) + (string_len(s) as i64) + p.x
    return n
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-vecexp");
    let src = dir.join("ve.man");
    let exe = dir.join("ve.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":24}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 24 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":24"), "应停在第 24 行：{stopped}");

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(5);
    assert!(
        locals.contains("\"name\":\"pts\"")
            && locals.contains("\"variablesReference\":1003")
            && locals.contains("\"name\":\"names\"")
            && locals.contains("\"variablesReference\":1000")
            && locals.contains("\"name\":\"nums\"")
            && locals.contains("\"variablesReference\":1001"),
        "Locals 里 names/nums/p/pts/s 的 ref 应为 1000/1001/1002/1003/1004：{locals}"
    );

    // pts（ref 1003）：元素子项 `[0]`/`[1]` 带子 ref（1005/1006），可继续展开字段。
    dap.send("variables", "{\"variablesReference\":1003}");
    let pts = dap.response(6);
    assert!(
        pts.contains("\"name\":\"[0]\"")
            && pts.contains("\"value\":\"Point { x: 1, y: 2 }\"")
            && pts.contains("\"variablesReference\":1005")
            && pts.contains("\"name\":\"[1]\"")
            && pts.contains("\"value\":\"Point { x: 3, y: 4 }\"")
            && pts.contains("\"variablesReference\":1006"),
        "展开 pts 应得到 [0]/[1] 元素与子 ref：{pts}"
    );
    dap.send("variables", "{\"variablesReference\":1005}");
    let p0 = dap.response(7);
    assert!(
        p0.contains("\"name\":\"x\"")
            && p0.contains("\"value\":\"1\"")
            && p0.contains("\"name\":\"y\"")
            && p0.contains("\"value\":\"2\""),
        "展开 pts[0] 应得到 x=1/y=2：{p0}"
    );

    // nums（ref 1001）：标量元素只显示值，无子 ref。
    dap.send("variables", "{\"variablesReference\":1001}");
    let nums = dap.response(8);
    assert!(
        nums.contains("\"name\":\"[0]\"")
            && nums.contains("\"value\":\"7\"")
            && nums.contains("\"name\":\"[1]\"")
            && nums.contains("\"value\":\"8\""),
        "展开 nums 应得到 [0]=7/[1]=8：{nums}"
    );

    // names（ref 1000）：String 元素显示内容并带子 ref（可展开 ptr/len/cap）。
    dap.send("variables", "{\"variablesReference\":1000}");
    let names = dap.response(9);
    assert!(
        names.contains("\"name\":\"[0]\"")
            && names.contains("\"value\":\"\\\"hi\\\"\"")
            && names.contains("\"name\":\"[1]\"")
            && names.contains("\"value\":\"\\\"yo\\\"\""),
        "展开 names 应得到 [0]=\"hi\"/[1]=\"yo\"：{names}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(10);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":15"),
        "main 应返回 15：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 205 轮：结构体字段里的枚举载荷、`Vec<枚举>` 元素的载荷都可经子 ref 展开（`0`=payload 值）；
/// unit 变体（`Msg::Quit`）只显示变体名、无子 ref。
#[test]
fn dap_expands_enum_payload_refs_in_structs_and_vecs() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

enum Msg {
    Move(i64),
    Quit,
}

struct Holder {
    msg: Msg,
}

fn main() i64 {
    let mut msgs: Vec<Msg> = vec_new()
    vec_push(msgs, Msg::Move(9i64))
    vec_push(msgs, Msg::Quit)
    let h = Holder(Msg::Move(7i64))
    let n = (vec_len(msgs) as i64) + match h.msg {
        Msg::Move(v) => v,
        Msg::Quit => 0i64,
    }
    return n
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-enumref");
    let src = dir.join("er.man");
    let exe = dir.join("er.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":24}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 24 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":24"), "应停在第 24 行：{stopped}");

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(5);
    assert!(
        locals.contains("\"name\":\"h\"")
            && locals.contains("\"variablesReference\":1000")
            && locals.contains("\"name\":\"msgs\"")
            && locals.contains("elems: [Msg::Move(9), Msg::Quit]")
            && locals.contains("\"variablesReference\":1001"),
        "Locals 里 h/msgs 的 ref 应为 1000/1001：{locals}"
    );

    // 结构体字段 msg 是带载荷枚举：值 + 子 ref（1002）→ payload 字段 `0`=7。
    dap.send("variables", "{\"variablesReference\":1000}");
    let hf = dap.response(6);
    assert!(
        hf.contains("\"name\":\"msg\"")
            && hf.contains("\"value\":\"Msg::Move(7)\"")
            && hf.contains("\"variablesReference\":1002"),
        "Holder.msg 应带 payload 子 ref 1002：{hf}"
    );
    dap.send("variables", "{\"variablesReference\":1002}");
    let hpayload = dap.response(7);
    assert!(
        hpayload.contains("\"name\":\"0\"")
            && hpayload.contains("\"value\":\"7\"")
            && hpayload.contains("\"type\":\"i64\""),
        "Holder.msg payload 展开应显示 0 = 7：{hpayload}"
    );

    // Vec<Msg> 展开：`[0]` Msg::Move(9) 带子 ref（1003）→ payload `0`=9；`[1]` Msg::Quit 无子 ref。
    dap.send("variables", "{\"variablesReference\":1001}");
    let vf = dap.response(8);
    assert!(
        vf.contains("\"name\":\"[0]\"")
            && vf.contains("\"value\":\"Msg::Move(9)\"")
            && vf.contains("\"variablesReference\":1003")
            && vf.contains("\"name\":\"[1]\"")
            && vf.contains("\"value\":\"Msg::Quit\"")
            && vf.contains("\"name\":\"[1]\",\"value\":\"Msg::Quit\",\"type\":\"Msg\",\"variablesReference\":0"),
        "Vec<Msg> 展开应给带载荷元素子 ref、unit 变体子 ref 0：{vf}"
    );
    dap.send("variables", "{\"variablesReference\":1003}");
    let vpayload = dap.response(9);
    assert!(
        vpayload.contains("\"name\":\"0\"") && vpayload.contains("\"value\":\"9\""),
        "Vec<Msg>[0] payload 展开应显示 0 = 9：{vpayload}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(10);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":9"), "main 应返回 9：{exited}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 206 轮：`evaluate` 的枚举 payload 子路径——`h.msg.0` / `h.msg[0]` = 7、`msgs[0].0` / `msgs[0][0]` = 9；
/// unit 变体/越界 payload 字段返回明确错误（success:false），会话不崩溃。
#[test]
fn dap_evaluates_enum_payload_paths() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

enum Msg {
    Move(i64),
    Quit,
}

struct Holder {
    msg: Msg,
}

fn main() i64 {
    let mut msgs: Vec<Msg> = vec_new()
    vec_push(msgs, Msg::Move(9i64))
    vec_push(msgs, Msg::Quit)
    let h = Holder(Msg::Move(7i64))
    let n = (vec_len(msgs) as i64) + match h.msg {
        Msg::Move(v) => v,
        Msg::Quit => 0i64,
    }
    return n
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-enumpath");
    let src = dir.join("ep.man");
    let exe = dir.join("ep.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":24}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 24 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":24"), "应停在第 24 行：{stopped}");

    for (seq, expr, expect) in [
        (5i64, "h.msg.0", "7"),
        (6i64, "h.msg[0]", "7"),
        (7i64, "msgs[0].0", "9"),
        (8i64, "msgs[0][0]", "9"),
    ] {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let r = dap.response(seq);
        assert!(
            r.contains("\"success\":true") && r.contains(&format!("\"result\":\"{expect}\"")),
            "evaluate {expr} 应为 {expect}：{r}"
        );
    }

    // unit 变体没有 payload 字段；越界 payload 字段也报错（success:false，不 panic）。
    for (seq, expr) in [(9i64, "msgs[1].0"), (10i64, "h.msg.1")] {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let r = dap.response(seq);
        assert!(
            r.contains("\"success\":false"),
            "evaluate {expr} 应返回明确错误：{r}"
        );
    }

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(11);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":9"), "main 应返回 9：{exited}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 209 轮：嵌套 `Vec<Vec<T>>` 元素可显示/展开（内层 `Vec<T>` 合成 DIE 递归发射 + retainedTypes）；
/// `Vec<Struct>` 无同类型局部变量也能显示（`Point` DIE 由元素递归发射）；`evaluate` 深层路径
/// `outer[0][1]`、`outer[1].len`、`pts[0].x` 可用。
#[test]
fn dap_expands_nested_vec_and_struct_elements() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

fn main() i64 {
    let mut outer: Vec<Vec<i64>> = vec_new()
    let mut a: Vec<i64> = vec_new()
    vec_push(a, 1i64)
    vec_push(a, 2i64)
    let mut b: Vec<i64> = vec_new()
    vec_push(b, 3i64)
    vec_push(b, 4i64)
    vec_push(outer, a)
    vec_push(outer, b)
    let mut pts: Vec<Point> = vec_new()
    vec_push(pts, Point(5i64, 6i64))
    let n = (vec_len(outer) as i64) + (vec_len(pts) as i64)
    return n
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-nestedvec");
    let src = dir.join("nv.man");
    let exe = dir.join("nv.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":24}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 24 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":24"), "应停在第 24 行：{stopped}");

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(5);
    assert!(
        locals.contains("\"name\":\"outer\"")
            && locals.contains("\"variablesReference\":1002")
            && locals.contains("elems: [Vec<i64> {")
            && locals.contains("\"name\":\"pts\"")
            && locals.contains("\"variablesReference\":1003")
            && locals.contains("elems: [Point { x: 5, y: 6 }]"),
        "Locals 应显示嵌套 Vec 元素与 Vec<Point>（无需 Point 局部）：{locals}"
    );

    // outer（ref 1002；a/b/n 也在 Locals，所以 ref 从 1000 起排到 1003）：
    // `[0]`/`[1]` 是内层 Vec<i64>，带子 ref 1004/1005。
    dap.send("variables", "{\"variablesReference\":1002}");
    let outer = dap.response(6);
    assert!(
        outer.contains("\"name\":\"[0]\"")
            && outer.contains("Vec<i64> { ptr: 0x")
            && outer.contains("elems: [1, 2]")
            && outer.contains("\"variablesReference\":1004")
            && outer.contains("\"name\":\"[1]\"")
            && outer.contains("elems: [3, 4]")
            && outer.contains("\"variablesReference\":1005"),
        "展开 outer 应显示内层 Vec<i64> 元素与子 ref：{outer}"
    );
    dap.send("variables", "{\"variablesReference\":1004}");
    let inner = dap.response(7);
    assert!(
        inner.contains("\"name\":\"ptr\"")
            && inner.contains("\"name\":\"len\"")
            && inner.contains("\"name\":\"[0]\"")
            && inner.contains("\"value\":\"1\"")
            && inner.contains("\"name\":\"[1]\"")
            && inner.contains("\"value\":\"2\""),
        "展开内层 Vec<i64> 应显示 ptr/len 与 [0]=1/[1]=2：{inner}"
    );

    for (seq, expr, expect) in [
        (8i64, "outer[0][1]", "2"),
        (9i64, "outer[1].len", "2"),
        (10i64, "pts[0].x", "5"),
        (11i64, "pts[0].y", "6"),
    ] {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let r = dap.response(seq);
        assert!(
            r.contains("\"success\":true") && r.contains(&format!("\"result\":\"{expect}\"")),
            "evaluate {expr} 应为 {expect}：{r}"
        );
    }

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(12);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":3"), "main 应返回 3：{exited}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 199 轮 P1：`evaluate` 非 ASCII 表达式（中文/emoji）返回明确错误，不 panic、不丢会话；
/// 之后仍能正常求值并继续运行。
#[test]
fn dap_evaluate_non_ascii_returns_error_and_stays_alive() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let x = 5i64
    let y = x + 1i64
    return y
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-nonascii");
    let src = dir.join("u.man");
    let exe = dir.join("u.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":9}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 9 行应能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":9"), "应停在第 9 行：{stopped}");

    // 中文：旧实现 `&expr[i..i+2]` 在这里 panic（end byte index 2 is not a char boundary）。
    dap.send(
        "evaluate",
        "{\"expression\":\"你\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let e1 = dap.response(5);
    assert!(
        e1.contains("\"success\":false") && e1.contains("不支持的字符"),
        "中文表达式应返回明确错误：{e1}"
    );
    // emoji 同样不得崩溃。
    dap.send(
        "evaluate",
        "{\"expression\":\"😀 == 1\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let e2 = dap.response(6);
    assert!(
        e2.contains("\"success\":false") && e2.contains("不支持的字符"),
        "emoji 表达式应返回明确错误：{e2}"
    );
    // 会话仍存活：正常变量仍能求值。
    dap.send(
        "evaluate",
        "{\"expression\":\"x\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let e3 = dap.response(7);
    assert!(
        e3.contains("\"success\":true") && e3.contains("\"result\":\"5\""),
        "非 ASCII 错误后会话应存活：{e3}"
    );
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(8);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":6"), "main 应返回 6：{exited}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dap_reports_unverified_breakpoints_on_lines_without_code() {
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-it-bad");
    let src = dir.join("d.man");
    let exe = dir.join("d.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(out.status.success());

    let mut dap = Dap::spawn(&lanc);
    dap.send("initialize", "{\"adapterID\":\"man\"}");
    dap.response(1);
    dap.send("launch", &format!("{{\"program\":{}}}", json_path(&exe)));
    dap.response(2);
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":999}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":false"),
        "没有代码的行必须 verified:false：{bps}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 238 轮：`Vec<*const T>`/`Vec<&T>`（标量 pointee）元素自动解引用显示被指值
/// （`elems: [7, 3, 0x0000000000000000]`；空指针显示地址、读失败 `?`）；`&[i64 *]` 同样；
/// Locals 展开 `[i]` 子项与摘要一致；`evaluate v[0]` 仍是指针地址（可用 `*v[0]` 解引用）。
#[test]
fn dap_derefs_scalar_pointer_vec_elements() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let a = 7i64
    let b = 3i64
    let p1: *const i64 = (&a) as *const i64
    let p2: *const i64 = (&b) as *const i64
    let pn: *const i64 = 0usize as *const i64
    let mut v: Vec<*const i64> = vec_new()
    vec_push(v, p1)
    vec_push(v, p2)
    vec_push(v, pn)
    let r1 = &a
    let mut vr: Vec<&i64> = vec_new()
    vec_push(vr, r1)
    let arr: [*const i64; 2] = [p1, p2]
    let sl: &[*const i64] = (&arr) as &[*const i64]
    let n = (vec_len(v) as i64) + (vec_len(vr) as i64) + (sl.len as i64) + a + b
    return n
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-ptrvec");
    let src = dir.join("pv.man");
    let exe = dir.join("pv.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":20}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 20 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":20"), "应停在第 20 行：{stopped}");

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(5);
    assert!(
        locals.contains("elems: [7, 3, 0x0000000000000000]"),
        "v（Vec<*const i64>）应解引用标量指针元素：[{locals}]"
    );
    assert!(
        locals.contains("Vec<i64 *>") && locals.contains("elems: [7]"),
        "vr（Vec<&i64>）应解引用为 [7]：{locals}"
    );
    assert!(
        locals.contains("&[i64 *]") && locals.contains("elems: [7, 3]"),
        "sl（&[i64 *]）应解引用为 [7, 3]：{locals}"
    );

    let ref_of = |locals: &str, name: &str| -> String {
        let tail = locals
            .split(&format!("\"name\":\"{name}\""))
            .nth(1)
            .expect("Locals 应有该变量");
        let after = tail
            .split("\"variablesReference\":")
            .nth(1)
            .expect("应有 variablesReference");
        after
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
    };
    let v_ref = ref_of(&locals, "v");
    let sl_ref = ref_of(&locals, "sl");
    dap.send("variables", &format!("{{\"variablesReference\":{v_ref}}}"));
    let v_elems = dap.response(6);
    assert!(
        v_elems.contains("\"name\":\"[0]\"")
            && v_elems.contains("\"value\":\"7\"")
            && v_elems.contains("\"name\":\"[1]\"")
            && v_elems.contains("\"value\":\"3\"")
            && v_elems.contains("\"name\":\"[2]\"")
            && v_elems.contains("\"value\":\"0x0000000000000000\"")
            && v_elems.contains("\"type\":\"i64 *\""),
        "展开 v 应得到 [0]=7/[1]=3/[2]=空指针地址：{v_elems}"
    );
    dap.send("variables", &format!("{{\"variablesReference\":{sl_ref}}}"));
    let sl_elems = dap.response(7);
    assert!(
        sl_elems.contains("\"name\":\"[0]\"")
            && sl_elems.contains("\"value\":\"7\"")
            && sl_elems.contains("\"name\":\"[1]\"")
            && sl_elems.contains("\"value\":\"3\""),
        "展开 sl 应得到 [0]=7/[1]=3：{sl_elems}"
    );

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let e_v0 = eval(&mut dap, "v[0]");
    assert!(
        e_v0.contains("\"success\":true")
            && e_v0.contains("\"type\":\"i64 *\"")
            && e_v0.contains("\"result\":\"0x"),
        "evaluate v[0] 仍是指针地址：{e_v0}"
    );
    let e_deref = eval(&mut dap, "*v[0]");
    assert!(
        e_deref.contains("\"success\":true")
            && e_deref.contains("\"type\":\"i64\"")
            && e_deref.contains("\"result\":\"7\""),
        "*v[0] 应解引用为 7：{e_deref}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let seq = dap.seq;
    let cont = dap.response(seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":16"),
        "main 应返回 16：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 249 轮：DAP `evaluate` 链式解引用表达式——`(*p + 1)`、`(*p + 1) + 2`、`*p + 1 + *q`、
/// `*p + 2 * 3`、`*p + (*pp).x`、`(*pp).x + *q`、`(*p + *q) * 2`、`*p - *q`、`*p + 1 == 8`：
/// 解引用项先求成标量常量再按既有标量表达式求值（括号/优先级/一元负/比较）；非指针解引用、
/// 聚合参与算术、残缺表达式明确报错；`(*pp)` 聚合摘要与 `*pp` 地址行为不变。
#[test]
fn dap_evaluates_chained_pointer_expressions() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Point {
    x: i64,
    y: i64,
}
fn main() i64 {
    let x = 7i64
    let y = 4i64
    let pt = Point(3i64, 4i64)
    let pp: *const Point = (&pt) as *const Point
    let p: *const i64 = (&x) as *const i64
    let q: *const i64 = (&y) as *const i64
    let r = x + y
    let a = pp as usize
    let b = p as usize
    let c = q as usize
    return r + (a as i64) * 0i64 + (b as i64) * 0i64 + (c as i64) * 0i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-chain");
    let src = dir.join("ch.man");
    let exe = dir.join("ch.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":20}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 20 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":20"), "应停在第 20 行：{stopped}");

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let cases: &[(&str, &str, &str)] = &[
        ("(*p + 1)", "i64", "8"),
        ("(*p + 1) + 2", "i64", "10"),
        ("*p + 1 + *q", "i64", "12"),
        ("*p + 2 * 3", "i64", "13"),
        ("*p + (*pp).x", "i64", "10"),
        ("(*pp).x + *q", "i64", "7"),
        ("(*p + *q) * 2", "i64", "22"),
        ("*p - *q", "i64", "3"),
        ("(*p + *q) - 1", "i64", "10"),
    ];
    for (expr, ty, val) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"type\":\"{ty}\""))
                && r.contains(&format!("\"result\":\"{val}\"")),
            "{expr} 应为 {ty} {val}：{r}"
        );
    }
    let e_cmp = eval(&mut dap, "*p + 1 == 8");
    assert!(
        e_cmp.contains("\"success\":true")
            && e_cmp.contains("\"type\":\"bool\"")
            && e_cmp.contains("\"result\":\"true\""),
        "*p + 1 == 8 应为 true：{e_cmp}"
    );
    let e_neg = eval(&mut dap, "*p - 10");
    assert!(
        e_neg.contains("\"success\":true")
            && e_neg.contains("\"type\":\"i64\"")
            && e_neg.contains("\"result\":\"-3\""),
        "*p - 10 应为 -3：{e_neg}"
    );
    // 聚合摘要与地址行为不变。
    let e_pt = eval(&mut dap, "(*pp)");
    assert!(
        e_pt.contains("\"success\":true")
            && e_pt.contains("\"type\":\"Point\"")
            && e_pt.contains("Point { x: 3, y: 4 }"),
        "(*pp) 仍应为 Point 摘要：{e_pt}"
    );
    let e_addr = eval(&mut dap, "p");
    assert!(
        e_addr.contains("\"success\":true")
            && e_addr.contains("\"type\":\"i64 *\"")
            && e_addr.contains("\"result\":\"0x"),
        "p 仍应为 `i64 *` 地址：{e_addr}"
    );
    // 负例：非指针解引用、聚合参与算术、残缺表达式明确报错（不崩溃）。
    let e_notptr = eval(&mut dap, "*p + *x");
    assert!(
        e_notptr.contains("\"success\":false") && e_notptr.contains("不是指针"),
        "*p + *x 应报不是指针：{e_notptr}"
    );
    let e_struct = eval(&mut dap, "(*pp) + 1");
    assert!(
        e_struct.contains("\"success\":false") && e_struct.contains("不能参与标量表达式"),
        "(*pp) + 1 应报不能参与标量表达式：{e_struct}"
    );
    let e_tail = eval(&mut dap, "*p +");
    assert!(
        e_tail.contains("\"success\":false"),
        "*p + 应失败：{e_tail}"
    );
    let e_open = eval(&mut dap, "(*p + 1");
    assert!(
        e_open.contains("\"success\":false"),
        "(*p + 1 应失败：{e_open}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let seq = dap.seq;
    let cont = dap.response(seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":11"),
        "main 应返回 11：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 254 轮：DAP `evaluate` 浮点表达式（浮点局部/字面量/指针解引用浮点/`Vec` 元素解引用/混合整浮
/// 观察求值；除零/非数字逻辑报错）。观察用：浮点结果统一报 `f64`、按 `format!("{}", f)` 显示。
#[test]
fn dap_evaluates_float_expressions() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let x = 7i64
    let f = 1.5f64
    let g = 2.5f64
    let h32 = 1.5f32
    let fp: *const f64 = (&f) as *const f64
    let p: *const i64 = (&x) as *const i64
    let mut v: Vec<*const f64> = vec_new()
    vec_push(v, fp)
    let r = x + (f as i64) * 0i64 + (g as i64) * 0i64 + (h32 as i64) * 0i64 + (p as usize) as i64 * 0i64 + (fp as usize) as i64 * 0i64
    return r
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-float");
    let src = dir.join("fl.man");
    let exe = dir.join("fl.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":14}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 14 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":14"), "应停在第 14 行：{stopped}");

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let cases: &[(&str, &str, &str)] = &[
        ("1.5", "f64", "1.5"),
        ("1.5 + 1.5", "f64", "3"),
        ("f + g", "f64", "4"),
        ("f * 2", "f64", "3"),
        ("f - 1", "f64", "0.5"),
        ("4 / 2.0", "f64", "2"),
        ("*fp", "f64", "1.5"),
        ("*fp + 1.5", "f64", "3"),
        ("*fp + *fp", "f64", "3"),
        ("(*fp) * 2 + 1", "f64", "4"),
        ("*p + f", "f64", "8.5"),
        ("*v[0] + 1", "f64", "2.5"),
        ("h32 + 0.5", "f64", "2"),
        ("1.5 + 2 * 2", "f64", "5.5"),
        ("-1.5 + 2", "f64", "0.5"),
        ("2.5 % 2", "f64", "0.5"),
        ("1.5f64 * 2", "f64", "3"),
        ("2.5f32 * 2", "f64", "5"),
        ("1e3 + 1", "f64", "1001"),
        ("1.5e1 + 0.5", "f64", "15.5"),
        ("*fp * *fp", "f64", "2.25"),
        ("7 / 2", "i64", "3"),
        ("3 / 2.0", "f64", "1.5"),
        ("f + 1.5 == 3", "bool", "true"),
        ("*fp == 1.5", "bool", "true"),
        ("*fp < 2.5", "bool", "true"),
    ];
    for (expr, ty, val) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"type\":\"{ty}\""))
                && r.contains(&format!("\"result\":\"{val}\"")),
            "{expr} 应为 {ty} {val}：{r}"
        );
    }
    // 纯变量求值仍按原类型显示（f32 原样，不参与表达式时不改类型）。
    let e_var = eval(&mut dap, "h32");
    assert!(
        e_var.contains("\"success\":true")
            && e_var.contains("\"type\":\"f32\"")
            && e_var.contains("\"result\":\"1.5\""),
        "h32 应仍显示 f32 1.5：{e_var}"
    );
    // 错误：浮点除零/取余零/非数字逻辑/非法后缀。
    for (expr, needle) in [
        ("1.0 / 0.0", "表达式除以零"),
        ("f / 0", "表达式除以零"),
        ("f % 0", "表达式取余零"),
        ("1.5 && true", "两边必须是 bool"),
    ] {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":false") && r.contains(needle),
            "{expr} 应报 `{needle}`：{r}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 262 轮：DAP `evaluate` 的 char 字面量 / char 局部变量 / char 比较（`==`/`!=`/`<`/`<=`/`>`/`>=`）
/// 与 char 指针解引用；`'\\n'`、`'\\u{...}'` 转义；控制字符显示 `'\\u{a}'`；错误路径明确报错。
#[test]
fn dap_evaluates_char_literals_and_comparisons() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let a = 'A'
    let b = 'B'
    let e = 'é'
    let z = 'z'
    let n = '\\n'
    let c = 'A'
    let pc: *const char = (&c) as *const char
    let x = 7i64
    let pi: *const i64 = (&x) as *const i64
    let r = (a as i64) * 0i64 + (b as i64) * 0i64 + (e as i64) * 0i64 + (z as i64) * 0i64 + (n as i64) * 0i64 + (pc as usize) as i64 * 0i64 + (pi as usize) as i64 * 0i64
    return r
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-char");
    let src = dir.join("ch.man");
    let exe = dir.join("ch.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":15}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 15 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":15"), "应停在第 15 行：{stopped}");

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let cases: &[(&str, &str, &str)] = &[
        ("'A'", "char", "'A'"),
        ("'é'", "char", "'é'"),
        ("a", "char", "'A'"),
        ("b", "char", "'B'"),
        ("e", "char", "'é'"),
        ("z", "char", "'z'"),
        ("a == 'A'", "bool", "true"),
        ("a != 'B'", "bool", "true"),
        ("a == 'B'", "bool", "false"),
        ("a < b", "bool", "true"),
        ("b <= 'B'", "bool", "true"),
        ("'é' > 'z'", "bool", "true"),
        ("'z' < 'é'", "bool", "true"),
        ("a == 'A' && b != 'A'", "bool", "true"),
        ("*pc", "char", "'A'"),
        ("*pc == 'A'", "bool", "true"),
        ("*pc < b", "bool", "true"),
        // 转义：`'\n'` 控制字符显示为 `'\u{a}'`（与变量面板一致）。
        ("n", "char", "'\\\\u{a}'"),
        ("n == '\\\\n'", "bool", "true"),
        // `\u{...}` 码位字面量与直接 UTF-8 字面量。
        ("'\\\\u{1F600}'", "char", "'😀'"),
        ("'😀' > 'é'", "bool", "true"),
    ];
    for (expr, ty, val) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"type\":\"{ty}\""))
                && r.contains(&format!("\"result\":\"{val}\"")),
            "{expr} 应为 {ty} {val}：{r}"
        );
    }
    // 错误路径：类型混用/char 算术/非法字面量/转义。
    for (expr, needle) in [
        ("a == 1", "两边类型需一致"),
        ("a < 1", "两边必须是整数、浮点或 char"),
        ("'a' + 1", "两边必须是数字（整数/浮点）"),
        ("!a", "两边必须是 bool"),
        ("-a", "需要整数或浮点"),
        ("'ab'", "char 字面量只能含一个字符"),
        ("'a", "char 字面量"),
        ("'\\\\q'", "不支持的 char 转义"),
        ("'\\\\u{ZZ}'", "无效的 char 码位"),
    ] {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":false") && r.contains(needle),
            "{expr} 应报 `{needle}`：{r}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 267 轮：DAP `evaluate` 的 `as` 转换端到端——整数截断/符号扩展/无符号宽值、char/bool→整数、
/// 整数→char（合法标量值）、浮点↔整数、f32/f64 目标类型、优先级（`-x as i64`/`2 * 3 as i64`）
/// 与错误路径（非法标量 `as char`/`as bool`/`char→float`/缺目标/未知目标/指针目标）。
#[test]
fn dap_evaluates_as_casts() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let x = 300i64
    let neg: i64 = -1
    let c = 'A'
    let e = 'é'
    let flag = true
    let off = false
    let f = 3.9
    let r = x * 0i64 + neg * 0i64 + (c as i64) * 0i64 + (e as i64) * 0i64 + (flag as i64) * 0i64 + (off as i64) * 0i64 + (f as i64) * 0i64
    return r
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-cast");
    let src = dir.join("cast.man");
    let exe = dir.join("cast.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":14}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 14 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":14"), "应停在第 14 行：{stopped}");

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let cases: &[(&str, &str, &str)] = &[
        ("x", "i64", "300"),
        ("x as u8", "u8", "44"),
        ("x as i8", "i8", "44"),
        ("x as u8 as u16", "u16", "44"),
        ("x as i64", "i64", "300"),
        ("neg as u8", "u8", "255"),
        ("neg as u32", "u32", "4294967295"),
        ("neg as i64", "i64", "-1"),
        ("-1 as i64", "i64", "-1"),
        ("c as i64", "i64", "65"),
        ("e as u32", "u32", "233"),
        ("'😀' as i32", "i32", "128512"),
        ("65 as char", "char", "'A'"),
        ("x as char", "char", "'Ĭ'"),
        ("128512 as char", "char", "'😀'"),
        ("c as u32 as char", "char", "'A'"),
        ("flag as i64", "i64", "1"),
        ("off as i64", "i64", "0"),
        ("f as i64", "i64", "3"),
        ("f as f32", "f32", "3.9"),
        ("x as f32", "f32", "300"),
        ("0.1 as f32", "f32", "0.1"),
        ("1e30 as i32", "i32", "2147483647"),
        ("-1e30 as i32", "i32", "-2147483648"),
        ("c as i64 + 1", "i64", "66"),
        ("1 + c as i64", "i64", "66"),
        ("-(c as i64)", "i64", "-65"),
        ("2 * 3 as i64", "i64", "6"),
        ("(c as i64) * 2", "i64", "130"),
        ("flag as i64 + off as i64", "i64", "1"),
        ("x as u8 == 44", "bool", "true"),
    ];
    for (expr, ty, val) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"type\":\"{ty}\""))
                && r.contains(&format!("\"result\":\"{val}\"")),
            "{expr} 应为 {ty} {val}：{r}"
        );
    }
    // 错误路径：目标不在白名单/char|bool→浮点/缺目标/未知目标/指针目标。
    for (expr, needle) in [
        ("c as char", "`bool`/`char` 不能 `as` 成 `char`"),
        ("flag as char", "`bool`/`char` 不能 `as` 成 `char`"),
        ("f as char", "浮点不能 `as` 成 `char`"),
        ("neg as char", "不是合法 Unicode 标量值"),
        ("55296 as char", "不是合法 Unicode 标量值"),
        ("1114112 as char", "不是合法 Unicode 标量值"),
        ("flag as bool", "目标类型 `bool` 不支持"),
        ("c as f64", "不能 `as` 成浮点"),
        ("flag as f32", "不能 `as` 成浮点"),
        ("x as", "`as` 后需要目标类型名"),
        ("x as nope", "目标类型 `nope` 不支持"),
        ("x as *mut u8", "`as` 后需要目标类型名"),
    ] {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":false") && r.contains(needle),
            "{expr} 应报 `{needle}`：{r}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 268 轮：DAP `evaluate` 寄存器求值端到端——`$rax`/`$rip`/`$rsp`/`$r8` 等 17 个通用寄存器与
/// Registers 面板显示一致（`0x…`/u64）；大小写不敏感；表达式内参与运算与 `as`（`$rsp as u64`/
/// `$rip as u64`/`$r8 as i64`/`$rbx - $rax`/`$rsp - $rsp`/`$rax == $rax`）；未知/缺名/非法目标报错。
#[test]
fn dap_evaluates_registers() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let x = 3i64
    let y = x + 4i64
    return y
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-reg");
    let src = dir.join("reg.man");
    let exe = dir.join("reg.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":8}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 8 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":8"), "应停在第 8 行：{stopped}");

    // 取 Registers 面板（variablesReference=1）。
    dap.send("scopes", "{\"frameId\":1}");
    let scopes = dap.response(dap.seq);
    assert!(scopes.contains("\"Registers\""), "scopes 不对：{scopes}");
    dap.send("variables", "{\"variablesReference\":1}");
    let vars = dap.response(dap.seq);
    let reg_u64 = |name: &str| -> u64 {
        let needle = format!("\"name\":\"{name}\",\"value\":\"0x");
        let i = vars
            .find(&needle)
            .unwrap_or_else(|| panic!("找不到寄存器 {name}：{vars}"))
            + needle.len();
        let rest = &vars[i..];
        let end = rest
            .find('"')
            .unwrap_or_else(|| panic!("寄存器值未闭合：{vars}"));
        u64::from_str_radix(&rest[..end], 16)
            .unwrap_or_else(|e| panic!("寄存器 {name} 值不是十六进制：{e}：{vars}"))
    };

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let fmt_int = |v: i128| -> (&'static str, String) {
        if v >= i64::MIN as i128 && v <= i64::MAX as i128 {
            ("i64", v.to_string())
        } else {
            ("u64", v.to_string())
        }
    };

    // 17 个通用寄存器：evaluate `$reg` 与面板值完全一致（`0x…`/u64）。
    let names = [
        "rip", "rsp", "rbp", "rax", "rbx", "rcx", "rdx", "rsi", "rdi", "r8", "r9", "r10", "r11",
        "r12", "r13", "r14", "r15",
    ];
    for name in names {
        let v = reg_u64(name);
        let r = eval(&mut dap, &format!("${name}"));
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"0x{v:016x}\""))
                && r.contains("\"type\":\"u64\""),
            "${name} 应与面板一致（0x{v:016x}）：{r}"
        );
    }
    // 大小写不敏感。
    let rax = reg_u64("rax");
    let r = eval(&mut dap, "$RAX");
    assert!(
        r.contains(&format!("\"result\":\"0x{rax:016x}\"")),
        "$RAX 应等于 $rax：{r}"
    );

    // 表达式内：按寄存器整数值参与运算 / `as`。
    let rsp = reg_u64("rsp");
    let rip = reg_u64("rip");
    let r8 = reg_u64("r8");
    let rbx = reg_u64("rbx");
    let cases: Vec<(String, String, String)> = vec![
        (
            "$rax as i64".to_string(),
            (rax as i64).to_string(),
            "i64".to_string(),
        ),
        (
            "$rax as u8".to_string(),
            (rax & 0xff).to_string(),
            "u8".to_string(),
        ),
        (
            "$rsp as u64".to_string(),
            rsp.to_string(),
            "u64".to_string(),
        ),
        (
            "$rsp as i64".to_string(),
            (rsp as i64).to_string(),
            "i64".to_string(),
        ),
        (
            "$rip as u64".to_string(),
            rip.to_string(),
            "u64".to_string(),
        ),
        ("$r8 as u64".to_string(), r8.to_string(), "u64".to_string()),
        (
            "$r8 as i64".to_string(),
            (r8 as i64).to_string(),
            "i64".to_string(),
        ),
        (
            "$r8 as u8".to_string(),
            (r8 & 0xff).to_string(),
            "u8".to_string(),
        ),
        (
            "$rbx - $rax".to_string(),
            {
                let (_, s) = fmt_int(rbx as i128 - rax as i128);
                s
            },
            {
                let (t, _) = fmt_int(rbx as i128 - rax as i128);
                t.to_string()
            },
        ),
        (
            "$rsp + 0".to_string(),
            {
                let (_, s) = fmt_int(rsp as i128);
                s
            },
            {
                let (t, _) = fmt_int(rsp as i128);
                t.to_string()
            },
        ),
        (
            "$rsp - $rsp".to_string(),
            "0".to_string(),
            "i64".to_string(),
        ),
        (
            "$rax == $rax".to_string(),
            "true".to_string(),
            "bool".to_string(),
        ),
        (
            "$rax + 1".to_string(),
            {
                let (_, s) = fmt_int(rax as i128 + 1);
                s
            },
            {
                let (t, _) = fmt_int(rax as i128 + 1);
                t.to_string()
            },
        ),
        (
            "$rsp - $rax".to_string(),
            {
                let (_, s) = fmt_int(rsp as i128 - rax as i128);
                s
            },
            {
                let (t, _) = fmt_int(rsp as i128 - rax as i128);
                t.to_string()
            },
        ),
    ];
    for (expr, val, ty) in &cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}\""))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应为 {ty} {val}：{r}"
        );
    }

    // 错误路径：未知寄存器/`$` 缺名/`as` 不支持目标/语法错误。
    for (expr, needle) in [
        ("$foo", "未知寄存器：$foo"),
        ("$rax2", "未知寄存器：$rax2"),
        ("$", "`$` 后需要寄存器名"),
        ("$rsp as char", "不是合法 Unicode 标量值"),
        ("$rax +", "语法错误"),
    ] {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":false") && r.contains(needle),
            "{expr} 应报 `{needle}`：{r}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 269 轮：>32 固定数组——`evaluate a[idx]` 任意合法下标（标量/结构体/嵌套数组；越界报错）、
/// 展开补出 32+ 字段（最多 128；>128 追加 `... (N total)` 占位）、结构体元素 32+ 字段可继续展开；
/// 摘要仍前 32 + `... (N total)`；`b[35].x`/`c[19][1]` 链式路径；`.len` 真实长度；运行期值一致（exit 55）。
#[test]
fn dap_expands_large_arrays_beyond_32() {
    let pts: String = (0..40)
        .map(|i| format!("Point({i}i64, {}i64)", i + 1))
        .collect::<Vec<_>>()
        .join(", ");
    let arrs: String = vec!["[3i64, 4i64]"; 20].join(", ");
    let src_text = format!(
        "\
#[panic_handler]
fn on_panic() ! {{
    loop {{ }}
}}
struct Point {{ x: i64, y: i64 }}
fn main() i64 {{
    let a: [i64; 40] = [7i64; 40]
    let b: [Point; 40] = [{pts}]
    let c: [[i64; 2]; 20] = [{arrs}]
    let mut d: [i64; 140] = [0i64; 140]
    d[0] = 5i64
    d[139] = 9i64
    let n = a[0] + b[35].x + c[19][1] + d[139]
    return n
}}
"
    );
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-large2");
    let src = dir.join("large2.man");
    let exe = dir.join("large2.exe");
    std::fs::write(&src, &src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":14}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 14 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":14"), "应停在第 14 行：{stopped}");

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    // 下标求值：标量数组 32+ / 结构体数组 32+ 与链式字段 / 嵌套数组 32+ / 大数组 127+；越界报错。
    let cases: &[(&str, &str, &str)] = &[
        ("a[32]", "7", "i64"),
        ("a[39]", "7", "i64"),
        ("b[0].x", "0", "i64"),
        ("b[32].y", "33", "i64"),
        ("b[35].x", "35", "i64"),
        ("b[39].y", "40", "i64"),
        ("c[0][0]", "3", "i64"),
        ("c[19][1]", "4", "i64"),
        ("d[0]", "5", "i64"),
        ("d[32]", "0", "i64"),
        ("d[127]", "0", "i64"),
        ("d[128]", "0", "i64"),
        ("d[139]", "9", "i64"),
        ("a.len", "40", "usize"),
        ("b.len", "40", "usize"),
        ("c.len", "20", "usize"),
        ("d.len", "140", "usize"),
    ];
    for (expr, val, ty) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}\""))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应为 {ty} {val}：{r}"
        );
    }
    // 结构体元素摘要与嵌套数组摘要（元素类型/大小由 `[T; N]` 计算）。
    let r = eval(&mut dap, "b[35]");
    assert!(
        r.contains("\"success\":true")
            && r.contains("Point { x: 35, y: 36 }")
            && r.contains("\"type\":\"Point\""),
        "b[35] 应为 Point {{ x: 35, y: 36 }}：{r}"
    );
    let r = eval(&mut dap, "c[19]");
    assert!(
        r.contains("\"success\":true")
            && r.contains("[i64; 2] { 0: 3, 1: 4 }")
            && r.contains("\"type\":\"[i64; 2]\""),
        "c[19] 应为 [i64; 2] {{ 0: 3, 1: 4 }}：{r}"
    );
    // 越界：标量/嵌套/大数组。
    for (expr, needle) in [
        ("a[40]", "越界（数组长度 40）"),
        ("b[40]", "越界（数组长度 40）"),
        ("c[20]", "越界（数组长度 20）"),
        ("d[140]", "越界（数组长度 140）"),
    ] {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":false") && r.contains(needle),
            "{expr} 应报 `{needle}`：{r}"
        );
    }

    // 展开：a 列出 0..39；b 列出 0..39 且 39 带子 ref（可展开 Point 字段）；c 列出 0..19；
    // d 列出 0..127 + `... (140 total)` 占位（128 起不展开，但仍可用 evaluate 求值）。
    let var_ref = |json: &str, name: &str| -> u64 {
        let needle = format!("\"name\":\"{name}\"");
        let i = json
            .find(&needle)
            .unwrap_or_else(|| panic!("找不到变量 {name}：{json}"));
        let rest = &json[i + needle.len()..];
        let j = rest
            .find("\"variablesReference\":")
            .unwrap_or_else(|| panic!("找不到 {name} 的 variablesReference：{json}"));
        let rest2 = &rest[j + "\"variablesReference\":".len()..];
        let end = rest2
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest2.len());
        rest2[..end]
            .parse::<u64>()
            .unwrap_or_else(|e| panic!("{name} 的 ref 不是数字：{e}：{json}"))
    };
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(dap.seq);
    assert!(
        locals.contains("... (40 total)") && locals.contains("... (140 total)"),
        "Locals 摘要仍应前 32 + total：{locals}"
    );
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{}}}", var_ref(&locals, "a")),
    );
    let fa = dap.response(dap.seq);
    assert!(
        fa.contains("\"name\":\"0\"")
            && fa.contains("\"name\":\"31\"")
            && fa.contains("\"name\":\"32\"")
            && fa.contains("\"name\":\"39\"")
            && !fa.contains("\"name\":\"40\"")
            && !fa.contains("... (40 total)"),
        "展开 a 应列出 0..39（全部 40 个）：{fa}"
    );
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{}}}", var_ref(&locals, "b")),
    );
    let fb = dap.response(dap.seq);
    assert!(
        fb.contains("\"name\":\"32\"")
            && fb.contains("\"name\":\"39\"")
            && fb.contains("\"value\":\"Point { x: 39, y: 40 }\"")
            && !fb.contains("... (40 total)"),
        "展开 b 应列出 0..39 结构体元素：{fb}"
    );
    // 32+ 结构体元素带子 ref，可继续展开字段。
    let b39_ref = var_ref(&fb, "39");
    assert!(b39_ref > 0, "b[39] 应带子 ref：{fb}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{b39_ref}}}"),
    );
    let b39 = dap.response(dap.seq);
    assert!(
        b39.contains("\"name\":\"x\"")
            && b39.contains("\"value\":\"39\"")
            && b39.contains("\"name\":\"y\"")
            && b39.contains("\"value\":\"40\""),
        "展开 b[39] 应显示 x=39, y=40：{b39}"
    );
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{}}}", var_ref(&locals, "c")),
    );
    let fc = dap.response(dap.seq);
    assert!(
        fc.contains("\"name\":\"0\"")
            && fc.contains("\"name\":\"19\"")
            && !fc.contains("\"name\":\"20\"")
            && !fc.contains("... (20 total)"),
        "展开 c 应列出 0..19：{fc}"
    );
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{}}}", var_ref(&locals, "d")),
    );
    let fd = dap.response(dap.seq);
    assert!(
        fd.contains("\"name\":\"0\"")
            && fd.contains("\"name\":\"127\"")
            && !fd.contains("\"name\":\"128\"")
            && fd.contains("... (140 total)"),
        "展开 d 应列出 0..127 + `... (140 total)` 占位：{fd}"
    );

    // 运行期值：7 + 35 + 4 + 9 = 55。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":55"),
        "main 应返回 7+35+4+9=55：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 270 轮：`Vec`/`&[T]` 展开上限 8 → 32（嵌套 `Vec<Vec<T>>` 各层同规则）；超过 32 追加
/// `... (N total)` 占位子项；摘要 `elems:` 仍前 8 + `... (N total)`；32+ 结构体元素带子 ref 可继续展开；
/// 元素值/下标求值一致（`v[35]`、`pts[35].y`、`outer[0][9]`、`sl[11]`）；运行期退出码 154。
#[test]
fn dap_expands_vec_beyond_eight() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Point { x: i64, y: i64 }
fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    let mut i = 0i64
    while i < 40i64 {
        vec_push(v, i * 2i64)
        i = i + 1i64
    }
    let mut pts: Vec<Point> = vec_new()
    let mut j = 0i64
    while j < 40i64 {
        vec_push(pts, Point(j, j + 1i64))
        j = j + 1i64
    }
    let mut outer: Vec<Vec<i64>> = vec_new()
    let mut k = 0i64
    while k < 3i64 {
        let mut inner: Vec<i64> = vec_new()
        let mut m = 0i64
        while m < 12i64 {
            vec_push(inner, m)
            m = m + 1i64
        }
        vec_push(outer, inner)
        k = k + 1i64
    }
    let arr: [i64; 12] = [5i64; 12]
    let sl: &[i64] = (&arr) as &[i64]
    let n = v[35] + pts[35].y + sl[11] + (vec_len(v) as i64) + (vec_len(outer) as i64)
    return n
}
";
    let bp_line = src_text
        .lines()
        .position(|l| l.trim() == "return n")
        .map(|i| i + 1)
        .expect("源码里应有 return n");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-vec32");
    let src = dir.join("vec32.man");
    let exe = dir.join("vec32.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_line} 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_line}")),
        "应停在第 {bp_line} 行：{stopped}"
    );

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let var_ref = |json: &str, name: &str| -> u64 {
        let needle = format!("\"name\":\"{name}\"");
        let i = json
            .find(&needle)
            .unwrap_or_else(|| panic!("找不到变量 {name}：{json}"));
        let rest = &json[i + needle.len()..];
        let j = rest
            .find("\"variablesReference\":")
            .unwrap_or_else(|| panic!("找不到 {name} 的 variablesReference：{json}"));
        let rest2 = &rest[j + "\"variablesReference\":".len()..];
        let end = rest2
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest2.len());
        rest2[..end]
            .parse::<u64>()
            .unwrap_or_else(|e| panic!("{name} 的 ref 不是数字：{e}：{json}"))
    };
    // 下标/长度求值（>8 的下标照旧可用；Vec<Vec> 用 DAP 路径读取）。
    let cases: &[(&str, &str, &str)] = &[
        ("v.len", "40", "u64"),
        ("pts.len", "40", "u64"),
        ("outer.len", "3", "u64"),
        ("v[35]", "70", "i64"),
        ("v[39]", "78", "i64"),
        ("pts[35].y", "36", "i64"),
        ("pts[39].x", "39", "i64"),
        ("outer[0][9]", "9", "i64"),
        ("outer[1][11]", "11", "i64"),
        ("outer[2][0]", "0", "i64"),
        ("sl[11]", "5", "i64"),
    ];
    for (expr, val, ty) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}\""))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应为 {ty} {val}：{r}"
        );
    }
    // 摘要：elems: 仍前 8 + `... (N total)`；嵌套内层同样。
    let r = eval(&mut dap, "v");
    assert!(
        r.contains("\"success\":true")
            && r.contains("elems: [0, 2, 4, 6, 8, 10, 12, 14], ... (40 total)"),
        "v 摘要 elems 应前 8 + total：{r}"
    );
    let r = eval(&mut dap, "outer");
    assert!(
        r.contains("\"success\":true") && r.contains("... (12 total)"),
        "outer 摘要内层应有 ... (12 total)：{r}"
    );

    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(dap.seq);
    assert!(
        locals.contains("... (40 total)") && locals.contains("... (12 total)"),
        "Locals 摘要应含 40/12 total：{locals}"
    );

    // `v`：展开 `[0]`..`[31]`（含 8..31，原来只有 0..7），无 `[32]`，有 `... (40 total)` 占位。
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{}}}", var_ref(&locals, "v")),
    );
    let fv = dap.response(dap.seq);
    assert!(
        fv.contains("\"name\":\"[0]\"")
            && fv.contains("\"name\":\"[7]\"")
            && fv.contains("\"name\":\"[8]\"")
            && fv.contains("\"name\":\"[31]\"")
            && !fv.contains("\"name\":\"[32]\"")
            && fv.contains("... (40 total)")
            && fv.contains("\"name\":\"[31]\",\"value\":\"62\""),
        "展开 v 应列 [0]..[31] + `... (40 total)` 占位：{fv}"
    );

    // `pts`：展开 `[0]`..`[31]`；`[31]` 结构体元素带子 ref → 展开 x=31, y=32。
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{}}}", var_ref(&locals, "pts")),
    );
    let fp = dap.response(dap.seq);
    assert!(
        fp.contains("\"name\":\"[31]\"")
            && fp.contains("\"value\":\"Point { x: 31, y: 32 }\"")
            && !fp.contains("\"name\":\"[32]\"")
            && fp.contains("... (40 total)"),
        "展开 pts 应列 [0]..[31] 结构体元素：{fp}"
    );
    let p31_ref = var_ref(&fp, "[31]");
    assert!(p31_ref > 0, "pts[31] 应带子 ref：{fp}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{p31_ref}}}"),
    );
    let p31 = dap.response(dap.seq);
    assert!(
        p31.contains("\"name\":\"x\"")
            && p31.contains("\"value\":\"31\"")
            && p31.contains("\"name\":\"y\"")
            && p31.contains("\"value\":\"32\""),
        "展开 pts[31] 应显示 x=31, y=32：{p31}"
    );

    // `outer`：3 个内层 Vec 全部列出；展开 `[0]` → 内层 12 个元素 `[0]`..`[11]` 全部列出
    // （≤32，无占位；嵌套各层同规则——原来内层只列 0..7）。
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{}}}", var_ref(&locals, "outer")),
    );
    let fo = dap.response(dap.seq);
    assert!(
        fo.contains("\"name\":\"[0]\"")
            && fo.contains("\"name\":\"[1]\"")
            && fo.contains("\"name\":\"[2]\"")
            && !fo.contains("\"name\":\"[3]\""),
        "展开 outer 应列出 [0]..[2]：{fo}"
    );
    let inner0_ref = var_ref(&fo, "[0]");
    assert!(inner0_ref > 0, "outer[0] 应带子 ref：{fo}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{inner0_ref}}}"),
    );
    let fi = dap.response(dap.seq);
    assert!(
        fi.contains("\"name\":\"[0]\"")
            && fi.contains("\"name\":\"[7]\"")
            && fi.contains("\"name\":\"[8]\"")
            && fi.contains("\"name\":\"[11]\"")
            && !fi.contains("\"name\":\"[12]\"")
            && !fi.contains("... (12 total)")
            && fi.contains("\"name\":\"[9]\",\"value\":\"9\""),
        "展开 outer[0] 应列 [0]..[11]（嵌套层同样 32 上限）：{fi}"
    );

    // `sl`（切片）：12 个元素全部列出。
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{}}}", var_ref(&locals, "sl")),
    );
    let fs = dap.response(dap.seq);
    assert!(
        fs.contains("\"name\":\"[0]\"")
            && fs.contains("\"name\":\"[11]\"")
            && !fs.contains("\"name\":\"[12]\"")
            && fs.contains("\"name\":\"[11]\",\"value\":\"5\""),
        "展开 sl 应列 [0]..[11]：{fs}"
    );

    // 运行期值：70 + 36 + 5 + 40 + 3 = 154。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":154"),
        "main 应返回 70+36+5+40+3=154：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 271 轮：DAP `evaluate` 位运算端到端——`& | ^ << >>`（整数；优先级与 Man 一致：
/// `x & y == 8`、`1 << 4 + 1`=32、`x | y & 3`=14、`1 ^ 2 | 4`=7）；负值、`u64` 范围（`1 << 63`）、
/// `char as i64 & 0xFF`；`float`/`bool`/`char` 直接位运算报错；`~` 不支持（Man 无位非）；
/// `char` 算术仍按 Man 语义拒绝（需 `as`）。
#[test]
fn dap_evaluates_bitwise_operators() {
    const SRC: &str = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let x = 12i64
    let y = 10i64
    let neg: i64 = -1
    let m = 255i64
    let c = 'A'
    let r = (x & y) + (x ^ y) + (neg & m) + (c as i64 & 0i64) + (1i64 << 4i64) * 0i64 + (256i64 >> 4i64) * 0i64
    return r
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-bit");
    let src = dir.join("bit.man");
    let exe = dir.join("bit.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":11}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 11 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(stopped.contains("\"line\":11"), "应停在第 11 行：{stopped}");

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let cases: &[(&str, &str, &str)] = &[
        ("x & y", "8", "i64"),
        ("x | y", "14", "i64"),
        ("x ^ y", "6", "i64"),
        ("m & 15", "15", "i64"),
        ("m & 0x0f", "15", "i64"),
        ("neg & m", "255", "i64"),
        ("neg >> 1", "-1", "i64"),
        ("1 << 4", "16", "i64"),
        ("1 << 4 + 1", "32", "i64"),
        ("2 * 3 << 1", "12", "i64"),
        ("256 >> 4", "16", "i64"),
        ("1 << 63", "9223372036854775808", "u64"),
        ("1 ^ 2 | 4", "7", "i64"),
        ("x | y & 3", "14", "i64"),
        ("x & y | 1", "9", "i64"),
        ("x & y == 8", "true", "bool"),
        ("x & y == 8 && 1 << 4 == 16", "true", "bool"),
        ("c as i64 & 0xFF", "65", "i64"),
    ];
    for (expr, val, ty) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}\""))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应为 {ty} {val}：{r}"
        );
    }
    for (expr, needle) in [
        ("1.5 & 2", "两边必须是整数"),
        ("true & 1", "两边必须是整数"),
        ("'a' & 1", "两边必须是整数"),
        ("1 << -1", "移位量必须在 0..=127"),
        ("1 >> 128", "移位量必须在 0..=127"),
        ("~1", "不支持的字符"),
        ("x &", "语法错误"),
        // char 算术按 Man 语义仍拒绝（需 `as`）：第 262 轮既有语义保持。
        ("'a' + 1", "两边必须是数字（整数/浮点）"),
    ] {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":false") && r.contains(needle),
            "{expr} 应报 `{needle}`：{r}"
        );
    }
    // 运行期：8 + 6 + 255 = 269。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":269"),
        "main 应返回 8+6+255=269：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 271 轮：`Vec<*const *const T>` 元素（已支持，补回归锁定）与 payload 多层 / 嵌套结构体 / `Vec` 深路径：
/// `Vec<i64 * *>` 摘要 `elems: [内层地址]`、`vpp[0]`/`*vpp[0]`/`**vpp[0]` 逐层；嵌套枚举 payload
/// `Outer::Wrap(Inner::A(9))`、`o.0`=`Inner::A(9)`、`o.0.0`=9、`o2.0`=`Inner::B`、unit 无 payload 报错；
/// `h.msg.0`/`h.p.x`；`vp[1].x`；`vv[0][0].y` 与深路径子 ref 展开（Vec→Vec→Point）；运行期 43。
#[test]
fn dap_nested_payload_and_pointer_vecs() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Point { x: i64, y: i64 }
enum Inner { A(i64), B }
enum Outer { Wrap(Inner), Nothing }
struct Holder { p: Point, msg: Inner }
fn main() i64 {
    let x = 7i64
    let p: *const i64 = (&x) as *const i64
    let pp: *const *const i64 = (&p) as *const *const i64
    let p2: *const i64 = (&x) as *const i64
    let mut vpp: Vec<*const *const i64> = vec_new()
    vec_push(vpp, pp)
    vec_push(vpp, (&p2) as *const *const i64)
    let o = Outer::Wrap(Inner::A(9i64))
    let o2 = Outer::Wrap(Inner::B)
    let h = Holder(Point(3i64, 4i64), Inner::A(5i64))
    let mut vp: Vec<Point> = vec_new()
    vec_push(vp, Point(10i64, 20i64))
    vec_push(vp, Point(30i64, 40i64))
    let mut vv: Vec<Vec<Point>> = vec_new()
    let mut vp2: Vec<Point> = vec_new()
    vec_push(vp2, Point(50i64, 60i64))
    vec_push(vv, vp2)
    let u1 = match o { Outer::Wrap(_) => 1i64, Outer::Nothing => 0i64 }
    let u2 = match o2 { Outer::Wrap(_) => 2i64, Outer::Nothing => 0i64 }
    let n = **pp + vp[1].x + h.p.x + u1 + u2 + (**vpp[0]) * 0i64 + (vec_len(vpp) as i64) * 0i64 + (vec_len(vv) as i64) * 0i64
    return n
}
";
    let bp_line = src_text
        .lines()
        .position(|l| l.trim_start().starts_with("let u1 = match o"))
        .map(|i| i + 1)
        .expect("源码里应有 let u1 = match o");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-deep");
    let src = dir.join("deep.man");
    let exe = dir.join("deep.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_line} 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_line}")),
        "应停在第 {bp_line} 行：{stopped}"
    );

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let var_ref = |json: &str, name: &str| -> u64 {
        let needle = format!("\"name\":\"{name}\"");
        let i = json
            .find(&needle)
            .unwrap_or_else(|| panic!("找不到变量/字段 {name}：{json}"));
        let rest = &json[i + needle.len()..];
        let j = rest
            .find("\"variablesReference\":")
            .unwrap_or_else(|| panic!("找不到 {name} 的 variablesReference：{json}"));
        let rest2 = &rest[j + "\"variablesReference\":".len()..];
        let end = rest2
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest2.len());
        rest2[..end]
            .parse::<u64>()
            .unwrap_or_else(|e| panic!("{name} 的 ref 不是数字：{e}：{json}"))
    };
    // 深路径 / 嵌套 payload / 指针链求值。
    let cases: &[(&str, &str, &str)] = &[
        ("h.msg", "Inner::A(5)", "Inner"),
        ("h.msg.0", "5", "i64"),
        ("h.p.x", "3", "i64"),
        ("h.p.y", "4", "i64"),
        ("o.0", "Inner::A(9)", "Inner"),
        ("o.0.0", "9", "i64"),
        ("o2.0", "Inner::B", "Inner"),
        ("vp[1].x", "30", "i64"),
        ("vp[0].y", "20", "i64"),
        ("vv[0][0].y", "60", "i64"),
        ("vv[0][0]", "Point { x: 50, y: 60 }", "Point"),
        ("**vpp[0]", "7", "i64"),
        ("vpp.len", "2", "u64"),
    ];
    for (expr, val, ty) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}\""))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应为 {ty} {val}：{r}"
        );
    }
    // 指针链：`vpp[0]`（i64 * *，外层地址）→ `*vpp[0]`（i64 *，内层地址）→ `**vpp[0]`=7；
    // `vpp` 摘要/子项显示的是内层地址（= `*vpp[0]`）。
    let r_vpp = eval(&mut dap, "vpp");
    assert!(
        r_vpp.contains("\"type\":\"Vec<i64 * *>\"")
            && r_vpp.contains("len: 2")
            && r_vpp.contains("elems: [0x"),
        "vpp 应为 Vec<i64 * *>（内层地址 elems）：{r_vpp}"
    );
    let r_v0 = eval(&mut dap, "vpp[0]");
    let r_v0d = eval(&mut dap, "*vpp[0]");
    let r_v0dd = eval(&mut dap, "**vpp[0]");
    assert!(
        r_v0.contains("\"type\":\"i64 * *\"")
            && r_v0.contains("\"result\":\"0x")
            && r_v0d.contains("\"type\":\"i64 *\"")
            && r_v0d.contains("\"result\":\"0x")
            && r_v0dd.contains("\"result\":\"7\"")
            && r_v0dd.contains("\"type\":\"i64\""),
        "vpp[0]/*vpp[0]/**vpp[0] 逐层解引用不对：{r_v0} / {r_v0d} / {r_v0dd}"
    );
    // 摘要：`o`/`o2` 嵌套枚举 payload 显示。
    let e_o = eval(&mut dap, "o");
    assert!(
        e_o.contains("Outer::Wrap(Inner::A(9))") && e_o.contains("\"type\":\"Outer\""),
        "o 应显示嵌套 payload：{e_o}"
    );
    let e_o2 = eval(&mut dap, "o2");
    assert!(
        e_o2.contains("Outer::Wrap(Inner::B)") && e_o2.contains("\"type\":\"Outer\""),
        "o2 应显示嵌套 payload：{e_o2}"
    );
    // unit 内层无 payload：`o2.0.0` 明确报错。
    let bad = eval(&mut dap, "o2.0.0");
    assert!(
        bad.contains("\"success\":false") && bad.contains("类型 `Inner` 没有字段 `0`"),
        "o2.0.0 应报 Inner 无字段 0：{bad}"
    );

    // 子 ref 深路径展开：o → 0(Inner::A) → 0=9；h → p → x/y、msg → 0=5；vv → [0] → [0] → x/y；
    // vpp → [0] 值 == 内层地址。
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(dap.seq);
    let o_ref = var_ref(&locals, "o");
    assert!(o_ref > 0, "o 应带子 ref：{locals}");
    dap.send("variables", &format!("{{\"variablesReference\":{o_ref}}}"));
    let fo = dap.response(dap.seq);
    assert!(
        fo.contains("\"name\":\"0\"") && fo.contains("Inner::A(9)"),
        "展开 o 应显示 0: Inner::A(9)：{fo}"
    );
    let inner_ref = var_ref(&fo, "0");
    assert!(inner_ref > 0, "o.0 应带子 ref：{fo}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{inner_ref}}}"),
    );
    let fo0 = dap.response(dap.seq);
    assert!(
        fo0.contains("\"name\":\"0\"") && fo0.contains("\"value\":\"9\""),
        "展开 o.0 应显示 0=9：{fo0}"
    );
    // o2 → 0=Inner::B（unit，无子 ref）。
    let o2_ref = var_ref(&locals, "o2");
    assert!(o2_ref > 0, "o2 应带子 ref：{locals}");
    dap.send("variables", &format!("{{\"variablesReference\":{o2_ref}}}"));
    let fo2 = dap.response(dap.seq);
    assert!(
        fo2.contains("\"name\":\"0\"")
            && fo2.contains("Inner::B")
            && fo2.contains("\"variablesReference\":0"),
        "展开 o2 应显示 0: Inner::B（unit 无子 ref）：{fo2}"
    );
    // h → p（Point 子 ref）与 msg（Inner::A 子 ref）。
    let h_ref = var_ref(&locals, "h");
    dap.send("variables", &format!("{{\"variablesReference\":{h_ref}}}"));
    let fh = dap.response(dap.seq);
    assert!(
        fh.contains("Point { x: 3, y: 4 }") && fh.contains("Inner::A(5)"),
        "展开 h 应显示 p 与 msg：{fh}"
    );
    let hp_ref = var_ref(&fh, "p");
    dap.send("variables", &format!("{{\"variablesReference\":{hp_ref}}}"));
    let fhp = dap.response(dap.seq);
    assert!(
        fhp.contains("\"name\":\"x\"")
            && fhp.contains("\"value\":\"3\"")
            && fhp.contains("\"name\":\"y\"")
            && fhp.contains("\"value\":\"4\""),
        "展开 h.p 应显示 x=3, y=4：{fhp}"
    );
    let hm_ref = var_ref(&fh, "msg");
    dap.send("variables", &format!("{{\"variablesReference\":{hm_ref}}}"));
    let fhm = dap.response(dap.seq);
    assert!(
        fhm.contains("\"name\":\"0\"") && fhm.contains("\"value\":\"5\""),
        "展开 h.msg 应显示 0=5：{fhm}"
    );
    // vpp → [0] 值应为内层地址（十六进制）。
    let vpp_ref = var_ref(&locals, "vpp");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{vpp_ref}}}"),
    );
    let fvpp = dap.response(dap.seq);
    assert!(
        fvpp.contains("\"name\":\"[0]\"") && fvpp.contains("\"value\":\"0x"),
        "展开 vpp 应显示 [0] 为内层地址：{fvpp}"
    );
    // vv → [0]（内层 Vec 子 ref）→ [0]（Point 子 ref）→ x=50, y=60（Vec 深路径子 ref 链）。
    let vv_ref = var_ref(&locals, "vv");
    assert!(vv_ref > 0, "vv 应带子 ref：{locals}");
    dap.send("variables", &format!("{{\"variablesReference\":{vv_ref}}}"));
    let fvv = dap.response(dap.seq);
    assert!(
        fvv.contains("\"name\":\"[0]\"") && fvv.contains("Vec<Point>"),
        "展开 vv 应显示 [0]: Vec<Point>：{fvv}"
    );
    let vv0_ref = var_ref(&fvv, "[0]");
    assert!(vv0_ref > 0, "vv[0] 应带子 ref：{fvv}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{vv0_ref}}}"),
    );
    let fvv0 = dap.response(dap.seq);
    assert!(
        fvv0.contains("\"name\":\"[0]\"") && fvv0.contains("Point { x: 50, y: 60 }"),
        "展开 vv[0] 应显示 [0]: Point：{fvv0}"
    );
    let pt_ref = var_ref(&fvv0, "[0]");
    assert!(pt_ref > 0, "vv[0][0] 应带子 ref：{fvv0}");
    dap.send("variables", &format!("{{\"variablesReference\":{pt_ref}}}"));
    let fpt = dap.response(dap.seq);
    assert!(
        fpt.contains("\"name\":\"x\"")
            && fpt.contains("\"value\":\"50\"")
            && fpt.contains("\"name\":\"y\"")
            && fpt.contains("\"value\":\"60\""),
        "展开 vv[0][0] 应显示 x=50, y=60：{fpt}"
    );

    // 运行期：7 + 30 + 3 + 1 + 2 = 43。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":43"),
        "main 应返回 7+30+3+1+2=43：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 272 轮：DAP 元素/载荷边界类型验证（收窄待修“`Vec` 元素类型为切片/闭包等未验证；payload 字段类型不可表示”）
/// — 切片元素：`Vec<&[i64]>` 摘要/子项/嵌套展开/`vs[0][1]`=2、`vs[0].len`=3；枚举 payload 为切片：
/// `Weird::Slice(&[i64] { … elems: [1, 2, 3] })`、`w.0[1]`=2、子 ref 展开 `[0]`=1；
/// — fn 指针/闭包元素（未支持，诚实显示）：`-g` DWARF 对 fn 指针类型发 `T` → `Vec<fn(i64)->i64>`
///   显示 `Vec<T>`（无 elems/子项、`vf[0]` 明确报“元素类型 `T` 暂不支持下标求值”）；
///   枚举 payload 为 fn 指针时只显示变体名 `Weird::Fn`（不伪造 payload、无子 ref、`w2.0` 明确报错）。
/// 运行期 `exitCode` 6。
#[test]
fn dap_edge_element_types_verified() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn double(x: i64) i64 {
    return x * 2i64
}
enum Weird { Slice(&[i64]), Fn(fn(i64) -> i64), Unit }
fn main() i64 {
    let arr: [i64; 3] = [1i64, 2i64, 3i64]
    let s1: &[i64] = (&arr) as &[i64]
    let arr2: [i64; 2] = [7i64, 8i64]
    let s2: &[i64] = (&arr2) as &[i64]
    let mut vs: Vec<&[i64]> = vec_new()
    vec_push(vs, s1)
    vec_push(vs, s2)
    let f: fn(i64) -> i64 = double
    let mut vf: Vec<fn(i64) -> i64> = vec_new()
    vec_push(vf, f)
    let w = Weird::Slice(s1)
    let w2 = Weird::Fn(f)
    let u1 = match w { Weird::Slice(_) => 1i64, Weird::Fn(_) => 2i64, Weird::Unit => 0i64 }
    let u2 = match w2 { Weird::Slice(_) => 1i64, Weird::Fn(_) => 2i64, Weird::Unit => 0i64 }
    let n = u1 + u2 + (vec_len(vs) as i64) + (vec_len(vf) as i64)
    return n
}
";
    let bp_line = src_text
        .lines()
        .position(|l| l.trim() == "return n")
        .map(|i| i + 1)
        .expect("源码里应有 return n");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-edge");
    let src = dir.join("edge.man");
    let exe = dir.join("edge.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_line} 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_line}")),
        "应停在第 {bp_line} 行：{stopped}"
    );

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let var_ref = |json: &str, name: &str| -> u64 {
        let needle = format!("\"name\":\"{name}\"");
        let i = json
            .find(&needle)
            .unwrap_or_else(|| panic!("找不到变量/字段 {name}：{json}"));
        let rest = &json[i + needle.len()..];
        let j = rest
            .find("\"variablesReference\":")
            .unwrap_or_else(|| panic!("找不到 {name} 的 variablesReference：{json}"));
        let rest2 = &rest[j + "\"variablesReference\":".len()..];
        let end = rest2
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest2.len());
        rest2[..end]
            .parse::<u64>()
            .unwrap_or_else(|e| panic!("{name} 的 ref 不是数字：{e}：{json}"))
    };

    // 切片元素：`Vec<&[i64]>` 摘要与嵌套元素。
    let r_vs = eval(&mut dap, "vs");
    assert!(
        r_vs.contains("\"type\":\"Vec<&[i64]>\"")
            && r_vs.contains("elems: [&[i64] { ptr: 0x")
            && r_vs.contains("elems: [1, 2, 3] }")
            && r_vs.contains("elems: [7, 8] }"),
        "vs 应显示 Vec<&[i64]> 与两个切片元素（含内层 elems）：{r_vs}"
    );
    for (expr, val, ty) in [
        ("vs[0]", "&[i64] {", "&[i64]"),
        ("vs[1]", "&[i64] {", "&[i64]"),
        ("vs[0][1]", "2", "i64"),
        ("vs[1][0]", "7", "i64"),
    ] {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}"))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应得到 {ty}（含 `{val}`）：{r}"
        );
    }
    let r = eval(&mut dap, "vs[0].len");
    assert!(
        r.contains("\"success\":true") && r.contains("\"result\":\"3\""),
        "vs[0].len 应为 3：{r}"
    );

    // 枚举 payload 为切片：完整显示/路径/子 ref。
    let r_w = eval(&mut dap, "w");
    assert!(
        r_w.contains("Weird::Slice(&[i64] { ptr: 0x")
            && r_w.contains("elems: [1, 2, 3] }")
            && r_w.contains("\"type\":\"Weird\""),
        "w 应显示 Weird::Slice(&[i64] {{ … }}): {r_w}"
    );
    let r_w0 = eval(&mut dap, "w.0");
    assert!(
        r_w0.contains("\"success\":true")
            && r_w0.contains("&[i64] {")
            && r_w0.contains("\"type\":\"&[i64]\""),
        "w.0 应为 &[i64] 切片：{r_w0}"
    );
    let r_w01 = eval(&mut dap, "w.0[1]");
    assert!(
        r_w01.contains("\"success\":true")
            && r_w01.contains("\"result\":\"2\"")
            && r_w01.contains("\"type\":\"i64\""),
        "w.0[1] 应为 2：{r_w01}"
    );
    let r_w0len = eval(&mut dap, "w.0.len");
    assert!(
        r_w0len.contains("\"success\":true") && r_w0len.contains("\"result\":\"3\""),
        "w.0.len 应为 3：{r_w0len}"
    );

    // fn 指针元素（第 274 轮起有真实 DWARF 类型 `fn(i64) -> i64`）：`Vec<fn(i64) -> i64>` 显示函数地址；
    // `vf[0]` 为 `fn(i64) -> i64`（8 字节地址，不按聚合展开）。
    let r_vf = eval(&mut dap, "vf");
    assert!(
        r_vf.contains("\"type\":\"Vec<fn(i64) -> i64>\"")
            && r_vf.contains("Vec<fn(i64) -> i64> {")
            && r_vf.contains("len: 1")
            && r_vf.contains("elems: [0x"),
        "vf 应显示 Vec<fn(i64) -> i64> 与函数地址元素：{r_vf}"
    );
    let r_vf0 = eval(&mut dap, "vf[0]");
    assert!(
        r_vf0.contains("\"success\":true")
            && r_vf0.contains("\"result\":\"0x")
            && r_vf0.contains("\"type\":\"fn(i64) -> i64\""),
        "vf[0] 应为 fn(i64) -> i64 地址：{r_vf0}"
    );
    let r_vflen = eval(&mut dap, "vf.len");
    assert!(
        r_vflen.contains("\"success\":true") && r_vflen.contains("\"result\":\"1\""),
        "vf.len 应为 1：{r_vflen}"
    );

    // 枚举 payload 为 fn 指针：第 274 轮起显示 `Weird::Fn(0x…)`；`w2.0` 取函数地址。
    let r_w2 = eval(&mut dap, "w2");
    assert!(
        r_w2.contains("Weird::Fn(0x") && r_w2.contains("\"type\":\"Weird\""),
        "w2 应显示 Weird::Fn(0x…)：{r_w2}"
    );
    let r_w20 = eval(&mut dap, "w2.0");
    assert!(
        r_w20.contains("\"success\":true")
            && r_w20.contains("\"result\":\"0x")
            && r_w20.contains("\"type\":\"fn(i64) -> i64\""),
        "w2.0 应为 fn(i64) -> i64 地址：{r_w20}"
    );

    // 子 ref：vs → [0]（&[i64] 子 ref）→ 内层 [0]..[2]；w → 0（切片 payload 子 ref）→ [0]；w2/vf 无元素子项。
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(dap.seq);
    let vs_ref = var_ref(&locals, "vs");
    assert!(vs_ref > 0, "vs 应带子 ref：{locals}");
    dap.send("variables", &format!("{{\"variablesReference\":{vs_ref}}}"));
    let fvs = dap.response(dap.seq);
    assert!(
        fvs.contains("\"name\":\"[0]\"")
            && fvs.contains("\"name\":\"[1]\"")
            && fvs.contains("&[i64] {"),
        "展开 vs 应显示 [0]/[1] 切片元素：{fvs}"
    );
    let s0_ref = var_ref(&fvs, "[0]");
    assert!(s0_ref > 0, "vs[0] 应带子 ref：{fvs}");
    dap.send("variables", &format!("{{\"variablesReference\":{s0_ref}}}"));
    let fs0 = dap.response(dap.seq);
    assert!(
        fs0.contains("\"name\":\"[0]\"")
            && fs0.contains("\"value\":\"1\"")
            && fs0.contains("\"name\":\"[2]\"")
            && fs0.contains("\"value\":\"3\""),
        "展开 vs[0] 应显示 [0]=1..[2]=3：{fs0}"
    );
    let w_ref = var_ref(&locals, "w");
    assert!(w_ref > 0, "w 应带子 ref：{locals}");
    dap.send("variables", &format!("{{\"variablesReference\":{w_ref}}}"));
    let fw = dap.response(dap.seq);
    assert!(
        fw.contains("\"name\":\"0\"") && fw.contains("&[i64] {"),
        "展开 w 应显示 0 为切片 payload：{fw}"
    );
    let w0_ref = var_ref(&fw, "0");
    assert!(w0_ref > 0, "w.0 应带子 ref：{fw}");
    dap.send("variables", &format!("{{\"variablesReference\":{w0_ref}}}"));
    let fw0 = dap.response(dap.seq);
    assert!(
        fw0.contains("\"name\":\"[0]\"") && fw0.contains("\"value\":\"1\""),
        "展开 w.0 应显示 [0]=1：{fw0}"
    );
    let w2_ref = var_ref(&locals, "w2");
    assert!(
        w2_ref > 0,
        "w2（payload 为 fn 指针）应带 payload 子 ref（第 274 轮起 payload 可表示）：{locals}"
    );
    dap.send("variables", &format!("{{\"variablesReference\":{w2_ref}}}"));
    let fw2 = dap.response(dap.seq);
    assert!(
        fw2.contains("\"name\":\"0\"") && fw2.contains("\"value\":\"0x"),
        "展开 w2 应显示 0 为函数地址：{fw2}"
    );
    let vf_ref = var_ref(&locals, "vf");
    dap.send("variables", &format!("{{\"variablesReference\":{vf_ref}}}"));
    let fvf = dap.response(dap.seq);
    assert!(
        fvf.contains("\"name\":\"ptr\"")
            && fvf.contains("\"name\":\"len\"")
            && fvf.contains("\"name\":\"[0]\"")
            && fvf.contains("\"value\":\"0x"),
        "展开 vf 应有 [0] 函数地址元素：{fvf}"
    );

    // 运行期：1 + 2 + 2 + 1 = 6。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":6"),
        "main 应返回 1+2+2+1=6：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 273 轮：`next` 越过调用（直接 `E8` 与间接 `FF /2`，含 REX）：fn 指针、`&dyn Trait` 方法、
/// 闭包、`&dyn Fn` 以及普通直接调用——`next` 不再 stepIn 被调函数，而是停在下一行；
/// 调用确实已执行（evaluate 验证 a/q/b/c/e）；运行期 exit 40。
#[test]
fn dap_next_steps_over_indirect_calls() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn double(x: i64) i64 {
    let y = x * 2i64
    return y
}
trait Op {
    fn run(&self, x: i64) i64
}
struct Add { k: i64 }
impl Op for Add {
    fn run(&self, x: i64) i64 {
        let r = x + self.k
        return r
    }
}
fn main() i64 {
    let f: fn(i64) -> i64 = double
    let a = f(5i64)
    let q = double(2i64)
    let o = Add(3i64)
    let d: &dyn Op = &o as &dyn Op
    let b = d.run(4i64)
    let n = 7i64
    let g = |x: i64| -> i64 {
        let r = x + n
        return r
    }
    let c = g(2i64)
    let h: &dyn Fn(i64) -> i64 = &g as &dyn Fn(i64) -> i64
    let e = h(4i64)
    return a + b + c + e + q
}
";
    let line_of = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里找不到行：{needle}"))
    };
    let bp_fn = line_of("let a = f(5i64)");
    let line_direct = line_of("let q = double(2i64)");
    let bp_dyn = line_of("let b = d.run(4i64)");
    let line_dyn_next = line_of("let n = 7i64");
    let bp_closure = line_of("let c = g(2i64)");
    let line_closure_next = line_of("let h: &dyn Fn(i64) -> i64 = &g as &dyn Fn(i64) -> i64");
    let bp_dynfn = line_of("let e = h(4i64)");
    let line_ret = line_of("return a + b + c + e + q");
    let line_add = line_of("let o = Add(3i64)");
    let line_after_direct = line_of("let o = Add(3i64)");
    let line_b_val = line_of("let b = d.run(4i64)") + 1;
    let line_h_dyn = line_of("let h: &dyn Fn(i64) -> i64 = &g as &dyn Fn(i64) -> i64");

    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-nextcall");
    let src = dir.join("nextcall.man");
    let exe = dir.join("nextcall.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_fn}}},{{\"line\":{bp_dyn}}},{{\"line\":{bp_closure}}},{{\"line\":{bp_dynfn}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "四个调用行都应能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );

    let next_line = |dap: &mut Dap, expect: u32, what: &str| {
        dap.send("next", "{\"threadId\":1}");
        dap.response(dap.seq);
        let st = dap.wait_for("\"event\":\"stopped\"");
        assert!(
            st.contains(&format!("\"line\":{expect}")),
            "{what}：next 应停在下一行 {expect}（不应 stepIn 被调函数）：{st}"
        );
        assert!(
            st.contains("\"reason\":\"step\""),
            "{what}：next 停止原因应为 step：{st}"
        );
    };
    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };

    // 1) fn 指针调用 `let a = f(5i64)` → next 到 `let q = double(2i64)`（直接调用行）。
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{bp_fn}")),
        "应先在 bp_fn：{st}"
    );
    next_line(&mut dap, line_direct, "fn 指针 f(5i64)");
    let ea = eval(&mut dap, "a");
    assert!(
        ea.contains("\"success\":true") && ea.contains("\"result\":\"10\""),
        "越过 f(5i64) 后 a 应为 10：{ea}"
    );
    // 2) 直接调用 `let q = double(2i64)` → next 到 `let o = Add(3i64)`。
    next_line(&mut dap, line_add, "直接调用 double(2i64)");
    let eq = eval(&mut dap, "q");
    assert!(
        eq.contains("\"success\":true") && eq.contains("\"result\":\"4\""),
        "越过 double(2i64) 后 q 应为 4：{eq}"
    );
    // 3) &dyn Trait 方法调用 `let b = d.run(4i64)` → next 到 `let n = 7i64`。
    dap.send("continue", "{\"threadId\":1}");
    dap.response(dap.seq);
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{bp_dyn}")),
        "应停在 bp_dyn：{st}"
    );
    next_line(&mut dap, line_dyn_next, "dyn Trait 方法 d.run(4i64)");
    let eb = eval(&mut dap, "b");
    assert!(
        eb.contains("\"success\":true") && eb.contains("\"result\":\"7\""),
        "越过 d.run(4i64) 后 b 应为 7：{eb}"
    );
    // 4) 闭包调用 `let c = g(2i64)` → next 到 `let h = ...`。
    dap.send("continue", "{\"threadId\":1}");
    dap.response(dap.seq);
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{bp_closure}")),
        "应停在 bp_closure：{st}"
    );
    next_line(&mut dap, line_closure_next, "闭包 g(2i64)");
    let ec = eval(&mut dap, "c");
    assert!(
        ec.contains("\"success\":true") && ec.contains("\"result\":\"9\""),
        "越过 g(2i64) 后 c 应为 9：{ec}"
    );
    // 5) &dyn Fn 调用 `let e = h(4i64)` → next 到 return 行（用 4 而非 3：避免与 `Add(3i64)` 同字面量触发 LLVM 行表回跳，见待修已知调试信息限制）。
    dap.send("continue", "{\"threadId\":1}");
    dap.response(dap.seq);
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{bp_dynfn}")),
        "应停在 bp_dynfn：{st}"
    );
    next_line(&mut dap, line_ret, "dyn Fn h(3i64)");
    let ee = eval(&mut dap, "e");
    assert!(
        ee.contains("\"success\":true") && ee.contains("\"result\":\"11\""),
        "越过 h(4i64) 后 e 应为 11：{ee}"
    );
    // 行号表自检（避免未使用变量/笔误）。
    assert!(line_b_val > 0 && line_h_dyn > 0 && line_after_direct > 0);

    // 运行期：10 + 7 + 9 + 11 + 4 = 41。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":41"),
        "main 应返回 10+7+9+11+4=41：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 274 轮：DAP 调试类型补齐——fn 指针（`fn(i64) -> i64` 8 字节地址；`&fn(...)` = `fn(...) *`；
/// `Vec<fn(...)>` 元素、枚举 payload 函数地址）与指向数组的引用/指针（`&[i64; 3]`/`*const [i64; 3]`
/// → `[i64; 3] *`；`*r`/`*pr` 摘要、`r[2]`/`(*r)[2]`/`pr[1]`/`r.len`）；运行期 exit 8。
#[test]
fn dap_fn_pointers_and_array_refs() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn double(x: i64) i64 {
    let y = x * 2i64
    return y
}
enum Weird { Fn(fn(i64) -> i64), Unit }
fn main() i64 {
    let arr: [i64; 3] = [1i64, 2i64, 3i64]
    let r: &[i64; 3] = &arr
    let pr: *const [i64; 3] = (&arr) as *const [i64; 3]
    let q = *pr
    let f: fn(i64) -> i64 = double
    let mut vf: Vec<fn(i64) -> i64> = vec_new()
    vec_push(vf, f)
    let w = Weird::Fn(f)
    let pf: &fn(i64) -> i64 = &f
    let f2 = *pf
    let n = (*r)[2] + q[1] + (vec_len(vf) as i64) * 0i64 + (match w { Weird::Fn(_) => 1i64, Weird::Unit => 0i64 }) + f2(1i64)
    return n
}
";
    let bp_line = src_text
        .lines()
        .position(|l| l.trim() == "return n")
        .map(|i| i + 1)
        .expect("源码里应有 return n");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-fnptr");
    let src = dir.join("fnptr.man");
    let exe = dir.join("fnptr.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_line} 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_line}")),
        "应停在第 {bp_line} 行：{stopped}"
    );

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let cases: &[(&str, &str, &str)] = &[
        ("f", "0x", "fn(i64) -> i64"),
        ("pf", "0x", "fn(i64) -> i64 *"),
        ("*pf", "0x", "fn(i64) -> i64"),
        ("vf[0]", "0x", "fn(i64) -> i64"),
        ("w.0", "0x", "fn(i64) -> i64"),
        ("r", "0x", "[i64; 3] *"),
        ("pr", "0x", "[i64; 3] *"),
        ("*r", "[i64; 3] { 0: 1, 1: 2, 2: 3 }", "[i64; 3]"),
        ("*pr", "[i64; 3] { 0: 1, 1: 2, 2: 3 }", "[i64; 3]"),
        ("q", "[i64; 3] { 0: 1, 1: 2, 2: 3 }", "[i64; 3]"),
        ("r[2]", "3", "i64"),
        ("(*r)[2]", "3", "i64"),
        ("pr[1]", "2", "i64"),
        ("q[1]", "2", "i64"),
        ("arr", "[i64; 3] { 0: 1, 1: 2, 2: 3 }", "[i64; 3]"),
        ("arr.len", "3", "usize"),
        ("r.len", "3", "usize"),
        ("pr.len", "3", "usize"),
    ];
    for (expr, val, ty) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}"))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应得到 {ty}（含 `{val}`）：{r}"
        );
    }
    // `*f`：fn 指针不是可解引用指针，明确报错（不伪造内存）。
    let r_star = eval(&mut dap, "*f");
    assert!(
        r_star.contains("\"success\":false") && r_star.contains("不是指针"),
        "*f 应明确报 f 不是指针：{r_star}"
    );
    // 摘要：`vf` = `Vec<fn(i64) -> i64>` + 函数地址；`w` = `Weird::Fn(0x…)`。
    let r_vf = eval(&mut dap, "vf");
    assert!(
        r_vf.contains("Vec<fn(i64) -> i64> {")
            && r_vf.contains("elems: [0x")
            && r_vf.contains("len: 1"),
        "vf 应显示 Vec<fn(i64) -> i64> 与地址元素：{r_vf}"
    );
    let r_w = eval(&mut dap, "w");
    assert!(
        r_w.contains("Weird::Fn(0x") && r_w.contains("\"type\":\"Weird\""),
        "w 应显示 Weird::Fn(0x…)：{r_w}"
    );
    // Locals：f/pf/r/pr 直接可见（类型名/地址）；vf/w 带子 ref；fn 指针元素无子 ref。
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(dap.seq);
    assert!(
        locals.contains("\"name\":\"f\"")
            && locals.contains("\"type\":\"fn(i64) -> i64\"")
            && locals.contains("\"name\":\"pf\"")
            && locals.contains("\"type\":\"fn(i64) -> i64 *\"")
            && locals.contains("\"name\":\"r\"")
            && locals.contains("\"type\":\"[i64; 3] *\""),
        "Locals 应含 f/pf/r 及新类型名：{locals}"
    );
    let var_ref = |json: &str, name: &str| -> u64 {
        let needle = format!("\"name\":\"{name}\"");
        let i = json
            .find(&needle)
            .unwrap_or_else(|| panic!("找不到变量 {name}：{json}"));
        let rest = &json[i + needle.len()..];
        let j = rest
            .find("\"variablesReference\":")
            .unwrap_or_else(|| panic!("找不到 {name} 的 ref：{json}"));
        let rest2 = &rest[j + "\"variablesReference\":".len()..];
        let end = rest2
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest2.len());
        rest2[..end].parse::<u64>().unwrap()
    };
    let f_ref = var_ref(&locals, "f");
    assert_eq!(f_ref, 0, "fn 指针局部不应带子 ref：{locals}");
    let vf_ref = var_ref(&locals, "vf");
    dap.send("variables", &format!("{{\"variablesReference\":{vf_ref}}}"));
    let fvf = dap.response(dap.seq);
    assert!(
        fvf.contains("\"name\":\"[0]\"")
            && fvf.contains("\"type\":\"fn(i64) -> i64\"")
            && fvf.contains("\"value\":\"0x"),
        "展开 vf 应显示 [0] 为 fn 地址：{fvf}"
    );
    let w_ref = var_ref(&locals, "w");
    dap.send("variables", &format!("{{\"variablesReference\":{w_ref}}}"));
    let fw = dap.response(dap.seq);
    assert!(
        fw.contains("\"name\":\"0\"")
            && fw.contains("\"type\":\"fn(i64) -> i64\"")
            && fw.contains("\"value\":\"0x"),
        "展开 w 应显示 0 为 fn 地址：{fw}"
    );

    // 运行期：(*r)[2]=3 + q[1]=2 + f2(1)=2 + match(w)=1 = 8。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":8"),
        "main 应返回 3+2+2+1=8：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 274 轮：DAP 数组元素类型回归——枚举数组（unit `[Color; 3]`、payload `[Msg; 2]`）、
/// `[Option<i64>; 2]`、`[&str; 2]`、`[String; 2]`：摘要/下标/payload 路径/子 ref；运行期 exit 42。
#[test]
fn dap_arrays_of_enums_and_containers() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
enum Color { Red, Green }
enum Msg { Move(i64), Quit }
fn main() i64 {
    let arr: [i64; 3] = [1i64, 2i64, 3i64]
    let r: &[i64; 3] = &arr
    let pr: *const [i64; 3] = (&arr) as *const [i64; 3]
    let q = *pr
    let cs: [Color; 3] = [Color::Red, Color::Green, Color::Red]
    let ms: [Msg; 2] = [Msg::Move(9i64), Msg::Quit]
    let ops: [Option<i64>; 2] = [Option::Some(5i64), Option::None]
    let strs: [&str; 2] = [\"aa\", \"bb\"]
    let s1 = string_from(\"xx\")
    let s2 = string_from(\"yy\")
    let ss: [String; 2] = [s1, s2]
    let _ = &ss
    let a = match cs[1] { Color::Red => 10i64, Color::Green => 20i64 }
    let b = match ms[0] { Msg::Move(x) => x, Msg::Quit => 0i64 }
    let c = match ops[0] { Option::Some(x) => x, Option::None => 0i64 }
    let n = arr[0] + (*r)[2] + q[1] + strs[1].len as i64 + a + b + c
    return n
}
";
    let bp_line = src_text
        .lines()
        .position(|l| l.trim() == "return n")
        .map(|i| i + 1)
        .expect("源码里应有 return n");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-enumarr");
    let src = dir.join("enumarr.man");
    let exe = dir.join("enumarr.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_line} 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_line}")),
        "应停在第 {bp_line} 行：{stopped}"
    );

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let cases: &[(&str, &str, &str)] = &[
        (
            "cs",
            "[Color; 3] { 0: Color::Red, 1: Color::Green, 2: Color::Red }",
            "[Color; 3]",
        ),
        ("cs[1]", "Color::Green", "Color"),
        (
            "ms",
            "[Msg; 2] { 0: Msg::Move(9), 1: Msg::Quit }",
            "[Msg; 2]",
        ),
        ("ms[0]", "Msg::Move(9)", "Msg"),
        ("ms[0].0", "9", "i64"),
        (
            "ops",
            "[Option<i64>; 2] { 0: Option<i64>::Some(5), 1: Option<i64>::None }",
            "[Option<i64>; 2]",
        ),
        ("ops[0]", "Option<i64>::Some(5)", "Option<i64>"),
        ("ops[0].0", "5", "i64"),
        (
            "strs",
            "[&str; 2] { 0: \\\"aa\\\", 1: \\\"bb\\\" }",
            "[&str; 2]",
        ),
        ("strs[1]", "\\\"bb\\\"", "&str"),
        (
            "ss",
            "[String; 2] { 0: \\\"xx\\\", 1: \\\"yy\\\" }",
            "[String; 2]",
        ),
        ("ss[0]", "\\\"xx\\\"", "String"),
        ("ss[0].len", "2", "u64"),
        ("ss.len", "2", "usize"),
    ];
    for (expr, val, ty) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}\""))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应为 {ty} {val}：{r}"
        );
    }
    // `cs[1].0`：unit 枚举无 payload 字段 → 明确报错。
    let r_bad = eval(&mut dap, "cs[1].0");
    assert!(
        r_bad.contains("\"success\":false") && r_bad.contains("没有字段 `0`"),
        "cs[1].0 应报 Color 无字段 0：{r_bad}"
    );

    // 子 ref：cs（unit 枚举元素无子 ref）；ms/ops（[0] 带 payload 子 ref → 0=9/5）；
    // strs → [0]（&str 子 ref → ptr/len）；ss → [0]（String 子 ref → ptr/len/cap）。
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(dap.seq);
    let var_ref = |json: &str, name: &str| -> u64 {
        let needle = format!("\"name\":\"{name}\"");
        let i = json
            .find(&needle)
            .unwrap_or_else(|| panic!("找不到变量 {name}：{json}"));
        let rest = &json[i + needle.len()..];
        let j = rest
            .find("\"variablesReference\":")
            .unwrap_or_else(|| panic!("找不到 {name} 的 ref：{json}"));
        let rest2 = &rest[j + "\"variablesReference\":".len()..];
        let end = rest2
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest2.len());
        rest2[..end].parse::<u64>().unwrap()
    };
    for (name, expect0, expect1) in [
        ("cs", "Color::Red", "Color::Green"),
        ("ms", "Msg::Move(9)", "Msg::Quit"),
        ("ops", "Option<i64>::Some(5)", "Option<i64>::None"),
        ("strs", "\\\"aa\\\"", "\\\"bb\\\""),
        ("ss", "\\\"xx\\\"", "\\\"yy\\\""),
    ] {
        let r = var_ref(&locals, name);
        assert!(r > 0, "{name} 应带子 ref：{locals}");
        dap.send("variables", &format!("{{\"variablesReference\":{r}}}"));
        let body = dap.response(dap.seq);
        assert!(
            body.contains("\"name\":\"0\"")
                && body.contains(expect0)
                && body.contains("\"name\":\"1\"")
                && body.contains(expect1),
            "展开 {name} 应含 0={expect0} / 1={expect1}：{body}"
        );
    }
    let ms_ref = var_ref(&locals, "ms");
    dap.send("variables", &format!("{{\"variablesReference\":{ms_ref}}}"));
    let fms = dap.response(dap.seq);
    let ms0_ref = var_ref(&fms, "0");
    assert!(ms0_ref > 0, "ms[0]（payload）应带子 ref：{fms}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{ms0_ref}}}"),
    );
    let fms0 = dap.response(dap.seq);
    assert!(
        fms0.contains("\"name\":\"0\"") && fms0.contains("\"value\":\"9\""),
        "展开 ms[0] 应显示 0=9：{fms0}"
    );
    let ss_ref = var_ref(&locals, "ss");
    dap.send("variables", &format!("{{\"variablesReference\":{ss_ref}}}"));
    let fss = dap.response(dap.seq);
    let ss0_ref = var_ref(&fss, "0");
    assert!(ss0_ref > 0, "ss[0] 应带子 ref：{fss}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{ss0_ref}}}"),
    );
    let fss0 = dap.response(dap.seq);
    assert!(
        fss0.contains("\"name\":\"ptr\"") && fss0.contains("\"name\":\"len\""),
        "展开 ss[0] 应显示 ptr/len/cap：{fss0}"
    );

    // 运行期：1 + 3 + 2 + 2 + 20 + 9 + 5 = 42。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":42"),
        "main 应返回 1+3+2+2+20+9+5=42：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 275 轮：`-g` 调试类型补齐（闭包 / `&dyn Trait` / `&dyn Fn` / 指向胖引用）：
/// 闭包值 `closure fn(i64) -> i64 { code: 0x…, env: (i64) { 0: 7 } }`（`g.code`/`g.env`/`g.env.0`）；
/// `d: &dyn Op { data, vtable }`（第 278 轮起显示具体 trait 名）、`h: &dyn Fn(i64) -> i64 { data, vtable }`、`vh: Vec<&dyn Fn(...)>`
/// 元素/子 ref；`ps: &[i64] *`（`*ps` 摘要/`(*ps)[1]`/`ps.len`）、`pstr: &str *`（`*pstr`/`(*pstr).len`）；
/// `*d`/`*g` 明确报“不是指针”；运行期 exit 37。
#[test]
fn dap_closure_dyn_and_fat_refs() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
trait Op {
    fn run(&self, x: i64) i64
}
struct Add { k: i64 }
impl Op for Add {
    fn run(&self, x: i64) i64 {
        return x + self.k
    }
}
fn main() i64 {
    let arr: [i64; 3] = [1i64, 2i64, 3i64]
    let s: &[i64] = (&arr) as &[i64]
    let ps: *const &[i64] = (&s) as *const &[i64]
    let t: &str = \"hi\"
    let pstr: *const &str = (&t) as *const &str
    let n = 7i64
    let g = |x: i64| -> i64 {
        let r = x + n
        return r
    }
    let h: &dyn Fn(i64) -> i64 = &g as &dyn Fn(i64) -> i64
    let o = Add(3i64)
    let d: &dyn Op = &o as &dyn Op
    let mut vh: Vec<&dyn Fn(i64) -> i64> = vec_new()
    vec_push(vh, h)
    let _ = &vh
    let _ = &ps
    let _ = &pstr
    let a = g(2i64) + h(4i64) + d.run(1i64) + (*ps)[1] + t.len as i64 + (*pstr).len as i64 + n
    return a
}
";
    let bp_line = src_text
        .lines()
        .position(|l| l.trim() == "return a")
        .map(|i| i + 1)
        .expect("源码里应有 return a");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-closure");
    let src = dir.join("closure.man");
    let exe = dir.join("closure.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_line} 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_line}")),
        "应停在第 {bp_line} 行：{stopped}"
    );

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let var_ref = |json: &str, name: &str| -> u64 {
        let needle = format!("\"name\":\"{name}\"");
        let i = json
            .find(&needle)
            .unwrap_or_else(|| panic!("找不到变量/字段 {name}：{json}"));
        let rest = &json[i + needle.len()..];
        let j = rest
            .find("\"variablesReference\":")
            .unwrap_or_else(|| panic!("找不到 {name} 的 ref：{json}"));
        let rest2 = &rest[j + "\"variablesReference\":".len()..];
        let end = rest2
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest2.len());
        rest2[..end].parse::<u64>().unwrap()
    };

    // 闭包值/字段。
    let r_g = eval(&mut dap, "g");
    assert!(
        r_g.contains("closure fn(i64) -> i64 { code: 0x")
            && r_g.contains("env: (i64) { 0: 7 }")
            && r_g.contains("\"type\":\"closure fn(i64) -> i64\""),
        "g 应显示闭包 {{ code, env }}：{r_g}"
    );
    for (expr, val, ty) in [
        ("g.code", "0x", "void *"),
        ("g.env", "(i64) { 0: 7 }", "(i64)"),
        ("g.env.0", "7", "i64"),
        ("d", "&dyn Op { data: 0x", "&dyn Op"),
        ("d.data", "0x", "void *"),
        ("d.vtable", "0x", "void *"),
        ("h", "&dyn Fn(i64) -> i64 { data: 0x", "&dyn Fn(i64) -> i64"),
        ("h.data", "0x", "void *"),
        ("h.vtable", "0x", "void *"),
        (
            "vh",
            "Vec<&dyn Fn(i64) -> i64> {",
            "Vec<&dyn Fn(i64) -> i64>",
        ),
        (
            "vh[0]",
            "&dyn Fn(i64) -> i64 { data: 0x",
            "&dyn Fn(i64) -> i64",
        ),
        ("vh[0].data", "0x", "void *"),
        ("ps", "0x", "&[i64] *"),
        ("*ps", "&[i64] { ptr: 0x", "&[i64]"),
        ("(*ps)[1]", "2", "i64"),
        ("ps.len", "3", "u64"),
        ("pstr", "0x", "&str *"),
        ("*pstr", "\\\"hi\\\"", "&str"),
        ("(*pstr).len", "2", "u64"),
        ("pstr.len", "2", "u64"),
    ] {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}"))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应得到 {ty}（含 `{val}`）：{r}"
        );
    }
    // `*d`（&dyn 胖引用）/`*g`（闭包值）：明确报“不是指针”，不伪造内存。
    for expr in ["*d", "*g"] {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":false") && r.contains("不是指针"),
            "{expr} 应明确报不是指针：{r}"
        );
    }

    // Locals + 子 ref：g（code/env→0=7）；d/h（data/vtable）；vh（[0] 子 ref→data/vtable）。
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(dap.seq);
    for (name, ty) in [
        ("g", "closure fn(i64) -> i64"),
        ("d", "&dyn Op"),
        ("h", "&dyn Fn(i64) -> i64"),
        ("vh", "Vec<&dyn Fn(i64) -> i64>"),
        ("ps", "&[i64] *"),
        ("pstr", "&str *"),
    ] {
        assert!(
            locals.contains(&format!("\"name\":\"{name}\""))
                && locals.contains(&format!("\"type\":\"{ty}\"")),
            "Locals 应含 {name}: {ty}：{locals}"
        );
    }
    // g → code/env；env 子 ref → 0=7。
    let g_ref = var_ref(&locals, "g");
    assert!(g_ref > 0, "g 应带子 ref：{locals}");
    dap.send("variables", &format!("{{\"variablesReference\":{g_ref}}}"));
    let fg = dap.response(dap.seq);
    assert!(
        fg.contains("\"name\":\"code\"")
            && fg.contains("\"value\":\"0x")
            && fg.contains("\"name\":\"env\"")
            && fg.contains("(i64) { 0: 7 }"),
        "展开 g 应显示 code 与 env：{fg}"
    );
    let env_ref = var_ref(&fg, "env");
    assert!(env_ref > 0, "g.env 应带子 ref：{fg}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{env_ref}}}"),
    );
    let fenv = dap.response(dap.seq);
    assert!(
        fenv.contains("\"name\":\"0\"") && fenv.contains("\"value\":\"7\""),
        "展开 g.env 应显示 0=7：{fenv}"
    );
    // d / h → data/vtable（无子 ref）。
    let d_ref = var_ref(&locals, "d");
    assert!(d_ref > 0, "d 应带子 ref：{locals}");
    dap.send("variables", &format!("{{\"variablesReference\":{d_ref}}}"));
    let fd = dap.response(dap.seq);
    assert!(
        fd.contains("\"name\":\"data\"")
            && fd.contains("\"name\":\"vtable\"")
            && fd.contains("\"value\":\"0x"),
        "展开 d 应显示 data/vtable：{fd}"
    );
    let h_ref = var_ref(&locals, "h");
    assert!(h_ref > 0, "h 应带子 ref：{locals}");
    dap.send("variables", &format!("{{\"variablesReference\":{h_ref}}}"));
    let fh = dap.response(dap.seq);
    assert!(
        fh.contains("\"name\":\"data\"") && fh.contains("\"name\":\"vtable\""),
        "展开 h 应显示 data/vtable：{fh}"
    );
    // vh → [0]（&dyn Fn 子 ref）→ data/vtable。
    let vh_ref = var_ref(&locals, "vh");
    assert!(vh_ref > 0, "vh 应带子 ref：{locals}");
    dap.send("variables", &format!("{{\"variablesReference\":{vh_ref}}}"));
    let fvh = dap.response(dap.seq);
    assert!(
        fvh.contains("\"name\":\"[0]\"") && fvh.contains("&dyn Fn(i64) -> i64 { data: 0x"),
        "展开 vh 应显示 [0] 为 &dyn Fn：{fvh}"
    );
    let vh0_ref = var_ref(&fvh, "[0]");
    assert!(vh0_ref > 0, "vh[0] 应带子 ref：{fvh}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{vh0_ref}}}"),
    );
    let fvh0 = dap.response(dap.seq);
    assert!(
        fvh0.contains("\"name\":\"data\"") && fvh0.contains("\"name\":\"vtable\""),
        "展开 vh[0] 应显示 data/vtable：{fvh0}"
    );

    // 运行期：9 + 11 + 4 + 2 + 2 + 2 + 7 = 37。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":37"),
        "main 应返回 9+11+4+2+2+2+7=37：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 276 轮：`&closure`/`&&dyn Fn`/`*const &dyn` 引用（需实际使用才会进 DWARF——`let _ = &rg` 属死变量省略）：
/// `rg: &closure` → `closure fn(i64) -> i64 *`；`*rg` 闭包摘要/`rg.code`；`rgh: &&dyn Fn` 与
/// `ph: *const &dyn Fn` → `&dyn Fn(i64) -> i64 *`；`*rgh`/`*ph` 胖指针摘要、`rgh.data`/`ph.data`；
/// `x`/`h2`/`h3` 值；运行期 exit 62。
#[test]
fn dap_closure_refs_and_dyn_ptr() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
trait Op {
    fn run(&self, x: i64) i64
}
struct Add { k: i64 }
impl Op for Add {
    fn run(&self, x: i64) i64 {
        return x + self.k
    }
}
fn main() i64 {
    let n = 7i64
    let g = |x: i64| -> i64 {
        let r = x + n
        return r
    }
    let h: &dyn Fn(i64) -> i64 = &g as &dyn Fn(i64) -> i64
    let o = Add(3i64)
    let d: &dyn Op = &o as &dyn Op
    let rg = &g
    let x = *rg
    let rgh = &h
    let h2 = *rgh
    let ph: *const &dyn Fn(i64) -> i64 = (&h) as *const &dyn Fn(i64) -> i64
    let h3 = *ph
    let a = g(2i64) + h(4i64) + d.run(1i64) + x(2i64) + h2(4i64) + h3(4i64) + n
    return a
}
";
    let bp_line = src_text
        .lines()
        .position(|l| l.trim() == "return a")
        .map(|i| i + 1)
        .expect("源码里应有 return a");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-closureref");
    let src = dir.join("closureref.man");
    let exe = dir.join("closureref.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_line} 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_line}")),
        "应停在第 {bp_line} 行：{stopped}"
    );

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let cases: &[(&str, &str, &str)] = &[
        ("rg", "0x", "closure fn(i64) -> i64 *"),
        (
            "*rg",
            "closure fn(i64) -> i64 { code: 0x",
            "closure fn(i64) -> i64",
        ),
        ("rg.code", "0x", "void *"),
        ("rg.env", "(i64) { 0: 7 }", "(i64)"),
        ("rgh", "0x", "&dyn Fn(i64) -> i64 *"),
        (
            "*rgh",
            "&dyn Fn(i64) -> i64 { data: 0x",
            "&dyn Fn(i64) -> i64",
        ),
        ("rgh.data", "0x", "void *"),
        ("ph", "0x", "&dyn Fn(i64) -> i64 *"),
        (
            "*ph",
            "&dyn Fn(i64) -> i64 { data: 0x",
            "&dyn Fn(i64) -> i64",
        ),
        ("ph.data", "0x", "void *"),
        ("(*ph).data", "0x", "void *"),
        (
            "h3",
            "&dyn Fn(i64) -> i64 { data: 0x",
            "&dyn Fn(i64) -> i64",
        ),
        ("h3.data", "0x", "void *"),
        (
            "x",
            "closure fn(i64) -> i64 { code: 0x",
            "closure fn(i64) -> i64",
        ),
        (
            "h2",
            "&dyn Fn(i64) -> i64 { data: 0x",
            "&dyn Fn(i64) -> i64",
        ),
    ];
    for (expr, val, ty) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}"))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应得到 {ty}（含 `{val}`）：{r}"
        );
    }
    let r_rd = eval(&mut dap, "*rgh");
    assert!(
        r_rd.contains("data: 0x") && r_rd.contains(", vtable: 0x"),
        "*rgh 应显示 data/vtable：{r_rd}"
    );
    // Locals：rg/rgh/ph/x/h2/h3 均可见且类型正确。
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(dap.seq);
    for (name, ty) in [
        ("rg", "closure fn(i64) -> i64 *"),
        ("rgh", "&dyn Fn(i64) -> i64 *"),
        ("ph", "&dyn Fn(i64) -> i64 *"),
        ("x", "closure fn(i64) -> i64"),
        ("h2", "&dyn Fn(i64) -> i64"),
        ("h3", "&dyn Fn(i64) -> i64"),
    ] {
        assert!(
            locals.contains(&format!("\"name\":\"{name}\""))
                && locals.contains(&format!("\"type\":\"{ty}\"")),
            "Locals 应含 {name}: {ty}：{locals}"
        );
    }

    // 运行期：9 + 11 + 4 + 9 + 11 + 11 + 7 = 62。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":62"),
        "main 应返回 9+11+4+9+11+11+7=62：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 276 轮：`next` 语义回归——(a) 同一行多个调用一次 `next` 全部越过（`let x = inc(1) + inc(2)` 直接到下一行）；
/// (b) `next` 在 `return` 行：执行 return 后停在**调用者的调用行**（返回地址所在行；`inc` 行 7 → `wrap` 行 10 /
/// `main` 行 13；`wrap` 行 10 → `main` 行 14），再 `next` 到调用者下一行；(c) -g/-O0 下 `return f(x)` 是 `call`+`ret`
/// （无尾调 `jmp`）。流程中 bp 在 `return y` 行会被行内调用命中（7）；运行期 exit 11（x=5, a=6, b=11）。
#[test]
fn dap_next_at_return_and_multicall() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn inc(x: i64) i64 {
    let y = x + 1i64
    return y
}
fn wrap(x: i64) i64 {
    return inc(x)
}
fn main() i64 {
    let x = inc(1i64) + inc(2i64)
    let a = wrap(5i64)
    let b = x + a
    return b
}
";
    let line_of = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里找不到行：{needle}"))
    };
    let line_ret_inc = line_of("return y");
    let line_multi = line_of("let x = inc(1i64) + inc(2i64)");
    let line_call_wrap = line_of("let a = wrap(5i64)");
    let line_b = line_of("let b = x + a");
    let line_wrap_ret = line_of("return inc(x)");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-retnext");
    let src = dir.join("retnext.man");
    let exe = dir.join("retnext.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{line_ret_inc}}},{{\"line\":{line_multi}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "行 {line_ret_inc}/{line_multi} 应能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let expect_stop = |st: &str, line: u32, reason: &str, what: &str| {
        assert!(
            st.contains(&format!("\"line\":{line}"))
                && st.contains(&format!("\"reason\":\"{reason}\"")),
            "{what}：应停在第 {line} 行（{reason}）：{st}"
        );
    };
    let next_to = |dap: &mut Dap, line: u32, reason: &str, what: &str| {
        dap.send("next", "{\"threadId\":1}");
        dap.response(dap.seq);
        let st = dap.wait_for("\"event\":\"stopped\"");
        expect_stop(&st, line, reason, what);
    };

    // 1) bp 在 line_multi（`let x = inc(1) + inc(2)`）：next 越过 inc(1)，进 inc 命中 bp（line_ret_inc）。
    let st = dap.wait_for("\"event\":\"stopped\"");
    expect_stop(&st, line_multi, "breakpoint", "初始");
    next_to(
        &mut dap,
        line_ret_inc,
        "breakpoint",
        "line_multi → inc(1) 内 bp",
    );
    let ex = eval(&mut dap, "x");
    assert!(
        ex.contains("\"result\":\"1\"") && ex.contains("\"type\":\"i64\""),
        "inc(1) 内 x 应为 1：{ex}"
    );
    // 2) line_ret_inc（`return y`）：next 返回调用者 main 的调用行（line_multi）——同在多调用行上。
    next_to(&mut dap, line_multi, "step", "inc(1) return → main 调用行");
    // 3) 再 next 越过 inc(2) → 又命中 bp（line_ret_inc）。
    next_to(
        &mut dap,
        line_ret_inc,
        "breakpoint",
        "line_multi → inc(2) 内 bp",
    );
    // 4) 返回 main 调用行（line_multi）。
    next_to(&mut dap, line_multi, "step", "inc(2) return → main 调用行");
    // 5) 同一行两个调用都完成：再 next 直接到 main 下一行（line_call_wrap）——不逐个停在该行。
    next_to(&mut dap, line_call_wrap, "step", "多调用行完成后 → 下一行");
    // 6) `let a = wrap(5i64)`：next 越过 call wrap 时，wrap 内 `return inc(x)` 调 inc → 命中 bp（line_ret_inc）。
    next_to(&mut dap, line_ret_inc, "breakpoint", "wrap → inc 内 bp");
    // 7) `return y` inside inc → 返回 wrap 的调用行（line_wrap_ret）。
    next_to(&mut dap, line_wrap_ret, "step", "inc return → wrap 调用行");
    // 8) `return inc(x)` inside wrap → 返回 main 的调用行（line_call_wrap）。
    next_to(
        &mut dap,
        line_call_wrap,
        "step",
        "wrap return → main 调用行",
    );
    // 9) main 下一行（line_b）：x=5（inc(1)+inc(2)）、a=6（wrap(5)=inc(5)）。
    next_to(&mut dap, line_b, "step", "main 调用行 → 下一行");
    for (name, val) in [("x", "5"), ("a", "6")] {
        let r = eval(&mut dap, name);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}\""))
                && r.contains("\"type\":\"i64\""),
            "{name} 应为 i64 {val}：{r}"
        );
    }

    // 运行期：b = 5 + 6 = 11。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":11"),
        "main 应返回 5+6=11：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 277 轮：枚举 payload 类型边界收窄——`&str`/`[i64; 3]`/`fn(i64)->i64`/`Option<i64>`/`Vec<i64>`/
/// `&dyn Fn(i64)->i64`/`&[i64]`/`*const &[i64]` payload 全部可显示/取路径/子 ref；
/// 此前“payload 不可表示”只剩不可命名类型（闭包值）与编译器暂不可声明的 `&dyn Trait` payload。运行期 exit 38。
#[test]
fn dap_enum_payload_types() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn double(x: i64) i64 {
    return x * 2i64
}
enum W {
    S(&str),
    A([i64; 3]),
    C(fn(i64) -> i64),
    O(Option<i64>),
    V(Vec<i64>),
    F(&dyn Fn(i64) -> i64),
    R(&[i64]),
    P(*const &[i64]),
    U,
}
fn main() i64 {
    let arr: [i64; 3] = [1i64, 2i64, 3i64]
    let s: &[i64] = (&arr) as &[i64]
    let p: *const &[i64] = (&s) as *const &[i64]
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 9i64)
    let n = 7i64
    let g = |x: i64| -> i64 {
        let r = x + n
        return r
    }
    let h: &dyn Fn(i64) -> i64 = &g as &dyn Fn(i64) -> i64
    let ws = W::S(\"hi\")
    let wa = W::A(arr)
    let wc = W::C(double)
    let wo = W::O(Option::Some(5i64))
    let wv = W::V(v)
    let wf = W::F(h)
    let wr = W::R(s)
    let wp = W::P(p)
    let c = match ws { W::S(x) => x.len as i64, _ => 0i64 }
    let e = match wa { W::A(x) => x[1], _ => 0i64 }
    let f = match wc { W::C(x) => x(3i64), _ => 0i64 }
    let q = match wo { W::O(x) => match x { Option::Some(y) => y, Option::None => 0i64 }, _ => 0i64 }
    let r = match wv { W::V(x) => x[0], _ => 0i64 }
    let t = match wf { W::F(x) => x(2i64), _ => 0i64 }
    let u = match wr { W::R(x) => x[1], _ => 0i64 }
    let z = match wp { W::P(x) => (*x)[2], _ => 0i64 }
    return c + e + f + q + r + t + u + z
}
";
    // R9：match arm 的 owned 绑定现在在 arm 结束即 Drop（R1 旧行为留到函数末）。
    // `let c = match ws ...` 起的 match 全部消费 ws..wp（绑定 owned 载荷后 arm 末释放）；断点若放在
    // 这些 match 之后，`wv`（Vec 载荷）已被释放，读的是 moved-from/已释放内存（旧测试靠 R1 泄漏才通过）。
    // 因此把断点放在**第一个 match 之前**：ws..wp 全部有效，仍完整验证各枚举载荷类型/子 ref 的求值。
    let bp_line = src_text
        .lines()
        .position(|l| l.trim_start().starts_with("let c = match ws"))
        .map(|i| i + 1)
        .expect("源码里应有 let c = match ws");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-enumpl");
    let src = dir.join("enumpl.man");
    let exe = dir.join("enumpl.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_line} 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_line}")),
        "应停在第 {bp_line} 行：{stopped}"
    );

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let var_ref = |json: &str, name: &str| -> u64 {
        let needle = format!("\"name\":\"{name}\"");
        let i = json
            .find(&needle)
            .unwrap_or_else(|| panic!("找不到变量/字段 {name}：{json}"));
        let rest = &json[i + needle.len()..];
        let j = rest
            .find("\"variablesReference\":")
            .unwrap_or_else(|| panic!("找不到 {name} 的 ref：{json}"));
        let rest2 = &rest[j + "\"variablesReference\":".len()..];
        let end = rest2
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest2.len());
        rest2[..end].parse::<u64>().unwrap()
    };
    let cases: &[(&str, &str, &str)] = &[
        ("ws", "W::S(", "W"),
        ("wa", "W::A([i64; 3] { 0: 1, 1: 2, 2: 3 })", "W"),
        ("wc", "W::C(0x", "W"),
        ("wo", "W::O(Option<i64>::Some(5))", "W"),
        ("wv", "W::V(Vec<i64> {", "W"),
        ("wf", "W::F(&dyn Fn(i64) -> i64 { data: 0x", "W"),
        ("wr", "W::R(&[i64] {", "W"),
        ("wp", "W::P(0x", "W"),
        ("ws.0", "\\\"hi\\\"", "&str"),
        ("wa.0", "[i64; 3] { 0: 1, 1: 2, 2: 3 }", "[i64; 3]"),
        ("wa.0[1]", "2", "i64"),
        ("wc.0", "0x", "fn(i64) -> i64"),
        ("wo.0", "Option<i64>::Some(5)", "Option<i64>"),
        ("wv.0[0]", "9", "i64"),
        (
            "wf.0",
            "&dyn Fn(i64) -> i64 { data: 0x",
            "&dyn Fn(i64) -> i64",
        ),
        ("wf.0.data", "0x", "void *"),
        ("wr.0", "&[i64] { ptr: 0x", "&[i64]"),
        ("wr.0[1]", "2", "i64"),
        ("wp.0", "0x", "&[i64] *"),
        ("wp.0[2]", "3", "i64"),
    ];
    for (expr, val, ty) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}"))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应得到 {ty}（含 `{val}`）：{r}"
        );
    }
    // Locals：8 个枚举局部类型 W。
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(dap.seq);
    for name in ["ws", "wa", "wc", "wo", "wv", "wf", "wr", "wp"] {
        assert!(
            locals.contains(&format!("\"name\":\"{name}\"")) && locals.contains("\"type\":\"W\""),
            "Locals 应含 {name}: W：{locals}"
        );
    }
    // 子 ref：wf→0（&dyn Fn 聚合，带子 ref）；wr→0（&[i64] 带子 ref）；wp→0（&[i64] * 无子 ref）；wv→0（Vec 带子 ref）。
    let wf_ref = var_ref(&locals, "wf");
    dap.send("variables", &format!("{{\"variablesReference\":{wf_ref}}}"));
    let fwf = dap.response(dap.seq);
    assert!(
        fwf.contains("\"name\":\"0\"") && fwf.contains("&dyn Fn(i64) -> i64 { data: 0x"),
        "展开 wf 应显示 0 为 &dyn Fn：{fwf}"
    );
    let wf0_ref = var_ref(&fwf, "0");
    assert!(wf0_ref > 0, "wf[0]（&dyn Fn 聚合）应带子 ref：{fwf}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{wf0_ref}}}"),
    );
    let fwf0 = dap.response(dap.seq);
    assert!(
        fwf0.contains("\"name\":\"data\"") && fwf0.contains("\"name\":\"vtable\""),
        "展开 wf[0] 应显示 data/vtable：{fwf0}"
    );
    let wr_ref = var_ref(&locals, "wr");
    dap.send("variables", &format!("{{\"variablesReference\":{wr_ref}}}"));
    let fwr = dap.response(dap.seq);
    assert!(
        fwr.contains("\"name\":\"0\"") && fwr.contains("&[i64] { ptr: 0x"),
        "展开 wr 应显示 0 为 &[i64]：{fwr}"
    );
    let wr0_ref = var_ref(&fwr, "0");
    assert!(wr0_ref > 0, "wr[0]（&[i64]）应带子 ref：{fwr}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{wr0_ref}}}"),
    );
    let fwr0 = dap.response(dap.seq);
    assert!(
        fwr0.contains("\"name\":\"[1]\"") && fwr0.contains("\"value\":\"2\""),
        "展开 wr[0] 应显示 [1]=2：{fwr0}"
    );
    let wp_ref = var_ref(&locals, "wp");
    dap.send("variables", &format!("{{\"variablesReference\":{wp_ref}}}"));
    let fwp = dap.response(dap.seq);
    assert!(
        fwp.contains("\"name\":\"0\"")
            && fwp.contains("\"value\":\"0x")
            && fwp.contains("\"type\":\"&[i64] *\""),
        "展开 wp 应显示 0 为 &[i64] * 地址：{fwp}"
    );
    let wv_ref = var_ref(&locals, "wv");
    dap.send("variables", &format!("{{\"variablesReference\":{wv_ref}}}"));
    let fwv = dap.response(dap.seq);
    assert!(
        fwv.contains("\"name\":\"0\"") && fwv.contains("Vec<i64> { ptr: 0x"),
        "展开 wv 应显示 0 为 Vec<i64>：{fwv}"
    );
    let wv0_ref = var_ref(&fwv, "0");
    assert!(wv0_ref > 0, "wv[0]（Vec）应带子 ref：{fwv}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{wv0_ref}}}"),
    );
    let fwv0 = dap.response(dap.seq);
    assert!(
        fwv0.contains("\"name\":\"[0]\"") && fwv0.contains("\"value\":\"9\""),
        "展开 wv[0] 应显示 [0]=9：{fwv0}"
    );

    // 运行期：2 + 2 + 6 + 5 + 9 + 9 + 2 + 3 = 38。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":38"),
        "main 应返回 2+2+6+5+9+9+2+3=38：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 277/278 轮：`&dyn Trait` 具体 trait 名显示与形参/局部/`Option`/字段调试：
/// `d: &dyn Op`、`nm: &dyn Named`（第 278 轮起显示具体 trait 名，可区分多个 trait）、
/// `o: Option<&dyn Op>`（`Option<&dyn Op>::Some(&dyn Op { … })`/`o.0`）、结构体 `Holder { cb: &dyn Fn }` 字段
/// （局部拷贝再调用）；子 ref（o→0、hh→cb、nm→data/vtable）；运行期 exit 49（a=4、b=5、c=10、z=30）。
/// 注：`&dyn Trait` 结构体字段/枚举 payload 目前被编译器 trait 查找挡住（E-TYPE-UNKNOWN，待修“交主线”），
/// 本测试用形参/局部/Option 与 `&dyn Fn` 字段覆盖可工作路径。
#[test]
fn dap_dyn_trait_param_and_closure_field() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
trait Op {
    fn run(&self, x: i64) i64
}
trait Named {
    fn name(&self) i64
}
struct Add { k: i64 }
impl Op for Add {
    fn run(&self, x: i64) i64 {
        return x + self.k
    }
}
impl Named for Add {
    fn name(&self) i64 {
        return self.k * 10i64
    }
}
struct Holder {
    cb: &dyn Fn(i64) -> i64,
}
fn work(d: &dyn Op, o: Option<&dyn Op>, hh: Holder, nm: &dyn Named) i64 {
    let a = d.run(1i64)
    let b = match o { Option::Some(y) => y.run(2i64), Option::None => 0i64 }
    let cb = hh.cb
    let c = cb(3i64)
    let z = nm.name()
    return a + b + c + z
}
fn main() i64 {
    let n = 7i64
    let g = |x: i64| -> i64 {
        let r = x + n
        return r
    }
    let h: &dyn Fn(i64) -> i64 = &g as &dyn Fn(i64) -> i64
    let o = Add(3i64)
    let d: &dyn Op = &o as &dyn Op
    let nm: &dyn Named = &o as &dyn Named
    let hh = Holder(h)
    let x = work(d, Option::Some(d), hh, nm)
    return x
}
";
    let bp_line = src_text
        .lines()
        .position(|l| {
            l.trim() == "let b = match o { Option::Some(y) => y.run(2i64), Option::None => 0i64 }"
        })
        .map(|i| i + 1)
        .expect("源码里应有 let b = match o");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-dynparam");
    let src = dir.join("dynparam.man");
    let exe = dir.join("dynparam.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_line} 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_line}")),
        "应停在第 {bp_line} 行：{stopped}"
    );

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let var_ref = |json: &str, name: &str| -> u64 {
        let needle = format!("\"name\":\"{name}\"");
        let i = json
            .find(&needle)
            .unwrap_or_else(|| panic!("找不到变量/字段 {name}：{json}"));
        let rest = &json[i + needle.len()..];
        let j = rest
            .find("\"variablesReference\":")
            .unwrap_or_else(|| panic!("找不到 {name} 的 ref：{json}"));
        let rest2 = &rest[j + "\"variablesReference\":".len()..];
        let end = rest2
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest2.len());
        rest2[..end].parse::<u64>().unwrap()
    };
    let cases: &[(&str, &str, &str)] = &[
        ("a", "4", "i64"),
        ("d", "&dyn Op { data: 0x", "&dyn Op"),
        ("d.data", "0x", "void *"),
        ("d.vtable", "0x", "void *"),
        ("nm", "&dyn Named { data: 0x", "&dyn Named"),
        ("nm.data", "0x", "void *"),
        ("nm.vtable", "0x", "void *"),
        (
            "o",
            "Option<&dyn Op>::Some(&dyn Op { data: 0x",
            "Option<&dyn Op>",
        ),
        ("o.0", "&dyn Op { data: 0x", "&dyn Op"),
        ("o.0.data", "0x", "void *"),
        (
            "hh",
            "Holder { cb: &dyn Fn(i64) -> i64 { data: 0x",
            "Holder",
        ),
        (
            "hh.cb",
            "&dyn Fn(i64) -> i64 { data: 0x",
            "&dyn Fn(i64) -> i64",
        ),
        ("hh.cb.data", "0x", "void *"),
        ("hh.cb.vtable", "0x", "void *"),
    ];
    for (expr, val, ty) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}"))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应得到 {ty}（含 `{val}`）：{r}"
        );
    }
    // d 与 nm 是不同的 trait（vtables 也不同）；`&dyn Op` 与 `&dyn Named` 名字可区分（第 278 轮）。
    let r_d = eval(&mut dap, "d");
    let r_nm = eval(&mut dap, "nm");
    assert!(
        r_d.contains("\"type\":\"&dyn Op\"") && r_nm.contains("\"type\":\"&dyn Named\""),
        "d/nmd 应分别显示 &dyn Op / &dyn Named：{r_d} | {r_nm}"
    );
    // Locals：d/o/hh/nm/a；子 ref：o→0（&dyn Op 聚合，带子 ref）→ data/vtable；hh→cb（&dyn Fn 聚合）→ data/vtable；
    // nm→data/vtable。
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(dap.seq);
    for (name, ty) in [
        ("d", "&dyn Op"),
        ("nm", "&dyn Named"),
        ("o", "Option<&dyn Op>"),
        ("hh", "Holder"),
        ("a", "i64"),
    ] {
        assert!(
            locals.contains(&format!("\"name\":\"{name}\""))
                && locals.contains(&format!("\"type\":\"{ty}\"")),
            "Locals 应含 {name}: {ty}：{locals}"
        );
    }
    let o_ref = var_ref(&locals, "o");
    dap.send("variables", &format!("{{\"variablesReference\":{o_ref}}}"));
    let fo = dap.response(dap.seq);
    assert!(
        fo.contains("\"name\":\"0\"") && fo.contains("&dyn Op { data: 0x"),
        "展开 o 应显示 0 为 &dyn Op：{fo}"
    );
    let o0_ref = var_ref(&fo, "0");
    assert!(o0_ref > 0, "o.0（&dyn Op 聚合）应带子 ref：{fo}");
    dap.send("variables", &format!("{{\"variablesReference\":{o0_ref}}}"));
    let fo0 = dap.response(dap.seq);
    assert!(
        fo0.contains("\"name\":\"data\"") && fo0.contains("\"name\":\"vtable\""),
        "展开 o.0 应显示 data/vtable：{fo0}"
    );
    let hh_ref = var_ref(&locals, "hh");
    dap.send("variables", &format!("{{\"variablesReference\":{hh_ref}}}"));
    let fhh = dap.response(dap.seq);
    assert!(
        fhh.contains("\"name\":\"cb\"") && fhh.contains("&dyn Fn(i64) -> i64 { data: 0x"),
        "展开 hh 应显示 cb 为 &dyn Fn：{fhh}"
    );
    let cb_ref = var_ref(&fhh, "cb");
    assert!(cb_ref > 0, "hh.cb（&dyn Fn 聚合）应带子 ref：{fhh}");
    dap.send("variables", &format!("{{\"variablesReference\":{cb_ref}}}"));
    let fcb = dap.response(dap.seq);
    assert!(
        fcb.contains("\"name\":\"data\"") && fcb.contains("\"name\":\"vtable\""),
        "展开 hh.cb 应显示 data/vtable：{fcb}"
    );
    let nm_ref = var_ref(&locals, "nm");
    dap.send("variables", &format!("{{\"variablesReference\":{nm_ref}}}"));
    let fnm = dap.response(dap.seq);
    assert!(
        fnm.contains("\"name\":\"data\"") && fnm.contains("\"name\":\"vtable\""),
        "展开 nm 应显示 data/vtable：{fnm}"
    );

    // 运行期：a=4（3+1）、b=5（3+2）、c=10（7+3）、z=30（3*10）→ 49。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":49"),
        "main 应返回 4+5+10+30=49：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 281 轮：核对 R13 修复（`&dyn Trait` 结构体字段/枚举 payload + `Vec<&dyn Trait>` 元素方法调用）在 DAP 侧：
/// `Holder { d: &dyn Op, cb: &dyn Fn }` 字段（`hh.d`/`hh.d.data`/`hh.cb`）；
/// `enum W { D(&dyn Op), F(&dyn Fn), O(Option<&dyn Op>) }` payload（`W::D(&dyn Op { … })`/`wd.0`/`wf.0`/`wo.0.0`）；
/// `v: Vec<&dyn Op>` 元素（`Vec<&dyn Op> { elems: [&dyn Op { … }] }`、`v[0].data`、子 ref `[0]`）；
/// 运行期 `hh.d.run(1)`=4、`W::D.run(2)`=5、`W::F(3)`=10、`Option<&dyn Op>` payload run 4=7、`v[0].run(5)`=8、`cb(6)`=13 → exit 47。
#[test]
fn dap_dyn_storage_and_vec_methods() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
trait Op {
    fn run(&self, x: i64) i64
}
struct Add { k: i64 }
impl Op for Add {
    fn run(&self, x: i64) i64 {
        return x + self.k
    }
}
struct Holder {
    d: &dyn Op,
    cb: &dyn Fn(i64) -> i64,
}
enum W {
    D(&dyn Op),
    F(&dyn Fn(i64) -> i64),
    O(Option<&dyn Op>),
    U,
}
fn main() i64 {
    let n = 7i64
    let g = |x: i64| -> i64 {
        let r = x + n
        return r
    }
    let h: &dyn Fn(i64) -> i64 = &g as &dyn Fn(i64) -> i64
    let o = Add(3i64)
    let d: &dyn Op = &o as &dyn Op
    let hh = Holder(d, h)
    let wd = W::D(d)
    let wf = W::F(h)
    let wo = W::O(Option::Some(d))
    let mut v: Vec<&dyn Op> = vec_new()
    vec_push(v, d)
    let cb = hh.cb
    let a = hh.d.run(1i64)
    let b = match wd { W::D(x) => x.run(2i64), _ => 0i64 }
    let c = match wf { W::F(x) => x(3i64), _ => 0i64 }
    let e = match wo { W::O(x) => match x { Option::Some(y) => y.run(4i64), Option::None => 0i64 }, _ => 0i64 }
    let f = v[0].run(5i64)
    let q = cb(6i64)
    return a + b + c + e + f + q
}
";
    let bp_line = src_text
        .lines()
        .position(|l| l.trim() == "return a + b + c + e + f + q")
        .map(|i| i + 1)
        .expect("源码里应有 return a + ...");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-dynstorage");
    let src = dir.join("dynstorage.man");
    let exe = dir.join("dynstorage.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_line} 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_line}")),
        "应停在第 {bp_line} 行：{stopped}"
    );

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let var_ref = |json: &str, name: &str| -> u64 {
        let needle = format!("\"name\":\"{name}\"");
        let i = json
            .find(&needle)
            .unwrap_or_else(|| panic!("找不到变量/字段 {name}：{json}"));
        let rest = &json[i + needle.len()..];
        let j = rest
            .find("\"variablesReference\":")
            .unwrap_or_else(|| panic!("找不到 {name} 的 ref：{json}"));
        let rest2 = &rest[j + "\"variablesReference\":".len()..];
        let end = rest2
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest2.len());
        rest2[..end].parse::<u64>().unwrap()
    };
    let cases: &[(&str, &str, &str)] = &[
        ("a", "4", "i64"),
        ("b", "5", "i64"),
        ("c", "10", "i64"),
        ("e", "7", "i64"),
        ("f", "8", "i64"),
        ("q", "13", "i64"),
        ("hh", "Holder { d: &dyn Op { data: 0x", "Holder"),
        ("hh.d", "&dyn Op { data: 0x", "&dyn Op"),
        ("hh.d.data", "0x", "void *"),
        ("hh.d.vtable", "0x", "void *"),
        (
            "hh.cb",
            "&dyn Fn(i64) -> i64 { data: 0x",
            "&dyn Fn(i64) -> i64",
        ),
        ("wd", "W::D(&dyn Op { data: 0x", "W"),
        ("wd.0", "&dyn Op { data: 0x", "&dyn Op"),
        ("wd.0.data", "0x", "void *"),
        ("wf", "W::F(&dyn Fn(i64) -> i64 { data: 0x", "W"),
        (
            "wf.0",
            "&dyn Fn(i64) -> i64 { data: 0x",
            "&dyn Fn(i64) -> i64",
        ),
        ("wo", "W::O(Option<&dyn Op>::Some(&dyn Op { data: 0x", "W"),
        (
            "wo.0",
            "Option<&dyn Op>::Some(&dyn Op { data: 0x",
            "Option<&dyn Op>",
        ),
        ("wo.0.0", "&dyn Op { data: 0x", "&dyn Op"),
        ("wo.0.0.data", "0x", "void *"),
        ("v", "Vec<&dyn Op> { ptr: 0x", "Vec<&dyn Op>"),
        ("v[0]", "&dyn Op { data: 0x", "&dyn Op"),
        ("v[0].data", "0x", "void *"),
        ("v[0].vtable", "0x", "void *"),
        (
            "cb",
            "&dyn Fn(i64) -> i64 { data: 0x",
            "&dyn Fn(i64) -> i64",
        ),
    ];
    for (expr, val, ty) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}"))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应得到 {ty}（含 `{val}`）：{r}"
        );
    }
    let r_v = eval(&mut dap, "v");
    assert!(
        r_v.contains("elems: [&dyn Op { data: 0x") && r_v.contains("len: 1"),
        "v 应显示 Vec<&dyn Op> 与胖指针元素：{r_v}"
    );
    // Locals：hh/wd/wf/wo/v + 标量；子 ref：hh→d/cb、wd→0、wo→0→0、v→[0]。
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(dap.seq);
    for (name, ty) in [
        ("hh", "Holder"),
        ("wd", "W"),
        ("wf", "W"),
        ("wo", "W"),
        ("v", "Vec<&dyn Op>"),
        ("a", "i64"),
    ] {
        assert!(
            locals.contains(&format!("\"name\":\"{name}\""))
                && locals.contains(&format!("\"type\":\"{ty}\"")),
            "Locals 应含 {name}: {ty}：{locals}"
        );
    }
    let hh_ref = var_ref(&locals, "hh");
    dap.send("variables", &format!("{{\"variablesReference\":{hh_ref}}}"));
    let fhh = dap.response(dap.seq);
    assert!(
        fhh.contains("\"name\":\"d\"")
            && fhh.contains("&dyn Op { data: 0x")
            && fhh.contains("\"name\":\"cb\"")
            && fhh.contains("&dyn Fn(i64) -> i64 { data: 0x"),
        "展开 hh 应显示 d（&dyn Op）与 cb（&dyn Fn）：{fhh}"
    );
    let hh_d_ref = var_ref(&fhh, "d");
    assert!(hh_d_ref > 0, "hh.d（&dyn Op 聚合）应带子 ref：{fhh}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{hh_d_ref}}}"),
    );
    let fhhd = dap.response(dap.seq);
    assert!(
        fhhd.contains("\"name\":\"data\"") && fhhd.contains("\"name\":\"vtable\""),
        "展开 hh.d 应显示 data/vtable：{fhhd}"
    );
    let wd_ref = var_ref(&locals, "wd");
    dap.send("variables", &format!("{{\"variablesReference\":{wd_ref}}}"));
    let fwd = dap.response(dap.seq);
    assert!(
        fwd.contains("\"name\":\"0\"") && fwd.contains("&dyn Op { data: 0x"),
        "展开 wd 应显示 0 为 &dyn Op：{fwd}"
    );
    let wd0_ref = var_ref(&fwd, "0");
    assert!(wd0_ref > 0, "wd.0（&dyn Op 聚合）应带子 ref：{fwd}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{wd0_ref}}}"),
    );
    let fwd0 = dap.response(dap.seq);
    assert!(
        fwd0.contains("\"name\":\"data\"") && fwd0.contains("\"name\":\"vtable\""),
        "展开 wd.0 应显示 data/vtable：{fwd0}"
    );
    let wo_ref = var_ref(&locals, "wo");
    dap.send("variables", &format!("{{\"variablesReference\":{wo_ref}}}"));
    let fwo = dap.response(dap.seq);
    assert!(
        fwo.contains("\"name\":\"0\"") && fwo.contains("Option<&dyn Op>::Some(&dyn Op { data: 0x"),
        "展开 wo 应显示 0 为 Option<&dyn Op>：{fwo}"
    );
    let wo0_ref = var_ref(&fwo, "0");
    assert!(wo0_ref > 0, "wo.0（Option）应带子 ref：{fwo}");
    dap.send(
        "variables",
        &format!("{{\"variablesReference\":{wo0_ref}}}"),
    );
    let fwo0 = dap.response(dap.seq);
    assert!(
        fwo0.contains("\"name\":\"0\"") && fwo0.contains("&dyn Op { data: 0x"),
        "展开 wo.0 应显示 0 为 &dyn Op：{fwo0}"
    );
    let v_ref = var_ref(&locals, "v");
    dap.send("variables", &format!("{{\"variablesReference\":{v_ref}}}"));
    let fv = dap.response(dap.seq);
    assert!(
        fv.contains("\"name\":\"[0]\"") && fv.contains("&dyn Op { data: 0x"),
        "展开 v 应显示 [0] 为 &dyn Op：{fv}"
    );
    let v0_ref = var_ref(&fv, "[0]");
    assert!(v0_ref > 0, "v[0]（&dyn Op 聚合）应带子 ref：{fv}");
    dap.send("variables", &format!("{{\"variablesReference\":{v0_ref}}}"));
    let fv0 = dap.response(dap.seq);
    assert!(
        fv0.contains("\"name\":\"data\"") && fv0.contains("\"name\":\"vtable\""),
        "展开 v[0] 应显示 data/vtable：{fv0}"
    );

    // 运行期：4 + 5 + 10 + 7 + 8 + 13 = 47。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":47"),
        "main 应返回 4+5+10+7+8+13=47：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 282 轮：R14 GAP-03 字段级/部分 move 的 DAP 显示边界（核对，不是新功能）：
/// `Holder { s: String, n: i64 }` 移走 `h.s` 后 `h.n`/`s` 仍可读，DAP 显示 `Holder { s: "hi", n: 7 }`（移走字段按内存显示，
/// **不伪造 `<moved>`**）；`Pair { x, y: String }` 的 Copy 字段 `p.x` 与移走 `p.y`；嵌套 `Outer { inner: Holder, z }`
/// 部分 move（`o.inner.s`/`o.inner.n`/`o.z`）；运行期 `2+7+3+2+2+5+9=30`。
/// 编译器侧边界（本轮实测，R14 覆盖）：`let t = h.s` 二次用 → `E-USE-AFTER-MOVE`；部分后整体 `let h2 = h` →
/// `E-USE-AFTER-MOVE`；B10-R6（GL-04a）起 `drop(h.s)` 允许（自有聚合字段析构；见 drop_frontend）；重初始化 `h.s = string_from("ok")` 与 `h.n` 仍可用 → 通过。
#[test]
fn dap_field_partial_move_display() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Holder {
    s: String,
    n: i64,
}
struct Pair {
    x: i64,
    y: String,
}
struct Outer {
    inner: Holder,
    z: i64,
}
fn main() i64 {
    let h = Holder(string_from(\"hi\"), 7i64)
    let s = h.s
    let n = h.n
    let p = Pair(3i64, string_from(\"yo\"))
    let q = p.x
    let t = p.y
    let o = Outer(Holder(string_from(\"ab\"), 5i64), 9i64)
    let s2 = o.inner.s
    let n2 = o.inner.n
    let z = o.z
    let r = string_len(s) as i64 + n + q + string_len(t) as i64 + string_len(s2) as i64 + n2 + z
    return r
}
";
    let bp_line = src_text
        .lines()
        .position(|l| l.trim() == "return r")
        .map(|i| i + 1)
        .expect("源码里应有 return r");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-fieldmove");
    let src = dir.join("fieldmove.man");
    let exe = dir.join("fieldmove.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_line} 行应该能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_line}")),
        "应停在第 {bp_line} 行：{stopped}"
    );

    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        let seq = dap.seq;
        dap.response(seq)
    };
    let var_ref = |json: &str, name: &str| -> u64 {
        let needle = format!("\"name\":\"{name}\"");
        let i = json
            .find(&needle)
            .unwrap_or_else(|| panic!("找不到变量/字段 {name}：{json}"));
        let rest = &json[i + needle.len()..];
        let j = rest
            .find("\"variablesReference\":")
            .unwrap_or_else(|| panic!("找不到 {name} 的 ref：{json}"));
        let rest2 = &rest[j + "\"variablesReference\":".len()..];
        let end = rest2
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest2.len());
        rest2[..end].parse::<u64>().unwrap()
    };
    // 移走字段仍按内存显示（与目标同值；不伪造 `<moved>`），剩余字段/嵌套字段正常。
    let cases: &[(&str, &str, &str)] = &[
        ("h", "Holder { s: \\\"hi\\\", n: 7 }", "Holder"),
        ("h.s", "\\\"hi\\\"", "String"),
        ("h.n", "7", "i64"),
        ("s", "\\\"hi\\\"", "String"),
        ("n", "7", "i64"),
        ("p", "Pair { x: 3, y: \\\"yo\\\" }", "Pair"),
        ("p.x", "3", "i64"),
        ("p.y", "\\\"yo\\\"", "String"),
        ("q", "3", "i64"),
        ("t", "\\\"yo\\\"", "String"),
        (
            "o",
            "Outer { inner: Holder { s: \\\"ab\\\", n: 5 }, z: 9 }",
            "Outer",
        ),
        ("o.inner", "Holder { s: \\\"ab\\\", n: 5 }", "Holder"),
        ("o.inner.s", "\\\"ab\\\"", "String"),
        ("o.inner.n", "5", "i64"),
        ("z", "9", "i64"),
        ("s2", "\\\"ab\\\"", "String"),
        ("n2", "5", "i64"),
        ("r", "30", "i64"),
    ];
    for (expr, val, ty) in cases {
        let r = eval(&mut dap, expr);
        assert!(
            r.contains("\"success\":true")
                && r.contains(&format!("\"result\":\"{val}\""))
                && r.contains(&format!("\"type\":\"{ty}\"")),
            "{expr} 应得到 {ty} {val}：{r}"
        );
    }
    // Locals + 子 ref（h/p/o）：显示值与 `evaluate` 一致（移走字段仍可见，观察用边界）。
    dap.send("variables", "{\"variablesReference\":2}");
    let locals = dap.response(dap.seq);
    for (name, ty) in [
        ("h", "Holder"),
        ("p", "Pair"),
        ("o", "Outer"),
        ("s", "String"),
        ("t", "String"),
        ("s2", "String"),
        ("r", "i64"),
    ] {
        assert!(
            locals.contains(&format!("\"name\":\"{name}\""))
                && locals.contains(&format!("\"type\":\"{ty}\"")),
            "Locals 应含 {name}: {ty}：{locals}"
        );
    }
    let h_ref = var_ref(&locals, "h");
    dap.send("variables", &format!("{{\"variablesReference\":{h_ref}}}"));
    let fh = dap.response(dap.seq);
    assert!(
        fh.contains("\"name\":\"s\"")
            && fh.contains("\"value\":\"\\\"hi\\\"\"")
            && fh.contains("\"name\":\"n\"")
            && fh.contains("\"value\":\"7\""),
        "展开 h 应显示 s=\"hi\"/n=7（移走字段仍按内存显示）：{fh}"
    );
    let p_ref = var_ref(&locals, "p");
    dap.send("variables", &format!("{{\"variablesReference\":{p_ref}}}"));
    let fp = dap.response(dap.seq);
    assert!(
        fp.contains("\"name\":\"x\"") && fp.contains("\"value\":\"3\""),
        "展开 p 应显示 x=3：{fp}"
    );
    let o_ref = var_ref(&locals, "o");
    dap.send("variables", &format!("{{\"variablesReference\":{o_ref}}}"));
    let fo = dap.response(dap.seq);
    assert!(
        fo.contains("\"name\":\"inner\"") && fo.contains("Holder { s: \\\"ab\\\", n: 5 }"),
        "展开 o 应显示 inner 嵌套结构：{fo}"
    );

    // 运行期：2+7+3+2+2+5+9 = 30（剩余字段/嵌套部分 move 后仍正确）。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":30"),
        "main 应返回 2+7+3+2+2+5+9=30：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 288 轮：DAP Locals 词法块隐藏——出块后不再显示块内局部变量（同名外层变量恢复可见）。
#[test]
fn dap_hides_block_locals_after_block() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let outer = 10i64
    let inner = 100i64
    if outer > 5i64 {
        let inner = 20i64
        let tmp = outer + inner
        let extra = tmp + 1i64
        print(\"in=@{extra}\")
    }
    let after = 30i64
    let result = outer + inner + after
    return result
}
";
    let bp_in = src_text
        .lines()
        .position(|l| l.trim() == "let extra = tmp + 1i64")
        .map(|i| i + 1)
        .expect("源码里应有 let extra");
    let bp_after = src_text
        .lines()
        .position(|l| l.trim() == "let result = outer + inner + after")
        .map(|i| i + 1)
        .expect("源码里应有 let result");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-block");
    let src = dir.join("block.man");
    let exe = dir.join("block.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_in}}},{{\"line\":{bp_after}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_in}/{bp_after} 行应该都能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );

    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_in}")),
        "应先停在块内打印行 {bp_in}：{stopped}"
    );
    // 块内：outer=10、inner（块内遮蔽）=20 可见；extra 尚未声明、after 未声明。
    dap.send("variables", "{\"variablesReference\":2}");
    let in_block = dap.response(dap.seq);
    assert!(
        in_block.contains("\"name\":\"outer\"")
            && in_block.contains("\"name\":\"inner\"")
            && !in_block.contains("\"name\":\"extra\"")
            && !in_block.contains("\"name\":\"after\""),
        "块内 Locals 应含 outer/inner（extra 尚未声明、after 未声明）：{in_block}"
    );
    assert!(
        in_block.contains("\"value\":\"20\""),
        "块内 inner 应为 20：{in_block}"
    );

    // 继续到块后：块内 inner/extra 隐藏，外层 inner=100 恢复可见，after=30 可见。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let stopped2 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped2.contains(&format!("\"line\":{bp_after}")),
        "应停在块后第 {bp_after} 行：{stopped2}"
    );
    dap.send("variables", "{\"variablesReference\":2}");
    let after_block = dap.response(dap.seq);
    assert!(
        after_block.contains("\"name\":\"outer\"")
            && after_block.contains("\"name\":\"after\"")
            && after_block.contains("\"name\":\"inner\""),
        "块后 Locals 应含 outer/after/inner：{after_block}"
    );
    assert!(
        !after_block.contains("\"name\":\"extra\""),
        "出块后块内局部 extra 应隐藏：{after_block}"
    );
    assert!(
        after_block.contains("\"value\":\"100\""),
        "出块后 inner 应回到外层 100：{after_block}"
    );
    // evaluate 同步按词法块过滤：inner=100 可见、extra 不可见。
    dap.send(
        "evaluate",
        "{\"expression\":\"inner\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ein = dap.response(dap.seq);
    assert!(
        ein.contains("\"success\":true") && ein.contains("\"result\":\"100\""),
        "出块后 evaluate inner 应为外层 100：{ein}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"extra\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let eextra = dap.response(dap.seq);
    assert!(
        !eextra.contains("\"success\":true"),
        "出块后 evaluate extra 应失败（不可见）：{eextra}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont2 = dap.response(dap.seq);
    assert!(cont2.contains("\"success\":true"), "continue: {cont2}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":140"),
        "main 应返回 10+100+30=140：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// GL-11e：**声明行同时开块的词法块隐藏**——`if c { let inner = ...` 把局部声明写在块开启行，旧按行
/// 启发式会把 `inner` 记到外层块结束行，出块后仍显示/可 evaluate（实测 out-of-scope 的 99 泄漏）。
/// 现在按声明名在源码行的位置取最内层块：块内 `inner` 可见；出块后 `inner/used` 隐藏、`evaluate inner` 失败；
/// 外层 `outer`/`after` 正常可见。
#[test]
fn dap_hides_same_line_open_block_local_after_block() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let outer = 1i64
    if outer == 1i64 { let inner = 99i64
        let used = inner + 1i64
        print(\"in=@{used}\")
    }
    let after = 2i64
    let sum = outer + after
    return sum
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    // 注意：`print(...)` 行（9）在当前 `-g` 行表里没有独立行（内联/运行时调用归到 line 8），
    // 因此断点设在块内 `let used = inner + 1i64` 行（8）：此时 inner=99 可见、used 尚未声明。
    let bp_in = find("let used = inner + 1i64");
    let bp_after = find("let sum = outer + after");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-sameline-block");
    let src = dir.join("slb.man");
    let exe = dir.join("slb.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_in}}},{{\"line\":{bp_after}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_in}/{bp_after} 行应该都能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );

    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_in}")),
        "应先停在块内第 {bp_in} 行：{stopped}"
    );
    // 块内：inner=99 可见（声明行同时开块不影响块内可见性）；after 尚未声明。
    dap.send("variables", "{\"variablesReference\":2}");
    let in_block = dap.response(dap.seq);
    assert!(
        in_block.contains("\"name\":\"outer\"")
            && in_block.contains("\"name\":\"inner\"")
            && in_block.contains("\"value\":\"99\"")
            && !in_block.contains("\"name\":\"after\""),
        "块内 Locals 应含 outer/inner=99（after 尚未声明）：{in_block}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"inner\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ein = dap.response(dap.seq);
    assert!(
        ein.contains("\"success\":true") && ein.contains("\"result\":\"99\""),
        "块内 evaluate inner 应为 99：{ein}"
    );

    // 继续到出块后：inner/used 必须隐藏、evaluate inner 必须失败（旧代码泄漏 inner=99）；outer/after 可见。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let stopped2 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped2.contains(&format!("\"line\":{bp_after}")),
        "应停在出块后第 {bp_after} 行：{stopped2}"
    );
    dap.send("variables", "{\"variablesReference\":2}");
    let after_block = dap.response(dap.seq);
    assert!(
        after_block.contains("\"name\":\"outer\"")
            && after_block.contains("\"name\":\"after\"")
            && after_block.contains("\"value\":\"2\""),
        "出块后 Locals 应含 outer/after=2：{after_block}"
    );
    assert!(
        !after_block.contains("\"name\":\"inner\"") && !after_block.contains("\"name\":\"used\""),
        "出块后声明行同时开块的 inner/used 应隐藏（旧启发式会泄漏 inner=99）：{after_block}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"inner\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ein_after = dap.response(dap.seq);
    assert!(
        !ein_after.contains("\"success\":true"),
        "出块后 evaluate inner 应失败（不可见；旧代码返回 99）：{ein_after}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"outer + after\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let esum = dap.response(dap.seq);
    assert!(
        esum.contains("\"success\":true") && esum.contains("\"result\":\"3\""),
        "出块后 evaluate outer + after 应为 3：{esum}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont2 = dap.response(dap.seq);
    assert!(cont2.contains("\"success\":true"), "continue2: {cont2}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":3"),
        "main 应返回 1+2=3：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// GL-11e：**Globals scope（ref=3）+ evaluate 全局名（本地遮蔽）**——`-g` CU 级 `DW_TAG_variable`
/// （emit `6d2ac69a4`：`DW_OP_addr` + 类型 DIE）。旧 DAP 只解析函数内变量、无 Globals scope，全局变量
/// 在 DAP 完全不可见。源：`static mut G: i64 = 5`（bump 后 =6）、`static COUNT: u32 = 7`、
/// `static mut P: Pair = Pair(3, 4)`；main 先 `bump()` 再 `let before` → `let G = 100`（同名局部遮蔽全局）
/// → `let after = before + G`。停 `let before` 行：Globals 显示 G=6/COUNT=7/P=Pair{3,4}（P 可展开）；
/// evaluate G=6、G+1=7、P.x=3。停 `let after` 行：evaluate G=100（局部遮蔽全局）、before+G=101；
/// Globals 仍 G=6。exitCode=101。
#[test]
fn dap_globals_scope_variables_and_evaluate() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Pair { x: i64, y: i64 }
static mut G: i64 = 5i64
static COUNT: u32 = 7u32
static mut P: Pair = Pair(3i64, 4i64)
fn bump() {
    unsafe {
        *G = *G + 1i64
    }
}
fn main() i64 {
    bump()
    let before = 1i64
    let G = 100i64
    let after = before + G
    return after & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let bp_before = find("let before = 1i64");
    let bp_after = find("let after = before + G");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-globals");
    let src = dir.join("globals.man");
    let exe = dir.join("globals.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_before}}},{{\"line\":{bp_after}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 {bp_before}/{bp_after} 行应该都能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    // 取 variables 列表中某变量的 variablesReference（`"name":"P"` 后第一个 `variablesReference`）。
    let var_ref = |msg: &str, name: &str| -> u64 {
        let pat = format!("\"name\":\"{name}\"");
        let i = msg
            .find(&pat)
            .unwrap_or_else(|| panic!("响应缺变量 {name}：{msg}"));
        let rest = &msg[i..];
        let vp = "\"variablesReference\":";
        let j = rest
            .find(vp)
            .unwrap_or_else(|| panic!("{name} 缺 variablesReference：{msg}"))
            + vp.len();
        rest[j..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .unwrap_or_else(|_| panic!("解析 {name} 的 variablesReference 失败：{msg}"))
    };
    let eval = |dap: &mut Dap, expr: &str| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":1,\"context\":\"watch\"}}"),
        );
        dap.response(dap.seq)
    };

    // ---- 停 `let before` 行：本地 G 尚未声明/未可见；全局 G 可见。 ----
    let st1 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st1.contains(&format!("\"line\":{bp_before}")),
        "应先停在 {bp_before} 行：{st1}"
    );
    dap.send("scopes", "{\"frameId\":1}");
    let sc = dap.response(dap.seq);
    assert!(
        sc.contains("\"name\":\"Globals\"") && sc.contains("\"variablesReference\":3"),
        "scopes 应含 Globals ref=3：{sc}"
    );
    dap.send("variables", "{\"variablesReference\":3}");
    let globals = dap.response(dap.seq);
    assert!(
        globals.contains("\"success\":true"),
        "variables ref=3（Globals）应 success：{globals}"
    );
    assert_eq!(
        dap_var_value(&globals, "G"),
        "6",
        "Globals G 应为 bump 后的 6：{globals}"
    );
    assert_eq!(
        dap_var_value(&globals, "COUNT"),
        "7",
        "Globals COUNT 应为 7：{globals}"
    );
    assert!(
        globals.contains("\"name\":\"COUNT\"") && globals.contains("\"type\":\"u32\""),
        "Globals COUNT 类型应为 u32：{globals}"
    );
    assert_eq!(
        dap_var_value(&globals, "P"),
        "Pair { x: 3, y: 4 }",
        "Globals P 应显示 Pair 摘要：{globals}"
    );
    let p_ref = var_ref(&globals, "P");
    assert!(p_ref >= 1000, "全局聚合 P 应带子 ref（≥1000）：{globals}");
    dap.send("variables", &format!("{{\"variablesReference\":{p_ref}}}"));
    let p_fields = dap.response(dap.seq);
    assert_eq!(
        dap_var_value(&p_fields, "x"),
        "3",
        "全局聚合 P 展开 x 应为 3：{p_fields}"
    );
    assert_eq!(
        dap_var_value(&p_fields, "y"),
        "4",
        "全局聚合 P 展开 y 应为 4：{p_fields}"
    );
    // GL-11e（ISS-06 ②b）：Globals 带 declarationLocationReference；`locations` → 源文件 + 声明行
    // （G=6/COUNT=7/P=8）；未知 locationReference 明确失败（不返回假位置）。
    let g_decl_ref =
        dap_decl_ref(&globals, "G").expect("Globals G 应有 declarationLocationReference");
    let count_decl_ref =
        dap_decl_ref(&globals, "COUNT").expect("Globals COUNT 应有 declarationLocationReference");
    let p_decl_ref =
        dap_decl_ref(&globals, "P").expect("Globals P 应有 declarationLocationReference");
    for (r, line, name) in [
        (g_decl_ref, find("static mut G: i64 = 5i64"), "G"),
        (count_decl_ref, find("static COUNT: u32 = 7u32"), "COUNT"),
        (
            p_decl_ref,
            find("static mut P: Pair = Pair(3i64, 4i64)"),
            "P",
        ),
    ] {
        dap.send("locations", &format!("{{\"locationReference\":{r}}}"));
        let loc = dap.response(dap.seq);
        assert!(
            loc.contains("\"success\":true") && loc.contains(&format!("\"line\":{line}")),
            "locations {name} 应返回声明行 {line}：{loc}"
        );
        assert!(
            loc.contains(&json_path(&src)),
            "locations {name} 应返回源文件 {src:?}：{loc}"
        );
    }
    dap.send("locations", "{\"locationReference\":9999}");
    let bad_loc = dap.response(dap.seq);
    assert!(
        bad_loc.contains("\"success\":false") && bad_loc.contains("locationReference"),
        "未知 locationReference 应失败：{bad_loc}"
    );
    // evaluate 全局名（此时无同名可见局部）：G=6、G+1=7、COUNT=7、聚合路径 P.x=3。
    for (expr, expect) in [("G", "6"), ("G + 1", "7"), ("COUNT", "7"), ("P.x", "3")] {
        let ev = eval(&mut dap, expr);
        assert!(
            ev.contains("\"success\":true") && ev.contains(&format!("\"result\":\"{expect}\"")),
            "局部未遮蔽时 evaluate {expr} 应为 {expect}：{ev}"
        );
    }

    // ---- 停 `let after` 行：同名局部 G=100 已可见 → 遮蔽全局 G；Globals 仍为 6。 ----
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let st2 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st2.contains(&format!("\"line\":{bp_after}")),
        "应停在 {bp_after} 行：{st2}"
    );
    dap.send("variables", "{\"variablesReference\":3}");
    let globals2 = dap.response(dap.seq);
    assert_eq!(
        dap_var_value(&globals2, "G"),
        "6",
        "局部遮蔽时 Globals 的 G 仍应为全局值 6：{globals2}"
    );
    let ev_g = eval(&mut dap, "G");
    assert!(
        ev_g.contains("\"success\":true") && ev_g.contains("\"result\":\"100\""),
        "同名局部 G 应遮蔽全局：evaluate G 应为 100：{ev_g}"
    );
    // GL-11e（ISS-06 ②b）：`::G` 显式全局限定——同名局部 G=100 仍取全局 6；路径/表达式同样可用。
    for (expr, expect) in [
        ("::G", "6"),
        ("::G + 1", "7"),
        ("::COUNT", "7"),
        ("::P.x", "3"),
    ] {
        let ev = eval(&mut dap, expr);
        assert!(
            ev.contains("\"success\":true") && ev.contains(&format!("\"result\":\"{expect}\"")),
            "evaluate {expr} 应取全局 {expect}（不受同名局部遮蔽）：{ev}"
        );
    }
    let ev_sum = eval(&mut dap, "before + G");
    assert!(
        ev_sum.contains("\"success\":true") && ev_sum.contains("\"result\":\"101\""),
        "evaluate before + G 应为 101（before=1 + 局部 G=100）：{ev_sum}"
    );
    let ev_count = eval(&mut dap, "COUNT");
    assert!(
        ev_count.contains("\"success\":true") && ev_count.contains("\"result\":\"7\""),
        "未被遮蔽的全局 COUNT 仍可求值：{ev_count}"
    );
    let ev_px = eval(&mut dap, "P.x");
    assert!(
        ev_px.contains("\"success\":true") && ev_px.contains("\"result\":\"3\""),
        "全局聚合路径 P.x 仍可求值：{ev_px}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont2 = dap.response(dap.seq);
    assert!(cont2.contains("\"success\":true"), "continue2: {cont2}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":101"),
        "after=before+G=101 → exitCode=101：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 289 轮：运行中 `pause`——读请求线程 + 等待调试事件 20ms 轮询；`pause` →
/// `DebugBreakProcess` → `stopped` reason=`pause`；应答先于事件；停住后重复 `pause` 只应答。
#[test]
fn dap_pause_while_running_stops_with_pause_reason() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let mut i: i64 = 0
    while i >= 0i64 {
        i = i + 1i64
    }
    return i & 255i64
}
";
    let loop_line = src_text
        .lines()
        .position(|l| l.trim() == "i = i + 1i64")
        .map(|i| i + 1)
        .expect("源码里应有 i = i + 1i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-pause");
    let src = dir.join("pause.man");
    let exe = dir.join("pause.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );

    // 没有断点/stopOnEntry：程序已在跑。等它进入 while 循环后发 pause。
    let proc_ev = dap.wait_for("\"event\":\"process\"");
    assert!(
        proc_ev.contains("\"systemProcessId\""),
        "process 事件缺 pid：{proc_ev}"
    );
    std::thread::sleep(std::time::Duration::from_millis(200));
    dap.send("pause", "{\"threadId\":1}");
    let pause = dap.response(4);
    assert!(pause.contains("\"success\":true"), "pause 应答：{pause}");
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"reason\":\"pause\""),
        "运行中 pause 应以 reason=pause 停住：{stopped}"
    );
    assert!(
        stopped.contains(&format!("\"line\":{loop_line}"))
            || stopped.contains(&format!("\"line\":{}", loop_line - 1)),
        "应停在循环行（{loop_line} 或 {}）：{stopped}",
        loop_line - 1
    );

    // 停住后：threads 可用（304 强化：仅 1 个目标线程、id>0、name=thread <id>；不列 DebugBreak 注入辅助线程），
    // evaluate i 读到正在累加的值（>= 0）。
    dap.send("threads", "{}");
    let th = dap.response(dap.seq);
    assert!(
        th.contains("\"success\":true") && th.contains("\"threads\":[{"),
        "pause 停住后 threads 应可用且仅 1 个目标线程：{th}"
    );
    assert!(
        th.matches("\"name\":\"thread ").count() == 1,
        "threads 应只列 1 个目标线程（不列 DebugBreak 注入辅助线程）：{th}"
    );
    let tid: u64 = th
        .split("\"id\":")
        .nth(1)
        .and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    assert!(
        tid > 0 && th.contains(&format!("\"name\":\"thread {tid}\"")),
        "threads 条目的 id/name 应匹配（id={tid}）：{th}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"i\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ei = dap.response(dap.seq);
    assert!(
        ei.contains("\"success\":true") && ei.contains("\"result\":\""),
        "pause 停住后 evaluate i 应成功：{ei}"
    );

    // 停住后再发 pause：只应答成功（不注入额外断点、不再产生 stopped）。
    dap.send("pause", "{\"threadId\":1}");
    let pause2 = dap.response(dap.seq);
    assert!(
        pause2.contains("\"success\":true"),
        "停住后再次 pause：{pause2}"
    );

    // terminate：应答成功并结束会话（kill 目标）；不等待 exited。
    dap.send("terminate", "{}");
    let term = dap.response(dap.seq);
    assert!(term.contains("\"success\":true"), "terminate：{term}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 291 轮：pause 之后 `next`（放行冻结线程 + 主线程单步）、`continue`、再次 pause、terminate。
#[test]
fn dap_pause_then_next_continue_and_repause() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let mut i: i64 = 0
    while i >= 0i64 {
        i = i + 1i64
    }
    return i & 255i64
}
";
    let loop_line = src_text
        .lines()
        .position(|l| l.trim() == "i = i + 1i64")
        .map(|i| i + 1)
        .expect("源码里应有 i = i + 1i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-pause2");
    let src = dir.join("pause2.man");
    let exe = dir.join("pause2.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let _ = dap.wait_for("\"event\":\"process\"");

    // 1) 运行中 pause → reason=pause。
    std::thread::sleep(std::time::Duration::from_millis(200));
    dap.send("pause", "{\"threadId\":1}");
    let p1 = dap.response(4);
    assert!(p1.contains("\"success\":true"), "pause: {p1}");
    let s1 = dap.wait_for("\"event\":\"stopped\"");
    assert!(s1.contains("\"reason\":\"pause\""), "1st stop: {s1}");

    // 2) pause 后 next：主线程单步到行变化（reason=step，循环行 7/8）。
    dap.send("next", "{\"threadId\":1}");
    let n1 = dap.response(dap.seq);
    assert!(n1.contains("\"success\":true"), "next: {n1}");
    let s2 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        s2.contains("\"reason\":\"step\""),
        "pause 后 next 应 reason=step：{s2}"
    );
    assert!(
        s2.contains(&format!("\"line\":{loop_line}"))
            || s2.contains(&format!("\"line\":{}", loop_line - 1)),
        "next 应停在循环行（{loop_line}/{}）：{s2}",
        loop_line - 1
    );

    // 3) continue → 再 pause（第二个 pause 周期；辅助线程/冻结线程状态正常）。
    dap.send("continue", "{\"threadId\":1}");
    let c1 = dap.response(dap.seq);
    assert!(c1.contains("\"success\":true"), "continue: {c1}");
    std::thread::sleep(std::time::Duration::from_millis(200));
    dap.send("pause", "{\"threadId\":1}");
    let p2 = dap.response(dap.seq);
    assert!(p2.contains("\"success\":true"), "repause: {p2}");
    let s3 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        s3.contains("\"reason\":\"pause\""),
        "repause 应 reason=pause：{s3}"
    );
    dap.send("terminate", "{}");
    let term = dap.response(dap.seq);
    assert!(term.contains("\"success\":true"), "terminate: {term}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 291 轮：`next` 跨越调用（临时断点在返回地址）期间 pause——停在被调函数内（主线程）。
#[test]
fn dap_pause_during_next_call_stops_in_callee() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn slow() i64 {
    let mut i: i64 = 0
    while i >= 0i64 {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = slow()
    return r & 255i64
}
";
    let bp_line = src_text
        .lines()
        .position(|l| l.trim() == "let r = slow()")
        .map(|i| i + 1)
        .expect("源码里应有 let r = slow()");
    let slow_loop = src_text
        .lines()
        .position(|l| l.trim() == "i = i + 1i64")
        .map(|i| i + 1)
        .expect("源码里应有 slow 循环体");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-pause3");
    let src = dir.join("pause3.man");
    let exe = dir.join("pause3.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{bp_line}")),
        "应停在 {bp_line}：{st}"
    );

    // next：跳过 slow() 调用（临时断点在返回地址），slow 内是永续循环。
    dap.send("next", "{\"threadId\":1}");
    let nresp = dap.response(dap.seq);
    assert!(nresp.contains("\"success\":true"), "next: {nresp}");
    std::thread::sleep(std::time::Duration::from_millis(250));
    dap.send("pause", "{\"threadId\":1}");
    let presp = dap.response(dap.seq);
    assert!(presp.contains("\"success\":true"), "pause: {presp}");
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"reason\":\"pause\""),
        "next 期间 pause 应 reason=pause：{stopped}"
    );
    assert!(
        stopped.contains(&format!("\"line\":{slow_loop}"))
            || stopped.contains(&format!("\"line\":{}", slow_loop - 1)),
        "应停在被调函数 slow 的循环行（{slow_loop}/{}）：{stopped}",
        slow_loop - 1
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"i\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ei = dap.response(dap.seq);
    assert!(
        ei.contains("\"success\":true") && ei.contains("\"result\":\""),
        "停在 slow 内应能 evaluate i：{ei}"
    );
    dap.send("terminate", "{}");
    let term = dap.response(dap.seq);
    assert!(term.contains("\"success\":true"), "terminate: {term}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 291 轮：已停在断点时发 pause 只应答成功，不注入断点——随后 continue 直接跑到退出。
#[test]
fn dap_pause_at_breakpoint_does_not_inject_break() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let a = 1i64
    let b = a + 2i64
    return b
}
";
    let bp_line = src_text
        .lines()
        .position(|l| l.trim() == "let b = a + 2i64")
        .map(|i| i + 1)
        .expect("源码里应有 let b");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-pause4");
    let src = dir.join("pause4.man");
    let exe = dir.join("pause4.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{bp_line}")),
        "应停在 {bp_line}：{st}"
    );

    // 已停住时 pause：只应答，不注入断点。
    dap.send("pause", "{\"threadId\":1}");
    let pr = dap.response(dap.seq);
    assert!(pr.contains("\"success\":true"), "pause at bp: {pr}");
    // continue 后应直接 exited（不得再出现 stopped reason=pause）。
    dap.send("continue", "{\"threadId\":1}");
    let cr = dap.response(dap.seq);
    assert!(cr.contains("\"success\":true"), "continue: {cr}");
    let mut saw_stopped = false;
    let mut exited = String::new();
    for _ in 0..20 {
        let m = dap.recv();
        if m.contains("\"event\":\"stopped\"") {
            saw_stopped = true;
        }
        if m.contains("\"event\":\"exited\"") {
            exited = m;
            break;
        }
    }
    assert!(
        !saw_stopped,
        "停住时的 pause 不应在 continue 后注入 pause 停点（saw_stopped）"
    );
    assert!(
        exited.contains("\"exitCode\":3"),
        "应直接退出 exitCode=3：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 291 轮（回归）：断点正好落在 `call` 行时 `next` 必须跳过被调函数——此前统一打开的
/// TF 未关闭，单步会进入被调函数首行（`fn` 行）就按 step 停住（next 退化成 stepIn）。
#[test]
fn dap_next_at_breakpoint_on_call_skips_callee() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn seven() i64 {
    return 7i64
}
fn main() i64 {
    let a = 1i64
    let r = seven()
    return r + a
}
";
    let bp_line = src_text
        .lines()
        .position(|l| l.trim() == "let r = seven()")
        .map(|i| i + 1)
        .expect("源码里应有 let r = seven()");
    let after_line = bp_line + 1;
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-nextcall-bp");
    let src = dir.join("nextcall_bp.man");
    let exe = dir.join("nextcall_bp.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{bp_line}")),
        "应停在 {bp_line}：{st}"
    );

    // next 应跳过 seven()，停在下一源码行（不是 seven 的 `fn` 行/函数体内）。
    dap.send("next", "{\"threadId\":1}");
    let nresp = dap.response(dap.seq);
    assert!(nresp.contains("\"success\":true"), "next: {nresp}");
    let st2 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st2.contains("\"reason\":\"step\""),
        "next 应 reason=step：{st2}"
    );
    assert!(
        st2.contains(&format!("\"line\":{after_line}")),
        "next 应停在调用后的下一行 {after_line}（不得进入 callee）：{st2}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"r\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let er = dap.response(dap.seq);
    assert!(
        er.contains("\"success\":true") && er.contains("\"result\":\"7\""),
        "r 应为 7：{er}"
    );
    dap.send("continue", "{\"threadId\":1}");
    let cr = dap.response(dap.seq);
    assert!(cr.contains("\"success\":true"), "continue: {cr}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":8"),
        "main 应返回 7+1=8：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 292 轮：多帧栈回溯（PE `.pdata`/`.xdata` 展开；top→callers，仅 Man 函数帧）+
/// 调用者帧 Locals / evaluate（`DW_OP_reg7 RSP` 帧基；scopes frameId / ref=100+N）。
#[test]
fn dap_stack_trace_frames_and_caller_locals() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Pair {
    x: i64,
    y: i64,
}
fn inner(x: i64) i64 {
    let y = x + 1i64
    return y
}
fn outer(a: i64) i64 {
    let p = Pair(a, a * 2i64)
    let pp: *const Pair = (&p) as *const Pair
    let b = a * 2i64
    let r = inner(b)
    let k = pp as usize
    return r + (k as i64) * 0i64
}
fn main() i64 {
    let v = 5i64
    let out = outer(v)
    return out & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let y_line = find("let y = x + 1i64");
    let outer_call = find("let r = inner(b)");
    let main_call = find("let out = outer(v)");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-frames");
    let src = dir.join("frames.man");
    let exe = dir.join("frames.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{y_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{y_line}")),
        "应停在 inner 的 {y_line}：{st}"
    );

    // 1) stackTrace：l.inner ← l.outer ← main（CRT 帧不含）；行号=调用点/当前行。
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":3"),
        "应有 3 帧（inner/outer/main）：{stack}"
    );
    assert!(
        stack.contains("\"name\":\"l.inner\"")
            && stack.contains("\"name\":\"l.outer\"")
            && stack.contains("\"name\":\"main\""),
        "帧名不对：{stack}"
    );
    assert!(
        stack.contains(&format!("\"line\":{y_line}"))
            && stack.contains(&format!("\"line\":{outer_call}"))
            && stack.contains(&format!("\"line\":{main_call}")),
        "帧行号应为 {y_line}/{outer_call}/{main_call}：{stack}"
    );

    // 2) scopes：帧 1 → Locals ref=2 + Registers ref=1；帧 2/3 → Locals ref=102/103；
    //    越界 frameId → 报错（301 起；此前静默空）。
    dap.send("scopes", "{\"frameId\":1}");
    let sc1 = dap.response(dap.seq);
    assert!(
        sc1.contains("\"variablesReference\":2")
            && sc1.contains("\"variablesReference\":1")
            && sc1.contains("\"Registers\""),
        "帧 1 scopes：{sc1}"
    );
    dap.send("scopes", "{\"frameId\":2}");
    let sc2 = dap.response(dap.seq);
    assert!(
        sc2.contains("\"variablesReference\":102")
            && sc2.contains("\"variablesReference\":202")
            && sc2.contains("\"Registers\""),
        "帧 2 scopes 应为 Locals ref=102 + Registers ref=202：{sc2}"
    );
    dap.send("scopes", "{\"frameId\":3}");
    let sc3 = dap.response(dap.seq);
    assert!(
        sc3.contains("\"variablesReference\":103") && sc3.contains("\"variablesReference\":203"),
        "帧 3 scopes 应为 Locals ref=103 + Registers ref=203：{sc3}"
    );
    // 第 301 轮：frameId 越界明确报错（与 295 evaluate 一致；不再静默空）。
    dap.send("scopes", "{\"frameId\":9}");
    let sc9 = dap.response(dap.seq);
    assert!(
        sc9.contains("\"success\":false")
            && sc9.contains("越界")
            && (sc9.contains("3 帧") || sc9.contains("只有 3")),
        "越界 frameId 应明确报错并给出帧数 3：{sc9}"
    );

    // 3) Locals：帧 1 x=10（y 尚未可见）；帧 2 a=5,b=10,p（聚合 ref=1000）；帧 3 v=5。
    dap.send("variables", "{\"variablesReference\":2}");
    let v1 = dap.response(dap.seq);
    assert!(
        v1.contains("\"name\":\"x\"") && v1.contains("\"value\":\"10\""),
        "帧 1 Locals：{v1}"
    );
    assert!(!v1.contains("\"name\":\"y\""), "帧 1 的 y 尚未可见：{v1}");
    dap.send("variables", "{\"variablesReference\":102}");
    let v2 = dap.response(dap.seq);
    assert!(
        v2.contains("\"name\":\"a\"") && v2.contains("\"value\":\"5\""),
        "帧 2 Locals a：{v2}"
    );
    assert!(
        v2.contains("\"name\":\"b\"") && v2.contains("\"value\":\"10\""),
        "帧 2 Locals b：{v2}"
    );
    assert!(
        v2.contains("\"name\":\"p\"") && v2.contains("\"variablesReference\":1000"),
        "帧 2 Locals p 应带聚合 ref=1000：{v2}"
    );
    dap.send("variables", "{\"variablesReference\":1000}");
    let vp = dap.response(dap.seq);
    assert!(
        vp.contains("\"name\":\"x\"")
            && vp.contains("\"name\":\"y\"")
            && vp.contains("\"value\":\"5\"")
            && vp.contains("\"value\":\"10\""),
        "帧 2 聚合 p 字段应为 x=5,y=10：{vp}"
    );
    dap.send("variables", "{\"variablesReference\":103}");
    let v3 = dap.response(dap.seq);
    assert!(
        v3.contains("\"name\":\"v\"") && v3.contains("\"value\":\"5\""),
        "帧 3 Locals v：{v3}"
    );

    // GL-11e 切片 2：调用者帧 Registers（ref=200+N）——非 volatile 为恢复值（0x…）；volatile 标「不可用」。
    dap.send("variables", "{\"variablesReference\":202}");
    let reg2 = dap.response(dap.seq);
    for name in [
        "rip", "rsp", "rbp", "rbx", "rsi", "rdi", "r12", "r13", "r14", "r15",
    ] {
        let val = dap_var_value(&reg2, name);
        assert!(
            val.starts_with("0x") && val.len() == 18,
            "帧 2 Registers 的 {name} 应为 0x…/16 位恢复值（实际 {val}）：{reg2}"
        );
    }
    for name in ["rax", "rcx", "rdx", "r8", "r9", "r10", "r11"] {
        assert_eq!(
            dap_var_value(&reg2, name),
            "不可用（调用者帧 volatile 寄存器未恢复）",
            "帧 2 volatile 寄存器 {name} 应标不可用：{reg2}"
        );
    }
    dap.send("variables", "{\"variablesReference\":203}");
    let reg3 = dap.response(dap.seq);
    assert!(
        dap_var_value(&reg3, "rip").starts_with("0x")
            && dap_var_value(&reg3, "rbp").starts_with("0x"),
        "帧 3 Registers rip/rbp 应为 0x…：{reg3}"
    );
    dap.send("variables", "{\"variablesReference\":1}");
    let reg1 = dap.response(dap.seq);
    let hex_reg = |msg: &str, name: &str| -> u64 {
        u64::from_str_radix(dap_var_value(msg, name).trim_start_matches("0x"), 16)
            .unwrap_or_else(|_| panic!("寄存器 {name} 应为 16 位十六进制：{msg}"))
    };
    // 调用者帧 RSP 逐层升高（栈向下增长）；当前 Man 函数都是 RSP 帧，RBP 为传播值（不在此断言值差异）。
    let (rsp1, rsp2, rsp3) = (
        hex_reg(&reg1, "rsp"),
        hex_reg(&reg2, "rsp"),
        hex_reg(&reg3, "rsp"),
    );
    assert_ne!(
        dap_var_value(&reg1, "rip"),
        dap_var_value(&reg2, "rip"),
        "帧 2 RIP 应为调用点（≠ 当前帧 RIP）：{reg1} / {reg2}"
    );
    assert_ne!(
        dap_var_value(&reg2, "rip"),
        dap_var_value(&reg3, "rip"),
        "帧 2/3 RIP 应分别为各自调用点：{reg2} / {reg3}"
    );
    assert!(
        rsp1 < rsp2 && rsp2 < rsp3,
        "调用者帧 RSP 应逐层升高：帧1={rsp1:#x} 帧2={rsp2:#x} 帧3={rsp3:#x}"
    );

    // 第 301 轮：调用者帧 Locals ref=100+N 越界、无效 ref=100 明确报错（不再静默空）。
    for bad_ref in [100u64, 104, 109] {
        dap.send(
            "variables",
            &format!("{{\"variablesReference\":{bad_ref}}}"),
        );
        let bad = dap.response(dap.seq);
        assert!(
            bad.contains("\"success\":false")
                && bad.contains("越界")
                && (bad.contains("3 帧") || bad.contains("只有 3")),
            "variables ref={bad_ref} 越界应明确报错并给出帧数 3：{bad}"
        );
    }

    // 4) evaluate：按 frameId 取对应帧局部（含表达式与聚合路径）。
    let ev = |dap: &mut Dap, expr: &str, frame: u32| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":{frame},\"context\":\"watch\"}}"),
        );
        dap.response(dap.seq)
    };
    let e1 = ev(&mut dap, "x", 1);
    assert!(
        e1.contains("\"success\":true") && e1.contains("\"result\":\"10\""),
        "帧 1 evaluate x：{e1}"
    );
    let e2a = ev(&mut dap, "a", 2);
    assert!(
        e2a.contains("\"success\":true") && e2a.contains("\"result\":\"5\""),
        "帧 2 evaluate a：{e2a}"
    );
    let e2sum = ev(&mut dap, "a + b", 2);
    assert!(
        e2sum.contains("\"success\":true") && e2sum.contains("\"result\":\"15\""),
        "帧 2 evaluate a + b：{e2sum}"
    );
    let e2p = ev(&mut dap, "p.x", 2);
    assert!(
        e2p.contains("\"success\":true") && e2p.contains("\"result\":\"5\""),
        "帧 2 evaluate p.x：{e2p}"
    );
    let e3 = ev(&mut dap, "v + 1", 3);
    assert!(
        e3.contains("\"success\":true") && e3.contains("\"result\":\"6\""),
        "帧 3 evaluate v + 1：{e3}"
    );

    // GL-11e 切片 2：调用者帧 `$reg`——非 volatile 可用（不返回当前帧值）；volatile 明确报错。
    let hex_result = |s: &str| -> String {
        let pat = "\"result\":\"0x";
        let i = s
            .find(pat)
            .unwrap_or_else(|| panic!("evaluate 结果应为 0x…：{s}"))
            + pat.len();
        s[i..]
            .chars()
            .take_while(|c| c.is_ascii_hexdigit())
            .collect()
    };
    let rip1 = ev(&mut dap, "$rip", 1);
    let rip2 = ev(&mut dap, "$rip", 2);
    let rip3 = ev(&mut dap, "$rip", 3);
    for (frame, r) in [(1u32, &rip1), (2, &rip2), (3, &rip3)] {
        assert!(
            r.contains("\"success\":true") && r.contains("\"result\":\"0x"),
            "帧 {frame} $rip 应成功且为 0x…：{r}"
        );
    }
    assert_ne!(
        hex_result(&rip1),
        hex_result(&rip2),
        "帧 2 $rip 不得等于当前帧 $rip（不得静默给当前帧寄存器）：{rip1} / {rip2}"
    );
    assert_ne!(
        hex_result(&rip2),
        hex_result(&rip3),
        "帧 2/3 $rip 应分别为各自调用点：{rip2} / {rip3}"
    );
    let rbx2 = ev(&mut dap, "$rbx", 2);
    assert!(
        rbx2.contains("\"success\":true") && rbx2.contains("\"result\":\"0x"),
        "帧 2 $rbx 应可用（非 volatile 恢复）：{rbx2}"
    );
    let rbp2 = ev(&mut dap, "$rbp", 2);
    let rbp3 = ev(&mut dap, "$rbp", 3);
    assert!(
        rbp2.contains("\"success\":true")
            && rbp3.contains("\"success\":true")
            && rbp2.contains("\"result\":\"0x")
            && rbp3.contains("\"result\":\"0x"),
        "帧 2/3 $rbp 应可用（调用者帧非 volatile 寄存器）：{rbp2} / {rbp3}"
    );
    let rsp1v = ev(&mut dap, "$rsp", 1);
    let rsp2v = ev(&mut dap, "$rsp", 2);
    let rsp3v = ev(&mut dap, "$rsp", 3);
    let as_hex = |s: &str| -> u64 {
        u64::from_str_radix(&hex_result(s), 16)
            .unwrap_or_else(|_| panic!("$rsp 结果应为十六进制：{s}"))
    };
    assert!(
        as_hex(&rsp1v) < as_hex(&rsp2v) && as_hex(&rsp2v) < as_hex(&rsp3v),
        "调用者帧 $rsp 应逐层升高：{rsp1v} / {rsp2v} / {rsp3v}"
    );
    for reg in ["$rax", "$rcx", "$rdx", "$r8", "$r9", "$r10", "$r11"] {
        let r = ev(&mut dap, reg, 2);
        assert!(
            r.contains("\"success\":false"),
            "帧 2 {reg} 应失败（volatile 不可随调用栈恢复）：{r}"
        );
        assert!(
            r.contains("volatile") && r.contains("不随调用栈恢复") && r.contains("调用者帧"),
            "帧 2 {reg} 错误应解释 volatile 不随调用栈恢复：{r}"
        );
        assert!(
            !r.contains("\"result\":\"0x"),
            "帧 2 {reg} 不得返回当前帧寄存器值：{r}"
        );
    }

    // continue：inner 返回 11、outer 返回 11、main 返回 11 → exitCode=11。
    dap.send("continue", "{\"threadId\":1}");
    let cr = dap.response(dap.seq);
    assert!(cr.contains("\"success\":true"), "continue: {cr}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":11"),
        "应正常退出 exitCode=11：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 292 轮：递归调用链的多帧展开（rec(0) ← rec(1) ← rec(2) ← rec(3) ← main）+ 各帧 Locals。
#[test]
fn dap_stack_trace_recursive_frames() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn rec(n: i64) i64 {
    if n == 0i64 {
        return 0i64
    }
    return n + rec(n - 1i64)
}
fn main() i64 {
    let r = rec(3i64)
    return r & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let base_line = find("return 0i64");
    let rec_call = find("return n + rec(n - 1i64)");
    let main_call = find("let r = rec(3i64)");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-rec");
    let src = dir.join("rec.man");
    let exe = dir.join("rec.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{base_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{base_line}")),
        "应停在 n==0 的 {base_line}：{st}"
    );

    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":5"),
        "应有 5 帧（rec(0..3) + main）：{stack}"
    );
    assert_eq!(
        stack.matches("\"name\":\"l.rec\"").count(),
        4,
        "应有 4 个 l.rec 帧：{stack}"
    );
    assert!(stack.contains("\"name\":\"main\""), "应有 main 帧：{stack}");
    assert!(
        stack.contains(&format!("\"line\":{base_line}"))
            && stack.contains(&format!("\"line\":{rec_call}"))
            && stack.contains(&format!("\"line\":{main_call}")),
        "帧行号应为 base={base_line}/rec_call={rec_call}/main_call={main_call}：{stack}"
    );

    // 各调用者帧的 n：帧 2→1，帧 3→2，帧 4→3；main 帧（5）的 r 尚未可见（Locals 空）。
    for (frame, expect) in [(2, "1"), (3, "2"), (4, "3")] {
        dap.send("scopes", &format!("{{\"frameId\":{frame}}}"));
        let sc = dap.response(dap.seq);
        let ref_str = format!("\"variablesReference\":{}", 100 + frame);
        assert!(sc.contains(&ref_str), "帧 {frame} scopes：{sc}");
        dap.send(
            "variables",
            &format!("{{\"variablesReference\":{}}}", 100 + frame),
        );
        let vs = dap.response(dap.seq);
        assert!(
            vs.contains("\"name\":\"n\"") && vs.contains(&format!("\"value\":\"{expect}\"")),
            "帧 {frame} 的 n 应为 {expect}：{vs}"
        );
    }
    dap.send("scopes", "{\"frameId\":5}");
    let sc5 = dap.response(dap.seq);
    assert!(
        sc5.contains("\"variablesReference\":105"),
        "帧 5 scopes：{sc5}"
    );
    dap.send("variables", "{\"variablesReference\":105}");
    let v5 = dap.response(dap.seq);
    assert!(
        v5.contains("\"variables\":[]"),
        "main 帧（5）的 r 尚未可见，应为空 Locals：{v5}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"n\",\"frameId\":4,\"context\":\"watch\"}",
    );
    let e4 = dap.response(dap.seq);
    assert!(
        e4.contains("\"success\":true") && e4.contains("\"result\":\"3\""),
        "帧 4 evaluate n：{e4}"
    );

    // continue：rec 返回 0+1+2+3=6 → exitCode=6。
    dap.send("continue", "{\"threadId\":1}");
    let cr = dap.response(dap.seq);
    assert!(cr.contains("\"success\":true"), "continue: {cr}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":6"),
        "应正常退出 exitCode=6：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 293 轮：`stepOut` 用 PE 展开求返回地址——断点停在 inner 时 `stepOut` 回到 outer 调用行，
/// 再 `stepOut` 回到 main 调用行（outer 取址大局部 → RBP 帧）；不再跑完整个程序。
#[test]
fn dap_step_out_returns_to_caller() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Pair {
    x: i64,
    y: i64,
}
fn inner(x: i64) i64 {
    let y = x + 1i64
    return y
}
fn outer(a: i64) i64 {
    let p = Pair(a, a * 2i64)
    let pp: *const Pair = (&p) as *const Pair
    let b = a * 2i64
    let r = inner(b)
    let k = pp as usize
    return r + (k as i64) * 0i64
}
fn main() i64 {
    let v = 5i64
    let out = outer(v)
    return out & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let bp_line = find("let y = x + 1i64");
    let outer_call = find("let r = inner(b)");
    let main_call = find("let out = outer(v)");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-stepout");
    let src = dir.join("stepout.man");
    let exe = dir.join("stepout.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{bp_line}")),
        "应停在 inner 的 {bp_line}：{st}"
    );

    // 1) stepOut：inner → outer 调用行（reason=step）。
    dap.send("stepOut", "{\"threadId\":1}");
    let so1 = dap.response(dap.seq);
    assert!(so1.contains("\"success\":true"), "stepOut 1: {so1}");
    let s2 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        s2.contains("\"reason\":\"step\""),
        "stepOut 1 应 reason=step：{s2}"
    );
    assert!(
        s2.contains(&format!("\"line\":{outer_call}")),
        "stepOut 1 应停在 outer 调用行 {outer_call}：{s2}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack2 = dap.response(dap.seq);
    assert!(
        stack2.contains("\"totalFrames\":2")
            && stack2.contains("\"name\":\"l.outer\"")
            && stack2.contains("\"name\":\"main\""),
        "stepOut 1 后应 2 帧（outer/main）：{stack2}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"a\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ea = dap.response(dap.seq);
    assert!(
        ea.contains("\"success\":true") && ea.contains("\"result\":\"5\""),
        "outer 帧 evaluate a 应为 5：{ea}"
    );

    // 2) 再次 stepOut：outer（RBP 帧）→ main 调用行。
    dap.send("stepOut", "{\"threadId\":1}");
    let so2 = dap.response(dap.seq);
    assert!(so2.contains("\"success\":true"), "stepOut 2: {so2}");
    let s3 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        s3.contains("\"reason\":\"step\""),
        "stepOut 2 应 reason=step：{s3}"
    );
    assert!(
        s3.contains(&format!("\"line\":{main_call}")),
        "stepOut 2 应停在 main 调用行 {main_call}：{s3}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack3 = dap.response(dap.seq);
    assert!(
        stack3.contains("\"totalFrames\":1")
            && stack3.contains("\"name\":\"main\"")
            && stack3.contains(&format!("\"line\":{main_call}")),
        "stepOut 2 后应 1 帧（main）：{stack3}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"v\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ev = dap.response(dap.seq);
    assert!(
        ev.contains("\"success\":true") && ev.contains("\"result\":\"5\""),
        "main 帧 evaluate v 应为 5：{ev}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cr = dap.response(dap.seq);
    assert!(cr.contains("\"success\":true"), "continue: {cr}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":11"),
        "应正常退出 exitCode=11：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 293 轮：顶层 main 的 `stepOut`（无 Man 调用者）直接跑到退出；期间 `pause` 停在被调函数
/// （slow 永续循环）——验证 stepOut 运行中 pause（临时断点/无临时断点两种路径）。
#[test]
fn dap_pause_during_step_out_stops_in_callee() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn slow() i64 {
    let mut i: i64 = 0
    while i >= 0i64 {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = slow()
    return r & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let main_call = find("let r = slow()");
    let slow_loop = find("i = i + 1i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-stepout-p");
    let src = dir.join("stepoutp.man");
    let exe = dir.join("stepoutp.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{main_call}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{main_call}")),
        "应停在 main 的 {main_call}：{st}"
    );

    // 顶层 main 的 stepOut：无 Man 调用者 → 直接跑；slow 永续循环；随后 pause 停在 slow。
    dap.send("stepOut", "{\"threadId\":1}");
    let so = dap.response(dap.seq);
    assert!(so.contains("\"success\":true"), "stepOut: {so}");
    std::thread::sleep(std::time::Duration::from_millis(250));
    dap.send("pause", "{\"threadId\":1}");
    let pr = dap.response(dap.seq);
    assert!(pr.contains("\"success\":true"), "pause: {pr}");
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"reason\":\"pause\""),
        "stepOut 运行中 pause 应 reason=pause：{stopped}"
    );
    assert!(
        stopped.contains(&format!("\"line\":{slow_loop}"))
            || stopped.contains(&format!("\"line\":{}", slow_loop - 1)),
        "应停在 slow 循环行（{slow_loop}/{}）：{stopped}",
        slow_loop - 1
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":2")
            && stack.contains("\"name\":\"l.slow\"")
            && stack.contains("\"name\":\"main\"")
            && stack.contains(&format!("\"line\":{main_call}")),
        "pause 在 slow 内应 2 帧（slow←main）：{stack}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"i\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ei = dap.response(dap.seq);
    assert!(
        ei.contains("\"success\":true") && ei.contains("\"result\":\""),
        "slow 帧 evaluate i 应成功：{ei}"
    );
    dap.send("terminate", "{}");
    let term = dap.response(dap.seq);
    assert!(term.contains("\"success\":true"), "terminate: {term}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 295 轮：`evaluate` 的 frameId 语义——越界报错；调用者帧（frameId>1）的 `$reg` 明确报错
/// （不再静默给当前停点线程寄存器）；调用者帧的普通局部/表达式仍可用。
#[test]
fn dap_evaluate_frame_scope_errors() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn inner(x: i64) i64 {
    let y = x + 1i64
    return y
}
fn outer(a: i64) i64 {
    let b = a * 2i64
    let r = inner(b)
    return r
}
fn main() i64 {
    let v = 5i64
    let out = outer(v)
    return out & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let bp_line = find("let y = x + 1i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-framescope");
    let src = dir.join("framescope.man");
    let exe = dir.join("framescope.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{bp_line}")),
        "应停在 {bp_line}：{st}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":3"),
        "应有 3 帧（inner/outer/main）：{stack}"
    );

    let ev = |dap: &mut Dap, expr: &str, frame: u32| -> String {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":{frame},\"context\":\"watch\"}}"),
        );
        dap.response(dap.seq)
    };

    // 帧 1 的 $reg 仍可用（顶层按 Registers 面板格式 0x…）。
    let r1 = ev(&mut dap, "$rip", 1);
    assert!(
        r1.contains("\"success\":true") && r1.contains("\"result\":\"0x"),
        "帧 1 $rip 应成功且为 0x…：{r1}"
    );

    // GL-11e 切片 2：调用者帧（2）的**非 volatile** `$reg` 由 PE 展开恢复，可用（不得返回当前帧值）；
    // 旧行为（295–切片 1）是调用者帧任何 `$reg` 都报错——现按寄存器类别区分。
    let hex_result = |s: &str| -> String {
        let pat = "\"result\":\"0x";
        let i = s
            .find(pat)
            .unwrap_or_else(|| panic!("evaluate 结果应为 0x…：{s}"))
            + pat.len();
        s[i..]
            .chars()
            .take_while(|c| c.is_ascii_hexdigit())
            .collect()
    };
    let r2 = ev(&mut dap, "$rip", 2);
    assert!(
        r2.contains("\"success\":true") && r2.contains("\"result\":\"0x"),
        "帧 2 $rip 应成功且为 0x…（PE 展开恢复）：{r2}"
    );
    assert_ne!(
        hex_result(&r1),
        hex_result(&r2),
        "帧 2 $rip 不得等于帧 1 $rip（不静默给当前帧寄存器）：{r1} / {r2}"
    );
    let r2_rsp = ev(&mut dap, "$rsp", 2);
    assert!(
        r2_rsp.contains("\"success\":true") && r2_rsp.contains("\"result\":\"0x"),
        "帧 2 $rsp 应成功且为 0x…：{r2_rsp}"
    );
    let r2_rax = ev(&mut dap, "$rax", 2);
    assert!(
        r2_rax.contains("\"success\":false"),
        "帧 2 $rax 应失败（volatile 不可恢复）：{r2_rax}"
    );
    assert!(
        r2_rax.contains("调用者帧")
            && r2_rax.contains("volatile")
            && r2_rax.contains("不随调用栈恢复"),
        "帧 2 $rax 错误应说明调用者帧 volatile 不随调用栈恢复：{r2_rax}"
    );
    assert!(
        !r2_rax.contains("\"result\":\"0x"),
        "帧 2 $rax 不得返回当前帧寄存器值：{r2_rax}"
    );

    // 调用者帧的普通局部/表达式仍可用。
    let a2 = ev(&mut dap, "a", 2);
    assert!(
        a2.contains("\"success\":true") && a2.contains("\"result\":\"5\""),
        "帧 2 evaluate a：{a2}"
    );
    let sum2 = ev(&mut dap, "a + b", 2);
    assert!(
        sum2.contains("\"success\":true") && sum2.contains("\"result\":\"15\""),
        "帧 2 evaluate a + b：{sum2}"
    );
    let lit2 = ev(&mut dap, "1 + 2", 2);
    assert!(
        lit2.contains("\"success\":true") && lit2.contains("\"result\":\"3\""),
        "帧 2 字面量表达式：{lit2}"
    );

    // frameId 越界：普通局部与字面量表达式都明确报错（不再静默成功/空）。
    let oob_a = ev(&mut dap, "a", 9);
    assert!(
        oob_a.contains("\"success\":false") && oob_a.contains("越界"),
        "frameId=9 应报越界：{oob_a}"
    );
    let oob_lit = ev(&mut dap, "1 + 2", 9);
    assert!(
        oob_lit.contains("\"success\":false") && oob_lit.contains("越界"),
        "frameId=9 字面量也应报越界：{oob_lit}"
    );
    assert!(
        oob_a.contains("3 帧") || oob_a.contains("只有 3"),
        "越界消息应给出当前帧数 3：{oob_a}"
    );

    dap.send("terminate", "{}");
    let term = dap.response(dap.seq);
    assert!(term.contains("\"success\":true"), "terminate: {term}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 298 轮：运行中 `pause` 落在 `next` 越过长调用期间——暂停必须清掉未决 `temp_break`/`StepState`/TF：
/// 暂停后 `continue` 不能在被调返回地址假停（reason=step），而应跑到下一个真实断点（reason=breakpoint）。
#[test]
fn dap_pause_during_next_over_long_call_then_continue() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn slow(n: i64) i64 {
    let mut i: i64 = 0
    while i < n {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = slow(200000000i64)
    let z = r & 255i64
    return z
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let call_line = find("let r = slow(200000000i64)");
    let after_line = find("let z = r & 255i64");
    let slow_loop = find("i = i + 1i64");
    let while_line = find("while i < n {");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-pause-next-cont");
    let src = dir.join("pnc.man");
    let exe = dir.join("pnc.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}},{{\"line\":{after_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{call_line}")),
        "应停在调用行 {call_line}：{st}"
    );

    // next 越过 slow 调用（临时断点在返回地址，slow 是有限长循环）；期间 pause。
    dap.send("next", "{\"threadId\":1}");
    let nresp = dap.response(dap.seq);
    assert!(nresp.contains("\"success\":true"), "next: {nresp}");
    std::thread::sleep(std::time::Duration::from_millis(250));
    dap.send("pause", "{\"threadId\":1}");
    let presp = dap.response(dap.seq);
    assert!(presp.contains("\"success\":true"), "pause: {presp}");
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"reason\":\"pause\""),
        "next 期间 pause 应 reason=pause：{stopped}"
    );
    assert!(
        stopped.contains(&format!("\"line\":{slow_loop}"))
            || stopped.contains(&format!("\"line\":{while_line}")),
        "应停在 slow 循环（{slow_loop}/{while_line}）：{stopped}"
    );

    // continue：若暂停未清 temp_break，会在返回地址假停（reason=step）；正确应跑到 after_line 断点。
    dap.send("continue", "{\"threadId\":1}");
    let cr = dap.response(dap.seq);
    assert!(cr.contains("\"success\":true"), "continue: {cr}");
    let cont = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        cont.contains("\"reason\":\"breakpoint\""),
        "暂停后 continue 应跑到真实断点（reason=breakpoint），不得在返回地址假停：{cont}"
    );
    assert!(
        cont.contains(&format!("\"line\":{after_line}")),
        "应停在 after 行 {after_line}：{cont}"
    );
    dap.send("terminate", "{}");
    let term = dap.response(dap.seq);
    assert!(term.contains("\"success\":true"), "terminate: {term}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 298 轮：运行中 `pause` 落在 `next` 越过长调用期间后，再 `stepOut` 返回调用者、再 `continue` 正常退出：
/// 残留 temp_break 会让 stepOut 把 0xCC 当原字节恢复（留下无人恢复的 int3 → 后续 continue 误判 pause）。
#[test]
fn dap_pause_during_next_over_long_call_then_step_out_then_continue() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn slow(n: i64) i64 {
    let mut i: i64 = 0
    while i < n {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = slow(200000000i64)
    let z = r & 255i64
    return z
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let call_line = find("let r = slow(200000000i64)");
    let after_line = find("let z = r & 255i64");
    let slow_loop = find("i = i + 1i64");
    let while_line = find("while i < n {");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-pause-next-so");
    let src = dir.join("pnso.man");
    let exe = dir.join("pnso.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{call_line}")),
        "应停在调用行 {call_line}：{st}"
    );

    dap.send("next", "{\"threadId\":1}");
    let nresp = dap.response(dap.seq);
    assert!(nresp.contains("\"success\":true"), "next: {nresp}");
    std::thread::sleep(std::time::Duration::from_millis(250));
    dap.send("pause", "{\"threadId\":1}");
    let presp = dap.response(dap.seq);
    assert!(presp.contains("\"success\":true"), "pause: {presp}");
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"reason\":\"pause\""),
        "next 期间 pause 应 reason=pause：{stopped}"
    );
    assert!(
        stopped.contains(&format!("\"line\":{slow_loop}"))
            || stopped.contains(&format!("\"line\":{while_line}")),
        "应停在 slow 循环（{slow_loop}/{while_line}）：{stopped}"
    );

    // stepOut：从 slow 返回 main（临时断点在返回地址）；旧 temp_break 必须已被暂停清理。
    dap.send("stepOut", "{\"threadId\":1}");
    let so = dap.response(dap.seq);
    assert!(so.contains("\"success\":true"), "stepOut: {so}");
    let s2 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        s2.contains("\"reason\":\"step\""),
        "stepOut 应 reason=step：{s2}"
    );
    assert!(
        s2.contains(&format!("\"line\":{call_line}"))
            || s2.contains(&format!("\"line\":{after_line}")),
        "stepOut 应回到 main 调用行（{call_line}/{after_line}）：{s2}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":1") && stack.contains("\"name\":\"main\""),
        "stepOut 后应 1 帧（main）：{stack}"
    );

    // continue：若无残留 0xCC，应一路跑到退出（exitCode=200000000 & 255 = 0），不得误判 pause。
    dap.send("continue", "{\"threadId\":1}");
    let cr = dap.response(dap.seq);
    assert!(cr.contains("\"success\":true"), "continue: {cr}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":0"),
        "应正常退出 exitCode=0（200000000 & 255）：{exited}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 299 轮：`launch` 直接传 `.man` 源文件——DAP 自己编译到 `%TEMP%\lanc-dap-<pid>`；
/// 能正常断点/evaluate；`terminate` 会话结束后该临时目录被回收。编译失败也应立即回收。
#[test]
fn dap_launch_source_file_compiles_and_cleans_temp_dir() {
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-srcclean");
    let src = dir.join("src_clean.man");
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn add(a: i64, b: i64) i64 {
    return a + b
}
fn main() i64 {
    let x = add(1i64, 2i64)
    let y = x + 3i64
    return y
}
";
    std::fs::write(&src, src_text).unwrap();
    let bp_line = src_text
        .lines()
        .position(|l| l.trim() == "let y = x + 3i64")
        .map(|i| i + 1)
        .expect("源码里应有 let y = x + 3i64");
    let mut dap = Dap::spawn(&lanc);
    let dap_pid = dap.child.id();
    let tmp_compile_dir = std::env::temp_dir().join(format!("lanc-dap-{dap_pid}"));
    // 清掉可能残留的同 pid 目录，确保断言的是本次会话创建的目录。
    let _ = std::fs::remove_dir_all(&tmp_compile_dir);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&src)),
    );
    let launch = dap.response(2);
    assert!(
        launch.contains("\"success\":true"),
        "launch（.man 源文件）应成功：{launch}"
    );
    assert!(
        tmp_compile_dir.is_dir(),
        "DAP 应先把 .man 编到 {} 再启动：{launch}",
        tmp_compile_dir.display()
    );
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(dap.seq);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(dap.seq);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{bp_line}")),
        "应停在 {bp_line}：{st}"
    );
    dap.send(
        "evaluate",
        "{\"expression\":\"x\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ex = dap.response(dap.seq);
    assert!(
        ex.contains("\"success\":true") && ex.contains("\"result\":\"3\""),
        "源文件 launcher 的 evaluate x 应为 3：{ex}"
    );
    assert!(
        tmp_compile_dir.is_dir(),
        "会话进行中临时目录应存在：{}",
        tmp_compile_dir.display()
    );
    dap.send("terminate", "{}");
    let term = dap.response(dap.seq);
    assert!(term.contains("\"success\":true"), "terminate: {term}");
    let mut gone = false;
    for _ in 0..60 {
        if !tmp_compile_dir.exists() {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = dap.child.wait();
    assert!(
        gone,
        "DAP 会话结束后应回收源码编译临时目录 {}",
        tmp_compile_dir.display()
    );

    // 编译失败路径：launch 返回 success=false，临时目录也立即回收（不等会话结束）。
    let bad = dir.join("bad_src.man");
    std::fs::write(&bad, "fn main() i64 {\n    return nope\n}\n").unwrap();
    let mut dap2 = Dap::spawn(&lanc);
    let pid2 = dap2.child.id();
    let tmp2 = std::env::temp_dir().join(format!("lanc-dap-{pid2}"));
    let _ = std::fs::remove_dir_all(&tmp2);
    dap2.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init2 = dap2.response(1);
    assert!(init2.contains("\"success\":true"), "initialize: {init2}");
    dap2.wait_for("\"event\":\"initialized\"");
    dap2.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&bad)),
    );
    let bad_launch = dap2.response(2);
    assert!(
        bad_launch.contains("\"success\":false"),
        "编译失败时 launch 应 success=false：{bad_launch}"
    );
    let mut gone2 = false;
    for _ in 0..60 {
        if !tmp2.exists() {
            gone2 = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(gone2, "编译失败也应立即回收临时目录 {}", tmp2.display());
    // 编译失败后 DAP 仍在等后续请求：直接 Drop（Drop 会 kill+wait 子进程，不阻塞）。
    drop(dap2);
}

/// 第 302 轮：`stepIn` 端到端（此前测试未覆盖 `stepIn`）——断点在调用行，`stepIn` 进入被调函数
/// （2 帧 add←main，reason=step）；随后 `stepOut` 回调用行（1 帧 main）；`continue` 正常退出。
#[test]
fn dap_step_in_enters_callee_then_step_out_and_exit() {
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-stepin");
    let src = dir.join("stepin.man");
    let exe = dir.join("stepin.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let find = |needle: &str| -> u32 {
        SRC.lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("SRC 里应有 {needle}"))
    };
    let call_line = find("let x = add(1i64, 2i64)");
    let add_return = find("return a + b");
    let add_fn = add_return - 1;
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{call_line}")),
        "应停在调用行 {call_line}：{st}"
    );

    // stepIn：从调用行进入 add。
    dap.send("stepIn", "{\"threadId\":1}");
    let si = dap.response(dap.seq);
    assert!(si.contains("\"success\":true"), "stepIn: {si}");
    let in_callee = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        in_callee.contains("\"reason\":\"step\""),
        "stepIn 应 reason=step：{in_callee}"
    );
    assert!(
        in_callee.contains(&format!("\"line\":{add_fn}"))
            || in_callee.contains(&format!("\"line\":{add_return}")),
        "stepIn 应停在 add（{add_fn}/{add_return}）：{in_callee}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":2")
            && stack.contains("\"name\":\"l.add\"")
            && stack.contains("\"name\":\"main\"")
            && stack.contains(&format!("\"line\":{call_line}")),
        "stepIn 后应 2 帧（add←main，main 在 {call_line}）：{stack}"
    );

    // stepOut：回 main 调用行；1 帧。
    dap.send("stepOut", "{\"threadId\":1}");
    let so = dap.response(dap.seq);
    assert!(so.contains("\"success\":true"), "stepOut: {so}");
    let back = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        back.contains("\"reason\":\"step\""),
        "stepOut 应 reason=step：{back}"
    );
    assert!(
        back.contains(&format!("\"line\":{call_line}"))
            || back.contains(&format!("\"line\":{}", call_line + 1)),
        "stepOut 应回 main 调用行（{call_line}/{}）：{back}",
        call_line + 1
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack2 = dap.response(dap.seq);
    assert!(
        stack2.contains("\"totalFrames\":1") && stack2.contains("\"name\":\"main\""),
        "stepOut 后应 1 帧 main：{stack2}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cr = dap.response(dap.seq);
    assert!(cr.contains("\"success\":true"), "continue: {cr}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":6"),
        "SRC main 应返回 1+2+3=6：{exited}"
    );
}

/// 第 302 轮：`disconnect` 端到端（此前测试未覆盖）——默认与显式 `terminateDebuggee=true` 都应终止
/// 调试目标、应答成功并让 DAP 进程退出；调试目标结束后测试目录可删（exe 不再被占用）。
#[test]
fn dap_disconnect_terminates_debuggee_and_exits() {
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-disc");
    let dir_path = dir.as_ref().to_path_buf();
    let src = dir.join("disc.man");
    let exe = dir.join("disc.exe");
    std::fs::write(&src, SRC).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let call_line = SRC
        .lines()
        .position(|l| l.trim() == "let x = add(1i64, 2i64)")
        .map(|i| i as u32 + 1)
        .expect("SRC 里应有调用行");

    // 会话 1：显式 terminateDebuggee=true。
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{call_line}")),
        "应停在调用行 {call_line}：{st}"
    );
    dap.send("disconnect", "{\"terminateDebuggee\":true}");
    let disc = dap.response(dap.seq);
    assert!(disc.contains("\"success\":true"), "disconnect: {disc}");
    assert!(dap.wait_exit(3000), "disconnect 后 DAP 应退出");
    drop(dap);

    // 会话 2：省略 terminateDebuggee（默认应终止目标）。
    let mut dap2 = Dap::spawn(&lanc);
    dap2.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init2 = dap2.response(1);
    assert!(init2.contains("\"success\":true"), "initialize: {init2}");
    dap2.wait_for("\"event\":\"initialized\"");
    dap2.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch2 = dap2.response(2);
    assert!(launch2.contains("\"success\":true"), "launch: {launch2}");
    dap2.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps2 = dap2.response(3);
    assert!(bps2.contains("\"verified\":true"), "bp: {bps2}");
    dap2.send("configurationDone", "{}");
    let done2 = dap2.response(4);
    assert!(
        done2.contains("\"success\":true"),
        "configurationDone: {done2}"
    );
    let st2 = dap2.wait_for("\"event\":\"stopped\"");
    assert!(
        st2.contains(&format!("\"line\":{call_line}")),
        "会话 2 应停在调用行 {call_line}：{st2}"
    );
    dap2.send("disconnect", "{}");
    let disc2 = dap2.response(dap2.seq);
    assert!(
        disc2.contains("\"success\":true"),
        "disconnect(默认): {disc2}"
    );
    assert!(dap2.wait_exit(3000), "默认 disconnect 后 DAP 应退出");
    drop(dap2);

    // 两个会话的调试目标都应被终止 → 测试目录可删（若 exe 仍被占用则会残留）。
    drop(dir);
    let mut gone = false;
    for _ in 0..40 {
        if !dir_path.exists() {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        gone,
        "disconnect 后调试目标应结束，测试目录应可删：{}",
        dir_path.display()
    );
    let _ = std::fs::remove_dir_all(&dir_path);
}

/// 第 303/313 轮：`disconnect {"terminateDebuggee":false}` 必须真正**保活**调试目标（此前 Adapter Drop
/// 无条件 kill，选项被忽略）：断点停在长调用行 → disconnect(false) → DAP 退出但目标进程仍存活并继续运行；
/// 测试显式结束目标后 exe 可删（测试目录可删）。
///
/// 第 313 轮加固（修 `9538a0b` CI 时序 flaky）：303 版用 `spin(300_000_000)`（本机 ~3.5s）作保活窗口，并等
/// 目标「自行跑完」；CI（windows-latest）更快 + `tasklist` 冷启动 → 目标在检查前已跑完 → `proc_alive` 假失败
/// （CI 日志：`dap_disconnect_keep_debuggee_runs_free ... panicked at tests/dap.rs:11116`；同测试树 `5f6819e`
/// CI success → 非 Drop kill 回归）。现改为：长循环 `spin(2_000_000_000)`（≥ 数秒即使 CI 快数倍）→ DAP 退出后
/// **立即**断言存活 → 再等 500ms 断言**仍存活**（自由运行，非一闪而过/非被 kill）→ 从 `tasklist /FO CSV /NH`
/// 解析 `dk303.exe` 的 PID → `taskkill /PID` 定向结束 → 断言进程消失、exe/目录可删。不再依赖自然结束时间；
/// Drop 仍 kill 的旧代码会在「立即存活」断言处确定性失败。
#[test]
fn dap_disconnect_keep_debuggee_runs_free() {
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-keep");
    let dir_path = dir.as_ref().to_path_buf();
    let src = dir.join("dk303.man");
    let exe = dir.join("dk303.exe");
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn spin(n: i64) i64 {
    let mut i: i64 = 0
    while i < n {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = spin(2000000000i64)
    return r & 255i64
}
";
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let call_line = src_text
        .lines()
        .position(|l| l.trim() == "let r = spin(2000000000i64)")
        .map(|i| i as u32 + 1)
        .expect("源码里应有调用行");
    // 返回 `dk303.exe` 的 PID（唯一进程名；无则 None）。用 CSV 输出解析，避免本地化文本差异。
    let proc_pid = |name: &str| -> Option<u32> {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("IMAGENAME eq {name}"), "/FO", "CSV", "/NH"])
            .output()
            .expect("跑 tasklist");
        let text = String::from_utf8_lossy(&out.stdout);
        let want = format!("\"{}\"", name.to_lowercase());
        for line in text.lines() {
            let t = line.trim();
            if !t.to_lowercase().starts_with(&want) {
                continue;
            }
            // "dk303.exe","1234","Console","1","12,345 K"
            let mut parts = t.split(',');
            let _ = parts.next();
            if let Some(pid_field) = parts.next() {
                let digits: String = pid_field.chars().filter(|c| c.is_ascii_digit()).collect();
                if let Ok(pid) = digits.parse::<u32>() {
                    return Some(pid);
                }
            }
        }
        None
    };
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{call_line}")),
        "应停在调用行 {call_line}：{st}"
    );

    // disconnect(false)：不杀目标；DAP 退出后目标应仍存活并继续跑。
    dap.send("disconnect", "{\"terminateDebuggee\":false}");
    let disc = dap.response(dap.seq);
    assert!(
        disc.contains("\"success\":true"),
        "disconnect(false): {disc}"
    );
    assert!(dap.wait_exit(3000), "disconnect(false) 后 DAP 应退出");
    drop(dap);
    assert!(
        proc_pid("dk303.exe").is_some(),
        "disconnect(terminateDebuggee=false) 后调试目标应仍存活（被保活运行；若立即消失说明 Drop 仍 kill；长循环 2e9 不应先跑完）"
    );
    // 500ms 后仍存活：证明是自由运行（不是一闪而过或被 kill 后残留的僵尸）。
    std::thread::sleep(Duration::from_millis(500));
    let pid =
        proc_pid("dk303.exe").expect("保活目标在 500ms 后仍应存活（自由运行，2e9 循环远未结束）");
    // 显式结束（按 PID 定向；唯一进程名 dk303.exe；不等长循环自然跑完——313 修 CI 时序 flaky）。
    let killed = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/F"])
        .output()
        .expect("跑 taskkill");
    assert!(
        killed.status.success() || proc_pid("dk303.exe").is_none(),
        "taskkill 结束保活目标失败：{}",
        String::from_utf8_lossy(&killed.stderr)
    );
    let mut ended = false;
    for _ in 0..100 {
        if proc_pid("dk303.exe").is_none() {
            ended = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(ended, "保活目标应能被 taskkill 结束（pid {pid}）");

    // 目标退出后 exe 可删 ⇒ 测试目录可删。
    drop(dir);
    let mut gone = false;
    for _ in 0..60 {
        if !dir_path.exists() {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(gone, "目标退出后测试目录应可删：{}", dir_path.display());
    let _ = std::fs::remove_dir_all(&dir_path);
}

/// 第 304 轮：`stepIn` 对**间接调用**（fn 指针）也要真正进入目标函数（302 修复后不再被
/// `call_return` 的「越过调用」拦截）；进入 `double`（2 帧 double←main）→ `stepOut` 回 main →
/// `continue` 退出（5*2=10）。
#[test]
fn dap_step_in_indirect_call_enters_target() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn double(x: i64) i64 {
    let y = x * 2i64
    return y
}
fn main() i64 {
    let f: fn(i64) -> i64 = double
    let a = f(5i64)
    return a
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let call_line = find("let a = f(5i64)");
    let double_body = find("let y = x * 2i64");
    let double_fn = double_body - 1;
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-stepin-ind");
    let src = dir.join("stepin_ind.man");
    let exe = dir.join("stepin_ind.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{call_line}")),
        "应停在间接调用行 {call_line}：{st}"
    );

    dap.send("stepIn", "{\"threadId\":1}");
    let si = dap.response(dap.seq);
    assert!(si.contains("\"success\":true"), "stepIn: {si}");
    let in_callee = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        in_callee.contains("\"reason\":\"step\""),
        "stepIn 应 reason=step：{in_callee}"
    );
    assert!(
        in_callee.contains(&format!("\"line\":{double_fn}"))
            || in_callee.contains(&format!("\"line\":{double_body}")),
        "stepIn 应进入 double（{double_fn}/{double_body}）：{in_callee}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":2")
            && stack.contains("\"name\":\"l.double\"")
            && stack.contains("\"name\":\"main\"")
            && stack.contains(&format!("\"line\":{call_line}")),
        "stepIn 后应 2 帧（double←main）：{stack}"
    );

    dap.send("stepOut", "{\"threadId\":1}");
    let so = dap.response(dap.seq);
    assert!(so.contains("\"success\":true"), "stepOut: {so}");
    let back = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        back.contains("\"reason\":\"step\""),
        "stepOut 应 reason=step：{back}"
    );
    assert!(
        back.contains(&format!("\"line\":{call_line}"))
            || back.contains(&format!("\"line\":{}", call_line + 1)),
        "stepOut 应回 main 调用行 {call_line}：{back}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cr = dap.response(dap.seq);
    assert!(cr.contains("\"success\":true"), "continue: {cr}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":10"),
        "main 应返回 5*2=10：{exited}"
    );
}

/// 第 305 轮：`next` 在 `return g()`（带调用）行——非 main 调用者：越过 `g` 后没有「下一行」，
/// 应回到调用者 main 的调用行（1 帧 main、reason=step），而不是停在 CRT 原始地址；`continue` 正常退出。
#[test]
fn dap_next_at_return_with_call_returns_to_caller() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn g() i64 {
    return 7
}
fn outer() i64 {
    let q = 2i64
    return g()
}
fn main() i64 {
    let a = 1i64
    let r = outer()
    return r + a
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let ret_line = find("return g()");
    let main_call = find("let r = outer()");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-nextret-caller");
    let src = dir.join("nextret_caller.man");
    let exe = dir.join("nextret_caller.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{ret_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{ret_line}")),
        "应停在 outer 的 return g() 行 {ret_line}：{st}"
    );

    dap.send("next", "{\"threadId\":1}");
    let nresp = dap.response(dap.seq);
    assert!(nresp.contains("\"success\":true"), "next: {nresp}");
    let after = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        after.contains("\"reason\":\"step\""),
        "next 越过 g 后应 reason=step：{after}"
    );
    assert!(
        after.contains(&format!("\"line\":{main_call}"))
            || after.contains(&format!("\"line\":{}", main_call + 1))
            || after.contains(&format!("\"line\":{}", main_call + 2)),
        "应回到 main 调用行附近（{main_call}）：{after}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":1") && stack.contains("\"name\":\"main\""),
        "回到调用者后应 1 帧 main：{stack}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cr = dap.response(dap.seq);
    assert!(cr.contains("\"success\":true"), "continue: {cr}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":8"),
        "main 应返回 7+1=8：{exited}"
    );
}

/// 第 305 轮：`next` 在**顶层 main** 的 `return g()` 行——越过 `g` 后 main 返回 CRT（非 Man 区）；
/// 不应停在 CRT 原始地址（此前 frame 名 `0x...`、行号错报）；应直接跑到退出（exited 7）。
#[test]
fn dap_next_at_return_in_main_runs_to_exit() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn g() i64 {
    return 7
}
fn main() i64 {
    let a = 1i64
    return g()
}
";
    let ret_line = src_text
        .lines()
        .position(|l| l.trim() == "return g()")
        .map(|i| i as u32 + 1)
        .expect("源码里应有 return g()");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-nextret-main");
    let src = dir.join("nextret_main.man");
    let exe = dir.join("nextret_main.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{ret_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{ret_line}")),
        "应停在 main 的 return g() 行 {ret_line}：{st}"
    );

    dap.send("next", "{\"threadId\":1}");
    let nresp = dap.response(dap.seq);
    assert!(nresp.contains("\"success\":true"), "next: {nresp}");
    // 读到 exited 为止；其间不得出现停在 CRT 的 stopped（此前会以 0x... 帧名假停）。
    let mut saw_stopped = false;
    let mut exited = String::new();
    for _ in 0..12 {
        let m = dap.recv();
        if m.contains("\"event\":\"stopped\"") {
            saw_stopped = true;
        }
        if m.contains("\"event\":\"exited\"") {
            exited = m;
            break;
        }
    }
    assert!(
        !saw_stopped,
        "next 在顶层 main 的 return g() 应直接跑到退出，不应停在 CRT 假停：{exited}"
    );
    assert!(
        exited.contains("\"exitCode\":7"),
        "main 应返回 g()=7：{exited}"
    );
}

/// 第 306 轮：`next` 在**间接调用**（fn 指针）的返回行 `return f(x)`——`call_return` 识别间接 `FF /2`，
/// 越过 f 后应回到调用者 main 调用行（1 帧 main、reason=step）；`continue` 正常退出（2*5=10）。
#[test]
fn dap_next_at_indirect_return_returns_to_caller() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn double(x: i64) i64 {
    return x * 2i64
}
fn apply(f: fn(i64) -> i64, x: i64) i64 {
    return f(x)
}
fn main() i64 {
    let r = apply(double, 5i64)
    return r
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let ret_line = find("return f(x)");
    let main_call = find("let r = apply(double, 5i64)");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-nextret-ind");
    let src = dir.join("nextret_ind.man");
    let exe = dir.join("nextret_ind.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{ret_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{ret_line}")),
        "应停在 apply 的 return f(x) 行 {ret_line}：{st}"
    );

    dap.send("next", "{\"threadId\":1}");
    let nresp = dap.response(dap.seq);
    assert!(nresp.contains("\"success\":true"), "next: {nresp}");
    let after = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        after.contains("\"reason\":\"step\""),
        "next 越过间接调用后应 reason=step：{after}"
    );
    assert!(
        after.contains(&format!("\"line\":{main_call}"))
            || after.contains(&format!("\"line\":{}", main_call + 1)),
        "应回到 main 调用行 {main_call}：{after}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":1") && stack.contains("\"name\":\"main\""),
        "回到调用者后应 1 帧 main：{stack}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cr = dap.response(dap.seq);
    assert!(cr.contains("\"success\":true"), "continue: {cr}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":10"),
        "main 应返回 2*5=10：{exited}"
    );
}

/// 第 307 轮：`stepIn` 在 `return g()`（调用在返回行）——应真正进入 `g`（3 帧 g←outer←main、
/// reason=step）；`stepOut` 回 outer 返回行（2 帧 outer←main）；`continue` 退出 8（7+1）。
#[test]
fn dap_step_in_at_return_line_enters_callee() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn g() i64 {
    return 7
}
fn outer() i64 {
    let q = 2i64
    return g()
}
fn main() i64 {
    let a = 1i64
    let r = outer()
    return r + a
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let ret_line = find("return g()");
    let g_ret = find("return 7");
    let g_fn = g_ret - 1;
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-stepin-ret");
    let src = dir.join("stepin_ret.man");
    let exe = dir.join("stepin_ret.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{ret_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{ret_line}")),
        "应停在 outer 的 return g() 行 {ret_line}：{st}"
    );

    dap.send("stepIn", "{\"threadId\":1}");
    let si = dap.response(dap.seq);
    assert!(si.contains("\"success\":true"), "stepIn: {si}");
    let in_callee = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        in_callee.contains("\"reason\":\"step\""),
        "stepIn 应 reason=step：{in_callee}"
    );
    assert!(
        in_callee.contains(&format!("\"line\":{g_fn}"))
            || in_callee.contains(&format!("\"line\":{g_ret}")),
        "stepIn 应进入 g（{g_fn}/{g_ret}）：{in_callee}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":3")
            && stack.contains("\"name\":\"l.g\"")
            && stack.contains("\"name\":\"l.outer\"")
            && stack.contains("\"name\":\"main\""),
        "stepIn 进入 g 后应 3 帧（g←outer←main）：{stack}"
    );

    dap.send("stepOut", "{\"threadId\":1}");
    let so = dap.response(dap.seq);
    assert!(so.contains("\"success\":true"), "stepOut: {so}");
    let back = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        back.contains("\"reason\":\"step\""),
        "stepOut 应 reason=step：{back}"
    );
    assert!(
        back.contains(&format!("\"line\":{ret_line}"))
            || back.contains(&format!("\"line\":{}", ret_line + 1)),
        "stepOut 应回 outer 的 return 行附近（{ret_line}）：{back}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack2 = dap.response(dap.seq);
    assert!(
        stack2.contains("\"totalFrames\":2")
            && stack2.contains("\"name\":\"l.outer\"")
            && stack2.contains("\"name\":\"main\""),
        "stepOut 后应 2 帧（outer←main）：{stack2}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cr = dap.response(dap.seq);
    assert!(cr.contains("\"success\":true"), "continue: {cr}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":8"),
        "main 应返回 7+1=8：{exited}"
    );
}

/// 第 307 轮：`next` 在**顶层 main** 的**间接调用** `return f(5i64)` 行——越过 `f` 后 main 返回 CRT
/// （非 Man 区），应直接跑到退出（exited 10），不得停在 CRT 假停。
#[test]
fn dap_next_at_indirect_return_in_main_runs_to_exit() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn double(x: i64) i64 {
    return x * 2i64
}
fn main() i64 {
    let f: fn(i64) -> i64 = double
    return f(5i64)
}
";
    let ret_line = src_text
        .lines()
        .position(|l| l.trim() == "return f(5i64)")
        .map(|i| i as u32 + 1)
        .expect("源码里应有 return f(5i64)");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-nextret-ind-main");
    let src = dir.join("nextret_ind_main.man");
    let exe = dir.join("nextret_ind_main.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{ret_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{ret_line}")),
        "应停在 main 的 return f(5i64) 行 {ret_line}：{st}"
    );

    dap.send("next", "{\"threadId\":1}");
    let nresp = dap.response(dap.seq);
    assert!(nresp.contains("\"success\":true"), "next: {nresp}");
    let mut saw_stopped = false;
    let mut exited = String::new();
    for _ in 0..12 {
        let m = dap.recv();
        if m.contains("\"event\":\"stopped\"") {
            saw_stopped = true;
        }
        if m.contains("\"event\":\"exited\"") {
            exited = m;
            break;
        }
    }
    assert!(
        !saw_stopped,
        "next 在顶层 main 的间接 return f() 应直接跑到退出，不应停在 CRT 假停：{exited}"
    );
    assert!(
        exited.contains("\"exitCode\":10"),
        "main 应返回 2*5=10：{exited}"
    );
}

/// 第 317 轮：**运行中 `pause` 停住后**再 `disconnect {"terminateDebuggee":false}`——目标必须被保活并**真正恢复运行**
/// （`Debugger::detach` 里 `release_paused()` 解开 pause 冻结 + `ContinueDebugEvent` 放行挂起事件 + 脱离调试），
/// 而不是留在暂停态/被杀。程序用 `spin(1_500_000_000)` 长循环（保活窗口足够长，避免 313 式「CI 更快先跑完」）：
/// DAP 退出后立即断言目标仍存活 → 等它**自行跑完退出**（≤20s；若仍被挂起则永不退出 → 失败）→ 目录可删。303 的保活测试只覆盖「断点停住」路径（未走 release_paused）。
/// 旧代码（Drop 仍 kill）会在「立即存活」断言处失败。
#[test]
fn dap_disconnect_keep_debuggee_after_pause_runs_free() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn spin(n: i64) i64 {
    let mut i: i64 = 0
    while i < n {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = spin(1500000000i64)
    return r & 255i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-keep-pause");
    let dir_path = dir.as_ref().to_path_buf();
    let src = dir.join("dk317.man");
    let exe = dir.join("dk317.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    // 返回 `dk317.exe` 的 PID（唯一进程名；无则 None）。CSV 解析，避免本地化文本差异。
    let proc_pid = |name: &str| -> Option<u32> {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("IMAGENAME eq {name}"), "/FO", "CSV", "/NH"])
            .output()
            .expect("跑 tasklist");
        let text = String::from_utf8_lossy(&out.stdout);
        let want = format!("\"{}\"", name.to_lowercase());
        for line in text.lines() {
            let t = line.trim();
            if !t.to_lowercase().starts_with(&want) {
                continue;
            }
            let mut parts = t.split(',');
            let _ = parts.next();
            if let Some(pid_field) = parts.next() {
                let digits: String = pid_field.chars().filter(|c| c.is_ascii_digit()).collect();
                if let Ok(pid) = digits.parse::<u32>() {
                    return Some(pid);
                }
            }
        }
        None
    };
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );

    // 无断点：程序已在跑；等它进入 spin 循环后发 pause。
    let proc_ev = dap.wait_for("\"event\":\"process\"");
    assert!(
        proc_ev.contains("\"systemProcessId\""),
        "process 事件缺 pid：{proc_ev}"
    );
    std::thread::sleep(std::time::Duration::from_millis(250));
    dap.send("pause", "{\"threadId\":1}");
    let presp = dap.response(dap.seq);
    assert!(presp.contains("\"success\":true"), "pause: {presp}");
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"reason\":\"pause\""),
        "运行中 pause 应以 reason=pause 停住：{stopped}"
    );

    // pause 停住状态下发 disconnect(false)：保活 + 解冻 + 脱离调试。
    dap.send("disconnect", "{\"terminateDebuggee\":false}");
    let disc = dap.response(dap.seq);
    assert!(
        disc.contains("\"success\":true"),
        "disconnect(false): {disc}"
    );
    assert!(dap.wait_exit(3000), "disconnect(false) 后 DAP 应退出");
    drop(dap);
    assert!(
        proc_pid("dk317.exe").is_some(),
        "pause 后 disconnect(terminateDebuggee=false) 目标应仍存活（若立即消失说明 Drop 仍 kill）"
    );

    // 目标必须**真正恢复运行**并自行跑完（≤15s）；若仍被 pause 冻结则永不退出 → 失败。
    let mut exited_self = false;
    for _ in 0..400 {
        if proc_pid("dk317.exe").is_none() {
            exited_self = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        exited_self,
        "pause 后保活的目标应被解冻并自行跑完退出（不应留在暂停态/永久残留）"
    );

    // 目标退出后 exe 可删 ⇒ 测试目录可删。
    drop(dir);
    let mut gone = false;
    for _ in 0..60 {
        if !dir_path.exists() {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(gone, "目标退出后测试目录应可删：{}", dir_path.display());
    let _ = std::fs::remove_dir_all(&dir_path);
}

/// task-153（DAP 加固；非 P0；不改变语义断言）：`proc_cpu` 的带细节版本。
/// 返回 Err 时说明是「powershell 启动失败 / 非零退出+stderr / 进程不存在(stdout 空) / 输出无法解析(stdout)」，
/// 供 `wait_proc_cpu_*` 在超时消息里携带（原实现 `Option<f64>` 丢弃全部原因，241cd7dd att1 DAP 失败无法判读）。
fn proc_cpu_detail(name: &str) -> Result<f64, String> {
    let pname = name.trim_end_matches(".exe");
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "$p = Get-Process -Name '{pname}' -ErrorAction SilentlyContinue | Select-Object -First 1; if ($p) {{ [Console]::Write($p.CPU) }}"
            ),
        ])
        .output()
        .map_err(|e| format!("powershell 启动失败（{name}）：{e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if !out.status.success() {
        return Err(format!(
            "powershell 退出 {:?}（{name}）；stdout={stdout:?} stderr={stderr:?}",
            out.status.code()
        ));
    }
    if stdout.is_empty() {
        return Err(format!(
            "进程 `{name}` 不存在或 Get-Process 无 CPU 值（stdout 空；stderr={stderr:?}）"
        ));
    }
    stdout
        .parse::<f64>()
        .map_err(|e| format!("无法解析 CPU 采样 {stdout:?}（{name}）：{e}"))
}

/// task-153：轮询等待「目标在 `min_wait` 内持续存活且 CPU 可采样」（替代固定 `sleep(2400ms)`）。
/// 每 100ms 采样；一旦已等满 `min_wait` 且最后一次采样成功 → 返回该 CPU（秒）。`timeout` 内若进程消失/采样失败
/// 持续到超时 → Err 带名字/最后原因/采样历史；进程中途短暂消失但随后恢复可采样不影响（轮询容忍时序抖动）。
fn wait_proc_cpu_alive(name: &str, min_wait: Duration, timeout: Duration) -> Result<f64, String> {
    let start = std::time::Instant::now();
    let mut last_err = String::new();
    let mut samples: Vec<String> = Vec::new();
    while start.elapsed() < timeout {
        match proc_cpu_detail(name) {
            Ok(cpu) => {
                if samples.len() < 12 {
                    samples.push(format!("{cpu:.2}s"));
                }
                if start.elapsed() >= min_wait {
                    return Ok(cpu);
                }
            }
            Err(e) => last_err = e,
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(format!(
        "在 {:?} 内目标 `{name}` 持续可采样（min_wait={:?}）未满足（超时）；最后原因：{last_err}；采样历史：[{}]",
        timeout,
        min_wait,
        samples.join(", ")
    ))
}

/// task-153：轮询等待「CPU 相对 `base` 增长 > `min_delta`」（替代固定 `sleep(1000ms)`）。
/// 每 100ms 采样；增长达标即返回新 CPU（秒）；超时（仍无增长/进程消失/采样失败）→ Err 带 base/最后原因/采样历史。
fn wait_proc_cpu_growth(
    name: &str,
    base: f64,
    min_delta: f64,
    timeout: Duration,
) -> Result<f64, String> {
    let start = std::time::Instant::now();
    let mut last_err = String::new();
    let mut samples: Vec<String> = Vec::new();
    while start.elapsed() < timeout {
        match proc_cpu_detail(name) {
            Ok(cpu) => {
                if samples.len() < 18 {
                    samples.push(format!("{cpu:.2}s"));
                }
                if cpu - base > min_delta {
                    return Ok(cpu);
                }
                last_err = format!(
                    "CPU {cpu:.2}s 相对 base {base:.2}s 增量 {:.2}s ≤ {min_delta:.2}s",
                    cpu - base
                );
            }
            Err(e) => last_err = e,
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(format!(
        "在 {:?} 内目标 `{name}` 的 CPU 相对 base {base:.2}s 未增长 >{min_delta:.2}s（超时）；最后原因：{last_err}；采样历史：[{}]",
        timeout,
        samples.join(", ")
    ))
}

/// 第 318 轮：**`next` 越过长调用期间 `pause` 停住**（298 清理路径：恢复 temp_break 原字节、清 StepState/TF）
/// 后再 `disconnect {"terminateDebuggee":false}`——覆盖「暂停清理 + 保活 detach」组合：目标须被保活、解冻并继续运行；
/// 若 298 的 temp_break 未恢复（返回地址残 0xCC）或 detach 未放行，目标返回 main 时会崩/不跑。
/// 程序：`slow(800_000_000)` 后进入 `k < 8_000_000_000` 第二长循环——DAP 退出后立即断言存活 →
/// 等 2.4s（足够让 slow 跑完并返回 main）→ 采样目标 CPU 时间 → 再等 1s 采样：**CPU 必须增长 >0.2s**（证明确实解冻并在 k 循环里运行；
/// 残 0xCC 崩溃后会停在 WER/消失、仍被挂起则 CPU 冻结，都会失败）→ taskkill 清理 → 目录可删。
/// 旧代码（Drop 仍 kill）在「立即存活」失败；pre-298 清理缺失/`detach` 缺 release_paused 会被 317 或本测试抓到（见证据）。
#[test]
fn dap_disconnect_keep_debuggee_after_pause_during_next_runs_free() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn slow(n: i64) i64 {
    let mut i: i64 = 0
    while i < n {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = slow(800000000i64)
    let mut k: i64 = 0
    while k < 8000000000i64 {
        k = k + 1i64
    }
    return (r + k) & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let call_line = find("let r = slow(800000000i64)");
    let slow_loop = find("i = i + 1i64");
    let slow_while = find("while i < n {");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-keep-pause-next");
    let dir_path = dir.as_ref().to_path_buf();
    let src = dir.join("dk318.man");
    let exe = dir.join("dk318.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let proc_pid = |name: &str| -> Option<u32> {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("IMAGENAME eq {name}"), "/FO", "CSV", "/NH"])
            .output()
            .expect("跑 tasklist");
        let text = String::from_utf8_lossy(&out.stdout);
        let want = format!("\"{}\"", name.to_lowercase());
        for line in text.lines() {
            let t = line.trim();
            if !t.to_lowercase().starts_with(&want) {
                continue;
            }
            let mut parts = t.split(',');
            let _ = parts.next();
            if let Some(pid_field) = parts.next() {
                let digits: String = pid_field.chars().filter(|c| c.is_ascii_digit()).collect();
                if let Ok(pid) = digits.parse::<u32>() {
                    return Some(pid);
                }
            }
        }
        None
    };
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{call_line}")),
        "应停在调用行 {call_line}：{st}"
    );

    // next 越过 slow 调用（临时断点打在返回地址、TF 关）；期间 pause → 298 清理（恢复 temp_break 原字节/清 step/TF）。
    dap.send("next", "{\"threadId\":1}");
    let nresp = dap.response(dap.seq);
    assert!(nresp.contains("\"success\":true"), "next: {nresp}");
    std::thread::sleep(std::time::Duration::from_millis(150));
    dap.send("pause", "{\"threadId\":1}");
    let presp = dap.response(dap.seq);
    assert!(presp.contains("\"success\":true"), "pause: {presp}");
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"reason\":\"pause\""),
        "next 期间 pause 应 reason=pause：{stopped}"
    );
    assert!(
        stopped.contains(&format!("\"line\":{slow_loop}"))
            || stopped.contains(&format!("\"line\":{slow_while}")),
        "pause 应停在 slow 循环行（{slow_loop}/{slow_while}）：{stopped}"
    );

    // pause 停住状态下 disconnect(false)：保活 + 解冻 + 放行 + 脱离；298 已恢复的 temp_break 不应再留 0xCC。
    dap.send("disconnect", "{\"terminateDebuggee\":false}");
    let disc = dap.response(dap.seq);
    assert!(
        disc.contains("\"success\":true"),
        "disconnect(false): {disc}"
    );
    assert!(dap.wait_exit(3000), "disconnect(false) 后 DAP 应退出");
    drop(dap);
    assert!(
        proc_pid("dk318.exe").is_some(),
        "pause(next 越过调用) 后 disconnect(terminateDebuggee=false) 目标应仍存活（若立即消失说明 Drop 仍 kill）"
    );
    // 取目标进程 CPU 时间（秒；Busy 循环每 1s 约 +1s）。用于区分「真在跑 k 循环」vs「暂停/已崩（WER 残留）」
    // ——单纯 tasklist 存活判定分不出崩溃后还在 WER 里的进程（318 实验：残 0xCC 崩溃后进程仍可存活 >2s）。
    // task-153（DAP 加固；非 P0）：原「固定 sleep(2400ms) + 固定 sleep(1000ms) + proc_cpu().expect」在 Windows 高负载下
    // 会因采样/进程时机误报 flaky（241cd7dd att1 3 个 runs_free 测试失败的失败点）。改为轮询：等待目标在 min_wait 内持续
    // 可采样（替代 2.4s 固定 sleep），再等待 CPU 相对 base 增长 >0.2s（替代 1s 固定 sleep）；超时/进程消失时 Err 带
    // 「名字/最后原因/采样历史」。语义断言不变：仍要求越过 slow 返回点后仍存活、且真正在 k 循环里吃 CPU。
    let cpu1 = wait_proc_cpu_alive(
        "dk318.exe",
        Duration::from_millis(2400),
        Duration::from_secs(20),
    )
    .unwrap_or_else(|e| {
        panic!("解冻后目标应越过 slow 返回点继续运行（轮询加固；原 2.4s 固定 sleep）：{e}")
    });
    let cpu2 = wait_proc_cpu_growth("dk318.exe", cpu1, 0.2, Duration::from_secs(10))
        .unwrap_or_else(|e| {
            panic!("保活目标应真正恢复运行（CPU 增量 >0.2s；轮询加固；原 1s 固定 sleep）：{e}")
        });
    assert!(
        cpu2 - cpu1 > 0.2,
        "暂停后保活的目标应真正恢复运行（CPU 增量应 >0.2s；cpu1={cpu1:.2}s cpu2={cpu2:.2}s）"
    );
    let pid = proc_pid("dk318.exe").expect("CPU 采样时目标应仍存活");
    let killed = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/F"])
        .output()
        .expect("跑 taskkill");
    assert!(
        killed.status.success() || proc_pid("dk318.exe").is_none(),
        "taskkill 结束保活目标失败：{}",
        String::from_utf8_lossy(&killed.stderr)
    );
    let mut ended = false;
    for _ in 0..100 {
        if proc_pid("dk318.exe").is_none() {
            ended = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(ended, "保活目标应能被 taskkill 结束（pid {pid}）");

    drop(dir);
    let mut gone = false;
    for _ in 0..60 {
        if !dir_path.exists() {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(gone, "目标退出后测试目录应可删：{}", dir_path.display());
    let _ = std::fs::remove_dir_all(&dir_path);
}

/// 第 319 轮：**`stepOut` 越过长调用期间 `pause` 停住**（298 另一路径：stepOut 的返回地址 `temp_break` 清理）
/// 后再 `disconnect {"terminateDebuggee":false}`——覆盖 318（next 路径）之外的 stepOut 组合。
/// 流程：bp 在 `slow(800M)` 调用行 → `stepIn` 进入 slow（2 帧）→ `stepOut`（返回地址 temp_break、TF 关）→
/// 150ms 后 `pause`（298 清理）→ `reason=pause` 在 slow 循环 → `disconnect(false)` → DAP 退出 →
/// 立即存活 → 2.4s 后仍存活 → CPU 1s 增长 >0.2s（解冻 + 越过 slow 返回点进入 k 第二循环）→ taskkill → 目录可删。
/// 实验（见证据）：残 0xCC / 缺 release_paused 均会使本测试失败。
#[test]
fn dap_disconnect_keep_debuggee_after_pause_during_step_out_runs_free() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn slow(n: i64) i64 {
    let mut i: i64 = 0
    while i < n {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = slow(800000000i64)
    let mut k: i64 = 0
    while k < 8000000000i64 {
        k = k + 1i64
    }
    return (r + k) & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let call_line = find("let r = slow(800000000i64)");
    let slow_loop = find("i = i + 1i64");
    let slow_while = find("while i < n {");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-keep-pause-stepout");
    let dir_path = dir.as_ref().to_path_buf();
    let src = dir.join("dk319.man");
    let exe = dir.join("dk319.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let proc_pid = |name: &str| -> Option<u32> {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("IMAGENAME eq {name}"), "/FO", "CSV", "/NH"])
            .output()
            .expect("跑 tasklist");
        let text = String::from_utf8_lossy(&out.stdout);
        let want = format!("\"{}\"", name.to_lowercase());
        for line in text.lines() {
            let t = line.trim();
            if !t.to_lowercase().starts_with(&want) {
                continue;
            }
            let mut parts = t.split(',');
            let _ = parts.next();
            if let Some(pid_field) = parts.next() {
                let digits: String = pid_field.chars().filter(|c| c.is_ascii_digit()).collect();
                if let Ok(pid) = digits.parse::<u32>() {
                    return Some(pid);
                }
            }
        }
        None
    };
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{call_line}")),
        "应停在调用行 {call_line}：{st}"
    );

    // stepIn 进入 slow（2 帧 slow←main）。
    dap.send("stepIn", "{\"threadId\":1}");
    let si = dap.response(dap.seq);
    assert!(si.contains("\"success\":true"), "stepIn: {si}");
    let callee = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        callee.contains("\"reason\":\"step\""),
        "stepIn 应 reason=step：{callee}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":2")
            && stack.contains("\"name\":\"l.slow\"")
            && stack.contains("\"name\":\"main\""),
        "stepIn 后应 2 帧（slow←main）：{stack}"
    );

    // stepOut：返回地址 temp_break（TF 关），目标在 slow 循环里继续跑；期间 pause → 298 清理。
    dap.send("stepOut", "{\"threadId\":1}");
    let so = dap.response(dap.seq);
    assert!(so.contains("\"success\":true"), "stepOut: {so}");
    std::thread::sleep(std::time::Duration::from_millis(150));
    dap.send("pause", "{\"threadId\":1}");
    let presp = dap.response(dap.seq);
    assert!(presp.contains("\"success\":true"), "pause: {presp}");
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains("\"reason\":\"pause\""),
        "stepOut 期间 pause 应 reason=pause：{stopped}"
    );
    assert!(
        stopped.contains(&format!("\"line\":{slow_loop}"))
            || stopped.contains(&format!("\"line\":{slow_while}")),
        "pause 应停在 slow 循环行（{slow_loop}/{slow_while}）：{stopped}"
    );

    // pause 停住状态下 disconnect(false)：保活 + 解冻 + 放行 + 脱离；298 已恢复的 temp_break 不应再留 0xCC。
    dap.send("disconnect", "{\"terminateDebuggee\":false}");
    let disc = dap.response(dap.seq);
    assert!(
        disc.contains("\"success\":true"),
        "disconnect(false): {disc}"
    );
    assert!(dap.wait_exit(3000), "disconnect(false) 后 DAP 应退出");
    drop(dap);
    assert!(
        proc_pid("dk319.exe").is_some(),
        "pause(stepOut 期间) 后 disconnect(terminateDebuggee=false) 目标应仍存活（若立即消失说明 Drop 仍 kill）"
    );
    // task-153（DAP 加固；非 P0）：原「固定 sleep(2400ms) + 固定 sleep(1000ms) + proc_cpu().expect」在 Windows 高负载下
    // 会因采样/进程时机误报 flaky（241cd7dd att1 3 个 runs_free 测试失败的失败点）。改为轮询：等待目标在 min_wait 内持续
    // 可采样（替代 2.4s 固定 sleep），再等待 CPU 相对 base 增长 >0.2s（替代 1s 固定 sleep）；超时/进程消失时 Err 带
    // 「名字/最后原因/采样历史」。语义断言不变：仍要求越过 slow 返回点后仍存活、且真正在 k 循环里吃 CPU。
    let cpu1 = wait_proc_cpu_alive(
        "dk319.exe",
        Duration::from_millis(2400),
        Duration::from_secs(20),
    )
    .unwrap_or_else(|e| {
        panic!("解冻后目标应越过 slow 返回点继续运行（轮询加固；原 2.4s 固定 sleep）：{e}")
    });
    let cpu2 = wait_proc_cpu_growth("dk319.exe", cpu1, 0.2, Duration::from_secs(10))
        .unwrap_or_else(|e| {
            panic!("保活目标应真正恢复运行（CPU 增量 >0.2s；轮询加固；原 1s 固定 sleep）：{e}")
        });
    assert!(
        cpu2 - cpu1 > 0.2,
        "暂停后保活的目标应真正恢复运行（CPU 增量应 >0.2s；cpu1={cpu1:.2}s cpu2={cpu2:.2}s）"
    );
    let pid = proc_pid("dk319.exe").expect("CPU 采样时目标应仍存活");
    let killed = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/F"])
        .output()
        .expect("跑 taskkill");
    assert!(
        killed.status.success() || proc_pid("dk319.exe").is_none(),
        "taskkill 结束保活目标失败：{}",
        String::from_utf8_lossy(&killed.stderr)
    );
    let mut ended = false;
    for _ in 0..100 {
        if proc_pid("dk319.exe").is_none() {
            ended = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(ended, "保活目标应能被 taskkill 结束（pid {pid}）");

    drop(dir);
    let mut gone = false;
    for _ in 0..60 {
        if !dir_path.exists() {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(gone, "目标退出后测试目录应可删：{}", dir_path.display());
    let _ = std::fs::remove_dir_all(&dir_path);
}

/// 第 320 轮：**在 callee 内的断点停住（多帧）**时 `disconnect {"terminateDebuggee":false}`——目标须从断点处
/// **恢复运行并继续**（detach 放行 `hold_event` 的 `ContinueDebugEvent` + 断点原字节已在 `on_breakpoint` 恢复），
/// 而不是停在断点上/被杀/踩回残 0xCC。303 只覆盖「main 调用行断点」（1 帧）；本测试断点在 `slow` 循环内（2 帧 slow←main）。
/// 程序：`slow(800M)` 后进入 `k(8e9)` 第二循环——DAP 退出后立即存活 → 2.4s 后仍存活 → CPU 1s 增量 >0.2s
/// （证明确实从断点恢复并越过 slow 进入 k 循环）→ taskkill → 目录可删。
/// 实验（见证据）：断点原字节不恢复（残 0xCC）→ 目标踩 0xCC 崩溃 → 本测试失败。
#[test]
fn dap_disconnect_keep_debuggee_from_breakpoint_in_callee_runs_free() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn slow(n: i64) i64 {
    let mut i: i64 = 0
    while i < n {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = slow(800000000i64)
    let mut k: i64 = 0
    while k < 8000000000i64 {
        k = k + 1i64
    }
    return (r + k) & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let loop_line = find("i = i + 1i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-keep-bp-callee");
    let dir_path = dir.as_ref().to_path_buf();
    let src = dir.join("dk320.man");
    let exe = dir.join("dk320.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let proc_pid = |name: &str| -> Option<u32> {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("IMAGENAME eq {name}"), "/FO", "CSV", "/NH"])
            .output()
            .expect("跑 tasklist");
        let text = String::from_utf8_lossy(&out.stdout);
        let want = format!("\"{}\"", name.to_lowercase());
        for line in text.lines() {
            let t = line.trim();
            if !t.to_lowercase().starts_with(&want) {
                continue;
            }
            let mut parts = t.split(',');
            let _ = parts.next();
            if let Some(pid_field) = parts.next() {
                let digits: String = pid_field.chars().filter(|c| c.is_ascii_digit()).collect();
                if let Ok(pid) = digits.parse::<u32>() {
                    return Some(pid);
                }
            }
        }
        None
    };
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{loop_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    // 断点在 slow 循环内（callee）：应 2 帧 slow←main。
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains("\"reason\":\"breakpoint\"") && st.contains(&format!("\"line\":{loop_line}")),
        "应停在 slow 循环断点 {loop_line}：{st}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":2")
            && stack.contains("\"name\":\"l.slow\"")
            && stack.contains("\"name\":\"main\""),
        "callee 断点应 2 帧（slow←main）：{stack}"
    );

    // callee 断点停住状态下 disconnect(false)：放行 hold_event + 脱离（断点原字节已由 on_breakpoint 恢复）。
    dap.send("disconnect", "{\"terminateDebuggee\":false}");
    let disc = dap.response(dap.seq);
    assert!(
        disc.contains("\"success\":true"),
        "disconnect(false): {disc}"
    );
    assert!(dap.wait_exit(3000), "disconnect(false) 后 DAP 应退出");
    drop(dap);
    assert!(
        proc_pid("dk320.exe").is_some(),
        "callee 断点后 disconnect(terminateDebuggee=false) 目标应仍存活（若立即消失说明 Drop 仍 kill）"
    );
    // task-153（DAP 加固；非 P0）：原「固定 sleep(2400ms) + 固定 sleep(1000ms) + proc_cpu().expect」在 Windows 高负载下
    // 会因采样/进程时机误报 flaky（241cd7dd att1 3 个 runs_free 测试失败的失败点）。改为轮询：等待目标在 min_wait 内持续
    // 可采样（替代 2.4s 固定 sleep），再等待 CPU 相对 base 增长 >0.2s（替代 1s 固定 sleep）；超时/进程消失时 Err 带
    // 「名字/最后原因/采样历史」。语义断言不变：仍要求越过 slow 返回点后仍存活、且真正在 k 循环里吃 CPU。
    let cpu1 = wait_proc_cpu_alive(
        "dk320.exe",
        Duration::from_millis(2400),
        Duration::from_secs(20),
    )
    .unwrap_or_else(|e| {
        panic!("解冻后目标应越过 slow 返回点继续运行（轮询加固；原 2.4s 固定 sleep）：{e}")
    });
    let cpu2 = wait_proc_cpu_growth("dk320.exe", cpu1, 0.2, Duration::from_secs(10))
        .unwrap_or_else(|e| {
            panic!("保活目标应真正恢复运行（CPU 增量 >0.2s；轮询加固；原 1s 固定 sleep）：{e}")
        });
    assert!(
        cpu2 - cpu1 > 0.2,
        "暂停后保活的目标应真正恢复运行（CPU 增量应 >0.2s；cpu1={cpu1:.2}s cpu2={cpu2:.2}s）"
    );
    let pid = proc_pid("dk320.exe").expect("CPU 采样时目标应仍存活");
    let killed = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/F"])
        .output()
        .expect("跑 taskkill");
    assert!(
        killed.status.success() || proc_pid("dk320.exe").is_none(),
        "taskkill 结束保活目标失败：{}",
        String::from_utf8_lossy(&killed.stderr)
    );
    let mut ended = false;
    for _ in 0..100 {
        if proc_pid("dk320.exe").is_none() {
            ended = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(ended, "保活目标应能被 taskkill 结束（pid {pid}）");

    drop(dir);
    let mut gone = false;
    for _ in 0..60 {
        if !dir_path.exists() {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(gone, "目标退出后测试目录应可删：{}", dir_path.display());
    let _ = std::fs::remove_dir_all(&dir_path);
}

/// 第 326 轮：`next` 越过调用期间**命中 callee 内的用户断点** → 步进被断点打断；此后 `continue` 必须直接跑完退出，
/// 不得在返回地址再假停（reason=step）。旧代码：用户断点分支未清 `temp_break`/`StepState`/TF → continue 回到返回地址时
/// 撞上残留临时断点 0xCC → 假停 `reason=step`（同地址多停一次、continue 语义错）。
#[test]
fn dap_next_over_call_hitting_callee_breakpoint_then_continue_runs_to_exit() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn slow(n: i64) i64 {
    let mut i: i64 = 0
    while i < n {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = slow(1000i64)
    let z = r & 255i64
    return z
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let call_line = find("let r = slow(1000i64)");
    let callee_bp = find("let mut i: i64 = 0"); // 只执行一次（避免 continue 再命中循环断点）
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-next-hit-bp");
    let src = dir.join("nhb.man");
    let exe = dir.join("nhb.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}},{{\"line\":{callee_bp}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains("\"reason\":\"breakpoint\"") && st.contains(&format!("\"line\":{call_line}")),
        "应先停在调用行 {call_line}：{st}"
    );
    // next 越过 slow：slow 内有断点 → 步进途中命中 callee 断点（reason=breakpoint）。
    dap.send("next", "{\"threadId\":1}");
    let nresp = dap.response(dap.seq);
    assert!(nresp.contains("\"success\":true"), "next: {nresp}");
    let mid = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        mid.contains(&format!("\"line\":{callee_bp}")),
        "next 越过调用途中应命中 callee 断点 {callee_bp}：{mid}"
    );
    assert!(
        mid.contains("\"reason\":\"breakpoint\""),
        "callee 断点应 reason=breakpoint：{mid}"
    );
    // continue：步进已被断点打断 → 应直接跑完退出；旧代码会残留 temp_break 在返回地址假停。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":232"),
        "continue 应直接跑完退出（exitCode = 1000 & 255 = 232；旧代码在返回地址假停 reason=step 并多一次 stopped）：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// GL-11e：**panic 故障帧**——程序进入 `#[panic_handler]`（`l.panic`）时 DAP 不能只是跑进 handler
/// （`loop {}` 型永不产生调试事件；`exit` 型直接退出，调试器看不到 panic 发生处）。现在 `l.panic` 入口
/// 有隐藏断点：命中报 `reason=exception` + `panic 故障帧` 文本（含调用者帧名/行号）；`stackTrace` 顶层
/// `l.panic`、调用者帧为 panic 发生处；调用者帧 Locals/`evaluate` 可用；`exceptionInfo` 回
/// `exceptionId=panic`；`continue` 单步越过隐藏断点后继续执行 handler → `exit(9)` 型正常 exitCode=9
/// （不重复 stopped、不误报第二次机会异常）。
#[test]
fn dap_panic_fault_frame_and_exception_info() {
    let src_text = "\
extern \"C\" fn exit(code: i32)

#[panic_handler]
fn on_panic() ! {
    exit(9)
    loop { }
}
fn boom(x: i64) i64 {
    let m = 9223372036854775807i64
    return m + x
}
fn mid(x: i64) i64 {
    let y = x * 2i64 + 1i64
    let r = boom(y)
    return r
}
fn main() i64 {
    let v = 2i64
    let out = mid(v)
    return out & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let boom_line = find("return m + x");
    let mid_line = find("let r = boom(y)");
    let main_line = find("let out = mid(v)");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-panic");
    let src = dir.join("panic.man");
    let exe = dir.join("panic.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );

    // 无用户断点：main → mid → boom 溢出 → call l.panic（`loop {}` 型 handler 会永远进不去事件，
    // 所以这里用 exit(9) 型 handler 验证 continue 之后的正常退出）。
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains("\"reason\":\"exception\""),
        "panic 故障帧应 reason=exception：{st}"
    );
    assert!(
        st.contains("panic 故障帧") && st.contains(&format!("l.boom:{boom_line}")),
        "stopped text 应说明 panic 故障帧并给出 caller 帧 l.boom:{boom_line}：{st}"
    );
    assert!(
        !st.contains("第二次机会"),
        "软件断点 panic 停点不应标第二次机会异常：{st}"
    );

    // exceptionInfo：panic 而非 Win32 异常码。
    dap.send("exceptionInfo", "{\"threadId\":1}");
    let ei = dap.response(dap.seq);
    assert!(
        ei.contains("\"success\":true")
            && ei.contains("\"exceptionId\":\"panic\"")
            && ei.contains("Man panic")
            && ei.contains("\"breakMode\":\"always\"")
            && ei.contains("panic 故障帧")
            && ei.contains("\"typeName\":\"ManPanic\""),
        "exceptionInfo 应回 panic 故障帧：{ei}"
    );

    // 多帧：l.panic 顶层 + l.boom（panic 发生处）/l.mid/main 调用者帧。
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":4"),
        "应有 4 帧（l.panic←l.boom←l.mid←main）：{stack}"
    );
    assert!(
        stack.contains("\"name\":\"l.panic\"")
            && stack.contains("\"name\":\"l.boom\"")
            && stack.contains("\"name\":\"l.mid\"")
            && stack.contains("\"name\":\"main\""),
        "帧名应为 l.panic/l.boom/l.mid/main：{stack}"
    );
    // panic 调用帧 `l.boom` 的行号应指向 panic 表达式行（`return m + x`）；mid/main 为调用行。
    // （ISS-20270101-03 已由 fixer 3376fbaae 修：-g 下 panic/trap 冷块沿用触发检查表达式的行。）
    assert!(
        stack.contains(&format!("\"name\":\"l.boom\",\"line\":{boom_line}"))
            && stack.contains(&format!("\"name\":\"l.mid\",\"line\":{mid_line}"))
            && stack.contains(&format!("\"name\":\"main\",\"line\":{main_line}")),
        "调用者帧行号应为 boom={boom_line}/mid={mid_line}/main={main_line}：{stack}"
    );

    // 调用者帧 Locals：boom 的 m/x、mid 的 y/x、main 的 v。行号指向 panic 表达式行后，
    // 声明行 9 的 `m` 也应可见（ISS-20270101-03 修复后回归）。
    dap.send("scopes", "{\"frameId\":2}");
    let sc = dap.response(dap.seq);
    assert!(
        sc.contains("\"variablesReference\":102"),
        "帧 2 scopes 应给 Locals ref=102：{sc}"
    );
    dap.send("variables", "{\"variablesReference\":102}");
    let vs = dap.response(dap.seq);
    assert!(
        vs.contains("\"name\":\"m\"")
            && vs.contains("\"value\":\"9223372036854775807\"")
            && vs.contains("\"name\":\"x\"")
            && vs.contains("\"value\":\"5\""),
        "panic 故障帧的 boom Locals 应含 m=MAX、x=5：{vs}"
    );
    for (frame, expr, expect) in [
        (2, "m", "9223372036854775807"),
        (2, "x", "5"),
        (3, "y", "5"),
        (3, "x", "2"),
        (4, "v", "2"),
    ] {
        dap.send(
            "evaluate",
            &format!("{{\"expression\":\"{expr}\",\"frameId\":{frame},\"context\":\"watch\"}}"),
        );
        let ev = dap.response(dap.seq);
        assert!(
            ev.contains("\"success\":true") && ev.contains(&format!("\"result\":\"{expect}\"")),
            "panic 故障帧 frameId={frame} evaluate {expr} 应为 {expect}：{ev}"
        );
    }

    // continue：越过隐藏断点后执行 handler → exit(9)；不得再 stopped / 不得报第二次机会异常。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let mut saw_stopped = false;
    let mut exited = String::new();
    for _ in 0..10 {
        let msg = dap.recv();
        if msg.contains("\"event\":\"exited\"") {
            exited = msg;
            break;
        }
        if msg.contains("\"event\":\"stopped\"") {
            saw_stopped = true;
        }
    }
    assert!(
        !saw_stopped,
        "panic 故障帧 continue 后不应再次 stopped（入口 0xCC 未单步越过/补回？）"
    );
    assert!(
        exited.contains("\"exitCode\":9"),
        "exit(9) 型 panic handler 应退出 exitCode=9：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// GL-11e：**panic 隐藏断点对 detach 的影响**——停在用户行断点后 `disconnect {"terminateDebuggee":false}`，
/// detach 必须还原 `l.panic` 入口原字节。否则目标继续跑到 panic 时会在入口撞上裸 0xCC → 未处理断点异常
/// （Win32 退出码 0x80000003）而不是执行 handler 的 `exit(9)`。这里先 OpenProcess 拿目标句柄，再
/// disconnect(false)，等目标真实退出后读 Win32 退出码断言 =9。
#[test]
fn dap_panic_hidden_breakpoint_is_restored_on_detach() {
    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut core::ffi::c_void;
        fn WaitForSingleObject(handle: *mut core::ffi::c_void, ms: u32) -> u32;
        fn GetExitCodeProcess(handle: *mut core::ffi::c_void, code: *mut u32) -> i32;
        fn CloseHandle(handle: *mut core::ffi::c_void) -> i32;
    }
    let src_text = "\
extern \"C\" fn exit(code: i32)

#[panic_handler]
fn on_panic() ! {
    exit(9)
    loop { }
}
fn boom(x: i64) i64 {
    let m = 9223372036854775807i64
    return m + x
}
fn main() i64 {
    let v = 2i64
    let out = boom(v)
    return out & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let bp_line = find("let out = boom(v)");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-panic-detach");
    let src = dir.join("pd.man");
    let exe = dir.join("pd.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(dap.seq);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(dap.seq);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let proc_ev = dap.wait_for("\"event\":\"process\"");
    let pat = "\"systemProcessId\":";
    let pi = proc_ev
        .find(pat)
        .map(|i| i + pat.len())
        .unwrap_or_else(|| panic!("process 事件缺 pid：{proc_ev}"));
    let pid: u32 = proc_ev[pi..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap_or_else(|_| panic!("解析 systemProcessId 失败：{proc_ev}"));
    let stopped = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        stopped.contains(&format!("\"line\":{bp_line}"))
            && stopped.contains("\"reason\":\"breakpoint\""),
        "应先停在用户行断点 {bp_line}：{stopped}"
    );
    // 目标仍停在用户断点（panic 隐藏断点还在内存里）。拿句柄后再 detach(false)。
    let handle = unsafe { OpenProcess(0x0010_0000 | 0x1000, 0, pid) };
    assert!(
        !handle.is_null(),
        "OpenProcess(pid={pid}) 应成功（SYNCHRONIZE|PROCESS_QUERY_LIMITED_INFORMATION）"
    );
    dap.send("disconnect", "{\"terminateDebuggee\":false}");
    let disc = dap.response(dap.seq);
    assert!(
        disc.contains("\"success\":true"),
        "disconnect(false): {disc}"
    );
    assert!(dap.wait_exit(5000), "disconnect(false) 后 DAP 应退出");
    drop(dap);
    let waited = unsafe { WaitForSingleObject(handle, 15_000) };
    let mut code: u32 = 0;
    let got = unsafe { GetExitCodeProcess(handle, &mut code) };
    unsafe {
        CloseHandle(handle);
    }
    assert_eq!(
        waited, 0,
        "detach 后目标应自行跑完退出（WaitForSingleObject=0）"
    );
    assert_ne!(got, 0, "GetExitCodeProcess 应成功");
    assert_eq!(
        code, 9,
        "detach 后目标应执行 panic handler 的 exit(9)；若入口 0xCC 未还原会以未处理断点异常退出（0x80000003）"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// GL-11e：**`loop {}` 型 panic handler**（DAP 测试源里最常见的 handler）——旧行为下 panic 后目标永远
/// 在 handler 里循环、调试器没有任何 stopped 事件（只能手动 pause，且不知道这是 panic）。现在入口隐藏
/// 断点先报 panic 故障帧；`continue` 越过隐藏断点继续执行 handler；随后 `pause` 仍能停在 handler 循环里
/// （reason=pause，栈仍可展开 `l.panic`←`l.boom`←`main`）；`terminate` 正常结束。
#[test]
fn dap_panic_loop_handler_continue_pause_and_terminate() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn boom(x: i64) i64 {
    let m = 9223372036854775807i64
    return m + x
}
fn main() i64 {
    let out = boom(2i64)
    return out & 255i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-panic-loop");
    let src = dir.join("pl.man");
    let exe = dir.join("pl.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );

    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains("\"reason\":\"exception\"") && st.contains("panic 故障帧"),
        "loop 型 handler 也应先停 panic 故障帧：{st}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":3")
            && stack.contains("\"name\":\"l.panic\"")
            && stack.contains("\"name\":\"l.boom\"")
            && stack.contains("\"name\":\"main\""),
        "panic 故障帧应为 l.panic←l.boom←main：{stack}"
    );

    // continue：越过隐藏断点 → 进 handler 的 loop{}；随后 pause 仍应停在 handler 里。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    std::thread::sleep(Duration::from_millis(250));
    dap.send("pause", "{\"threadId\":1}");
    let presp = dap.response(dap.seq);
    assert!(presp.contains("\"success\":true"), "pause: {presp}");
    let pstop = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        pstop.contains("\"reason\":\"pause\""),
        "进 handler loop 后 pause 应 reason=pause：{pstop}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let pstack = dap.response(dap.seq);
    assert!(
        pstack.contains("\"name\":\"l.panic\"") && pstack.contains("\"name\":\"l.boom\""),
        "handler loop 里 pause 的栈仍应含 l.panic/l.boom：{pstack}"
    );

    dap.send("terminate", "{}");
    let term = dap.response(dap.seq);
    assert!(term.contains("\"success\":true"), "terminate: {term}");
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 327 轮：`next` 的「越过调用」边角——**同一行多个调用**（`inc(1) + dbl(2)`，273 同返回行继续单步逻辑）
/// 与**经 fn 指针的间接调用**（`f(10i64)`，`call_return` FF /2 识别）：都不得进入被调函数，应停到下一行
/// （栈 1 帧 main、reason=step），随后 `continue` 跑到退出（exitCode 17）。
#[test]
fn dap_next_over_same_line_calls_and_indirect_call() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn inc(x: i64) i64 {
    return x + 1i64
}
fn dbl(x: i64) i64 {
    return x * 2i64
}
fn main() i64 {
    let a = inc(1i64) + dbl(2i64)
    let b = a & 255i64
    let f: fn(i64) -> i64 = inc
    let c = f(10i64)
    let d = (b + c) & 255i64
    return d
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let l1 = find("let a = inc(1i64) + dbl(2i64)");
    let l2 = find("let b = a & 255i64");
    let l3 = find("let f: fn(i64) -> i64 = inc");
    let l4 = find("let c = f(10i64)");
    let l5 = find("let d = (b + c) & 255i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-next-calls");
    let src = dir.join("nc.man");
    let exe = dir.join("nc.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{l1}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{l1}")),
        "应先停在 l1={l1}：{st}"
    );
    // 依次 next：l1（同行两调用）→ l2 → l3 → l4（间接调用）→ l5；每步应 reason=step、栈 1 帧 main。
    for (from, to) in [(l1, l2), (l2, l3), (l3, l4), (l4, l5)] {
        dap.send("next", "{\"threadId\":1}");
        let n = dap.response(dap.seq);
        assert!(n.contains("\"success\":true"), "next({from}→{to}): {n}");
        let s = dap.wait_for("\"event\":\"stopped\"");
        assert!(
            s.contains(&format!("\"line\":{to}")),
            "next 应停到 l={to}（不进入被调函数）：{s}"
        );
        assert!(
            s.contains("\"reason\":\"step\""),
            "next 应 reason=step：{s}"
        );
        dap.send("stackTrace", "{\"threadId\":1}");
        let stack = dap.response(dap.seq);
        assert!(
            stack.contains("\"totalFrames\":1") && stack.contains("\"name\":\"main\""),
            "next 停住应 1 帧 main（未进入 callee）：{stack}"
        );
    }
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":17"),
        "exitCode 应为 (6 + 11) & 255 = 17：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 327 轮：`stepOut` 穿过**经 fn 指针的调用链**（main → apply → 间接调用 f=inc）：PE 展开求调用者返回地址
/// 对间接调用帧同样成立。bp 在 inc 首行（3 帧）；`stepOut` → 回 apply 的 `let r = f(x)`（2 帧）→ 再 `stepOut`
/// → 回 main 的 `let a = apply(...)`（1 帧）；`continue` → 退出 exitCode=42。
#[test]
fn dap_step_out_through_indirect_call_chain() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn inc(x: i64) i64 {
    let y = x + 1i64
    return y
}
fn apply(f: fn(i64) -> i64, x: i64) i64 {
    let r = f(x)
    return r
}
fn main() i64 {
    let a = apply(inc, 41i64)
    return a & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let inc_first = find("let y = x + 1i64");
    let apply_call = find("let r = f(x)");
    let main_call = find("let a = apply(inc, 41i64)");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-stepout-ind");
    let src = dir.join("soi.man");
    let exe = dir.join("soi.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{inc_first}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains("\"reason\":\"breakpoint\"") && st.contains(&format!("\"line\":{inc_first}")),
        "应停在 inc 首行 {inc_first}：{st}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":3"),
        "inc 断点应 3 帧（inc←apply←main）：{stack}"
    );
    // stepOut #1：回 apply 的 `let r = f(x)`（2 帧）。
    dap.send("stepOut", "{\"threadId\":1}");
    let so1 = dap.response(dap.seq);
    assert!(so1.contains("\"success\":true"), "stepOut#1: {so1}");
    let s1 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        s1.contains(&format!("\"line\":{apply_call}")),
        "stepOut#1 应回 apply 调用行 {apply_call}：{s1}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let st1 = dap.response(dap.seq);
    assert!(
        st1.contains("\"totalFrames\":2"),
        "stepOut#1 后应 2 帧（apply←main）：{st1}"
    );
    // stepOut #2：回 main 的 `let a = apply(inc, 41i64)`（1 帧）。
    dap.send("stepOut", "{\"threadId\":1}");
    let so2 = dap.response(dap.seq);
    assert!(so2.contains("\"success\":true"), "stepOut#2: {so2}");
    let s2 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        s2.contains(&format!("\"line\":{main_call}")),
        "stepOut#2 应回 main 调用行 {main_call}：{s2}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let st2 = dap.response(dap.seq);
    assert!(
        st2.contains("\"totalFrames\":1") && st2.contains("\"name\":\"main\""),
        "stepOut#2 后应 1 帧 main：{st2}"
    );
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":42"),
        "exitCode 应为 41+1=42：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 328 轮：`setBreakpoints` **会话中途更换断点**（实测 78 处 setBreakpoints 全为开局一次；更换/删除旧断点无端到端）：
/// 先停在循环内断点 L1（会多次执行）→ 用第二次 `setBreakpoints` 只保留 L2（循环后一行）并附带一条**无代码行**（验证
/// verified=false + message，不装断点）→ `continue` 不得再在 L1 停（旧断点已撤销/原字节已恢复），应停在 L2 一次；
/// 再 `continue` → 退出 exitCode=5。覆盖 `Debugger::set_breakpoints` 撤销旧断点→装新断点 与 handler 的未验证断点应答。
#[test]
fn dap_set_breakpoints_update_mid_session_replaces_old() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
// no-code-comment-line
fn main() i64 {
    let mut i: i64 = 0
    while i < 5i64 {
        i = i + 1i64
    }
    let z = i & 255i64
    return z
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let loop_line = find("i = i + 1i64");
    let after_line = find("let z = i & 255i64");
    // 注释行：行表里没有可执行代码（verified=false）。
    let no_code_line = find("// no-code-comment-line");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-bp-update");
    let src = dir.join("bpu.man");
    let exe = dir.join("bpu.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    // 初始：只有循环内断点 L1。
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{loop_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp1: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains("\"reason\":\"breakpoint\"") && st.contains(&format!("\"line\":{loop_line}")),
        "应停在循环断点 {loop_line}：{st}"
    );

    // 会话中途更换断点：撤销 L1，只装 L2（+ 一条无代码行 → verified=false + message）。
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{after_line}}},{{\"line\":{no_code_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps2 = dap.response(dap.seq);
    assert!(
        bps2.contains("\"success\":true"),
        "setBreakpoints#2: {bps2}"
    );
    assert!(
        bps2.contains("\"verified\":true") && bps2.contains(&format!("\"line\":{after_line}")),
        "L2 应 verified：{bps2}"
    );
    assert!(
        bps2.contains("\"verified\":false") && bps2.contains("这行没有可执行代码"),
        "无代码行应 verified=false + message：{bps2}"
    );

    // continue：旧断点 L1 已撤销（循环 5 次不得再停 L1）；应停在 L2 一次。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue#1: {cont}");
    let s2 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        s2.contains(&format!("\"line\":{after_line}")),
        "continue 应停在替换后的 L2={after_line}（不得再停已撤销的 L1={loop_line}）：{s2}"
    );
    assert!(
        s2.contains("\"reason\":\"breakpoint\""),
        "L2 应 reason=breakpoint：{s2}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":1") && stack.contains("\"name\":\"main\""),
        "L2 应 1 帧 main：{stack}"
    );
    // 再 continue → 退出 exitCode=5。
    dap.send("continue", "{\"threadId\":1}");
    let cont2 = dap.response(dap.seq);
    assert!(cont2.contains("\"success\":true"), "continue#2: {cont2}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":5"),
        "exitCode 应为 5：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 328 轮：`stepIn` **进入 callee 入口（fn 行）恰有用户断点**——单步事件与断点在同一指令竞争：应停在 callee 入口行、
/// `reason=breakpoint`（326 修复后 `on_breakpoint` 会清 `step`/TF，避免残留步进态）、栈 2 帧（slow←main）；
/// `continue` 直接跑完退出（exitCode=3），不得再假停或被残留 TF 多停一次。
#[test]
fn dap_step_in_landing_on_callee_breakpoint_stops_at_bp() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn slow(n: i64) i64 {
    let mut i: i64 = 0
    while i < n {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = slow(3i64)
    let z = r & 255i64
    return z
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let call_line = find("let r = slow(3i64)");
    let callee_first = find("fn slow(n: i64) i64 {"); // stepIn 停在 callee 入口（fn 行，见 302）；bp 在该行
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-stepin-bp");
    let src = dir.join("sib.man");
    let exe = dir.join("sib.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}},{{\"line\":{callee_first}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(4);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains("\"reason\":\"breakpoint\"") && st.contains(&format!("\"line\":{call_line}")),
        "应先停在调用行 {call_line}：{st}"
    );
    // stepIn：进入 slow，首行有用户断点 → 应停在该行 reason=breakpoint、2 帧。
    dap.send("stepIn", "{\"threadId\":1}");
    let si = dap.response(dap.seq);
    assert!(si.contains("\"success\":true"), "stepIn: {si}");
    let s2 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        s2.contains(&format!("\"line\":{callee_first}")),
        "stepIn 应停/命中 callee 入口行 {callee_first}：{s2}"
    );
    assert!(
        s2.contains("\"reason\":\"breakpoint\""),
        "callee 入口行有断点时应 reason=breakpoint：{s2}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":2") && stack.contains("\"name\":\"l.slow\""),
        "应 2 帧（slow←main）：{stack}"
    );
    // continue：步进态已清 → 直接跑完退出 exitCode=3。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":3"),
        "continue 应直接跑完退出 exitCode=3：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 329 轮：**运行中 `terminate`**（Stop 按钮）必须立即应答并结束目标——旧代码在 `resume` 期间把 terminate/disconnect
/// 一律排队到「停下后」，死循环/长跑目标永远不停 → 请求无响应、DAP 卡死（客户端 Stop 无反应）。
/// 程序为死循环；launch 后等 `process` 事件 + 200ms（确保在跑）→ `terminate` → 5s 内应答 success、DAP 退出、
/// 目标进程被结束（≤5s 消失）、测试目录可删。
#[test]
fn dap_terminate_while_running_responds_and_kills_target() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let mut i: i64 = 0
    while i >= 0i64 {
        i = i + 1i64
    }
    return i & 255i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-term-run");
    let dir_path = dir.as_ref().to_path_buf();
    let src = dir.join("tr.man");
    let exe = dir.join("tr.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let proc_pid = |name: &str| -> Option<u32> {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("IMAGENAME eq {name}"), "/FO", "CSV", "/NH"])
            .output()
            .expect("跑 tasklist");
        let text = String::from_utf8_lossy(&out.stdout);
        let want = format!("\"{}\"", name.to_lowercase());
        for line in text.lines() {
            let t = line.trim();
            if !t.to_lowercase().starts_with(&want) {
                continue;
            }
            let mut parts = t.split(',');
            let _ = parts.next();
            if let Some(pid_field) = parts.next() {
                let digits: String = pid_field.chars().filter(|c| c.is_ascii_digit()).collect();
                if let Ok(pid) = digits.parse::<u32>() {
                    return Some(pid);
                }
            }
        }
        None
    };
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let _ = dap.wait_for("\"event\":\"process\"");
    std::thread::sleep(Duration::from_millis(200));
    assert!(proc_pid("tr.exe").is_some(), "terminate 前目标应在运行");
    let t0 = std::time::Instant::now();
    dap.send("terminate", "{}");
    let term = dap.response(dap.seq);
    let elapsed = t0.elapsed();
    assert!(
        term.contains("\"success\":true"),
        "运行中 terminate 应 success：{term}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "运行中 terminate 应在 5s 内应答（旧代码排队到 stop → 卡死）：{elapsed:?}"
    );
    assert!(
        dap.wait_exit(3000),
        "terminate 后 DAP 应退出（旧代码卡在 wait_loop）"
    );
    drop(dap);
    let mut gone = false;
    for _ in 0..100 {
        if proc_pid("tr.exe").is_none() {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(gone, "terminate 应结束目标进程 tr.exe");
    drop(dir);
    let mut dir_gone = false;
    for _ in 0..60 {
        if !dir_path.exists() {
            dir_gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(dir_gone, "目标结束后测试目录应可删：{}", dir_path.display());
    let _ = std::fs::remove_dir_all(&dir_path);
}

/// 第 329 轮：**运行中 `disconnect {"terminateDebuggee":false}`**（保活脱离）——旧代码同样排队到 stop → 卡死。
/// 程序 `spin(1_500_000_000)`；launch 后 200ms（在跑）→ disconnect(false) → 5s 内应答 success、DAP 退出；
/// 目标仍存活并**自行跑完退出**（≤20s，证明已脱离调试继续运行）；目录可删。
#[test]
fn dap_disconnect_keep_debuggee_while_running_runs_free() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn spin(n: i64) i64 {
    let mut i: i64 = 0
    while i < n {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = spin(1500000000i64)
    return r & 255i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-free-run");
    let dir_path = dir.as_ref().to_path_buf();
    let src = dir.join("dk329.man");
    let exe = dir.join("dk329.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let proc_pid = |name: &str| -> Option<u32> {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("IMAGENAME eq {name}"), "/FO", "CSV", "/NH"])
            .output()
            .expect("跑 tasklist");
        let text = String::from_utf8_lossy(&out.stdout);
        let want = format!("\"{}\"", name.to_lowercase());
        for line in text.lines() {
            let t = line.trim();
            if !t.to_lowercase().starts_with(&want) {
                continue;
            }
            let mut parts = t.split(',');
            let _ = parts.next();
            if let Some(pid_field) = parts.next() {
                let digits: String = pid_field.chars().filter(|c| c.is_ascii_digit()).collect();
                if let Ok(pid) = digits.parse::<u32>() {
                    return Some(pid);
                }
            }
        }
        None
    };
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let _ = dap.wait_for("\"event\":\"process\"");
    std::thread::sleep(Duration::from_millis(200));
    assert!(proc_pid("dk329.exe").is_some(), "disconnect 前目标应在运行");
    let t0 = std::time::Instant::now();
    dap.send("disconnect", "{\"terminateDebuggee\":false}");
    let disc = dap.response(dap.seq);
    let elapsed = t0.elapsed();
    assert!(
        disc.contains("\"success\":true"),
        "运行中 disconnect(false) 应 success：{disc}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "运行中 disconnect(false) 应在 5s 内应答（旧代码排队到 stop → 卡死）：{elapsed:?}"
    );
    assert!(
        dap.wait_exit(3000),
        "disconnect(false) 后 DAP 应退出（旧代码卡在 wait_loop）"
    );
    drop(dap);
    assert!(
        proc_pid("dk329.exe").is_some(),
        "运行中 disconnect(terminateDebuggee=false) 目标应仍存活（保活）"
    );
    // 目标应已脱离调试并自行跑完退出（≤20s；若仍被调试器挂起则永不退出）。
    let mut exited_self = false;
    for _ in 0..400 {
        if proc_pid("dk329.exe").is_none() {
            exited_self = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        exited_self,
        "disconnect(false) 后目标应自行跑完退出（不应被挂起/未脱离）"
    );
    drop(dir);
    let mut dir_gone = false;
    for _ in 0..60 {
        if !dir_path.exists() {
            dir_gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(dir_gone, "目标退出后测试目录应可删：{}", dir_path.display());
    let _ = std::fs::remove_dir_all(&dir_path);
}

/// 第 331 轮：**运行中 `setBreakpoints`** 必须立即应用并应答（旧代码在 `resume` 期间排队到「停下后」——
/// 目标运行中改断点/加断点无响应；若目标自然跑完则请求被丢弃、DAP 退出，客户端报 Disconnected）。
/// 程序 `spin(1_500_000_000)`；launch 后 200ms（在跑）→ `setBreakpoints` 在**循环后**的 `let z = r & 255i64` 行设断点 →
/// 5s 内应答 success/verified；随后目标跑到该行停住（reason=breakpoint）；`continue` → exitCode = 1.5e9 & 255 = 0。
#[test]
fn dap_set_breakpoints_while_running_applies_immediately() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn spin(n: i64) i64 {
    let mut i: i64 = 0
    while i < n {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = spin(1500000000i64)
    let z = r & 255i64
    return z
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let after_line = find("let z = r & 255i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-bp-running");
    let src = dir.join("bpr.man");
    let exe = dir.join("bpr.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let _ = dap.wait_for("\"event\":\"process\"");
    std::thread::sleep(Duration::from_millis(200));
    // 运行中加断点：必须立即应答（不能等停下/目标跑完）。
    let t0 = std::time::Instant::now();
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{after_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(dap.seq);
    let elapsed = t0.elapsed();
    assert!(
        bps.contains("\"success\":true") && bps.contains("\"verified\":true"),
        "运行中 setBreakpoints 应 success/verified：{bps}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "运行中 setBreakpoints 应在 5s 内应答（旧代码排队到停下 → 目标跑完则 Disconnected）：{elapsed:?}"
    );
    // 断点已生效：目标跑到 after_line 应停住。
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains("\"reason\":\"breakpoint\"") && st.contains(&format!("\"line\":{after_line}")),
        "运行中设置的断点应生效（停在 {after_line} reason=breakpoint）：{st}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let stack = dap.response(dap.seq);
    assert!(
        stack.contains("\"totalFrames\":1") && stack.contains("\"name\":\"main\""),
        "after_line 应 1 帧 main：{stack}"
    );
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":0"),
        "exitCode 应为 1500000000 & 255 = 0：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 332 轮：`launch` 错误路径端到端（此前无覆盖）——缺 `program`、可执行文件不存在、`.man` 编译失败 都应
/// 以 **failure 应答**（success=false + 可行动 message）且不崩溃/不脏状态；随后**合法 launch 仍能成功**并跑完整会话
/// （失败路径不应留下半初始化状态；299 的编译失败临时目录应已回收）。
#[test]
fn dap_launch_errors_then_valid_launch_recovers() {
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-launch-err");
    // 合法程序（.exe 路径启动，无需编译）。
    let ok_src = dir.join("ok.man");
    let ok_exe = dir.join("ok.exe");
    std::fs::write(
        &ok_src,
        "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let mut i: i64 = 0
    while i < 500000000i64 {
        i = i + 1i64
    }
    return i & 255i64
}
",
    )
    .unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&ok_exe)
        .arg(&ok_src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译合法程序失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    // 编译失败源码（.man 路径启动 → compile_source 应报「编译失败」并回收临时目录）。
    let bad_src = dir.join("bad.man");
    std::fs::write(
        &bad_src,
        "\
fn main() i64 {
    return undefined_symbol_xyz
}
",
    )
    .unwrap();
    let missing = dir.join("no-such-program.exe");
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    // ① 缺 program。
    dap.send("launch", "{}");
    let r1 = dap.response(dap.seq);
    assert!(
        r1.contains("\"success\":false") && r1.contains("launch 缺少 program"),
        "缺 program 应 failure + 说明：{r1}"
    );
    // ② 可执行文件不存在。
    dap.send(
        "launch",
        &format!("{{\"program\":{}}}", json_path(&missing)),
    );
    let r2 = dap.response(dap.seq);
    assert!(
        r2.contains("\"success\":false") && r2.contains("找不到可执行文件"),
        "不存在的 exe 应 failure + 说明：{r2}"
    );
    // ③ .man 编译失败。
    dap.send(
        "launch",
        &format!("{{\"program\":{}}}", json_path(&bad_src)),
    );
    let r3 = dap.response(dap.seq);
    assert!(
        r3.contains("\"success\":false") && r3.contains("编译失败"),
        ".man 编译失败应 failure + 编译失败：{r3}"
    );
    // 失败路径后 DAP 仍活着；合法 launch 应成功并进入运行。
    dap.send(
        "launch",
        &format!(
            "{{\"program\":{},\"stopOnEntry\":false}}",
            json_path(&ok_exe)
        ),
    );
    let r4 = dap.response(dap.seq);
    assert!(
        r4.contains("\"success\":true"),
        "失败路径后合法 launch 应成功（不得留半初始化状态）：{r4}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(dap.seq);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let _ = dap.wait_for("\"event\":\"process\"");
    // 运行中用 terminate（329 preempt）结束会话。
    dap.send("terminate", "{}");
    let term = dap.response(dap.seq);
    assert!(
        term.contains("\"success\":true"),
        "运行中 terminate: {term}"
    );
    assert!(dap.wait_exit(3000), "terminate 后 DAP 应退出");
    drop(dap);
    // 299：编译失败的临时目录不应残留（`%TEMP%\lanc-dap-<dap pid>`）。
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 333 轮：**运行中查询请求**（`threads`/`stackTrace`/`evaluate`）必须立即应答——旧代码在 `resume` 期间一律排队到
/// 「停下后」：目标运行中（死循环/长跑）时无应答、客户端挂起；目标自然退出时请求丢失 → `Disconnected`。
/// 新语义：`threads` 立即返回当前线程列表（success）；`stackTrace`/`evaluate` 立即 failure「目标正在运行」；随后
/// 运行中 `terminate`（329 preempt）仍能结束会话。
#[test]
fn dap_running_queries_respond_immediately() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let mut i: i64 = 0
    while i >= 0i64 {
        i = i + 1i64
    }
    return i & 255i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-run-query");
    let src = dir.join("rq.man");
    let exe = dir.join("rq.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let proc_pid = |name: &str| -> Option<u32> {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("IMAGENAME eq {name}"), "/FO", "CSV", "/NH"])
            .output()
            .expect("跑 tasklist");
        let text = String::from_utf8_lossy(&out.stdout);
        let want = format!("\"{}\"", name.to_lowercase());
        for line in text.lines() {
            let t = line.trim();
            if !t.to_lowercase().starts_with(&want) {
                continue;
            }
            let mut parts = t.split(',');
            let _ = parts.next();
            if let Some(pid_field) = parts.next() {
                let digits: String = pid_field.chars().filter(|c| c.is_ascii_digit()).collect();
                if let Ok(pid) = digits.parse::<u32>() {
                    return Some(pid);
                }
            }
        }
        None
    };
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let _ = dap.wait_for("\"event\":\"process\"");
    std::thread::sleep(Duration::from_millis(200));

    // threads：运行中立即 success（当前线程列表；旧代码排队 → 无应答）。
    let t0 = std::time::Instant::now();
    dap.send("threads", "{}");
    let th = dap.response(dap.seq);
    let e1 = t0.elapsed();
    assert!(
        th.contains("\"success\":true") && th.contains("\"threads\":[{"),
        "运行中 threads 应 success + 线程列表：{th}"
    );
    assert!(
        e1 < Duration::from_secs(5),
        "运行中 threads 应在 5s 内应答（旧代码排队到停下 → 卡死）：{e1:?}"
    );

    // evaluate：运行中立即 failure「目标正在运行」（不读陈旧停点数据、不挂起）。
    let t0 = std::time::Instant::now();
    dap.send(
        "evaluate",
        "{\"expression\":\"i\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ev = dap.response(dap.seq);
    let e2 = t0.elapsed();
    assert!(
        ev.contains("\"success\":false") && ev.contains("目标正在运行"),
        "运行中 evaluate 应 failure + 目标正在运行：{ev}"
    );
    assert!(
        e2 < Duration::from_secs(5),
        "运行中 evaluate 应在 5s 内应答：{e2:?}"
    );

    // stackTrace：运行中立即 failure「目标正在运行」。
    let t0 = std::time::Instant::now();
    dap.send("stackTrace", "{\"threadId\":1}");
    let st = dap.response(dap.seq);
    let e3 = t0.elapsed();
    assert!(
        st.contains("\"success\":false") && st.contains("目标正在运行"),
        "运行中 stackTrace 应 failure + 目标正在运行：{st}"
    );
    assert!(
        e3 < Duration::from_secs(5),
        "运行中 stackTrace 应在 5s 内应答：{e3:?}"
    );

    // 运行中 terminate 仍立即结束（329 preempt）。
    dap.send("terminate", "{}");
    let term = dap.response(dap.seq);
    assert!(term.contains("\"success\":true"), "terminate: {term}");
    assert!(dap.wait_exit(3000), "terminate 后 DAP 应退出");
    drop(dap);
    let mut gone = false;
    for _ in 0..100 {
        if proc_pid("rq.exe").is_none() {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(gone, "terminate 应结束目标 rq.exe");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 334 轮：**异常停住 + `exceptionInfo`**（此前异常停住与 `exceptionInfo` 均无测试；`exceptionInfo` 请求未实现 →
/// 客户端在 reason=exception 停住后会收到「不支持的 DAP 请求：exceptionInfo」）。程序在 `unsafe` 里解引用空指针
/// （访问冲突 0xC0000005）：应停 `reason=exception`；`exceptionInfo` 返回 `exceptionId`/`description`/`breakMode`/`details`；
/// `continue` 以 DBG_EXCEPTION_NOT_HANDLED 交回程序 → **第二次机会**再停（message 标「第二次机会」）→ 再 continue → 目标以 0xC0000005 退出（exited 事件）。
#[test]
fn dap_exception_stop_and_exception_info() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let p: *const i64 = 0i64 as *const i64
    let mut v: i64 = 0
    unsafe {
        v = *p
    }
    return v
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-exception");
    let src = dir.join("exc.man");
    let exe = dir.join("exc.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    // 空指针解引用 → 访问冲突，DAP 第一次机会停住 reason=exception。
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains("\"reason\":\"exception\""),
        "空指针解引用应 reason=exception：{st}"
    );
    assert!(st.contains("异常 0x"), "异常停住 message 应含异常码：{st}");
    // exceptionInfo：应 success 并给出 exceptionId/description/breakMode/details。
    dap.send("exceptionInfo", "{\"threadId\":1}");
    let ei = dap.response(dap.seq);
    assert!(
        ei.contains("\"success\":true"),
        "exceptionInfo 应 success（旧代码：不支持的 DAP 请求）：{ei}"
    );
    assert!(
        ei.contains("\"exceptionId\":\"0xc0000005\"")
            && ei.contains("访问冲突")
            && ei.contains("\"breakMode\":\"always\""),
        "exceptionInfo 应含 0xc0000005/访问冲突/always：{ei}"
    );
    // continue：DBG_EXCEPTION_NOT_HANDLED 交回程序 → 程序未处理 → **第二次机会**异常再停（message 标「第二次机会」）。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let second = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        second.contains("\"reason\":\"exception\"")
            && second.contains("异常 0xc0000005")
            && second.contains("第二次机会"),
        "continue 后应第二次机会再停（message 含 第二次机会）：{second}"
    );
    // 第二次机会再 continue（NOT_HANDLED）→ 目标异常终止（exitCode 0xC0000005 = 3221225477）。
    dap.send("continue", "{\"threadId\":1}");
    let cont2 = dap.response(dap.seq);
    assert!(cont2.contains("\"success\":true"), "continue#2: {cont2}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":3221225477"),
        "未处理异常退出码应为 0xC0000005=3221225477：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 335 轮：`exceptionInfo` 错误路径——① 未开始调试（initialize 后、launch 前）→ failure「尚未开始调试」；
/// ② 停在**非异常**断点（reason=breakpoint）→ failure「当前未停在异常上」；随后 `continue` 正常跑完（exitCode=42）。
/// 旧代码（334 前）两种情况都回「不支持的 DAP 请求：exceptionInfo」→ 本轮断言 FAILED；334 后给出明确错误。
#[test]
fn dap_exception_info_error_paths() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let r = 42i64
    return r
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let r_line = find("let r = 42i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-exc-err");
    let src = dir.join("ee.man");
    let exe = dir.join("ee.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    // ① launch 前：无调试会话 → failure「尚未开始调试」。
    dap.send("exceptionInfo", "{\"threadId\":1}");
    let r1 = dap.response(dap.seq);
    assert!(
        r1.contains("\"success\":false") && r1.contains("尚未开始调试"),
        "未 launch 时 exceptionInfo 应 failure「尚未开始调试」：{r1}"
    );

    // ② 停在普通断点（非异常）→ failure「当前未停在异常上」。
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(dap.seq);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{r_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(dap.seq);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(dap.seq);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains("\"reason\":\"breakpoint\"") && st.contains(&format!("\"line\":{r_line}")),
        "应停在断点 {r_line}：{st}"
    );
    dap.send("exceptionInfo", "{\"threadId\":1}");
    let r2 = dap.response(dap.seq);
    assert!(
        r2.contains("\"success\":false") && r2.contains("当前未停在异常上"),
        "非异常停点 exceptionInfo 应 failure「当前未停在异常上」：{r2}"
    );

    // 之后 continue 正常跑完（exitCode 42）；错误请求不影响会话状态。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":42"),
        "exitCode 应为 42：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 338 轮：**异常停住后的步进语义**（此前只有 `continue`）——停在第一次机会异常（`reason=exception`）后：
/// `next` 会把异常以 `DBG_EXCEPTION_NOT_HANDLED` 交回程序，程序未处理 → **第二次机会**异常再停（message 标
/// 「第二次机会」）；再 `stepOut`（顶层无 Man 调用者 → 交回/结束）→ 进程以 0xC0000005=3221225477 退出。
#[test]
fn dap_exception_next_then_step_out_ends_process() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let p: *const i64 = 0i64 as *const i64
    let mut v: i64 = 0
    unsafe {
        v = *p
    }
    return v
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-exc-step");
    let src = dir.join("es.man");
    let exe = dir.join("es.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let first = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        first.contains("\"reason\":\"exception\"")
            && first.contains("异常 0xc0000005")
            && !first.contains("第二次机会"),
        "应先停第一次机会异常（不含「第二次机会」）：{first}"
    );
    // next：NOT_HANDLED 交回 → 未处理 → 第二次机会异常再停。
    dap.send("next", "{\"threadId\":1}");
    let nr = dap.response(dap.seq);
    assert!(nr.contains("\"success\":true"), "next: {nr}");
    let second = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        second.contains("\"reason\":\"exception\"")
            && second.contains("异常 0xc0000005")
            && second.contains("第二次机会"),
        "next 后应第二次机会再停：{second}"
    );
    // stepOut：顶层 main 无 Man 调用者 → 直接结束进程（0xC0000005 = 3221225477）。
    dap.send("stepOut", "{\"threadId\":1}");
    let so = dap.response(dap.seq);
    assert!(so.contains("\"success\":true"), "stepOut: {so}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":3221225477"),
        "异常未处理进程应以 0xC0000005=3221225477 退出：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 340 轮：**异常停住后的 `stepIn`**（338 已测 `next`/`stepOut`；`stepIn` 边界补上）——停在第一次机会异常后
/// `stepIn`：故障指令非 call → TF 单步 + `DBG_EXCEPTION_NOT_HANDLED` 交回 → 指令再次触发访问冲突 → **第二次机会**
/// 异常再停（message 含「第二次机会」）；再 `continue` → 进程以 0xC0000005=3221225477 退出。
#[test]
fn dap_exception_step_in_then_continue_ends_process() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let p: *const i64 = 0i64 as *const i64
    let mut v: i64 = 0
    unsafe {
        v = *p
    }
    return v
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-exc-stepin");
    let src = dir.join("esi.man");
    let exe = dir.join("esi.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let first = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        first.contains("\"reason\":\"exception\"")
            && first.contains("异常 0xc0000005")
            && !first.contains("第二次机会"),
        "应先停第一次机会异常：{first}"
    );
    // stepIn：fault 指令非 call → 单步 + NOT_HANDLED → 第二次机会异常再停。
    dap.send("stepIn", "{\"threadId\":1}");
    let si = dap.response(dap.seq);
    assert!(si.contains("\"success\":true"), "stepIn: {si}");
    let second = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        second.contains("\"reason\":\"exception\"")
            && second.contains("异常 0xc0000005")
            && second.contains("第二次机会"),
        "stepIn 后应第二次机会再停：{second}"
    );
    // continue（第二次机会 NOT_HANDLED）→ 进程异常终止。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":3221225477"),
        "异常未处理进程应以 0xC0000005=3221225477 退出：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 342 轮：`initialize` 能力位必须与已实现请求一致——334 已实现 `exceptionInfo`，但 `capabilities()` 曾把
/// `supportsExceptionInfoRequest` 标 false → 合规客户端按能力位不会发 `exceptionInfo`（该请求形同虚设）。
/// 本测试核：`supportsExceptionInfoRequest=true`、`supportsTerminateRequest=true`、`supportTerminateDebuggee=true`、
/// `supportsConfigurationDoneRequest=true`，且未实现能力保持 false（`supportsConditionalBreakpoints`/
/// `supportsStepBack`/`supportsExceptionOptions`）。
#[test]
fn dap_initialize_advertises_exception_info_capability() {
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    for needle in [
        "\"supportsExceptionInfoRequest\":true",
        "\"supportsTerminateRequest\":true",
        "\"supportTerminateDebuggee\":true",
        "\"supportsConfigurationDoneRequest\":true",
    ] {
        assert!(
            init.contains(needle),
            "initialize 能力位应含 {needle}（与已实现请求一致）：{init}"
        );
    }
    for needle in [
        "\"supportsConditionalBreakpoints\":false",
        "\"supportsHitConditionalBreakpoints\":false",
        "\"supportsStepBack\":false",
        "\"supportsExceptionOptions\":false",
    ] {
        assert!(init.contains(needle), "未实现能力应保持 {needle}：{init}");
    }
    let _ = dap.wait_for("\"event\":\"initialized\"");
    dap.send("disconnect", "{\"terminateDebuggee\":true}");
    let _ = dap.response(dap.seq);
    let _ = dap.wait_exit(3000);
    drop(dap);
}

/// 第 343 轮：**条件断点/命中次数/日志点不支持时不得静默当普通断点**——此前 `setBreakpoints` 请求里带
/// `condition`/`hitCondition`/`logMessage` 时只取 `line`：用户以为条件生效，实际每次都停。新语义：这些项
/// 不安装、逐项 `verified=false` + 明确说明；普通行断点行为不变（其它测试覆盖）。
#[test]
fn dap_conditional_hit_and_log_breakpoints_are_rejected() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let mut i: i64 = 0
    while i < 5i64 {
        i = i + 1i64
    }
    return 0
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let init_line = find("let mut i: i64 = 0");
    let loop_line = find("i = i + 1i64");
    let ret_line = find("return 0");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-cond-bp");
    let src = dir.join("cb.man");
    let exe = dir.join("cb.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    // 三种不支持的断点一起请求：条件（循环体）、命中次数（初始化行）、日志点（return 行）。
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{loop_line},\"condition\":\"i == 3\"}},{{\"line\":{init_line},\"hitCondition\":\"2\"}},{{\"line\":{ret_line},\"logMessage\":\"hit {{i}}\"}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(dap.seq);
    assert!(
        bps.contains("\"success\":true"),
        "setBreakpoints 应 success：{bps}"
    );
    assert!(
        bps.contains("不支持条件断点") && bps.contains("condition"),
        "条件断点应 verified=false + 说明：{bps}"
    );
    assert!(
        bps.contains("不支持命中次数断点") && bps.contains("hitCondition"),
        "命中次数断点应 verified=false + 说明：{bps}"
    );
    assert!(
        bps.contains("不支持日志点") && bps.contains("logMessage"),
        "日志点应 verified=false + 说明：{bps}"
    );
    assert!(
        !bps.contains("\"verified\":true"),
        "三个不支持项都不得 verified=true：{bps}"
    );
    // 都不安装 → 配置完成后直接跑到退出，不应停在循环/初始化/return 行。
    dap.send("configurationDone", "{}");
    let done = dap.response(dap.seq);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let _ = dap.wait_for("\"event\":\"process\"");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":0"),
        "不支持的断点不应生效（应直接退出 0）：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 344 轮：**`stepIn` 在间接调用返回行**（`return cb(x)`，fn 指针）——307 已测直接 `return g()`、304 已测
/// `let y = cb(x)` 间接调用；间接返回行未单独测。bp 在 `apply` 的 `return cb(x)` → `stepIn` 应进入 `double`
/// （3 帧 double←apply←main），`continue` 退出码 20（double(10)）。
#[test]
fn dap_step_in_on_indirect_return_line_enters_callee() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn double(x: i64) i64 {
    return x * 2i64
}
fn apply(cb: fn(i64) -> i64, x: i64) i64 {
    return cb(x)
}
fn main() i64 {
    let f: fn(i64) -> i64 = double
    return apply(f, 10i64)
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let ret_line = find("return cb(x)");
    // stepIn 进入被调函数停在函数入口行（fn 行；328 同）；见下断言。
    let dbl_line = find("fn double(x: i64) i64 {");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-indirect-ret");
    let src = dir.join("ir.man");
    let exe = dir.join("ir.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{ret_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(dap.seq);
    assert!(
        bps.contains("\"success\":true") && bps.contains("\"verified\":true"),
        "bp: {bps}"
    );
    dap.send("configurationDone", "{}");
    let done = dap.response(dap.seq);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains("\"reason\":\"breakpoint\"") && st.contains(&format!("\"line\":{ret_line}")),
        "应停在 apply 的 return cb(x) 行 {ret_line}：{st}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let before = dap.response(dap.seq);
    assert!(
        before.contains("\"totalFrames\":2") && before.contains("apply") && before.contains("main"),
        "stepIn 前应 2 帧 apply←main：{before}"
    );
    // stepIn：进入间接调用目标 double。
    dap.send("stepIn", "{\"threadId\":1}");
    let si = dap.response(dap.seq);
    assert!(si.contains("\"success\":true"), "stepIn: {si}");
    let st2 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st2.contains("\"line\":") && st2.contains("\"reason\":\"step\""),
        "stepIn 后应 reason=step 停在 double：{st2}"
    );
    dap.send("stackTrace", "{\"threadId\":1}");
    let after = dap.response(dap.seq);
    assert!(
        after.contains("\"totalFrames\":3")
            && after.contains("double")
            && after.contains("apply")
            && after.contains("main"),
        "stepIn 后应 3 帧 double←apply←main：{after}"
    );
    assert!(
        after.contains(&format!("\"line\":{dbl_line}")),
        "double 帧应在行 {dbl_line}：{after}"
    );
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":20"),
        "exitCode 应为 20：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 345 轮：`stackTrace` 按 DAP `startFrame`/`levels` 分页（此前忽略参数：请求 `startFrame:1, levels:1` 仍回全部帧）。
/// 3 帧 deep←mid←main 停 deep：完整 → 3 帧 id 1/2/3；`startFrame=1,levels=1` → totalFrames 仍 3、只回 1 帧 id=2（mid）；
/// `startFrame=2,levels=0` → 只回 1 帧 id=3（main）；`startFrame=9` → 空列表；`scopes frameId=2` 仍成功（id 语义不变）。
#[test]
fn dap_stack_trace_honors_start_frame_and_levels() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn deep(x: i64) i64 {
    return x + 1i64
}
fn mid(x: i64) i64 {
    return deep(x)
}
fn main() i64 {
    return mid(1i64)
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let deep_line = find("return x + 1i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-st-paging");
    let src = dir.join("sp.man");
    let exe = dir.join("sp.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{deep_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(dap.seq);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(dap.seq);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let _ = dap.wait_for("\"event\":\"stopped\"");

    // 完整：3 帧 id 1(deep)/2(mid)/3(main)。
    dap.send("stackTrace", "{\"threadId\":1}");
    let full = dap.response(dap.seq);
    assert!(
        full.contains("\"totalFrames\":3")
            && full.contains("\"id\":1")
            && full.contains("\"id\":2")
            && full.contains("\"id\":3")
            && full.contains("deep")
            && full.contains("mid")
            && full.contains("main"),
        "完整栈应 3 帧 deep←mid←main：{full}"
    );

    // 分页：startFrame=1, levels=1 → totalFrames=3、仅 1 帧 id=2（mid）。
    dap.send(
        "stackTrace",
        "{\"threadId\":1,\"startFrame\":1,\"levels\":1}",
    );
    let page = dap.response(dap.seq);
    assert!(
        page.contains("\"totalFrames\":3"),
        "分页响应 totalFrames 仍应为完整 3：{page}"
    );
    assert!(
        page.contains("\"id\":2")
            && page.contains("mid")
            && !page.contains("\"id\":1")
            && !page.contains("\"id\":3"),
        "startFrame=1,levels=1 应只回 id=2（mid），不得回 id=1/3：{page}"
    );
    assert_eq!(
        page.matches("\"id\":").count(),
        1,
        "分页响应应只含 1 个帧（id 计数）：{page}"
    );

    // startFrame=2, levels=0（0=不限）→ 仅 1 帧 id=3（main）。
    dap.send(
        "stackTrace",
        "{\"threadId\":1,\"startFrame\":2,\"levels\":0}",
    );
    let tail = dap.response(dap.seq);
    assert!(
        tail.contains("\"totalFrames\":3")
            && tail.contains("\"id\":3")
            && tail.contains("main")
            && !tail.contains("\"id\":1")
            && !tail.contains("\"id\":2"),
        "startFrame=2,levels=0 应只回 id=3（main）：{tail}"
    );

    // startFrame 越界 → 空列表（totalFrames 仍 3）。
    dap.send("stackTrace", "{\"threadId\":1,\"startFrame\":9}");
    let empty = dap.response(dap.seq);
    assert!(
        empty.contains("\"totalFrames\":3") && empty.contains("\"stackFrames\":[]"),
        "startFrame 越界应空 stackFrames + totalFrames=3：{empty}"
    );

    // 帧 id 语义不变：scopes frameId=2（mid 调用者帧）仍成功。
    dap.send("scopes", "{\"frameId\":2}");
    let sc = dap.response(dap.seq);
    assert!(
        sc.contains("\"success\":true"),
        "scopes frameId=2 应仍成功（id 为完整栈序号）：{sc}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":2"),
        "exitCode 应为 2：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 346 轮：**畸形/未知 DAP 请求健壮性**——不得 panic/挂起，应逐项 failure + 可读 message；会话仍可用。
/// 覆盖：未知命令、`setBreakpoints` 缺 source.path、`launch` 缺 program（类型错）、`evaluate` 语法错/空串/未知变量、
/// `scopes` frameId 越界、`stackTrace` 负 startFrame；最后 continue 正常跑完 exit 7。
#[test]
fn dap_malformed_requests_report_errors_without_crashing() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let r = 7i64
    return r
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let r_line = find("let r = 7i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-malformed");
    let src = dir.join("mf.man");
    let exe = dir.join("mf.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");

    // ① 未知命令（launch 前）。
    dap.send("bogusRequest", "{}");
    let r1 = dap.response(dap.seq);
    assert!(
        r1.contains("\"success\":false") && r1.contains("不支持的 DAP 请求"),
        "未知命令应 failure「不支持的 DAP 请求」：{r1}"
    );
    // ② setBreakpoints 缺 source.path。
    dap.send("setBreakpoints", "{}");
    let r2 = dap.response(dap.seq);
    assert!(
        r2.contains("\"success\":false") && r2.contains("setBreakpoints 缺少 source.path"),
        "缺 source.path 应 failure：{r2}"
    );
    // ③ launch 缺 program（数字类型）。
    dap.send("launch", "{\"program\":123}");
    let r3 = dap.response(dap.seq);
    assert!(
        r3.contains("\"success\":false") && r3.contains("launch 缺少 program"),
        "program 类型错应 failure：{r3}"
    );
    // ④ launch 前 evaluate：**纯表达式**仍可求值（既有行为，不依赖停点/会话）：1 + 2 → 3；不 panic。
    dap.send("evaluate", "{\"expression\":\"1 + 2\",\"frameId\":1}");
    let r4 = dap.response(dap.seq);
    assert!(
        r4.contains("\"success\":true") && r4.contains("\"result\":\"3\""),
        "launch 前纯表达式 evaluate 应得 3（既有行为）：{r4}"
    );

    // 正常启动 + bp。
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(dap.seq);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{r_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(dap.seq);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(dap.seq);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let _ = dap.wait_for("\"event\":\"stopped\"");

    // ⑤ evaluate 语法错 → failure（不崩、不挂）。
    dap.send(
        "evaluate",
        "{\"expression\":\"1 +\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ev1 = dap.response(dap.seq);
    assert!(
        ev1.contains("\"success\":false") && !ev1.contains("\"result\""),
        "evaluate 语法错应 failure：{ev1}"
    );
    // ⑥ evaluate 空表达式 → failure（或 success；不得 panic）——记录行为并断言 success=false。
    dap.send(
        "evaluate",
        "{\"expression\":\"\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ev2 = dap.response(dap.seq);
    assert!(
        ev2.contains("\"success\":false"),
        "evaluate 空表达式应 failure：{ev2}"
    );
    // ⑦ evaluate 未知变量 → failure（含变量名/原因）。
    dap.send(
        "evaluate",
        "{\"expression\":\"undefined_xyz\",\"frameId\":1,\"context\":\"watch\"}",
    );
    let ev3 = dap.response(dap.seq);
    assert!(
        ev3.contains("\"success\":false") && ev3.contains("undefined_xyz"),
        "evaluate 未知变量应 failure 且点名：{ev3}"
    );
    // ⑧ scopes frameId 越界 → failure。
    dap.send("scopes", "{\"frameId\":99}");
    let sc = dap.response(dap.seq);
    assert!(
        sc.contains("\"success\":false") && sc.contains("越界"),
        "scopes frameId 越界应 failure：{sc}"
    );
    // ⑨ stackTrace 负 startFrame：不得 panic/挂起；返回 success（按 0 处理或空）。
    dap.send("stackTrace", "{\"threadId\":1,\"startFrame\":-1}");
    let st = dap.response(dap.seq);
    assert!(
        st.contains("\"success\":true") && st.contains("\"totalFrames\":1"),
        "stackTrace 负 startFrame 应 success 且 totalFrames=1：{st}"
    );
    // 会话仍可用：continue 正常跑完。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":7"),
        "exitCode 应为 7：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 347 轮探针（第 426 轮按实际行为更正注释）：停在 `main` 的调用行做 `stepOut`——当前帧就是 `main`，
/// `stepOut` 目标 = 离开 `main`（返回地址在 CRT，不设临时断点）→ 运行途中命中**下一行**的用户断点只停一次
/// （reason=breakpoint），随后 continue 不再重复停并退出 3。**注意**：这并未覆盖「在 callee 内 stepOut 回调用者、
/// 返回地址处有用户断点」的场景；真正的 callee→caller 返回地址场景由第 426 轮
/// `dap_step_out_from_callee_with_user_breakpoints_at_call_and_next_line` 覆盖（StepOut 两处也补了
/// `!breakpoints.contains_key(&ret)` 守护）。
#[test]
fn dap_step_out_to_return_addr_with_user_breakpoint_stops_once() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn touch(x: i64) i64 {
    return x + 1i64
}
fn main() i64 {
    let a = 5i64
    let _ = touch(a)
    let b = 3i64
    return b
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let call_line = find("let _ = touch(a)");
    let after_line = find("let b = 3i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-stepout-retbp");
    let src = dir.join("sr.man");
    let exe = dir.join("sr.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}},{{\"line\":{after_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(dap.seq);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(dap.seq);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{call_line}")),
        "应先停 call 行 {call_line}：{st}"
    );
    // stepOut：返回地址=下一行起点（用户断点处）→ 只应停一次（reason=breakpoint 或 step，行 after_line）。
    dap.send("stepOut", "{\"threadId\":1}");
    let so = dap.response(dap.seq);
    assert!(so.contains("\"success\":true"), "stepOut: {so}");
    let st2 = dap.wait_for("\"event\":\"stopped\"");
    eprintln!("STEPOUT_STOP: {st2}");
    assert!(
        st2.contains(&format!("\"line\":{after_line}")),
        "stepOut 应停在下一行 {after_line}：{st2}"
    );
    // continue：不得在同一地址再停一次；应直接退出（exit 3）。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    eprintln!("AFTER_CONTINUE: {exited}");
    assert!(
        exited.contains("\"event\":\"exited\"") && exited.contains("\"exitCode\":3"),
        "continue 后应直接退出 exitCode=3（不得同址双停）：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 348 轮：**运行中 `scopes`/`variables` 立即 failure「目标正在运行」**——333 把 `threads`/`stackTrace`/`scopes`/
/// `variables`/`evaluate` 都纳入运行中立即处理（threads 回列表；其余 failure「目标正在运行」），但 333 端到端只测了
/// `threads`/`evaluate`/`stackTrace`；本轮补齐 `scopes`/`variables`（旧代码在 resume 期间排队到停下 → 死循环目标
/// 永不回应而超时）。随后运行中 `terminate` 仍立即结束、DAP 退出。
#[test]
fn dap_running_scopes_and_variables_fail_immediately() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let mut i: i64 = 0
    while i >= 0i64 {
        i = i + 1i64
    }
    return i & 255i64
}
";
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-run-sv");
    let src = dir.join("sv.man");
    let exe = dir.join("sv.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let _ = dap.wait_for("\"event\":\"process\"");
    std::thread::sleep(Duration::from_millis(200));

    // scopes：运行中立即 failure「目标正在运行」（5s 内；旧代码排队→死循环永不回应）。
    let t0 = std::time::Instant::now();
    dap.send("scopes", "{\"frameId\":1}");
    let sc = dap.response(dap.seq);
    let e1 = t0.elapsed();
    assert!(
        sc.contains("\"success\":false") && sc.contains("目标正在运行"),
        "运行中 scopes 应 failure + 目标正在运行：{sc}"
    );
    assert!(
        e1 < Duration::from_secs(5),
        "运行中 scopes 应在 5s 内应答：{e1:?}"
    );

    // variables：运行中立即 failure「目标正在运行」。
    let t0 = std::time::Instant::now();
    dap.send("variables", "{\"variablesReference\":1}");
    let va = dap.response(dap.seq);
    let e2 = t0.elapsed();
    assert!(
        va.contains("\"success\":false") && va.contains("目标正在运行"),
        "运行中 variables 应 failure + 目标正在运行：{va}"
    );
    assert!(
        e2 < Duration::from_secs(5),
        "运行中 variables 应在 5s 内应答：{e2:?}"
    );

    // 运行中 terminate 仍立即结束（329 preempt）。
    dap.send("terminate", "{}");
    let term = dap.response(dap.seq);
    assert!(term.contains("\"success\":true"), "terminate: {term}");
    assert!(dap.wait_exit(3000), "terminate 后 DAP 应退出");
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 354 轮：**无效 `variablesReference` 不得静默回寄存器**——`scopes` 约定的有效引用是：`1`=Registers、`2`=当前帧
/// Locals、`100+N`=调用者帧 N 的 Locals、`≥1000`=聚合子变量。旧 `variables` 把“其余”（`0`、`3..99`）**当成寄存器**
/// 返回（客户端拿过期/错引用的 ref=0 会得到一堆寄存器，误导）；301 已让 `100+N` 越界报错、这里把无效引用也明确报错
/// （`≥1000` 聚合越界仍返回空——既有边界）。有效引用（1/2/100+N）行为不变。
#[test]
fn dap_variables_invalid_reference_errors() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let mut i: i64 = 0
    while i < 2i64 {
        i = i + 1i64
    }
    return 0
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let loop_line = find("i = i + 1i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-var-ref");
    let src = dir.join("vr.man");
    let exe = dir.join("vr.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{loop_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(dap.seq);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(dap.seq);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let _ = dap.wait_for("\"event\":\"stopped\"");

    // 有效引用：1=Registers、2=当前帧 Locals、3=Globals → 均 success（本测试源无 static → Globals 空列表）。
    dap.send("variables", "{\"variablesReference\":1}");
    let regs = dap.response(dap.seq);
    assert!(
        regs.contains("\"success\":true") && regs.contains("\"variables\":[{"),
        "ref=1 应 success 且回寄存器列表：{regs}"
    );
    dap.send("variables", "{\"variablesReference\":2}");
    let loc = dap.response(dap.seq);
    assert!(
        loc.contains("\"success\":true") && loc.contains("i"),
        "ref=2 应 success 且回 Locals（含 i）：{loc}"
    );
    dap.send("variables", "{\"variablesReference\":3}");
    let glob = dap.response(dap.seq);
    assert!(
        glob.contains("\"success\":true") && glob.contains("\"variables\":["),
        "ref=3 应 success 且回 Globals 列表（无 static 时为空）：{glob}"
    );

    // 无效引用 0 与 4..99：应明确 failure（不得静默回寄存器；3=Globals 已有效）。
    for bad in [0u32, 4, 50, 99] {
        dap.send("variables", &format!("{{\"variablesReference\":{bad}}}"));
        let r = dap.response(dap.seq);
        assert!(
            r.contains("\"success\":false") && r.contains("无效"),
            "variablesReference={bad} 应 failure 含「无效」（不得静默回寄存器）：{r}"
        );
        assert!(
            !r.contains("\"variables\":[{"),
            "variablesReference={bad} 不应返回变量列表：{r}"
        );
    }
    // 100+N 越界仍报「越界」（301 既有语义）。
    dap.send("variables", "{\"variablesReference\":100}");
    let oob = dap.response(dap.seq);
    assert!(
        oob.contains("\"success\":false") && oob.contains("越界"),
        "ref=100 应 failure 越界：{oob}"
    );
    // GL-11e 切片 2：调用者帧 Registers ref=200+N 也校验（N≥2 且 ≤ 当前帧数；本停点只有 1 帧）。
    for bad in [200u64, 201, 203, 299] {
        dap.send("variables", &format!("{{\"variablesReference\":{bad}}}"));
        let r = dap.response(dap.seq);
        assert!(
            r.contains("\"success\":false")
                && (r.contains("越界") || r.contains("无效"))
                && !r.contains("\"variables\":[{"),
            "调用者帧 Registers ref={bad} 应 failure（越界/无效；不得返回列表）：{r}"
        );
    }
    for bad in [300u64, 999] {
        dap.send("variables", &format!("{{\"variablesReference\":{bad}}}"));
        let r = dap.response(dap.seq);
        assert!(
            r.contains("\"success\":false") && r.contains("无效"),
            "ref={bad} 应 failure 无效：{r}"
        );
    }

    // 清掉循环行断点再 continue（否则下一轮循环又命中同一 bp 停住，不会退出）。
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[]}}",
            json_path(&src)
        ),
    );
    let cleared = dap.response(dap.seq);
    assert!(cleared.contains("\"success\":true"), "清断点: {cleared}");
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":0"),
        "exitCode 应为 0：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 359 轮：**别的文件里的行断点不得按主源行表验证/安装**——旧 `setBreakpoints` 完全不看 `source.path`，
/// 只要行号在主源行表里就 `verified=true` 并装到主源对应行（在库源码/别的文件设断点会停到主源同号行）；
/// 且外来文件会进 `breakpoints` 映射，`configurationDone` 取 BTreeMap 首 key 当 frame source → 帧报错文件。
/// 现：按 DWARF compile unit 的主源路径校验；外来文件逐项 `verified=false` + 说明、不安装、不写映射、
/// 不污染已有断点与 frame source。拿不到编译源时保持既有宽松行为。
#[test]
fn dap_breakpoints_in_other_file_are_rejected() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let a: i64 = 1i64
    let b = a + 2i64
    return b
}
";
    let other_text =
        "fn main() i64 {\n    let a: i64 = 1i64\n    let b = a + 2i64\n    return b\n}\n";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let bp_line = find("let b = a + 2i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-foreign-bp");
    let src = dir.join("src.man");
    let other = dir.join("other.man");
    let exe = dir.join("src.exe");
    std::fs::write(&src, src_text).unwrap();
    std::fs::write(&other, other_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");

    // ① 外来文件 other.man 的行断点：应逐项 verified=false + 说明（不得 verified=true）。
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&other)
        ),
    );
    let obp = dap.response(dap.seq);
    assert!(
        obp.contains("\"verified\":false") && !obp.contains("\"verified\":true"),
        "外来文件断点不应 verified=true：{obp}"
    );
    assert!(
        obp.contains("不在本次调试的源码里") && obp.contains("src.man"),
        "外来文件断点应说明不在本次调试源码里并点名主源：{obp}"
    );

    // ② 主源 src.man 的同号行断点：verified=true。
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let sbp = dap.response(dap.seq);
    assert!(
        sbp.contains("\"verified\":true") && !sbp.contains("\"verified\":false"),
        "主源断点应 verified=true：{sbp}"
    );

    dap.send("configurationDone", "{}");
    let done = dap.response(dap.seq);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{bp_line}")),
        "应停在主源行 {bp_line}：{st}"
    );
    // ③ 帧 source 必须是主源（不得被外来文件污染成 other.man）。
    dap.send(
        "stackTrace",
        "{\"threadId\":1,\"startFrame\":0,\"levels\":1}",
    );
    let trace = dap.response(dap.seq);
    assert!(
        trace.contains("src.man") && !trace.contains("other.man"),
        "帧 source 应为主源 src.man（不得是 other.man）：{trace}"
    );

    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(exited.contains("\"exitCode\":3"), "退出码应为 3：{exited}");
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 367 轮：**`frameId` 0 / 负数 / 缺省 → 当前帧（frame 1）** 的宽松默认语义（`scopes`/`evaluate`；
/// 源码 `.unwrap_or(1).max(1)`）。295 只测了帧 1/2/9；0/负数/缺省此前未覆盖——客户端传 0（旧式/1 基混淆）或
/// 漏字段时不应报错/越界，应按当前帧处理；调用者帧（2）仍按调用者帧。
#[test]
fn dap_frame_id_zero_negative_and_missing_default_to_current_frame() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn inner(x: i64) i64 {
    let y = x + 1i64
    return y
}
fn outer(a: i64) i64 {
    let b = a * 2i64
    let r = inner(b)
    return r
}
fn main() i64 {
    let v = 5i64
    let out = outer(v)
    return out & 255i64
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let bp_line = find("let y = x + 1i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-frameid-default");
    let src = dir.join("fid.man");
    let exe = dir.join("fid.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{bp_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(dap.seq);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    let done = dap.response(dap.seq);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );
    let _ = dap.wait_for("\"event\":\"stopped\"");

    let ev = |dap: &mut Dap, expr: &str, frame: Option<i64>| -> String {
        let body = match frame {
            Some(f) => {
                format!("{{\"expression\":\"{expr}\",\"frameId\":{f},\"context\":\"watch\"}}")
            }
            None => format!("{{\"expression\":\"{expr}\",\"context\":\"watch\"}}"),
        };
        dap.send("evaluate", &body);
        dap.response(dap.seq)
    };

    // ① evaluate：frameId=0 / -7 / 缺省 → 当前帧（inner，参数 x=10；`let y` 在停点行尚未赋值故不用 y）；
    //    $rip 也按当前帧可用。
    for f in [Some(0i64), Some(-7), None] {
        let e = ev(&mut dap, "x", f);
        assert!(
            e.contains("\"success\":true") && e.contains("\"result\":\"10\""),
            "evaluate x（frameId={f:?}）应按当前帧返回 10：{e}"
        );
        let r = ev(&mut dap, "$rip", f);
        assert!(
            r.contains("\"success\":true") && r.contains("\"result\":\"0x"),
            "evaluate $rip（frameId={f:?}）应按当前帧成功：{r}"
        );
    }
    // 对照：调用者帧 2 的 a=5（不受默认语义影响）。
    let a2 = ev(&mut dap, "a", Some(2));
    assert!(
        a2.contains("\"success\":true") && a2.contains("\"result\":\"5\""),
        "frameId=2 仍按调用者帧（a=5）：{a2}"
    );

    // ② scopes：frameId=0 / -3 / 缺省 → 当前帧 Locals ref=2 + Registers ref=1；frameId=2 → 调用者 Locals ref=102。
    let sc = |dap: &mut Dap, frame: Option<i64>| -> String {
        let body = match frame {
            Some(f) => format!("{{\"frameId\":{f}}}"),
            None => "{}".to_string(),
        };
        dap.send("scopes", &body);
        dap.response(dap.seq)
    };
    for f in [Some(0i64), Some(-3), None] {
        let s = sc(&mut dap, f);
        assert!(
            s.contains("\"success\":true")
                && s.contains("\"name\":\"Locals\"")
                && s.contains("\"variablesReference\":2"),
            "scopes（frameId={f:?}）应按当前帧给 Locals ref=2：{s}"
        );
        assert!(
            s.contains("\"name\":\"Registers\"") && s.contains("\"variablesReference\":1"),
            "scopes（frameId={f:?}）应含 Registers ref=1：{s}"
        );
    }
    let s2 = sc(&mut dap, Some(2));
    assert!(
        s2.contains("\"success\":true") && s2.contains("\"variablesReference\":102"),
        "scopes frameId=2 应给调用者帧 Locals ref=102：{s2}"
    );

    // ③ variables 引用：ref=2 当前帧 Locals 含 x（参数）；ref=102 调用者帧 Locals 含 a/b；二者互不串。
    dap.send("variables", "{\"variablesReference\":2}");
    let v2 = dap.response(dap.seq);
    assert!(
        v2.contains("\"success\":true") && v2.contains("\"name\":\"x\""),
        "ref=2 应含当前帧 Locals x：{v2}"
    );
    dap.send("variables", "{\"variablesReference\":102}");
    let v102 = dap.response(dap.seq);
    assert!(
        v102.contains("\"success\":true")
            && v102.contains("\"name\":\"a\"")
            && v102.contains("\"name\":\"b\""),
        "ref=102 应含调用者帧 Locals a/b：{v102}"
    );
    assert!(
        !v2.contains("\"name\":\"a\""),
        "ref=2（当前帧）不应出现调用者帧的 a：{v2}"
    );

    // 收尾：continue → 返回 11&255=11。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":11"),
        "exitCode 应为 11：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 390 轮：**DAP 状态机**——旧代码：initialize 前 threads/stackTrace/continue/setBreakpoints/launch 照常回
/// `success:true`（continue 还假报已继续、launch 报文件找不到）；重复 initialize 被接受并再发 initialized 事件；
/// 未 launch 时 continue/next/stepIn/stepOut 回 success:true 然后空转（resume 无 debugger 直接返回）。
/// 现：initialize 前请求（除 disconnect）→ 失败「尚未 initialize」；重复 initialize → 失败「只能发一次」（不再发
/// initialized 事件）；未 launch 的 continue/next/stepIn/stepOut → 失败「尚未 launch」；成功 launch 后再 launch →
/// 失败「已经 launch 过」；disconnect 仍可提前发。
#[test]
fn dap_state_machine_before_init_duplicate_init_and_launch_once() {
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-state");
    let src = dir.join("st.man");
    let exe = dir.join("st.exe");
    std::fs::write(
        &src,
        "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    return 0
}
",
    )
    .unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // 会话 A：initialize 前请求 → 失败；initialize 一次；重复 initialize 失败且无第二个 initialized 事件；
    // 未 launch 的 continue/next/stepIn/stepOut 失败；launch 一次成功后再次 launch 失败；disconnect 退出。
    let mut dap = Dap::spawn(&lanc);
    for (i, (cmd, args)) in [
        ("threads", "{}"),
        ("continue", "{\"threadId\":1}"),
        (
            "setBreakpoints",
            "{\"source\":{\"path\":\"a.man\"},\"breakpoints\":[{\"line\":1}]}",
        ),
        ("launch", "{\"program\":\"x.exe\"}"),
    ]
    .iter()
    .enumerate()
    {
        dap.send(cmd, args);
        let r = dap.response((i + 1) as i64);
        assert!(
            r.contains("\"success\":false") && r.contains("尚未 initialize"),
            "initialize 前 `{cmd}` 应失败「尚未 initialize」：{r}"
        );
    }

    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\"}",
    );
    let init = dap.response(5);
    assert!(
        init.contains("\"success\":true"),
        "initialize 应成功：{init}"
    );
    dap.wait_for("\"event\":\"initialized\"");

    // 重复 initialize → 失败；随后第一条消息应是 threads 响应（不能冒出第二个 initialized 事件）。
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\"}",
    );
    let dup = dap.response(6);
    assert!(
        dup.contains("\"success\":false") && dup.contains("initialize 只能发一次"),
        "重复 initialize 应失败「只能发一次」：{dup}"
    );
    dap.send("threads", "{}");
    let next = dap.recv();
    assert!(
        next.contains("\"request_seq\":7") && next.contains("\"threads\":[]"),
        "重复 initialize 不应再发 initialized 事件（下一条应是 threads 响应）：{next}"
    );

    // initialize 后、launch 前：continue/next/stepIn/stepOut → 失败「尚未 launch」。
    for (i, cmd) in ["continue", "next", "stepIn", "stepOut"].iter().enumerate() {
        dap.send(cmd, "{\"threadId\":1}");
        let r = dap.response((8 + i) as i64);
        assert!(
            r.contains("\"success\":false") && r.contains("尚未 launch"),
            "未 launch 的 `{cmd}` 应失败「尚未 launch」：{r}"
        );
    }

    // 合法 launch → 成功；再次 launch → 失败「已经 launch 过」；disconnect → 成功退出。
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let ok = dap.response(12);
    assert!(ok.contains("\"success\":true"), "合法 launch 应成功：{ok}");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let again = dap.response(13);
    assert!(
        again.contains("\"success\":false") && again.contains("已经 launch 过"),
        "第二次 launch 应失败「已经 launch 过」：{again}"
    );
    dap.send("disconnect", "{\"terminateDebuggee\":true}");
    let bye = dap.response(14);
    assert!(bye.contains("\"success\":true"), "disconnect 应成功：{bye}");
    assert!(dap.wait_exit(5_000), "disconnect 后 DAP 应退出");

    // 会话 B：initialize 前 disconnect 仍允许（提前断开不报错）。
    let mut dap2 = Dap::spawn(&lanc);
    dap2.send("disconnect", "{}");
    let r = dap2.response(1);
    assert!(
        r.contains("\"success\":true"),
        "initialize 前 disconnect 应允许：{r}"
    );
    assert!(dap2.wait_exit(5_000), "提前 disconnect 后 DAP 应退出");
}

// ------------------------------------------------- 第 423 轮：调试目标输出转发（output 事件）

/// 第 423 轮：**调试目标 stdout 转发为 DAP `output` 事件**——旧代码 `Stdio::null()` 丢弃（程序 print 在 DAP
/// 会话里看不到；dap.rs 头注「明确没做」列过）。现在重定向到临时日志、退出前读成 `output` 事件（category=stdout）
/// 并**先于 `exited`/`terminated`** 送达；不继承 DAP 协议管道（程序输出不会破坏 Content-Length 帧）。
#[test]
fn dap_forwards_program_stdout_as_output_events() {
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-output");
    let src = dir.join("o.man");
    let exe = dir.join("o.exe");
    let prog = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    print(\"out-1 @{1}\\n\")
    print(\"out-2 @{2}\\n\")
    return 0
}
";
    std::fs::write(&src, prog).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    let init = dap.response(1);
    assert!(init.contains("\"success\":true"), "initialize: {init}");
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    let launch = dap.response(2);
    assert!(launch.contains("\"success\":true"), "launch: {launch}");
    dap.send("configurationDone", "{}");
    let done = dap.response(3);
    assert!(
        done.contains("\"success\":true"),
        "configurationDone: {done}"
    );

    // 收集到 exited 为止；output 事件必须在 exited 之前送达（否则循环里收不到 → 断言失败）。
    let mut outputs: Vec<String> = Vec::new();
    let mut saw_exited = false;
    for _ in 0..60 {
        let m = dap.recv();
        if m.contains("\"event\":\"output\"") {
            outputs.push(m.clone());
        }
        if m.contains("\"event\":\"exited\"") {
            saw_exited = true;
            break;
        }
    }
    assert!(saw_exited, "应收到 exited 事件");
    let joined = outputs.join("\n");
    assert!(
        !outputs.is_empty(),
        "应收到至少一个 output 事件（旧代码 stdout 被丢弃，一个都没有）"
    );
    assert!(
        joined.contains("\"category\":\"stdout\""),
        "output 事件 category 应为 stdout：{joined}"
    );
    // Windows CRT 文本模式把 `\n` 写成 `\r\n`（JSON 里是 `\\r\\n`）；两行可能合并在同一个 output 事件里。
    assert!(
        joined.contains("out-1 1\\r\\n"),
        "应转发第一行 print（out-1 1\\r\\n）：{joined}"
    );
    assert!(
        joined.contains("out-2 2\\r\\n"),
        "应转发第二行 print（out-2 2\\r\\n）：{joined}"
    );
    assert!(
        !joined.contains("Content-Length"),
        "程序输出不应污染 DAP 协议帧：{joined}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 423 轮：**停点前已打印的输出在 `stopped` 前送达；continue 后打印的在 `exited` 前送达**——验证输出是
/// 在停点/退出按行增量转发（不是只在退出时一次性给），且跨 `stopped` 边界不丢不重。
#[test]
fn dap_output_arrives_before_stop_and_before_exit() {
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-output2");
    let src = dir.join("o.man");
    let exe = dir.join("o.exe");
    let prog = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    print(\"before @{1}\\n\")
    let x = 1i64
    print(\"after @{2}\\n\")
    return 0
}
";
    std::fs::write(&src, prog).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    dap.response(1);
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    dap.response(2);
    // 第 9 行 = `print("after @{2}\n")`（在 before 打印之后、after 打印之前；`let x = 1i64` 可能被折叠成常量、
    // 行表无代码，故断点下在 print 行）。
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":9}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(
        bps.contains("\"verified\":true"),
        "第 9 行应能下断点：{bps}"
    );
    dap.send("configurationDone", "{}");
    dap.response(4);

    // ① 到 stopped 为止：before 输出必须在 stopped 之前送达，after 不应提前出现。
    let mut before_outputs: Vec<String> = Vec::new();
    let mut saw_stopped = false;
    for _ in 0..60 {
        let m = dap.recv();
        if m.contains("\"event\":\"output\"") {
            before_outputs.push(m.clone());
        }
        if m.contains("\"event\":\"stopped\"") {
            assert!(
                m.contains("\"reason\":\"breakpoint\"") && m.contains("\"line\":9"),
                "应停在第 9 行断点：{m}"
            );
            saw_stopped = true;
            break;
        }
    }
    assert!(saw_stopped, "应停在第 9 行断点");
    let first = before_outputs.join("\n");
    assert!(
        first.contains("before 1\\r\\n"),
        "断点前打印的 before 1\\r\\n 应在 stopped 前送达：{first}"
    );
    assert!(
        !first.contains("after 2"),
        "after 2 是断点后打印的，不应提前送达：{first}"
    );

    // ② continue → exited：after 输出必须在 exited 之前送达。
    dap.send("continue", "{\"threadId\":1}");
    dap.response(5);
    let mut after_outputs: Vec<String> = Vec::new();
    let mut saw_exited = false;
    for _ in 0..60 {
        let m = dap.recv();
        if m.contains("\"event\":\"output\"") {
            after_outputs.push(m.clone());
        }
        if m.contains("\"event\":\"exited\"") {
            saw_exited = true;
            break;
        }
    }
    assert!(saw_exited, "应收到 exited 事件");
    let second = after_outputs.join("\n");
    assert!(
        second.contains("after 2\\r\\n"),
        "continue 后打印的 after 2\\r\\n 应在 exited 前送达：{second}"
    );
    assert!(
        !second.contains("before 1"),
        "before 1 不应重复送达：{second}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 424 轮：**`stepIn` 进入长调用期间 `pause` 的竞态**（R298 备注「`stepIn` 进入长调用期间 pause、多线程目标仍未单测」
/// 的前半）——在调用行发 `stepIn` 后**紧接着**发 `pause`（不等 stopped）：pause 在目标跑进 `slow` 长循环期间被处理
/// → 必须清掉未决 step/TF 后停下（reason=pause 或 step 均可，但停点应在 callee 里、不能卡死/丢事件）；
/// 随后 `continue` 必须跑到真实断点（after 行，reason=breakpoint），不得在返回地址假停（reason=step）。
#[test]
fn dap_pause_during_step_in_into_long_call_then_continue() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn slow(n: i64) i64 {
    let mut i: i64 = 0
    while i < n {
        i = i + 1i64
    }
    return i
}
fn main() i64 {
    let r = slow(200000000i64)
    let z = r & 255i64
    return z
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let call_line = find("let r = slow(200000000i64)");
    let after_line = find("let z = r & 255i64");
    let slow_loop = find("i = i + 1i64");
    let while_line = find("while i < n {");
    let slow_first = find("let mut i: i64 = 0");
    let slow_fn = find("fn slow(n: i64) i64 {");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-pause-stepin");
    let src = dir.join("psi.man");
    let exe = dir.join("psi.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    dap.response(1);
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    dap.response(2);
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}},{{\"line\":{after_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    dap.response(4);
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{call_line}")),
        "应停在调用行 {call_line}：{st}"
    );

    // 紧挨着发：stepIn（进入 slow 长调用）→ pause（不等 stopped）。
    dap.send("stepIn", "{\"threadId\":1}");
    let stepin_seq = dap.seq;
    dap.send("pause", "{\"threadId\":1}");
    let pause_seq = dap.seq;

    // 收集事件直到 stopped：stepIn 应答、pause 应答（若 pause 被运行中处理则先应答再 stopped）都应在 stopped 前。
    let mut msgs: Vec<String> = Vec::new();
    let mut stopped: Option<String> = None;
    for _ in 0..40 {
        let m = dap.recv();
        if m.contains("\"event\":\"stopped\"") {
            stopped = Some(m);
            break;
        }
        msgs.push(m);
    }
    let stopped = stopped.expect("应收到 stopped 事件（stepIn+pause 不能卡死）");
    let all = msgs.join("\n") + "\n" + &stopped;
    assert!(
        all.contains(&format!("\"request_seq\":{stepin_seq}")),
        "应收到 stepIn 应答：{all}"
    );
    // pause 可能是运行中处理（有 success 应答）或目标已停（只应答）；两种都应答。
    assert!(
        all.contains(&format!("\"request_seq\":{pause_seq}")),
        "应收到 pause 应答：{all}"
    );
    assert!(
        stopped.contains("\"reason\":\"pause\"") || stopped.contains("\"reason\":\"step\""),
        "stepIn 期间 pause 的停点应为 reason=pause 或 step：{stopped}"
    );
    // 第 431 轮：**重负载下合法竞态**——`pause` 若在 stepIn 尚未执行 `call`（目标还在调用行）时被处理，
    // 会停在调用行（reason=pause）；此时 next 仍必须能跑到 after_line 断点（旧 424 的假停会被下面的循环抓到）。
    let at_call_pause = stopped.contains(&format!("\"line\":{call_line}"))
        && stopped.contains("\"reason\":\"pause\"");
    // 正常竞态：停在 slow 调用内（`fn` 行/首行/while/循环体行；`stepIn` 停 `fn` 行是既有语义）。
    let at_callee = stopped.contains(&format!("\"line\":{slow_fn}"))
        || stopped.contains(&format!("\"line\":{slow_first}"))
        || stopped.contains(&format!("\"line\":{while_line}"))
        || stopped.contains(&format!("\"line\":{slow_loop}"));
    assert!(
        at_call_pause || at_callee,
        "首停应在 slow 调用内（{slow_fn}/{slow_first}/{while_line}/{slow_loop}）或 pause 停在调用行 {call_line}（reason=pause）：{stopped}"
    );

    // 继续直到停在 after_line 真实断点（最多 4 次 continue）：
    //  - 合法中间停点只有一种：**调用行**的 `reason=breakpoint`（pause 打断「越过调用行断点」的单步窗口时，
    //    424 暂停分支按既有设计补回 0xCC → 下一次 continue 会在同一地址再停一次断点；注释已写「宁可多停一次
    //    断点，也不丢断点」）；
    //  - **任何 `reason=pause` 的中间/后续停点都判失败**——那正是第 424 轮修的旧 bug（迟到的 DebugBreak
    //    被当成新 pause：旧代码 continue 后在 callee `fn` 行假停 reason=pause）；
    //  - 其它停点（callee 内 step/pause、after_line 之外的 breakpoint 等）也判失败。
    let mut reached_after = false;
    let mut trace: Vec<String> = vec![stopped.clone()];
    for _ in 0..4 {
        dap.send("continue", "{\"threadId\":1}");
        let cr = dap.response(dap.seq);
        assert!(cr.contains("\"success\":true"), "continue: {cr}");
        let mut next: Option<String> = None;
        let mut exited: Option<String> = None;
        for _ in 0..40 {
            let m = dap.recv();
            if m.contains("\"event\":\"stopped\"") {
                next = Some(m);
                break;
            }
            if m.contains("\"event\":\"exited\"") {
                exited = Some(m);
                break;
            }
        }
        if let Some(ex) = exited {
            panic!(
                "continue 后程序直接退出（未停在 after 行 {after_line} 断点）：{ex}；轨迹={trace:?}"
            );
        }
        let cur = next.expect("continue 后应收到 stopped 或 exited");
        trace.push(cur.clone());
        assert!(
            !cur.contains("\"reason\":\"pause\""),
            "continue 后不得再出现 reason=pause（迟到 DebugBreak 被误当新 pause = 旧 424 bug）：{cur}；轨迹={trace:?}"
        );
        if cur.contains("\"reason\":\"breakpoint\"")
            && cur.contains(&format!("\"line\":{after_line}"))
        {
            reached_after = true;
            break;
        }
        // 唯一合法中间停点：调用行用户断点被补回的 0xCC 再命中一次（reason=breakpoint）。
        assert!(
            cur.contains("\"reason\":\"breakpoint\"")
                && cur.contains(&format!("\"line\":{call_line}")),
            "continue 中间停点只允许调用行 {call_line} 的 breakpoint（补回 0xCC 再命中）；实际：{cur}；轨迹={trace:?}"
        );
    }
    assert!(
        reached_after,
        "4 次 continue 内应到达 after 行 {after_line} 的真实断点（reason=breakpoint）；轨迹={trace:?}"
    );

    // 收尾：从 after_line 断点 continue 应直接退出 exitCode=3（不得同址双停）。
    dap.send("continue", "{\"threadId\":1}");
    let cr = dap.response(dap.seq);
    assert!(cr.contains("\"success\":true"), "final continue: {cr}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    // `200000000 & 255 == 0`（200000000 = 781250×256）→ 正常退出码 0。
    assert!(
        exited.contains("\"exitCode\":0"),
        "最终应正常退出 exitCode=0：{exited}"
    );
    dap.send("terminate", "{}");
    let _ = dap.recv();
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 426 轮：**`stepOut` 从被调函数返回、调用者调用行与下一行都有用户断点**——真正覆盖「返回地址附近有用户
/// 断点」的场景（R347 探针停在 `main` 调用行、`stepOut` 目标=离开 main，返回地址在 CRT → 没设临时断点，未覆盖）。
/// 期望：stepOut 只停一次（reason=step/breakpoint，行=调用行；临时断点命中返回地址，返回地址落在调用行内）；
/// 随后 continue 停在下一行用户断点（reason=breakpoint）一次；再 continue 直接退出 3（不得报「临时断点与已有断点
/// 重叠」、不得同址双停）。
#[test]
fn dap_step_out_from_callee_with_user_breakpoints_at_call_and_next_line() {
    let src_text = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn touch(x: i64) i64 {
    return x + 1i64
}
fn main() i64 {
    let a = 5i64
    let _ = touch(a)
    let b = 3i64
    return b
}
";
    let find = |needle: &str| -> u32 {
        src_text
            .lines()
            .position(|l| l.trim() == needle)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("源码里应有 {needle}"))
    };
    let in_callee = find("return x + 1i64");
    let call_line = find("let _ = touch(a)");
    let after_line = find("let b = 3i64");
    let lanc = PathBuf::from(env!("CARGO_BIN_EXE_lanc"));
    let dir = TempDir::new("man-dap-stepout-callee-bps");
    let src = dir.join("sr.man");
    let exe = dir.join("sr.exe");
    std::fs::write(&src, src_text).unwrap();
    let out = Command::new(&lanc)
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "编译失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut dap = Dap::spawn(&lanc);
    dap.send(
        "initialize",
        "{\"clientID\":\"man-it\",\"adapterID\":\"man\",\"linesStartAt1\":true,\"columnsStartAt1\":true}",
    );
    dap.response(1);
    dap.wait_for("\"event\":\"initialized\"");
    dap.send(
        "launch",
        &format!("{{\"program\":{},\"stopOnEntry\":false}}", json_path(&exe)),
    );
    dap.response(2);
    // 断点：调用行 + 下一行（不先给 callee 行下断点，否则会先停在调用行；进 callee 用 stepIn）。
    dap.send(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":{}}},\"breakpoints\":[{{\"line\":{call_line}}},{{\"line\":{after_line}}}]}}",
            json_path(&src)
        ),
    );
    let bps = dap.response(3);
    assert!(bps.contains("\"verified\":true"), "bp: {bps}");
    dap.send("configurationDone", "{}");
    dap.response(4);
    let st = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        st.contains(&format!("\"line\":{call_line}")) && st.contains("\"reason\":\"breakpoint\""),
        "应先停在调用行 {call_line} 的断点：{st}"
    );

    // stepIn 进入 callee（停在其 `return` 行 6）。
    dap.send("stepIn", "{\"threadId\":1}");
    let si = dap.response(dap.seq);
    assert!(si.contains("\"success\":true"), "stepIn: {si}");
    let in_c = dap.wait_for("\"event\":\"stopped\"");
    // stepIn 停在被调 `fn` 行（既有语义，与 `dap_step_in_enters_callee_then_step_out_and_exit` 一致）或首条语句行。
    assert!(
        in_c.contains(&format!("\"line\":{in_callee}"))
            || in_c.contains(&format!("\"line\":{}", in_callee - 1)),
        "stepIn 应停在 callee 内（{} 或 {} 行）：{in_c}",
        in_callee - 1,
        in_callee
    );

    // stepOut：回调用者调用行（返回地址在调用行内 ⇒ 临时断点命中，reason=step 或 breakpoint）。
    dap.send("stepOut", "{\"threadId\":1}");
    let so = dap.response(dap.seq);
    assert!(so.contains("\"success\":true"), "stepOut: {so}");
    let s2 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        s2.contains(&format!("\"line\":{call_line}")),
        "stepOut 应停在调用行 {call_line}：{s2}"
    );
    assert!(
        s2.contains("\"reason\":\"step\"") || s2.contains("\"reason\":\"breakpoint\""),
        "stepOut 停点 reason 应为 step/breakpoint：{s2}"
    );

    // continue → 下一行用户断点一次（不得同址双停 / 不得先额外停一次）。
    dap.send("continue", "{\"threadId\":1}");
    let cont = dap.response(dap.seq);
    assert!(cont.contains("\"success\":true"), "continue: {cont}");
    let s3 = dap.wait_for("\"event\":\"stopped\"");
    assert!(
        s3.contains(&format!("\"line\":{after_line}")) && s3.contains("\"reason\":\"breakpoint\""),
        "continue 应停在下一行 {after_line} 的用户断点（reason=breakpoint）：{s3}"
    );

    // 再 continue → 直接退 3。
    dap.send("continue", "{\"threadId\":1}");
    let cont2 = dap.response(dap.seq);
    assert!(cont2.contains("\"success\":true"), "continue2: {cont2}");
    let exited = dap.wait_for("\"event\":\"exited\"");
    assert!(
        exited.contains("\"exitCode\":3"),
        "应退出 exitCode=3：{exited}"
    );
    let _ = dap.wait_exit(3000);
    drop(dap);
    let _ = std::fs::remove_dir_all(&dir);
}
