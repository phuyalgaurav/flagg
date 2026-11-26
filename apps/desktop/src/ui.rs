use eframe::egui::{
    self, Color32, Margin, RichText, Role, Stroke, UiBuilder, Vec2, ViewportCommand, WidgetInfo,
};

use crate::{
    activity_account,
    catalog::{ArtStore, Catalog},
    entry_home, games_catalog, route_session, settings_support,
    state::{
        AccountSubPage, Action, AppState, GamesSubPage, Page, RoutingPhase, format_duration_short,
    },
    theme::{
        IconKind, NoticeTone, SP_SM, SP_XS, ThemeTokens, notice_banner, paint_flagg_mark,
        paint_focus_ring, paint_icon, primary_button, secondary_button, status_pill,
    },
};

const COMPACT_WIDTH_BREAKPOINT: f32 = 1040.0;
const HEADER_HEIGHT: f32 = 44.0;
const SIDEBAR_WIDTH_COMPACT: f32 = 176.0;
const SIDEBAR_WIDTH_STANDARD: f32 = 196.0;

/// Renders the complete desktop window shell (44px custom header bar, left nav rail, modals, and active screen).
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

    render_header_bar(ui, state, art, theme, compact, actions);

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
                    .inner_margin(Margin::symmetric(12, 16)),
            )
            .show(ui, |ui| render_sidebar(ui, state, theme, actions));
    }

    let pad_x: i8 = if compact { 18 } else { 28 };
    let pad_y: i8 = if compact { 16 } else { 22 };
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme.canvas_bg)
                .inner_margin(Margin::symmetric(pad_x, pad_y)),
        )
        .show(ui, |ui| {
            let scroll_id = (
                state.auth_flow.is_signed_in(),
                state.ui.page.label(),
                format!("{:?}", state.ui.games_subpage),
                format!("{:?}", state.ui.activity_subpage),
                format!("{:?}", state.ui.account_subpage),
                state.selection.game_id.as_deref(),
            );
            egui::ScrollArea::vertical()
                .id_salt(scroll_id)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_max_width(ui.available_width().min(980.0));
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
                    dispatch_active_screen(ui, state, catalog, art, theme, actions);
                });
        });

    if state.ui.quit_confirm_open {
        render_quit_confirm_modal(ui.ctx(), state, theme, actions);
    }
}

fn render_header_bar(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    compact: bool,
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
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                paint_flagg_mark(ui, art.flagg_mark(), 18.0, theme);
                ui.label(
                    RichText::new("Flagg")
                        .size(theme.font_size(14.0))
                        .strong()
                        .color(theme.ink),
                );
                if state.auth_flow.is_signed_in() {
                    ui.label(
                        RichText::new("·")
                            .size(theme.font_size(13.0))
                            .color(theme.dim),
                    );
                    let (tone, badge_label) = header_route_badge(state);
                    status_pill(ui, theme, tone, &badge_label);
                    if !compact && state.ui.compact_layout {
                        status_pill(ui, theme, NoticeTone::Info, "Compact");
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if chrome_icon_button(ui, theme, IconKind::Close, "Close Flagg", true).clicked()
                    {
                        actions.push(Action::RequestCloseWindow);
                    }
                    let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
                    if chrome_icon_button(
                        ui,
                        theme,
                        IconKind::Maximize,
                        "Maximize or restore window",
                        false,
                    )
                    .clicked()
                    {
                        ui.ctx()
                            .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
                    }
                    if chrome_icon_button(ui, theme, IconKind::Minimize, "Minimize window", false)
                        .clicked()
                    {
                        actions.push(Action::SetMinimized(true));
                        ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
                    }
                });
            });
        });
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
    if resp.hovered() {
        let fill = if danger_hover {
            theme.danger_bg
        } else {
            theme.raised
        };
        ui.painter().rect_filled(rect, 6.0, fill);
    }
    let color = if danger_hover && resp.hovered() {
        theme.danger
    } else {
        theme.muted
    };
    let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(14.0));
    paint_icon(ui.painter(), icon_rect, icon, color, 1.8);
    paint_focus_ring(ui, theme, &resp, 6.0);
    resp
}

fn header_route_badge(state: &AppState) -> (NoticeTone, String) {
    if let Some(session) = &state.routing.active_session {
        let tone = match state.routing.phase {
            RoutingPhase::Degraded | RoutingPhase::Reconnecting => NoticeTone::Danger,
            RoutingPhase::LowBalance => NoticeTone::Warning,
            _ => NoticeTone::Success,
        };
        let label = format!(
            "{} · {} ({})",
            state.routing.phase.label(),
            session.game_name,
            format_duration_short(session.elapsed_seconds)
        );
        return (tone, label);
    }
    let tone = match state.routing.phase {
        RoutingPhase::Ready | RoutingPhase::Connected => NoticeTone::Success,
        RoutingPhase::Measuring | RoutingPhase::Starting | RoutingPhase::InstallingService => {
            NoticeTone::Info
        }
        RoutingPhase::Degraded
        | RoutingPhase::Reconnecting
        | RoutingPhase::ServiceUnavailable
        | RoutingPhase::Exhausted
        | RoutingPhase::AccessDenied => NoticeTone::Danger,
        RoutingPhase::PermissionRequired
        | RoutingPhase::SetupDeclined
        | RoutingPhase::LowBalance
        | RoutingPhase::NoEvidence => NoticeTone::Warning,
        _ => NoticeTone::Info,
    };
    (tone, state.routing.phase.label().to_owned())
}

fn render_sidebar(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    ui.spacing_mut().item_spacing.y = 6.0;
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
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(
                    RichText::new("This PC")
                        .size(theme.font_size(13.0))
                        .strong()
                        .color(theme.ink),
                );
                ui.add_space(4.0);
                let (tone, _) = header_route_badge(state);
                status_pill(ui, theme, tone, state.routing.phase.label());
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "{} · {}",
                        state.account.plan_label(),
                        state.account.remaining_display()
                    ))
                    .size(theme.font_size(11.5))
                    .color(theme.muted),
                );
                if state.routing.phase.is_session_active() {
                    ui.add_space(6.0);
                    if secondary_button(ui, theme, "View live route", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::Navigate(Page::Games));
                    }
                }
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
    let desired = Vec2::new(width, 38.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Tab, true, label));

    let fill = if selected {
        theme.soft_accent_bg
    } else if resp.hovered() {
        theme.raised
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if selected {
        Stroke::new(1.0, theme.soft_accent_border)
    } else {
        Stroke::NONE
    };
    ui.painter()
        .rect(rect, 8.0, fill, stroke, eframe::egui::StrokeKind::Inside);

    let fg = if selected { theme.accent } else { theme.ink };
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 18.0, rect.center().y),
        Vec2::splat(15.0),
    );
    paint_icon(
        ui.painter(),
        icon_rect,
        icon,
        if selected { theme.accent } else { theme.muted },
        1.8,
    );

    let text_rect = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 34.0, rect.top()),
        egui::pos2(rect.right() - 10.0, rect.bottom()),
    );
    ui.scope_builder(UiBuilder::new().max_rect(text_rect), |ui| {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(label)
                        .size(theme.font_size(13.5))
                        .strong()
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
                    .strong()
                    .color(theme.ink),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("An active Flagg routing session is running on this PC.")
                    .size(theme.font_size(14.0))
                    .strong()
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
    fn renders_all_146_figma_frames_cleanly_at_desktop_and_compact_sizes() {
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let mut rendered = 0usize;
        for frame_key in AppState::all_figma_frame_keys() {
            let state = AppState::from_frame_key(frame_key)
                .unwrap_or_else(|| panic!("missing frame state for {frame_key}"));
            for size in [Vec2::new(1200.0, 800.0), Vec2::new(960.0, 680.0)] {
                let (out, _actions) = render_headless(&state, &catalog, &art, size, vec![]);
                assert!(
                    !out.shapes.is_empty(),
                    "frame {frame_key} at {size:?} produced no shapes"
                );
            }
            rendered += 1;
        }
        assert_eq!(rendered, 146);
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
