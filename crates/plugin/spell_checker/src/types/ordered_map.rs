use crate::types::InsensitiveStr;
use core::ops::RangeInclusive;
use unicase::UniCase;

pub struct OrderedMap<K: 'static, V: 'static> {
    pub keys: &'static [K],
    pub values: &'static [V],
    pub range: RangeInclusive<usize>,
}

impl<V> OrderedMap<InsensitiveStr<'_>, V> {
    #[inline]
    pub(in crate::types) fn find(&self, word: &UniCase<&str>) -> Option<&'static V> {
        if self.range.contains(&word.len()) {
            self.keys.binary_search_by_key(word, |key| key.convert()).map(|i| &self.values[i]).ok()
        } else {
            None
        }
    }
}
