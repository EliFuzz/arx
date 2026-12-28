use html5ever::tendril::StrTendril;
use html5ever::tokenizer::states::RawKind;
use html5ever::tokenizer::{
    BufferQueue, Tag, TagKind, Token, TokenSink, TokenSinkResult, Tokenizer, TokenizerOpts,
};
use std::cell::{Cell, RefCell};
use url::Url;

#[derive(Debug, PartialEq)]
pub struct Metadata {
    pub title: String,
    pub canonical_url: Option<String>,
}

pub fn extract_metadata(html: &str, base_url: &Url) -> Metadata {
    let tokenizer = Tokenizer::new(MetadataSink::default(), TokenizerOpts::default());
    let input = BufferQueue::default();
    let tendril: StrTendril = html.into();
    input.push_back(tendril);
    let _ = tokenizer.feed(&input);
    tokenizer.end();
    let sink = tokenizer.sink;
    Metadata {
        title: sink.title.into_inner().split_whitespace().collect::<Vec<_>>().join(" "),
        canonical_url: sink
            .canonical_href
            .into_inner()
            .and_then(|href| base_url.join(&href).ok())
            .map(String::from),
    }
}

#[derive(Default)]
struct MetadataSink {
    title: RefCell<String>,
    title_state: Cell<TitleState>,
    canonical_href: RefCell<Option<String>>,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum TitleState {
    #[default]
    Pending,
    Reading,
    Done,
}

impl TokenSink for MetadataSink {
    type Handle = ();

    fn process_token(&self, token: Token, _line_number: u64) -> TokenSinkResult<()> {
        match token {
            Token::CharacterTokens(text) if self.title_state.get() == TitleState::Reading => {
                self.title.borrow_mut().push_str(&text);
            }
            Token::TagToken(tag)
                if tag.kind == TagKind::EndTag && self.title_state.get() == TitleState::Reading =>
            {
                self.title_state.set(TitleState::Done);
            }
            Token::TagToken(tag) if tag.kind == TagKind::EndTag => {}
            Token::TagToken(tag) if &*tag.name == "title" => {
                if self.title_state.get() == TitleState::Pending {
                    self.title_state.set(TitleState::Reading);
                }
                return TokenSinkResult::RawData(RawKind::Rcdata);
            }
            Token::TagToken(tag) if &*tag.name == "link" => self.record_canonical(&tag),
            _ => {}
        }
        TokenSinkResult::Continue
    }
}

impl MetadataSink {
    fn record_canonical(&self, tag: &Tag) {
        let is_canonical = attribute_value(tag, "rel")
            .is_some_and(|relation| relation.trim().eq_ignore_ascii_case("canonical"));
        if is_canonical && self.canonical_href.borrow().is_none() {
            *self.canonical_href.borrow_mut() = attribute_value(tag, "href").map(str::to_owned);
        }
    }
}

fn attribute_value<'tag>(tag: &'tag Tag, name: &str) -> Option<&'tag str> {
    tag.attrs
        .iter()
        .find(|attribute| &*attribute.name.local == name)
        .map(|attribute| &*attribute.value)
}
