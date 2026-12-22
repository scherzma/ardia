use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use ardia_state::ids::IdGen;
use ardia_state::persistence::session::{LoadOptions, SessionData};
use ardia_state::store::now_ms;
use ardia_state::{BrowserState, BrowserStore};

pub(crate) fn fresh_store(ids: IdGen) -> BrowserStore {
    let mut state = BrowserState::from_session(
        SessionData::fresh(LoadOptions::default()),
        1_795_000_000_000,
    );
    Arc::make_mut(&mut state.settings).keep_ready_without_windows = false;
    let last = AtomicI64::new(0);
    BrowserStore::in_memory_with_clock(state, ids, move || {
        let now = now_ms();
        let before = last.fetch_max(now, Ordering::AcqRel);
        if before < now {
            return now;
        }
        last.fetch_add(1, Ordering::AcqRel) + 1
    })
}
