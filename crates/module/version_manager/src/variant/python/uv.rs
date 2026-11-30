#[derive(serde::Deserialize)]
pub(in crate::variant::python) struct UvEntry {
    pub(in crate::variant::python) name: String,
    pub(in crate::variant::python) latest_version: String,
}
