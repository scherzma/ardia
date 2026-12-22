use ardia_state::windows::{CommandBarPlacementState, CommandBarState, NewTabTarget};
use ardia_state::{Action, TabId, Topics};
use gpui::{Context, Window};

use super::BrowserWindowView;
use crate::content::toolbar::{is_new_tab_page, shows_extension_new_tab_page};

impl BrowserWindowView {
    pub(super) fn open_panel_at_address(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let placement =
            crate::omnibox::hero::click_placement(self.state.settings.command_bar_placement, false);
        let open_bar = self.panel.is_open() && !self.panel.is_hero();
        if open_bar || placement != CommandBarPlacementState::Field {
            self.open_panel(false, None, window, cx);
            return;
        }
        self.extension_paste.cancel();
        self.ui.new_tab_bar_unasked = false;
        self.raise_panel(false, None, Some(placement), None, window, cx);
    }

    pub(super) fn shown_hero(&self) -> Option<TabId> {
        crate::omnibox::hero::hero_shown_beside(&self.state, self.window_id.as_str(), |tab| {
            self.host.new_tab_shown(tab)
        })
    }

    pub(super) fn raise_panel(
        &mut self,
        new_tab: bool,
        text: Option<String>,
        chosen: Option<CommandBarPlacementState>,
        aimed: Option<NewTabTarget>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let active = if new_tab {
            self.active_tab()
        } else {
            self.page_focus_target()
        };
        let extension_home = active
            .as_ref()
            .and_then(|tab| self.host.extension_new_tab_page(&self.window_id, &tab.id));
        let initial = text.unwrap_or_else(|| match (&active, new_tab) {
            (Some(tab), false)
                if !is_new_tab_page(Some(tab))
                    && !shows_extension_new_tab_page(Some(tab), extension_home.as_deref()) =>
            {
                tab.url.clone()
            }
            _ => String::new(),
        });
        let placement = if new_tab || active.as_ref().is_some_and(|tab| tab.live.peek) {
            CommandBarPlacementState::Centred
        } else {
            chosen.unwrap_or_else(|| self.placement_for_active())
        };
        let empty_card = active
            .as_ref()
            .filter(|t| self.state.is_empty_card_tab(t))
            .map(|t| t.id.clone());
        let target = new_tab.then(|| match (aimed, self.shown_hero().or(empty_card)) {
            (Some(aimed), _) => aimed,
            (None, Some(tab)) if active.as_ref().is_some_and(|t| t.pin.is_none()) => {
                NewTabTarget::Into(tab)
            }
            _ => NewTabTarget::List,
        });
        let keep_sidebar = !self.sidebar_field && !self.panel.is_open() && self.ui.menu.is_none();
        self.ui.menu = None;
        if !self.panel.is_open() {
            let label = match (&target, &placement) {
                (Some(_), _) => "new_tab",
                (None, CommandBarPlacementState::Centred) => "centred",
                (None, CommandBarPlacementState::Field) => "field",
            };
            ardia_telemetry::capture(
                "command_bar_opened",
                serde_json::Map::from_iter([("placement".to_owned(), serde_json::json!(label))]),
            );
        }
        let request = CommandBarState {
            open: true,
            initial_text: initial.clone(),
            new_tab: target.clone(),
            placement: placement.clone(),
        };
        self.last_bar = Some(request.clone());
        self.host.dispatch(Action::SetCommandBar {
            window: self.window_id.clone(),
            state: request,
        });
        self.prepare_panel(initial, target, placement, window, cx);
        self.peek_focus = self.shown_peek_focus();
        let (revision, next) = self.host.store().current();
        let draw = self.command_draw(keep_sidebar, revision, &next, cx);
        self.apply_store(next, revision, Topics::CHROME, draw, window, cx);
    }
}
