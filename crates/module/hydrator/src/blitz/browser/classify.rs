use html5ever::tendril::StrTendril;
use html5ever::tokenizer::{
    BufferQueue, Tag, TagKind, Token, TokenSink, TokenSinkResult, Tokenizer, TokenizerOpts,
};
use std::cell::Cell;

pub(in crate::blitz) fn contains_executable_script(html: &str) -> bool {
    let sink = ClassifySink::default();
    let tokenizer = Tokenizer::new(sink, TokenizerOpts::default());
    let input = BufferQueue::default();
    let tendril: StrTendril = html.into();
    input.push_back(tendril);
    let _ = tokenizer.feed(&input);
    tokenizer.end();
    tokenizer.sink.found.get()
}

#[derive(Default)]
struct ClassifySink {
    found: Cell<bool>,
}

impl TokenSink for ClassifySink {
    type Handle = ();

    fn process_token(&self, token: Token, _line_number: u64) -> TokenSinkResult<()> {
        if let Token::TagToken(tag) = &token {
            if !self.found.get() && tag.kind == TagKind::StartTag && is_executable(tag) {
                self.found.set(true);
            }
        }
        TokenSinkResult::Continue
    }
}

fn is_executable(tag: &Tag) -> bool {
    if &*tag.name == "script" {
        return is_executable_script_tag(tag);
    }
    tag.attrs.iter().any(|attr| {
        let name: &str = &attr.name.local;
        name.starts_with("on") && !attr.value.trim().is_empty()
    })
}

fn is_executable_script_tag(tag: &Tag) -> bool {
    let has_nomodule = tag.attrs.iter().any(|attr| &*attr.name.local == "nomodule");
    let script_type = tag
        .attrs
        .iter()
        .find(|attr| &*attr.name.local == "type")
        .map(|attr| attr.value.trim().to_ascii_lowercase());
    !has_nomodule
        && matches!(
            script_type.as_deref(),
            None | Some("" | "text/javascript" | "application/javascript" | "module")
        )
}
