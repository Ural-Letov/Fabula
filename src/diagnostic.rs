use std::{fmt, sync::Arc};

/// Half-open byte offsets into the original UTF-8 input.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceSpan {
    pub source_id: Arc<str>,
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticKind {
    Syntax,
    Validation,
    Input,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub kind: DiagnosticKind,
    pub span: SourceSpan,
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}: {:?}: {}",
            self.span.source_id, self.line, self.column, self.kind, self.message
        )
    }
}

impl std::error::Error for Diagnostic {}

#[derive(Debug)]
pub(crate) struct Source {
    pub id: Arc<str>,
    pub text: String,
}

impl Source {
    pub fn span(&self, start: usize, end: usize) -> SourceSpan {
        SourceSpan {
            source_id: self.id.clone(),
            start,
            end,
        }
    }

    pub fn position(&self, offset: usize) -> (usize, usize) {
        let prefix = &self.text[..offset];
        let line = 1 + prefix.bytes().filter(|&b| b == b'\n').count();
        let tail = prefix.rsplit('\n').next().unwrap_or_default();
        (line, 1 + tail.chars().count())
    }

    pub fn error(
        &self,
        kind: DiagnosticKind,
        span: SourceSpan,
        message: impl Into<String>,
    ) -> Diagnostic {
        let (line, column) = self.position(span.start);
        Diagnostic {
            kind,
            span,
            line,
            column,
            message: message.into(),
        }
    }
}
