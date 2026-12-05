use notable::ChangeKind;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Violation {
    #[error(
        "expected each version at most once, found duplicate `{version}` at line {line}, first at line {first}"
    )]
    DuplicateVersion {
        version: String,
        line: usize,
        first: usize,
    },
    #[error("expected an accepted change kind, found `{kind}` at line {line}")]
    UnknownChangeKind { kind: ChangeKind, line: usize },
}

impl Violation {
    pub fn line(&self) -> usize {
        match self {
            Violation::DuplicateVersion { line, .. }
            | Violation::UnknownChangeKind { line, .. } => *line,
        }
    }
}
