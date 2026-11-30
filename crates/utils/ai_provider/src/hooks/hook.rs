#[cfg(feature = "provider-codex")]
use crate::hooks::codex::{PermissionRequestHookFn, PreToolUseHookFn};
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HookOutput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

pub type HookFn = fn(&str) -> Result<Option<String>>;

#[derive(Clone, Copy)]
pub enum HookHandler {
    #[cfg(any(feature = "provider-codex", feature = "provider-cursor"))]
    SessionStart(HookFn),
    #[cfg(feature = "provider-codex")]
    CodexPreToolUse(PreToolUseHookFn),
    #[cfg(feature = "provider-cursor")]
    PreToolUse(HookFn),
    #[cfg(feature = "provider-codex")]
    PermissionRequest(PermissionRequestHookFn),
    #[cfg(any(feature = "provider-codex", feature = "provider-cursor"))]
    PostToolUse(HookFn),
    #[cfg(feature = "provider-codex")]
    UserPromptSubmit(HookFn),
    #[cfg(any(feature = "provider-codex", feature = "provider-cursor"))]
    Stop(HookFn),
    #[cfg(feature = "provider-cursor")]
    AfterFileEdit(HookFn),
    #[cfg(feature = "provider-cursor")]
    SessionEnd(HookFn),
    #[cfg(feature = "provider-cursor")]
    AfterAgentThought(HookFn),
    #[cfg(feature = "provider-cursor")]
    AfterAgentResponse(HookFn),
    #[cfg(feature = "provider-cursor")]
    AfterShellExecution(HookFn),
    #[cfg(feature = "provider-cursor")]
    AfterMcpExecution(HookFn),
    #[cfg(feature = "provider-cursor")]
    BeforeMcpExecution(HookFn),
    #[cfg(feature = "provider-cursor")]
    BeforeShellExecution(HookFn),
    #[cfg(feature = "provider-cursor")]
    BeforeSubmitPrompt(HookFn),
    #[cfg(feature = "provider-cursor")]
    BeforeReadFile(HookFn),
    #[cfg(feature = "provider-cursor")]
    PostToolUseFailure(HookFn),
    #[cfg(feature = "provider-cursor")]
    PreCompact(HookFn),
    #[cfg(feature = "provider-cursor")]
    SubagentStart(HookFn),
    #[cfg(feature = "provider-cursor")]
    SubagentStop(HookFn),
}

pub fn lookup(provider: &str, hook: &str) -> Option<HookHandler> {
    match (provider, hook) {
        #[cfg(feature = "provider-codex")]
        ("codex", hook) => crate::hooks::codex::lookup(hook),
        #[cfg(feature = "provider-cursor")]
        ("cursor", hook) => crate::hooks::cursor::lookup(hook),
        _ => None,
    }
}
