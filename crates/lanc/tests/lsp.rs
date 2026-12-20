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

/// 第 355 轮：**`textDocument/inlayHint` 按请求 `range` 过滤**（LSP 约定：start 含、end 排他）。旧实现忽略 range，
/// 编辑器只请求可视区时也返回整文件全部提示（越界提示/浪费）。缺 range 或缺字段时仍返回全部（既有行为）。
#[test]
fn lsp_inlay_hint_honors_range() {
    let src = "fn main() i64 {\n    let x: i64 = 1i64\n    let y = x + 2i64\n    let z = y + 3i64\n    return z\n}\n";
    let mut lsp = Lsp::spawn();
    lsp.send(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#);
    let init = lsp.read_frame();
    assert!(
        init.contains("\"inlayHintProvider\":true"),
        "initialize: {init}"
    );
    lsp.send(r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#);
    let uri = "file:///man-lsp-range/main.man";
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didOpen\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\",\"languageId\":\"man\",\"version\":1,\"text\":{}}}}}}}",
        json_str(src)
    ));
    let diag = lsp.read_frame();
    assert!(
        diag.contains("\"diagnostics\":[]"),
        "didOpen 应空诊断：{diag}"
    );
    let hint_req = |id: u32, range: Option<&str>| -> String {
        match range {
            Some(r) => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"textDocument/inlayHint\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}},\"range\":{r}}}}}"
            ),
            None => format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"textDocument/inlayHint\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}}}}}}"
            ),
        }
    };

    // ① range 0..2（行 0 起、行 2 字符 0 止）：行 1 是显式类型 `let x: i64`，无提示 → 应为空。
    lsp.send(&hint_req(
        2,
        Some("{\"start\":{\"line\":0,\"character\":0},\"end\":{\"line\":2,\"character\":0}}"),
    ));
    let h0 = lsp.read_frame();
    assert_eq!(
        h0.matches("\"label\":").count(),
        0,
        "range 0..2 内不应有 inlayHint（行 2 的推断 let 在 end 排他边界外）：{h0}"
    );
    assert!(h0.contains("\"result\":[]"), "range 0..2 应回空数组：{h0}");

    // ② range 2..3：只含行 2 的 `let y` → 恰 1 条，且 line=2。
    lsp.send(&hint_req(
        3,
        Some("{\"start\":{\"line\":2,\"character\":0},\"end\":{\"line\":3,\"character\":0}}"),
    ));
    let h1 = lsp.read_frame();
    assert_eq!(
        h1.matches("\"label\":").count(),
        1,
        "range 2..3 应恰 1 条 inlayHint：{h1}"
    );
    assert!(
        h1.contains("\"line\":2") && h1.contains("\": i64\""),
        "range 2..3 的提示应在行 2 且为 `: i64`：{h1}"
    );
    assert!(
        !h1.contains("\"line\":3"),
        "range 2..3 不应包含行 3 提示：{h1}"
    );

    // ③ range 2..4：含行 2、行 3 两个推断 let → 2 条。
    lsp.send(&hint_req(
        4,
        Some("{\"start\":{\"line\":2,\"character\":0},\"end\":{\"line\":4,\"character\":0}}"),
    ));
    let h2 = lsp.read_frame();
    assert_eq!(
        h2.matches("\"label\":").count(),
        2,
        "range 2..4 应 2 条 inlayHint：{h2}"
    );
    assert!(
        h2.contains("\"line\":2") && h2.contains("\"line\":3"),
        "range 2..4 应含行 2、3 提示：{h2}"
    );

    // ④ 不带 range：仍返回全部（2 条，既有行为不变）。
    lsp.send(&hint_req(5, None));
    let hall = lsp.read_frame();
    assert_eq!(
        hall.matches("\"label\":").count(),
        2,
        "无 range 应返回全部 2 条 inlayHint（既有行为）：{hall}"
    );

    lsp.shutdown();
}

/// 第 356 轮：**`textDocument/didClose` 关闭文件清诊断 + 释放状态**。LSP 约定文件关闭时服务端应清该文件诊断；
/// 旧实现把 didClose 落到 `_` 分支忽略：旧诊断留在编辑器里、映射残留（hover 仍回旧内容）。现：移除映射 +
/// 推 `publishDiagnostics` 空数组；之后 hover 回 null；重新 didOpen（哪怕同名坏源码）重新建映射并推新诊断。
#[test]
fn lsp_did_close_clears_diagnostics_and_state() {
    let good = "fn main() i64 {\n    let x: i64 = 1i64\n    let y = x + 2i64\n    return y\n}\n";
    let bad = "fn main() i64 {\n    let z: i64 = true\n    return z\n}\n";
    let mut lsp = Lsp::spawn();
    lsp.send(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#);
    let _ = lsp.read_frame();
    lsp.send(r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#);
    let uri = "file:///man-lsp-close/main.man";
    let open = |text: &str| {
        format!(
            "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didOpen\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\",\"languageId\":\"man\",\"version\":1,\"text\":{}}}}}}}",
            json_str(text)
        )
    };
    let close = format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didClose\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}}}}}}"
    );
    // ① 打开好源码 → 空诊断；hover 正常（i64）。
    lsp.send(&open(good));
    let d0 = lsp.read_frame();
    assert!(
        d0.contains("\"diagnostics\":[]"),
        "didOpen 好源码应空诊断：{d0}"
    );
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"textDocument/hover\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}},\"position\":{{\"line\":2,\"character\":12}}}}}}"
    ));
    let h0 = lsp.read_frame();
    assert!(
        h0.contains("\"id\":2") && h0.contains("\"value\"") && h0.contains("i64"),
        "关闭前 hover 应回 i64：{h0}"
    );
    // ② didClose → 推空诊断；随后 hover 应回 null（映射已释放）。
    lsp.send(&close);
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"textDocument/hover\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}},\"position\":{{\"line\":2,\"character\":12}}}}}}"
    ));
    let d1 = lsp.read_frame();
    assert!(
        d1.contains("textDocument/publishDiagnostics")
            && d1.contains(&format!("\"uri\":\"{uri}\""))
            && d1.contains("\"diagnostics\":[]"),
        "didClose 应推空诊断清编辑器：{d1}"
    );
    let h1 = lsp.read_frame();
    assert!(
        h1.contains("\"id\":3") && h1.contains("\"result\":null"),
        "关闭后 hover 应回 null（文件映射已释放）：{h1}"
    );
    // ③ 重新打开（同名坏源码）→ 重新建映射并推新诊断（E-TYPE-*）。
    lsp.send(&open(bad));
    let d2 = lsp.read_frame();
    assert!(
        d2.contains("textDocument/publishDiagnostics")
            && d2.contains("\"diagnostics\":[{")
            && d2.contains("E-TYPE"),
        "重新 didOpen 坏源码应推非空 E-TYPE 诊断：{d2}"
    );
    // ④ 再次 didClose → 再推空诊断；然后 shutdown 正常（空诊断帧先到，shutdown 回复后到）。
    lsp.send(&close);
    lsp.send(r#"{"jsonrpc":"2.0","id":99,"method":"shutdown","params":null}"#);
    let d3 = lsp.read_frame();
    assert!(
        d3.contains("textDocument/publishDiagnostics") && d3.contains("\"diagnostics\":[]"),
        "第二次 didClose 应再推空诊断：{d3}"
    );
    let sd = lsp.read_frame();
    assert!(
        sd.contains("\"id\":99") && sd.contains("\"result\":null"),
        "shutdown 应回 result=null：{sd}"
    );
    lsp.send(r#"{"jsonrpc":"2.0","method":"exit","params":null}"#);
    let status = lsp.child.wait().expect("等 lsp 退出");
    assert_eq!(status.code(), Some(0), "shutdown 后 exit 应 exit 0");
}

/// 第 362 轮：**`textDocument/hover` 的「没有可 hover」路径与编辑后新鲜度**——此前只测过命中符号（350）。
/// 现在补：关键词/空白处 → `result:null`；越界行 → null（不崩）；未打开过的文件 → null；
/// `didChange` 改类型后 hover 必须反映**新文本**（`let y = x + 2i64` → i64；改成 `let y = true` → bool，非陈旧值）。
#[test]
fn lsp_hover_null_paths_and_reflects_did_change() {
    let v1 = "fn main() i64 {\n    let x: i64 = 1i64\n    let y = x + 2i64\n    return x\n}\n";
    let v2 = "fn main() i64 {\n    let x: i64 = 1i64\n    let y = true\n    return x\n}\n";
    let mut lsp = Lsp::spawn();
    lsp.send(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#);
    let _ = lsp.read_frame();
    lsp.send(r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#);
    let uri = "file:///man-lsp-hover/main.man";
    let hover_req = |id: u32, u: &str, line: u32, ch: u32| -> String {
        format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"textDocument/hover\",\"params\":{{\"textDocument\":{{\"uri\":\"{u}\"}},\"position\":{{\"line\":{line},\"character\":{ch}}}}}}}"
        )
    };
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didOpen\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\",\"languageId\":\"man\",\"version\":1,\"text\":{}}}}}}}",
        json_str(v1)
    ));
    let d0 = lsp.read_frame();
    assert!(d0.contains("\"diagnostics\":[]"), "didOpen 应空诊断：{d0}");

    // ① 命中符号：`let y` 的 y（0 基行 2、列 8）→ i64。
    lsp.send(&hover_req(2, uri, 2, 8));
    let h0 = lsp.read_frame();
    assert!(
        h0.contains("\"id\":2") && h0.contains("\"value\"") && h0.contains("i64"),
        "hover y 应回 i64：{h0}"
    );

    // ② 关键词处（line 0 `fn` 的 f）→ result:null（没有可 hover 的符号）。
    lsp.send(&hover_req(3, uri, 0, 0));
    let h1 = lsp.read_frame();
    assert!(
        h1.contains("\"id\":3") && h1.contains("\"result\":null"),
        "关键词处 hover 应 result:null：{h1}"
    );

    // ③ 越界行（line 999）→ result:null（不得崩/挂起）。
    lsp.send(&hover_req(4, uri, 999, 0));
    let h2 = lsp.read_frame();
    assert!(
        h2.contains("\"id\":4") && h2.contains("\"result\":null"),
        "越界行 hover 应 result:null：{h2}"
    );

    // ④ 未打开过的文件 → result:null。
    lsp.send(&hover_req(
        5,
        "file:///man-lsp-hover/never-opened.man",
        0,
        0,
    ));
    let h3 = lsp.read_frame();
    assert!(
        h3.contains("\"id\":5") && h3.contains("\"result\":null"),
        "未打开文件 hover 应 result:null：{h3}"
    );

    // ⑤ didChange：`let y = true` → hover y 应回 bool（反映新文本，不是陈旧的 i64）。
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didChange\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\",\"version\":2}},\"contentChanges\":[{{\"text\":{}}}]}}}}",
        json_str(v2)
    ));
    let d1 = lsp.read_frame();
    // `let y = true` 未使用 → 警告 W-UNUSED-VARIABLE（不是错误）：LSP 诊断 severity=2（warning）映射也顺带覆盖。
    assert!(
        d1.contains("textDocument/publishDiagnostics")
            && d1.contains("W-UNUSED-VARIABLE")
            && d1.contains("\"severity\":2"),
        "didChange 后应推 W-UNUSED-VARIABLE 警告（severity=2）：{d1}"
    );
    lsp.send(&hover_req(6, uri, 2, 8));
    let h4 = lsp.read_frame();
    assert!(
        h4.contains("\"id\":6") && h4.contains("\"value\"") && h4.contains("bool"),
        "didChange 后 hover y 应回 bool（反映新文本）：{h4}"
    );
    assert!(
        !h4.contains("i64"),
        "didChange 后 hover y 不应再是陈旧 i64：{h4}"
    );

    lsp.shutdown();
}

/// 第 365 轮：**语法错误（E-PARSE-*）的 LSP 诊断映射 + 修复后恢复**——350 只测类型错误（E-TYPE-*）、362 测警告
/// （W-*）；语法错误走 parser 诊断（`--check --diag-format json` 的 start/end 0 基行列 → LSP `range` + severity=1）
/// 此前未覆盖。另验证 `didChange` 修好后诊断清空、hover 恢复可命中（错误恢复不残留旧诊断）。
#[test]
fn lsp_syntax_error_diagnostic_and_recovery() {
    let broken = "fn main() i64 {\n    let x = \n    return x\n}\n";
    let fixed = "fn main() i64 {\n    let x: i64 = 1i64\n    return x\n}\n";
    let mut lsp = Lsp::spawn();
    lsp.send(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#);
    let _ = lsp.read_frame();
    lsp.send(r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#);
    let uri = "file:///man-lsp-syntax/main.man";
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didOpen\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\",\"languageId\":\"man\",\"version\":1,\"text\":{}}}}}}}",
        json_str(broken)
    ));
    let d0 = lsp.read_frame();
    // `let x = ` 行尾缺表达式：E-PARSE-EXPR；parser 把「看到换行」记为行 1 列 12 → 行 2 列 0（0 基，
    // 与 `--check --diag-format json` 的 start/end 完全一致）；severity=1（error）。
    assert!(
        d0.contains("textDocument/publishDiagnostics")
            && d0.contains("E-PARSE-EXPR")
            && d0.contains("\"severity\":1"),
        "语法错误应推 E-PARSE-EXPR + severity=1：{d0}"
    );
    assert!(
        d0.contains("\"range\":{\"start\":{\"line\":1,\"character\":12},\"end\":{\"line\":2,\"character\":0}}"),
        "E-PARSE-EXPR 的 LSP range 应为行 1 列 12 → 行 2 列 0（换行处，与 --check json 一致）：{d0}"
    );

    // didChange 修好 → 诊断清空（空数组）。
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didChange\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\",\"version\":2}},\"contentChanges\":[{{\"text\":{}}}]}}}}",
        json_str(fixed)
    ));
    let d1 = lsp.read_frame();
    assert!(
        d1.contains("textDocument/publishDiagnostics") && d1.contains("\"diagnostics\":[]"),
        "修好后 didChange 应推空诊断（旧语法错误不得残留）：{d1}"
    );

    // 恢复后 hover 可命中 `x`（行 1 `let x: i64`、列 8）→ i64。
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"textDocument/hover\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}},\"position\":{{\"line\":1,\"character\":8}}}}}}"
    ));
    let h = lsp.read_frame();
    assert!(
        h.contains("\"id\":2") && h.contains("\"value\"") && h.contains("i64"),
        "修好后 hover x 应回 i64：{h}"
    );

    lsp.shutdown();
}

/// 第 374 轮：**inlayHint 的字符级 range 边界**（start 含 / end 排他）——355 只测了整行边界
/// （`2..3`、`2..4`），字符级「9 在内 / 9 在 end 外 / 10 在 start 外」未覆盖；本轮锁死 355 的字符比较语义：
/// 行 2 `let y` 提示在 (2,9)、行 3 `let z` 提示在 (3,9)。
#[test]
fn lsp_inlay_hint_character_boundaries() {
    let src = "fn main() i64 {\n    let x: i64 = 1i64\n    let y = x + 2i64\n    let z = y + 3i64\n    return z\n}\n";
    let mut lsp = Lsp::spawn();
    lsp.send(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#);
    let init = lsp.read_frame();
    assert!(
        init.contains("\"inlayHintProvider\":true"),
        "initialize: {init}"
    );
    lsp.send(r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#);
    let uri = "file:///man-lsp-charrange/main.man";
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didOpen\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\",\"languageId\":\"man\",\"version\":1,\"text\":{}}}}}}}",
        json_str(src)
    ));
    let diag = lsp.read_frame();
    assert!(
        diag.contains("\"diagnostics\":[]"),
        "didOpen 应空诊断：{diag}"
    );
    let mut id = 2u32;
    let mut hints = |lsp: &mut Lsp, start: (u32, u32), end: (u32, u32)| -> String {
        id += 1;
        lsp.send(&format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"textDocument/inlayHint\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}},\"range\":{{\"start\":{{\"line\":{},\"character\":{}}},\"end\":{{\"line\":{},\"character\":{}}}}}}}}}",
            start.0, start.1, end.0, end.1
        ));
        lsp.read_frame()
    };
    let count = |f: &str| f.matches("\"label\":").count();

    // ① 确认提示位置：无 range 时恰 2 条，位置 (2,9)/(3,9)。
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"textDocument/inlayHint\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}}}}}}"
    ));
    let all = lsp.read_frame();
    assert_eq!(count(&all), 2, "无 range 应 2 条提示：{all}");
    assert!(
        all.contains("\"position\":{\"line\":2,\"character\":9}")
            && all.contains("\"position\":{\"line\":3,\"character\":9}"),
        "提示位置应为 (2,9) 与 (3,9)：{all}"
    );

    // ② start 字符 10 > 提示字符 9 → 行 2 被排除；end (3,0) → 行 3 被排除 → 空。
    let a = hints(&mut lsp, (2, 10), (3, 0));
    assert_eq!(count(&a), 0, "start 在提示之后（2,10）应排除行 2 提示：{a}");
    assert!(a.contains("\"result\":[]"), "应为空数组：{a}");

    // ③ end 字符 9（排他）→ 行 2 提示 (2,9) 在 end 外 → 空（字符级排他，非整行）。
    let b = hints(&mut lsp, (2, 0), (2, 9));
    assert_eq!(count(&b), 0, "end (2,9) 排他应排除 (2,9) 提示：{b}");

    // ④ start 字符 9（含）→ 行 2 提示含在内 → 1 条（行 2）。
    let c = hints(&mut lsp, (2, 9), (2, 10));
    assert_eq!(count(&c), 1, "start (2,9) 含应命中行 2 提示：{c}");
    assert!(
        c.contains("\"line\":2") && !c.contains("\"line\":3"),
        "应只含行 2：{c}"
    );

    // ⑤ (2,10)..(3,10)：行 2 排除、行 3 的 (3,9) 含在内 → 1 条（行 3）。
    let d = hints(&mut lsp, (2, 10), (3, 10));
    assert_eq!(count(&d), 1, "应命中行 3 提示（3,9）：{d}");
    assert!(
        d.contains("\"line\":3") && !d.contains("\"line\":2"),
        "应只含行 3：{d}"
    );

    // ⑥ (2,9)..(3,10)：两个都含 → 2 条。
    let e = hints(&mut lsp, (2, 9), (3, 10));
    assert_eq!(count(&e), 2, "应命中两条提示：{e}");

    // ⑦ (3,0)..(3,9)：行 3 的 (3,9) 在 end 排他外 → 空。
    let f = hints(&mut lsp, (3, 0), (3, 9));
    assert_eq!(count(&f), 0, "end (3,9) 排他应排除行 3 提示：{f}");

    lsp.shutdown();
}

/// 第 380 轮：**LSP 未知方法/畸形帧健壮性**——未知请求应回 `-32601`「不支持的方法」+ 原 id（客户端不能干等），
/// 未知**通知**不回帧；畸形 JSON 帧忽略；三者之后服务仍存活（后续 hover 正常）。此前只有正常路径与
/// 350/355/356/362/365 的功能测试，协议健壮性未覆盖（LSP 未实现 definition/completion/documentSymbol 等，
/// 编辑器发来这些请求时服务不能崩也不能静默）。
#[test]
fn lsp_unknown_methods_and_malformed_frames_are_robust() {
    let src = "fn main() i64 {\n    let x = 1i64\n    return x\n}\n";
    let mut lsp = Lsp::spawn();
    lsp.send(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#);
    let init = lsp.read_frame();
    assert!(
        init.contains("\"result\"") && init.contains("serverInfo"),
        "initialize: {init}"
    );
    lsp.send(r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#);
    let uri = "file:///man-lsp-unknown/main.man";
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didOpen\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\",\"languageId\":\"man\",\"version\":1,\"text\":{}}}}}}}",
        json_str(src)
    ));
    let diag = lsp.read_frame();
    assert!(
        diag.contains("\"diagnostics\":[]"),
        "didOpen 应空诊断：{diag}"
    );

    // ① 未实现的请求（definition）→ 必须是 error -32601 + 原 id + 点名方法，不能沉默/崩。
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"textDocument/definition\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}},\"position\":{{\"line\":1,\"character\":8}}}}}}"
    ));
    let r2 = lsp.read_frame();
    assert!(
        r2.contains("\"id\":2") && r2.contains("\"error\"") && r2.contains("-32601"),
        "未知请求应回 error -32601 + 原 id=2：{r2}"
    );
    assert!(
        r2.contains("不支持的方法") && r2.contains("textDocument/definition"),
        "错误应点名不支持的方法：{r2}"
    );
    assert!(!r2.contains("\"result\""), "未知请求不应回 result：{r2}");

    // ② 未知通知（无 id）→ 不回帧；紧随其后的 hover 应直接收到 id=3 的正常响应（服务仍存活）。
    lsp.send(
        r#"{"jsonrpc":"2.0","method":"workspace/didChangeConfiguration","params":{"settings":{}}}"#,
    );
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"textDocument/hover\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}},\"position\":{{\"line\":1,\"character\":8}}}}}}"
    ));
    let h3 = lsp.read_frame();
    assert!(
        h3.contains("\"id\":3") && h3.contains("\"value\"") && h3.contains("i64"),
        "未知通知不应回帧；hover 应回 id=3 且命中 i64：{h3}"
    );

    // ③ 畸形 JSON 帧（Content-Length 合法、body 不是 JSON）→ 忽略、不回帧；后续 inlayHint id=4 正常。
    lsp.send(r#"{this is not json!!"#);
    lsp.send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"textDocument/inlayHint\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}}}}}}"
    ));
    let h4 = lsp.read_frame();
    assert!(
        h4.contains("\"id\":4") && h4.contains("\"result\""),
        "畸形帧应被忽略；inlayHint 应回 id=4 正常响应：{h4}"
    );
    assert!(!h4.contains("error"), "畸形帧不应产生 error 帧：{h4}");

    // ④ 缺 method 的请求（带 id）→ 同样按未知方法回 -32601（不能静默）。
    lsp.send(r#"{"jsonrpc":"2.0","id":5}"#);
    let r5 = lsp.read_frame();
    assert!(
        r5.contains("\"id\":5") && r5.contains("-32601") && r5.contains("不支持的方法"),
        "缺 method 的请求应回 -32601：{r5}"
    );

    // ⑤ 服务仍可正常 shutdown。
    lsp.shutdown();
}

/// 第 389 轮：**LSP 状态机**（规范 3.x）——旧代码：`initialize` 前 hover/shutdown 直接回 `result:null`、
/// 未知方法回 -32601；`initialize` 重复被接受；`shutdown` 后请求仍回 `result:null`；`initialize` 缺 params 也回
/// capabilities。现按规范：① initialize 前请求 → `-32002` ServerNotInitialized、通知忽略；② 重复 initialize →
/// `-32600`；③ shutdown 后请求 → `-32600`；④ initialize 缺/非法 params → `-32602`；`exit` 退出码保持（有
/// shutdown=0，无=1）。
#[test]
fn lsp_state_machine_before_init_duplicate_init_and_after_shutdown() {
    // 会话 A：initialize 前请求/通知/非法 params → 合法 init → 重复 init → shutdown → shutdown 后请求 → exit。
    let mut lsp = Lsp::spawn();
    lsp.send(r#"{"jsonrpc":"2.0","id":1,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///x/a.man"},"position":{"line":0,"character":0}}}"#);
    let r1 = lsp.read_frame();
    assert!(
        r1.contains("\"id\":1") && r1.contains("\"error\"") && r1.contains("-32002"),
        "initialize 前 hover 应 error -32002：{r1}"
    );
    assert!(
        !r1.contains("\"result\""),
        "initialize 前不应回 result：{r1}"
    );

    lsp.send(r#"{"jsonrpc":"2.0","id":2,"method":"shutdown"}"#);
    let r2 = lsp.read_frame();
    assert!(
        r2.contains("\"id\":2") && r2.contains("-32002"),
        "initialize 前 shutdown 应 -32002：{r2}"
    );

    // initialize 前 didOpen 通知应被忽略（不推诊断）——若被处理，这里会先读到 publishDiagnostics 而不是 id:3。
    lsp.send(
        r#"{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///x/a.man","languageId":"man","version":1,"text":"fn main() i64 {\n    let z: i64 = true\n    return z\n}\n"}}}"#,
    );
    // 非法 params（数字）→ -32602。
    lsp.send(r#"{"jsonrpc":"2.0","id":3,"method":"initialize","params":123}"#);
    let r3 = lsp.read_frame();
    assert!(
        r3.contains("\"id\":3") && r3.contains("-32602"),
        "非法 initialize params 应 -32602（且 didOpen 被忽略）：{r3}"
    );

    // 缺 params → -32602。
    lsp.send(r#"{"jsonrpc":"2.0","id":4,"method":"initialize"}"#);
    let r4 = lsp.read_frame();
    assert!(
        r4.contains("\"id\":4") && r4.contains("-32602"),
        "缺 initialize params 应 -32602：{r4}"
    );

    // 合法 initialize（params 对象，无 capabilities 也接受——lanc doctor 握手就是 params:{}）。
    lsp.send(r#"{"jsonrpc":"2.0","id":5,"method":"initialize","params":{}}"#);
    let r5 = lsp.read_frame();
    assert!(
        r5.contains("\"id\":5") && r5.contains("\"result\"") && r5.contains("serverInfo"),
        "initialize 应成功：{r5}"
    );

    // 重复 initialize → -32600。
    lsp.send(r#"{"jsonrpc":"2.0","id":6,"method":"initialize","params":{"capabilities":{}}}"#);
    let r6 = lsp.read_frame();
    assert!(
        r6.contains("\"id\":6") && r6.contains("\"error\"") && r6.contains("-32600"),
        "重复 initialize 应 -32600：{r6}"
    );

    // shutdown → result null；再 shutdown / hover → -32600。
    lsp.send(r#"{"jsonrpc":"2.0","id":7,"method":"shutdown"}"#);
    let r7 = lsp.read_frame();
    assert!(
        r7.contains("\"id\":7") && r7.contains("\"result\":null"),
        "shutdown 应 result null：{r7}"
    );
    lsp.send(r#"{"jsonrpc":"2.0","id":8,"method":"shutdown"}"#);
    let r8 = lsp.read_frame();
    assert!(
        r8.contains("\"id\":8") && r8.contains("-32600"),
        "shutdown 后 shutdown 应 -32600：{r8}"
    );
    lsp.send(r#"{"jsonrpc":"2.0","id":9,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///x/a.man"},"position":{"line":0,"character":0}}}"#);
    let r9 = lsp.read_frame();
    assert!(
        r9.contains("\"id\":9") && r9.contains("-32600"),
        "shutdown 后 hover 应 -32600：{r9}"
    );
    lsp.send(r#"{"jsonrpc":"2.0","method":"exit"}"#);
    let status = lsp.child.wait().expect("等 lsp 退出");
    assert_eq!(status.code(), Some(0), "shutdown 后 exit 应 exit 0");

    // 会话 B：没有 shutdown 直接 exit → exit 1（规范；既有行为保持）。
    let mut lsp2 = Lsp::spawn();
    lsp2.send(r#"{"jsonrpc":"2.0","method":"exit"}"#);
    let status = lsp2.child.wait().expect("等 lsp2 退出");
    assert_eq!(status.code(), Some(1), "未 shutdown 直接 exit 应 exit 1");

    // 会话 C：initialize 后正常 hover 仍工作（状态机不误伤正常路径）。
    let mut lsp3 = Lsp::spawn();
    lsp3.send(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#);
    let init = lsp3.read_frame();
    assert!(init.contains("serverInfo"), "initialize 应成功：{init}");
    lsp3.send(r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#);
    lsp3.send(r#"{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///x/b.man","languageId":"man","version":1,"text":"fn main() i64 {\n    let x = 1i64\n    return x\n}\n"}}}"#);
    let diag = lsp3.read_frame();
    assert!(
        diag.contains("\"diagnostics\":[]"),
        "didOpen 应空诊断：{diag}"
    );
    lsp3.send(r#"{"jsonrpc":"2.0","id":2,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///x/b.man"},"position":{"line":1,"character":8}}}"#);
    let h = lsp3.read_frame();
    assert!(
        h.contains("\"id\":2") && h.contains("\"value\"") && h.contains("i64"),
        "initialize 后 hover 应正常命中 i64：{h}"
    );
    lsp3.shutdown();
}
