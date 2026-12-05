use std::fmt;

use notable::Changelog;

pub use config::Config;
pub use lints::{DuplicateVersion, UnknownChangeKind};
pub use violation::Violation;

mod config;
mod lints;
mod violation;

#[cfg(test)]
mod tests;

pub trait Lint: Sync {
    fn name(&self) -> &'static str;

    fn check(&self, changelog: &Changelog, config: &Config) -> Vec<Violation>;
}

pub static LINTS: [&dyn Lint; 2] = [&DuplicateVersion, &UnknownChangeKind];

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

pub fn check(changelog: &Changelog, lints: &[&dyn Lint], config: &Config) -> Vec<Diagnostic> {
    let mut diagnostics: Vec<Diagnostic> = lints
        .iter()
        .flat_map(|lint| {
            lint.check(changelog, config)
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
