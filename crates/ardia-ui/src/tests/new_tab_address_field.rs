use ardia_state::TabId;
use ardia_state::settings::SettingsPatch;
use gpui::TestAppContext;

use super::support::{Browser, apply_settings_and_redraw};
use crate::content::toolbar::FIELD_MIN_WIDTH;
use crate::mock::HostCall;
use crate::omnibox::frame::Variant;

fn new_tab(cx: &mut TestAppContext, placement: &str) -> (Browser, TabId) {
    let browser = Browser::open(cx);
    apply_settings_and_redraw(
        &browser,
        cx,
        SettingsPatch::new()
            .set("addressBar", "toolbar")
            .set("commandBarPlacement", placement),
    );
    let tab = browser.new_tab(cx, "");
    browser.redraw(cx);
    (browser, tab)
}

fn bar(browser: &Browser, cx: &mut TestAppContext) -> (Variant, String) {
    browser.redraw(cx);
    browser.view(cx, |view| {
        assert!(view.panel.is_open());
        (view.panel.variant, view.panel.typed().to_owned())
    })
}

#[gpui::test]
fn the_address_on_a_new_tab_searches_from_the_toolbar(cx: &mut TestAppContext) {
    let (browser, tab) = new_tab(cx, "field");
    let tabs = browser.tab_count();
    assert_eq!(bar(&browser, cx), (Variant::Hero, String::new()));
    let field = browser.drawn(cx, "url-field");
    browser.click(cx, "url-field");
    assert_eq!(bar(&browser, cx), (Variant::Panel, String::new()));
    let panel = browser.drawn(cx, "command-panel");
    let card = browser.drawn(cx, "ntp-bar");
    assert!(panel.top() <= field.top() && panel.bottom() > field.bottom());
    assert!(panel.left() <= field.left() && panel.right() >= field.right());
    assert!(
        panel.top() < card.top(),
        "the middle card stays where it was"
    );
    browser.typed(cx, "https://ardia.dev/");
    assert_eq!(bar(&browser, cx).0, Variant::Panel);
    browser.keys(cx, "enter");
    assert!(browser.host.calls().iter().any(|call| {
        matches!(call, HostCall::Navigate { tab: loaded, input, .. }
            if *loaded == tab && input.contains("ardia.dev"))
    }));
    assert_eq!(browser.tab_count(), tabs, "the page opens in the same tab");
}

#[gpui::test]
fn the_sidebar_address_on_a_new_tab_searches_from_the_sidebar(cx: &mut TestAppContext) {
    let (browser, _) = new_tab(cx, "field");
    browser.patch(cx, SettingsPatch::new().set("addressBar", "sidebar"));
    browser.redraw(cx);
    assert_eq!(bar(&browser, cx).0, Variant::Hero);
    browser.click(cx, "arc-address");
    assert_eq!(bar(&browser, cx), (Variant::Dropdown, String::new()));
    browser.keys(cx, "escape");
    assert_eq!(bar(&browser, cx).0, Variant::Hero);
}

#[gpui::test]
fn leaving_the_toolbar_search_gives_the_middle_card_its_text_back(cx: &mut TestAppContext) {
    let (browser, _) = new_tab(cx, "field");
    browser.typed(cx, "draft");
    browser.click(cx, "url-field");
    assert_eq!(bar(&browser, cx), (Variant::Panel, String::new()));
    browser.keys(cx, "escape");
    assert_eq!(bar(&browser, cx), (Variant::Hero, "draft".to_owned()));
}

#[gpui::test]
fn the_middle_card_and_the_address_key_still_use_the_middle_card(cx: &mut TestAppContext) {
    let (browser, _) = new_tab(cx, "field");
    browser.click(cx, "ntp-bar");
    assert_eq!(bar(&browser, cx).0, Variant::Hero);
    browser.keys(cx, "cmd-l");
    assert_eq!(bar(&browser, cx).0, Variant::Hero);
}

#[gpui::test]
fn an_address_set_to_open_in_the_centre_uses_the_middle_card(cx: &mut TestAppContext) {
    let (browser, _) = new_tab(cx, "centredOnClick");
    browser.click(cx, "url-field");
    assert_eq!(bar(&browser, cx).0, Variant::Hero);
}

#[gpui::test]
fn the_new_tab_address_never_crowds_the_toolbar_buttons(cx: &mut TestAppContext) {
    let (browser, _) = new_tab(cx, "field");
    let mut drawn = 0;
    for width in [ardia_theme::layout::MIN_WINDOW_WIDTH, 700.0, 900.0, 1400.0] {
        cx.simulate_window_resize(
            browser.handle.into(),
            gpui::size(gpui::px(width), gpui::px(600.0)),
        );
        browser.redraw(cx);
        let Some(field) = browser.bounds(cx, "url-field") else {
            continue;
        };
        drawn += 1;
        assert!(field.size.width >= gpui::px(FIELD_MIN_WIDTH), "{width} pt");
        let reload = browser.drawn(cx, "toolbar-reload");
        assert!(reload.right() <= field.left(), "{width} pt");
        for button in ["toolbar-bookmarks", "toolbar-extensions"] {
            if let Some(button) = browser.bounds(cx, button) {
                assert!(field.right() <= button.left(), "{width} pt");
            }
        }
    }
    assert!(drawn >= 2, "roomy toolbars show the address");
}
