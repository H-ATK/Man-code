//! `man-lsp` —— Man 语言服务（LSP over stdio）。
//!
//! 为什么手写协议层而不是用 `tower-lsp`：我们只需要 4 个方法
//! （`initialize` / `shutdown` / `didOpen` / `didChange`），而 tower-lsp 会拖进
//! tokio 与几十个依赖，首次构建从 1 秒变成一分钟。协议本身很小：
//! `Content-Length` 头 + JSON-RPC 2.0，请求要回 `id`，通知不回。
//!
//! 如果将来要补全、跳转、语义高亮，再换 tower-lsp 也不迟——
//! 诊断转换那一层（`convert.rs`）与协议层是分开的。

use std::collections::HashMap;
use std::io::{self, BufRead, Write};

use serde_json::{json, Value};

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();

    let mut documents: HashMap<String, String> = HashMap::new();

    while let Some(body) = read_message(&mut reader) {
        let Ok(message) = serde_json::from_slice::<Value>(&body) else {
            continue;
        };

        let method = message
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let id = message.get("id").cloned();

        match method.as_str() {
            "initialize" => {
                respond(
                    &mut writer,
                    id,
                    json!({
                        "capabilities": {
                            // 1 = Full：每次变更都发完整文本，实现最简单
                            "textDocumentSync": 1,
                        },
                        "serverInfo": {
                            "name": "man-lsp",
                            "version": env!("CARGO_PKG_VERSION"),
                        },
                    }),
                );
            }
            "initialized" => {}
            "shutdown" => respond(&mut writer, id, Value::Null),
            "exit" => break,

            "textDocument/didOpen" => {
                if let Some((uri, text)) = opened_document(&message) {
                    documents.insert(uri.clone(), text.clone());
                    publish(&mut writer, &uri, &text);
                }
            }
            "textDocument/didChange" => {
                let uri = document_uri(&message);
                if let (Some(uri), Some(text)) = (uri, latest_text(&message)) {
                    documents.insert(uri.clone(), text.clone());
                    publish(&mut writer, &uri, &text);
                }
            }
            "textDocument/didClose" => {
                if let Some(uri) = document_uri(&message) {
                    documents.remove(&uri);
                    // 关掉文件就把诊断清掉，否则编辑器会留一堆陈旧的波浪线
                    publish(&mut writer, &uri, "");
                }
            }

            _ => {
                if id.is_some() {
                    respond_error(&mut writer, id, -32601, "Method not found");
                }
            }
        }

        if method == "exit" {
            break;
        }
    }

    let _ = writer.flush();
}

// ----------------------------------------------------------------------
// 文档内容
// ----------------------------------------------------------------------

fn document_uri(message: &Value) -> Option<String> {
    message
        .get("params")
        .and_then(|p| p.get("textDocument"))
        .and_then(|d| d.get("uri"))
        .and_then(Value::as_str)
        .map(str::to_string)
}

fn opened_document(message: &Value) -> Option<(String, String)> {
    let document = message.get("params")?.get("textDocument")?;
    let uri = document.get("uri")?.as_str()?.to_string();
    let text = document.get("text")?.as_str()?.to_string();
    Some((uri, text))
}

/// Full 同步模式下，最后一次 change 就是全文。
fn latest_text(message: &Value) -> Option<String> {
    let changes = message.get("params")?.get("contentChanges")?.as_array()?;
    changes.last()?.get("text")?.as_str().map(str::to_string)
}

// ----------------------------------------------------------------------
// 诊断
// ----------------------------------------------------------------------

fn collect_diagnostics(text: &str) -> Vec<man_frontend::Diagnostic> {
    let (program, mut diags) = man_frontend::parse_program(text);

    // 语法错误太多时不做语义分析，避免雪崩成一片红
    if !diags.iter().any(|diag| diag.is_error()) {
        diags.extend(man_sema::analyze(&program).diags);
    }

    diags
}

fn publish(writer: &mut impl Write, uri: &str, text: &str) {
    let diags = collect_diagnostics(text);
    let items = man_lsp::to_lsp_diagnostics(text, &diags);

    notify(
        writer,
        "textDocument/publishDiagnostics",
        json!({ "uri": uri, "diagnostics": items }),
    );
}

// ----------------------------------------------------------------------
// JSON-RPC 传输
// ----------------------------------------------------------------------

fn read_message(reader: &mut impl BufRead) -> Option<Vec<u8>> {
    let mut length: Option<usize> = None;

    loop {
        let mut line = String::new();
        let read = reader.read_line(&mut line).ok()?;
        if read == 0 {
            return None; // EOF：客户端关了
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break; // 头部结束
        }
        if let Some(value) = trimmed.strip_prefix("Content-Length:") {
            length = value.trim().parse().ok();
        }
    }

    let length = length?;
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body).ok()?;
    Some(body)
}

fn write_message(writer: &mut impl Write, value: &Value) {
    let body = serde_json::to_vec(value).unwrap_or_default();
    let _ = write!(writer, "Content-Length: {}\r\n\r\n", body.len());
    let _ = writer.write_all(&body);
    let _ = writer.flush();
}

fn respond(writer: &mut impl Write, id: Option<Value>, result: Value) {
    write_message(
        writer,
        &json!({ "jsonrpc": "2.0", "id": id.unwrap_or(Value::Null), "result": result }),
    );
}

fn respond_error(writer: &mut impl Write, id: Option<Value>, code: i64, message: &str) {
    write_message(
        writer,
        &json!({
            "jsonrpc": "2.0",
            "id": id.unwrap_or(Value::Null),
            "error": { "code": code, "message": message },
        }),
    );
}

fn notify(writer: &mut impl Write, method: &str, params: Value) {
    write_message(
        writer,
        &json!({ "jsonrpc": "2.0", "method": method, "params": params }),
    );
}
