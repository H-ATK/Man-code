//! 源文件与「字节偏移 → 行列」换算。

/// 一个源文件：名字 + 全文 + 行首偏移表。
#[derive(Clone, Debug)]
pub struct SourceFile {
    pub name: String,
    pub text: String,
    /// 每一行的起始字节偏移，`line_starts[0] == 0`。
    line_starts: Vec<u32>,
}

impl SourceFile {
    pub fn new(name: impl Into<String>, text: impl Into<String>) -> Self {
        let text = text.into();
        let mut line_starts = vec![0u32];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push((i + 1) as u32);
            }
        }
        Self {
            name: name.into(),
            text,
            line_starts,
        }
    }

    /// 行数（至少 1）。
    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    /// 字节偏移 → `(行, 列)`，两者都从 **1** 开始，列按 **字符**（不是字节）计数。
    ///
    /// 超出文件末尾的偏移会被夹到末尾；偏移落在多字节字符中间时，按该字符起点计列
    /// （词法器只会产出字符边界上的偏移，这里只是防御）。
    pub fn line_col(&self, offset: u32) -> (u32, u32) {
        let offset = offset.min(self.text.len() as u32) as usize;
        let line_idx = match self.line_starts.binary_search(&(offset as u32)) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        let line_start = self.line_starts[line_idx] as usize;

        let mut col: u32 = 1;
        for (i, _) in self.text[line_start..].char_indices() {
            if line_start + i >= offset {
                break;
            }
            col += 1;
        }
        (line_idx as u32 + 1, col)
    }

    /// 某一行的起始字节偏移（行号从 1 开始）。
    pub fn line_start_offset(&self, line: u32) -> Option<u32> {
        self.line_starts
            .get((line as usize).saturating_sub(1))
            .copied()
    }

    /// 取某一行（从 1 开始）的文本，不含行尾的 `\r\n` / `\n`。
    pub fn line_text(&self, line: u32) -> &str {
        let idx = (line as usize).saturating_sub(1);
        let Some(&start) = self.line_starts.get(idx) else {
            return "";
        };
        let start = start as usize;
        let end = match self.line_starts.get(idx + 1) {
            Some(&next) => next as usize,
            None => self.text.len(),
        };
        self.text[start..end].trim_end_matches(['\r', '\n'])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_col_is_one_based() {
        let f = SourceFile::new("t.man", "print 1\nprint 2\n");
        assert_eq!(f.line_col(0), (1, 1));
        assert_eq!(f.line_col(6), (1, 7));
        // 换行符之后是第 2 行第 1 列
        assert_eq!(f.line_col(8), (2, 1));
        assert_eq!(f.line_count(), 3);
    }

    #[test]
    fn line_col_counts_chars_not_bytes() {
        // “中文” 占 6 个字节，但只算 2 个字符
        let f = SourceFile::new("t.man", "\"中文\" x");
        assert_eq!(f.line_col(4), (1, 3)); // 引号 + 中
        assert_eq!(f.line_col(7), (1, 4)); // 引号 + 中 + 文
        assert_eq!(f.line_col(8), (1, 5)); // 再加右引号
    }

    #[test]
    fn line_text_strips_newline() {
        let f = SourceFile::new("t.man", "a\r\nbb\nccc");
        assert_eq!(f.line_text(1), "a");
        assert_eq!(f.line_text(2), "bb");
        assert_eq!(f.line_text(3), "ccc");
    }
}
