use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Locale {
    EnGb,
    EnUs,
    EsEs,
    FrFr,
    HiIn,
}
