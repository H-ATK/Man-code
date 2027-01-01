//! `lanc fmt`：**只动空白**的格式化器（L6e + L6e-2 折行；GAP-19）。
//!
//! # 为什么不做"重新排版"
//!
//! Man 用**换行**分隔语句（不是 `;`），所以"重排 token 间距"这件事天生带语义风险：
//! 把两行合并、或把一行拆成两行，都可能改变程序结构。所以 formatter 只做
//! **可证明不改语义**的五件事：
//!
//! 1. 按 `{}` / `()` / `[]` 的嵌套重新缩进（每层 4 空格）；
//! 2. 去掉行尾空白；
//! 3. 行首的 tab 换成空格（缩进统一）；
//! 4. 连续空行压成一行，文件末尾保证有一个换行；
//! 5. **canonical 折行**（L6e-2）：行宽（字符数，含缩进）> [`MAX_WIDTH`] 时，只在
//!    `()` / `[]` 内的 `,` 后折行；续行缩进按既有层级公式（闭括号开头的行少缩进一级）；
//!    没有安全断点的长行原样保留（不猜、不硬切）。
//!
//! token 的内容**一个字节都不碰**，所以"语义不变"可以靠"token 序列不变"来测
//! （见 `tests/fmt.rs`）；折行/缩进都是空白变更，幂等（`format(format(x)) == format(x)`）。
//!
//! # 为什么先 lex 一遍
//!
//! 缩进/折行都要按**真实的**括号嵌套与 token 算，不能按字符数（字符串里的 `{`、注释里的 `[` 不算）。
//! 词法失败时直接拒绝格式化——半懂不懂地改一个已经坏了的文件最糟糕。

use l_frontend::TokenKind;

/// 每一层缩进的空格数。
const INDENT: usize = 4;

/// canonical 折行宽度：按**字符数**（含缩进；CJK 每字符计 1），超过才折行。
const MAX_WIDTH: usize = 100;

/// 格式化的结果：`Err` 里是"为什么不能格式化"（词法错误）。
pub type FmtResult = Result<String, Vec<String>>;

/// 一行里的一个 token（字节范围相对 `body`）。
struct Tok {
    kind: TokenKind,
    start: usize,
    end: usize,
}

/// 把源码重新缩进 + canonical 折行。
/// 语义不变（token 序列不变），幂等（`format(format(x)) == format(x)`）。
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
    let mut per_line: Vec<Vec<Tok>> = (0..line_starts.len()).map(|_| Vec::new()).collect();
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
            per_line[li].push(Tok {
                kind: tok.kind.clone(),
                start: tok.span.start,
                end: tok.span.end,
            });
        }
    }

    let lines: Vec<&str> = body.split('\n').collect();
    let mut out = String::with_capacity(body.len() + 64);
    let mut depth: usize = 0;
    let mut paren_depth: usize = 0;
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
            if is_closer(&t.kind) {
                leading_closers += 1;
            } else {
                break;
            }
        }
        let level = depth.saturating_sub(leading_closers);
        let indent = level * INDENT;
        let content_start = line_starts[i] + (raw.len() - raw.trim_start().len());

        let emitted: Vec<String> = if indent + trimmed.chars().count() <= MAX_WIDTH {
            vec![format!("{}{}", " ".repeat(indent), trimmed)]
        } else {
            wrap_line(trimmed, content_start, toks, depth, paren_depth, level)
        };
        for l in &emitted {
            out.push_str(l);
            out.push('\n');
        }

        // 更新层数（行内的开/闭都算上，顺序不影响结果）
        for t in toks {
            if is_opener(&t.kind) {
                depth += 1;
            } else if is_closer(&t.kind) {
                depth = depth.saturating_sub(1);
            }
            if matches!(t.kind, TokenKind::LParen | TokenKind::LBracket) {
                paren_depth += 1;
            } else if matches!(t.kind, TokenKind::RParen | TokenKind::RBracket) {
                paren_depth = paren_depth.saturating_sub(1);
            }
        }
    }

    Ok(format!("{bom}{out}"))
}

/// canonical 折行：只在 `()` / `[]` 内的 `,` 后断行；续行缩进用与整行相同的层级公式
/// （`depth_before - 行首闭括号数`）。没有安全断点 → 原样一行（仍可能 > [`MAX_WIDTH`]）。
///
/// 幂等性：折行后的每一行要么 ≤ [`MAX_WIDTH`]，要么不含任何候选逗号（因此再次 `format`
/// 不会改它）；续行缩进 = 整行公式在同一 token 位置的取值，二次运行计算结果相同。
fn wrap_line(
    content: &str,
    content_start: usize,
    toks: &[Tok],
    depth0: usize,
    paren0: usize,
    level: usize,
) -> Vec<String> {
    let content_end = content_start + content.len();
    let mut depth_before = Vec::with_capacity(toks.len());
    let mut paren_before = Vec::with_capacity(toks.len());
    let mut d = depth0;
    let mut p = paren0;
    for t in toks {
        depth_before.push(d);
        paren_before.push(p);
        if is_opener(&t.kind) {
            d += 1;
        } else if is_closer(&t.kind) {
            d = d.saturating_sub(1);
        }
        if matches!(t.kind, TokenKind::LParen | TokenKind::LBracket) {
            p += 1;
        } else if matches!(t.kind, TokenKind::RParen | TokenKind::RBracket) {
            p = p.saturating_sub(1);
        }
    }

    // 候选断点：(该逗号之后在 content 内的偏移, 之后那一"片"若另起一行时的缩进空格数)
    let mut cands: Vec<(usize, usize)> = Vec::new();
    for (k, t) in toks.iter().enumerate() {
        if !matches!(t.kind, TokenKind::Comma) || paren_before[k] == 0 {
            continue;
        }
        if t.end <= content_start || t.end >= content_end {
            continue;
        }
        let rel = t.end - content_start;
        if content[rel..].trim_start().is_empty() {
            continue;
        }
        let next = k + 1;
        if next >= toks.len() {
            continue;
        }
        let mut lead_closers = 0usize;
        let mut idx = next;
        while idx < toks.len() && is_closer(&toks[idx].kind) {
            lead_closers += 1;
            idx += 1;
        }
        let piece_level = depth_before[next].saturating_sub(lead_closers);
        cands.push((rel, piece_level * INDENT));
    }
    if cands.is_empty() {
        return vec![format!("{}{}", " ".repeat(level * INDENT), content)];
    }

    // 切片：[0, rel0), [rel0, rel1), ..., [rel_last, len)；每片带"另起一行时"的缩进。
    let mut pieces: Vec<(usize, usize, usize)> = Vec::new();
    let mut start = 0usize;
    let mut indent = level * INDENT;
    for (rel, next_indent) in &cands {
        pieces.push((start, *rel, indent));
        start = *rel;
        indent = *next_indent;
    }
    pieces.push((start, content.len(), indent));

    // 贪心装行：能放就同行的保持原空白；放不下就另起一行（片首空白改缩进）。
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut cur_len = 0usize;
    for (pi, (s, e, ind)) in pieces.iter().enumerate() {
        let raw = &content[*s..*e];
        if pi == 0 {
            cur = format!("{}{}", " ".repeat(*ind), raw);
            cur_len = *ind + raw.chars().count();
        } else if cur_len + raw.chars().count() <= MAX_WIDTH {
            cur.push_str(raw);
            cur_len += raw.chars().count();
        } else {
            out.push(cur.clone());
            let piece = raw.trim_start();
            cur = format!("{}{}", " ".repeat(*ind), piece);
            cur_len = *ind + piece.chars().count();
        }
    }
    out.push(cur);
    out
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
