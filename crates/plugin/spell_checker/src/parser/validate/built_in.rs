use crate::allowed::ALLOWED;
use crate::english::ENGLISH;
use crate::varcon::VARCON;
use crate::word::WORD;
use crate::{Case, Dictionary, Identifier, Status, Word};
use std::borrow::Cow;
use unicase::UniCase;

#[derive(Default)]
pub struct BuiltIn;

impl BuiltIn {
    fn correct_ident<'s>(&'s self, ident_token: Identifier<'_>) -> Option<Status<'s>> {
        correct_ident_with_dict(ident_token.token())
    }

    fn correct_word<'s>(&'s self, word_token: Word<'_>) -> Option<Status<'s>> {
        if word_token.case() == Case::None {
            return None;
        }

        let word_case = UniCase::new(word_token.token());

        if ALLOWED.find(&word_case).is_some() {
            return Some(Status::Valid);
        }

        if let Some(corrections) = correct_word_with_dict(word_case) {
            if corrections.is_empty() {
                return None;
            }
            let mut status =
                Status::Corrections(corrections.iter().map(|c| Cow::Borrowed(*c)).collect());
            for s in status.corrections_mut() {
                case_correct(s, word_token.case());
            }
            return Some(status);
        }

        if ENGLISH.find(&word_case).is_some() {
            return Some(Status::Valid);
        }

        if let Some(variants) = VARCON.find(&word_case) {
            let mut alternatives = Vec::new();
            for &variant in *variants {
                if UniCase::new(variant) != word_case {
                    alternatives.push(Cow::Borrowed(variant));
                }
            }
            if alternatives.is_empty() {
                return Some(Status::Valid);
            }
            let mut status = Status::Corrections(alternatives);
            for s in status.corrections_mut() {
                case_correct(s, word_token.case());
            }
            return Some(status);
        }

        None
    }
}

impl Dictionary for BuiltIn {
    fn correct_ident<'s>(&'s self, ident: Identifier<'_>) -> Option<Status<'s>> {
        BuiltIn::correct_ident(self, ident)
    }

    fn correct_word<'s>(&'s self, word: Word<'_>) -> Option<Status<'s>> {
        BuiltIn::correct_word(self, word)
    }
}

fn correct_ident_with_dict<'s>(ident: &str) -> Option<Status<'s>> {
    match ident {
        "O_WRONLY" => Some(Status::Valid),
        "dBA" => Some(Status::Valid),
        _ => None,
    }
}

fn correct_word_with_dict(word: UniCase<&str>) -> Option<&'static [&'static str]> {
    WORD.find(&word).copied()
}

fn case_correct(correction: &mut Cow<'_, str>, case: Case) {
    match case {
        Case::Lower | Case::None => (),
        Case::Title => match correction {
            Cow::Borrowed(s) => {
                let mut s = String::from(*s);
                s[0..1].make_ascii_uppercase();
                *correction = s.into();
            }
            Cow::Owned(s) => {
                s[0..1].make_ascii_uppercase();
            }
        },
        Case::Upper => match correction {
            Cow::Borrowed(s) => {
                let mut s = String::from(*s);
                s.make_ascii_uppercase();
                *correction = s.into();
            }
            Cow::Owned(s) => {
                s.make_ascii_uppercase();
            }
        },
    }
}
