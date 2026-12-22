use std::ops::Range;

use thiserror::Error;

/// Why a source is not a Simplicity program, and where.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("{kind}")]
pub(crate) struct ParseError {
    pub(crate) kind: ParseErrorKind,
    pub(crate) span: Range<usize>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub(crate) enum ParseErrorKind {
    #[error("unexpected character `{0}`")]
    BadCharacter(String),
    #[error("expected {expected}, found `{found}`")]
    WrongToken { expected: &'static str, found: String },
    #[error("expected {expected}, found the end of the file")]
    EndOfFile { expected: &'static str },
}
