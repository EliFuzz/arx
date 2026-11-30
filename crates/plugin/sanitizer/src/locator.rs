use std::sync::OnceLock;

use utils_matcher::vectorscan::runtime::Locator;

use crate::metadata::PATTERNS;

static LOCATOR: OnceLock<Locator> = OnceLock::new();

pub fn locator() -> &'static Locator {
    LOCATOR.get_or_init(|| Locator::new(&PATTERNS))
}
