use crate::tokenizer::parser::identifier::next_identifier;
use std::iter::from_fn;

pub(in crate::tokenizer) fn iter_identifiers(mut input: &str) -> impl Iterator<Item = &str> {
    from_fn(move || match next_identifier(&mut input) {
        Ok(o) => {
            debug_assert_ne!(o, "");
            Some(o)
        }
        _ => None,
    })
}
