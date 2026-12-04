use std::process::Command;

use assert_fs::TempDir;
use assert_fs::prelude::*;
use yare::parameterized;

const DUPLICATE_VERSION: &str = "# Changelog

## [1.0.0] - 2024-01-01

## [1.0.0] - 2023-01-01
";

#[parameterized(
    all_lints = { &[], false, "found duplicate `1.0.0` at line 5, first at line 3 (duplicate-version)" },
    only = { &[("NOTABLE_LINT_ONLY", "duplicate-version")], false, "(duplicate-version)" },
    disable = { &[("NOTABLE_LINT_DISABLE", "duplicate-version")], true, "" },
    unknown_lint = { &[("NOTABLE_LINT_ONLY", "nope")], false, "invalid value 'nope'" },
)]
fn lint_with_env(env: &[(&str, &str)], success: bool, stderr: &str) {
    let dir = TempDir::new().unwrap();
    let changelog = dir.child("CHANGELOG.md");
    changelog.write_str(DUPLICATE_VERSION).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_notable"))
        .arg("lint")
        .arg(changelog.path())
        .env_remove("NOTABLE_LINT_ONLY")
        .env_remove("NOTABLE_LINT_DISABLE")
        .envs(env.iter().copied())
        .output()
        .unwrap();

    let actual = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.success(), success, "{actual}");
    assert!(actual.contains(stderr), "{actual}");
}
