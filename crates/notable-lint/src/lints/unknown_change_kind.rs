use notable::Changelog;

use crate::{Config, Lint, Violation};

pub struct UnknownChangeKind;

impl Lint for UnknownChangeKind {
    fn name(&self) -> &'static str {
        "unknown-change-kind"
    }

    fn check(&self, changelog: &Changelog, config: &Config) -> Vec<Violation> {
        let unreleased = changelog
            .unreleased
            .iter()
            .flat_map(|unreleased| &unreleased.sections);
        let releases = changelog
            .releases
            .iter()
            .flat_map(|release| &release.sections);

        unreleased
            .chain(releases)
            .filter(|section| section.kind.position_in(&config.kinds).is_none())
            .map(|section| Violation::UnknownChangeKind {
                kind: section.kind.clone(),
                line: section.line,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use notable::ChangeKind;
    use yare::parameterized;

    fn custom(name: &'static str) -> ChangeKind {
        ChangeKind::Custom(name.into())
    }

    #[parameterized(
        standard = {
            "## [1.0.0]\n\n### Added\n\n- a\n\n### Security\n\n- b\n",
            Config::default(),
            &[],
        },
        custom_by_default = {
            "## [1.0.0]\n\n### Added\n\n- a\n\n### Maintenance\n\n- b\n",
            Config::default(),
            &[("Maintenance", 9)],
        },
        custom_accepted = {
            "## [1.0.0]\n\n### Maintenance\n\n- a\n",
            Config { kinds: vec![custom("Maintenance")] },
            &[],
        },
        ignores_case = {
            "## [1.0.0]\n\n### maintenance\n\n- a\n",
            Config { kinds: vec![custom("Maintenance")] },
            &[],
        },
        standard_not_accepted = {
            "## [1.0.0]\n\n### Added\n\n- a\n",
            Config { kinds: vec![custom("Maintenance")] },
            &[("Added", 5)],
        },
        unreleased = {
            "## [Unreleased]\n\n### Maintenance\n\n- a\n\n## [1.0.0]\n\n### Docs\n\n- b\n",
            Config::default(),
            &[("Maintenance", 5), ("Docs", 11)],
        },
    )]
    fn unknown_change_kind(release: &str, config: Config, expected: &[(&str, usize)]) {
        let changelog = notable::parse(&format!("# Changelog\n\n{release}")).unwrap();

        let expected: Vec<_> = expected
            .iter()
            .map(|&(kind, line)| Violation::UnknownChangeKind {
                kind: kind.parse().unwrap(),
                line,
            })
            .collect();
        assert_eq!(UnknownChangeKind.check(&changelog, &config), expected);
    }
}
