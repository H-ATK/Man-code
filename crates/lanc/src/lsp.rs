//! L6c：最小 LSP 服务端（stdio + JSON-RPC 2.0）。
//!
//! 设计见 `docs/l6/tooling-design.md` §3。两个关键决定：
//!
//! 1. **进程隔离**：LSP 进程**不链接编译器**，每次检查 spawn
//!    `lanc --check --diag-format json`。编译器 panic / 死循环都拖不死编辑器。
//! 2. **位置口径直接对齐**：L6a 输出的 `line`/`character` 就是 LSP 的
//!    0 基 + UTF-16 口径，转成 `PublishDiagnosticsParams` 不用任何换算。
//!
//! 支持的方法（v1）：
//! - `initialize` / `initialized` / `shutdown` / `exit`
//! - `textDocument/didOpen` / `didChange`（全量同步）→ 推诊断
//!
//! - `textDocument/hover`（L6 余项）：spawn `lanc --hover --at <字节>`，把类型显示出来
//!
//! 不支持 `completion` / inlay hint（等语义层有稳定的查询接口再说）。

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};

// ---------------------------------------------------------------- 迷你 JSON

/// 只够 LSP 用的 JSON 值。
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(m) => m.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }

    /// 序列化。数字按整数输出（LSP id 都是整数），避免 `1` 变 `1.0`。
    pub fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    out.push_str(&format!("{}", *n as i64));
                } else {
                    out.push_str(&format!("{n}"));
                }
            }
            Json::Str(s) => write_json_str(s, out),
            Json::Arr(items) => {
                out.push('[');
                for (i, v) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    v.write(out);
                }
                out.push(']');
            }
            Json::Obj(m) => {
                out.push('{');
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_json_str(k, out);
                    out.push(':');
                    v.write(out);
                }
                out.push('}');
            }
        }
    }

    pub fn to_text(&self) -> String {
        let mut s = String::new();
        self.write(&mut s);
        s
    }
}

fn write_json_str(s: &str, out: &mut String) {
    out.push('"');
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
    out.push('"');
}

/// 解析一个完整 JSON 文本。
pub fn parse_json(text: &str) -> Option<Json> {
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    let v = parse_value(&bytes, &mut i)?;
    skip_ws(&bytes, &mut i);
    if i != bytes.len() {
        return None;
    }
    Some(v)
}

fn skip_ws(c: &[char], i: &mut usize) {
    while *i < c.len() && matches!(c[*i], ' ' | '\t' | '\n' | '\r') {
        *i += 1;
    }
}

fn parse_value(c: &[char], i: &mut usize) -> Option<Json> {
    skip_ws(c, i);
    let ch = *c.get(*i)?;
    match ch {
        '{' => {
            *i += 1;
            let mut m = Vec::new();
            skip_ws(c, i);
            if *c.get(*i)? == '}' {
                *i += 1;
                return Some(Json::Obj(m));
            }
            loop {
                skip_ws(c, i);
                let k = parse_string(c, i)?;
                skip_ws(c, i);
                if *c.get(*i)? != ':' {
                    return None;
                }
                *i += 1;
                let v = parse_value(c, i)?;
                m.push((k, v));
                skip_ws(c, i);
                match *c.get(*i)? {
                    ',' => *i += 1,
                    '}' => {
                        *i += 1;
                        return Some(Json::Obj(m));
                    }
                    _ => return None,
                }
            }
        }
        '[' => {
            *i += 1;
            let mut v = Vec::new();
            skip_ws(c, i);
            if *c.get(*i)? == ']' {
                *i += 1;
                return Some(Json::Arr(v));
            }
            loop {
                v.push(parse_value(c, i)?);
                skip_ws(c, i);
                match *c.get(*i)? {
                    ',' => *i += 1,
                    ']' => {
                        *i += 1;
                        return Some(Json::Arr(v));
                    }
                    _ => return None,
                }
            }
        }
        '"' => parse_string(c, i).map(Json::Str),
        't' => {
            if c[*i..].starts_with(&['t', 'r', 'u', 'e']) {
                *i += 4;
                Some(Json::Bool(true))
            } else {
                None
            }
        }
        'f' => {
            if c[*i..].starts_with(&['f', 'a', 'l', 's', 'e']) {
                *i += 5;
                Some(Json::Bool(false))
            } else {
                None
            }
        }
        'n' => {
            if c[*i..].starts_with(&['n', 'u', 'l', 'l']) {
                *i += 4;
                Some(Json::Null)
            } else {
                None
            }
        }
        _ => {
            let start = *i;
            if ch == '-' || ch.is_ascii_digit() {
                if ch == '-' {
                    *i += 1;
                }
                while *i < c.len() && c[*i].is_ascii_digit() {
                    *i += 1;
                }
                if *i < c.len() && c[*i] == '.' {
                    *i += 1;
                    while *i < c.len() && c[*i].is_ascii_digit() {
                        *i += 1;
                    }
                }
                let s: String = c[start..*i].iter().collect();
                s.parse::<f64>().ok().map(Json::Num)
            } else {
                None
            }
        }
    }
}

fn parse_string(c: &[char], i: &mut usize) -> Option<String> {
    if *c.get(*i)? != '"' {
        return None;
    }
    *i += 1;
    let mut s = String::new();
    loop {
        let ch = *c.get(*i)?;
        *i += 1;
        match ch {
            '"' => return Some(s),
            '\\' => {
                let e = *c.get(*i)?;
                *i += 1;
                match e {
                    '"' => s.push('"'),
                    '\\' => s.push('\\'),
                    '/' => s.push('/'),
                    'b' => s.push('\u{8}'),
                    'f' => s.push('\u{c}'),
                    'n' => s.push('\n'),
                    'r' => s.push('\r'),
                    't' => s.push('\t'),
                    'u' => {
                        let hex: String = c.get(*i..*i + 4)?.iter().collect();
                        *i += 4;
                        let n = u32::from_str_radix(&hex, 16).ok()?;
                        s.push(char::from_u32(n)?);
                    }
                    _ => return None,
                }
            }
            c => s.push(c),
        }
    }
}

// ---------------------------------------------------------------- 帧

/// 读一条 LSP/DAP 消息体（先读 `Content-Length` 头）。DAP 用同一个帧格式。
pub(crate) fn read_message(input: &mut impl BufRead) -> Option<String> {
    let mut len: Option<usize> = None;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line).ok()? == 0 {
            return None; // EOF
        }
        let t = line.trim_end();
        if t.is_empty() {
            break;
        }
        if let Some(rest) = t.strip_prefix("Content-Length:") {
            len = rest.trim().parse().ok();
        }
    }
    let len = len?;
    let mut buf = vec![0u8; len];
    input.read_exact(&mut buf).ok()?;
    String::from_utf8(buf).ok()
}

pub(crate) fn write_message(out: &mut impl Write, body: &str) {
    let _ = write!(out, "Content-Length: {}\r\n\r\n{}", body.len(), body);
    let _ = out.flush();
}

// ---------------------------------------------------------------- 服务

struct State {
    /// uri → 本地临时文件（spawn 检查时用）
    files: HashMap<String, std::path::PathBuf>,
    /// 已经 `shutdown` 过
    shutdown: bool,
    /// 第 389 轮：已经收到过合法 `initialize`（LSP 状态机；initialize 之前/之后的请求口径不同）
    initialized: bool,
}

/// 第 311 轮：进程存活探测（只读；用于清扫死进程的 `man_lsp-<pid>` 目录）。
/// 第 403 轮：改 `pub(crate)`——`lanc dap` 清扫 `lanc-dap-<pid>`/`man-dap-*-<pid>`、`lanc doctor` 清扫
/// `lanc-doctor-smoke-<pid>` 复用同一判定（只删死进程目录，活进程/不可判定保守不删）。
#[cfg(windows)]
pub(crate) fn pid_alive(pid: u32) -> bool {
    // SAFETY: 只查询进程是否存在并立即关闭句柄；pid 来自临时目录名（任意 u32），OpenProcess 对不存在 pid 返回空。
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if !h.is_null() {
            CloseHandle(h);
            return true;
        }
        // 拒绝访问（5）= 进程存在但无权查询 → 视为存活（保守，不删）。
        GetLastError() == 5
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut std::ffi::c_void;
    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
    fn GetLastError() -> u32;
}

#[cfg(all(not(windows), target_os = "linux"))]
pub(crate) fn pid_alive(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}

#[cfg(all(not(windows), not(target_os = "linux")))]
pub(crate) fn pid_alive(pid: u32) -> bool {
    // 其它 Unix（如 macOS）无 /proc：无法经济判定 → 保守视为存活，不主动删。
    let _ = pid;
    true
}

#[cfg(windows)]
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

/// 第 311 轮：`lanc lsp` 启动时清扫**死进程**留下的 `man_lsp-<pid>` 目录。
///
/// 被强杀的 LSP（编辑器关进程/崩溃/旧版 D10）没机会走 304 的退出回收，会留下空目录；310 起 D10 已优雅收尾
/// （不再制造这类残留），但编辑器侧强杀仍可能产生。这里只删名字严格为 `man_lsp-<数字>`、PID 不是自己且
/// **已不存在**的目录；活进程的目录（可能有别的 LSP 实例）一律不碰。
fn sweep_dead_man_lsp_dirs(my_pid: u32) {
    let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        let Some(rest) = name.strip_prefix("man_lsp-") else {
            continue;
        };
        let Ok(pid) = rest.parse::<u32>() else {
            continue;
        };
        if pid == my_pid || pid_alive(pid) {
            continue;
        }
        let _ = std::fs::remove_dir_all(ent.path());
    }
}

/// 入口：跑 stdio LSP 循环。返回退出码。
pub fn serve() -> i32 {
    let stdin = std::io::stdin();
    let mut input = BufReader::new(stdin.lock());
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    // 第 311 轮：先清扫死进程的 `man_lsp-<pid>` 目录（被强杀的旧实例残留），再建自己的。
    sweep_dead_man_lsp_dirs(std::process::id());
    let mut st = State {
        files: HashMap::new(),
        shutdown: false,
        initialized: false,
    };
    // 第 304 轮：LSP 临时文档目录改为按进程隔离 `man_lsp-<pid>`（避免多实例互相覆盖/共享残留），
    // 并在退出（exit 或 stdin 关闭）时回收；此前固定 `man_lsp` 且从不清理，按文档 URI 哈希累积文件。
    let dir = std::env::temp_dir().join(format!("man_lsp-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);

    while let Some(body) = read_message(&mut input) {
        let Some(msg) = parse_json(&body) else {
            continue;
        };
        let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let id = msg.get("id").cloned();

        // 第 389 轮：**LSP 状态机**（规范 3.x）——
        // ① `initialize` 之前：请求回 error `-32002` ServerNotInitialized（旧代码 hover/shutdown 直接回 result:null、
        //    未知方法回 -32601）；通知忽略（旧代码 didOpen 在 initialize 前也会处理并推诊断）；`exit` 仍按规范退出码；
        // ② `initialize` 只能一次：重复 initialize → `-32600` InvalidRequest（旧代码被接受并再次回 capabilities）；
        // ③ `shutdown` 之后：请求一律 `-32600` InvalidRequest（旧代码 hover 仍回 result:null、重复 shutdown 也回 null）；
        //    通知忽略（`exit` 仍按 shutdown 状态给 0/1）。
        if method != "exit" {
            if !st.initialized && method != "initialize" {
                if id.is_some() {
                    reply_error(
                        &mut out,
                        id,
                        -32002,
                        "Server not initialized（请先发 initialize）",
                    );
                }
                continue;
            }
            if st.initialized && !st.shutdown && method == "initialize" {
                reply_error(
                    &mut out,
                    id,
                    -32600,
                    "InvalidRequest：initialize 只能发一次",
                );
                continue;
            }
            if st.shutdown {
                if id.is_some() {
                    reply_error(
                        &mut out,
                        id,
                        -32600,
                        "InvalidRequest：server 已 shutdown，不再处理请求",
                    );
                }
                continue;
            }
        }

        match method {
            "initialize" => {
                // 第 389 轮：规范要求 InitializeParams（含 capabilities）；旧代码缺 params/非对象也回 capabilities。
                if !matches!(msg.get("params"), Some(Json::Obj(_))) {
                    reply_error(
                        &mut out,
                        id,
                        -32602,
                        "InvalidParams：initialize 需要 params 对象（含 capabilities）",
                    );
                    continue;
                }
                st.initialized = true;
                let caps = Json::Obj(vec![
                    (
                        "capabilities".into(),
                        Json::Obj(vec![
                            (
                                "textDocumentSync".into(),
                                Json::Num(1.0), // 1 = 全量同步
                            ),
                            ("documentFormattingProvider".into(), Json::Bool(false)),
                            ("hoverProvider".into(), Json::Bool(true)),
                            ("inlayHintProvider".into(), Json::Bool(true)),
                        ]),
                    ),
                    (
                        "serverInfo".into(),
                        Json::Obj(vec![
                            ("name".into(), Json::Str("lanc-lsp".into())),
                            ("version".into(), Json::Str("0.1.0".into())),
                        ]),
                    ),
                ]);
                reply(&mut out, id, caps);
            }
            "initialized" => {}
            "shutdown" => {
                st.shutdown = true;
                reply(&mut out, id, Json::Null);
            }
            "exit" => {
                // 第 304 轮：按 LSP 规范退出；回收本进程临时文档目录。
                let _ = std::fs::remove_dir_all(&dir);
                return if st.shutdown { 0 } else { 1 };
            }
            "textDocument/didOpen" | "textDocument/didChange" => {
                let params = msg.get("params");
                let uri = params
                    .and_then(|p| p.get("textDocument"))
                    .and_then(|d| d.get("uri"))
                    .and_then(|u| u.as_str())
                    .map(|s| s.to_string());
                let text = params
                    .and_then(|p| p.get("textDocument"))
                    .and_then(|d| d.get("text"))
                    .and_then(|t| t.as_str())
                    .map(|s| s.to_string())
                    .or_else(|| {
                        // didChange：取 contentChanges[0].text
                        params
                            .and_then(|p| p.get("contentChanges"))
                            .and_then(|c| match c {
                                Json::Arr(items) => items.first(),
                                _ => None,
                            })
                            .and_then(|c| c.get("text"))
                            .and_then(|t| t.as_str())
                            .map(|s| s.to_string())
                    });

                if let (Some(uri), Some(text)) = (uri, text) {
                    let diags = check_document(&dir, &uri, &text, &mut st.files);
                    publish(&mut out, &uri, diags);
                }
            }
            // 第 356 轮：`textDocument/didClose`——LSP 要求文件关闭时清该文件诊断（并释放映射）。
            // 此前该通知落到 `_` 分支被忽略：映射与提示缓存残留、编辑器里的旧诊断不被清（重开同名/换内容才更新）。
            // 现在：移除映射 + 推空诊断（publishDiagnostics diagnostics=[]）；之后 hover/inlayHint 对已关文件回 null/[]。
            "textDocument/didClose" => {
                let uri = msg
                    .get("params")
                    .and_then(|p| p.get("textDocument"))
                    .and_then(|d| d.get("uri"))
                    .and_then(|u| u.as_str())
                    .map(|s| s.to_string());
                if let Some(uri) = uri {
                    st.files.remove(&uri);
                    publish(&mut out, &uri, Vec::new());
                }
            }
            "textDocument/hover" => {
                let params = msg.get("params");
                let uri = params
                    .and_then(|p| p.get("textDocument"))
                    .and_then(|d| d.get("uri"))
                    .and_then(|u| u.as_str())
                    .map(|s| s.to_string());
                let line = params
                    .and_then(|p| p.get("position"))
                    .and_then(|x| x.get("line"))
                    .and_then(|x| x.as_f64())
                    .unwrap_or(0.0);
                let character = params
                    .and_then(|p| p.get("position"))
                    .and_then(|x| x.get("character"))
                    .and_then(|x| x.as_f64())
                    .unwrap_or(0.0);
                let result = match uri {
                    Some(uri) => hover(&dir, &uri, line, character, &mut st.files),
                    None => Json::Null,
                };
                reply(&mut out, id, result);
            }
            "textDocument/inlayHint" => {
                let uri = msg
                    .get("params")
                    .and_then(|p| p.get("textDocument"))
                    .and_then(|d| d.get("uri"))
                    .and_then(|u| u.as_str())
                    .map(|s| s.to_string());
                // 第 355 轮：按请求 `range` 过滤（LSP 约定 end 排他）。此前忽略 range 返回文件全部提示——
                // 编辑器只请求可视区时也会收到整文件提示（越界提示/浪费）。缺 range 或缺字段时不过滤（既有行为）。
                let range = msg
                    .get("params")
                    .and_then(|p| p.get("range"))
                    .and_then(|r| {
                        let sl = r
                            .get("start")
                            .and_then(|x| x.get("line"))
                            .and_then(|x| x.as_f64())?;
                        let sc = r
                            .get("start")
                            .and_then(|x| x.get("character"))
                            .and_then(|x| x.as_f64())
                            .unwrap_or(0.0);
                        let el = r
                            .get("end")
                            .and_then(|x| x.get("line"))
                            .and_then(|x| x.as_f64())?;
                        let ec = r
                            .get("end")
                            .and_then(|x| x.get("character"))
                            .and_then(|x| x.as_f64())
                            .unwrap_or(0.0);
                        Some((sl, sc, el, ec))
                    });
                let result = match uri {
                    Some(uri) => inlay_hints(&uri, &mut st.files, range),
                    None => Json::Arr(Vec::new()),
                };
                reply(&mut out, id, result);
            }
            _ => {
                // 未知方法：带 id 的请求要回错，通知则忽略
                if id.is_some() {
                    let err = Json::Obj(vec![
                        ("code".into(), Json::Num(-32601.0)),
                        (
                            "message".into(),
                            Json::Str(format!("不支持的方法：{method}")),
                        ),
                    ]);
                    let body = Json::Obj(vec![
                        ("jsonrpc".into(), Json::Str("2.0".into())),
                        ("id".into(), id.unwrap_or(Json::Null)),
                        ("error".into(), err),
                    ]);
                    write_message(&mut out, &body.to_text());
                }
            }
        }
    }
    // 第 304 轮：stdin 关闭导致的自然退出也回收本进程临时文档目录。
    let _ = std::fs::remove_dir_all(&dir);
    0
}

fn reply(out: &mut impl Write, id: Option<Json>, result: Json) {
    let body = Json::Obj(vec![
        ("jsonrpc".into(), Json::Str("2.0".into())),
        ("id".into(), id.unwrap_or(Json::Null)),
        ("result".into(), result),
    ]);
    write_message(out, &body.to_text());
}

/// 第 389 轮：错误响应（LSP 状态机 `-32002`/`-32600`/`-32602` 用）。
fn reply_error(out: &mut impl Write, id: Option<Json>, code: i32, message: &str) {
    let err = Json::Obj(vec![
        ("code".into(), Json::Num(code as f64)),
        ("message".into(), Json::Str(message.to_string())),
    ]);
    let body = Json::Obj(vec![
        ("jsonrpc".into(), Json::Str("2.0".into())),
        ("id".into(), id.unwrap_or(Json::Null)),
        ("error".into(), err),
    ]);
    write_message(out, &body.to_text());
}

fn publish(out: &mut impl Write, uri: &str, diags: Vec<Json>) {
    let params = Json::Obj(vec![
        ("uri".into(), Json::Str(uri.to_string())),
        ("diagnostics".into(), Json::Arr(diags)),
    ]);
    let body = Json::Obj(vec![
        ("jsonrpc".into(), Json::Str("2.0".into())),
        (
            "method".into(),
            Json::Str("textDocument/publishDiagnostics".into()),
        ),
        ("params".into(), params),
    ]);
    write_message(out, &body.to_text());
}

/// `textDocument/hover`：把 (line, character) 换成字节偏移，问一次编译器。
///
/// 位置口径：LSP 的 `character` 是 **UTF-16 码元**（不是字节、也不是 Unicode 标量），
/// 所以换算必须按 `encode_utf16().count()` 累加，不能按 `chars().count()`。
fn hover(
    _dir: &std::path::Path,
    uri: &str,
    line: f64,
    character: f64,
    files: &mut HashMap<String, std::path::PathBuf>,
) -> Json {
    let path = match files.get(uri) {
        Some(p) => p.clone(),
        None => return Json::Null,
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Json::Null;
    };
    let Some(offset) = position_to_byte(&text, line as usize, character as usize) else {
        return Json::Null;
    };
    let exe = std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("lanc"));
    let out = std::process::Command::new(exe)
        .arg("--hover")
        .arg("--at")
        .arg(offset.to_string())
        .arg(&path)
        .output();
    let Ok(out) = out else {
        return Json::Null;
    };
    if !out.status.success() {
        // 光标不在已知符号上：LSP 里"没有 hover"就是 null
        return Json::Null;
    }
    let value = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if value.is_empty() {
        return Json::Null;
    }
    // 用 range 让编辑器把整块 hover 定位到光标词上；这里给"光标所在行首到行尾"，
    // 客户端会自己收窄。简单起见只给 contents 也合法。
    Json::Obj(vec![(
        "contents".into(),
        Json::Obj(vec![
            ("kind".into(), Json::Str("plaintext".into())),
            ("value".into(), Json::Str(value)),
        ]),
    )])
}

/// `textDocument/inlayHint`：问编译器"哪些 `let` 是推断的、推成了什么类型"（第 355 轮起按请求 `range` 过滤）。
///
/// 输出格式（`lanc --hints`）：`行:列\t: 类型`（行 0 基、列是 UTF-16 码元）。
/// 这里只做转发 + 包成 LSP 的 `InlayHint[]`——类型判断在编译器里，
/// **和 hover 是同一份逻辑**，所以两者不可能说法不一致。
fn inlay_hints(
    uri: &str,
    files: &mut HashMap<String, std::path::PathBuf>,
    range: Option<(f64, f64, f64, f64)>,
) -> Json {
    let Some(path) = files.get(uri).cloned() else {
        return Json::Arr(Vec::new());
    };
    let exe = std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("lanc"));
    let out = std::process::Command::new(exe)
        .arg("--hints")
        .arg(&path)
        .output();
    let Ok(out) = out else {
        return Json::Arr(Vec::new());
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut items = Vec::new();
    for line in text.lines() {
        let Some((pos, label)) = line.split_once('\t') else {
            continue;
        };
        let Some((l, c)) = pos.split_once(':') else {
            continue;
        };
        let (Ok(l), Ok(c)) = (l.parse::<f64>(), c.parse::<f64>()) else {
            continue;
        };
        // 第 355 轮：range 过滤（start 含、end 排他；行内按 character 比较）。
        if let Some((sl, sc, el, ec)) = range {
            let after_start = l > sl || (l == sl && c >= sc);
            let before_end = l < el || (l == el && c < ec);
            if !(after_start && before_end) {
                continue;
            }
        }
        items.push(Json::Obj(vec![
            (
                "position".into(),
                Json::Obj(vec![
                    ("line".into(), Json::Num(l)),
                    ("character".into(), Json::Num(c)),
                ]),
            ),
            ("label".into(), Json::Str(label.to_string())),
            // 2 = InlayHintKind::Type（编辑器据此决定样式）
            ("kind".into(), Json::Num(2.0)),
        ]));
    }
    Json::Arr(items)
}
/// (0 基行, UTF-16 列) → 字节偏移。越界返回 `None`。
fn position_to_byte(text: &str, line: usize, character: usize) -> Option<usize> {
    let mut offset = 0usize;
    for (i, l) in text.split_inclusive('\n').enumerate() {
        if i == line {
            let mut units = 0usize;
            for ch in l.chars() {
                if units >= character {
                    return Some(offset);
                }
                // `\r\n` 里的 `\r` 不算一列（LSP 只认 `\n` 断行）
                if ch == '\n' || ch == '\r' {
                    break;
                }
                units += ch.len_utf16();
                offset += ch.len_utf8();
            }
            return Some(offset);
        }
        offset += l.len();
    }
    // 光标在文件末尾（最后一行没有换行符）
    if line == text.split_inclusive('\n').count() {
        return Some(text.len());
    }
    None
}
/// 把文档写到临时文件，spawn `lanc --check --diag-format json`，转成 LSP 诊断。
fn check_document(
    dir: &std::path::Path,
    uri: &str,
    text: &str,
    files: &mut HashMap<String, std::path::PathBuf>,
) -> Vec<Json> {
    let path = files.entry(uri.to_string()).or_insert_with(|| {
        // uri → 稳定文件名（用哈希避免非法字符）
        let mut h: u64 = 1469598103934665603;
        for b in uri.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(1099511628211);
        }
        dir.join(format!("{h:016x}.man"))
    });
    if std::fs::write(&path, text).is_err() {
        return Vec::new();
    }
    let exe = std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("lanc"));
    let out = std::process::Command::new(exe)
        .arg("--check")
        .arg("--diag-format")
        .arg("json")
        .arg(&*path)
        .output();
    let Ok(out) = out else {
        return Vec::new();
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    let Some(json) = parse_json(stdout.trim()) else {
        return Vec::new();
    };
    let Some(Json::Arr(items)) = json.get("diagnostics") else {
        return Vec::new();
    };
    items
        .iter()
        .map(|d| {
            let sev = match d.get("severity").and_then(|s| s.as_str()) {
                Some("error") => 1,
                Some("warning") => 2,
                _ => 1,
            };
            let num = |p: &str, k: &str| {
                d.get(p)
                    .and_then(|x| x.get(k))
                    .and_then(|x| x.as_f64())
                    .unwrap_or(0.0)
            };
            let mut o = vec![
                (
                    "range".to_string(),
                    Json::Obj(vec![
                        (
                            "start".into(),
                            Json::Obj(vec![
                                ("line".into(), Json::Num(num("start", "line"))),
                                ("character".into(), Json::Num(num("start", "character"))),
                            ]),
                        ),
                        (
                            "end".into(),
                            Json::Obj(vec![
                                ("line".into(), Json::Num(num("end", "line"))),
                                ("character".into(), Json::Num(num("end", "character"))),
                            ]),
                        ),
                    ]),
                ),
                ("severity".into(), Json::Num(sev as f64)),
            ];
            if let Some(code) = d.get("code").and_then(|c| c.as_str()) {
                o.push(("code".into(), Json::Str(code.to_string())));
            }
            if let Some(m) = d.get("message").and_then(|m| m.as_str()) {
                // LSP 没有 help 字段；把帮助文本附在消息末尾（社区通行做法），
                // `source` 只放工具名，别拿它夹带别的信息。
                let full = match d.get("help").and_then(|h| h.as_str()) {
                    Some(h) => format!("{m}\n\n帮助：{h}"),
                    None => m.to_string(),
                };
                o.push(("message".into(), Json::Str(full)));
            }
            o.push(("source".into(), Json::Str("lanc".into())));
            Json::Obj(o)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_with_chinese_and_escapes() {
        let v = parse_json(r#"{"a":"中文\n\"x\"","b":[1,2],"c":null,"d":true}"#).unwrap();
        assert_eq!(v.get("a").and_then(|x| x.as_str()), Some("中文\n\"x\""));
        assert_eq!(
            v.get("b"),
            Some(&Json::Arr(vec![Json::Num(1.0), Json::Num(2.0)]))
        );
        assert_eq!(v.get("c"), Some(&Json::Null));
        assert_eq!(v.get("d"), Some(&Json::Bool(true)));
    }

    #[test]
    fn roundtrip_numbers_stay_integers() {
        let v = Json::Obj(vec![("id".into(), Json::Num(1.0))]);
        assert_eq!(v.to_text(), r#"{"id":1}"#);
    }

    #[test]
    fn rejects_trailing_garbage() {
        assert!(parse_json("{} x").is_none());
    }

    #[test]
    fn escapes_control_chars_on_write() {
        let v = Json::Str("a\u{1}b".into());
        assert!(v.to_text().contains("\\u0001"));
    }
}
