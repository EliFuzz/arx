use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub(in crate::variant::node) enum YarnOutdatedRecord {
    Table {
        data: YarnOutdatedTable,
    },
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
pub(in crate::variant::node) struct YarnOutdatedTable {
    pub(in crate::variant::node) body: Vec<YarnOutdatedEntry>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub(in crate::variant::node) enum YarnOutdatedEntry {
    Workspace([String; 7]),
    Package([String; 6]),
}

impl YarnOutdatedEntry {
    pub(in crate::variant::node) fn into_message(self) -> Option<String> {
        match self {
            Self::Workspace([name, current, _, latest, _, _, _])
            | Self::Package([name, current, _, latest, _, _]) => {
                (current != latest).then(|| format!("{name}@{latest}"))
            }
        }
    }
}
