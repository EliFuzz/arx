#[derive(serde::Deserialize)]
pub(in crate::variant::node) struct PnpmEntry {
    pub(in crate::variant::node) latest: Option<String>,
}
