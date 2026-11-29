use crate::tokenizer::case::Case;
use crate::tokenizer::split_ident::SplitIdent;
use crate::tokenizer::word::Word;
use itertools::Either;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identifier<'t> {
    token: &'t str,
    case: Case,
    offset: usize,
}

impl<'t> Identifier<'t> {
    #[inline]
    pub(in crate::tokenizer) fn new_unchecked(token: &'t str, case: Case, offset: usize) -> Self {
        Self { token, case, offset }
    }

    #[inline]
    pub fn token(&self) -> &'t str {
        self.token
    }

    #[inline]
    pub(in crate::tokenizer) fn offset(&self) -> usize {
        self.offset
    }

    #[inline]
    pub(in crate::tokenizer) fn split(&self) -> impl Iterator<Item = Word<'t>> + use<'t> {
        match self.case {
            Case::None => Either::Left(SplitIdent::new(self.token, self.offset)),
            _ => Either::Right(
                Some(Word::new_unchecked(self.token, self.case, self.offset)).into_iter(),
            ),
        }
    }
}
