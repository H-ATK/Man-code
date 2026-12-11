//! `lanc fmt`：**只动空白**的格式化器（L6e）。
//!
//! # 为什么不做"重新排版"
//!
//! Man 用**换行**分隔语句（不是 `;`），所以"重排 token 间距"这件事天生带语义风险：
//! 把两行合并、或把一行拆成两行，都可能改变程序结构。所以 v1 的 formatter 只做
//! **可证明不改语义**的四件事：
//!
//! 1. 按 `{}` / `()` / `[]` 的嵌套重新缩进（每层 4 空格）；
//! 2. 去掉行尾空白；
//! 3. 行首的 tab 换成空格（缩进统一）；
//! 4. 连续空行压成一行，文件末尾保证有一个换行。
//!
//! token 的内容**一个字节都不碰**，所以"语义不变"可以靠"token 序列不变"来测
//! （见 `tests/fmt.rs`）。代价是它不会帮你折行/合并行——那是以后的 L6e-2。
//!
//! # 为什么先 lex 一遍
//!
//! 缩进要按**真实的**括号嵌套算，不能按字符数（字符串里的 `{`、注释里的 `[` 不算）。
//! 词法失败时直接拒绝格式化——半懂不懂地改一个已经坏了的文件最糟糕。

use l_frontend::TokenKind;

/// 每一层缩进的空格数。
const INDENT: usize = 4;

/// 格式化的结果：`Err` 里是"为什么不能格式化"（词法错误）。
pub type FmtResult = Result<String, Vec<String>>;

/// 把源码重新缩进。语义不变（token 序列不变），幂等（`format(format(x)) == format(x)`）。
pub fn format(src: &str) -> FmtResult {
    // BOM 单独留着：Windows 编辑器默认写 BOM，去掉会让用户以为文件坏了。
    let (bom, body) = match src.strip_prefix('\u{feff}') {
        Some(rest) => ("\u{feff}", rest),
        None => ("", src),
    };

    let lexed = l_frontend::lex(body);
    if !lexed.diags.is_empty() {
        let msgs = lexed
            .diags
            .iter()
            .map(|d| format!("{}: {}", d.code, d.message))
            .collect();
        return Err(msgs);
    }

    // 每行的起始字节偏移
    let mut line_starts = vec![0usize];
    for (i, b) in body.bytes().enumerate() {
        if b == b'\n' {
            line_starts.push(i + 1);
        }
    }

    // 每个 token 落在第几行（注释不产生 token，所以注释行是"空 token 行"）
    let mut per_line: Vec<Vec<TokenKind>> = vec![Vec::new(); line_starts.len()];
    for tok in &lexed.tokens {
        if matches!(tok.kind, TokenKind::Eof) {
            continue;
        }
        let li = match line_starts.binary_search(&tok.span.start) {
            Ok(i) => i,
            Err(0) => 0,
            Err(i) => i - 1,
        };
        if li < per_line.len() {
            per_line[li].push(tok.kind.clone());
        }
    }

    let lines: Vec<&str> = body.split('\n').collect();
    let mut out = String::with_capacity(body.len() + 64);
    let mut depth: usize = 0;
    let mut pending_blank = false;

    for (i, raw) in lines.iter().enumerate() {
        // 最后一段是末尾换行之后的空串，单独处理（不产出额外空行）
        if i == lines.len() - 1 && raw.is_empty() {
            break;
        }
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            // 文件开头不留空行；中间连续空行只留一行
            if !out.is_empty() {
                pending_blank = true;
            }
            continue;
        }
        if pending_blank {
            out.push('\n');
            pending_blank = false;
        }

        let toks = &per_line[i];
        // 行首的闭括号要比当前层少缩进一层：`}` 归到它关掉的那层的上一层
        let mut leading_closers = 0usize;
        for t in toks {
            if is_closer(t) {
                leading_closers += 1;
            } else {
                break;
            }
        }
        let level = depth.saturating_sub(leading_closers);
        for _ in 0..level * INDENT {
            out.push(' ');
        }
        out.push_str(trimmed);
        out.push('\n');

        // 更新层数（行内的开/闭都算上，顺序不影响结果）
        for t in toks {
            if is_opener(t) {
                depth += 1;
            } else if is_closer(t) {
                depth = depth.saturating_sub(1);
            }
        }
    }

    Ok(format!("{bom}{out}"))
}

fn is_opener(k: &TokenKind) -> bool {
    matches!(
        k,
        TokenKind::LBrace | TokenKind::LParen | TokenKind::LBracket
    )
}

fn is_closer(k: &TokenKind) -> bool {
    matches!(
        k,
        TokenKind::RBrace | TokenKind::RParen | TokenKind::RBracket
    )
}
