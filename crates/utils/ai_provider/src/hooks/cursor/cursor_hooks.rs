use crate::hooks::HookHandler;
use crate::hooks::cursor::hooks::after_agent_response::process as after_agent_response;
use crate::hooks::cursor::hooks::after_agent_thought::process as after_agent_thought;
use crate::hooks::cursor::hooks::after_file_edit::process as after_file_edit;
use crate::hooks::cursor::hooks::after_mcp_execution::process as after_mcp_execution;
use crate::hooks::cursor::hooks::after_shell_execution::process as after_shell_execution;
use crate::hooks::cursor::hooks::before_mcp_execution::process as before_mcp_execution;
use crate::hooks::cursor::hooks::before_read_file::process as before_read_file;
use crate::hooks::cursor::hooks::before_shell_execution::process as before_shell_execution;
use crate::hooks::cursor::hooks::before_submit_prompt::process as before_submit_prompt;
use crate::hooks::cursor::hooks::post_tool_use::process as post_tool_use;
use crate::hooks::cursor::hooks::post_tool_use_failure::process as post_tool_use_failure;
use crate::hooks::cursor::hooks::pre_compact::process as pre_compact;
use crate::hooks::cursor::hooks::pre_tool_use::process as pre_tool_use;
use crate::hooks::cursor::hooks::session_end::process as session_end;
use crate::hooks::cursor::hooks::session_start::process as session_start;
use crate::hooks::cursor::hooks::stop::process as stop;
use crate::hooks::cursor::hooks::subagent_start::process as subagent_start;
use crate::hooks::cursor::hooks::subagent_stop::process as subagent_stop;
use phf::{Map, phf_map};

pub fn lookup(hook: &str) -> Option<HookHandler> {
    HOOKS.get(hook).copied()
}

static HOOKS: Map<&'static str, HookHandler> = phf_map! {
    "session_start" => HookHandler::SessionStart(session_start),
    "before_submit_prompt" => HookHandler::BeforeSubmitPrompt(before_submit_prompt),
    "after_agent_thought" => HookHandler::AfterAgentThought(after_agent_thought),
    "after_agent_response" => HookHandler::AfterAgentResponse(after_agent_response),
    "pre_tool_use" => HookHandler::PreToolUse(pre_tool_use),
    "post_tool_use" => HookHandler::PostToolUse(post_tool_use),
    "post_tool_use_failure" => HookHandler::PostToolUseFailure(post_tool_use_failure),
    "before_shell_execution" => HookHandler::BeforeShellExecution(before_shell_execution),
    "after_shell_execution" => HookHandler::AfterShellExecution(after_shell_execution),
    "before_mcp_execution" => HookHandler::BeforeMcpExecution(before_mcp_execution),
    "after_mcp_execution" => HookHandler::AfterMcpExecution(after_mcp_execution),
    "before_read_file" => HookHandler::BeforeReadFile(before_read_file),
    "after_file_edit" => HookHandler::AfterFileEdit(after_file_edit),
    "subagent_start" => HookHandler::SubagentStart(subagent_start),
    "subagent_stop" => HookHandler::SubagentStop(subagent_stop),
    "pre_compact" => HookHandler::PreCompact(pre_compact),
    "stop" => HookHandler::Stop(stop),
    "session_end" => HookHandler::SessionEnd(session_end),
};
