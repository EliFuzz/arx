use crate::tokenizer::parser::char_classify::{
    is_base64_digit, is_base64_padding, is_dec_digit, is_dec_digit_with_sep, is_domain_char,
    is_escape, is_hex_digit_with_sep, is_jwt_token, is_localport_char, is_lower_hex_digit,
    is_path_query_fragment, is_scheme_char, is_upper_hex_digit, is_xid_continue,
};
use crate::tokenizer::parser::identifier::NON_TERMINATING_CAP;
use crate::tokenizer::parser::identifier::sep1;
use std::str::from_utf8;
use winnow::Parser;
use winnow::Result;
use winnow::combinator::{alt, opt, peek};
use winnow::error::ParserError;
use winnow::stream::{AsBStr, AsChar, Compare, SliceLen, Stream, StreamIsPartial};
use winnow::token::take_while;

pub(in crate::tokenizer::parser) fn ordinal_literal<'i, T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Compare<char>,
    T: Compare<&'i str>,
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    fn is_sep(c: impl AsChar) -> bool {
        let c = c.as_char();
        ['_'].contains(&c)
    }

    (
        take_while(0.., is_sep),
        take_while(1.., is_dec_digit),
        alt((("st"), ("nd"), ("rd"), ("th"))),
        take_while(0.., is_sep),
    )
        .take()
        .parse_next(input)
}

pub(in crate::tokenizer::parser) fn dec_literal<T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    take_while(1.., is_dec_digit_with_sep).parse_next(input)
}

pub(in crate::tokenizer::parser) fn hex_literal<T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Compare<char>,
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    (
        '0',
        alt(('x', 'X')),
        take_while(1.., is_hex_digit_with_sep),
        take_while(0.., is_xid_continue).verify(|s: &T::Slice| from_utf8(s.as_bstr()).is_ok()),
    )
        .take()
        .parse_next(input)
}

pub(in crate::tokenizer::parser) fn css_color<T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Compare<char>,
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    (
        '#',
        alt((
            (take_while(3..=8, is_lower_hex_digit), peek(sep1)),
            (take_while(3..=8, is_upper_hex_digit), peek(sep1)),
        )),
    )
        .take()
        .parse_next(input)
}

pub(in crate::tokenizer::parser) fn jwt<'i, T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Compare<char>,
    T: Compare<&'i str>,
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    (
        "ey",
        take_while(20.., is_jwt_token),
        ".ey",
        take_while(20.., is_jwt_token),
        '.',
        take_while(20.., is_jwt_token),
    )
        .take()
        .parse_next(input)
}

pub(in crate::tokenizer::parser) fn uuid_literal<T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Compare<char>,
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    alt((
        (
            take_while(8, is_lower_hex_digit),
            '-',
            take_while(4, is_lower_hex_digit),
            '-',
            take_while(4, is_lower_hex_digit),
            '-',
            take_while(4, is_lower_hex_digit),
            '-',
            take_while(12, is_lower_hex_digit),
        ),
        (
            take_while(8, is_upper_hex_digit),
            '-',
            take_while(4, is_upper_hex_digit),
            '-',
            take_while(4, is_upper_hex_digit),
            '-',
            take_while(4, is_upper_hex_digit),
            '-',
            take_while(12, is_upper_hex_digit),
        ),
    ))
    .take()
    .parse_next(input)
}

pub(in crate::tokenizer::parser) fn hash_literal<T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    const IGNORE_HEX_MIN: usize = 32;
    alt((
        take_while(IGNORE_HEX_MIN.., is_lower_hex_digit),
        take_while(IGNORE_HEX_MIN.., is_upper_hex_digit),
    ))
    .parse_next(input)
}

pub(in crate::tokenizer::parser) fn base64_literal<T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    (move |input: &mut T| {
        let start = input.checkpoint();
        let captured = take_while(1.., is_base64_digit).parse_next(input)?;

        const CHUNK: usize = 4;
        let padding_offset = input.offset_from(&start);
        let mut padding_len = CHUNK - padding_offset % CHUNK;
        if padding_len == CHUNK {
            padding_len = 0;
        }

        if captured.slice_len() < 90
            && padding_len == 0
            && captured.as_bstr().iter().all(|c| ![b'/', b'+'].contains(c))
        {
            return {
                let _: () = ParserError::from_input(input);
                Err(())
            };
        }

        take_while(padding_len..=padding_len, is_base64_padding).parse_next(input)?;

        let after_offset = input.offset_from(&start);
        input.reset(&start);
        Ok(input.next_slice(after_offset))
    })
    .parse_next(input)
}

pub(in crate::tokenizer::parser) fn email_literal<T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Compare<char>,
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    (take_while(1..NON_TERMINATING_CAP, is_localport_char), '@', take_while(1.., is_domain_char))
        .take()
        .parse_next(input)
}

pub(in crate::tokenizer::parser) fn url_literal<'i, T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Compare<char>,
    T: Compare<&'i str>,
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    (
        opt((take_while(1..NON_TERMINATING_CAP, is_scheme_char), ("://"))),
        (
            opt((url_userinfo, '@')),
            take_while(1..NON_TERMINATING_CAP, is_domain_char),
            opt((':', take_while(1..NON_TERMINATING_CAP, AsChar::is_dec_digit))),
        ),
        '/',
        take_while(0.., is_path_query_fragment),
    )
        .take()
        .parse_next(input)
}

fn url_userinfo<T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Compare<char>,
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    (
        take_while(1..NON_TERMINATING_CAP, is_localport_char),
        opt((':', take_while(0..NON_TERMINATING_CAP, is_localport_char))),
    )
        .take()
        .parse_next(input)
}

pub(in crate::tokenizer::parser) fn c_escape<T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    (take_while(1..NON_TERMINATING_CAP, is_escape), take_while(0.., is_xid_continue))
        .take()
        .parse_next(input)
}

pub(in crate::tokenizer::parser) fn printf<T>(input: &mut T) -> Result<T::Slice, ()>
where
    T: Compare<char>,
    T: Stream + StreamIsPartial + PartialEq,
    T::Slice: AsBStr + SliceLen + Default,
    T::Token: AsChar + Copy,
{
    ('%', take_while(1.., is_xid_continue)).take().parse_next(input)
}
