//! Stable, bounded refusal words for scene input.
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    NotMine,
    Malformed,
    TooLarge,
    TooComplex,
    OutOfMemory,
    InvalidNumber,
    InvalidReference,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportError {
    pub kind: ErrorKind,
    pub class: &'static str,
    pub words: String,
}
impl ImportError {
    pub(crate) fn new(kind: ErrorKind, class: &'static str, words: &str) -> Self {
        Self { kind, class, words: words.to_owned() }
    }
    pub(crate) fn malformed() -> Self {
        Self::new(ErrorKind::Malformed, "scenejson_malformed", "the scene JSON is damaged or has conflicting fields")
    }
    pub(crate) fn limit() -> Self {
        Self::new(ErrorKind::TooComplex, "scenejson_too_complex", "the scene exceeds its parsing or work limit")
    }
}
impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.class, self.words)
    }
}
impl std::error::Error for ImportError {}
