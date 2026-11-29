use crate::tokenizer::parser::identifier::next_identifier;
use std::iter::from_fn;
use std::str::from_utf8_unchecked;
use winnow::BStr;

pub(in crate::tokenizer) fn iter_identifiers(mut input: &BStr) -> impl Iterator<Item = &str> {
    from_fn(move || match next_identifier(&mut input) {
        Ok(o) => {
            debug_assert_ne!(o, b"");
            let o = unsafe { from_utf8_unchecked(o) };
            Some(o)
        }
        _ => None,
    })
}
