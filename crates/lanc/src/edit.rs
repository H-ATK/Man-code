//! L6d：编辑器骨架——**可测的编辑核心**。
//!
//! 设计见 `docs/l6/tooling-design.md` §4。这一层刻意和终端解耦：
//!
//! - 输入是 `Msg`（按键消息），不是字节流
//! - 输出是 `Buffer` 状态，不是屏幕
//!
//! 这样编辑语义可以在没有终端的环境里**完整测**；全屏渲染与 raw-mode
//! 读键只是薄薄一层，等能手动验证时再接（见 §4.3）。
//!
//! 不用闭包（L9 才有）：按键分派是 `Msg` 枚举 + `match`。

/// 按键消息。加字段时记得同步 `apply` 的 `match`（硬规则 8）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Msg {
    Insert(char),
    Backspace,
    Enter,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    GotoLine(usize),
    Save,
    Quit,
}

/// 编辑器缓冲区：按行存，光标位置是 (row, col)，col 是**字符**下标。
#[derive(Debug, Clone)]
pub struct Buffer {
    pub lines: Vec<String>,
    pub row: usize,
    pub col: usize,
    /// 第 428 轮：源文件行尾是否 CRLF——保存时按原风格还原（`text()` 用 `\r\n`）；混合/孤立 `\r` 归 LF。
    /// 旧代码 `split('\n')` 把 `\r` 留在行尾：`End` 后插入会插到 `\r` **之后**（`ab\r\nx` → 字节
    /// `61 62 0d 78 0a`，CR 跑到行中间、终端把它当换行显示成多一行/文本错位，CRLF 文件被写坏）。
    pub crlf: bool,
    /// 第 429 轮：源文件是否带 UTF-8 BOM——保存时原样放回文件头。旧代码 BOM 被当普通字符留在第 1 行行首：
    /// `Home`/行首插入会插到 BOM **之前**（`x\u{feff}ab` → BOM 跑到文件中间），`lanc --check` 报
    /// `E-LEX-CHAR: 非法字符`、源文件被写坏。
    pub bom: bool,
}

impl Buffer {
    pub fn from_text(text: &str) -> Self {
        // 第 429 轮：BOM 单独拿出（保存时放回文件头）——不能当第 1 行内容，否则行首插入会跑到 BOM 前面。
        let (bom, text) = match text.strip_prefix('\u{feff}') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        // 第 428 轮：CRLF 归一——行内不保留 `\r`；全部换行都是 CRLF 才按 CRLF 保存（混合行尾归 LF）。
        let crlf = text.contains("\r\n") && !text.replace("\r\n", "").contains('\n');
        let mut lines: Vec<String> = text
            .split('\n')
            .map(|s| s.strip_suffix('\r').unwrap_or(s).to_string())
            .collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        Self {
            lines,
            row: 0,
            col: 0,
            crlf,
            bom,
        }
    }

    pub fn text(&self) -> String {
        let sep = if self.crlf { "\r\n" } else { "\n" };
        let mut out = String::new();
        if self.bom {
            out.push('\u{feff}');
        }
        out.push_str(&self.lines.join(sep));
        out
    }

    fn line(&self) -> &str {
        &self.lines[self.row.min(self.lines.len() - 1)]
    }

    fn line_len(&self) -> usize {
        self.line().chars().count()
    }

    /// 应用一条消息；返回是否请求退出。
    pub fn apply(&mut self, msg: &Msg) -> bool {
        match msg {
            Msg::Insert(c) => {
                let at = self.col.min(self.line_len());
                let mut chars: Vec<char> = self.line().chars().collect();
                chars.insert(at, *c);
                self.lines[self.row] = chars.into_iter().collect();
                self.col = at + 1;
            }
            Msg::Backspace => {
                if self.col > 0 {
                    let at = (self.col - 1).min(self.line_len());
                    let mut chars: Vec<char> = self.line().chars().collect();
                    chars.remove(at);
                    self.lines[self.row] = chars.into_iter().collect();
                    self.col = at;
                } else if self.row > 0 {
                    // 行首退格：与上一行合并
                    let tail = self.lines.remove(self.row);
                    self.row -= 1;
                    self.col = self.line_len();
                    self.lines[self.row].push_str(&tail);
                }
            }
            Msg::Enter => {
                let at = self.col.min(self.line_len());
                let chars: Vec<char> = self.line().chars().collect();
                let head: String = chars[..at].iter().collect();
                let tail: String = chars[at..].iter().collect();
                self.lines[self.row] = head;
                self.row += 1;
                self.lines.insert(self.row, tail);
                self.col = 0;
            }
            Msg::Left => {
                if self.col > 0 {
                    self.col -= 1;
                } else if self.row > 0 {
                    self.row -= 1;
                    self.col = self.line_len();
                }
            }
            Msg::Right => {
                if self.col < self.line_len() {
                    self.col += 1;
                } else if self.row + 1 < self.lines.len() {
                    self.row += 1;
                    self.col = 0;
                }
            }
            Msg::Up => {
                if self.row > 0 {
                    self.row -= 1;
                    self.col = self.col.min(self.line_len());
                }
            }
            Msg::Down => {
                if self.row + 1 < self.lines.len() {
                    self.row += 1;
                    self.col = self.col.min(self.line_len());
                }
            }
            Msg::Home => self.col = 0,
            Msg::End => self.col = self.line_len(),
            Msg::GotoLine(n) => {
                let n = (*n).max(1);
                self.row = (n - 1).min(self.lines.len() - 1);
                self.col = 0;
            }
            Msg::Save => {}
            Msg::Quit => return true,
        }
        false
    }

    /// 光标处的行列（1 基），给状态栏用。
    pub fn cursor_1based(&self) -> (usize, usize) {
        (self.row + 1, self.col + 1)
    }
}

/// 脚本驱动：`--script` 时按行解释命令，便于自动化验证编辑语义。
///
/// 命令集（每行一条）：
/// `i <文本>` 插入 · `bs` 退格 · `enter` 回车 · `left/right/up/down`
/// `home/end` · `goto <行号>` · `save` · `quit`
pub fn run_script(buf: &mut Buffer, script: &str) -> Result<Vec<Msg>, String> {
    // 第 430 轮：脚本文件可能带 UTF-8 BOM（Notepad 保存）——旧代码把 BOM 当第 1 行命令的一部分：
    // 首行 `i X` 变成 `\u{feff}i` → `第 1 行：不认识的命令`、整个脚本不执行。这里先剥掉开头 BOM。
    let script = script.strip_prefix('\u{feff}').unwrap_or(script);
    let mut applied = Vec::new();
    for (lineno, raw) in script.lines().enumerate() {
        let no = lineno + 1;
        let line = raw.trim_end_matches('\r');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (cmd, rest) = match line.split_once(' ') {
            Some((c, r)) => (c, r),
            None => (line, ""),
        };
        let msg = match cmd {
            "i" => {
                let mut ms = Vec::new();
                for ch in rest.chars() {
                    ms.push(Msg::Insert(ch));
                }
                for m in &ms {
                    buf.apply(m);
                }
                applied.extend(ms);
                continue;
            }
            "bs" => Msg::Backspace,
            "enter" => Msg::Enter,
            "left" => Msg::Left,
            "right" => Msg::Right,
            "up" => Msg::Up,
            "down" => Msg::Down,
            "home" => Msg::Home,
            "end" => Msg::End,
            "goto" => Msg::GotoLine(
                rest.trim()
                    .parse()
                    .map_err(|_| format!("第 {no} 行：`goto` 需要行号"))?,
            ),
            "save" => Msg::Save,
            "quit" => Msg::Quit,
            other => return Err(format!("第 {no} 行：不认识的命令 `{other}`")),
        };
        buf.apply(&msg);
        applied.push(msg);
    }
    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str, script: &str) -> String {
        let mut b = Buffer::from_text(text);
        run_script(&mut b, script).expect("脚本应当能跑");
        b.text()
    }

    /// 第 428 轮：CRLF 文件——读入不把 `\r` 留行尾；`End`+插入仍在该行末尾、保存还原 CRLF（旧代码写坏成 `ab\rx\n`）。
    #[test]
    fn crlf_line_endings_are_preserved_and_end_insert_stays_on_line() {
        let mut b = Buffer::from_text("ab\r\ncd\r\n");
        assert!(b.crlf, "纯 CRLF 源应按 CRLF 保存");
        assert_eq!(b.lines, vec!["ab", "cd", ""], "行内不应残留 \\r");
        b.apply(&Msg::End); // 第 1 行末尾（col=2）
        b.apply(&Msg::Insert('x'));
        assert_eq!(b.text(), "abx\r\ncd\r\n");
        b.apply(&Msg::Down);
        b.apply(&Msg::Home);
        b.apply(&Msg::Insert('y'));
        assert_eq!(b.text(), "abx\r\nycd\r\n");
    }

    /// 第 428 轮：混合行尾（LF+CRLF）→ 归 LF 保存（不产生行内 `\r`）。
    #[test]
    fn mixed_line_endings_normalize_to_lf() {
        let mut b = Buffer::from_text("a\nb\r\nc");
        assert!(!b.crlf, "混合行尾归 LF");
        assert_eq!(b.lines, vec!["a", "b", "c"]);
        b.apply(&Msg::Down);
        b.apply(&Msg::End);
        b.apply(&Msg::Insert('!'));
        assert_eq!(b.text(), "a\nb!\nc");
    }

    /// 第 429 轮：BOM 文件——BOM 单独保存、行首插入留在 BOM 之后（旧代码插入跑到 BOM 之前 → BOM 进文件中间，
    /// `--check` 报 `E-LEX-CHAR`）；BOM+CRLF 组合两者都保留。
    #[test]
    fn bom_is_preserved_and_home_insert_stays_after_bom() {
        let mut b = Buffer::from_text("\u{feff}ab\ncd\n");
        assert!(b.bom && !b.crlf, "LF+BOM");
        assert_eq!(b.lines, vec!["ab", "cd", ""], "BOM 不应留在行内容里");
        b.apply(&Msg::End); // 第 1 行首？End 到行尾；用 Home 到行首再插入
        b.apply(&Msg::Home);
        b.apply(&Msg::Insert('x'));
        assert_eq!(b.text(), "\u{feff}xab\ncd\n", "x 应在 BOM 之后");

        let mut c = Buffer::from_text("\u{feff}ab\r\ncd\r\n");
        assert!(c.bom && c.crlf, "CRLF+BOM");
        c.apply(&Msg::Home);
        c.apply(&Msg::Insert('y'));
        assert_eq!(c.text(), "\u{feff}yab\r\ncd\r\n");
    }

    /// 第 430 轮：`--script` 脚本带 UTF-8 BOM（Notepad 保存）——先剥 BOM 再解释命令（旧：首行命令变成
    /// `\u{feff}i` → `第 1 行：不认识的命令`）。
    #[test]
    fn script_with_utf8_bom_is_accepted() {
        let out = run("ab\ncd\n", "\u{feff}i X\ngoto 2\ni Y\n");
        assert_eq!(out, "Xab\nYcd\n");
    }

    #[test]
    fn inserts_and_splits_lines() {
        let out = run("", "i hello\nenter\ni world\n");
        assert_eq!(out, "hello\nworld");
    }

    #[test]
    fn backspace_merges_lines_at_column_zero() {
        let out = run("ab\ncd", "goto 2\nbs");
        assert_eq!(out, "abcd");
    }

    #[test]
    fn cursor_movement_and_insert_mid_line() {
        let out = run("ac", "end\nleft\ni b");
        assert_eq!(out, "abc");
    }

    #[test]
    fn arrows_cross_line_boundaries() {
        let mut b = Buffer::from_text("ab\ncd");
        b.apply(&Msg::End); // ab| → 行尾
        b.apply(&Msg::Right); // 到下一行行首
        assert_eq!(b.cursor_1based(), (2, 1));
        b.apply(&Msg::Left); // 回到上一行行尾
        assert_eq!(b.cursor_1based(), (1, 3));
    }

    #[test]
    fn goto_clamps_out_of_range() {
        let mut b = Buffer::from_text("a\nb\nc");
        b.apply(&Msg::GotoLine(99));
        assert_eq!(b.cursor_1based().0, 3);
        b.apply(&Msg::GotoLine(1));
        assert_eq!(b.cursor_1based().0, 1);
    }

    #[test]
    fn multibyte_columns_are_chars_not_bytes() {
        let out = run("中文", "end\ni !");
        assert_eq!(out, "中文!");
        let mut b = Buffer::from_text("中文");
        b.apply(&Msg::End);
        assert_eq!(b.col, 2, "列按字符算，不是字节");
    }

    #[test]
    fn rejects_unknown_command() {
        let mut b = Buffer::from_text("");
        assert!(run_script(&mut b, "frobnicate").is_err());
    }
}
