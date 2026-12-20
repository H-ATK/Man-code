//! 第 350 轮：`lanc lsp` 端到端协议测试——initialize 能力位、didOpen 诊断推送、hover、inlayHint、
//! didChange 诊断更新、未知方法错误、shutdown/exit、退出后临时目录回收；此前 LSP 只有 doctor 握手/死目录清扫
//! 覆盖（`cli.rs`），hover/inlayHint/diagnostics 协议路径**无端到端**。
//!
//! 之前只有 `cli.rs` 的 doctor 握手（initialize 一帧）与死 PID 清扫（`man_lsp-<pid>` 目录）覆盖；
//! hover/inlayHint/diagnostics 协议路径无端到端。

use std::io::{BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

fn lanc() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_lanc"))
}

struct Lsp {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Lsp {
    fn spawn() -> Lsp {
        let mut child = Command::new(lanc())
            .arg("lsp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("起 lanc lsp");
        let stdin = child.stdin.take().expect("stdin");
        let stdout = BufReader::new(child.stdout.take().expect("stdout"));
        Lsp {
            child,
            stdin,
            stdout,
        }
    }

    fn send(&mut self, body: &str) {
        let frame = format!("Content-Length: {}\r\n\r\n{}", body.len(), body);
        self.stdin.write_all(frame.as_bytes()).expect("写 LSP 帧");
        self.stdin.flush().expect("flush");
    }

    /// 读一帧（按 Content-Length）：先逐字节读 header 到 `\r\n\r\n`，再 read_exact body。
    /// `lanc lsp` 每个请求都会回包（正常 0.1s 内）；若实现坏了，测试会因 EOF/超时 panic 失败。
    fn read_frame(&mut self) -> String {
        let mut header = Vec::new();
        loop {
            let mut b = [0u8; 1];
            match self.stdout.read_exact(&mut b) {
                Ok(()) => {
                    header.push(b[0]);
                    if header.ends_with(b"\r\n\r\n") {
                        break;
                    }
                    if header.len() > 4096 {
                        panic!("LSP header 过长");
                    }
                }
                Err(e) => panic!("读 LSP header 失败（实现可能没回包/提前退出）：{e}"),
            }
        }
        let hs = String::from_utf8_lossy(&header);
        let len = hs
            .lines()
            .find_map(|l| {
                let l = l.trim();
                l.strip_prefix("Content-Length:")
                    .map(|v| v.trim().parse::<usize>().expect("Content-Length 数字"))
            })
            .unwrap_or_else(|| panic!("LSP header 缺 Content-Length：{hs}"));
        let mut body = vec![0u8; len];
        self.stdout.read_exact(&mut body).expect("读 LSP body");
        String::from_utf8_lossy(&body).to_string()
    }

    fn shutdown(mut self) {
        self.send(r#"{"jsonrpc":"2.0","id":99,"method":"shutdown","params":null}"#);
        let r = self.read_frame();
        assert!(
            r.contains("\"id\":99") && r.contains("\"result\":null"),
            "shutdown 应回 result=null：{r}"
        );
        self.send(r#"{"jsonrpc":"2.0","method":"exit","params":null}"#);
        let status = self.child.wait().expect("等 lsp 退出");
        assert_eq!(status.code(), Some(0), "shutdown 后 exit 应 exit 0");
    }
}

/// 第 350 轮：`lanc lsp` 端到端——能力位/诊断推送/hover/inlayHint/didChange/未知方法/shutdown/exit/临时目录回收。
#[test]
fn lsp_protocol_hover_inlay_diagnostics_and_shutdown() {
    let good = "fn add(a: i64, b: i64) i64 {\n    return a + b\n}\nfn main() i64 {\n    let x: i64 = add(1i64, 2i64)\n    let y = x + 3i64\n    return y\n}\n";
    let bad = "fn main() i64 {\n    let z: i64 = true\n    return z\n}\n";
    let mut lsp = Lsp::spawn();
    let pid = lsp.child.id();
    let tmp_lsp_dir = std::env::temp_dir().join(format!("man_lsp-{pid}"));

    // ① initialize：能力位与已实现能力一致（hover/inlayHint 真、textDocumentSync=1=全量）。
    lsp.send(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#);
    let init = lsp.read_frame();
    assert!(
        init.contains("\"hoverProvider\":true")
            && init.contains("\"inlayHintProvider\":true")
            && init.contains("\"textDocumentSync\":1"),
        "initialize 应声明 hover/inlayHint 能力 + 全量同步：{init}"
    );
    assert!(
        init.contains("\"name\":\"lanc-lsp\""),
        "serverInfo.name 应为 lanc-lsp：{init}"
    );
    lsp.send(r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#);

    // ② didOpen（好源码）→ 推 publishDiagnostics（空）。
    let uri = "file:///man-lsp-test/main.man";
    let open = format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didOpen\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\",\"languageId\":\"man\",\"version\":1,\"text\":{}}}}}}}",
        json_str(good)
    );
    lsp.send(&open);
    let diag0 = lsp.read_frame();
    assert!(
        diag0.contains("textDocument/publishDiagnostics")
            && diag0.contains(&format!("\"uri\":\"{uri}\""))
            && diag0.contains("\"diagnostics\":[]"),
        "好源码 didOpen 应推空诊断：{diag0}"
    );

    // ③ hover：`let y = x + 3i64` 的 `x`（0 基行 5、UTF-16 列 12）→ 类型 i64。
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"textDocument/hover\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}},\"position\":{{\"line\":5,\"character\":12}}}}}}"
    ));
    let hov = lsp.read_frame();
    assert!(
        hov.contains("\"id\":2") && hov.contains("\"value\"") && hov.contains("i64"),
        "hover 应返回含 i64 的 contents.value：{hov}"
    );

    // ④ inlayHint：推断类型 `let y` → 至少一条 `: i64`（kind=2 类型提示）。
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"textDocument/inlayHint\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}},\"range\":{{\"start\":{{\"line\":0,\"character\":0}},\"end\":{{\"line\":8,\"character\":0}}}}}}}}"
    ));
    let hint = lsp.read_frame();
    assert!(
        hint.contains("\"id\":3") && hint.contains("\": i64\"") && hint.contains("\"kind\":2"),
        "inlayHint 应含 `: i64` 且 kind=2：{hint}"
    );

    // ⑤ didChange（类型错误）→ 推非空诊断（E-TYPE-*）。
    let change = format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didChange\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\",\"version\":2}},\"contentChanges\":[{{\"text\":{}}}]}}}}",
        json_str(bad)
    );
    lsp.send(&change);
    let diag1 = lsp.read_frame();
    assert!(
        diag1.contains("textDocument/publishDiagnostics")
            && diag1.contains("\"diagnostics\":[{")
            && diag1.contains("E-TYPE"),
        "类型错误 didChange 应推非空诊断（E-TYPE-*）：{diag1}"
    );

    // ⑥ 未知方法（带 id 的请求）→ JSON-RPC error -32601（不崩）。
    lsp.send(
        r#"{"jsonrpc":"2.0","id":7,"method":"textDocument/definition","params":{"textDocument":{"uri":"file:///man-lsp-test/main.man"},"position":{"line":0,"character":0}}}"#,
    );
    let unk = lsp.read_frame();
    assert!(
        unk.contains("\"id\":7") && unk.contains("-32601") && unk.contains("不支持的方法"),
        "未知方法应回 -32601 不支持的方法：{unk}"
    );

    // ⑦ shutdown + exit → exit 0；临时文档目录回收（304/310）。
    lsp.shutdown();
    let t0 = Instant::now();
    while tmp_lsp_dir.exists() && t0.elapsed() < Duration::from_secs(2) {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        !tmp_lsp_dir.exists(),
        "lsp 退出后应回收临时文档目录：{}",
        tmp_lsp_dir.display()
    );
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
