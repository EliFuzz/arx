use crate::tokenizer::{Identifier, Word};
use itertools::Either;
use serde::Serialize;
use std::borrow::Cow;

pub trait Dictionary: Send + Sync {
    fn correct_ident<'s>(&'s self, ident: Identifier<'_>) -> Option<Status<'s>>;
    fn correct_word<'s>(&'s self, word: Word<'_>) -> Option<Status<'s>>;
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
#[serde(untagged)]
pub enum Status<'c> {
    Valid,
    Corrections(Vec<Cow<'c, str>>),
}

impl<'c> Status<'c> {
    #[inline]
    pub fn corrections_mut(&mut self) -> impl Iterator<Item = &mut Cow<'c, str>> {
        match self {
            Status::Corrections(corrections) => Either::Left(corrections.iter_mut()),
            _ => Either::Right([].iter_mut()),
        }
    }
}
