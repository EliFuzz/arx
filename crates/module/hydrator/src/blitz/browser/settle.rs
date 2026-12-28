use blitz_dom::Document as DomDocument;
use blitz_script::ScriptDocument;
use serde_json::from_value;
use std::thread::sleep;
use std::time::{Duration, Instant};

const POLL_INTERVAL: Duration = Duration::from_millis(20);
const IDLE_NETWORK_QUIET_POLLS: u16 = 5;
const MOUNTED_QUIET_POLLS: u16 = 50;
const SIGNALS_SCRIPT: &str = concat!(
    "[window.__cfDomVersion || 0, window.__cfInflight || 0, !!window.__cfNavigation, ",
    "window.__cfPendingTimers || 0, ",
    "!!document.querySelector('#react-root > *, #__next > *, #app > *, #root > *, ",
    "[data-reactroot] > *, #main-app > *, #mount-point > *')]"
);

pub(in crate::blitz) fn wait_until_settled(document: &mut ScriptDocument, deadline: Instant) {
    let mut idle_network_polls = 0;
    let mut quiet_polls = 0;
    let mut last_dom_version: Option<i64> = None;

    while Instant::now() < deadline {
        document.poll(None);

        let Some((dom_version, inflight, navigating, pending_timers, mounted)) =
            read_signals(document)
        else {
            return;
        };
        let dom_quiet = last_dom_version == Some(dom_version);
        last_dom_version = Some(dom_version);
        let network_idle = inflight == 0;
        let timers_idle = pending_timers == 0;

        if navigating && network_idle {
            return;
        }

        quiet_polls = if dom_quiet { quiet_polls + 1 } else { 0 };
        idle_network_polls =
            if dom_quiet && network_idle && timers_idle { idle_network_polls + 1 } else { 0 };
        if idle_network_polls >= IDLE_NETWORK_QUIET_POLLS
            || (mounted && quiet_polls >= MOUNTED_QUIET_POLLS)
        {
            return;
        }

        sleep(POLL_INTERVAL);
    }
}

fn read_signals(document: &mut ScriptDocument) -> Option<(i64, i64, bool, i64, bool)> {
    from_value(document.eval_json(SIGNALS_SCRIPT).ok()?).ok()
}
