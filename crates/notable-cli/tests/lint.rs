use std::process::Command;

use assert_fs::TempDir;
use assert_fs::prelude::*;
use yare::parameterized;

const DUPLICATE_VERSION: &str = "# Changelog

## [1.0.0] - 2024-01-01

## [1.0.0] - 2023-01-01
";

const CUSTOM_KIND: &str = "# Changelog

## [1.0.0] - 2024-01-01

### Maintenance

- Update dependencies
";

#[parameterized(
    all_lints = { DUPLICATE_VERSION, &[], false, "found duplicate `1.0.0` at line 5, first at line 3 (duplicate-version)" },
    only = { DUPLICATE_VERSION, &[("NOTABLE_LINT_ONLY", "duplicate-version")], false, "(duplicate-version)" },
    disable = { DUPLICATE_VERSION, &[("NOTABLE_LINT_DISABLE", "duplicate-version")], true, "" },
    unknown_lint = { DUPLICATE_VERSION, &[("NOTABLE_LINT_ONLY", "nope")], false, "invalid value 'nope'" },
    custom_kind = { CUSTOM_KIND, &[], false, "found `Maintenance` at line 5 (unknown-change-kind)" },
    custom_kind_accepted = { CUSTOM_KIND, &[("NOTABLE_LINT_CHANGE_KINDS", "Added,Maintenance")], true, "" },
)]
fn lint_with_env(input: &str, env: &[(&str, &str)], success: bool, stderr: &str) {
    let dir = TempDir::new().unwrap();
    let changelog = dir.child("CHANGELOG.md");
    changelog.write_str(input).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_notable"))
        .arg("lint")
        .arg(changelog.path())
        .env_remove("NOTABLE_LINT_ONLY")
        .env_remove("NOTABLE_LINT_DISABLE")
        .env_remove("NOTABLE_LINT_CHANGE_KINDS")
        .envs(env.iter().copied())
        .output()
        .unwrap();

    let actual = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.success(), success, "{actual}");
    assert!(actual.contains(stderr), "{actual}");
}
