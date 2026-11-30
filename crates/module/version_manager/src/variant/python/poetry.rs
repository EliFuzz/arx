#[derive(serde::Deserialize)]
pub(in crate::variant::python) struct PoetryEntry {
    pub(in crate::variant::python) name: String,
    pub(in crate::variant::python) version: String,
    pub(in crate::variant::python) latest_version: String,
}
