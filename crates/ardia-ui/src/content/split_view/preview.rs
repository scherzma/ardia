use gpui::{App, IntoElement, ParentElement, Styled, Window, div, prelude::*};

use super::{DROP_PREVIEW_PRIORITY, DROP_PREVIEW_RADIUS, Landing, PaneDropSide};
use crate::content::web_slot::{PageSlots, page_hole_shell};
use crate::primitives::icons::icon;
use crate::primitives::pane_frame::PaneFrame;
use crate::primitives::tokens::space;
use crate::scale::px;
use crate::window::layout::Rect;
use crate::window::page_overlays::{HudShape, NOTICE_HEIGHT, hud_plate};

pub(in crate::content) fn drop_preview(
    frame: PaneFrame,
    area: Rect,
    (rect, side, stacked): Landing,
    appear: f32,
    window: &Window,
    cx: &App,
) -> gpui::Deferred {
    let corners = if side.fills_pane() {
        frame.corners(area, rect, 0.0)
    } else {
        gpui::Corners::all(DROP_PREVIEW_RADIUS)
    };
    let preview = div()
        .id("pane-drop-preview")
        .debug_selector(|| "pane-drop-preview".into())
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.w))
        .h(px(rect.h))
        .rounded_tl(px(corners.top_left))
        .rounded_tr(px(corners.top_right))
        .rounded_bl(px(corners.bottom_left))
        .rounded_br(px(corners.bottom_right))
        .bg(gpui::Rgba {
            r: 18.0 / 255.0,
            g: 20.0 / 255.0,
            b: 28.0 / 255.0,
            a: 0.58,
        })
        .border(px(1.5))
        .border_color(
            crate::primitives::theme_bridge::hsla(ardia_theme::tokens::SPECULAR)
                .opacity(crate::primitives::tokens::opacity::NEAR_OPAQUE),
        )
        .shadow(crate::window::page_overlays::hud_shadows(true))
        .flex()
        .items_center()
        .justify_center()
        .child(drop_label(rect, side, stacked));
    let preview = preview.opacity(appear);
    let layer = if appear > 0.0
        && PageSlots::current(window).is_some()
        && cx.compositor_name() != crate::window::WAYLAND_COMPOSITOR
    {
        let radius = corners
            .top_left
            .min(corners.top_right)
            .min(corners.bottom_left)
            .min(corners.bottom_right);
        gpui::deferred(page_hole_shell(preview, radius)).beyond_window()
    } else {
        gpui::deferred(preview)
    };
    layer.with_priority(DROP_PREVIEW_PRIORITY)
}

fn drop_label(rect: Rect, side: PaneDropSide, stacked: bool) -> impl IntoElement {
    let ink = crate::primitives::theme_bridge::hsla(ardia_theme::tokens::SPECULAR);
    let labelled = rect.w >= 96.0 && rect.h >= 40.0;
    let content = div()
        .h(px(NOTICE_HEIGHT))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(space::M))
        .px(px(if labelled { space::L } else { space::S }))
        .child(icon(side.glyph(stacked), 16., ink))
        .when(labelled, |this| {
            this.child(
                crate::primitives::tokens::typography::TextRole::Label
                    .apply(div())
                    .min_w_0()
                    .truncate()
                    .text_color(ink)
                    .child(side.label(rect.w < 160.0)),
            )
        });
    hud_plate(HudShape::Capsule, NOTICE_HEIGHT, true)
        .id("pane-drop-label")
        .debug_selector(|| "pane-drop-label".into())
        .max_w_full()
        .child(content)
}
