use crate::blitz::csp::{Directive, PolicySet, Source};
use serde_json::{Value, json};
use url::Url;

impl PolicySet {
    pub(in crate::blitz) fn upgraded(&self, url: &Url) -> Url {
        let mut upgraded = url.clone();
        let secure_scheme = match url.scheme() {
            "http" => "https",
            "ws" => "wss",
            _ => return upgraded,
        };
        if self.enforced_options(Directive::UpgradeInsecureRequests).next().is_some() {
            let _ = upgraded.set_scheme(secure_scheme);
        }
        upgraded
    }

    pub(in crate::blitz) fn sandbox_allows(&self, flag: &str) -> bool {
        self.enforced_options(Directive::Sandbox)
            .all(|flags| flags.iter().any(|allowed| allowed.eq_ignore_ascii_case(flag)))
    }

    pub(in crate::blitz) fn allows_eval(&self) -> bool {
        self.policies.iter().all(|policy| {
            policy
                .governing_sources(Directive::ScriptSrc)
                .is_none_or(|sources| sources.contains(&Source::UnsafeEval))
        })
    }

    pub(in crate::blitz) fn trusted_types_config(&self) -> Option<Value> {
        let requires_script_sinks = self
            .enforced_options(Directive::RequireTrustedTypesFor)
            .flatten()
            .any(|token| token.eq_ignore_ascii_case("'script'"));
        let tokens: Vec<&String> =
            self.enforced_options(Directive::TrustedTypes).next().into_iter().flatten().collect();
        let has = |keyword: &str| tokens.iter().any(|token| token.eq_ignore_ascii_case(keyword));
        let unrestricted = self.enforced_options(Directive::TrustedTypes).next().is_none();
        requires_script_sinks.then(|| {
            json!({
                "names": tokens.iter().filter(|token| !token.starts_with('\'')).collect::<Vec<_>>(),
                "wildcard": unrestricted || has("*"),
                "duplicates": unrestricted || has("'allow-duplicates'"),
            })
        })
    }

    fn enforced_options(&self, directive: Directive) -> impl Iterator<Item = &Vec<String>> {
        self.policies.iter().filter_map(move |policy| policy.options.get(&directive))
    }
}
