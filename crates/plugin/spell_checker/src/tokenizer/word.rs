use crate::tokenizer::case::Case;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Word<'t> {
    token: &'t str,
    case: Case,
    pub(in crate::tokenizer) offset: usize,
}

impl<'t> Word<'t> {
    #[inline]
    pub(in crate::tokenizer) fn new_unchecked(token: &'t str, case: Case, offset: usize) -> Self {
        Self { token, case, offset }
    }

    #[inline]
    pub fn token(&self) -> &'t str {
        self.token
    }

    #[inline]
    pub fn case(&self) -> Case {
        self.case
    }
}
