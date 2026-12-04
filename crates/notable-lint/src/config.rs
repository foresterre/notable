use notable::ChangeKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub kinds: Vec<ChangeKind>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            kinds: ChangeKind::KEEP_A_CHANGELOG.to_vec(),
        }
    }
}
