use std::time::Duration;

use ardia_engine::{Adoption, BrowserEngine, EngineTabId, EngineWindowId, Rect};
use ardia_state::actions::{Action, NewTab};
use ardia_state::model::TabPin;
use ardia_state::settings::SettingsPatch;
use ardia_state::windows::WindowKind;
use ardia_state::{TabId, WindowId};
use ardia_ui::UiHost;

use super::{OLD_AFTER, PROFILE_TRY_EVERY, READY_AFTER, UNCLAIMED_AFTER};
use crate::coordinator::ShellEffect;
use crate::race_lab::{HeldTime, Lab, LabOptions};
use crate::system_state::{MemoryPressure, SystemState};

struct Closed {
    lab: Lab,
    time: HeldTime,
    url: String,
}

fn set(lab: &Lab, key: &str, on: bool) {
    lab.app.dispatch_quietly(Action::UpdateSettings {
        patch: SettingsPatch::new().set(key, on),
        from_sync: false,
    });
    lab.settle();
}

fn closed_showing(settings: &[(&str, bool)], pin: Option<TabPin>) -> Closed {
    closed_after(settings, pin, |_, _| {})
}

fn closed_after(
    settings: &[(&str, bool)],
    pin: Option<TabPin>,
    last: impl FnOnce(&Lab, &TabId),
) -> Closed {
    let lab = Lab::new(LabOptions::default());
    let time = lab.hold_time();
    for (key, on) in settings {
        set(&lab, key, *on);
    }
    let url = format!("{}/", lab.origin("left"));
    lab.open(&format!("{}/", lab.origin("other")));
    let tab = lab.open(&url);
    if pin.is_some() {
        lab.app.dispatch_quietly(Action::SetPin {
            tab: tab.clone(),
            pin,
        });
        lab.settle();
    }
    lab.activate(&tab);
    lab.settle();
    last(&lab, &tab);
    lab.settle();
    lab.app.dispatch_quietly(Action::CloseWindow {
        window: lab.main_window(),
    });
    lab.settle();
    assert!(lab.state().windows.is_empty());
    lab.app.take_effects();
    lab.app.quit_if_no_window_is_left();
    lab.settle();
    Closed { lab, time, url }
}

fn ready(settings: &[(&str, bool)], pin: Option<TabPin>) -> (Closed, EngineTabId) {
    let closed = closed_showing(settings, pin);
    closed.time.advance(&closed.lab, READY_AFTER);
    closed.lab.settle();
    let page = held(&closed.lab).expect("the page you left is loaded");
    assert_eq!(closed.lab.engine.tab_info(page).unwrap().url, closed.url);
    (closed, page)
}

const ON: &[(&str, bool)] = &[("keepReadyWithoutWindows", true)];

fn held(lab: &Lab) -> Option<EngineTabId> {
    lab.app
        .bridge
        .lock()
        .ready
        .page
        .as_ref()
        .map(|page| page.tab)
}

fn hidden_window(lab: &Lab) -> Option<EngineWindowId> {
    lab.app
        .bridge
        .lock()
        .ready
        .page
        .as_ref()
        .map(|page| page.window)
}

fn quits(lab: &Lab) -> bool {
    lab.app.take_effects().contains(&ShellEffect::Quit)
}

fn reopen(lab: &Lab) -> (WindowId, TabId) {
    lab.app
        .open_last_window_or_new(crate::last_window::LastWindowSource::Launch);
    lab.settle();
    let window = lab.main_window();
    let tab = lab
        .state()
        .active_tab(window.as_str())
        .map(|tab| tab.id.clone())
        .expect("a tab in front");
    (window, tab)
}

fn alive(lab: &Lab, page: EngineTabId) -> bool {
    lab.engine.live_tabs().contains(&page)
}

#[test]
fn the_next_window_shows_the_page_that_was_loaded_ahead() {
    for pin in [None, Some(TabPin::Row), Some(TabPin::TILE)] {
        let (closed, page) = ready(ON, pin.clone());
        let lab = &closed.lab;
        assert!(!quits(lab), "Ardia stays running");
        let (window, tab) = reopen(lab);
        assert_eq!(lab.app.engine_tab(&tab), Some(page), "{pin:?}");
        assert!(held(lab).is_none());
        let engine_window = lab.app.engine_window(&window);
        assert_eq!(
            lab.engine
                .live_tabs()
                .iter()
                .filter(|t| **t == page)
                .count(),
            1
        );
        assert!(engine_window.is_some());
        assert_eq!(lab.state().tab(tab.as_str()).unwrap().url, closed.url);
    }
}

#[test]
fn a_pinned_tab_you_browsed_away_from_is_ready_at_its_own_address() {
    let closed = closed_after(ON, Some(TabPin::Row), |lab, tab| {
        let away = format!("{}/away", lab.origin("left"));
        lab.navigate(tab, &away);
        lab.settle();
        assert_eq!(lab.url_of(tab), Some(away));
    });
    let lab = &closed.lab;
    closed.time.advance(lab, READY_AFTER);
    lab.settle();
    let page = held(lab).expect("the pinned page is loaded");
    assert_eq!(lab.engine.tab_info(page).unwrap().url, closed.url);
    let (_, tab) = reopen(lab);
    assert_eq!(lab.app.engine_tab(&tab), Some(page));
}

#[test]
fn a_page_kept_for_long_loads_again_so_it_never_opens_stale() {
    let (closed, old) = ready(ON, None);
    let lab = &closed.lab;
    closed.time.advance(lab, OLD_AFTER);
    lab.settle();
    assert!(!alive(lab, old), "the old page closed");
    closed.time.advance(lab, READY_AFTER);
    lab.settle();
    let fresh = held(lab).expect("the page loaded again");
    assert_ne!(fresh, old);
    let (_, tab) = reopen(lab);
    assert_eq!(lab.app.engine_tab(&tab), Some(fresh));
    closed.time.advance(lab, OLD_AFTER);
    lab.settle();
    assert!(alive(lab, fresh), "a page in a window stays");
}

#[test]
fn the_hidden_window_holds_only_the_page_and_closes_once_it_moved() {
    let (closed, page) = ready(ON, None);
    let lab = &closed.lab;
    let window = hidden_window(lab).expect("the hidden window");
    assert_eq!(lab.engine.window_tabs(window), [page]);
    reopen(lab);
    assert!(alive(lab, page), "it moved to the new window");
    assert!(lab.engine.window_info(window).is_err());
}

#[test]
fn the_page_is_laid_out_at_the_size_it_had_when_you_left() {
    let closed = closed_after(ON, None, |lab, tab| {
        let frame = Rect::new(210.0, 58.0, 702.0, 502.0);
        lab.app
            .page_slots(lab.main_window(), vec![(tab.clone(), frame)], Vec::new());
    });
    let lab = &closed.lab;
    closed.time.advance(lab, READY_AFTER);
    lab.settle();
    let window = hidden_window(lab).expect("the hidden window");
    let frame = lab.engine.window_info(window).unwrap().frame;
    assert_eq!((frame.width, frame.height), (702.0, 502.0));
}

#[test]
fn ardia_quits_unless_the_setting_is_on_and_the_tabs_come_back() {
    for (settings, stays) in [
        (vec![], true),
        (vec![("keepReadyWithoutWindows", false)], false),
        (vec![("keepReadyWithoutWindows", true)], true),
        (
            vec![
                ("keepReadyWithoutWindows", true),
                ("restoreTabsUnloaded", true),
            ],
            false,
        ),
        (
            vec![("keepReadyWithoutWindows", true), ("restoreSession", false)],
            false,
        ),
    ] {
        let closed = closed_showing(&settings, None);
        assert_eq!(!quits(&closed.lab), stays, "{settings:?}");
        closed.time.advance(&closed.lab, READY_AFTER);
        assert_eq!(held(&closed.lab).is_some(), stays, "{settings:?}");
    }
}

#[test]
fn nothing_loads_ahead_on_battery() {
    let closed = closed_after(ON, None, |lab, _| {
        lab.app.bridge.lock().lifecycle.system = Some(SystemState {
            on_battery: true,
            ..SystemState::default()
        });
    });
    closed.time.advance(&closed.lab, READY_AFTER);
    assert!(held(&closed.lab).is_none());
    assert!(!quits(&closed.lab), "Ardia still stays running");
}

#[test]
fn the_page_loads_again_once_memory_is_free_again() {
    let (closed, first) = ready(ON, None);
    let lab = &closed.lab;
    let feels = |memory_pressure| {
        let system = SystemState {
            memory_pressure,
            ..SystemState::default()
        };
        let now = ardia_state::store::now_ms();
        lab.app.lifecycle_tick_at(system, None, now);
        lab.settle();
        closed.time.advance(lab, READY_AFTER);
        lab.settle();
    };
    feels(MemoryPressure::Warning);
    assert!(held(lab).is_none());
    assert!(!alive(lab, first), "a page nobody sees makes room");
    feels(MemoryPressure::Normal);
    let second = held(lab).expect("the page loaded again");
    let (_, tab) = reopen(lab);
    assert_eq!(lab.app.engine_tab(&tab), Some(second));
    feels(MemoryPressure::Warning);
    feels(MemoryPressure::Normal);
    assert!(
        held(lab).is_none(),
        "nothing loads ahead with a window open"
    );
}

#[test]
fn the_page_loads_ahead_after_the_engine_let_go_of_its_profile() {
    let closed = closed_showing(ON, None);
    let lab = &closed.lab;
    for round in 0..6 {
        let profile = lab.state().profile_order[0].clone();
        let unloaded = lab.app.engine_profile(&profile).expect("a loaded profile");
        lab.engine.unload_profile(unloaded);
        closed.time.advance(lab, READY_AFTER);
        closed.time.advance(lab, PROFILE_TRY_EVERY);
        lab.settle();
        assert_ne!(lab.app.engine_profile(&profile), Some(unloaded));
        let page = held(lab).unwrap_or_else(|| panic!("round {round}: the page is loaded"));
        let (window, tab) = reopen(lab);
        assert_eq!(lab.app.engine_tab(&tab), Some(page), "round {round}");
        lab.app.dispatch_quietly(Action::CloseWindow { window });
        lab.settle();
        lab.app.quit_if_no_window_is_left();
        lab.settle();
    }
}

#[test]
fn a_waiting_update_lets_ardia_quit() {
    let closed = closed_showing(ON, None);
    let state = closed.lab.state();
    assert!(super::stays_ready(&state, false));
    assert!(!super::stays_ready(&state, true));
}

#[test]
fn a_page_that_cannot_move_is_loaded_again() {
    let (closed, page) = ready(ON, None);
    let lab = &closed.lab;
    lab.engine.force_adoption(page, Some(Adoption::Refused));
    let (_, tab) = reopen(lab);
    let shown = lab.app.engine_tab(&tab).expect("the tab has a page");
    assert_ne!(shown, page);
    assert!(!alive(lab, page), "the refused page closed");
    assert_eq!(lab.engine.tab_info(shown).unwrap().url, closed.url);
}

#[test]
fn a_page_that_stays_busy_is_loaded_again_in_the_end() {
    let (closed, page) = ready(ON, None);
    let lab = &closed.lab;
    lab.engine.force_adoption(page, Some(Adoption::Busy));
    let (_, tab) = reopen(lab);
    assert_eq!(lab.app.engine_tab(&tab), None, "it waits first");
    for _ in 0..=super::BUSY_TRIES {
        closed.time.advance(lab, Duration::from_secs(1));
    }
    let shown = lab.app.engine_tab(&tab).expect("the tab has a page");
    assert_ne!(shown, page);
    assert!(!alive(lab, page));
}

#[test]
fn a_window_that_opens_first_stops_the_loading() {
    let closed = closed_showing(ON, None);
    let lab = &closed.lab;
    reopen(lab);
    closed.time.advance(lab, READY_AFTER);
    assert!(held(lab).is_none());
    lab.app.dispatch_quietly(Action::CloseWindow {
        window: lab.main_window(),
    });
    lab.settle();
    lab.app.quit_if_no_window_is_left();
    closed.time.advance(lab, READY_AFTER);
    assert!(held(lab).is_some(), "the next close loads one again");
}

#[test]
fn a_page_nobody_asks_for_closes() {
    let (closed, page) = ready(ON, None);
    let lab = &closed.lab;
    lab.app.dispatch_quietly(Action::OpenWindow {
        kind: WindowKind::Main,
        profile: None,
        url: None,
        frame: None,
    });
    lab.settle();
    let window = lab.main_window();
    lab.app.dispatch_quietly(Action::NewTab {
        window,
        tab: NewTab {
            url: Some(format!("{}/", lab.origin("elsewhere"))),
            ..NewTab::default()
        },
    });
    lab.settle();
    lab.app.drop_unclaimed_ready_page();
    lab.settle();
    assert_eq!(held(lab), Some(page));
    closed.time.advance(lab, UNCLAIMED_AFTER);
    assert!(held(lab).is_none());
    assert!(!alive(lab, page));
}

#[test]
fn a_page_that_starts_playing_out_of_sight_closes() {
    let (closed, page) = ready(ON, None);
    let lab = &closed.lab;
    lab.engine.simulate_audio(page, true).unwrap();
    lab.settle();
    assert!(held(lab).is_none());
    assert!(!alive(lab, page));
    let (_, tab) = reopen(lab);
    let shown = lab.app.engine_tab(&tab).expect("the tab has a page");
    assert_eq!(lab.engine.tab_info(shown).unwrap().url, closed.url);
}
