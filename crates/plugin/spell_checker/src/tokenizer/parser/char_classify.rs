use unicode_ident::is_xid_continue as unicode_is_xid_continue;
use winnow::stream::AsChar;

#[inline]
pub(in crate::tokenizer::parser) fn is_dec_digit(i: impl AsChar + Copy) -> bool {
    i.is_dec_digit()
}

#[inline]
pub(in crate::tokenizer::parser) fn is_dec_digit_with_sep(i: impl AsChar + Copy) -> bool {
    i.is_dec_digit() || is_digit_sep(i.as_char())
}

#[inline]
pub(in crate::tokenizer::parser) fn is_hex_digit_with_sep(i: impl AsChar + Copy) -> bool {
    i.is_hex_digit() || is_digit_sep(i.as_char())
}

#[inline]
pub(in crate::tokenizer::parser) fn is_lower_hex_digit(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    ('a'..='f').contains(&c) || c.is_ascii_digit()
}

#[inline]
pub(in crate::tokenizer::parser) fn is_upper_hex_digit(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    ('A'..='F').contains(&c) || c.is_ascii_digit()
}

#[inline]
pub(in crate::tokenizer::parser) fn is_base64_digit(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    c.is_ascii_lowercase() || c.is_ascii_uppercase() || c.is_ascii_digit() || c == '+' || c == '/'
}

#[inline]
pub(in crate::tokenizer::parser) fn is_base64_padding(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    c == '='
}

#[inline]
pub(in crate::tokenizer::parser) fn is_localport_char(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    c.is_ascii_lowercase()
        || c.is_ascii_uppercase()
        || c.is_ascii_digit()
        || "!#$%&'*+-/=?^_`{|}~().".find(c).is_some()
}

#[inline]
pub(in crate::tokenizer::parser) fn is_domain_char(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    c.is_ascii_lowercase()
        || c.is_ascii_uppercase()
        || c.is_ascii_digit()
        || "-().".find(c).is_some()
}

#[inline]
pub(in crate::tokenizer::parser) fn is_path_query_fragment(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    is_pchar(c) || "/?#".find(c).is_some()
}

#[inline]
fn is_pchar(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    is_uri_unreserved(c) || is_uri_sub_delims(c) || "%:@".find(c).is_some()
}

#[inline]
fn is_uri_unreserved(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    c.is_ascii_lowercase()
        || c.is_ascii_uppercase()
        || c.is_ascii_digit()
        || "-._~".find(c).is_some()
}

#[inline]
fn is_uri_sub_delims(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    "!$&'()*+,;=".find(c).is_some()
}

#[inline]
pub(in crate::tokenizer::parser) fn is_scheme_char(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    c.is_ascii_lowercase() || c.is_ascii_digit() || "+.-".find(c).is_some()
}

#[inline]
pub(in crate::tokenizer::parser) fn is_ignore_char(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    !unicode_is_xid_continue(c) && c != '\\' && c != '%' && c != '#'
}

#[inline]
pub(in crate::tokenizer::parser) fn is_xid_continue(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    unicode_is_xid_continue(c)
}

#[inline]
pub(in crate::tokenizer::parser) fn is_escape(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    c == '\\'
}

#[inline]
pub(in crate::tokenizer::parser) fn is_jwt_token(i: impl AsChar + Copy) -> bool {
    let c = i.as_char();
    c.is_ascii_lowercase() || c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' || c == '-'
}

#[inline]
fn is_digit_sep(chr: char) -> bool {
    chr == '_' || chr == '\''
}
