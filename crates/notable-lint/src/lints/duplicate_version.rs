use std::collections::HashMap;

use notable::Changelog;

use crate::{Config, Lint, Violation};

pub struct DuplicateVersion;

impl Lint for DuplicateVersion {
    fn name(&self) -> &'static str {
        "duplicate-version"
    }

    fn check(&self, changelog: &Changelog, _config: &Config) -> Vec<Violation> {
        let mut first_lines = HashMap::new();

        changelog
            .releases
            .iter()
            .filter_map(|release| {
                let first = *first_lines
                    .entry(release.version.as_str())
                    .or_insert(release.line);

                (first != release.line).then(|| Violation::DuplicateVersion {
                    version: release.version.clone(),
                    line: release.line,
                    first,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(input: &str) -> Vec<Violation> {
        DuplicateVersion.check(&notable::parse(input).unwrap(), &Config::default())
    }

    #[test]
    fn duplicate_version() {
        let input = "# Changelog\n\n## [2.0.0] - 2024-02-01\n\n## [1.0.0] - 2024-01-01\n\n## [2.0.0] - 2023-01-01\n";

        assert_eq!(
            check(input),
            [Violation::DuplicateVersion {
                version: "2.0.0".to_string(),
                line: 7,
                first: 3,
            }]
        );
    }

    #[test]
    fn no_duplicates() {
        let input = "# Changelog\n\n## [Unreleased]\n\n## [1.0.0] - 2024-01-01\n\n## [v1.0.0] - 2023-01-01\n";

        assert_eq!(check(input), []);
    }
}
