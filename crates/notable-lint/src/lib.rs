use std::fmt;

use notable::Changelog;

pub use lints::DuplicateVersion;
pub use violation::Violation;

mod lints;
mod violation;

#[cfg(test)]
mod tests;

pub trait Lint: Sync {
    fn name(&self) -> &'static str;

    fn check(&self, changelog: &Changelog) -> Vec<Violation>;
}

pub static LINTS: [&dyn Lint; 1] = [&DuplicateVersion];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub lint: &'static str,
    pub violation: Violation,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.violation, self.lint)
    }
}

pub fn check(changelog: &Changelog, lints: &[&dyn Lint]) -> Vec<Diagnostic> {
    let mut diagnostics: Vec<Diagnostic> = lints
        .iter()
        .flat_map(|lint| {
            lint.check(changelog)
                .into_iter()
                .map(|violation| Diagnostic {
                    lint: lint.name(),
                    violation,
                })
        })
        .collect();

    diagnostics.sort_by_key(|diagnostic| diagnostic.violation.line());
    diagnostics
}
