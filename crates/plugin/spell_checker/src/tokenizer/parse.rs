use crate::tokenizer::case::Case;
use crate::tokenizer::identifier::Identifier;
use crate::tokenizer::parser::ascii_parser::iter_identifiers;
use crate::tokenizer::unicode_parser::iter_identifiers as unicode_iter_identifiers;
use crate::tokenizer::utf8_chunks::Utf8Chunks;
use bstr::ByteSlice;
use itertools::Either;
use winnow::BStr;

#[derive(Debug, Clone)]
pub struct Tokenizer;

impl Tokenizer {
    pub(in crate::tokenizer) fn parse_bytes<'c>(
        &'c self,
        content: &'c [u8],
        unicode: Option<bool>,
    ) -> impl Iterator<Item = Identifier<'c>> {
        let iter = if unicode.unwrap_or(true) && !ByteSlice::is_ascii(content) {
            let iter = Utf8Chunks::new(content).flat_map(unicode_iter_identifiers);
            Either::Left(iter)
        } else {
            Either::Right(iter_identifiers(BStr::new(content)))
        };
        iter.map(move |identifier| {
            let case = Case::None;
            let offset = identifier.as_ptr() as usize - content.as_ptr() as usize;
            Identifier::new_unchecked(identifier, case, offset)
        })
    }
}
