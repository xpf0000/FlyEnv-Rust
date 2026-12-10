use nsh_base::editor::{
    EditorHighlighter, EditorLanguage, EditorText, EditorTextEdit, EditorToken, EditorTokens,
    register_highlighter, register_language,
};
use std::{
    ops::Range,
    time::{Duration, Instant},
};

static NGINX: EditorLanguage = EditorLanguage::new("nginx").line_comment("#").tab_size(4);

pub fn register() {
    register_language(&NGINX);
    register_highlighter("nginx", || Box::<Highlighter>::default());
}

#[derive(Default)]
struct Highlighter {
    next: usize,
}

impl EditorHighlighter for Highlighter {
    fn edited(&mut self, edit: &EditorTextEdit) {
        self.next = self.next.min(edit.first_line);
    }
    fn frontier(&self) -> usize {
        self.next
    }

    fn highlight(
        &mut self,
        text: &EditorText,
        last: usize,
        budget: Duration,
        out: &mut EditorTokens,
    ) -> bool {
        let started = Instant::now();
        let end = last.saturating_add(1).min(text.rope().len_lines());
        while self.next < end {
            let line = text.rope().line(self.next).to_string();
            out.line(self.next, tokenize(line.trim_end_matches(['\n', '\r'])));
            self.next += 1;
            if started.elapsed() >= budget {
                break;
            }
        }
        self.next >= end
    }
}

// Byte offsets are consumed by NSH. Delimiters are ASCII, so every emitted boundary is UTF-8 aligned.
fn tokenize(line: &str) -> Vec<(Range<usize>, EditorToken)> {
    let bytes = line.as_bytes();
    let mut spans = Vec::new();
    let mut i = 0;
    let mut directive = true;
    while i < bytes.len() {
        let start = i;
        match bytes[i] {
            b'#' => {
                spans.push((i..bytes.len(), EditorToken::Comment));
                break;
            }
            b';' | b'{' | b'}' => {
                directive = true;
                i += 1;
            }
            ch if ch.is_ascii_whitespace() => i += 1,
            q @ (b'\'' | b'"') => {
                i += 1;
                while i < bytes.len() {
                    let b = bytes[i];
                    i += 1;
                    if b == q {
                        break;
                    }
                    if b == b'\\' && i < bytes.len() {
                        i += 1;
                    }
                }
                spans.push((start..i, EditorToken::String));
                directive = false;
            }
            _ => {
                while i < bytes.len()
                    && !bytes[i].is_ascii_whitespace()
                    && !b";{}#'\"".contains(&bytes[i])
                {
                    i += 1;
                }
                let token = if directive {
                    Some(EditorToken::Keyword)
                } else if bytes[start] == b'$' {
                    Some(EditorToken::Attr)
                } else if bytes[start].is_ascii_digit() {
                    Some(EditorToken::Number)
                } else {
                    None
                };
                if let Some(token) = token {
                    spans.push((start..i, token));
                }
                directive = false;
            }
        }
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spans_preserve_unicode_and_quoted_comment_delimiters() {
        let source = r#"set $path "中文#目录"; # 注释"#;
        let parts: Vec<_> = tokenize(source)
            .into_iter()
            .map(|(r, _)| &source[r])
            .collect();
        assert_eq!(parts, ["set", "$path", "\"中文#目录\"", "# 注释"]);
    }
}
