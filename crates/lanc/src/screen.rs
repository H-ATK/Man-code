//! L6d 全屏前端的两块纯逻辑：**按键序列解析** 与 **ANSI 帧渲染**。
//!
//! 刻意不碰终端：`parse_keys` 吃字节吐 `Msg`，`render` 吃 `Buffer` 吐字符串。
//! 于是交互路径可以在没有终端的环境里测（`lanc edit --keys`）。
//!
//! 终端只负责两件事：把字节喂进来、把字符串写出去。

use crate::edit::{Buffer, Msg};

/// 终端尺寸下限，防止 0 行 0 列。
pub const MIN_ROWS: usize = 3;
pub const MIN_COLS: usize = 20;

/// 把一段按键字节流解析成消息序列。
///
/// 识别：
/// - 可打印 UTF-8（含中文）
/// - `\x1b[A/B/C/D` 方向键
/// - `\r` / `\n` 回车
/// - `\x7f` / `\x08` 退格
/// - `\x11`（Ctrl-Q）退出
/// - `\x1b` 单独出现视为退出（没有后续序列时）
pub fn parse_keys(input: &[u8]) -> Vec<Msg> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < input.len() {
        let b = input[i];
        if b == 0x1b {
            // 转义序列：ESC [ X
            if input.get(i + 1) == Some(&b'[') {
                if let Some(c) = input.get(i + 2) {
                    let msg = match c {
                        b'A' => Some(Msg::Up),
                        b'B' => Some(Msg::Down),
                        b'C' => Some(Msg::Right),
                        b'D' => Some(Msg::Left),
                        b'H' => Some(Msg::Home),
                        b'F' => Some(Msg::End),
                        _ => None,
                    };
                    if let Some(m) = msg {
                        out.push(m);
                        i += 3;
                        continue;
                    }
                }
            }
            // 孤立的 ESC：退出
            out.push(Msg::Quit);
            i += 1;
            continue;
        }
        match b {
            // 第 414 轮：**`\r\n`（Windows 文本文件/粘贴的 CRLF）算一个 Enter**——旧代码 `\r` 和 `\n` 各自产生
            // `Msg::Enter`：`--keys` 文件用记事本/CRLF 保存（或粘贴 CRLF 文本）时**每个换行变成两个空行**
            // （实测 `i Z\r\n\x13` 写成 `i Z\n\nabc`，而 LF 版是 `i Z\nabc`）。终端按 Enter 仍只发 `\r`
            // （或 `\n`），单个 `\r`/`\n` 仍是一个 Enter；`\r\r` 仍是两个 Enter。
            b'\r' => {
                out.push(Msg::Enter);
                i += if input.get(i + 1) == Some(&b'\n') {
                    2
                } else {
                    1
                };
            }
            b'\n' => {
                out.push(Msg::Enter);
                i += 1;
            }
            0x7f | 0x08 => {
                out.push(Msg::Backspace);
                i += 1;
            }
            0x11 => {
                out.push(Msg::Quit);
                i += 1;
            }
            0x13 => {
                out.push(Msg::Save);
                i += 1;
            }
            _ => {
                // UTF-8 多字节：按首字节长度取整段
                let len = match b {
                    0x00..=0x7f => 1,
                    0xc0..=0xdf => 2,
                    0xe0..=0xef => 3,
                    0xf0..=0xf7 => 4,
                    _ => 1, // 非法首字节：跳过，别 panic
                };
                let end = (i + len).min(input.len());
                if let Ok(s) = std::str::from_utf8(&input[i..end]) {
                    if let Some(ch) = s.chars().next() {
                        if !ch.is_control() {
                            out.push(Msg::Insert(ch));
                        }
                    }
                }
                i = end;
            }
        }
    }
    out
}

/// 渲染一帧（ANSI）。返回的字符串可以直接写给终端。
///
/// 布局：上面 `rows-1` 行是文本，最后一行是状态栏。
/// 光标位置按 `cursor` 算，超出可视区时滚一段。
pub fn render(buf: &Buffer, cols: usize, rows: usize, dirty: bool, name: &str) -> String {
    let cols = cols.max(MIN_COLS);
    let rows = rows.max(MIN_ROWS);
    let text_rows = rows - 1;

    // 让光标那一行保持在可视区
    let mut top = 0usize;
    if buf.row >= text_rows {
        top = buf.row + 1 - text_rows;
    }

    let mut s = String::new();
    s.push_str("\x1b[H"); // 回到左上
    for r in 0..text_rows {
        s.push_str("\x1b[K"); // 清整行
        let idx = top + r;
        if idx < buf.lines.len() {
            let line = &buf.lines[idx];
            // 只取前 cols 个字符，避免换行撑破布局
            let clipped: String = line.chars().take(cols).collect();
            s.push_str(&clipped);
        }
        if r + 1 < text_rows {
            s.push_str("\r\n");
        }
    }

    // 状态栏
    s.push_str("\r\n\x1b[7m"); // 反显
    let (cr, cc) = buf.cursor_1based();
    let mark = if dirty { " [+]" } else { "" };
    let status = format!(
        " {name}{mark}  {cr}:{cc}  {} 行  Ctrl-Q 退出·Ctrl-S 保存 ",
        buf.lines.len()
    );
    let status: String = status.chars().take(cols).collect();
    s.push_str(&status);
    // 用空格补满状态栏
    let used = status.chars().count();
    for _ in used..cols {
        s.push(' ');
    }
    s.push_str("\x1b[0m");

    // 光标定位到 (row - top + 1, col + 1)
    let sr = buf.row - top + 1;
    let sc = buf.col + 1;
    s.push_str(&format!("\x1b[{sr};{sc}H\x1b[?25h"));
    s
}

/// 全屏进入/退出用的固定串（清屏、藏光标、恢复）。
pub const ENTER_SCREEN: &str = "\x1b[?1049h\x1b[?25l\x1b[2J";
pub const LEAVE_SCREEN: &str = "\x1b[?25h\x1b[?1049l";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_arrows() {
        let msgs = parse_keys(b"\x1b[A\x1b[B\x1b[C\x1b[D");
        assert_eq!(msgs, vec![Msg::Up, Msg::Down, Msg::Right, Msg::Left]);
    }

    #[test]
    fn parses_text_and_enter_and_backspace() {
        let msgs = parse_keys(b"ab\r\x7f");
        assert_eq!(
            msgs,
            vec![
                Msg::Insert('a'),
                Msg::Insert('b'),
                Msg::Enter,
                Msg::Backspace
            ]
        );
        // 第 414 轮：`\r\n`（Windows CRLF 文本文件/粘贴）算**一个** Enter；孤立 `\r`/`\n` 仍各一个；
        // `\r\r`、`\n\n` 仍是两个 Enter；`\n\r` 不是 CRLF（两个 Enter）。
        assert_eq!(
            parse_keys(b"a\r\nb"),
            vec![Msg::Insert('a'), Msg::Enter, Msg::Insert('b')],
            "CRLF 应算一个 Enter"
        );
        assert_eq!(
            parse_keys(b"a\r\r\nb"),
            vec![Msg::Insert('a'), Msg::Enter, Msg::Enter, Msg::Insert('b')],
            "`\\r` + `\\r\\n` = 两个 Enter"
        );
        assert_eq!(
            parse_keys(b"a\n\rb"),
            vec![Msg::Insert('a'), Msg::Enter, Msg::Enter, Msg::Insert('b')],
            "`\\n` + `\\r` 不是 CRLF，应两个 Enter"
        );
    }

    #[test]
    fn parses_utf8_multibyte() {
        let msgs = parse_keys("中".as_bytes());
        assert_eq!(msgs, vec![Msg::Insert('中')]);
    }

    #[test]
    fn ctrl_q_quits() {
        assert_eq!(parse_keys(b"\x11"), vec![Msg::Quit]);
    }

    #[test]
    fn render_shows_text_and_status() {
        let b = Buffer::from_text("hello\nworld");
        let f = render(&b, 40, 5, true, "a.man");
        assert!(f.contains("hello"), "{f}");
        assert!(f.contains("a.man"), "状态栏要文件名：{f}");
        assert!(f.contains("[+]"), "脏标记：{f}");
        assert!(f.contains("\x1b[1;1H"), "光标要在 1:1：{f}");
    }

    #[test]
    fn render_scrolls_to_keep_cursor_visible() {
        let text: Vec<String> = (0..50).map(|i| format!("line{i}")).collect();
        let mut b = Buffer::from_text(&text.join("\n"));
        b.row = 40;
        let f = render(&b, 40, 6, false, "x");
        assert!(f.contains("line40"), "光标行必须可见：{f}");
        assert!(!f.contains("line0\n"), "开头应已滚出：{f}");
    }

    #[test]
    fn render_clips_long_lines() {
        let b = Buffer::from_text(&"x".repeat(200));
        let f = render(&b, 30, 4, false, "x");
        // 文本行被裁到 30 列，帧里不该出现 200 个连续的 x
        assert!(!f.contains(&"x".repeat(31)), "长行要裁剪");
    }
}
