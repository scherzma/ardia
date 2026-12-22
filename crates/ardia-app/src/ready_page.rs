use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ardia_engine::{
    Adoption, BrowserEngine, EngineError, EngineProfileId, EngineTabId, EngineWindowId, OpenTab,
    Rect, TabCommand, TabInfo,
};
use ardia_state::settings::OnLaunch;
use ardia_state::tabs::Tab;
use ardia_state::{Action, BrowserState, IdGen, ProfileId, TabId, WindowId};
use serde_json::{Value, json};

use crate::coordinator::AppCoordinator;
use crate::hidden_windows::Purpose;

const READY_AFTER: Duration = Duration::from_millis(400);
const HIDDEN_WINDOW_WAIT: Duration = Duration::from_secs(10);
const UNCLAIMED_AFTER: Duration = Duration::from_secs(5);
const OLD_AFTER: Duration = Duration::from_secs(60 * 60);
const BUSY_TRIES: u32 = 25;
const LOAD_TRIES: u32 = 3;
const PROFILE_TRIES: u32 = 200;
const PROFILE_TRY_EVERY: Duration = Duration::from_millis(50);
const SIZE_TRIES: u32 = 100;
const SIZE_TRY_EVERY: Duration = Duration::from_millis(20);
const TAKES_ITS_SIZE: Duration = Duration::from_millis(60);
const WINDOW_SIZE: (f64, f64) = (1280.0, 800.0);

#[derive(Default)]
pub struct ReadyPages {
    waits_for_a_window: bool,
    preparing: Option<u64>,
    generation: u64,
    page: Option<ReadyPage>,
    page_size: Option<(f64, f64)>,
}

struct ReadyPage {
    saved_as: Option<TabId>,
    url: String,
    profile: ProfileId,
    container: Option<String>,
    folder: String,
    entry: Option<i64>,
    window: EngineWindowId,
    tab: EngineTabId,
    busy: u32,
}

#[derive(Clone)]
struct Wanted {
    saved_as: Option<TabId>,
    url: String,
    profile: ProfileId,
    container: Option<String>,
    size: (f64, f64),
}

pub(crate) enum Claim {
    Taken(EngineTabId),
    Wait,
    Nothing,
}

impl ReadyPages {
    pub(crate) fn note_page_size(&mut self, frames: &[(TabId, Rect)]) {
        if let [(_, frame)] = frames
            && frame.width > 0.0
            && frame.height > 0.0
        {
            self.page_size = Some((frame.width, frame.height));
        }
    }

    fn begin(&mut self) -> Option<u64> {
        if self.preparing.is_some() || self.page.is_some() {
            return None;
        }
        self.generation += 1;
        self.preparing = Some(self.generation);
        self.preparing
    }

    fn preparing(&self, generation: u64) -> bool {
        self.preparing == Some(generation)
    }

    fn end(&mut self, generation: u64) {
        if self.preparing(generation) {
            self.preparing = None;
        }
    }

    fn take(&mut self) -> Option<ReadyPage> {
        self.preparing = None;
        self.page.take()
    }
}

pub fn stays_ready(state: &BrowserState, update_waits: bool) -> bool {
    state.settings.keep_ready_without_windows
        && state.settings.on_launch() == OnLaunch::KeepWindowsAndTabs
        && !update_waits
}

fn next_page(state: &BrowserState, page_size: Option<(f64, f64)>, now: i64) -> Option<Wanted> {
    if !state.windows.is_empty() {
        return None;
    }
    let mut next = state.clone();
    let window = next
        .apply(
            Action::OpenLastWindowOrNew,
            now,
            &IdGen::with_launch("ready"),
        )
        .ok()?
        .window?;
    let tab = next.active_tab(window.as_str())?;
    if tab.is_incognito() || !crate::tab_lifecycle::is_web_page(&tab.url) {
        return None;
    }
    let window_size = || {
        let frame = next.window(window.as_str())?.frame?;
        Some((frame.width, frame.height))
    };
    let size = page_size.or_else(window_size).unwrap_or(WINDOW_SIZE);
    Some(Wanted {
        saved_as: saved_as(tab),
        url: tab.url.clone(),
        profile: tab.profile_id.clone(),
        container: container(tab),
        size,
    })
}

fn saved_as(tab: &Tab) -> Option<TabId> {
    tab.page.pending_restore().map(TabId::new)
}

fn container(tab: &Tab) -> Option<String> {
    tab.container_id.as_ref().map(ToString::to_string)
}

fn usable(info: &TabInfo) -> bool {
    !info.closed && !info.discarded && !info.audible
}

impl AppCoordinator {
    pub(crate) fn stays_ready_without_windows(&self) -> bool {
        !self.holds_windows()
            && stays_ready(
                &self.store().snapshot(),
                crate::updater::pending_update().is_some_and(|update| update.downloaded),
            )
    }

    pub(crate) fn ready_next_page(&self) {
        let system = {
            let mut bridge = self.bridge.lock();
            bridge.ready.waits_for_a_window = true;
            bridge.lifecycle.system
        };
        if system.is_some_and(|system| crate::tab_lifecycle::spares_power_or_memory(&system)) {
            return;
        }
        let Some(wanted) = next_page(
            &self.shown_state(),
            self.bridge.lock().ready.page_size,
            ardia_state::store::now_ms(),
        ) else {
            return;
        };
        let Some(generation) = self.bridge.lock().ready.begin() else {
            return;
        };
        let settled = self.clock().sleep("ardia-ready-page", READY_AFTER);
        let me = self.weak();
        self.spawn(async move {
            let _ = settled.await;
            let Some(coordinator) = me.upgrade() else {
                return;
            };
            for _ in 0..LOAD_TRIES {
                let loaded = coordinator
                    .load_ready_page(wanted.clone(), generation)
                    .await;
                let Err(problem) = loaded else {
                    break;
                };
                log::debug!("the next window's page isn't loaded ahead: {problem}");
                if coordinator.still_wants_ready(generation).is_err()
                    || coordinator.service_profile_dir(&wanted.profile).is_some()
                {
                    break;
                }
            }
            coordinator.bridge.lock().ready.end(generation);
        });
    }

    pub(crate) fn ready_next_page_after_a_shortage(&self) {
        if self.bridge.lock().ready.waits_for_a_window && self.stays_ready_without_windows() {
            self.ready_next_page();
        }
    }

    fn still_wants_ready(&self, generation: u64) -> Result<(), String> {
        if self.is_shutting_down() || !self.shown_state().windows.is_empty() {
            return Err("a window opened first".to_owned());
        }
        self.bridge
            .lock()
            .ready
            .preparing(generation)
            .then_some(())
            .ok_or_else(|| "it isn't wanted any more".to_owned())
    }

    async fn load_ready_page(&self, wanted: Wanted, generation: u64) -> Result<(), String> {
        self.still_wants_ready(generation)?;
        let engine = self.engine().ok_or("the engine is gone")?;
        let (profile, folder) = self.loaded_profile(&wanted.profile, generation).await?;
        let saved = match &wanted.saved_as {
            Some(key) => engine
                .call_service(
                    "ac_tab_restore_take",
                    &folder,
                    &json!({ "key": key.as_str(), "keep": true }).to_string(),
                )
                .await
                .ok(),
            None => None,
        };
        let text = saved
            .as_ref()
            .and_then(|saved| saved.get("state"))
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty());
        let only_in_its_file = |key: &TabId| {
            text.is_none() && crate::saved_history::history_file(Path::new(&folder), key).is_file()
        };
        if wanted.saved_as.as_ref().is_some_and(only_in_its_file) {
            return Err("its Back history is only in its file".to_owned());
        }
        let hidden = self
            .reserve_hidden(
                profile,
                Purpose::Ready,
                Rect::new(0.0, 0.0, wanted.size.0, wanted.size.1),
                self.clock_now() + HIDDEN_WINDOW_WAIT,
                || self.still_wants_ready(generation),
            )
            .await?;
        self.still_wants_ready(generation)?;
        let restored = match text {
            Some(text) => engine
                .restore_tab(
                    hidden.window,
                    Some(text),
                    profile,
                    false,
                    wanted.container.as_deref(),
                )
                .map_err(|problem| problem.to_string())?,
            None => None,
        };
        let tab = match restored {
            Some(tab) => tab,
            None => engine
                .open_tab(
                    hidden.window,
                    OpenTab {
                        url: wanted.url.clone(),
                        profile,
                        foreground: false,
                        container: wanted.container.clone(),
                    },
                )
                .map_err(|problem| problem.to_string())?,
        };
        self.hidden_tab_added(hidden.window, tab);
        self.size_then_hide(&engine, hidden.window, tab, wanted.size)
            .await?;
        self.still_wants_ready(generation)?;
        if restored.is_some() {
            let _ = engine.tab_command(tab, TabCommand::LoadIfNeeded);
        }
        self.bridge.lock().ready.page = Some(ReadyPage {
            saved_as: wanted.saved_as,
            container: wanted.container,
            url: wanted.url,
            profile: wanted.profile,
            folder,
            entry: saved
                .as_ref()
                .and_then(|saved| saved.get("entry"))
                .and_then(Value::as_i64),
            window: hidden.window,
            tab,
            busy: 0,
        });
        self.if_still_ready_after("ardia-ready-page-old", OLD_AFTER, tab, |coordinator| {
            coordinator.drop_ready_page();
            if coordinator.stays_ready_without_windows() {
                coordinator.ready_next_page();
            }
        });
        Ok(())
    }

    async fn loaded_profile(
        &self,
        profile: &ProfileId,
        generation: u64,
    ) -> Result<(EngineProfileId, String), String> {
        for _ in 0..PROFILE_TRIES {
            if let Some(folder) = self.service_profile_dir(profile)
                && let Some(loaded) = self.engine_profile(profile)
            {
                return Ok((loaded, folder));
            }
            let _ = self.resolve_profile(profile);
            let _ = self
                .clock()
                .sleep("ardia-ready-page-profile", PROFILE_TRY_EVERY)
                .await;
            self.still_wants_ready(generation)?;
        }
        Err("its profile never loaded".to_owned())
    }

    async fn size_then_hide(
        &self,
        engine: &Arc<dyn BrowserEngine>,
        window: EngineWindowId,
        tab: EngineTabId,
        (width, height): (f64, f64),
    ) -> Result<(), String> {
        let place = Rect::new(0.0, 0.0, width, height);
        for _ in 0..SIZE_TRIES {
            match engine.set_tab_slot(window, tab, Some(place), &[]) {
                Ok(()) => {
                    let _ = self
                        .clock()
                        .sleep("ardia-ready-page-size", TAKES_ITS_SIZE)
                        .await;
                    return engine
                        .set_tab_slot(window, tab, None, &[])
                        .map_err(|problem| problem.to_string());
                }
                Err(EngineError::Unsupported(_)) => return Ok(()),
                Err(_) => {
                    let _ = self
                        .clock()
                        .sleep("ardia-ready-page-opens", SIZE_TRY_EVERY)
                        .await;
                }
            }
        }
        Err("the page never opened".to_owned())
    }

    pub(crate) fn claim_ready_page(
        &self,
        listed: &Tab,
        window: &WindowId,
        engine_window: EngineWindowId,
        engine: &Arc<dyn BrowserEngine>,
    ) -> Claim {
        let page = {
            let mut bridge = self.bridge.lock();
            let matches = bridge.ready.page.as_ref().is_some_and(|page| {
                page.saved_as == saved_as(listed)
                    && page.url == listed.url
                    && page.profile == listed.profile_id
                    && page.container == container(listed)
                    && listed.live.navigation.is_none()
            });
            if !matches {
                return Claim::Nothing;
            }
            bridge.ready.take()
        };
        let Some(mut page) = page else {
            return Claim::Nothing;
        };
        let info = engine.tab_info(page.tab).ok().filter(usable);
        let moved = info
            .as_ref()
            .map(|_| engine.adopt_tab(engine_window, page.tab));
        match (info, moved) {
            (Some(info), Some(Ok(Adoption::Adopted))) => {
                self.show_ready_page(listed, window, &page, &info, engine);
                Claim::Taken(page.tab)
            }
            (Some(_), Some(Ok(Adoption::Busy))) if page.busy < BUSY_TRIES => {
                page.busy += 1;
                self.bridge.lock().ready.page = Some(page);
                self.retry_busy_adoption();
                Claim::Wait
            }
            _ => {
                self.close_ready_page(&page);
                Claim::Nothing
            }
        }
    }

    fn show_ready_page(
        &self,
        listed: &Tab,
        window: &WindowId,
        page: &ReadyPage,
        info: &TabInfo,
        engine: &Arc<dyn BrowserEngine>,
    ) {
        self.bind_ready_tab(&listed.id, page.tab, window, info);
        self.tag_for_restore(&listed.id, page.tab, &listed.profile_id, engine);
        if let Some(key) = &page.saved_as {
            self.retire_saved_history(Path::new(&page.folder), key, &listed.id, false);
        }
        self.close_hidden(page.window);
        if let Some(entry) = page.entry {
            let forgotten = engine.call_service(
                "ac_tab_restore_forget",
                &page.folder,
                &json!({ "entry": entry }).to_string(),
            );
            self.spawn(async move {
                let _ = forgotten.await;
            });
        }
        ardia_telemetry::counts::count("ready_pages_shown");
    }

    fn close_ready_page(&self, page: &ReadyPage) {
        if !self.may_close_hidden() {
            return;
        }
        if let Some(engine) = self.engine() {
            let _ = engine.close_now(page.tab);
        }
        self.close_hidden(page.window);
    }

    pub(crate) fn drop_playing_ready_page(&self, tab: EngineTabId, audible: bool) {
        if audible && self.is_ready_page(tab) {
            self.drop_ready_page();
        }
    }

    fn is_ready_page(&self, tab: EngineTabId) -> bool {
        self.bridge
            .lock()
            .ready
            .page
            .as_ref()
            .is_some_and(|page| page.tab == tab)
    }

    pub(crate) fn drop_ready_page(&self) {
        let page = self.bridge.lock().ready.take();
        if let Some(page) = page {
            self.close_ready_page(&page);
        }
    }

    pub(crate) fn drop_unclaimed_ready_page(&self) {
        let Some(waiting) = ({
            let mut bridge = self.bridge.lock();
            bridge.ready.waits_for_a_window = false;
            bridge.ready.page.as_ref().map(|page| page.tab)
        }) else {
            return;
        };
        self.if_still_ready_after(
            "ardia-ready-page-unclaimed",
            UNCLAIMED_AFTER,
            waiting,
            Self::drop_ready_page,
        );
    }

    fn if_still_ready_after(
        &self,
        name: &'static str,
        wait: Duration,
        page: EngineTabId,
        then: impl FnOnce(&Self) + Send + 'static,
    ) {
        let waited = self.clock().sleep(name, wait);
        let me = self.weak();
        self.spawn(async move {
            let _ = waited.await;
            if let Some(coordinator) = me.upgrade()
                && coordinator.is_ready_page(page)
            {
                then(&coordinator);
            }
        });
    }
}

#[cfg(test)]
mod tests;
