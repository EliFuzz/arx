use std::sync::OnceLock;

use utils_matcher::Database;

const SERIALIZED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/sanitizer.bin"));

static DATABASE: OnceLock<Database> = OnceLock::new();

pub fn database() -> &'static Database {
    DATABASE.get_or_init(|| {
        Database::deserialize(SERIALIZED).expect("failed to deserialize sanitizer rules database")
    })
}
