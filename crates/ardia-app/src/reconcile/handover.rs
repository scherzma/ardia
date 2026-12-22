use super::*;

type Frames = Vec<(TabId, Rect)>;
type Holes = Vec<(TabId, ardia_engine::PageHole)>;

pub(super) fn hand_over(
    state: &BrowserState,
    window: &WindowId,
    live: &[(TabId, EngineTabId)],
    mut frames: Frames,
    mut holes: Holes,
) -> (Frames, Holes, Option<Rect>) {
    let mut taken_over = None;
    if let Some((old, new, frame)) = successor(state, window, live, &frames) {
        taken_over = Some(frame);
        for tab in frames
            .iter_mut()
            .map(|(tab, _)| tab)
            .chain(holes.iter_mut().map(|(tab, _)| tab))
            .filter(|tab| **tab == old)
        {
            *tab = new.clone();
        }
    }
    (frames, holes, taken_over)
}

fn successor(
    state: &BrowserState,
    window: &WindowId,
    live: &[(TabId, EngineTabId)],
    frames: &[(TabId, Rect)],
) -> Option<(TabId, TabId, Rect)> {
    let is_live = |tab: &TabId| live.iter().any(|(id, _)| id == tab);
    let [(old, frame)] = frames else {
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
        .then(|| (old.clone(), new.clone(), *frame))
}

pub(super) fn held_frame(
    taken_over: Option<Rect>,
    gone: &[EngineTabId],
    placed: &HashMap<EngineTabId, SlotPlacement>,
) -> Option<Rect> {
    let leaves = |tab| placed.get(tab).is_some_and(SlotPlacement::is_visible);
    taken_over.filter(|_| gone.iter().any(leaves))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_window_is_held_only_while_its_old_page_leaves() {
        let frame = Rect::new(10.0, 20.0, 800.0, 600.0);
        let [old, new] = [1, 2].map(|raw| EngineTabId::from_raw(raw).expect("a tab id"));
        let at = |tab| HashMap::from([(tab, SlotPlacement::Placed(SlotTarget::from(frame)))]);
        assert_eq!(held_frame(Some(frame), &[old], &at(old)), Some(frame));
        assert_eq!(held_frame(None, &[old], &at(old)), None);
        assert_eq!(
            held_frame(Some(frame), &[], &at(new)),
            None,
            "a second pass before the interface has drawn finds the new page in place"
        );
    }
}
