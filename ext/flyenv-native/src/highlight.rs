use nsh_base::editor::{
    EditorHighlighter, EditorLanguage, EditorText, EditorTextEdit, EditorToken, EditorTokens,
    register_highlighter, register_language,
};
use std::{
    ops::Range,
    time::{Duration, Instant},
};

static NGINX: EditorLanguage = EditorLanguage::new("nginx").line_comment("#").tab_size(4);

static LOG_INI: EditorLanguage = EditorLanguage::new("flyenv-log-ini");
type Spans = Vec<(Range<usize>, EditorToken)>;

pub fn register() {
    register_language(&NGINX);
    register_language(&LOG_INI);
    register_highlighter("nginx", || {
        Box::new(Highlighter {
            next: 0,
            tokens: tokenize,
        })
    });
    register_highlighter("flyenv-log-ini", || {
        Box::new(Highlighter {
            next: 0,
            tokens: log_tokens,
        })
    });
}

struct Highlighter {
    next: usize,
    tokens: fn(&str) -> Spans,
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
            out.line(
                self.next,
                (self.tokens)(line.trim_end_matches(['\n', '\r'])),
            );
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

// FlyEnv logs use Monaco's INI rules: digits and quoted text are tokens even when
// they occur in prose; a comment delimiter only starts a comment at line start.
fn log_tokens(line: &str) -> Spans {
    let bytes = line.as_bytes();
    let mut spans = Vec::new();
    let trimmed = line.trim_start();
    if trimmed.starts_with(['#', ';']) {
        spans.push((0..line.len(), EditorToken::Comment));
        return spans;
    }
    let mut i = 0;
    if line.starts_with('[')
        && let Some(end) = line.find(']')
    {
        i = end + 1;
        spans.push((0..i, EditorToken::Built));
    } else {
        let key = bytes
            .iter()
            .take_while(|c| c.is_ascii_alphanumeric() || **c == b'_')
            .count();
        if key > 0 && line[key..].trim_start().starts_with('=') {
            i = key;
            spans.push((0..i, EditorToken::Attr));
        }
    }
    while i < bytes.len() {
        let start = i;
        let byte = bytes[i];
        i += 1;
        if byte.is_ascii_digit() {
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            spans.push((start..i, EditorToken::Number));
        } else if byte == b'"' || byte == b'\'' {
            while i < bytes.len() {
                let current = bytes[i];
                i += 1;
                if current == byte {
                    break;
                }
                if current == b'\\' && i < bytes.len() {
                    i += 1
                }
            }
            spans.push((start..i, EditorToken::String));
        }
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn log_numbers_and_strings_keep_the_surrounding_message_unstyled() {
        let line = r#"2026 [warn] 123#0: the "中文" setting uses 10"#;
        let spans: Vec<_> = log_tokens(line)
            .into_iter()
            .map(|(r, _)| &line[r])
            .collect();
        assert_eq!(spans, ["2026", "123", "0", "\"中文\"", "10"]);
        assert_eq!(log_tokens("  # 注释").len(), 1);
    }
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
