//! The Inbox layout's per-server cutoffs (`sidebar.inbox` `serverCutoffs`): a server added later
//! doesn't fill the list with its old sessions.

use std::rc::Rc;

use super::super::view_model::{NavSession, Status};
use super::SessionCache;

/// Leaves out the sessions the Inbox layout left out: the settled ones from before their server
/// was added here.
pub(super) fn drop_before(cache: &mut SessionCache, sessions: &mut Vec<Rc<NavSession>>, pins: &[String], selected: Option<&str>) {
    if cache.cutoffs.is_none() {
        if !crate::storage::is_ready() { return; }
        let row = crate::storage::json("opencode.global.dat", "sidebar.inbox").unwrap_or_default();
        cache.cutoffs = Some(serde_json::from_value(row["serverCutoffs"].clone()).unwrap_or_default());
    }
    let Some(cutoffs) = cache.cutoffs.as_ref().filter(|c| c.values().any(|&at| at > 0)) else { return };
    sessions.retain(|n| {
        !matches!(n.status, Status::Idle | Status::Unread | Status::Failed)
            || n.archived
            || selected == Some(&*n.key)
            || pins.iter().any(|k| **k == *n.key)
            || cutoffs.get(n.server.scope().as_str()).is_none_or(|&at| n.activity >= at)
    });
}
