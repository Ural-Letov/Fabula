use crate::{Diagnostic, DiagnosticKind::Syntax, diagnostic::Source};
use std::collections::VecDeque;

pub(super) struct Token<'a> {
    pub raw: &'a str,
    pub start: usize,
    pub decoded: Option<String>,
}

impl Token<'_> {
    pub fn end(&self) -> usize {
        self.start + self.raw.len()
    }
}

pub(super) fn tokenize(source: &Source) -> Result<VecDeque<Token<'_>>, Diagnostic> {
    let text = source.text.as_str();
    let mut chars = text.char_indices().peekable();
    let mut tokens = VecDeque::new();

    while let Some((start, ch)) = chars.next() {
        let mut decoded = None;
        match ch {
            ' ' | '\t' | '\n' => continue,
            '\r' if chars.next_if(|&(_, c)| c == '\n').is_some() => continue,
            '/' if chars.next_if(|&(_, c)| c == '/').is_some() => {
                for (_, c) in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
                continue;
            }
            '"' => {
                let mut value = String::new();
                loop {
                    let Some((at, c)) = chars.next() else {
                        return Err(source.error(
                            Syntax,
                            source.span(start, text.len()),
                            "unterminated string",
                        ));
                    };
                    match c {
                        '"' => break,
                        '\r' | '\n' => {
                            return Err(source.error(
                                Syntax,
                                source.span(start, at),
                                "unterminated string",
                            ));
                        }
                        '\\' => {
                            let Some((pos, escape)) = chars.next() else {
                                return Err(source.error(
                                    Syntax,
                                    source.span(at, text.len()),
                                    "incomplete escape",
                                ));
                            };
                            value.push(match escape {
                                'n' => '\n',
                                'r' => '\r',
                                't' => '\t',
                                '"' | '\\' => escape,
                                _ => {
                                    return Err(source.error(
                                        Syntax,
                                        source.span(at, pos + escape.len_utf8()),
                                        "unknown string escape",
                                    ));
                                }
                            });
                        }
                        _ => value.push(c),
                    }
                }
                decoded = Some(value);
            }
            '@' | 'A'..='Z' | 'a'..='z' => {
                if ch == '@' && chars.next_if(|&(_, c)| c.is_ascii_alphabetic()).is_none() {
                    return Err(source.error(
                        Syntax,
                        source.span(start, start + 1),
                        "expected a letter after '@'",
                    ));
                }
                while chars
                    .next_if(|&(_, c)| c.is_ascii_alphanumeric() || matches!(c, '_' | '.'))
                    .is_some()
                {}
            }
            '-' | '0'..='9' => {
                if ch == '-' && !chars.peek().is_some_and(|(_, c)| c.is_ascii_digit()) {
                    return Err(source.error(
                        Syntax,
                        source.span(start, start + 1),
                        "expected a digit after '-'",
                    ));
                }
                while chars.next_if(|&(_, c)| c.is_ascii_digit()).is_some() {}
                if let Some(&(at, c)) = chars.peek()
                    && (c.is_ascii_alphabetic() || c == '-')
                {
                    return Err(source.error(
                        Syntax,
                        source.span(at, at + 1),
                        "expected separator after integer",
                    ));
                }
            }
            '=' => {
                chars.next_if(|&(_, c)| c == '=');
            }
            '{' | '}' | ':' | '>' => {}
            _ => {
                return Err(source.error(
                    Syntax,
                    source.span(start, start + ch.len_utf8()),
                    format!("unexpected character {ch:?}"),
                ));
            }
        }
        let end = chars.peek().map_or(text.len(), |&(pos, _)| pos);
        tokens.push_back(Token {
            raw: &text[start..end],
            start,
            decoded,
        });
    }
    tokens.push_back(Token {
        raw: "",
        start: text.len(),
        decoded: None,
    });
    Ok(tokens)
}
