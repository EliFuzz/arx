use serde::Deserialize;

#[derive(Deserialize)]
#[serde(untagged)]
pub(in crate::variant::node) enum NpmOutdatedEntry {
    Package(NpmOutdatedPackage),
    Packages(Vec<NpmOutdatedPackage>),
}

#[derive(Deserialize)]
pub(in crate::variant::node) struct NpmOutdatedPackage {
    pub(in crate::variant::node) latest: String,
}
