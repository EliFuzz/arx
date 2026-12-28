use crate::blitz::csp::{Directive, Source, match_sources};
use std::collections::HashMap;
use std::iter::once;
use url::Url;

const IGNORED_IN_META: [Directive; 2] = [Directive::FrameAncestors, Directive::Sandbox];

#[derive(Debug, Clone, Default)]
pub(in crate::blitz) struct Policy {
    pub(in crate::blitz) directives: HashMap<Directive, Vec<Source>>,
    pub(in crate::blitz) options: HashMap<Directive, Vec<String>>,
}

#[derive(Debug, Clone, Default)]
pub(in crate::blitz) struct PolicySet {
    pub(in crate::blitz) policies: Vec<Policy>,
}

#[derive(Debug, Clone)]
pub(in crate::blitz) struct CheckCtx<'a> {
    pub(in crate::blitz) directive: Directive,
    pub(in crate::blitz) url: &'a Url,
    pub(in crate::blitz) page_origin: &'a Url,
    pub(in crate::blitz) nonce: Option<&'a str>,
    pub(in crate::blitz) inline_source: Option<&'a str>,
    pub(in crate::blitz) parser_inserted: bool,
    pub(in crate::blitz) after_redirect: bool,
}

impl<'a> CheckCtx<'a> {
    pub(in crate::blitz) fn new(directive: Directive, url: &'a Url, page_origin: &'a Url) -> Self {
        Self {
            directive,
            url,
            page_origin,
            nonce: None,
            inline_source: None,
            parser_inserted: true,
            after_redirect: false,
        }
    }

    pub(in crate::blitz) fn with_nonce(self, nonce: Option<&'a str>) -> Self {
        Self { nonce, ..self }
    }

    pub(in crate::blitz) fn with_inline_source(self, inline_source: &'a str) -> Self {
        Self { inline_source: Some(inline_source), ..self }
    }

    pub(in crate::blitz) fn with_parser_inserted(self, parser_inserted: bool) -> Self {
        Self { parser_inserted, ..self }
    }

    pub(in crate::blitz) fn with_after_redirect(self, after_redirect: bool) -> Self {
        Self { after_redirect, ..self }
    }
}

impl PolicySet {
    pub(in crate::blitz) fn is_empty(&self) -> bool {
        self.policies.is_empty()
    }

    pub(in crate::blitz) fn push_header(&mut self, value: &str) {
        for piece in value.split(',') {
            self.push_policy(Policy::parse_serialized(piece));
        }
    }

    pub(in crate::blitz) fn push_meta(&mut self, content: &str) {
        let mut policy = Policy::parse_serialized(content);
        policy.directives.retain(|directive, _| !IGNORED_IN_META.contains(directive));
        policy.options.retain(|directive, _| !IGNORED_IN_META.contains(directive));
        self.push_policy(policy);
    }

    fn push_policy(&mut self, policy: Policy) {
        if !policy.directives.is_empty() || !policy.options.is_empty() {
            self.policies.push(policy);
        }
    }

    pub(in crate::blitz) fn allows(&self, ctx: &CheckCtx<'_>) -> bool {
        self.policies.iter().all(|policy| {
            policy
                .governing_sources(ctx.directive)
                .is_none_or(|sources| match_sources(sources, ctx))
        })
    }
}

impl Policy {
    pub(in crate::blitz) fn parse_serialized(text: &str) -> Policy {
        let mut policy = Policy::default();
        for raw in text.split(';') {
            let mut tokens = raw.split_ascii_whitespace();
            let Some(directive) = tokens.next().and_then(Directive::from_token) else { continue };
            if directive.takes_source_list() {
                policy
                    .directives
                    .entry(directive)
                    .or_insert_with(|| tokens.filter_map(Source::parse).collect());
            } else {
                policy
                    .options
                    .entry(directive)
                    .or_insert_with(|| tokens.map(str::to_owned).collect());
            }
        }
        policy
    }

    pub(in crate::blitz) fn governing_sources(&self, directive: Directive) -> Option<&[Source]> {
        once(&directive)
            .chain(directive.fallbacks())
            .find_map(|candidate| self.directives.get(candidate).map(Vec::as_slice))
    }
}
