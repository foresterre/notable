use super::*;

const DUPLICATE: &str = "# Changelog\n\n## [1.0.0] - 2024-01-01\n\n## [1.0.0] - 2023-01-01\n";

#[test]
fn check_tags_violations() {
    let changelog = notable::parse(DUPLICATE).unwrap();

    assert_eq!(
        check(&changelog, &LINTS, &Config::default()),
        [Diagnostic {
            lint: "duplicate-version",
            violation: Violation::DuplicateVersion {
                version: "1.0.0".to_string(),
                line: 5,
                first: 3,
            },
        }]
    );
}

#[test]
fn empty() {
    let changelog = notable::parse(DUPLICATE).unwrap();

    assert_eq!(check(&changelog, &[], &Config::default()), []);
}
