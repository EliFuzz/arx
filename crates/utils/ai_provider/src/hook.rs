#[cfg(feature = "ai_provider-codex")]
use crate::codex::{PermissionRequestHookFn, PreToolUseHookFn};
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
    #[cfg(any(feature = "ai_provider-codex", feature = "ai_provider-cursor"))]
    SessionStart(HookFn),
    #[cfg(feature = "ai_provider-codex")]
    CodexPreToolUse(PreToolUseHookFn),
    #[cfg(feature = "ai_provider-cursor")]
    PreToolUse(HookFn),
    #[cfg(feature = "ai_provider-codex")]
    PermissionRequest(PermissionRequestHookFn),
    #[cfg(any(feature = "ai_provider-codex", feature = "ai_provider-cursor"))]
    PostToolUse(HookFn),
    #[cfg(feature = "ai_provider-codex")]
    UserPromptSubmit(HookFn),
    #[cfg(any(feature = "ai_provider-codex", feature = "ai_provider-cursor"))]
    Stop(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    AfterFileEdit(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    SessionEnd(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    AfterAgentThought(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    AfterAgentResponse(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    AfterShellExecution(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    AfterMcpExecution(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    BeforeMcpExecution(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    BeforeShellExecution(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    BeforeSubmitPrompt(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    BeforeReadFile(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    PostToolUseFailure(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    PreCompact(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    SubagentStart(HookFn),
    #[cfg(feature = "ai_provider-cursor")]
    SubagentStop(HookFn),
}

pub fn lookup(provider: &str, hook: &str) -> Option<HookHandler> {
    match (provider, hook) {
        #[cfg(feature = "ai_provider-codex")]
        ("codex", hook) => crate::codex::lookup(hook),
        #[cfg(feature = "ai_provider-cursor")]
        ("cursor", hook) => crate::cursor::lookup(hook),
        _ => None,
    }
}
