use super::*;

type Frames = Vec<(TabId, Rect)>;
type Holes = Vec<(TabId, ardia_engine::PageHole)>;

pub(super) fn hand_over(
    state: &BrowserState,
    window: &WindowId,
    live: &[(TabId, EngineTabId)],
    mut frames: Frames,
    mut holes: Holes,
) -> (Frames, Holes) {
    if let Some((old, new)) = successor(state, window, live, &frames) {
        for tab in frames
            .iter_mut()
            .map(|(tab, _)| tab)
            .chain(holes.iter_mut().map(|(tab, _)| tab))
            .filter(|tab| **tab == old)
        {
            *tab = new.clone();
        }
    }
    (frames, holes)
}

fn successor(
    state: &BrowserState,
    window: &WindowId,
    live: &[(TabId, EngineTabId)],
    frames: &[(TabId, Rect)],
) -> Option<(TabId, TabId)> {
    let is_live = |tab: &TabId| live.iter().any(|(id, _)| id == tab);
    let [(old, _)] = frames else {
        return None;
    };
    let shown = shown_tabs(state, state.window(window.as_str())?);
    let [new] = shown.as_slice() else {
        return None;
    };
    if is_live(old) || !is_live(new) {
        return None;
    }
    let arriving = state.tab(new.as_str())?;
    let same_profile = state
        .tab(old.as_str())
        .is_none_or(|leaving| leaving.profile_id == arriving.profile_id);
    (same_profile && ardia_ui::InternalPage::of(&arriving.url).is_none())
        .then(|| (old.clone(), new.clone()))
}
