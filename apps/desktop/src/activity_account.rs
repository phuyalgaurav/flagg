use eframe::egui::{
    self, Align, Color32, CornerRadius, CursorIcon, Layout, Margin, Rect, RichText, Role, Sense,
    Shape, Stroke, Vec2, WidgetInfo,
};

use crate::{
    catalog::{ArtStore, ArtVariant, Catalog},
    state::{
        AccessCheckState, AccountSnapshot, AccountSubPage, Action, ActivityFilters,
        ActivitySubPage, ActivityTab, AppState, CheckOutcome, DeviceRemovalState, EntitlementState,
        Page, PathMetrics, RouteCheckRecord, RouteComparisonSnapshot, SessionOutcome,
        SessionRecord, TrendDays, WEBSITE_ACCOUNT_URL, WEBSITE_PLANS, WEBSITE_PRICING_URL,
        WebsiteHandoffState, format_duration_short, game_region_label,
    },
    theme::{
        IconKind, NoticeTone, SP_MD, SP_SM, SP_XS, TextWeight, ThemeTokens, card_heading,
        empty_state_card, game_cover, ghost_link, inner_card, notice_banner, page_heading,
        paint_focus_ring, paint_icon, primary_button, primary_button_enabled, secondary_button,
        section_card, status_pill,
    },
};

/// Renders all Section 04 (Activity & reports) and Section 05 (Account, passes & devices) surfaces.
pub fn show(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    // Guard against parent containers calling `set_max_width(980)` wider than compact viewports.
    let visible_w = (ui.clip_rect().right() - ui.cursor().left()).max(220.0);
    if ui.available_width() > visible_w + 1.0 {
        ui.set_max_width(visible_w);
    }
    match state.ui.page {
        Page::Activity => show_activity(ui, state, catalog, art, theme, actions),
        Page::Account => show_account(ui, state, theme, actions),
        _ => {}
    }
}

fn show_activity(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    match &state.ui.activity_subpage {
        ActivitySubPage::List => show_activity_list(ui, state, catalog, art, theme, actions),
        ActivitySubPage::RouteCheckReport { check_id } => {
            show_route_check_report(ui, state, art, theme, check_id, actions);
        }
        ActivitySubPage::SessionReport { session_id } => {
            show_session_report(ui, state, art, theme, session_id, actions);
        }
    }
}

fn show_account(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    match &state.ui.account_subpage {
        AccountSubPage::Overview => show_account_overview(ui, state, theme, actions),
        AccountSubPage::Passes => show_passes(ui, state, theme, actions),
        AccountSubPage::WebAccount => show_web_account(ui, theme, actions),
        AccountSubPage::WebsiteHandoff => show_website_handoff(ui, state, theme, actions),
        AccountSubPage::RestoreAccess => show_restore_access(ui, state, theme, actions),
        AccountSubPage::SwitchAccount => show_switch_account(ui, state, theme, actions),
        AccountSubPage::Devices => show_devices(ui, state, theme, false, actions),
        AccountSubPage::DeviceLimit => show_devices(ui, state, theme, true, actions),
        AccountSubPage::RemoveDevice { device_id } => {
            show_remove_device(ui, state, theme, device_id, actions);
        }
        AccountSubPage::DeviceRemoved => show_device_removed(ui, state, theme, actions),
        AccountSubPage::SessionLimit => show_session_limit(ui, state, theme, actions),
        AccountSubPage::SignOutConfirm => show_sign_out_confirm(ui, state, theme, actions),
        _ => show_account_overview(ui, state, theme, actions),
    }
}

// ============================================================================
// Section 04 · Activity, Filters, and Drilldown Reports
// ============================================================================

fn show_activity_list(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let truly_empty = state.activity.sessions.is_empty() && state.activity.checks.is_empty();
    if truly_empty {
        page_heading(
            ui,
            theme,
            "Activity",
            "See which games you played with Flagg and what your connection checks found.",
        );
        empty_state_card(
            ui,
            theme,
            IconKind::Clock,
            "No sessions yet",
            "Choose a game and run a route check to get started.",
            Some(("Browse games", Action::Navigate(Page::Games))),
            None,
            actions,
        );
        return;
    }

    let subtitle = match state.activity.tab {
        ActivityTab::Sessions => "See how much time you played with Flagg.",
        ActivityTab::Checks => "See what Flagg measured before you played.",
        ActivityTab::All => "Your play time with Flagg and saved connection checks.",
    };
    header_row(
        ui,
        theme,
        "Activity",
        subtitle,
        None,
        state.activity.is_sample_data,
        actions,
    );

    let filters = &state.activity.filters;
    let filtered_sessions: Vec<&SessionRecord> = state
        .activity
        .sessions
        .iter()
        .filter(|s| session_matches_filters(s, filters))
        .collect();
    let filtered_checks: Vec<&RouteCheckRecord> = state
        .activity
        .checks
        .iter()
        .filter(|c| check_matches_filters(c, filters))
        .collect();

    render_activity_summary_tiles(
        ui,
        theme,
        state.activity.tab,
        &filtered_sessions,
        &filtered_checks,
    );
    ui.add_space(SP_MD);

    render_activity_tabs(ui, theme, state.activity.tab, actions);
    ui.add_space(SP_SM);

    render_activity_filters(ui, theme, state, catalog, actions);
    ui.add_space(SP_MD);

    match state.activity.tab {
        ActivityTab::Sessions => {
            render_sessions_card(ui, theme, art, &filtered_sessions, filters, actions);
        }
        ActivityTab::Checks => {
            render_checks_card(ui, theme, art, &filtered_checks, filters, actions);
        }
        ActivityTab::All => {
            if filtered_sessions.is_empty() && filtered_checks.is_empty() {
                render_filtered_empty(ui, theme, filters, actions);
            } else {
                if !filtered_sessions.is_empty() {
                    render_sessions_card(ui, theme, art, &filtered_sessions, filters, actions);
                    ui.add_space(SP_MD);
                }
                if !filtered_checks.is_empty() {
                    render_checks_card(ui, theme, art, &filtered_checks, filters, actions);
                }
            }
        }
    }
}

fn render_activity_summary_tiles(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    tab: ActivityTab,
    sessions: &[&SessionRecord],
    checks: &[&RouteCheckRecord],
) {
    match tab {
        ActivityTab::Checks => {
            let total = checks.len();
            let flagg_rec = checks
                .iter()
                .filter(|c| c.outcome == CheckOutcome::FlaggReady)
                .count();
            let direct_rec = checks
                .iter()
                .filter(|c| c.outcome == CheckOutcome::DirectBest)
                .count();
            metric_tiles_row(
                ui,
                theme,
                &[
                    ("Route checks", total.to_string(), true),
                    ("Flagg routes found", flagg_rec.to_string(), false),
                    ("Usual connection kept", direct_rec.to_string(), false),
                ],
            );
        }
        ActivityTab::Sessions | ActivityTab::All => {
            let total_secs: u32 = sessions.iter().filter_map(|s| s.forwarded_seconds).sum();
            let total_label = if total_secs == 0 {
                "0 min".into()
            } else {
                format_duration_short(total_secs)
            };
            let unique_games = sessions
                .iter()
                .map(|s| s.game_id.as_str())
                .collect::<std::collections::HashSet<_>>()
                .len();
            metric_tiles_row(
                ui,
                theme,
                &[
                    ("Time with Flagg", total_label, true),
                    ("Completed sessions", sessions.len().to_string(), false),
                    ("Games played", unique_games.to_string(), false),
                ],
            );
        }
    }
}

fn render_activity_tabs(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    active: ActivityTab,
    actions: &mut Vec<Action>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = SP_MD;
        for (tab, label) in [
            (ActivityTab::Sessions, "Sessions"),
            (ActivityTab::Checks, "Route checks"),
            (ActivityTab::All, "All activity"),
        ] {
            let selected = active == tab;
            let text_color = if selected { theme.accent } else { theme.muted };
            let resp = ui.add(
                egui::Button::new(
                    RichText::new(label)
                        .size(theme.font_size(14.0))
                        .semibold()
                        .color(text_color),
                )
                .frame(false)
                .min_size(Vec2::new(88.0, 36.0)),
            );
            resp.widget_info(|| WidgetInfo::labeled(Role::Tab, true, label));
            if selected {
                let bar = Rect::from_min_max(
                    egui::pos2(resp.rect.left(), resp.rect.bottom() - 3.0),
                    egui::pos2(resp.rect.right(), resp.rect.bottom()),
                );
                ui.painter().rect_filled(bar, 1.5, theme.accent);
            }
            paint_focus_ring(ui, theme, &resp, 4.0);
            if resp.clicked() {
                actions.push(Action::SetActivityTab(tab));
            }
        }
    });
    ui.separator();
}

fn render_activity_filters(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    state: &AppState,
    catalog: &Catalog,
    actions: &mut Vec<Action>,
) {
    let current = &state.activity.filters;
    let mut next = current.clone();
    let mut changed = false;

    inner_card(ui, theme, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(SP_XS, SP_XS);

            // Game filter
            let mut game_options: Vec<(String, String)> = catalog
                .games
                .iter()
                .map(|g| (g.id.clone(), g.name.clone()))
                .collect();
            for s in &state.activity.sessions {
                if !game_options.iter().any(|(id, _)| id == &s.game_id) {
                    game_options.push((s.game_id.clone(), s.game_name.clone()));
                }
            }
            for c in &state.activity.checks {
                if !game_options.iter().any(|(id, _)| id == &c.game_id) {
                    game_options.push((c.game_id.clone(), c.game_name.clone()));
                }
            }
            let selected_game_label = next
                .game_id
                .as_deref()
                .and_then(|id| {
                    game_options
                        .iter()
                        .find(|(gid, _)| gid == id)
                        .map(|(_, name)| name.as_str())
                })
                .unwrap_or("All games");
            let game_combo = egui::ComboBox::from_id_salt("activity_filter_game")
                .selected_text(format!("Game: {selected_game_label}"))
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(&mut next.game_id, None, "All games")
                        .changed()
                    {
                        changed = true;
                    }
                    for (id, name) in &game_options {
                        if ui
                            .selectable_value(&mut next.game_id, Some(id.clone()), name)
                            .changed()
                        {
                            changed = true;
                        }
                    }
                });
            game_combo
                .response
                .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Filter by game"));

            // Platform filter
            let platform_label = next.platform.as_deref().unwrap_or("All platforms");
            let platform_combo = egui::ComboBox::from_id_salt("activity_filter_platform")
                .selected_text(format!("Platform: {platform_label}"))
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(&mut next.platform, None, "All platforms")
                        .changed()
                    {
                        changed = true;
                    }
                    for plat in ["Windows", "Android", "iOS"] {
                        if ui
                            .selectable_value(&mut next.platform, Some(plat.into()), plat)
                            .changed()
                        {
                            changed = true;
                        }
                    }
                });
            platform_combo
                .response
                .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Filter by platform"));

            // Server region filter
            let region_label = next.game_region.as_deref().unwrap_or("All regions");
            let region_combo = egui::ComboBox::from_id_salt("activity_filter_region")
                .selected_text(format!("Server: {region_label}"))
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(&mut next.game_region, None, "All regions")
                        .changed()
                    {
                        changed = true;
                    }
                    for reg in ["Singapore", "Mumbai"] {
                        if ui
                            .selectable_value(&mut next.game_region, Some(reg.into()), reg)
                            .changed()
                        {
                            changed = true;
                        }
                    }
                });
            region_combo.response.widget_info(|| {
                WidgetInfo::labeled(Role::ComboBox, true, "Filter by game-server region")
            });

            // Status filter
            let status_label = next.status.as_deref().unwrap_or("All statuses");
            let status_combo = egui::ComboBox::from_id_salt("activity_filter_status")
                .selected_text(format!("Status: {status_label}"))
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(&mut next.status, None, "All statuses")
                        .changed()
                    {
                        changed = true;
                    }
                    for st in [
                        "Confirmed forwarding",
                        "Direct play",
                        "Interrupted",
                        "Provisional",
                        "Flagg ready",
                        "Direct connection",
                        "No result",
                        "Unavailable",
                    ] {
                        if ui
                            .selectable_value(&mut next.status, Some(st.into()), st)
                            .changed()
                        {
                            changed = true;
                        }
                    }
                });
            status_combo.response.widget_info(|| {
                WidgetInfo::labeled(Role::ComboBox, true, "Filter by route status")
            });

            // Date window (7d / 30d)
            for (days, label) in [(TrendDays::Days7, "7 days"), (TrendDays::Days30, "30 days")] {
                let selected = next.days == days;
                let resp = ui.add(
                    egui::Button::new(
                        RichText::new(label)
                            .size(theme.font_size(12.5))
                            .semibold()
                            .color(if selected { theme.accent } else { theme.ink }),
                    )
                    .fill(if selected {
                        theme.soft_accent_bg
                    } else {
                        theme.raised
                    })
                    .stroke(Stroke::new(
                        1.0,
                        if selected {
                            theme.soft_accent_border
                        } else {
                            theme.border
                        },
                    ))
                    .corner_radius(7)
                    .min_size(Vec2::new(64.0, 30.0)),
                );
                resp.widget_info(|| {
                    WidgetInfo::labeled(Role::Button, true, format!("Date range {label}"))
                });
                paint_focus_ring(ui, theme, &resp, 7.0);
                if resp.clicked() && next.days != days {
                    next.days = days;
                    changed = true;
                }
            }

            if *current != ActivityFilters::default()
                && secondary_button(ui, theme, "Clear filters", None).clicked()
            {
                next = ActivityFilters::default();
                changed = true;
            }
        });
    });

    if changed {
        actions.push(Action::SetActivityFilters(next));
    }
}

fn render_sessions_card(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    art: &ArtStore,
    sessions: &[&SessionRecord],
    filters: &ActivityFilters,
    actions: &mut Vec<Action>,
) {
    if sessions.is_empty() {
        render_filtered_empty(ui, theme, filters, actions);
        return;
    }

    section_card(ui, theme, |ui| {
        card_heading(
            ui,
            theme,
            IconKind::Activity,
            NoticeTone::Info,
            "Flagg sessions",
            None,
        );
        ui.add_space(SP_XS);

        for (idx, session) in sessions.iter().enumerate() {
            if idx > 0 {
                ui.separator();
            }
            let duration_text = session
                .forwarded_seconds
                .map(format_duration_short)
                .unwrap_or_else(|| "Unavailable".into());
            let metadata = format!(
                "{} · Server: {} · Relay: {} · {}",
                session.platform,
                session.game_region,
                session.relay_label,
                session.outcome.label()
            );
            let resp = activity_row(
                ui,
                theme,
                art,
                ("session_row", &session.id),
                &session.game_id,
                &session.game_name,
                &metadata,
                &duration_text,
                &session.started_label,
                session.outcome == SessionOutcome::Confirmed,
            );
            if resp.clicked() {
                actions.push(Action::OpenSessionReport(session.id.clone()));
            }
        }
    });
}

fn render_checks_card(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    art: &ArtStore,
    checks: &[&RouteCheckRecord],
    filters: &ActivityFilters,
    actions: &mut Vec<Action>,
) {
    if checks.is_empty() {
        render_filtered_empty(ui, theme, filters, actions);
        return;
    }

    section_card(ui, theme, |ui| {
        card_heading(
            ui,
            theme,
            IconKind::Signal,
            NoticeTone::Info,
            "Route checks",
            None,
        );
        ui.add_space(SP_XS);

        for (idx, check) in checks.iter().enumerate() {
            if idx > 0 {
                ui.separator();
            }
            let summary = match (
                check.comparison.direct.median_ms,
                check.comparison.flagg.as_ref().and_then(|f| f.median_ms),
            ) {
                (Some(d), Some(f)) => format!("{} · {d:.0} / {f:.0} ms", check.outcome.label()),
                _ => format!(
                    "{} · {}/{} replies",
                    check.outcome.label(),
                    check.comparison.direct.on_time_replies,
                    check.comparison.direct.sent
                ),
            };
            let metadata = format!(
                "{} · Server: {} · Relay: {}",
                check.platform, check.game_region, check.relay_label
            );
            let resp = activity_row(
                ui,
                theme,
                art,
                ("check_row", &check.id),
                &check.game_id,
                &check.game_name,
                &metadata,
                &summary,
                &check.measured_label,
                check.outcome == CheckOutcome::FlaggReady,
            );
            if resp.clicked() {
                actions.push(Action::OpenRouteCheckReport(check.id.clone()));
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn activity_row(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    art: &ArtStore,
    id_salt: (&str, &str),
    game_id: &str,
    game_name: &str,
    metadata: &str,
    primary_metric: &str,
    timestamp: &str,
    accent_metric: bool,
) -> egui::Response {
    let row_id = ui.make_persistent_id(id_salt);
    let bg_idx = ui.painter().add(Shape::Noop);
    let avail = ui.available_width();
    let compact_row = avail < 620.0;

    let frame_resp = egui::Frame::new()
        .corner_radius(8)
        .inner_margin(Margin::symmetric(8, 8))
        .show(ui, |ui| {
            ui.style_mut().interaction.selectable_labels = false;
            ui.set_min_width((avail - 16.0).max(160.0));
            ui.horizontal(|ui| {
                game_cover(
                    ui,
                    theme,
                    art,
                    game_id,
                    game_name,
                    Vec2::new(40.0, 28.0),
                    5,
                    ArtVariant::Cover,
                );
                ui.vertical(|ui| {
                    ui.set_max_width(if compact_row {
                        (avail - 100.0).max(120.0)
                    } else {
                        (avail * 0.45).max(160.0)
                    });
                    ui.label(
                        RichText::new(game_name)
                            .size(theme.font_size(13.5))
                            .semibold()
                            .color(theme.ink),
                    );
                    ui.label(
                        RichText::new(metadata)
                            .size(theme.font_size(12.0))
                            .color(theme.muted),
                    );
                    if compact_row {
                        ui.label(
                            RichText::new(format!("{primary_metric} · {timestamp}"))
                                .size(theme.font_size(12.0))
                                .semibold()
                                .color(if accent_metric {
                                    theme.accent
                                } else {
                                    theme.ink
                                }),
                        );
                    }
                });

                if !compact_row {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (chev_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                        paint_icon(ui.painter(), chev_rect, IconKind::Chevron, theme.dim, 1.5);
                        ui.add_space(SP_XS);
                        ui.label(
                            RichText::new(timestamp)
                                .size(theme.font_size(12.0))
                                .color(theme.muted),
                        );
                        ui.add_space(SP_MD);
                        ui.label(
                            RichText::new(primary_metric)
                                .size(theme.font_size(13.0))
                                .semibold()
                                .color(if accent_metric {
                                    theme.accent
                                } else {
                                    theme.ink
                                }),
                        );
                    });
                }
            });
        });

    let rect = frame_resp.response.rect;
    let resp = ui
        .interact(rect, row_id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let a11y_label = format!("{game_name}, {metadata}, {primary_metric}, {timestamp}");
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &a11y_label));
    if resp.hovered() {
        ui.painter()
            .set(bg_idx, Shape::rect_filled(rect, 8.0, theme.raised));
    }
    paint_focus_ring(ui, theme, &resp, 8.0);
    resp
}

fn render_filtered_empty(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    filters: &ActivityFilters,
    actions: &mut Vec<Action>,
) {
    let clear = if *filters != ActivityFilters::default() {
        Some((
            "Clear filters",
            Action::SetActivityFilters(ActivityFilters::default()),
        ))
    } else {
        Some(("Browse games", Action::Navigate(Page::Games)))
    };
    empty_state_card(
        ui,
        theme,
        IconKind::Search,
        "No matching activity",
        "No sessions or route checks match the active filters.",
        clear,
        None,
        actions,
    );
}

fn show_route_check_report(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    check_id: &str,
    actions: &mut Vec<Action>,
) {
    let Some(check) = state.activity.checks.iter().find(|c| c.id == check_id) else {
        header_row(
            ui,
            theme,
            "Route comparison",
            "Route check report",
            Some(("Back to activity", Action::BackToActivityList)),
            false,
            actions,
        );
        empty_state_card(
            ui,
            theme,
            IconKind::Info,
            "Route check not found",
            "This route check report is no longer available in your local activity list.",
            Some(("Back to activity", Action::BackToActivityList)),
            None,
            actions,
        );
        return;
    };

    let cmp = &check.comparison;
    let subtitle = format!(
        "{} · {} game server · Route check report",
        check.game_name, check.game_region
    );
    header_row(
        ui,
        theme,
        "Route comparison",
        &subtitle,
        Some(("Back to activity", Action::BackToActivityList)),
        check.is_sample_data || cmp.is_sample_data,
        actions,
    );

    let right_w = if state.is_compact() { 250.0 } else { 300.0 };
    two_column_responsive(
        ui,
        720.0,
        right_w,
        |ui| {
            render_paired_probe_report_card(ui, theme, cmp);
        },
        |ui| {
            render_report_game_card(
                ui,
                theme,
                art,
                &check.game_id,
                &check.game_name,
                &check.platform,
                Some((
                    if check.outcome == CheckOutcome::FlaggReady {
                        NoticeTone::Success
                    } else if check.outcome == CheckOutcome::DirectBest {
                        NoticeTone::Info
                    } else {
                        NoticeTone::Warning
                    },
                    check.outcome.label(),
                )),
            );
            ui.add_space(SP_SM);
            section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Cohort details")
                        .size(theme.font_size(16.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                key_value_row(
                    ui,
                    theme,
                    "Comparable target",
                    &cmp.comparable_target,
                    theme.ink,
                );
                key_value_row(
                    ui,
                    theme,
                    "Game server",
                    game_region_label(&cmp.game_region),
                    theme.ink,
                );
                key_value_row(ui, theme, "Relay", &check.relay_label, theme.ink);
                key_value_row(ui, theme, "Platform", &check.platform, theme.ink);
                key_value_row(
                    ui,
                    theme,
                    "Policy revision",
                    &cmp.policy_revision,
                    theme.ink,
                );
            });
        },
    );
}

fn show_session_report(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    session_id: &str,
    actions: &mut Vec<Action>,
) {
    let Some(session) = state.activity.sessions.iter().find(|s| s.id == session_id) else {
        header_row(
            ui,
            theme,
            "Session report",
            "Activity",
            Some(("Back to activity", Action::BackToActivityList)),
            false,
            actions,
        );
        empty_state_card(
            ui,
            theme,
            IconKind::Info,
            "Session report not found",
            "This session record is not in your current history.",
            Some(("Back to activity", Action::BackToActivityList)),
            None,
            actions,
        );
        return;
    };

    let subtitle = format!(
        "{} · {} game server",
        session.game_name, session.game_region
    );
    header_row(
        ui,
        theme,
        "Session report",
        &subtitle,
        Some(("Back to activity", Action::BackToActivityList)),
        session.is_sample_data,
        actions,
    );

    let right_w = if state.is_compact() { 250.0 } else { 300.0 };
    two_column_responsive(
        ui,
        720.0,
        right_w,
        |ui| {
            // Confirmed connected interval (distinct from pre-session check)
            section_card(ui, theme, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Session summary")
                            .size(theme.font_size(18.0))
                            .semibold()
                            .color(theme.ink),
                    );
                    let tone = match session.outcome {
                        SessionOutcome::Confirmed => NoticeTone::Success,
                        SessionOutcome::Direct => NoticeTone::Info,
                        SessionOutcome::Interrupted | SessionOutcome::Provisional => {
                            NoticeTone::Warning
                        }
                    };
                    status_pill(ui, theme, tone, session.outcome.label());
                });
                ui.label(
                    RichText::new(&session.interval_label)
                        .size(theme.font_size(12.5))
                        .color(theme.muted),
                );
                ui.add_space(SP_SM);

                let duration_display = session
                    .forwarded_seconds
                    .map(format_duration_short)
                    .unwrap_or_else(|| "Unavailable".into());
                metric_tiles_row(
                    ui,
                    theme,
                    &[
                        ("Confirmed forwarding", duration_display, true),
                        ("Game server", session.game_region.clone(), false),
                        ("Relay", session.relay_label.clone(), false),
                    ],
                );

                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                let (headline, note) = match session.outcome {
                    SessionOutcome::Confirmed => (
                        "Forwarding was confirmed for this connected interval.",
                        "This report tracks confirmed time forwarded through Flagg separately from any pre-session probe check.",
                    ),
                    SessionOutcome::Direct => (
                        "This session ran on your direct connection.",
                        "No time was forwarded through a Flagg relay during this match.",
                    ),
                    SessionOutcome::Interrupted => (
                        "Confirmed forwarding ended when the connection was interrupted.",
                        "Only confirmed forwarding intervals before disconnect are counted.",
                    ),
                    SessionOutcome::Provisional => (
                        "Forwarding confirmation is still reconciling.",
                        "Duration stays unavailable until confirmed forwarding intervals settle.",
                    ),
                };
                ui.label(
                    RichText::new(headline)
                        .size(theme.font_size(14.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.label(
                    RichText::new(note)
                        .size(theme.font_size(12.5))
                        .color(theme.muted),
                );
            });

            ui.add_space(SP_MD);

            // Pre-session check section (explicitly separate from connected forwarding)
            if let Some(cmp) = &session.comparison {
                section_card(ui, theme, |ui| {
                    let has_linked = session
                        .linked_check_id
                        .as_ref()
                        .is_some_and(|id| state.activity.checks.iter().any(|c| c.id == *id));
                    if has_linked && ui.available_width() >= 420.0 {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Pre-session route check")
                                    .size(theme.font_size(17.5))
                                    .semibold()
                                    .color(theme.ink),
                            );
                            if let Some(linked_id) = &session.linked_check_id {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ghost_link(ui, theme, "View route check report").clicked() {
                                        actions
                                            .push(Action::OpenRouteCheckReport(linked_id.clone()));
                                    }
                                });
                            }
                        });
                    } else {
                        ui.label(
                            RichText::new("Pre-session route check")
                                .size(theme.font_size(17.5))
                                .semibold()
                                .color(theme.ink),
                        );
                        if let Some(linked_id) = &session.linked_check_id
                            && state.activity.checks.iter().any(|c| c.id == *linked_id)
                            && ghost_link(ui, theme, "View route check report").clicked()
                        {
                            actions.push(Action::OpenRouteCheckReport(linked_id.clone()));
                        }
                    }
                    render_paired_probe_metrics_body(ui, theme, cmp);
                });
            } else {
                section_card(ui, theme, |ui| {
                    ui.label(
                        RichText::new("Pre-session route check")
                            .size(theme.font_size(17.5))
                            .semibold()
                            .color(theme.ink),
                    );
                    ui.add_space(SP_XS);
                    ui.label(
                        RichText::new("No measured pre-session route comparison was recorded for this session.")
                            .size(theme.font_size(13.0))
                            .color(theme.muted),
                    );
                });
            }
        },
        |ui| {
            render_report_game_card(
                ui,
                theme,
                art,
                &session.game_id,
                &session.game_name,
                &session.platform,
                None,
            );
            ui.add_space(SP_SM);
            section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Session details")
                        .size(theme.font_size(16.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                key_value_row(ui, theme, "Platform", &session.platform, theme.ink);
                key_value_row(ui, theme, "Started", &session.started_label, theme.ink);
                key_value_row(
                    ui,
                    theme,
                    "Linked check",
                    session.linked_check_id.as_deref().unwrap_or("None"),
                    theme.muted,
                );
            });
        },
    );
}

fn render_paired_probe_report_card(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    cmp: &RouteComparisonSnapshot,
) {
    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Paired probe results")
                .size(theme.font_size(18.0))
                .semibold()
                .color(theme.ink),
        );
        render_paired_probe_metrics_body(ui, theme, cmp);
    });
}

fn render_paired_probe_metrics_body(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    cmp: &RouteComparisonSnapshot,
) {
    ui.label(
        RichText::new(format!(
            "{} samples per route · Target {} · {} · Policy {}",
            cmp.direct.sent, cmp.comparable_target, cmp.checked_at_label, cmp.policy_revision
        ))
        .size(theme.font_size(12.0))
        .color(theme.muted),
    );
    ui.add_space(SP_SM);

    let direct_med = fmt_ms(cmp.direct.median_ms);
    let flagg_m = cmp.flagg.as_ref();
    let flagg_med = fmt_ms(flagg_m.and_then(|f| f.median_ms));
    let (diff_title, diff_value, diff_formula) = paired_difference_copy(cmp);

    metric_tiles_row(
        ui,
        theme,
        &[
            ("Direct probe RTT", direct_med, false),
            (
                "Flagg probe RTT",
                flagg_med,
                !cmp.direct_won && cmp.paired_diff_ms.is_some(),
            ),
            (diff_title, diff_value, false),
        ],
    );

    ui.add_space(SP_XS);
    ui.label(
        RichText::new(diff_formula)
            .size(theme.font_size(12.5))
            .color(theme.muted),
    );
    ui.add_space(SP_SM);

    egui::Grid::new(("probe_detail_grid", cmp.attempt_id, &cmp.comparable_target))
        .num_columns(3)
        .spacing([18.0, 8.0])
        .min_col_width(96.0)
        .show(ui, |ui| {
            ui.label(RichText::new("Metric").semibold().color(theme.muted));
            ui.label(RichText::new("Direct path").semibold().color(theme.muted));
            ui.label(RichText::new("Flagg path").semibold().color(theme.muted));
            ui.end_row();

            probe_grid_row(
                ui,
                theme,
                "Median probe RTT",
                &fmt_ms(cmp.direct.median_ms),
                &fmt_ms(flagg_m.and_then(|m| m.median_ms)),
            );
            probe_grid_row(
                ui,
                theme,
                "95th percentile RTT",
                &fmt_ms(cmp.direct.p95_ms),
                &fmt_ms(flagg_m.and_then(|m| m.p95_ms)),
            );
            probe_grid_row(
                ui,
                theme,
                "Jitter",
                &fmt_ms(cmp.direct.jitter_ms),
                &fmt_ms(flagg_m.and_then(|m| m.jitter_ms)),
            );
            probe_grid_row(
                ui,
                theme,
                "Probe loss",
                &cmp.direct.loss_label(),
                &flagg_m
                    .map(PathMetrics::loss_label)
                    .unwrap_or_else(|| "Unavailable".into()),
            );
            probe_grid_row(
                ui,
                theme,
                "Valid replies",
                &format!("{} / {}", cmp.direct.on_time_replies, cmp.direct.sent),
                &flagg_m
                    .map(|m| format!("{} / {}", m.on_time_replies, m.sent))
                    .unwrap_or_else(|| "Unavailable".into()),
            );
        });

    ui.add_space(SP_SM);
    let tone = if cmp.paired_diff_ms.is_none() {
        NoticeTone::Warning
    } else if cmp.direct_won {
        NoticeTone::Info
    } else {
        NoticeTone::Success
    };
    notice_banner(
        ui,
        theme,
        tone,
        &cmp.recommendation_reason,
        "Paired probe RTT to a comparable target (not in-game ping). The match itself may have a different ping.",
    );
}

fn paired_difference_copy(cmp: &RouteComparisonSnapshot) -> (&'static str, String, String) {
    let direct_med = cmp.direct.median_ms;
    let flagg_med = cmp.flagg.as_ref().and_then(|f| f.median_ms);
    match (direct_med, flagg_med, cmp.paired_diff_ms) {
        (Some(d), Some(f), Some(diff)) => {
            let title = if diff > 0.0 {
                "Flagg advantage"
            } else if diff < 0.0 {
                "Direct advantage"
            } else {
                "Paired difference"
            };
            let abs_val = format!("{diff:+.0} ms");
            let formula = format!(
                "Paired difference (Direct − Flagg): {d:.0} ms − {f:.0} ms = {diff:+.0} ms"
            );
            (title, abs_val, formula)
        }
        _ => (
            "Paired difference",
            "Unavailable".into(),
            "Paired difference unavailable: insufficient comparable replies on both paths.".into(),
        ),
    }
}

fn probe_grid_row(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    metric: &str,
    direct_val: &str,
    flagg_val: &str,
) {
    ui.label(RichText::new(metric).semibold().color(theme.ink));
    ui.label(RichText::new(direct_val).color(theme.ink));
    ui.label(RichText::new(flagg_val).color(theme.ink));
    ui.end_row();
}

fn render_report_game_card(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    art: &ArtStore,
    game_id: &str,
    game_name: &str,
    platform: &str,
    badge: Option<(NoticeTone, &str)>,
) {
    section_card(ui, theme, |ui| {
        let img_w = ui.available_width().max(180.0);
        game_cover(
            ui,
            theme,
            art,
            game_id,
            game_name,
            Vec2::new(img_w, 108.0),
            8,
            ArtVariant::Hero,
        );
        ui.add_space(SP_XS);
        ui.label(
            RichText::new(game_name)
                .size(theme.font_size(17.0))
                .semibold()
                .color(theme.ink),
        );
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(platform)
                    .size(theme.font_size(12.5))
                    .color(theme.muted),
            );
            if let Some((tone, label)) = badge {
                status_pill(ui, theme, tone, label);
            }
        });
    });
}

// ============================================================================
// Section 05 & compactAccount · Account, Passes, Browser Handoff & Devices
// ============================================================================

fn show_account_overview(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let subtitle = if state.is_compact() {
        "Review your Flagg access, devices, and preferences."
    } else {
        "Manage your pass, devices and Flagg preferences."
    };
    page_heading(ui, theme, "Account", subtitle);

    // Identity banner card
    section_card(ui, theme, |ui| {
        let avail = ui.available_width();
        let account_line = if state.account.account_id.is_empty() {
            "Signed in with Google on this PC.".to_owned()
        } else {
            format!(
                "Signed in with Google on this PC · ID {}",
                short_account_id(&state.account.account_id)
            )
        };
        if avail >= 480.0 {
            ui.horizontal(|ui| {
                let (icon_box, _) = ui.allocate_exact_size(Vec2::splat(48.0), Sense::hover());
                ui.painter()
                    .rect_filled(icon_box, 10.0, theme.soft_accent_bg);
                paint_icon(
                    ui.painter(),
                    icon_box.shrink(11.0),
                    IconKind::Account,
                    theme.accent,
                    1.9,
                );
                ui.vertical(|ui| {
                    ui.set_max_width((avail - 240.0).max(160.0));
                    ui.label(
                        RichText::new(&state.account.display_name)
                            .size(theme.font_size(19.0))
                            .semibold()
                            .color(theme.ink),
                    );
                    ui.label(
                        RichText::new(&account_line)
                            .size(theme.font_size(12.5))
                            .color(theme.muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, theme, "Switch account", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::OpenAccountSubPage(AccountSubPage::SwitchAccount));
                    }
                });
            });
        } else {
            ui.horizontal(|ui| {
                let (icon_box, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                ui.painter()
                    .rect_filled(icon_box, 10.0, theme.soft_accent_bg);
                paint_icon(
                    ui.painter(),
                    icon_box.shrink(10.0),
                    IconKind::Account,
                    theme.accent,
                    1.9,
                );
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(&state.account.display_name)
                            .size(theme.font_size(19.0))
                            .semibold()
                            .color(theme.ink),
                    );
                    ui.label(
                        RichText::new(&account_line)
                            .size(theme.font_size(12.5))
                            .color(theme.muted),
                    );
                });
            });
            ui.add_space(SP_XS);
            if secondary_button(ui, theme, "Switch account", Some(IconKind::Arrow)).clicked() {
                actions.push(Action::OpenAccountSubPage(AccountSubPage::SwitchAccount));
            }
        }
    });

    ui.add_space(if state.is_compact() { SP_SM } else { SP_MD });

    let compact = state.is_compact();
    let right_w = if compact { 265.0 } else { 320.0 };
    two_column_with_actions(
        ui,
        actions,
        700.0,
        right_w,
        |ui, actions| {
            section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Manage Flagg")
                        .size(theme.font_size(17.5))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(if compact { 4.0 } else { SP_XS });

                let devices_sub = format!(
                    "{} of {} slots in use.",
                    state.account.devices.len(),
                    state.account.max_devices
                );
                let items = [
                    (
                        IconKind::Card,
                        "Routing access",
                        "View your plan and remaining free time.",
                        AccountSubPage::Passes,
                    ),
                    (
                        IconKind::Monitor,
                        "Registered devices",
                        devices_sub.as_str(),
                        AccountSubPage::Devices,
                    ),
                    (
                        IconKind::Globe,
                        "Account on the website",
                        "View purchases and receipts in your browser.",
                        AccountSubPage::WebAccount,
                    ),
                    (
                        IconKind::Account,
                        "Settings",
                        "Appearance, accessibility, and start-up behavior.",
                        AccountSubPage::Settings,
                    ),
                    (
                        IconKind::Info,
                        "Help and support",
                        "Troubleshooting, updates, and diagnostic export.",
                        AccountSubPage::Support,
                    ),
                ];

                for (idx, (icon, title, desc, target)) in items.into_iter().enumerate() {
                    if idx > 0 {
                        let (sep_rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width().max(80.0), 4.0),
                            Sense::hover(),
                        );
                        ui.painter().hline(
                            sep_rect.x_range(),
                            sep_rect.center().y,
                            Stroke::new(1.0, theme.border),
                        );
                    }
                    let resp = manage_nav_row(ui, theme, icon, title, desc, idx, compact);
                    if resp.clicked() {
                        actions.push(Action::OpenAccountSubPage(target));
                    }
                }
            });
        },
        |ui, actions| {
            render_account_access_summary_card(ui, state, theme, actions);
            ui.add_space(if compact { SP_XS } else { SP_SM });
            render_account_limits_card(ui, state, theme, actions);
            ui.add_space(if compact { SP_XS } else { SP_SM });
            if secondary_button(ui, theme, "Sign out", None).clicked() {
                actions.push(Action::OpenSignOutConfirm);
            }
        },
    );
}

fn render_account_access_summary_card(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let acc = &state.account;
    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Routing access")
                .size(theme.font_size(17.5))
                .semibold()
                .color(theme.ink),
        );
        let rem_color = if acc.is_exhausted() {
            theme.danger
        } else if acc.is_pass_expiring_soon() || acc.is_low_free_balance() {
            theme.amber
        } else {
            theme.ink
        };
        let (status_text, status_color) = account_status_label(acc);
        if state.is_compact() {
            ui.add_space(4.0);
            ui.label(
                RichText::new(acc.plan_label())
                    .size(theme.font_size(12.5))
                    .color(theme.muted),
            );
            ui.label(
                RichText::new(acc.remaining_display())
                    .size(theme.font_size(20.0))
                    .semibold()
                    .color(rem_color),
            );
            ui.label(
                RichText::new(status_text)
                    .size(theme.font_size(12.0))
                    .semibold()
                    .color(status_color),
            );
            ui.add_space(6.0);
        } else {
            ui.add_space(SP_XS);
            key_value_row(ui, theme, "Current plan", acc.plan_label(), theme.ink);
            key_value_row(
                ui,
                theme,
                "Remaining access",
                &acc.remaining_display(),
                rem_color,
            );
            key_value_row(ui, theme, "Status", status_text, status_color);
            ui.add_space(SP_XS);
        }
        if secondary_button(ui, theme, "View routing access", Some(IconKind::Arrow)).clicked() {
            actions.push(Action::OpenAccountSubPage(AccountSubPage::Passes));
        }
    });
}

fn render_account_limits_card(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let acc = &state.account;
    let compact = state.is_compact();
    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Account limits")
                .size(theme.font_size(17.5))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(if compact { 4.0 } else { SP_XS });
        ui.label(
            RichText::new(format!(
                "Registered devices · {} of {}",
                acc.devices.len(),
                acc.max_devices
            ))
            .size(theme.font_size(13.0))
            .color(theme.muted),
        );
        ui.label(
            RichText::new(format!(
                "Optimized sessions · {} of {}",
                acc.active_sessions_count, acc.max_sessions
            ))
            .size(theme.font_size(13.0))
            .color(theme.muted),
        );
        if acc.devices.len() >= acc.max_devices as usize {
            ui.add_space(if compact { 2.0 } else { SP_XS });
            if ghost_link(ui, theme, "Manage device limit").clicked() {
                actions.push(Action::OpenAccountSubPage(AccountSubPage::DeviceLimit));
            }
        }
        if acc.active_sessions_count >= acc.max_sessions
            && ghost_link(ui, theme, "Active session details").clicked()
        {
            actions.push(Action::OpenAccountSubPage(AccountSubPage::SessionLimit));
        }
        ui.add_space(if compact { 2.0 } else { SP_XS });
        if ghost_link(ui, theme, "Recheck access").clicked() {
            actions.push(Action::RecheckAccess);
        }
    });
}

fn show_passes(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    header_row(
        ui,
        theme,
        "Routing access",
        "See how much play time you have left and get more when you want it.",
        Some((
            "Back to account",
            Action::OpenAccountSubPage(AccountSubPage::Overview),
        )),
        false,
        actions,
    );

    show_pass_status(ui, &state.account, theme);
    show_website_pass_offers(ui, theme, actions);
    ui.add_space(SP_MD);

    let right_w = 244.0 * theme.text_scale;
    two_column_with_actions(
        ui,
        actions,
        760.0 * theme.text_scale,
        right_w,
        |ui, actions| {
            let acc = &state.account;
            let session_active =
                state.routing.phase.is_session_active() || acc.active_sessions_count > 0;
            section_card(ui, theme, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Current access")
                            .size(theme.font_size(18.0))
                            .semibold()
                            .color(theme.ink),
                    );
                    let (status_str, _) = account_status_label(acc);
                    let tone = if acc.is_exhausted() {
                        NoticeTone::Danger
                    } else if acc.is_pass_expiring_soon()
                        || acc.is_low_free_balance()
                        || matches!(acc.entitlement, EntitlementState::ExpiredPass { .. })
                    {
                        NoticeTone::Warning
                    } else {
                        NoticeTone::Success
                    };
                    status_pill(ui, theme, tone, status_str);
                });
                ui.add_space(SP_XS);

                key_value_row(ui, theme, "Plan", acc.plan_label(), theme.ink);
                match &acc.entitlement {
                    EntitlementState::FreeTier { total_seconds, .. } => {
                        key_value_row(
                            ui,
                            theme,
                            "Free time remaining",
                            &acc.free_balance_display(),
                            if acc.is_exhausted() {
                                theme.danger
                            } else if acc.is_low_free_balance() {
                                theme.amber
                            } else {
                                theme.ink
                            },
                        );
                        key_value_row(
                            ui,
                            theme,
                            "Lifetime allowance",
                            &format!(
                                "{} total across devices",
                                format_duration_short(*total_seconds)
                            ),
                            theme.muted,
                        );
                    }
                    EntitlementState::PaidPass {
                        expires_at_label, ..
                    } => {
                        key_value_row(
                            ui,
                            theme,
                            "Pass time remaining",
                            &acc.remaining_display(),
                            if acc.is_pass_expiring_soon() {
                                theme.amber
                            } else {
                                theme.ink
                            },
                        );
                        key_value_row(ui, theme, "Expires", expires_at_label, theme.ink);
                        key_value_row(
                            ui,
                            theme,
                            "Unused free balance",
                            &format!("{} (preserved)", acc.free_balance_display()),
                            theme.muted,
                        );
                    }
                    EntitlementState::ExpiredPass {
                        plan_name,
                        expired_at_label,
                        ..
                    } => {
                        key_value_row(
                            ui,
                            theme,
                            "Previous pass",
                            &format!("{plan_name} · Expired {expired_at_label}"),
                            theme.amber,
                        );
                        key_value_row(
                            ui,
                            theme,
                            "Free time remaining",
                            &acc.free_balance_display(),
                            if acc.free_remaining_seconds == 0 {
                                theme.danger
                            } else {
                                theme.ink
                            },
                        );
                    }
                }
                key_value_row(
                    ui,
                    theme,
                    "Optimized session",
                    if session_active { "Active" } else { "Inactive" },
                    if session_active {
                        theme.green
                    } else {
                        theme.ink
                    },
                );

                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if secondary_button(ui, theme, "Recheck access", Some(IconKind::Refresh))
                        .clicked()
                    {
                        actions.push(Action::RecheckAccess);
                    }
                });
            });
        },
        |ui, actions| {
            section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Your Flagg account")
                        .size(theme.font_size(17.5))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("Use the website for passes and receipts.")
                        .size(theme.font_size(13.0))
                        .color(theme.muted),
                );
                ui.label(
                    RichText::new("Access changes appear after rechecking.")
                        .size(theme.font_size(13.0))
                        .color(theme.muted),
                );
                ui.add_space(SP_SM);
                if ghost_link(ui, theme, "Open website account").clicked() {
                    actions.push(Action::OpenWebsiteUrl {
                        url: WEBSITE_ACCOUNT_URL.into(),
                        for_passes: true,
                    });
                }
            });
        },
    );
}

fn show_pass_status(ui: &mut egui::Ui, account: &AccountSnapshot, theme: &ThemeTokens) {
    let (tone, title, detail) = match &account.entitlement {
        EntitlementState::PaidPass {
            expires_at_label, ..
        } if account.is_pass_expiring_soon() => (
            NoticeTone::Warning,
            "Pass expiring within 72 hours",
            format!(
                "{} · Expires {expires_at_label}",
                account.remaining_display()
            ),
        ),
        EntitlementState::ExpiredPass {
            expired_at_label, ..
        } => (
            NoticeTone::Warning,
            "Pass expired",
            format!(
                "Expired on {expired_at_label}. Free time left: {}.",
                account.free_balance_display()
            ),
        ),
        _ if account.is_low_free_balance() => (
            NoticeTone::Warning,
            "Free time is almost up",
            format!(
                "{} left. Get a pass to keep playing with Flagg.",
                account.free_balance_display()
            ),
        ),
        _ if account.is_exhausted() => (
            NoticeTone::Danger,
            "You’ve used your free hour",
            "Get a prepaid pass to keep playing with Flagg.".to_owned(),
        ),
        _ => return,
    };
    notice_banner(ui, theme, tone, title, &detail);
    ui.add_space(SP_SM);
}

fn show_website_pass_offers(ui: &mut egui::Ui, theme: &ThemeTokens, actions: &mut Vec<Action>) {
    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("More time for your queue")
                .size(theme.font_size(19.0))
                .semibold()
                .color(theme.ink),
        );
        ui.label(
            RichText::new("Pay once. Renew when you choose.")
                .size(theme.font_size(13.0))
                .color(theme.muted),
        );
        ui.add_space(SP_SM);

        let monthly = WEBSITE_PLANS.iter().find(|plan| plan.id == "monthly");
        let width = ui.available_width();
        let per_row = WEBSITE_PLANS.len() as f32;
        let card_w = ((width - (per_row - 1.0) * SP_XS) / per_row)
            .max(154.0 * theme.text_scale)
            .min(width);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(SP_XS);
            for plan in WEBSITE_PLANS {
                let savings = monthly
                    .filter(|monthly| {
                        plan.days > monthly.days && plan.days.is_multiple_of(monthly.days)
                    })
                    .map(|monthly| {
                        let total =
                            u64::from(monthly.amount_minor) * u64::from(plan.days / monthly.days);
                        total.saturating_sub(u64::from(plan.amount_minor)) * 100 / total
                    })
                    .unwrap_or_default();
                let border = if savings > 0 {
                    theme.soft_accent_border
                } else {
                    theme.border
                };
                egui::Frame::new()
                    .fill(theme.inner_surface)
                    .stroke(Stroke::new(1.0, border))
                    .corner_radius(8)
                    .inner_margin(11)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(card_w - 24.0);
                            ui.set_min_height(92.0 * theme.text_scale);
                            ui.label(RichText::new(plan.name).semibold().color(theme.ink));
                            ui.label(
                                RichText::new(plan.price_label)
                                    .size(theme.font_size(22.0))
                                    .semibold()
                                    .color(theme.accent),
                            );
                            ui.label(
                                RichText::new(format!("{} days of access", plan.days))
                                    .size(theme.font_size(12.0))
                                    .color(theme.muted),
                            );
                            if savings > 0 {
                                ui.label(
                                    RichText::new(format!("Save {savings}% vs. monthly"))
                                        .size(theme.font_size(12.0))
                                        .color(theme.accent),
                                );
                            }
                        });
                    });
            }
        });
        ui.add_space(SP_SM);
        if primary_button(ui, theme, "Manage passes on website", Some(IconKind::Arrow)).clicked() {
            actions.push(Action::OpenWebsiteUrl {
                url: WEBSITE_PRICING_URL.into(),
                for_passes: true,
            });
        }
    });
}

fn show_web_account(ui: &mut egui::Ui, theme: &ThemeTokens, actions: &mut Vec<Action>) {
    header_row(
        ui,
        theme,
        "Account on the website",
        "Account",
        Some((
            "Back to account",
            Action::OpenAccountSubPage(AccountSubPage::Overview),
        )),
        false,
        actions,
    );

    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Manage your Flagg account in your browser")
                .size(theme.font_size(18.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        ui.label(
            RichText::new("Passes, purchases and receipts are available on the website.")
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        ui.label(
            RichText::new("Use the same Google account when you open your account.")
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        ui.add_space(SP_XS);
        ui.label(
            RichText::new(format!("Destination: {WEBSITE_ACCOUNT_URL}"))
                .size(theme.font_size(12.0))
                .color(theme.dim),
        );
        ui.add_space(SP_MD);
        ui.separator();
        ui.add_space(SP_XS);
        ui.horizontal_wrapped(|ui| {
            if primary_button(ui, theme, "Open website account", Some(IconKind::Arrow)).clicked() {
                actions.push(Action::OpenWebsiteUrl {
                    url: WEBSITE_ACCOUNT_URL.into(),
                    for_passes: true,
                });
            }
            if secondary_button(ui, theme, "Back to account", Some(IconKind::Back)).clicked() {
                actions.push(Action::OpenAccountSubPage(AccountSubPage::Overview));
            }
        });
    });
}

fn show_website_handoff(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    match &state.ui.website_handoff {
        WebsiteHandoffState::Idle | WebsiteHandoffState::OpenPrompt { .. } => {
            let target_url = match &state.ui.website_handoff {
                WebsiteHandoffState::OpenPrompt { target_url } => target_url.clone(),
                _ => WEBSITE_PRICING_URL.into(),
            };
            header_row(
                ui,
                theme,
                "Manage access on the website",
                "Routing access",
                Some((
                    "Back to account",
                    Action::OpenAccountSubPage(AccountSubPage::Overview),
                )),
                false,
                actions,
            );
            section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Open Flagg in your default browser")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("View pass options and manage purchases on the Flagg website.")
                        .size(theme.font_size(14.0))
                        .color(theme.muted),
                );
                ui.label(
                    RichText::new(
                        "Return to the Windows app and recheck access after making a change.",
                    )
                    .size(theme.font_size(14.0))
                    .color(theme.muted),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new(format!("Website URL: {target_url}"))
                        .size(theme.font_size(12.0))
                        .color(theme.dim),
                );
                ui.add_space(SP_MD);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if primary_button(ui, theme, "Open Flagg website", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::OpenWebsiteUrl {
                            url: target_url.clone(),
                            for_passes: true,
                        });
                    }
                    if secondary_button(ui, theme, "Recheck access", Some(IconKind::Refresh))
                        .clicked()
                    {
                        actions.push(Action::RecheckAccess);
                    }
                    if ghost_link(ui, theme, "I've returned from browser").clicked() {
                        actions.push(Action::MarkWebsiteReturned);
                    }
                });
            });
        }
        WebsiteHandoffState::Returned { target_url } => {
            header_row(
                ui,
                theme,
                "Refresh access from your account",
                "Routing access",
                Some((
                    "Back to account",
                    Action::OpenAccountSubPage(AccountSubPage::Overview),
                )),
                false,
                actions,
            );
            section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Get the latest access status.")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("Use this after making changes to your plan on the website.")
                        .size(theme.font_size(14.0))
                        .color(theme.muted),
                );
                ui.label(
                    RichText::new(
                        "Your current routing access remains in effect during the check.",
                    )
                    .size(theme.font_size(14.0))
                    .color(theme.muted),
                );
                ui.add_space(SP_MD);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if primary_button(ui, theme, "Recheck access", Some(IconKind::Refresh))
                        .clicked()
                    {
                        actions.push(Action::RecheckAccess);
                    }
                    if secondary_button(ui, theme, "Back to account", Some(IconKind::Back))
                        .clicked()
                    {
                        actions.push(Action::OpenAccountSubPage(AccountSubPage::Overview));
                    }
                    if ghost_link(ui, theme, "Open website again").clicked() {
                        actions.push(Action::OpenWebsiteUrl {
                            url: target_url.clone(),
                            for_passes: true,
                        });
                    }
                });
            });
        }
        WebsiteHandoffState::OpenFailed { target_url, error } => {
            header_row(
                ui,
                theme,
                "Website did not open",
                "Routing access",
                Some((
                    "Back to account",
                    Action::OpenAccountSubPage(AccountSubPage::Overview),
                )),
                false,
                actions,
            );
            section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Open flagg.dankey.tech in your browser.")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                notice_banner(
                    ui,
                    theme,
                    NoticeTone::Warning,
                    error,
                    "Use your Flagg account to manage passes or receipts, then return here to recheck your access.",
                );
                ui.add_space(SP_SM);
                inner_card(ui, theme, |ui| {
                    ui.label(
                        RichText::new("Copy this website address into your browser:")
                            .size(theme.font_size(12.5))
                            .color(theme.muted),
                    );
                    ui.horizontal_wrapped(|ui| {
                        let mut url_ro: &str = target_url.as_str();
                        let edit = ui.add(
                            egui::TextEdit::singleline(&mut url_ro)
                                .desired_width((ui.available_width() - 140.0).clamp(180.0, 460.0)),
                        );
                        edit.widget_info(|| {
                            WidgetInfo::labeled(Role::TextInput, true, "Flagg website URL")
                        });
                        if secondary_button(ui, theme, "Copy URL", None).clicked() {
                            ui.ctx().copy_text(target_url.clone());
                        }
                    });
                });
                ui.add_space(SP_MD);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if primary_button(ui, theme, "Try opening website", Some(IconKind::Refresh))
                        .clicked()
                    {
                        actions.push(Action::OpenWebsiteUrl {
                            url: target_url.clone(),
                            for_passes: true,
                        });
                    }
                    if secondary_button(ui, theme, "Back to account", Some(IconKind::Back))
                        .clicked()
                    {
                        actions.push(Action::OpenAccountSubPage(AccountSubPage::Overview));
                    }
                });
            });
        }
    }
}

fn show_restore_access(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    match &state.account.access_check {
        AccessCheckState::Idle | AccessCheckState::Checking => {
            let checking = matches!(state.account.access_check, AccessCheckState::Checking);
            header_row(
                ui,
                theme,
                "Recheck routing access",
                "Account",
                Some((
                    "Back to account",
                    Action::OpenAccountSubPage(AccountSubPage::Overview),
                )),
                false,
                actions,
            );
            section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Refresh access from your account")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new(
                        "Use this after making account changes or freeing a device slot.",
                    )
                    .size(theme.font_size(14.0))
                    .color(theme.muted),
                );
                ui.label(
                    RichText::new(
                        "Flagg checks your active pass and unused free balance together.",
                    )
                    .size(theme.font_size(14.0))
                    .color(theme.muted),
                );
                ui.add_space(SP_SM);

                if checking {
                    inner_card(ui, theme, |ui| {
                        ui.horizontal(|ui| {
                            if theme.animations_enabled {
                                ui.spinner();
                            } else {
                                let (r, _) =
                                    ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                ui.painter().circle_filled(r.center(), 4.5, theme.accent);
                            }
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("Checking access")
                                        .size(theme.font_size(15.0))
                                        .semibold()
                                        .color(theme.accent),
                                );
                                ui.label(
                                    RichText::new("Reading confirmed server entitlement without modifying active sessions.")
                                        .size(theme.font_size(12.5))
                                        .color(theme.muted),
                                );
                            });
                        });
                    });
                    ui.add_space(SP_XS);
                }

                if let Some(last) = &state.account.last_confirmed_at {
                    ui.label(
                        RichText::new(format!(
                            "Current verified balance preserved: {} · {} (Last confirmed: {})",
                            state.account.plan_label(),
                            state.account.remaining_display(),
                            last
                        ))
                        .size(theme.font_size(12.5))
                        .color(theme.muted),
                    );
                }

                ui.add_space(SP_MD);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    let check_btn = primary_button_enabled(
                        ui,
                        theme,
                        if checking {
                            "Checking access"
                        } else {
                            "Check access now"
                        },
                        Some(IconKind::Refresh),
                        !checking,
                    );
                    if check_btn.clicked() {
                        actions.push(Action::RecheckAccess);
                    }
                    if secondary_button(ui, theme, "Back to account", Some(IconKind::Back))
                        .clicked()
                    {
                        actions.push(Action::OpenAccountSubPage(AccountSubPage::Overview));
                    }
                });
            });
        }
        AccessCheckState::Confirmed { at_label } => {
            header_row(
                ui,
                theme,
                "Routing access updated",
                "Account",
                Some((
                    "Back to account",
                    Action::OpenAccountSubPage(AccountSubPage::Overview),
                )),
                false,
                actions,
            );
            section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Your access is ready")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("Flagg received the latest access information for this account.")
                        .size(theme.font_size(14.0))
                        .color(theme.muted),
                );
                ui.label(
                    RichText::new("You can return to the game library to check a route.")
                        .size(theme.font_size(14.0))
                        .color(theme.muted),
                );
                ui.add_space(SP_SM);
                notice_banner(
                    ui,
                    theme,
                    NoticeTone::Success,
                    "Access verified",
                    &format!(
                        "Your account and device access are current ({} · {} · Confirmed {}).",
                        state.account.plan_label(),
                        state.account.remaining_display(),
                        at_label
                    ),
                );
                ui.add_space(SP_MD);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if primary_button(ui, theme, "Go to Games", Some(IconKind::Arrow)).clicked() {
                        actions.push(Action::Navigate(Page::Games));
                    }
                    if secondary_button(ui, theme, "Back to account", Some(IconKind::Back))
                        .clicked()
                    {
                        actions.push(Action::OpenAccountSubPage(AccountSubPage::Overview));
                    }
                });
            });
        }
        AccessCheckState::Offline {
            last_confirmed_at,
            error,
        } => {
            header_row(
                ui,
                theme,
                "Access check unavailable",
                "Account",
                Some((
                    "Back to account",
                    Action::OpenAccountSubPage(AccountSubPage::Overview),
                )),
                false,
                actions,
            );
            section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Flagg couldn’t verify your access.")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("Check your connection and retry before starting an optimized route. Direct play remains available.")
                        .size(theme.font_size(14.0))
                        .color(theme.muted),
                );
                ui.add_space(SP_SM);
                notice_banner(
                    ui,
                    theme,
                    NoticeTone::Warning,
                    "Offline",
                    &format!("{error} An active pass cannot be confirmed while Flagg is offline."),
                );
                ui.add_space(SP_SM);
                inner_card(ui, theme, |ui| {
                    let ts = last_confirmed_at
                        .as_deref()
                        .or(state.account.last_confirmed_at.as_deref())
                        .unwrap_or("Not yet confirmed");
                    ui.label(
                        RichText::new("Last verified entitlement")
                            .size(theme.font_size(13.5))
                            .semibold()
                            .color(theme.ink),
                    );
                    key_value_row(ui, theme, "Plan", state.account.plan_label(), theme.ink);
                    key_value_row(
                        ui,
                        theme,
                        "Balance",
                        &state.account.remaining_display(),
                        theme.ink,
                    );
                    key_value_row(ui, theme, "Last confirmed", ts, theme.muted);
                });
                ui.add_space(SP_MD);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if primary_button(ui, theme, "Try again", Some(IconKind::Refresh)).clicked() {
                        actions.push(Action::RecheckAccess);
                    }
                    if secondary_button(ui, theme, "Play direct", Some(IconKind::Arrow)).clicked() {
                        actions.push(Action::PlayDirect);
                    }
                    if ghost_link(ui, theme, "Back to account").clicked() {
                        actions.push(Action::OpenAccountSubPage(AccountSubPage::Overview));
                    }
                });
            });
        }
        AccessCheckState::WrongAccount { expected_hint } => {
            header_row(
                ui,
                theme,
                "Use your Flagg account",
                "Account",
                Some((
                    "Back to account",
                    Action::OpenAccountSubPage(AccountSubPage::Overview),
                )),
                false,
                actions,
            );
            section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Your access is tied to your Google account.")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("Sign in with the same account you use on the Flagg website.")
                        .size(theme.font_size(14.0))
                        .color(theme.muted),
                );
                ui.label(
                    RichText::new("Switching accounts disconnects any optimized route on this PC.")
                        .size(theme.font_size(14.0))
                        .color(theme.muted),
                );
                ui.add_space(SP_SM);
                notice_banner(
                    ui,
                    theme,
                    NoticeTone::Warning,
                    "Account mismatch",
                    expected_hint,
                );
                ui.add_space(SP_MD);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if primary_button(ui, theme, "Switch account", Some(IconKind::Arrow)).clicked()
                    {
                        actions.push(Action::OpenAccountSubPage(AccountSubPage::SwitchAccount));
                    }
                    if secondary_button(ui, theme, "Back to account", Some(IconKind::Back))
                        .clicked()
                    {
                        actions.push(Action::OpenAccountSubPage(AccountSubPage::Overview));
                    }
                });
            });
        }
    }
}

fn show_switch_account(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    header_row(
        ui,
        theme,
        "Switch account",
        "Account security",
        Some((
            "Back to account",
            Action::OpenAccountSubPage(AccountSubPage::Overview),
        )),
        false,
        actions,
    );

    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Use a different Google account?")
                .size(theme.font_size(18.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        ui.label(
            RichText::new("Switching accounts disconnects any optimized route on this PC.")
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        ui.label(
            RichText::new("Your passes and history stay with the account that owns them.")
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        if state.routing.phase.is_session_active() {
            ui.add_space(SP_SM);
            notice_banner(
                ui,
                theme,
                NoticeTone::Warning,
                "Active session will disconnect",
                "Continuing disconnects your current optimized route before signing in to the new account.",
            );
        }
        ui.add_space(SP_MD);
        ui.separator();
        ui.add_space(SP_XS);
        ui.horizontal_wrapped(|ui| {
            if primary_button(ui, theme, "Continue to Google", Some(IconKind::Arrow)).clicked() {
                actions.push(Action::SwitchAccount);
            }
            if secondary_button(ui, theme, "Cancel", Some(IconKind::Back)).clicked() {
                actions.push(Action::OpenAccountSubPage(AccountSubPage::Overview));
            }
        });
    });
}

fn show_devices(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    limit_reached_view: bool,
    actions: &mut Vec<Action>,
) {
    let at_limit =
        limit_reached_view || state.account.devices.len() >= state.account.max_devices as usize;
    let heading = if at_limit {
        "Device limit reached"
    } else {
        "Registered devices"
    };
    header_row(
        ui,
        theme,
        heading,
        "Manage the devices that can use your Flagg account.",
        Some((
            "Back to account",
            Action::OpenAccountSubPage(AccountSubPage::Overview),
        )),
        false,
        actions,
    );

    let right_w = if state.is_compact() { 245.0 } else { 300.0 };
    two_column_responsive(
        ui,
        720.0,
        right_w,
        |ui| {
            section_card(ui, theme, |ui| {
                if at_limit {
                    ui.label(
                        RichText::new(format!(
                            "All {} device slots are in use",
                            state.account.max_devices
                        ))
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                    );
                    ui.label(
                        RichText::new("Remove a device before registering this PC.")
                            .size(theme.font_size(12.5))
                            .color(theme.muted),
                    );
                } else {
                    ui.label(
                        RichText::new("Devices")
                            .size(theme.font_size(18.0))
                            .semibold()
                            .color(theme.ink),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} of {} devices registered.",
                            state.account.devices.len(),
                            state.account.max_devices
                        ))
                        .size(theme.font_size(12.5))
                        .color(theme.muted),
                    );
                }
                ui.add_space(SP_XS);

                for device in &state.account.devices {
                    ui.separator();
                    ui.push_id(&device.id, |ui| {
                        let avail = ui.available_width();
                        let sub = if device.is_current_pc {
                            format!("This device · {}", device.last_active)
                        } else {
                            format!("{} · {}", device.platform, device.last_active)
                        };
                        if avail >= 420.0 {
                            ui.horizontal(|ui| {
                                let (r, _) =
                                    ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                                paint_icon(ui.painter(), r, IconKind::Monitor, theme.blue, 1.7);
                                ui.vertical(|ui| {
                                    ui.set_max_width((avail - 210.0).max(140.0));
                                    ui.label(
                                        RichText::new(&device.label)
                                            .size(theme.font_size(14.5))
                                            .semibold()
                                            .color(theme.ink),
                                    );
                                    ui.label(
                                        RichText::new(&sub)
                                            .size(theme.font_size(12.5))
                                            .color(theme.muted),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if device.is_current_pc {
                                        status_pill(ui, theme, NoticeTone::Success, "This device");
                                    } else {
                                        if secondary_button(
                                            ui,
                                            theme,
                                            "Remove",
                                            Some(IconKind::Close),
                                        )
                                        .clicked()
                                        {
                                            actions.push(Action::PromptRemoveDevice(
                                                device.id.clone(),
                                            ));
                                        }
                                        if device.active_session {
                                            status_pill(
                                                ui,
                                                theme,
                                                NoticeTone::Warning,
                                                "Active session",
                                            );
                                        }
                                    }
                                });
                            });
                        } else {
                            ui.horizontal(|ui| {
                                let (r, _) =
                                    ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                                paint_icon(ui.painter(), r, IconKind::Monitor, theme.blue, 1.7);
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(&device.label)
                                            .size(theme.font_size(14.5))
                                            .semibold()
                                            .color(theme.ink),
                                    );
                                    ui.label(
                                        RichText::new(&sub)
                                            .size(theme.font_size(12.5))
                                            .color(theme.muted),
                                    );
                                });
                            });
                            ui.add_space(4.0);
                            if device.is_current_pc {
                                status_pill(ui, theme, NoticeTone::Success, "This device");
                            } else {
                                ui.horizontal_wrapped(|ui| {
                                    if device.active_session {
                                        status_pill(
                                            ui,
                                            theme,
                                            NoticeTone::Warning,
                                            "Active session",
                                        );
                                    }
                                    if secondary_button(ui, theme, "Remove", Some(IconKind::Close))
                                        .clicked()
                                    {
                                        actions.push(Action::PromptRemoveDevice(device.id.clone()));
                                    }
                                });
                            }
                        }
                    });
                }

                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    let primary_label = if at_limit {
                        "Check device slots"
                    } else {
                        "Refresh devices"
                    };
                    if primary_button(ui, theme, primary_label, Some(IconKind::Refresh)).clicked() {
                        actions.push(Action::RecheckAccess);
                    }
                    if at_limit
                        && secondary_button(ui, theme, "Back to account", Some(IconKind::Back))
                            .clicked()
                    {
                        actions.push(Action::OpenAccountSubPage(AccountSubPage::Overview));
                    }
                });
            });
        },
        |ui| {
            section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Device limit")
                        .size(theme.font_size(17.5))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("Up to three devices per account.")
                        .size(theme.font_size(13.0))
                        .color(theme.muted),
                );
                ui.label(
                    RichText::new("Only one optimized session can run at a time.")
                        .size(theme.font_size(13.0))
                        .color(theme.muted),
                );
            });
        },
    );
}

fn show_remove_device(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    device_id: &str,
    actions: &mut Vec<Action>,
) {
    header_row(
        ui,
        theme,
        "Remove device",
        "Registered devices",
        Some((
            "Back to account",
            Action::OpenAccountSubPage(AccountSubPage::Overview),
        )),
        false,
        actions,
    );

    let device = state.account.devices.iter().find(|d| d.id == device_id);
    let device_label = device
        .map(|d| d.label.as_str())
        .unwrap_or("Selected device");
    let platform = device.map(|d| d.platform.as_str()).unwrap_or("Windows");
    let pending = matches!(state.ui.device_removal, DeviceRemovalState::Pending { .. });

    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new(format!("Remove {device_label}?"))
                .size(theme.font_size(18.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);

        let (line1, line2) = match platform {
            "Android" => (
                "Android will need to sign in again when a device slot is available.",
                "An active optimized session on that device may end.",
            ),
            "iOS" => (
                "iOS will need to sign in again when a device slot is available.",
                "An active optimized session on that device may end.",
            ),
            _ => (
                "This device will lose access to your account’s optimized routing.",
                "You can sign in again on that device when a slot is available.",
            ),
        };
        ui.label(
            RichText::new(line1)
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        ui.label(
            RichText::new(line2)
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        ui.add_space(SP_SM);

        notice_banner(
            ui,
            theme,
            NoticeTone::Warning,
            "Only remove a device you recognize",
            "An active session on that device ends if access is revoked.",
        );

        if pending {
            ui.add_space(SP_SM);
            inner_card(ui, theme, |ui| {
                ui.horizontal(|ui| {
                    if theme.animations_enabled {
                        ui.spinner();
                    } else {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 4.5, theme.accent);
                    }
                    ui.label(
                        RichText::new("Reconciling device removal and active forwarding permits…")
                            .size(theme.font_size(13.0))
                            .semibold()
                            .color(theme.accent),
                    );
                });
            });
        } else if let DeviceRemovalState::Failed { message } = &state.ui.device_removal {
            ui.add_space(SP_SM);
            notice_banner(
                ui,
                theme,
                NoticeTone::Danger,
                "Could not remove device",
                message,
            );
        }

        ui.add_space(SP_MD);
        ui.separator();
        ui.add_space(SP_XS);
        ui.horizontal_wrapped(|ui| {
            let remove_btn = primary_button_enabled(
                ui,
                theme,
                if pending {
                    "Removing device…"
                } else {
                    "Remove device"
                },
                Some(IconKind::Close),
                !pending,
            );
            if remove_btn.clicked() {
                actions.push(Action::ConfirmRemoveDevice(device_id.into()));
            }
            if !pending && secondary_button(ui, theme, "Cancel", Some(IconKind::Back)).clicked() {
                actions.push(Action::CancelRemoveDevice);
            }
        });
    });
}

fn show_device_removed(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    // Only display "Device removed" after reconciliation confirms slot availability (B02).
    let (removed_label, slots_used) = match &state.ui.device_removal {
        DeviceRemovalState::Available {
            removed_label,
            slots_used,
        } => (removed_label.as_str(), *slots_used),
        DeviceRemovalState::Pending { device_id } => {
            show_remove_device(ui, state, theme, device_id, actions);
            return;
        }
        _ => ("Selected device", state.account.devices.len() as u8),
    };

    header_row(
        ui,
        theme,
        "Device removed",
        "Registered devices",
        Some((
            "Back to account",
            Action::OpenAccountSubPage(AccountSubPage::Overview),
        )),
        false,
        actions,
    );

    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("A device slot is available")
                .size(theme.font_size(18.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        ui.label(
            RichText::new(format!(
                "{removed_label} was removed and active permits reconciled. {slots_used} of {} slots are in use before this PC is registered.",
                state.account.max_devices
            ))
            .size(theme.font_size(14.0))
            .color(theme.muted),
        );
        ui.label(
            RichText::new("Refresh device access to register this PC.")
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        ui.add_space(SP_MD);
        ui.separator();
        ui.add_space(SP_XS);
        ui.horizontal_wrapped(|ui| {
            if primary_button(ui, theme, "Recheck access", Some(IconKind::Refresh)).clicked() {
                actions.push(Action::RecheckAccess);
            }
            if secondary_button(ui, theme, "Back to account", Some(IconKind::Back)).clicked() {
                actions.push(Action::OpenAccountSubPage(AccountSubPage::Overview));
            }
        });
    });
}

fn show_session_limit(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    header_row(
        ui,
        theme,
        "Another session is active",
        "Routing access",
        Some((
            "Back to account",
            Action::OpenAccountSubPage(AccountSubPage::Overview),
        )),
        false,
        actions,
    );

    let active_device = state
        .account
        .active_session_device
        .as_deref()
        .unwrap_or("another device");

    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Flagg is already connected on another device.")
                .size(theme.font_size(18.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        ui.label(
            RichText::new("Your account supports one optimized session at a time.")
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        ui.label(
            RichText::new("Disconnect on the other device, then retry access on this PC.")
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        ui.add_space(SP_SM);
        notice_banner(
            ui,
            theme,
            NoticeTone::Warning,
            &format!("Session active · {active_device}"),
            "Your normal connection is still available.",
        );
        ui.add_space(SP_MD);
        ui.separator();
        ui.add_space(SP_XS);
        ui.horizontal_wrapped(|ui| {
            if primary_button(ui, theme, "Check again", Some(IconKind::Refresh)).clicked() {
                actions.push(Action::RecheckAccess);
            }
            if secondary_button(ui, theme, "Play direct", Some(IconKind::Arrow)).clicked() {
                actions.push(Action::PlayDirect);
            }
        });
    });
}

fn show_sign_out_confirm(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    header_row(
        ui,
        theme,
        "Sign out",
        "Account",
        Some((
            "Back to account",
            Action::OpenAccountSubPage(AccountSubPage::Overview),
        )),
        false,
        actions,
    );

    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Sign out of Flagg on this PC?")
                .size(theme.font_size(18.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        ui.label(
            RichText::new("Flagg disconnects any optimized route and removes your local sign-in.")
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        ui.label(
            RichText::new("Your passes and history stay with your Flagg account.")
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        if state.routing.phase.is_session_active() {
            ui.add_space(SP_SM);
            notice_banner(
                ui,
                theme,
                NoticeTone::Warning,
                "Active route will disconnect",
                "Signing out stops your current optimized session and clears local credentials.",
            );
        }
        ui.add_space(SP_MD);
        ui.separator();
        ui.add_space(SP_XS);
        ui.horizontal_wrapped(|ui| {
            if primary_button(ui, theme, "Sign out", Some(IconKind::Close)).clicked() {
                actions.push(Action::ConfirmSignOut);
            }
            if secondary_button(ui, theme, "Cancel", Some(IconKind::Back)).clicked() {
                actions.push(Action::CancelSignOut);
            }
        });
    });
}

// ============================================================================
// Shared Helpers
// ============================================================================

fn manage_nav_row(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    icon: IconKind,
    title: &str,
    subtitle: &str,
    index: usize,
    compact: bool,
) -> egui::Response {
    let row_id = ui.make_persistent_id(("manage_flagg_row", index));
    let bg_idx = ui.painter().add(Shape::Noop);
    let avail = ui.available_width();

    let frame_resp = egui::Frame::new()
        .corner_radius(8)
        .inner_margin(Margin::symmetric(8, if compact { 5 } else { 8 }))
        .show(ui, |ui| {
            ui.style_mut().interaction.selectable_labels = false;
            ui.set_min_width((avail - 16.0).max(160.0));
            ui.horizontal(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                paint_icon(ui.painter(), icon_rect, icon, theme.blue, 1.7);
                ui.vertical(|ui| {
                    ui.set_max_width((avail - 72.0).max(120.0));
                    ui.label(
                        RichText::new(title)
                            .size(theme.font_size(14.5))
                            .semibold()
                            .color(theme.ink),
                    );
                    ui.label(
                        RichText::new(subtitle)
                            .size(theme.font_size(12.5))
                            .color(theme.muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (chev_rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    paint_icon(ui.painter(), chev_rect, IconKind::Chevron, theme.dim, 1.5);
                });
            });
        });

    let rect = frame_resp.response.rect;
    let resp = ui
        .interact(rect, row_id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let a11y_label = format!("{title}. {subtitle}");
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &a11y_label));
    if resp.hovered() {
        ui.painter()
            .set(bg_idx, Shape::rect_filled(rect, 8.0, theme.raised));
    }
    paint_focus_ring(ui, theme, &resp, 8.0);
    resp
}

fn header_row(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    title: &str,
    subtitle: &str,
    back: Option<(&str, Action)>,
    sample_data: bool,
    actions: &mut Vec<Action>,
) {
    let avail = ui.available_width();
    if avail >= 520.0 && (back.is_some() || sample_data) {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_max_width((avail - 200.0).max(200.0));
                ui.label(
                    RichText::new(title)
                        .size(theme.font_size(28.0))
                        .semibold()
                        .color(theme.ink),
                );
                if !subtitle.is_empty() {
                    ui.label(
                        RichText::new(subtitle)
                            .size(theme.font_size(13.0))
                            .color(theme.muted),
                    );
                }
            });
            ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                if let Some((label, act)) = back
                    && ghost_link(ui, theme, label).clicked()
                {
                    actions.push(act);
                }
                if sample_data {
                    status_pill(ui, theme, NoticeTone::Info, "Sample data");
                }
            });
        });
        ui.add_space(SP_SM);
    } else {
        page_heading(ui, theme, title, subtitle);
        if sample_data || back.is_some() {
            ui.horizontal_wrapped(|ui| {
                if sample_data {
                    status_pill(ui, theme, NoticeTone::Info, "Sample data");
                }
                if let Some((label, act)) = back
                    && ghost_link(ui, theme, label).clicked()
                {
                    actions.push(act);
                }
            });
            ui.add_space(SP_XS);
        }
    }
}

fn two_column_with_actions(
    ui: &mut egui::Ui,
    actions: &mut Vec<Action>,
    split_threshold: f32,
    right_width: f32,
    left: impl FnOnce(&mut egui::Ui, &mut Vec<Action>),
    right: impl FnOnce(&mut egui::Ui, &mut Vec<Action>),
) {
    let avail = ui.available_width();
    if avail >= split_threshold {
        let left_width = (avail - right_width - SP_MD).max(260.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = SP_MD;
            ui.vertical(|ui| {
                ui.set_width(left_width);
                left(ui, actions);
            });
            ui.vertical(|ui| {
                ui.set_width(right_width);
                right(ui, actions);
            });
        });
    } else {
        left(ui, actions);
        ui.add_space(SP_MD);
        right(ui, actions);
    }
}

fn two_column_responsive(
    ui: &mut egui::Ui,
    split_threshold: f32,
    right_width: f32,
    left: impl FnOnce(&mut egui::Ui),
    right: impl FnOnce(&mut egui::Ui),
) {
    let avail = ui.available_width();
    if avail >= split_threshold {
        let left_width = (avail - right_width - SP_MD).max(260.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = SP_MD;
            ui.vertical(|ui| {
                ui.set_width(left_width);
                left(ui);
            });
            ui.vertical(|ui| {
                ui.set_width(right_width);
                right(ui);
            });
        });
    } else {
        left(ui);
        ui.add_space(SP_MD);
        right(ui);
    }
}

fn metric_tiles_row(ui: &mut egui::Ui, theme: &ThemeTokens, tiles: &[(&str, String, bool)]) {
    let avail = ui.available_width();
    if avail >= 520.0 && !tiles.is_empty() {
        let count = tiles.len() as f32;
        let tile_w = ((avail - SP_SM * (count - 1.0)) / count).max(120.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = SP_SM;
            for (label, value, highlight) in tiles {
                ui.vertical(|ui| {
                    ui.set_width(tile_w);
                    metric_tile(ui, theme, label, value, *highlight);
                });
            }
        });
    } else {
        for (idx, (label, value, highlight)) in tiles.iter().enumerate() {
            if idx > 0 {
                ui.add_space(SP_XS);
            }
            metric_tile(ui, theme, label, value, *highlight);
        }
    }
}

fn metric_tile(ui: &mut egui::Ui, theme: &ThemeTokens, label: &str, value: &str, highlight: bool) {
    let width = ui.available_width();
    let border_w = if theme.high_contrast { 1.5 } else { 1.0 };
    egui::Frame::new()
        .fill(theme.inner_surface)
        .stroke(Stroke::new(
            border_w,
            if highlight {
                theme.soft_accent_border
            } else {
                theme.border
            },
        ))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_min_width((width - 30.0).max(100.0));
            ui.label(
                RichText::new(label)
                    .size(theme.font_size(11.0))
                    .semibold()
                    .color(theme.dim),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(value)
                    .size(theme.font_size(26.0))
                    .semibold()
                    .color(if highlight { theme.accent } else { theme.ink }),
            );
        });
}

fn key_value_row(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    label: &str,
    value: &str,
    value_color: Color32,
) {
    let avail = ui.available_width();
    if avail >= 210.0 {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(label)
                    .size(theme.font_size(13.0))
                    .color(theme.muted),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(value)
                        .size(theme.font_size(13.0))
                        .semibold()
                        .color(value_color),
                );
            });
        });
    } else {
        ui.label(
            RichText::new(label)
                .size(theme.font_size(12.5))
                .color(theme.muted),
        );
        ui.label(
            RichText::new(value)
                .size(theme.font_size(13.0))
                .semibold()
                .color(value_color),
        );
    }
    let (sep_rect, _) = ui.allocate_exact_size(Vec2::new(avail.max(40.0), 5.0), Sense::hover());
    ui.painter().hline(
        sep_rect.x_range(),
        sep_rect.center().y,
        Stroke::new(1.0, theme.border),
    );
}

fn fmt_ms(value: Option<f32>) -> String {
    match value {
        Some(ms) => format!("{ms:.0} ms"),
        None => "Unavailable".into(),
    }
}

fn short_account_id(id: &str) -> String {
    if id.len() <= 12 {
        id.to_owned()
    } else {
        format!("{}…{}", &id[..6], &id[id.len() - 4..])
    }
}

fn account_status_label(acc: &AccountSnapshot) -> (&'static str, Color32) {
    if acc.is_exhausted() {
        ("Exhausted", Color32::from_rgb(0xF7, 0x8D, 0x8D))
    } else if matches!(acc.entitlement, EntitlementState::ExpiredPass { .. }) {
        ("Pass expired", Color32::from_rgb(0xFA, 0xC8, 0x8B))
    } else if acc.is_pass_expiring_soon() {
        ("Expires soon", Color32::from_rgb(0xFA, 0xC8, 0x8B))
    } else if acc.is_low_free_balance() {
        ("5 min left", Color32::from_rgb(0xFA, 0xC8, 0x8B))
    } else {
        ("Available", Color32::from_rgb(0x83, 0xE5, 0xB5))
    }
}

fn session_matches_filters(session: &SessionRecord, filters: &ActivityFilters) -> bool {
    if let Some(game) = &filters.game_id
        && &session.game_id != game
    {
        return false;
    }
    if let Some(platform) = &filters.platform
        && !session.platform.eq_ignore_ascii_case(platform)
    {
        return false;
    }
    if let Some(region) = &filters.game_region
        && !session.game_region.eq_ignore_ascii_case(region)
    {
        return false;
    }
    if let Some(status) = &filters.status
        && session.outcome.label() != status
    {
        return false;
    }
    matches_date_window(&session.started_label, filters.days)
}

fn check_matches_filters(check: &RouteCheckRecord, filters: &ActivityFilters) -> bool {
    if let Some(game) = &filters.game_id
        && &check.game_id != game
    {
        return false;
    }
    if let Some(platform) = &filters.platform
        && !check.platform.eq_ignore_ascii_case(platform)
    {
        return false;
    }
    if let Some(region) = &filters.game_region
        && !check.game_region.eq_ignore_ascii_case(region)
    {
        return false;
    }
    if let Some(status) = &filters.status
        && check.outcome.label() != status
    {
        return false;
    }
    matches_date_window(&check.measured_label, filters.days)
}

fn matches_date_window(label: &str, days: TrendDays) -> bool {
    if days == TrendDays::Days30 {
        return true;
    }
    let lower = label.to_ascii_lowercase();
    !lower.contains("oct") && !lower.contains("sep")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ErrorCode;
    use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Shape};

    fn render_on(
        context: &egui::Context,
        state: &mut AppState,
        size: Vec2,
        events: Vec<Event>,
    ) -> (egui::FullOutput, Vec<Action>) {
        let theme = crate::theme::configure(context, &state.preferences, false);
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let screen = Rect::from_min_size(Pos2::ZERO, size);
        let mut actions = Vec::new();
        let compact = size.x < 1040.0;
        let sidebar_w = if compact { 132.0 } else { 176.0 };
        let pad_x: i8 = if compact { 18 } else { 28 };
        let pad_y: i8 = if compact { 16 } else { 22 };

        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| {
                egui::Panel::left("test_sidebar")
                    .resizable(false)
                    .exact_size(sidebar_w)
                    .show(ui, |ui| {
                        ui.label(state.ui.page.label());
                    });
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::new()
                            .fill(theme.canvas_bg)
                            .inner_margin(Margin::symmetric(pad_x, pad_y)),
                    )
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.set_max_width(ui.available_width().min(980.0));
                                show(ui, state, &catalog, &art, &theme, &mut actions);
                            });
                    });
            },
        );
        output.textures_delta.clear();
        (output, actions)
    }

    fn render_frame(
        state: &mut AppState,
        size: Vec2,
        events: Vec<Event>,
    ) -> (egui::FullOutput, Vec<Action>) {
        let context = egui::Context::default();
        render_on(&context, state, size, events)
    }

    fn render_and_apply_on(
        context: &egui::Context,
        state: &mut AppState,
        size: Vec2,
        pos: Pos2,
    ) -> Vec<crate::state::SideEffect> {
        let click = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let _ = render_on(context, state, size, vec![]);
        let _ = render_on(
            context,
            state,
            size,
            vec![Event::PointerMoved(pos), click(true)],
        );
        let (_, actions) = render_on(context, state, size, vec![click(false)]);
        let mut effects = Vec::new();
        for action in actions {
            effects.extend(state.apply(action));
        }
        effects
    }

    fn render_and_apply(
        state: &mut AppState,
        size: Vec2,
        pos: Pos2,
    ) -> Vec<crate::state::SideEffect> {
        let context = egui::Context::default();
        render_and_apply_on(&context, state, size, pos)
    }

    fn collect_text(output: &egui::FullOutput) -> String {
        fn push_shape(shape: &Shape, buf: &mut String) {
            match shape {
                Shape::Text(text) => {
                    buf.push_str(text.galley.text());
                    buf.push('\n');
                }
                Shape::Vec(shapes) => {
                    for s in shapes {
                        push_shape(s, buf);
                    }
                }
                _ => {}
            }
        }
        let mut out = String::new();
        for clipped in &output.shapes {
            push_shape(&clipped.shape, &mut out);
        }
        out
    }

    fn collect_scrolled_text(state: &mut AppState, size: Vec2) -> String {
        let context = egui::Context::default();
        let center = Pos2::new(size.x * 0.65, size.y * 0.5);
        let (first, _) = render_on(&context, state, size, vec![Event::PointerMoved(center)]);
        let mut combined = collect_text(&first);
        for _ in 0..4 {
            let (scrolled, _) = render_on(
                &context,
                state,
                size,
                vec![
                    Event::PointerMoved(center),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(0.0, -320.0),
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Unknown,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
            combined.push_str(&collect_text(&scrolled));
        }
        combined
    }

    fn text_center(output: &egui::FullOutput, needle: &str) -> Option<Pos2> {
        find_text_center(output.shapes.iter(), |text| text.contains(needle))
    }

    fn find_text_center<'a>(
        mut shapes: impl Iterator<Item = &'a egui::epaint::ClippedShape>,
        matches: impl Fn(&str) -> bool,
    ) -> Option<Pos2> {
        fn find(shape: &Shape, matches: &impl Fn(&str) -> bool) -> Option<Pos2> {
            match shape {
                Shape::Text(text) if matches(text.galley.text()) => {
                    Some(text.pos + text.galley.rect.center().to_vec2())
                }
                Shape::Vec(shapes) => shapes.iter().find_map(|s| find(s, matches)),
                _ => None,
            }
        }
        shapes.find_map(|s| find(&s.shape, &matches))
    }

    #[test]
    fn activity_tabs_filters_drilldowns_and_back_preserve_context() {
        let mut state = AppState::from_frame_key("activity").unwrap();
        let size = Vec2::new(1200.0, 800.0);

        let (out, _) = render_frame(&mut state, size, vec![]);
        let text = collect_text(&out);
        assert!(text.contains("Flagg sessions"));
        assert!(text.contains("Counter-Strike 2"));
        assert!(text.contains("Singapore"));
        assert!(text.contains("India"));

        // Switch to Route checks tab
        let checks_tab = text_center(&out, "Route checks").expect("Route checks tab");
        render_and_apply(&mut state, size, checks_tab);
        assert_eq!(state.activity.tab, ActivityTab::Checks);

        let (checks_out, _) = render_frame(&mut state, size, vec![]);
        let checks_text = collect_text(&checks_out);
        assert!(checks_text.contains("Flagg ready"));
        assert!(checks_text.contains("Direct connection"));

        // Drill into VALORANT directReport and verify negative paired difference with operands
        let val_row = text_center(&checks_out, "VALORANT").expect("VALORANT check row");
        render_and_apply(&mut state, size, val_row);
        assert_eq!(
            state.ui.activity_subpage,
            ActivitySubPage::RouteCheckReport {
                check_id: "chk-val-in".into()
            }
        );
        assert_eq!(state.ui.page, Page::Activity);

        let (report_out, _) = render_frame(&mut state, size, vec![]);
        let report_text = collect_text(&report_out);
        assert!(report_text.contains("Direct advantage"));
        assert!(report_text.contains("42 ms − 56 ms = -14 ms"));
        assert!(report_text.contains("0% (24/24)"));

        // Back to activity restores parent Route checks tab
        let back = text_center(&report_out, "Back to activity").expect("Back to activity");
        render_and_apply(&mut state, size, back);
        assert_eq!(state.ui.activity_subpage, ActivitySubPage::List);
        assert_eq!(state.activity.tab, ActivityTab::Checks);

        // Apply filters and verify 7d vs 30d date window behavior
        let mut old_session = state.activity.sessions[0].clone();
        old_session.id = "sess-oct".into();
        old_session.game_id = "dota-2".into();
        old_session.game_name = "Dota 2".into();
        old_session.started_label = "28 Oct, 19:00".into();
        state.activity.sessions.push(old_session);

        state.apply(Action::SetActivityTab(ActivityTab::Sessions));
        state.apply(Action::SetActivityFilters(ActivityFilters {
            game_id: Some("dota-2".into()),
            platform: Some("Windows".into()),
            game_region: Some("Singapore".into()),
            status: Some("Confirmed forwarding".into()),
            days: TrendDays::Days7,
        }));
        let (filtered_7d, _) = render_frame(&mut state, size, vec![]);
        assert!(collect_text(&filtered_7d).contains("No matching activity"));

        let d30 = text_center(&filtered_7d, "30 days").expect("30 days toggle");
        render_and_apply(&mut state, size, d30);
        let (filtered_30d, _) = render_frame(&mut state, size, vec![]);
        assert!(collect_text(&filtered_30d).contains("Dota 2"));
    }

    #[test]
    fn session_reports_separate_intervals_from_checks_and_never_fabricate_missing_data() {
        let size = Vec2::new(1200.0, 800.0);
        let mut cs2 = AppState::from_frame_key("sessionReport").unwrap();
        let (out, _) = render_frame(&mut cs2, size, vec![]);
        let text = collect_text(&out);
        assert!(text.contains("Session summary"));
        assert!(text.contains("Pre-session route check"));
        assert!(text.contains("27 min"));
        assert!(text.contains("Singapore"));
        assert!(text.contains("India"));
        assert!(text.contains("81 ms − 49 ms = +32 ms"));

        let mut apex = AppState::from_frame_key("apexReport").unwrap();
        let apex_text = collect_scrolled_text(&mut apex, size);
        assert!(apex_text.contains("34 min"));
        assert!(apex_text.contains("12 / 20"), "apex_text:\n{apex_text}");
        assert!(apex_text.contains("11 / 20"));
        assert!(apex_text.contains("Unavailable"));
    }

    #[test]
    fn passes_use_contract_prices_and_never_stale_copy() {
        let size = Vec2::new(1200.0, 800.0);
        for key in [
            "passes",
            "passesPaid",
            "passesSoon",
            "passesLow",
            "passesUsed",
            "passesExpired",
        ] {
            let mut state = AppState::from_frame_key(key).unwrap();
            let text = collect_scrolled_text(&mut state, size);
            assert!(text.contains("NPR 149"), "{key} missing NPR 149:\n{text}");
            assert!(text.contains("NPR 299"), "{key} missing NPR 299");
            assert!(text.contains("NPR 999"), "{key} missing NPR 999");
            assert!(text.contains("7 days"), "{key} missing 7 days");
            assert!(text.contains("30 days"), "{key} missing 30 days");
            assert!(text.contains("180 days"), "{key} missing 180 days");
            assert!(
                text.contains("Save 44% vs. monthly"),
                "{key} missing pass savings"
            );
            assert!(!text.contains("NPR 399"), "{key} contains stale NPR 399");
            assert!(!text.contains("6 months"), "{key} contains stale 6 months");
            assert!(!text.contains("6-month"), "{key} contains stale 6-month");
        }
    }

    #[test]
    fn website_handoff_recheck_and_offline_wrong_account_preserve_state() {
        let size = Vec2::new(1200.0, 800.0);
        let mut state = AppState::from_frame_key("passes").unwrap();
        let (out, _) = render_frame(&mut state, size, vec![]);
        let manage = text_center(&out, "Manage passes on website").expect("Manage passes CTA");
        let effects = render_and_apply(&mut state, size, manage);
        assert_eq!(state.ui.account_subpage, AccountSubPage::WebsiteHandoff);
        assert!(effects.iter().any(|e| matches!(
            e,
            crate::state::SideEffect::OpenExternalBrowser { url } if url == WEBSITE_PRICING_URL
        )));

        // Simulate browser failure -> websiteUnavailable shows copyable URL + retry
        state.apply(Action::WebsiteOpenResult {
            url: WEBSITE_PRICING_URL.into(),
            opened: false,
            error: Some("Browser could not launch".into()),
        });
        let (fail_out, _) = render_frame(&mut state, size, vec![]);
        let fail_text = collect_text(&fail_out);
        assert!(fail_text.contains("Website did not open"));
        assert!(fail_text.contains("Copy URL"));
        assert!(fail_text.contains("Try opening website"));

        // Simulate browser return -> Recheck access -> Checking access
        state.apply(Action::MarkWebsiteReturned);
        let (ret_out, _) = render_frame(&mut state, size, vec![]);
        let recheck = text_center(&ret_out, "Recheck access").expect("Recheck access CTA");
        let effects = render_and_apply(&mut state, size, recheck);
        assert_eq!(state.ui.account_subpage, AccountSubPage::RestoreAccess);
        assert!(matches!(
            state.account.access_check,
            AccessCheckState::Checking
        ));
        assert!(
            effects
                .iter()
                .any(|e| matches!(e, crate::state::SideEffect::RefreshAccountAccess))
        );
        let (checking_out, _) = render_frame(&mut state, size, vec![]);
        assert!(collect_text(&checking_out).contains("Checking access"));

        // Offline failure preserves prior verified entitlement & timestamp
        state.apply(Action::AccessRefreshed(Err((
            ErrorCode::ServiceUnavailable,
            "Network unreachable".into(),
        ))));
        let (offline_out, _) = render_frame(&mut state, size, vec![]);
        let offline_text = collect_text(&offline_out);
        assert!(offline_text.contains("Access check unavailable"));
        assert!(offline_text.contains("Free tier"));
        assert!(offline_text.contains("42 min"));
        assert!(offline_text.contains("Today, 19:18"));

        // Wrong account shows mismatch recovery
        state.apply(Action::AccessRefreshed(Err((
            ErrorCode::AuthRequired,
            "Different Google account signed in on browser.".into(),
        ))));
        let (wrong_out, _) = render_frame(&mut state, size, vec![]);
        assert!(collect_text(&wrong_out).contains("Use your Flagg account"));

        // Successful refresh transitions to accessOk
        let mut paid_snap = state.account.clone();
        paid_snap.entitlement = EntitlementState::PaidPass {
            plan_name: "30-day pass".into(),
            days_total: 30,
            expires_at_label: "25 Dec 2026, 23:59 NPT".into(),
            remaining_hours: 720,
        };
        paid_snap.last_confirmed_at = Some("Just now".into());
        state.apply(Action::AccessRefreshed(Ok(paid_snap)));
        let (ok_out, _) = render_frame(&mut state, size, vec![]);
        let ok_text = collect_text(&ok_out);
        assert!(ok_text.contains("Routing access updated"));
        assert!(ok_text.contains("30-day pass"));
    }

    #[test]
    fn device_removal_requires_reconciliation_before_showing_available() {
        let size = Vec2::new(1200.0, 800.0);
        let mut state = AppState::from_frame_key("deviceLimit").unwrap();
        let (limit_out, _) = render_frame(&mut state, size, vec![]);
        assert!(collect_text(&limit_out).contains("Device limit reached"));

        let remove_btn = find_text_center(limit_out.shapes.iter(), |text| text == "Remove")
            .expect("Remove button");
        render_and_apply(&mut state, size, remove_btn);
        assert!(matches!(
            state.ui.account_subpage,
            AccountSubPage::RemoveDevice { .. }
        ));

        let (confirm_out, _) = render_frame(&mut state, size, vec![]);
        assert!(collect_text(&confirm_out).contains("Remove Living-room PC?"));
        let confirm_btn = find_text_center(confirm_out.shapes.iter().rev(), |text| {
            text == "Remove device"
        })
        .expect("Confirm Remove device");
        render_and_apply(&mut state, size, confirm_btn);

        // Pending reconciliation must NOT claim "Device removed"
        assert!(matches!(
            state.ui.device_removal,
            DeviceRemovalState::Pending { .. }
        ));
        let (pending_out, _) = render_frame(&mut state, size, vec![]);
        let pending_text = collect_text(&pending_out);
        assert!(pending_text.contains("Reconciling device removal"));
        assert!(!pending_text.contains("Device removed"));

        // Only after reconciliation completes is Device removed shown
        state.apply(Action::DeviceRemovalFinished(Ok((
            "dev-living-room".into(),
            2,
        ))));
        assert_eq!(state.ui.account_subpage, AccountSubPage::DeviceRemoved);
        let (done_out, _) = render_frame(&mut state, size, vec![]);
        let done_text = collect_text(&done_out);
        assert!(done_text.contains("Device removed"));
        assert!(done_text.contains("2 of 3 slots"));

        // Also verify Android & iOS remove confirmation copy
        let mut android = AppState::from_frame_key("removeAndroid").unwrap();
        let (and_out, _) = render_frame(&mut android, size, vec![]);
        let and_text = collect_text(&and_out);
        assert!(and_text.contains("Remove Galaxy S24?"));
        assert!(and_text.contains("Android will need to sign in again"));

        let mut ios = AppState::from_frame_key("removeIos").unwrap();
        let (ios_out, _) = render_frame(&mut ios, size, vec![]);
        let ios_text = collect_text(&ios_out);
        assert!(ios_text.contains("Remove iPhone 15?"));
        assert!(ios_text.contains("iOS will need to sign in again"));
    }

    #[test]
    fn sign_out_clears_account_caches_and_compact_account_fits_at_960x680() {
        let compact_size = Vec2::new(960.0, 680.0);
        let compact_rect = Rect::from_min_size(Pos2::ZERO, compact_size);
        let mut compact = AppState::from_frame_key("compactAccount").unwrap();
        let (out, _) = render_frame(&mut compact, compact_size, vec![]);
        for label in [
            "Account",
            "Flagg player",
            "Switch account",
            "Manage Flagg",
            "Routing access",
            "Account limits",
            "Recheck access",
            "Sign out",
        ] {
            let center = text_center(&out, label)
                .unwrap_or_else(|| panic!("missing {label}:\n{}", collect_text(&out)));
            assert!(
                compact_rect.contains(center),
                "{label} clipped at 960x680 ({center:?})"
            );
        }

        // Click Sign out -> signOutConfirm -> ConfirmSignOut clears credentials & caches
        let sign_out_pos = text_center(&out, "Sign out").expect("Sign out button");
        render_and_apply(&mut compact, compact_size, sign_out_pos);
        assert_eq!(compact.ui.account_subpage, AccountSubPage::SignOutConfirm);

        let (confirm_out, _) = render_frame(&mut compact, compact_size, vec![]);
        assert!(collect_text(&confirm_out).contains("Sign out of Flagg on this PC?"));
        let confirm_pos =
            find_text_center(confirm_out.shapes.iter().rev(), |text| text == "Sign out")
                .expect("Confirm sign out button");
        let effects = render_and_apply(&mut compact, compact_size, confirm_pos);
        assert!(!compact.auth_flow.is_signed_in());
        assert!(!compact.account.signed_in);
        assert!(compact.activity.sessions.is_empty());
        assert!(
            effects
                .iter()
                .any(|e| matches!(e, crate::state::SideEffect::ClearLocalCredentials))
        );
    }

    #[test]
    fn empty_activity_cta_and_plan_expiry_states_render_accurately() {
        let size = Vec2::new(1200.0, 800.0);
        let mut empty = AppState::from_frame_key("activityEmpty").unwrap();
        let (empty_out, _) = render_frame(&mut empty, size, vec![]);
        assert!(collect_text(&empty_out).contains("No sessions yet"));
        let browse = text_center(&empty_out, "Browse games").expect("Browse games CTA");
        render_and_apply(&mut empty, size, browse);
        assert_eq!(empty.ui.page, Page::Games);

        // Pass expiring below 24h switches to hours
        let mut soon = AppState::from_frame_key("passesSoon").unwrap();
        soon.account.entitlement = EntitlementState::PaidPass {
            plan_name: "30-day pass".into(),
            days_total: 30,
            expires_at_label: "25 Nov 2026, 23:59 NPT".into(),
            remaining_hours: 12,
        };
        let (soon_out, _) = render_frame(&mut soon, size, vec![]);
        let soon_text = collect_text(&soon_out);
        assert!(soon_text.contains("12 hours remaining"));
        assert!(soon_text.contains("Pass expiring within 72 hours"));
        assert!(soon_text.contains("25 Nov 2026, 23:59 NPT"));

        // Expired pass shows expired date and preserved free balance
        let mut expired = AppState::from_frame_key("passesExpired").unwrap();
        expired.account.free_remaining_seconds = 18 * 60;
        expired.account.entitlement = EntitlementState::ExpiredPass {
            plan_name: "30-day pass".into(),
            expired_at_label: "23 Nov 2026".into(),
            free_remaining_seconds: 18 * 60,
        };
        let (exp_out, _) = render_frame(&mut expired, size, vec![]);
        let exp_text = collect_text(&exp_out);
        assert!(exp_text.contains("23 Nov 2026"));
        assert!(exp_text.contains("18 min"));
    }

    #[test]
    fn all_section_04_and_05_frames_render_cleanly_at_standard_and_compact_sizes() {
        let frames = [
            "activity",
            "activityEmpty",
            "checks",
            "routeReport",
            "directReport",
            "sessionReport",
            "earlierSession",
            "apexReport",
            "account",
            "passes",
            "passesPaid",
            "passesSoon",
            "passesLow",
            "passesUsed",
            "passesExpired",
            "webAccount",
            "website",
            "websiteReturned",
            "websiteUnavailable",
            "restore",
            "accessOk",
            "accessOffline",
            "wrongAccount",
            "switchAccount",
            "devices",
            "deviceLimit",
            "removeConfirm",
            "removeAndroid",
            "removeIos",
            "deviceAvailable",
            "sessionLimit",
            "signOutConfirm",
            "compactAccount",
        ];
        for key in frames {
            for size in [Vec2::new(1200.0, 800.0), Vec2::new(960.0, 680.0)] {
                let mut state =
                    AppState::from_frame_key(key).unwrap_or_else(|| panic!("missing frame {key}"));
                let (out, _) = render_frame(&mut state, size, vec![]);
                assert!(!out.shapes.is_empty(), "{key} rendered empty at {size:?}");
            }
        }
    }
}
