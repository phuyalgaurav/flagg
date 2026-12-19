use std::mem::discriminant;

use eframe::egui::{
    self, Id, Margin, RichText, Role, Stroke, UiBuilder, Vec2, ViewportCommand, WidgetInfo,
};

use crate::{
    activity_account,
    catalog::{ArtStore, Catalog},
    entry_home, games_catalog, route_session, settings_support,
    state::{
        AccountSubPage, Action, AppState, COMPACT_WIDTH_BREAKPOINT, GamesSubPage, Page,
        RoutingPhase,
    },
    theme::{
        IconKind, NoticeTone, SP_SM, SP_XS, TextWeight, ThemeTokens, notice_banner,
        paint_flagg_mark, paint_focus_ring, paint_icon, primary_button, secondary_button,
        status_pill, wrapped_status_pill,
    },
};

const HEADER_HEIGHT: f32 = 54.0;
const SIDEBAR_WIDTH_COMPACT: f32 = 176.0;
const SIDEBAR_WIDTH_STANDARD: f32 = 218.0;

/// Renders the complete desktop window shell (54px custom header bar, left nav rail, modals, and active screen).
pub fn render(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let viewport_width = ui.ctx().content_rect().width();
    let compact = state.ui.compact_layout || viewport_width < COMPACT_WIDTH_BREAKPOINT;

    render_header_bar(ui, state, art, theme, actions);

    if state.auth_flow.is_signed_in() {
        let rail_width = if compact {
            SIDEBAR_WIDTH_COMPACT
        } else {
            SIDEBAR_WIDTH_STANDARD
        };
        egui::Panel::left("flagg_sidebar")
            .resizable(false)
            .exact_size(rail_width)
            .frame(
                egui::Frame::new()
                    .fill(theme.sidebar_bg)
                    .stroke(Stroke::new(1.0, theme.border))
                    .inner_margin(Margin::symmetric(14, 22)),
            )
            .show(ui, |ui| render_sidebar(ui, state, theme, actions));
    }

    let pad_x: i8 = if compact { 18 } else { 36 };
    let pad_y: i8 = if compact { 16 } else { 30 };
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme.canvas_bg)
                .inner_margin(Margin::symmetric(pad_x, pad_y)),
        )
        .show(ui, |ui| {
            let screen = active_screen_id(state);
            let progress = screen_progress(ui.ctx(), screen, theme.animations_enabled);
            egui::ScrollArea::vertical()
                .id_salt(screen)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if state.auth_flow.is_signed_in() {
                        let width = ui.available_width().min(1240.0);
                        if width >= 850.0 {
                            ui.spacing_mut().item_spacing.y = 18.0;
                            ui.spacing_mut().interact_size.y = 44.0;
                            ui.spacing_mut().button_padding = Vec2::new(16.0, 10.0);
                        }
                        ui.set_max_width(width);
                    }
                    if state.ui.quit_disconnect_pending {
                        notice_banner(
                            ui,
                            theme,
                            NoticeTone::Warning,
                            "Disconnecting before exit",
                            "Stopping your active Flagg route cleanly before closing.",
                        );
                        ui.add_space(SP_SM);
                    }
                    if let Some(message) = &state.ui.notice_banner {
                        render_dismissible_notice(ui, theme, message, actions);
                        ui.add_space(SP_SM);
                    }
                    if progress < 1.0 {
                        let eased = progress;
                        ui.add_space(18.0 * (1.0 - eased));
                        ui.multiply_opacity(0.35 + 0.65 * eased);
                    }
                    dispatch_active_screen(ui, state, catalog, art, theme, actions);
                });
        });

    if state.ui.quit_confirm_open {
        render_quit_confirm_modal(ui.ctx(), state, theme, actions);
    }
}

fn showing_live_session(state: &AppState) -> bool {
    state.ui.page == Page::Games
        && state.ui.games_subpage == GamesSubPage::RouteWorkflow
        && (state.routing.phase == RoutingPhase::DirectSession
            || state.routing.phase.is_connected_forwarding())
}

fn active_screen_id(state: &AppState) -> Id {
    let root = Id::unique("flagg_screen");
    if !state.auth_flow.is_signed_in() {
        return root.with(discriminant(&state.auth_flow));
    }

    let section = root.with(state.ui.page);
    match state.ui.page {
        Page::Home => section,
        Page::Games => {
            let page = section.with(discriminant(&state.ui.games_subpage));
            match state.ui.games_subpage {
                GamesSubPage::Library | GamesSubPage::FullCatalog => page,
                GamesSubPage::RouteWorkflow if showing_live_session(state) => {
                    page.with("live").with(state.routing.attempt_id)
                }
                _ => page.with(state.selection.game_id.as_deref()),
            }
        }
        Page::Activity => section.with(&state.ui.activity_subpage),
        Page::Account => section.with(&state.ui.account_subpage),
    }
}

fn screen_progress(ctx: &egui::Context, screen: Id, animated: bool) -> f32 {
    let now = ctx.input(|input| input.time);
    let progress = ctx.data_mut(|data| {
        let current = data.get_temp_mut_or(Id::unique("flagg_screen_transition"), (screen, None));
        if current.0 != screen {
            *current = (screen, animated.then_some(now));
        }
        if !animated {
            current.1 = None;
        }
        current.1.map_or(1.0, |started| {
            ((now - started) / 0.34).clamp(0.0, 1.0) as f32
        })
    });
    if !animated {
        return 1.0;
    }
    if progress < 1.0 {
        ctx.request_repaint();
    }
    egui::emath::easing::cubic_out(progress)
}

fn render_header_bar(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    egui::Panel::top("flagg_header")
        .resizable(false)
        .exact_size(HEADER_HEIGHT)
        .frame(
            egui::Frame::new()
                .fill(theme.window_bg)
                .stroke(Stroke::new(1.0, theme.border))
                .inner_margin(Margin::symmetric(14, 6)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                paint_flagg_mark(ui, art.flagg_mark(), 18.0, theme);
                ui.label(
                    RichText::new("Flagg")
                        .size(theme.font_size(14.0))
                        .semibold()
                        .color(theme.ink),
                );
                if state.auth_flow.is_signed_in() && !showing_live_session(state) {
                    ui.label(
                        RichText::new("·")
                            .size(theme.font_size(13.0))
                            .color(theme.dim),
                    );
                    let (tone, badge_label) = header_route_badge(state);
                    status_pill(ui, theme, tone, badge_label);
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if chrome_icon_button(ui, theme, IconKind::Close, "Close Flagg", true).clicked()
                    {
                        actions.push(Action::RequestCloseWindow);
                    }
                    if chrome_icon_button(
                        ui,
                        theme,
                        IconKind::Maximize,
                        "Maximize or restore window",
                        false,
                    )
                    .clicked()
                    {
                        toggle_maximize(ui.ctx());
                    }
                    if chrome_icon_button(ui, theme, IconKind::Minimize, "Minimize window", false)
                        .clicked()
                    {
                        actions.push(Action::SetMinimized(true));
                        ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
                    }
                    let (_, drag) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), HEADER_HEIGHT - 14.0),
                        egui::Sense::CLICK | egui::Sense::DRAG,
                    );
                    if drag.double_clicked() {
                        toggle_maximize(ui.ctx());
                    } else if drag.drag_started() {
                        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
                    }
                });
            });
        });
}

fn toggle_maximize(ctx: &egui::Context) {
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
}

fn chrome_icon_button(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    icon: IconKind,
    label: &str,
    danger_hover: bool,
) -> egui::Response {
    let size = Vec2::new(28.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let hover = theme.animate(ui.ctx(), resp.id.with("hover"), resp.hovered());
    let press = theme.animate(
        ui.ctx(),
        resp.id.with("press"),
        resp.is_pointer_button_down_on(),
    );
    let fill = if danger_hover {
        theme.danger_bg
    } else {
        theme.raised
    };
    ui.painter()
        .rect_filled(rect, 6.0, fill.gamma_multiply(hover * (1.0 - 0.16 * press)));
    let color = theme.muted.lerp_to_gamma(
        if danger_hover {
            theme.danger
        } else {
            theme.ink
        },
        hover,
    );
    let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(14.0));
    paint_icon(ui.painter(), icon_rect, icon, color, 1.8);
    paint_focus_ring(ui, theme, &resp, 6.0);
    resp
}

fn header_route_badge(state: &AppState) -> (NoticeTone, &'static str) {
    let phase = state.routing.phase;
    match phase {
        RoutingPhase::DirectSession => (NoticeTone::Info, "Direct session"),
        RoutingPhase::Connected | RoutingPhase::GameOpened => {
            (NoticeTone::Success, "Relay connected")
        }
        RoutingPhase::DuringRecheck => (NoticeTone::Info, "Rechecking relay"),
        RoutingPhase::LowBalance => (NoticeTone::Warning, "Relay · Low time"),
        RoutingPhase::Ready => (NoticeTone::Success, phase.label()),
        RoutingPhase::Degraded
        | RoutingPhase::Reconnecting
        | RoutingPhase::ServiceUnavailable
        | RoutingPhase::Exhausted
        | RoutingPhase::AccessDenied => (NoticeTone::Danger, phase.label()),
        RoutingPhase::PermissionRequired
        | RoutingPhase::SetupDeclined
        | RoutingPhase::NoEvidence => (NoticeTone::Warning, phase.label()),
        _ => (NoticeTone::Info, phase.label()),
    }
}

fn render_sidebar(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    ui.spacing_mut().item_spacing.y = 6.0;
    ui.label(
        RichText::new("WORKSPACE")
            .size(theme.font_size(10.0))
            .semibold()
            .color(theme.dim),
    );
    ui.add_space(2.0);
    for page in Page::ALL {
        let selected = state.ui.page == page;
        let icon = match page {
            Page::Home => IconKind::Home,
            Page::Games => IconKind::Games,
            Page::Activity => IconKind::Activity,
            Page::Account => IconKind::Account,
        };
        if nav_rail_item(ui, theme, page.label(), icon, selected).clicked() {
            actions.push(Action::Navigate(page));
        }
    }

    ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
        egui::Frame::new()
            .fill(theme.inner_surface)
            .stroke(Stroke::new(1.0, theme.border))
            .corner_radius(10)
            .inner_margin(Margin::symmetric(8, 12))
            .show(ui, |ui| {
                // The footer allocates upward from the bottom of the rail.
                ui.set_min_width(ui.available_width());
                let showing_live_session = showing_live_session(state);
                if !showing_live_session
                    && (state.routing.phase.is_session_active()
                        || state.routing.phase == RoutingPhase::DirectSession)
                    && secondary_button(ui, theme, "View session", Some(IconKind::Arrow)).clicked()
                {
                    actions.push(Action::OpenCurrentSession);
                }
                ui.label(
                    RichText::new(format!(
                        "{} · {}",
                        state.account.plan_label(),
                        state.account.remaining_display()
                    ))
                    .size(theme.font_size(11.5))
                    .color(theme.muted),
                );
                if !showing_live_session {
                    let (tone, label) = header_route_badge(state);
                    wrapped_status_pill(ui, theme, tone, label);
                }
                ui.label(
                    RichText::new("This PC")
                        .size(theme.font_size(13.0))
                        .semibold()
                        .color(theme.ink),
                );
            });
    });
}

fn nav_rail_item(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    label: &str,
    icon: IconKind,
    selected: bool,
) -> egui::Response {
    let width = ui.available_width();
    let desired = Vec2::new(width, 48.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, selected, label));

    let hover = theme.animate(ui.ctx(), resp.id.with("hover"), resp.hovered());
    let selection = theme.animate(ui.ctx(), resp.id.with("selection"), selected);
    let fill = theme
        .raised
        .gamma_multiply(hover)
        .lerp_to_gamma(theme.soft_accent_bg, selection);
    let stroke = Stroke::new(1.0, theme.soft_accent_border.gamma_multiply(selection));
    ui.painter()
        .rect(rect, 8.0, fill, stroke, eframe::egui::StrokeKind::Inside);

    let emphasis = (selection * 0.82 + hover * 0.18).clamp(0.0, 1.0);
    let fg = theme.ink.lerp_to_gamma(theme.accent, selection);
    let inset = 4.0 * hover + 3.0 * selection;
    if selection > 0.01 {
        let marker = egui::Rect::from_center_size(
            egui::pos2(rect.left() + 2.0, rect.center().y),
            Vec2::new(3.0, 26.0 * selection),
        );
        ui.painter().rect_filled(marker, 2.0, theme.accent);
    }
    let icon_color = theme.muted.lerp_to_gamma(theme.accent, emphasis);
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 18.0 + inset, rect.center().y),
        Vec2::splat(15.0),
    );
    paint_icon(ui.painter(), icon_rect, icon, icon_color, 1.8);

    let text_rect = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 36.0 + inset, rect.top()),
        egui::pos2(rect.right() - 10.0, rect.bottom()),
    );
    ui.scope_builder(UiBuilder::new().max_rect(text_rect), |ui| {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(label)
                        .size(theme.font_size(15.0))
                        .semibold()
                        .color(fg),
                )
                .selectable(false),
            );
        });
    });

    paint_focus_ring(ui, theme, &resp, 8.0);
    resp
}

fn render_dismissible_notice(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    message: &str,
    actions: &mut Vec<Action>,
) {
    notice_banner(ui, theme, NoticeTone::Info, "Notice", message);
    ui.add_space(4.0);
    if secondary_button(ui, theme, "Dismiss notice", Some(IconKind::Close)).clicked() {
        actions.push(Action::DismissNotice);
    }
}

fn dispatch_active_screen(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    if !state.auth_flow.is_signed_in() {
        entry_home::show(ui, state, catalog, art, theme, actions);
        return;
    }

    match state.ui.page {
        Page::Home => entry_home::show(ui, state, catalog, art, theme, actions),
        Page::Games => {
            if state.ui.games_subpage == GamesSubPage::RouteWorkflow {
                route_session::show(ui, state, catalog, art, theme, actions);
            } else {
                games_catalog::show(ui, state, catalog, art, theme, actions);
            }
        }
        Page::Activity => activity_account::show(ui, state, catalog, art, theme, actions),
        Page::Account => {
            if is_settings_support_subpage(&state.ui.account_subpage) {
                settings_support::show(ui, state, catalog, art, theme, actions);
            } else {
                activity_account::show(ui, state, catalog, art, theme, actions);
            }
        }
    }
}

fn is_settings_support_subpage(subpage: &AccountSubPage) -> bool {
    matches!(
        subpage,
        AccountSubPage::Settings
            | AccountSubPage::Appearance
            | AccountSubPage::Accessibility
            | AccountSubPage::Tray
            | AccountSubPage::Support
            | AccountSubPage::ServiceStatus
            | AccountSubPage::Diagnostics
            | AccountSubPage::UpdateAndRepair
    )
}

fn render_quit_confirm_modal(
    context: &egui::Context,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    egui::Modal::new(egui::Id::unique("flagg_quit_confirm_modal"))
        .frame(
            egui::Frame::new()
                .fill(theme.surface)
                .stroke(Stroke::new(1.5, theme.border))
                .corner_radius(12)
                .inner_margin(Margin::same(20)),
        )
        .show(context, |ui| {
            ui.set_max_width(420.0);
            ui.label(
                RichText::new("Disconnect and quit Flagg?")
                    .size(theme.font_size(18.0))
                    .semibold()
                    .color(theme.ink),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("An active Flagg routing session is running on this PC.")
                    .size(theme.font_size(14.0))
                    .semibold()
                    .color(theme.ink),
            );
            ui.add_space(SP_XS);
            let detail = if state.account.active_pass() {
                "Quitting disconnects your active Flagg route. With a paid pass, you can also keep the route running in the system tray."
            } else {
                "Quitting ends your active Flagg route so game traffic returns to your direct connection."
            };
            ui.label(
                RichText::new(detail)
                    .size(theme.font_size(13.0))
                    .color(theme.muted),
            );
            ui.add_space(SP_SM);
            ui.horizontal_wrapped(|ui| {
                if primary_button(
                    ui,
                    theme,
                    "Quit and disconnect",
                    Some(IconKind::Close),
                )
                .clicked()
                {
                    actions.push(Action::ConfirmQuitAndDisconnect);
                }
                if state.account.active_pass()
                    && secondary_button(ui, theme, "Keep in tray", Some(IconKind::Minimize))
                        .clicked()
                {
                    actions.push(Action::MinimizeToTray);
                }
                if secondary_button(ui, theme, "Cancel", None).clicked() {
                    actions.push(Action::CancelQuitConfirm);
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape};

    fn render_headless_on(
        context: &egui::Context,
        state: &AppState,
        catalog: &Catalog,
        art: &ArtStore,
        size: Vec2,
        events: Vec<Event>,
    ) -> (egui::FullOutput, Vec<Action>) {
        crate::theme::install_fonts(context);
        crate::theme::configure(context, &state.preferences, state.ui.minimized);
        let tokens = ThemeTokens::from_preferences(&state.preferences, state.ui.minimized);
        let mut actions = Vec::new();
        let mut out = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ui| render(ui, state, catalog, art, &tokens, &mut actions),
        );
        out.textures_delta.clear();
        (out, actions)
    }

    fn render_headless(
        state: &AppState,
        catalog: &Catalog,
        art: &ArtStore,
        size: Vec2,
        events: Vec<Event>,
    ) -> (egui::FullOutput, Vec<Action>) {
        let context = egui::Context::default();
        render_headless_on(&context, state, catalog, art, size, events)
    }

    fn visit_rects(shape: &Shape, visit: &mut impl FnMut(&egui::epaint::RectShape)) {
        match shape {
            Shape::Rect(rect) => visit(rect),
            Shape::Vec(shapes) => {
                for shape in shapes {
                    visit_rects(shape, visit);
                }
            }
            _ => {}
        }
    }

    fn text_center(output: &egui::FullOutput, needle: &str) -> Option<Pos2> {
        fn find(shape: &Shape, needle: &str, exact: bool) -> Option<Pos2> {
            match shape {
                Shape::Text(text) => {
                    let matched = if exact {
                        text.galley.text() == needle
                    } else {
                        text.galley.text().contains(needle)
                    };
                    matched.then(|| text.pos + text.galley.rect.center().to_vec2())
                }
                Shape::Vec(shapes) => shapes.iter().find_map(|shape| find(shape, needle, exact)),
                _ => None,
            }
        }
        output
            .shapes
            .iter()
            .find_map(|shape| find(&shape.shape, needle, true))
            .or_else(|| {
                output
                    .shapes
                    .iter()
                    .find_map(|shape| find(&shape.shape, needle, false))
            })
    }

    #[test]
    fn renders_all_146_figma_frames_without_horizontal_text_clipping() {
        fn clipped_text(shape: &Shape, clip: Rect) -> Option<&str> {
            match shape {
                Shape::Text(text) => {
                    let bounds = text.galley.rect.translate(text.pos.to_vec2());
                    // Allow minor pixel overhang from font rounding. The window
                    // scrolls vertically, so only check the horizontal edges.
                    (bounds.intersects(clip)
                        && (bounds.left() < clip.left() - 2.0
                            || bounds.right() > clip.right() + 2.0))
                        .then(|| text.galley.text())
                }
                Shape::Vec(shapes) => shapes.iter().find_map(|shape| clipped_text(shape, clip)),
                _ => None,
            }
        }

        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let frames = AppState::all_figma_frame_keys();
        assert_eq!(frames.len(), 146);
        let mut failures = Vec::new();
        for frame_key in frames {
            let mut state = AppState::from_frame_key(frame_key)
                .unwrap_or_else(|| panic!("missing frame state for {frame_key}"));
            for size in [
                Vec2::new(960.0, 680.0),
                Vec2::new(1040.0, 800.0),
                Vec2::new(1200.0, 800.0),
            ] {
                state.preferences.window_size = [size.x, size.y];
                for larger_text in [false, true] {
                    state.preferences.larger_text = larger_text;
                    let (output, _) = render_headless(&state, &catalog, &art, size, vec![]);
                    assert!(
                        !output.shapes.is_empty(),
                        "{frame_key} at {size:?} produced no shapes"
                    );
                    if let Some(text) = output
                        .shapes
                        .iter()
                        .find_map(|clipped| clipped_text(&clipped.shape, clipped.clip_rect))
                    {
                        failures.push(format!(
                            "{frame_key} at {size:?} (larger text: {larger_text}): {text:?}"
                        ));
                    }
                }
            }
        }
        assert!(
            failures.is_empty(),
            "Clipped text:\n{}",
            failures.join("\n")
        );
    }

    #[test]
    fn settings_and_route_panels_do_not_overlap_at_larger_text_sizes() {
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        for frame in ["appearance", "customTheme", "compactReady", "exhausted"] {
            for width in [960.0, 1040.0, 1200.0] {
                let mut state = AppState::from_frame_key(frame).unwrap();
                state.preferences.window_size = [width, 800.0];
                state.preferences.larger_text = true;
                let theme = ThemeTokens::from_preferences(&state.preferences, false);
                let (output, _) =
                    render_headless(&state, &catalog, &art, Vec2::new(width, 800.0), vec![]);
                let mut panels = Vec::new();
                for painted in &output.shapes {
                    visit_rects(&painted.shape, &mut |rect| {
                        if rect.stroke.width > 0.0
                            && rect.rect.width() > 200.0
                            && rect.rect.height() > 40.0
                            && (rect.fill == theme.surface || rect.fill == theme.inner_surface)
                        {
                            panels.push(rect.rect);
                        }
                    });
                }
                assert!(
                    panels.len() >= 2,
                    "{frame} at {width}px should render both panels"
                );
                for (index, first) in panels.iter().enumerate() {
                    for second in &panels[index + 1..] {
                        if first.contains_rect(*second) || second.contains_rect(*first) {
                            continue;
                        }
                        let overlap = first.intersect(*second);
                        assert!(
                            overlap.width() <= 1.5 || overlap.height() <= 1.5,
                            "{frame} at {width}px: {first:?} and {second:?} overlap by {overlap:?}",
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn home_cards_fit_at_the_layout_breakpoint_and_with_larger_text() {
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        for frame in ["home", "home30", "homeOffline", "paid", "compactHome"] {
            for width in [960.0, 1039.0, 1040.0, 1200.0] {
                for larger_text in [false, true] {
                    let mut state = AppState::from_frame_key(frame).unwrap();
                    state.preferences.window_size = [width, 800.0];
                    state.preferences.larger_text = larger_text;
                    let context = egui::Context::default();
                    let size = Vec2::new(width, 800.0);
                    render_headless_on(&context, &state, &catalog, &art, size, vec![]);
                    let (output, _) =
                        render_headless_on(&context, &state, &catalog, &art, size, vec![]);
                    let theme = ThemeTokens::from_preferences(&state.preferences, false);
                    let mut checked_cards = 0;
                    for clipped in &output.shapes {
                        visit_rects(&clipped.shape, &mut |card| {
                            if card.fill == theme.surface
                                && card.rect.height() >= 64.0
                                && card.rect.intersects(clipped.clip_rect)
                            {
                                checked_cards += 1;
                                assert!(
                                    card.rect.right() <= clipped.clip_rect.right() + 1.0,
                                    "{frame} at {width}px (larger text: {larger_text}) has a card outside the viewport: {:?}, clip {:?}",
                                    card.rect,
                                    clipped.clip_rect,
                                );
                            }
                        });
                    }
                    assert!(
                        checked_cards > 0,
                        "{frame} at {width}px had no visible cards"
                    );
                }
            }
        }
    }

    #[test]
    fn live_session_controls_and_telemetry_fit_the_full_shell() {
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        for (key, reading) in [
            ("live", "138 packets"),
            ("directSession", "Flagg service response"),
            ("degraded", "Connection degraded"),
            (
                "duringRecheck",
                "Checking the Windows tunnel and relay authorization.",
            ),
        ] {
            for size in [Vec2::new(960.0, 680.0), Vec2::new(1200.0, 800.0)] {
                let mut state = AppState::from_frame_key(key).unwrap();
                state.preferences.window_size = [size.x, size.y];
                state.preferences.larger_text = true;
                let (out, _) = render_headless(&state, &catalog, &art, size, vec![]);
                let reading_pos =
                    text_center(&out, reading).unwrap_or_else(|| panic!("missing {reading}"));
                let telemetry_pos = text_center(&out, "Live telemetry").expect("live telemetry");
                let disconnect_pos = text_center(&out, "Disconnect").expect("disconnect");
                assert!(text_center(&out, "View session").is_none());
                assert!(disconnect_pos.y < telemetry_pos.y);
                assert!(telemetry_pos.y < reading_pos.y || key == "degraded");
                assert!(reading_pos.y < size.y && reading_pos.x < size.x);
            }
        }
    }

    #[test]
    fn screen_transitions_finish_and_respect_reduced_motion() {
        let context = egui::Context::default();
        let mut state = AppState::from_frame_key("home").unwrap();
        let mut opacity = 0.0;
        let render = |time, state: &AppState, opacity: &mut f32| {
            let mut output = context.run_ui(
                RawInput {
                    time: Some(time),
                    ..Default::default()
                },
                |ui| {
                    *opacity = screen_progress(
                        ui.ctx(),
                        active_screen_id(state),
                        !state.preferences.reduced_motion,
                    );
                },
            );
            output.textures_delta.clear();
        };
        render(0.0, &state, &mut opacity);
        assert_eq!(opacity, 1.0);

        state.apply(Action::Navigate(Page::Games));
        render(1.0, &state, &mut opacity);
        assert_eq!(opacity, 0.0);
        render(1.08, &state, &mut opacity);
        assert!((0.0..1.0).contains(&opacity));
        render(1.36, &state, &mut opacity);
        assert_eq!(opacity, 1.0);

        state.preferences.reduced_motion = true;
        state.apply(Action::Navigate(Page::Account));
        render(2.0, &state, &mut opacity);
        assert_eq!(opacity, 1.0);
    }

    #[test]
    fn minimum_window_supports_offline_navigation_and_search() {
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let mut state = AppState::from_frame_key("home").unwrap();
        let size = Vec2::new(960.0, 680.0);
        let screen = Rect::from_min_size(Pos2::ZERO, size);

        let (home_out, _) = render_headless(&state, &catalog, &art, size, vec![]);
        let games_nav = text_center(&home_out, "Games").expect("left nav must include Games");
        assert!(screen.contains(games_nav));
        let footer_title = text_center(&home_out, "This PC").expect("sidebar status title");
        let footer_balance = text_center(&home_out, "Free tier · 42 min").expect("sidebar balance");
        assert!(footer_title.y > size.y - 150.0 && footer_title.y < footer_balance.y);

        let context = egui::Context::default();
        crate::theme::install_fonts(&context);
        crate::theme::configure(&context, &state.preferences, false);
        let tokens = ThemeTokens::from_preferences(&state.preferences, false);
        let mut collected = Vec::new();
        for events in [
            vec![],
            vec![
                Event::PointerMoved(games_nav),
                Event::PointerButton {
                    pos: games_nav,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            vec![Event::PointerButton {
                pos: games_nav,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        ] {
            let mut out = context.run_ui(
                RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| render(ui, &state, &catalog, &art, &tokens, &mut collected),
            );
            out.textures_delta.clear();
        }
        for act in collected {
            state.apply(act);
        }
        assert_eq!(state.ui.page, Page::Games);

        state.apply(Action::SetSearchQuery("Apex Legends".into()));
        let (lib_out, _) = render_headless(&state, &catalog, &art, size, vec![]);
        let apex_center = text_center(&lib_out, "Apex Legends").expect("Apex Legends visible");
        assert!(screen.contains(apex_center));
        assert!(text_center(&lib_out, "Dota 2").is_none());

        state.apply(Action::SetSearchQuery("does not match a game".into()));
        let (empty_out, _) = render_headless(&state, &catalog, &art, size, vec![]);
        assert!(text_center(&empty_out, "No games found").is_some());
    }

    #[test]
    fn shell_highlights_owning_section_and_handles_close_confirmation_and_tray() {
        let catalog = Catalog::bundled();
        let art = ArtStore::default();

        // Appearance subpage stays inside Account section cleanly.
        let appearance_state = AppState::from_frame_key("appearance").unwrap();
        assert_eq!(appearance_state.ui.page, Page::Account);
        let (appearance_out, _) = render_headless(
            &appearance_state,
            &catalog,
            &art,
            Vec2::new(1200.0, 800.0),
            vec![],
        );
        assert!(text_center(&appearance_out, "Account").is_some());
        assert!(text_center(&appearance_out, "Appearance").is_some());

        // Closing while active without tray consent opens Quit & Disconnect confirmation modal.
        let mut live_free = AppState::from_frame_key("live").unwrap();
        let effects = live_free.apply(Action::RequestCloseWindow);
        assert!(effects.is_empty());
        assert!(live_free.ui.quit_confirm_open);
        let modal_ctx = egui::Context::default();
        let _ = render_headless_on(
            &modal_ctx,
            &live_free,
            &catalog,
            &art,
            Vec2::new(1200.0, 800.0),
            vec![],
        );
        let (modal_out, _) = render_headless_on(
            &modal_ctx,
            &live_free,
            &catalog,
            &art,
            Vec2::new(1200.0, 800.0),
            vec![],
        );
        assert!(text_center(&modal_out, "Disconnect and quit Flagg?").is_some());
        assert!(text_center(&modal_out, "Quit and disconnect").is_some());

        // Idle trayAllowed closes immediately; active paid pass + tray opt-in minimizes to tray.
        let mut idle_tray = AppState::from_frame_key("trayAllowed").unwrap();
        assert!(
            idle_tray
                .apply(Action::RequestCloseWindow)
                .contains(&crate::state::SideEffect::ExitProcess)
        );
        let mut paid_live = AppState::from_frame_key("live").unwrap();
        paid_live.account.entitlement = crate::state::EntitlementState::PaidPass {
            plan_name: "Monthly pass".into(),
            days_total: 30,
            expires_at_label: "30 days".into(),
            remaining_hours: 720,
        };
        paid_live.preferences.keep_paid_route_in_tray = true;
        let tray_effects = paid_live.apply(Action::RequestCloseWindow);
        assert!(tray_effects.contains(&crate::state::SideEffect::MinimizeWindowToTray));
    }
}
