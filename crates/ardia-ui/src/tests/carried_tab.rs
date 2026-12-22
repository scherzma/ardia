use ardia_state::TabId;
use ardia_state::model::{Orientation, TabLayout};
use ardia_state::platform::Platform;
use gpui::{
    AppContext as _, Bounds, InputEvent as _, Modifiers, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, TestAppContext, point, px, size,
};

use super::support::{Browser, SteppedClock, tab_selector, top_strip};
use crate::content::drag_card::{CARD_MORPH, PILL_SETTLE};
use crate::content::split_view::DROP_PREVIEW_FADE;
use crate::sidebar::motion_clock;

const CARRIED: &str = "carried-tab";

fn with_room(browser: &Browser, cx: &mut TestAppContext) {
    browser
        .handle
        .update(cx, |_, window, _| {
            window.simulate_popup_room(Some(Bounds::new(
                point(px(-2000.), px(-2000.)),
                size(px(6000.), px(6000.)),
            )));
        })
        .expect("the window is open");
}

fn move_tab(browser: &Browser, cx: &mut TestAppContext, at: Point<Pixels>) {
    browser
        .visual(cx)
        .simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
    browser.redraw(cx);
}

fn carry(
    browser: &Browser,
    cx: &mut TestAppContext,
    from: Bounds<Pixels>,
    stops: [Point<Pixels>; 2],
) {
    let start = from.center();
    browser
        .visual(cx)
        .simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    move_tab(browser, cx, start + point(px(12.), px(0.)));
    move_tab(browser, cx, start + point(px(24.), px(0.)));
    assert_eq!(
        browser.bounds(cx, CARRIED),
        None,
        "inside its own window the usual ghost is enough"
    );
    let mut seen = Vec::new();
    for stop in stops {
        move_tab(browser, cx, stop);
        let drawn = browser.drawn(cx, CARRIED);
        assert!(
            drawn.contains(&stop),
            "the tab is under the pointer at {stop:?}, not at {drawn:?}"
        );
        seen.push(drawn.origin - stop);
    }
    assert_eq!(
        seen[0], seen[1],
        "the tab keeps its place under the pointer"
    );
    move_tab(browser, cx, start);
    assert_eq!(browser.bounds(cx, CARRIED), None);
    move_tab(browser, cx, stops[0]);
    browser.drawn(cx, CARRIED);
    browser
        .visual(cx)
        .simulate_mouse_up(stops[0], MouseButton::Left, Modifiers::none());
    browser.redraw(cx);
    assert_eq!(
        browser.bounds(cx, CARRIED),
        None,
        "a drop puts the tab away"
    );
}

fn outside(browser: &Browser, cx: &mut TestAppContext) -> [Point<Pixels>; 2] {
    let viewport = browser
        .handle
        .update(cx, |_, window, _| window.viewport_size())
        .expect("the window is open");
    [
        point(viewport.width + px(300.), px(200.)),
        point(px(-250.), viewport.height + px(150.)),
    ]
}

#[gpui::test]
fn a_sidebar_tab_stays_visible_when_it_is_dragged_out_of_its_window(cx: &mut TestAppContext) {
    let browser = Browser::open(cx);
    browser.new_tab(cx, "https://stays.test/");
    let tab = browser.new_tab(cx, "https://carried.test/");
    browser.settle_rows(cx);
    with_room(&browser, cx);
    let row = browser.drawn(cx, tab_selector("tab-row", &tab));
    let stops = outside(&browser, cx);
    carry(&browser, cx, row, stops);
}

#[gpui::test]
fn a_strip_tab_stays_visible_when_it_is_dragged_out_of_its_window(cx: &mut TestAppContext) {
    let browser = top_strip(cx);
    browser.new_tab(cx, "https://stays.test/");
    let tab = browser.new_tab(cx, "https://carried.test/");
    browser.rest_strip(cx);
    with_room(&browser, cx);
    let chip = browser.drawn(cx, tab_selector("strip-tab", &tab));
    let stops = outside(&browser, cx);
    carry(&browser, cx, chip, stops);
}

fn native_browser(cx: &mut TestAppContext) -> Browser {
    let browser = Browser::open_on_with(cx, Platform::Windows, |host| {
        host.enable_viewless_page_slots()
    });
    browser.visual(cx).simulate_scale_factor_change(1.25);
    browser.redraw(cx);
    browser
}

fn lift_onto_page(
    browser: &Browser,
    cx: &mut TestAppContext,
    from: Point<Pixels>,
) -> Bounds<Pixels> {
    let page = browser.drawn(cx, "page");
    browser
        .visual(cx)
        .simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    move_tab(browser, cx, from + point(px(12.), px(0.)));
    move_tab(browser, cx, page.center());
    page
}

fn assert_cutout(browser: &Browser, cx: &mut TestAppContext, tab: &TabId, selector: &'static str) {
    let surface = browser.drawn(cx, selector);
    let scale = browser.update(cx, |_, window, _| f64::from(window.scale_factor()));
    let [left, top, right, bottom] = [
        surface.left(),
        surface.top(),
        surface.right(),
        surface.bottom(),
    ]
    .map(|p| f64::from(p) * scale);
    let holes = browser.host.measured_page_holes_for(tab);
    assert!(
        holes.iter().any(|hole| {
            let frame = hole.frame;
            (frame.x - left).abs() < 1.
                && (frame.y - top).abs() < 1.
                && (frame.x + frame.width - right).abs() < 1.
                && (frame.y + frame.height - bottom).abs() < 1.
                && hole.radius > 0.
        }),
        "the native page {tab} must expose all of {selector} at {surface:?}, got {holes:?} in {:?}",
        browser.host.measured_page_slots()
    );
}

fn assert_stationary_drag_stays_exposed(browser: &Browser, cx: &mut TestAppContext, tab: &TabId) {
    let before = browser.host.measured_page_holes_for(tab);
    assert!(!before.is_empty());
    for _ in 0..3 {
        cx.update_window(browser.handle.into(), |root, window, cx| {
            window.invalidate_view_cache(root.entity_id());
            window.draw(cx).clear(cx);
        })
        .unwrap();
        assert_eq!(browser.host.measured_page_holes_for(tab), before);
    }
}

#[gpui::test]
fn a_tab_drag_exposes_the_pill_then_the_card_over_a_native_page(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = native_browser(cx);
    let tab = browser.new_tab(cx, "https://page.test/");
    browser.settle_rows(cx);
    let row = browser.drawn(cx, tab_selector("tab-row", &tab));
    let page = lift_onto_page(&browser, cx, row.center());
    assert_cutout(&browser, cx, &tab, "drag-ghost-row-face");
    motion_clock::advance(PILL_SETTLE + CARD_MORPH);
    let next = page.center() + point(px(36.), px(8.));
    move_tab(&browser, cx, next);
    assert_cutout(&browser, cx, &tab, "tab-drag-card");
    let card = browser.drawn(cx, "tab-drag-card");
    assert!((card.center().x - next.x).abs() <= px(1.));
    assert!((card.center().y - next.y).abs() <= px(1.));
    browser.keys(cx, "escape");
    browser.redraw(cx);
    assert!(browser.host.measured_page_holes_for(&tab).is_empty());
    assert!(browser.bounds(cx, "tab-drag-card").is_none());
}

#[gpui::test]
fn a_split_preview_keeps_the_live_page_when_the_popup_surface_is_available(
    cx: &mut TestAppContext,
) {
    let _clock = SteppedClock::start();
    let browser = native_browser(cx);
    with_room(&browser, cx);
    let tab = browser.new_tab(cx, "https://live.test/");
    browser.settle_rows(cx);
    let row = browser.drawn(cx, tab_selector("tab-row", &tab));
    let page = lift_onto_page(&browser, cx, row.center());
    let edge = point(page.right() - px(24.), page.center().y);
    move_tab(&browser, cx, edge);
    motion_clock::advance(DROP_PREVIEW_FADE * 2);
    browser.redraw(cx);
    let preview = browser.drawn(cx, "pane-drop-preview");
    assert!(preview.contains(&edge));
    assert!(browser.host.measured_page_holes_for(&tab).is_empty());
    browser.update(cx, |_, window, _| window.simulate_popup_room(None));
    browser.redraw(cx);
    assert_cutout(&browser, cx, &tab, "pane-drop-preview");
    with_room(&browser, cx);
    browser.redraw(cx);
    assert_eq!(browser.drawn(cx, "pane-drop-preview"), preview);
    assert!(browser.host.measured_page_holes_for(&tab).is_empty());
    browser.keys(cx, "escape");
    browser.redraw(cx);
    motion_clock::advance(DROP_PREVIEW_FADE * 2);
    browser.redraw(cx);
    assert!(browser.bounds(cx, "pane-drop-preview").is_none());
    assert!(browser.state().split_of(tab.as_str()).is_none());
}

#[gpui::test]
fn a_native_page_exposes_the_entire_split_target_until_drop(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    for strip in [false, true] {
        let browser = native_browser(cx);
        let tab = browser.active();
        let source = browser.new_tab(cx, "https://page.test/");
        let from = if strip {
            browser.set_tab_layout(cx, TabLayout::Top);
            browser.settle_strip(cx);
            "strip-tab"
        } else {
            browser.settle_rows(cx);
            "tab-row"
        };
        let row = browser.drawn(cx, tab_selector(from, &source));
        let page = lift_onto_page(&browser, cx, row.center());
        if strip {
            assert_cutout(&browser, cx, &source, "strip-drag-ghost");
        }
        let edge = point(page.left() + px(24.), page.center().y);
        move_tab(&browser, cx, edge);
        assert!(browser.host.measured_page_holes_for(&source).is_empty());
        motion_clock::advance(DROP_PREVIEW_FADE * 2);
        browser.redraw(cx);
        assert_cutout(&browser, cx, &source, "pane-drop-preview");
        assert!(browser.bounds(cx, "tab-drag-card").is_none());
        assert!(browser.bounds(cx, "strip-drag-ghost").is_none());
        move_tab(&browser, cx, page.center());
        motion_clock::advance(PILL_SETTLE + CARD_MORPH + DROP_PREVIEW_FADE);
        browser.redraw(cx);
        let ghost = if strip {
            "strip-drag-ghost"
        } else {
            "tab-drag-card"
        };
        assert_cutout(&browser, cx, &source, ghost);
        assert_stationary_drag_stays_exposed(&browser, cx, &source);
        move_tab(&browser, cx, edge);
        browser
            .visual(cx)
            .simulate_mouse_up(edge, MouseButton::Left, Modifiers::none());
        browser.settle_split_motion(cx);
        assert_eq!(
            browser.state().split_of(tab.as_str()).unwrap().tab_ids(),
            [source, tab]
        );
        assert!(browser.bounds(cx, "pane-drop-preview").is_none());
        assert!(browser.host.measured_page_holes().is_empty());
    }
}

#[gpui::test]
fn dragging_the_only_tab_over_its_page_keeps_the_picture_without_offering_a_split(
    cx: &mut TestAppContext,
) {
    let _clock = SteppedClock::start();
    let browser = native_browser(cx);
    let tab = browser.active();
    browser.settle_rows(cx);
    let row = browser.drawn(cx, tab_selector("tab-row", &tab));
    let page = lift_onto_page(&browser, cx, row.center());
    motion_clock::advance(PILL_SETTLE + CARD_MORPH);
    let edge = point(page.left() + px(24.), page.center().y);
    move_tab(&browser, cx, edge);
    assert!(browser.drawn(cx, "tab-drag-card").contains(&edge));
    assert_cutout(&browser, cx, &tab, "tab-drag-card");
    assert!(browser.bounds(cx, "pane-drop-preview").is_none());
    browser
        .visual(cx)
        .simulate_mouse_up(edge, MouseButton::Left, Modifiers::none());
    browser.redraw(cx);
    assert_eq!(browser.active(), tab);
    assert_eq!(browser.state().windows.len(), 1);
    assert!(browser.host.measured_page_holes_for(&tab).is_empty());
}

fn split_browser(cx: &mut TestAppContext) -> (Browser, TabId, TabId) {
    let browser = Browser::open_with(cx, |host| host.enable_page_slots());
    browser.patch(
        cx,
        ardia_state::settings::SettingsPatch::new()
            .set("addressBar", "toolbar")
            .set("pageFrame", 12),
    );
    let left = browser.active();
    let right = browser.new_tab(cx, "https://right.test/");
    browser.split_tabs(
        cx,
        vec![left.clone(), right.clone()],
        Orientation::Horizontal,
    );
    browser.activate_tab(cx, &left);
    browser.settle_split_motion(cx);
    (browser, left, right)
}

#[gpui::test]
fn dragging_a_pane_exposes_its_picture_then_the_swap_target_on_native_pages(
    cx: &mut TestAppContext,
) {
    let _clock = SteppedClock::start();
    let (browser, left, right) = split_browser(cx);
    let start = browser
        .drawn(cx, tab_selector("toolbar-pane-split", &left))
        .center();
    let from = browser.drawn(cx, tab_selector("pane", &left)).center();
    let to = browser.drawn(cx, tab_selector("pane", &right)).center();
    browser
        .visual(cx)
        .simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    move_tab(&browser, cx, from);
    assert_cutout(&browser, cx, &left, "pane-drag-button");
    motion_clock::advance(PILL_SETTLE + CARD_MORPH);
    browser.redraw(cx);
    assert_cutout(&browser, cx, &left, "tab-drag-card");
    move_tab(&browser, cx, to);
    motion_clock::advance(DROP_PREVIEW_FADE * 2);
    browser.redraw(cx);
    assert_cutout(&browser, cx, &right, "pane-drop-preview");
    assert!(browser.bounds(cx, "tab-drag-card").is_none());
    browser.keys(cx, "escape");
    browser.redraw(cx);
    assert!(browser.host.measured_page_holes().is_empty());
    assert_eq!(
        browser.state().split_of(left.as_str()).unwrap().tab_ids(),
        [left, right]
    );
}

#[gpui::test]
fn a_pane_drag_tracks_motion_and_release_before_the_next_frame(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    for release in [false, true] {
        let (browser, left, right) = split_browser(cx);
        let start = browser
            .drawn(cx, tab_selector("toolbar-pane-split", &left))
            .center();
        let from = browser.drawn(cx, tab_selector("pane", &left)).center();
        let to = browser.drawn(cx, tab_selector("pane", &right)).center();
        cx.update_window(browser.handle.into(), |_, window, cx| {
            window.dispatch_event(
                MouseDownEvent {
                    position: start,
                    button: MouseButton::Left,
                    click_count: 1,
                    first_mouse: false,
                    modifiers: Modifiers::none(),
                }
                .to_platform_input(),
                cx,
            );
            window.dispatch_event(
                MouseMoveEvent {
                    position: from,
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Modifiers::none(),
                }
                .to_platform_input(),
                cx,
            );
            if release {
                window.dispatch_event(
                    MouseUpEvent {
                        position: to,
                        button: MouseButton::Left,
                        click_count: 1,
                        modifiers: Modifiers::none(),
                    }
                    .to_platform_input(),
                    cx,
                );
                assert!(crate::content::pane_drag::current(window, cx).is_none());
            }
        })
        .unwrap();
        browser.redraw(cx);
        if release {
            browser.settle_split_motion(cx);
            assert_eq!(
                browser.state().split_of(left.as_str()).unwrap().tab_ids(),
                [right, left]
            );
        } else {
            motion_clock::advance(PILL_SETTLE + CARD_MORPH);
            browser.redraw(cx);
            assert_cutout(&browser, cx, &left, "tab-drag-card");
            browser.keys(cx, "escape");
            browser.redraw(cx);
        }
        assert!(browser.host.measured_page_holes().is_empty());
    }
}
