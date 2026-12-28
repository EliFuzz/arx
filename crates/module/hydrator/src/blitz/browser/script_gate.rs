use crate::blitz::browser::ScriptLoad;
use crate::blitz::csp::{CheckCtx, Directive, PolicySet};
use blitz_dom::node::NodeFlags;
use blitz_dom::{Node, NodeId, QualName, local_name};
use blitz_script::ScriptDocument;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use url::Url;

pub(in crate::blitz) struct ScriptGate {
    policy: Arc<PolicySet>,
    page_url: Url,
    nonce_authorized: Mutex<HashSet<Url>>,
}

impl ScriptGate {
    pub(in crate::blitz) fn enforced(policy: &Arc<PolicySet>, page_url: &Url) -> Option<Self> {
        (!policy.is_empty()).then(|| Self {
            policy: Arc::clone(policy),
            page_url: page_url.clone(),
            nonce_authorized: Mutex::new(HashSet::new()),
        })
    }

    pub(in crate::blitz) fn authorizes_prefetch(&self, url: &Url) -> bool {
        self.decide(&self.script_ctx(url, true))
    }

    pub(in crate::blitz) fn authorizes_redirect(&self, original: &Url, target: &Url) -> bool {
        self.is_nonce_authorized(original)
            || self.decide(&self.script_ctx(target, false).with_after_redirect(true))
    }

    pub(in crate::blitz) fn guard(self: &Arc<Self>, load: ScriptLoad) -> ScriptLoad {
        let gate = Arc::clone(self);
        Arc::new(move |url| {
            if gate.is_nonce_authorized(&url) || gate.decide(&gate.script_ctx(&url, false)) {
                return load(url);
            }
            Box::pin(async { None })
        })
    }

    pub(in crate::blitz) fn install(self: &Arc<Self>, document: &mut ScriptDocument) {
        if !self.policy.allows_eval() {
            document.eval(include_str!("../scripts/eval_guard.js"));
        }
        if let Some(config) = self.policy.trusted_types_config() {
            document.eval(&format!("({})({config})", include_str!("../scripts/trusted_types.js")));
        }
        let gate = Arc::clone(self);
        let mut inspected = HashSet::new();
        let mut inspected_handlers = HashSet::new();
        let mut parser_inserted = true;
        document.set_before_script_hook(move |base| {
            let mut blocked_scripts: Vec<NodeId> = Vec::new();
            let mut blocked_handlers: Vec<(NodeId, QualName)> = Vec::new();
            for (id, node) in base.tree().iter() {
                if is_attached_script(node)
                    && inspected.insert(id)
                    && !gate.allows_script(base.url(), node, parser_inserted)
                {
                    blocked_scripts.push(id);
                }
                let names = gate.blocked_handler_names(id, node, &mut inspected_handlers);
                blocked_handlers.extend(names.into_iter().map(|name| (id, name)));
            }
            parser_inserted = false;
            for id in blocked_scripts {
                if let Some(node) = base.get_node_mut(id) {
                    node.flags.insert(NodeFlags::IS_PARSER_INERT_SCRIPT);
                }
            }
            let mut mutator = base.mutate();
            for (id, name) in blocked_handlers {
                mutator.clear_attribute(id, name);
            }
        });
    }

    fn script_ctx<'a>(&'a self, url: &'a Url, parser_inserted: bool) -> CheckCtx<'a> {
        CheckCtx::new(Directive::ScriptSrcElem, url, &self.page_url)
            .with_parser_inserted(parser_inserted)
    }

    fn is_nonce_authorized(&self, url: &Url) -> bool {
        self.nonce_authorized.lock().expect("nonce set").contains(url)
    }

    fn decide(&self, ctx: &CheckCtx<'_>) -> bool {
        if ctx.directive.is_script() && !self.policy.sandbox_allows("allow-scripts") {
            return false;
        }
        self.policy.allows(ctx)
    }

    fn allows_script(&self, base_url: &Url, node: &Node, parser_inserted: bool) -> bool {
        let source_url = node.attr(local_name!("src")).map(|src| base_url.join(src));
        let text = node.text_content();
        let ctx = match &source_url {
            Some(Ok(url)) => self.script_ctx(url, parser_inserted),
            Some(Err(_)) => return true,
            None => self.script_ctx(&self.page_url, parser_inserted).with_inline_source(&text),
        };
        let ctx = ctx.with_nonce(node.attr(local_name!("nonce")));
        let allowed = self.decide(&ctx);
        if let Some(Ok(url)) = &source_url
            && allowed
            && !self.decide(&ctx.with_nonce(None))
        {
            self.nonce_authorized.lock().expect("nonce set").insert(url.clone());
        }
        allowed
    }

    fn blocked_handler_names(
        &self,
        id: NodeId,
        node: &Node,
        inspected: &mut HashSet<(NodeId, QualName, String)>,
    ) -> Vec<QualName> {
        let handlers =
            node.element_data().and_then(|element| element.inline_event_attributes.as_deref());
        handlers
            .into_iter()
            .flatten()
            .filter(|handler| {
                inspected.insert((id, handler.name.clone(), handler.value.to_string()))
            })
            .filter(|handler| {
                let ctx = CheckCtx::new(Directive::ScriptSrcAttr, &self.page_url, &self.page_url)
                    .with_inline_source(&handler.value);
                !self.decide(&ctx)
            })
            .map(|handler| handler.name.clone())
            .collect()
    }
}

fn is_attached_script(node: &Node) -> bool {
    node.flags.is_in_document()
        && node.element_data().is_some_and(|element| element.name.local == local_name!("script"))
}
