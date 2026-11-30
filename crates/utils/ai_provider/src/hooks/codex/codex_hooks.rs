use crate::hooks::HookHandler;
use crate::hooks::codex::hooks::permission_request::process as permission_request;
use crate::hooks::codex::hooks::post_tool_use::process as post_tool_use;
use crate::hooks::codex::hooks::pre_tool_use::process as pre_tool_use;
use crate::hooks::codex::hooks::session_start::process as session_start;
use crate::hooks::codex::hooks::stop::process as stop;
use crate::hooks::codex::hooks::user_prompt_submit::process as user_prompt_submit;
use phf::{Map, phf_map};

pub fn lookup(hook: &str) -> Option<HookHandler> {
    HOOKS.get(hook).copied()
}

static HOOKS: Map<&'static str, HookHandler> = phf_map! {
    "session_start" => HookHandler::SessionStart(session_start),
    "user_prompt_submit" => HookHandler::UserPromptSubmit(user_prompt_submit),
    "pre_tool_use" => HookHandler::CodexPreToolUse(pre_tool_use),
    "permission_request" => HookHandler::PermissionRequest(permission_request),
    "post_tool_use" => HookHandler::PostToolUse(post_tool_use),
    "stop" => HookHandler::Stop(stop),
};
