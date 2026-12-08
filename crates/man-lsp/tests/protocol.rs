//! `man-lsp` 的协议级测试：真的起进程、真的走 Content-Length 帧、真的读回诊断。

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{json, Value};

struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Client {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_man-lsp"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("启动 man-lsp 失败");

        let stdin = child.stdin.take().expect("没有 stdin");
        let stdout = BufReader::new(child.stdout.take().expect("没有 stdout"));
        Self {
            child,
            stdin,
            stdout,
        }
    }

    fn send(&mut self, value: &Value) {
        let body = serde_json::to_vec(value).unwrap();
        write!(self.stdin, "Content-Length: {}\r\n\r\n", body.len()).unwrap();
        self.stdin.write_all(&body).unwrap();
        self.stdin.flush().unwrap();
    }

    fn recv(&mut self) -> Value {
        let mut length = None;

        loop {
            let mut line = String::new();
            let read = self.stdout.read_line(&mut line).expect("读帧头失败");
            assert!(read > 0, "man-lsp 在回消息之前退出了");

            let trimmed = line.trim_end_matches(['\r', '\n']);
            if trimmed.is_empty() {
                break;
            }
            if let Some(value) = trimmed.strip_prefix("Content-Length:") {
                length = value.trim().parse::<usize>().ok();
            }
        }

        let length = length.expect("帧头里没有 Content-Length");
        let mut body = vec![0u8; length];
        self.stdout.read_exact(&mut body).expect("读帧体失败");
        serde_json::from_slice(&body).expect("返回的不是合法 JSON")
    }

    fn initialize(&mut self) -> Value {
        self.send(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "capabilities": {} }
        }));
        let response = self.recv();

        self.send(&json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} }));
        response
    }

    fn open(&mut self, uri: &str, text: &str) -> Value {
        self.send(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": uri,
                    "languageId": "man",
                    "version": 1,
                    "text": text,
                }
            }
        }));
        self.recv()
    }

    fn change(&mut self, uri: &str, version: i64, text: &str) -> Value {
        self.send(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didChange",
            "params": {
                "textDocument": { "uri": uri, "version": version },
                "contentChanges": [ { "text": text } ]
            }
        }));
        self.recv()
    }

    fn shutdown(&mut self) {
        self.send(&json!({ "jsonrpc": "2.0", "id": 9, "method": "shutdown" }));
        let _ = self.recv();
        self.send(&json!({ "jsonrpc": "2.0", "method": "exit" }));
        let _ = self.child.wait();
    }
}

#[test]
fn initialize_advertises_full_sync() {
    let mut client = Client::start();
    let response = client.initialize();

    assert_eq!(response["id"], 1);
    assert_eq!(response["result"]["capabilities"]["textDocumentSync"], 1);
    assert_eq!(response["result"]["serverInfo"]["name"], "man-lsp");

    client.shutdown();
}

#[test]
fn open_publishes_diagnostics_and_fix_clears_them() {
    let mut client = Client::start();
    client.initialize();

    // 有错的代码
    let note = client.open("file:///demo.man", "print nope\n");
    assert_eq!(note["method"], "textDocument/publishDiagnostics");
    assert_eq!(note["params"]["uri"], "file:///demo.man");

    let diagnostics = note["params"]["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 1, "实际: {diagnostics:#?}");
    assert_eq!(diagnostics[0]["code"], "E0101");
    assert_eq!(diagnostics[0]["source"], "man");
    assert_eq!(diagnostics[0]["range"]["start"]["line"], 0);
    assert_eq!(diagnostics[0]["range"]["start"]["character"], 6);

    // 改对之后诊断应该消失
    let note = client.change("file:///demo.man", 2, "print \"ok\"\n");
    assert_eq!(note["method"], "textDocument/publishDiagnostics");
    assert_eq!(note["params"]["diagnostics"].as_array().unwrap().len(), 0);

    client.shutdown();
}

#[test]
fn chinese_text_keeps_columns_aligned() {
    let mut client = Client::start();
    client.initialize();

    // 中文占 3 字节但只算 1 个 UTF-16 单元；波浪线必须落在 `nope` 上
    let note = client.open("file:///cn.man", "print \"中文\" nope\n");
    let diagnostics = note["params"]["diagnostics"].as_array().unwrap();
    assert!(!diagnostics.is_empty(), "应该有诊断");

    // `print "中文" ` 一共 11 个 UTF-16 单元：
    // print(5) + 空格(1) + 左引号(1) + 中文(2) + 右引号(1) + 空格(1)
    // 按 UTF-8 字节算会是 17 —— 这就是必须做转换的原因
    assert_eq!(diagnostics[0]["range"]["start"]["character"], 11);

    client.shutdown();
}

#[test]
fn warnings_are_reported_as_warnings() {
    let mut client = Client::start();
    client.initialize();

    let source = "fn fib n: i64 -> i64 {\n    if n < 2 {\n        return n\n    }\n    return fib(n - 1)\n}\n";
    let note = client.open("file:///fib.man", source);
    let diagnostics = note["params"]["diagnostics"].as_array().unwrap();

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0]["code"], "W0203");
    assert_eq!(diagnostics[0]["severity"], 2);

    client.shutdown();
}

#[test]
fn unknown_request_gets_an_error_response() {
    let mut client = Client::start();
    client.initialize();

    client.send(&json!({
        "jsonrpc": "2.0",
        "id": 42,
        "method": "textDocument/definitelyNotAThing",
        "params": {}
    }));
    let response = client.recv();

    assert_eq!(response["id"], 42);
    assert_eq!(response["error"]["code"], -32601);

    client.shutdown();
}

#[test]
fn closing_document_clears_diagnostics() {
    let mut client = Client::start();
    client.initialize();
    client.open("file:///gone.man", "print nope\n");

    client.send(&json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didClose",
        "params": { "textDocument": { "uri": "file:///gone.man" } }
    }));
    let note = client.recv();

    assert_eq!(note["params"]["diagnostics"].as_array().unwrap().len(), 0);

    client.shutdown();
}
