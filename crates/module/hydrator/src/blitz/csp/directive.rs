#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(in crate::blitz) enum Directive {
    DefaultSrc,
    ScriptSrc,
    ScriptSrcElem,
    ScriptSrcAttr,
    ConnectSrc,
    FrameSrc,
    ChildSrc,
    ObjectSrc,
    WorkerSrc,
    ManifestSrc,
    PrefetchSrc,
    BaseUri,
    FormAction,
    FrameAncestors,
    UpgradeInsecureRequests,
    Sandbox,
    RequireTrustedTypesFor,
    TrustedTypes,
}

const DIRECTIVES: [(&str, Directive); 18] = [
    ("default-src", Directive::DefaultSrc),
    ("script-src", Directive::ScriptSrc),
    ("script-src-elem", Directive::ScriptSrcElem),
    ("script-src-attr", Directive::ScriptSrcAttr),
    ("connect-src", Directive::ConnectSrc),
    ("frame-src", Directive::FrameSrc),
    ("child-src", Directive::ChildSrc),
    ("object-src", Directive::ObjectSrc),
    ("worker-src", Directive::WorkerSrc),
    ("manifest-src", Directive::ManifestSrc),
    ("prefetch-src", Directive::PrefetchSrc),
    ("base-uri", Directive::BaseUri),
    ("form-action", Directive::FormAction),
    ("frame-ancestors", Directive::FrameAncestors),
    ("upgrade-insecure-requests", Directive::UpgradeInsecureRequests),
    ("sandbox", Directive::Sandbox),
    ("require-trusted-types-for", Directive::RequireTrustedTypesFor),
    ("trusted-types", Directive::TrustedTypes),
];

impl Directive {
    pub(in crate::blitz) fn from_token(token: &str) -> Option<Self> {
        DIRECTIVES.iter().find(|(name, _)| name.eq_ignore_ascii_case(token)).map(|(_, kind)| *kind)
    }

    pub(in crate::blitz) fn takes_source_list(self) -> bool {
        !matches!(
            self,
            Self::UpgradeInsecureRequests
                | Self::Sandbox
                | Self::RequireTrustedTypesFor
                | Self::TrustedTypes
        )
    }

    pub(in crate::blitz) fn is_script(self) -> bool {
        matches!(self, Self::ScriptSrc | Self::ScriptSrcElem | Self::ScriptSrcAttr)
    }

    pub(in crate::blitz) fn fallbacks(self) -> &'static [Directive] {
        match self {
            Self::ScriptSrcElem | Self::ScriptSrcAttr => &[Self::ScriptSrc, Self::DefaultSrc],
            Self::FrameSrc => &[Self::ChildSrc, Self::DefaultSrc],
            Self::WorkerSrc => &[Self::ChildSrc, Self::ScriptSrc, Self::DefaultSrc],
            Self::ScriptSrc
            | Self::ChildSrc
            | Self::ConnectSrc
            | Self::ObjectSrc
            | Self::ManifestSrc
            | Self::PrefetchSrc => &[Self::DefaultSrc],
            _ => &[],
        }
    }
}
