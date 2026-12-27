use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Locale {
    DeDe,
    EnGb,
    EnUs,
    EsEs,
    FrFr,
    HiIn,
    ItIt,
    JaJp,
    KoKr,
    PtBr,
    ZhCn,
}
