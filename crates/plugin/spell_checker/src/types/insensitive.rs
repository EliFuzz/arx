use core::cmp::Ordering;
use core::fmt::{Debug, Display, Formatter, Result};
use core::hash::{Hash, Hasher};
use unicase::UniCase;

#[derive(Copy, Clone)]
pub struct InsensitiveStr<'s>(pub &'s str);

impl<'s> InsensitiveStr<'s> {
    #[inline]
    pub(in crate::types) fn convert(&self) -> UniCase<&'s str> {
        UniCase::unicode(self.0)
    }
}

impl PartialEq for InsensitiveStr<'_> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        UniCase::unicode(self.0) == UniCase::unicode(other.0)
    }
}

impl Eq for InsensitiveStr<'_> {}

impl PartialOrd for InsensitiveStr<'_> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for InsensitiveStr<'_> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.convert().cmp(&other.convert())
    }
}

impl Hash for InsensitiveStr<'_> {
    #[inline]
    fn hash<H: Hasher>(&self, hasher: &mut H) {
        UniCase::unicode(self.0).hash(hasher);
    }
}

impl Debug for InsensitiveStr<'_> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        Debug::fmt(self.0, f)
    }
}

impl Display for InsensitiveStr<'_> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        Display::fmt(self.0, f)
    }
}
