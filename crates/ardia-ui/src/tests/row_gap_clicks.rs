use gpui::{Modifiers, MouseButton, TestAppContext, point, px};

use super::support::{Browser, order, tab_selector};

#[gpui::test]
fn a_press_between_two_rows_picks_the_nearer_one_at_once(cx: &mut TestAppContext) {
    let browser = Browser::open(cx);
    for site in ["one", "two", "three"] {
        browser.new_tab(cx, &format!("https://{site}.test/"));
    }
    browser.settle_rows(cx);
    let tabs = order(&browser);
    let mut rows: Vec<_> = tabs
        .iter()
        .map(|tab| (tab.clone(), browser.drawn(cx, tab_selector("tab-row", tab))))
        .collect();
    rows.sort_by(|a, b| a.1.top().partial_cmp(&b.1.top()).expect("rows have places"));
    let (above, below) = (rows[0].clone(), rows[1].clone());
    let elsewhere = rows[2].0.clone();
    assert!(
        below.1.top() > above.1.bottom(),
        "the rows have a gap between them"
    );
    let gap = below.1.top() - above.1.bottom();
    for (expected, y) in [
        (&above.0, above.1.bottom() + px(0.25)),
        (&above.0, above.1.bottom() + gap / 2.0),
        (&below.0, below.1.top() - px(0.25)),
    ] {
        browser.activate_tab(cx, &elsewhere);
        browser.redraw(cx);
        let at = point(above.1.center().x, y);
        let mut visual = browser.visual(cx);
        visual.simulate_mouse_move(at, None, Modifiers::none());
        visual.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        visual.run_until_parked();
        assert_eq!(
            &browser.active(),
            expected,
            "a press at {y:?} picks the row beside it before the button comes up"
        );
        browser
            .visual(cx)
            .simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        browser.redraw(cx);
    }
}
