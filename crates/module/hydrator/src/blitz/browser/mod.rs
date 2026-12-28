mod bindings;
mod bridge;
mod budget;
mod classify;
mod content;
mod engine;
mod policy;
mod profile;
mod requests;
mod script;
mod script_fetcher;
mod script_gate;
mod security;
mod settle;
mod web_storage;

pub(in crate::blitz) use crate::blitz::browser::bindings::install_native_bindings;
pub(in crate::blitz) use crate::blitz::browser::bridge::{
    BridgeContext, install_http_bridge, resolve_blocking,
};
pub(in crate::blitz) use crate::blitz::browser::budget::Budget;
pub(in crate::blitz) use crate::blitz::browser::classify::contains_executable_script;
pub(in crate::blitz) use crate::blitz::browser::content::{Page, fetch_content};
pub(in crate::blitz) use crate::blitz::browser::engine::Engine;
pub(in crate::blitz) use crate::blitz::browser::policy::is_blocked_host;
pub(in crate::blitz) use crate::blitz::browser::profile::profile_init_script;
pub(in crate::blitz) use crate::blitz::browser::requests::RequestTasks;
pub(in crate::blitz) use crate::blitz::browser::script::{ScriptNavigation, render_scripted};
pub(in crate::blitz) use crate::blitz::browser::script_fetcher::{
    PrefetchingScriptFetcher, ScriptLoad,
};
pub(in crate::blitz) use crate::blitz::browser::script_gate::ScriptGate;
pub(in crate::blitz) use crate::blitz::browser::security::{
    ensure_fetchable, validate_ip, validate_url,
};
pub(in crate::blitz) use crate::blitz::browser::settle::wait_until_settled;
pub(in crate::blitz) use crate::blitz::browser::web_storage::{Area, Source, WebStorage};
