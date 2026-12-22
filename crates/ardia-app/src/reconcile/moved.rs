use super::{AppCoordinator, EngineTabId, Rect, TabId, WindowId};

pub(crate) fn same_tabs(before: &[(TabId, Rect)], now: &[(TabId, Rect)]) -> bool {
    before
        .iter()
        .map(|(tab, _)| tab)
        .eq(now.iter().map(|(tab, _)| tab))
}

impl AppCoordinator {
    pub(crate) fn move_placed_pages(&self, window: &WindowId) -> bool {
        if self.needs_reconcile() || !self.side.is_owner() || !self.is_started() {
            return false;
        }
        let (Some(engine_window), Some(engine)) = (self.engine_window(window), self.engine())
        else {
            return false;
        };
        let Some(live) = self.placed_pages(window) else {
            return false;
        };
        self.reconcile_page_slots(window, engine_window, &live, engine.as_ref());
        self.placed_pages(window).is_some()
    }

    fn placed_pages(&self, window: &WindowId) -> Option<Vec<(TabId, EngineTabId)>> {
        let bridge = self.bridge.lock();
        let placed = bridge.placed_slots.get(window)?;
        let pages: Vec<_> = bridge
            .page_slots
            .get(window)?
            .iter()
            .map(|(tab, _)| {
                let engine_tab = *bridge.tabs.by_left(tab)?;
                placed
                    .get(&engine_tab)?
                    .is_visible()
                    .then(|| (tab.clone(), engine_tab))
            })
            .collect::<Option<_>>()?;
        (pages.len() == placed.len()).then_some(pages)
    }
}
