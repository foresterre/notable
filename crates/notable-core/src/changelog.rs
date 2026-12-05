use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use crate::{Date, EmptyChangeKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changelog {
    pub title: String,
    pub description: String,
    pub unreleased: Option<Unreleased>,
    pub releases: Vec<Release>,
}

impl Changelog {
    /// Re-orders the order of each change kind section, for all versions (incl. Unreleased)
    pub fn reorder_sections(&mut self, order: &[ChangeKind]) {
        let unreleased = self
            .unreleased
            .iter_mut()
            .map(|unreleased| &mut unreleased.sections);
        let releases = self
            .releases
            .iter_mut()
            .map(|release| &mut release.sections);

        for sections in unreleased.chain(releases) {
            sections.sort_by_key(|section| section.kind.position_in(order).unwrap_or(order.len()));
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreleased {
    pub link: Option<String>,
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub line: usize,
    pub date: Option<Date>,
    pub yanked: bool,
    pub link: Option<String>,
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub kind: ChangeKind,
    pub line: usize,
    pub entries: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ChangeKind {
    Added,
    Changed,
    Deprecated,
    Removed,
    Fixed,
    Security,
    Custom(Cow<'static, str>),
}

impl ChangeKind {
    pub const KEEP_A_CHANGELOG: [ChangeKind; 6] = [
        ChangeKind::Added,
        ChangeKind::Changed,
        ChangeKind::Deprecated,
        ChangeKind::Removed,
        ChangeKind::Fixed,
        ChangeKind::Security,
    ];

    pub fn as_str(&self) -> &str {
        match self {
            ChangeKind::Added => "Added",
            ChangeKind::Changed => "Changed",
            ChangeKind::Deprecated => "Deprecated",
            ChangeKind::Removed => "Removed",
            ChangeKind::Fixed => "Fixed",
            ChangeKind::Security => "Security",
            ChangeKind::Custom(name) => name,
        }
    }

    pub fn position_in(&self, order: &[ChangeKind]) -> Option<usize> {
        order
            .iter()
            .position(|kind| kind.as_str().eq_ignore_ascii_case(self.as_str()))
    }
}

impl fmt::Display for ChangeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ChangeKind {
    type Err = EmptyChangeKind;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let name = s.trim();
        if name.is_empty() {
            return Err(EmptyChangeKind);
        }

        let kind = ChangeKind::KEEP_A_CHANGELOG
            .into_iter()
            .find(|kind| kind.as_str().eq_ignore_ascii_case(name))
            .unwrap_or_else(|| ChangeKind::Custom(Cow::Owned(name.to_string())));

        Ok(kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yare::parameterized;

    #[parameterized(
        added = { ChangeKind::Added },
        changed = { ChangeKind::Changed },
        deprecated = { ChangeKind::Deprecated },
        removed = { ChangeKind::Removed },
        fixed = { ChangeKind::Fixed },
        security = { ChangeKind::Security },
        custom = { ChangeKind::Custom(Cow::Borrowed("Performance")) },
    )]
    fn change_kind_round_trips(kind: ChangeKind) {
        assert_eq!(kind.to_string().parse::<ChangeKind>(), Ok(kind));
    }

    #[parameterized(
        lowercase_with_whitespace = { " security ", ChangeKind::Security },
        uppercase = { "FIXED", ChangeKind::Fixed },
        mixed_case = { "dEpReCaTeD", ChangeKind::Deprecated },
    )]
    fn change_kind_ignores_case_and_whitespace(input: &str, expected: ChangeKind) {
        assert_eq!(input.parse::<ChangeKind>(), Ok(expected));
    }

    #[test]
    fn custom_change_kind() {
        let kind = " Performance ".parse::<ChangeKind>().unwrap();

        assert_eq!(kind, ChangeKind::Custom(Cow::Borrowed("Performance")));
        assert_eq!(kind.as_str(), "Performance");
        assert_eq!(kind.to_string(), "Performance");
    }

    #[parameterized(
        empty = { "" },
        whitespace = { "  " },
    )]
    fn empty_change_kind(input: &str) {
        assert_eq!(input.parse::<ChangeKind>(), Err(EmptyChangeKind));
    }
}
