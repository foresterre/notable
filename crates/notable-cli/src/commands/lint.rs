use std::io::{self, Write};
use std::path::PathBuf;

use clap::Args;
use clap::builder::PossibleValuesParser;
use notable::ChangeKind;
use notable_lint::{Config, LINTS};

use super::{Command, read_changelog};
use crate::error::Error;

#[derive(Debug, Args)]
pub struct LintOpts {
    #[arg(default_value = "CHANGELOG.md", help = "The changelog to lint")]
    pub path: PathBuf,

    #[arg(
        long,
        env = "NOTABLE_LINT_ONLY",
        value_name = "LINTS",
        value_delimiter = ',',
        value_parser = PossibleValuesParser::new(LINTS.map(|lint| lint.name())),
        conflicts_with = "disable",
        help = "Only run these lints"
    )]
    pub only: Vec<String>,

    #[arg(
        long,
        env = "NOTABLE_LINT_DISABLE",
        value_name = "LINTS",
        value_delimiter = ',',
        value_parser = PossibleValuesParser::new(LINTS.map(|lint| lint.name())),
        help = "Don't run these lints"
    )]
    pub disable: Vec<String>,

    #[arg(
        long,
        env = "NOTABLE_LINT_CHANGE_KINDS",
        value_name = "KINDS",
        value_delimiter = ',',
        default_values_t = ChangeKind::KEEP_A_CHANGELOG,
        help = "The accepted change kinds"
    )]
    pub change_kinds: Vec<ChangeKind>,
}

impl LintOpts {
    fn selects(&self, name: &str) -> bool {
        let listed = |names: &[String]| names.iter().any(|listed| listed == name);

        (self.only.is_empty() || listed(&self.only)) && !listed(&self.disable)
    }
}

pub struct Lint;

impl Command for Lint {
    type Opts = LintOpts;

    fn run(&self, opts: Self::Opts) -> Result<(), Error> {
        let input = read_changelog(&opts.path)?;
        let changelog = notable::parse(&input)
            .map_err(|source| Error::invalid_changelog(&opts.path, source))?;

        let lints: Vec<_> = LINTS
            .into_iter()
            .filter(|lint| opts.selects(lint.name()))
            .collect();
        let diagnostics = notable_lint::check(
            &changelog,
            &lints,
            &Config {
                kinds: opts.change_kinds,
            },
        );

        if !diagnostics.is_empty() {
            return Err(Error::Lints {
                path: opts.path,
                diagnostics,
            });
        }

        writeln!(
            io::stdout().lock(),
            "`{}` is a valid changelog",
            opts.path.display()
        )
        .map_err(Error::Stdout)
    }
}
