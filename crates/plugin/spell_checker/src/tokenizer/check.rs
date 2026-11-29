use crate::tokenizer::{Dictionary, Identifier, Status, Tokenizer, Word};
use itertools::Either;
use std::borrow::Cow;

pub fn check_bytes<'b, 's: 'b>(
    buffer: &'b [u8],
    tokenizer: &'s Tokenizer,
    dictionary: &'s dyn Dictionary,
) -> impl Iterator<Item = Typo<'b>> {
    tokenizer.parse_bytes(buffer, None).flat_map(move |ident| process_ident(ident, dictionary))
}

fn process_ident<'i, 's: 'i>(
    ident: Identifier<'i>,
    dictionary: &'s dyn Dictionary,
) -> impl Iterator<Item = Typo<'i>> {
    match dictionary.correct_ident(ident) {
        Some(Status::Valid) => Either::Left(None.into_iter()),
        Some(corrections) => {
            let typo = Typo { typo: ident.token().into(), offset: ident.offset(), corrections };
            Either::Left(Some(typo).into_iter())
        }
        None => Either::Right(ident.split().filter_map(move |word| process_word(word, dictionary))),
    }
}

fn process_word<'w, 's: 'w>(word: Word<'w>, dictionary: &'s dyn Dictionary) -> Option<Typo<'w>> {
    match dictionary.correct_word(word) {
        Some(Status::Valid) => None,
        Some(corrections) => {
            let typo = Typo { typo: word.token().into(), offset: word.offset, corrections };
            Some(typo)
        }
        None => None,
    }
}

#[derive(Clone, Debug)]
pub struct Typo<'m> {
    pub typo: Cow<'m, str>,
    pub offset: usize,
    pub corrections: Status<'m>,
}
