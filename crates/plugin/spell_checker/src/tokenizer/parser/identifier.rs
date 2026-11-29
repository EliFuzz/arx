use crate::tokenizer::parser::char_classify::{is_ignore_char, is_xid_continue};
use crate::tokenizer::parser::literals::{
    base64_literal, c_escape, css_color, dec_literal, email_literal, hash_literal, hex_literal,
    jwt, ordinal_literal, printf, url_literal, uuid_literal,
};
use std::str::from_utf8;
use winnow::Parser;
use winnow::Result;
use winnow::combinator::{alt, eof, peek, repeat, terminated};
use winnow::error::ParserError;
use winnow::stream::{AsBStr, AsChar, Compare, SliceLen, Stream, StreamIsPartial};
use winnow::token::{one_of, take_while};

pub(in crate::tokenizer::parser) const NON_TERMINATING_CAP: usize = 1024;

pub(in crate::tokenizer) fn next_identifier<'i, T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Compare<&'i str>,
    T: Compare<char>,
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    preceded(ignore, identifier).parse_next(input)
}

fn identifier<T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    take_while(1.., is_xid_continue)
        .verify(|s: &T::Slice| from_utf8(s.as_bstr()).is_ok())
        .parse_next(input)
}

fn ignore<'i, T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Compare<&'i str>,
    T: Compare<char>,
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    take_many0(alt((
        terminated(uuid_literal, sep1),
        terminated(email_literal, sep1),
        terminated(url_literal, sep1),
        terminated(jwt, sep1),
        terminated(base64_literal, sep1),
        alt((
            terminated(hash_literal, sep1),
            terminated(ordinal_literal, sep1),
            terminated(hex_literal, sep1),
            terminated(dec_literal, sep1),
            terminated(css_color, sep1),
            terminated(c_escape, sep1),
            terminated(printf, sep1),
        )),
        other,
    )))
    .parse_next(input)
}

pub(in crate::tokenizer::parser) fn sep1<T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    alt((
        take_while(1.., is_ignore_char),
        peek(one_of(|c| !is_xid_continue(c))).take(),
        eof.map(|_| T::Slice::default()),
    ))
    .parse_next(input)
}

fn other<T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    (one_of(|c| !is_xid_continue(c)), take_while(0.., is_ignore_char)).take().parse_next(input)
}

fn take_many0<I, E, F>(mut f: F) -> impl Parser<I, I::Slice, E>
where
    I: Stream,
    F: Parser<I, I::Slice, E>,
    E: ParserError<I>,
{
    move |i: &mut I| repeat(0.., f.by_ref()).map(|()| ()).take().parse_next(i)
}

use winnow::combinator::preceded;
