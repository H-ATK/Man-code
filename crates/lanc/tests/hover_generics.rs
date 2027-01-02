//! GL-04b：泛型声明的 hover 签名展示（`lanc --hover` 后端 + `lanc lsp` 转发）。
//! 单态化后 HIR 只剩实例名，hover 回退到单态化前 AST 展示源码里的泛型签名。

use std::io::{BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

const SRC: &str = "struct Boxed<T> {
    value: T,
}
impl<T> Boxed<T> {
    fn same<U>(&self, y: U) U {
        return y
    }
}
fn wrap<T: Copy>(x: T) Boxed<T> {
    return Boxed::<T>(x)
}
fn main() i64 {
    let b: Boxed<i64> = wrap(1i64)
    return b.same(2i64)
}
";

fn lanc() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_lanc"))
}

fn run_hover(at: usize) -> (Option<i32>, String, String) {
    let cwd = std::env::temp_dir().join(format!("lanc-hover-generic-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    std::fs::write(cwd.join("g.man"), SRC).expect("写 g.man");
    let out = Command::new(lanc())
        .args(["--hover", "--at", &at.to_string(), "g.man"])
        .current_dir(&cwd)
        .stdin(Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn lanc_hover_shows_generic_signatures() {
    let decl = SRC.find("fn wrap").expect("wrap 声明") + 3;
    let (c, out, err) = run_hover(decl);
    assert_eq!(c, Some(0), "泛型函数声明 hover 应 exit 0：{out}{err}");
    assert!(
        out.contains("fn wrap<T: Copy>(T) -> Boxed<T>"),
        "应展示泛型形参与返回类型：{out}"
    );

    let call = SRC.rfind("wrap(").expect("wrap 调用");
    let (c, out, err) = run_hover(call);
    assert_eq!(c, Some(0), "泛型函数调用 hover 应 exit 0：{out}{err}");
    assert!(
        out.contains("fn wrap<T: Copy>(T) -> Boxed<T>"),
        "调用处应能回退到泛型签名：{out}"
    );

    let st = SRC.find("struct Boxed").expect("struct") + "struct ".len();
    let (c, out, err) = run_hover(st);
    assert_eq!(c, Some(0), "泛型 struct 名 hover 应 exit 0：{out}{err}");
    assert!(out.contains("struct Boxed<T>"), "应展示 struct 形参：{out}");

    let md = SRC.find("fn same").expect("same") + 3;
    let (c, out, err) = run_hover(md);
    assert_eq!(c, Some(0), "泛型方法声明 hover 应 exit 0：{out}{err}");
    assert!(
        out.contains("impl<T> Boxed<T> { fn same<U>(&self, U) -> U }"),
        "应展示泛型 impl 与方法签名：{out}"
    );

    let mc = SRC.rfind("same(").expect("same 调用");
    let (c, out, err) = run_hover(mc);
    assert_eq!(c, Some(0), "泛型方法调用 hover 应 exit 0：{out}{err}");
    assert!(
        out.contains("fn same<U>(&self, U) -> U"),
        "方法调用应回退到泛型方法签名：{out}"
    );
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

    fn read_frame(&mut self) -> String {
        let mut header = Vec::new();
        loop {
            let mut b = [0u8; 1];
            self.stdout.read_exact(&mut b).expect("读 LSP header");
            header.push(b[0]);
            if header.ends_with(b"\r\n\r\n") {
                break;
            }
            assert!(header.len() <= 4096, "LSP header 过长");
        }
        let hs = String::from_utf8_lossy(&header);
        let len = hs
            .lines()
            .find_map(|l| {
                l.trim()
                    .strip_prefix("Content-Length:")
                    .map(|v| v.trim().parse::<usize>().expect("Content-Length"))
            })
            .unwrap_or_else(|| panic!("LSP header 缺 Content-Length：{hs}"));
        let mut body = vec![0u8; len];
        self.stdout.read_exact(&mut body).expect("读 LSP body");
        String::from_utf8_lossy(&body).to_string()
    }

    fn read_until(&mut self, needle: &str) -> String {
        for _ in 0..8 {
            let f = self.read_frame();
            if f.contains(needle) {
                return f;
            }
        }
        panic!("未收到含 {needle} 的 LSP 响应");
    }
}

#[test]
fn lsp_hover_shows_generic_signatures() {
    let mut lsp = Lsp::spawn();
    lsp.send(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
    let init = lsp.read_until("\"id\":1");
    assert!(
        init.contains("\"hoverProvider\":true"),
        "应有 hover 能力：{init}"
    );
    lsp.send(r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#);
    let escaped = SRC
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    let did_open = format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"file:///hover_generic.man","languageId":"man","version":1,"text":"{escaped}"}}}}}}"#
    );
    lsp.send(&did_open);
    lsp.send(
        r#"{"jsonrpc":"2.0","id":2,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///hover_generic.man"},"position":{"line":8,"character":3}}}"#,
    );
    let h = lsp.read_until("\"id\":2");
    assert!(
        h.contains("fn wrap<T: Copy>(T) -> Boxed<T>"),
        "LSP hover 应展示泛型函数签名：{h}"
    );
    lsp.send(
        r#"{"jsonrpc":"2.0","id":3,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///hover_generic.man"},"position":{"line":13,"character":13}}}"#,
    );
    let h2 = lsp.read_until("\"id\":3");
    assert!(
        h2.contains("fn same<U>(&self, U) -> U"),
        "LSP hover 应展示泛型方法签名：{h2}"
    );
    lsp.send(r#"{"jsonrpc":"2.0","id":9,"method":"shutdown"}"#);
    let _ = lsp.read_until("\"id\":9");
    lsp.send(r#"{"jsonrpc":"2.0","method":"exit"}"#);
    let status = lsp.child.wait().expect("等 lsp 退出");
    assert_eq!(status.code(), Some(0), "shutdown 后 exit 应 exit 0");
}
