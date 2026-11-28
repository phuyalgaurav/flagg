use std::time::Duration;

use eframe::egui::{self, Align, Layout, Rect, RichText, Vec2};

use crate::{
    catalog::{ArtStore, ArtVariant, Catalog, install_hint},
    state::{
        AccountSnapshot, AccountSubPage, Action, ActiveSessionState, ActivityTab, AppState,
        BillingBasis, ErrorCode, Page, RelayPreference, RouteComparisonSnapshot, RoutingPhase,
        WEBSITE_PRICING_URL, format_duration_short, game_region_label,
    },
    theme::{self, IconKind, NoticeTone, SP_MD, SP_SM, SP_XS, StepState, TextWeight, ThemeTokens},
};

struct RouteContext<'a> {
    game_id: &'a str,
    game_name: String,
    game_genre: String,
    region_label: &'static str,
    relay_preference: RelayPreference,
    resolved_relay_label: String,
}

impl<'a> RouteContext<'a> {
    fn resolve(state: &'a AppState, catalog: &Catalog) -> Self {
        let game_id = state
            .selection
            .game_id
            .as_deref()
            .unwrap_or("counter-strike-2");
        let catalog_game = catalog.find(game_id);
        let game_name = state
            .routing
            .active_session
            .as_ref()
            .filter(|s| s.game_id == game_id)
            .map(|s| s.game_name.clone())
            .or_else(|| catalog_game.map(|g| g.name.clone()))
            .unwrap_or_else(|| game_id.to_owned());
        let game_genre = catalog_game
            .map(|g| g.genre.clone())
            .unwrap_or_else(|| "Windows game".into());
        let game_region = state
            .routing
            .active_session
            .as_ref()
            .map(|s| s.game_region.clone())
            .unwrap_or_else(|| {
                if state.selection.game_region.is_empty() {
                    "sg".into()
                } else {
                    state.selection.game_region.clone()
                }
            });
        let region_label = game_region_label(&game_region);
        let relay_preference = state.selection.relay_preference;
        let resolved_relay_label = state
            .routing
            .active_session
            .as_ref()
            .map(|s| s.relay_label.clone())
            .or_else(|| {
                state
                    .routing
                    .comparison
                    .as_ref()
                    .and_then(|c| c.relay_label.clone())
            })
            .unwrap_or_else(|| relay_preference.label().to_owned());

        Self {
            game_id,
            game_name,
            game_genre,
            region_label,
            relay_preference,
            resolved_relay_label,
        }
    }
}

/// Renders Section 03 route measurement, live session, recovery, and `compactReady` views.
pub fn show(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let ctx = RouteContext::resolve(state, catalog);
    let compact = state.is_compact() || ui.available_width() < 820.0;

    if state.routing.phase.is_connected_forwarding() && !state.ui.minimized {
        // W08: cap live session timer refreshes to at most 1 Hz and pause when minimized.
        ui.ctx().request_repaint_after(Duration::from_secs(1));
    }

    match state.routing.phase {
        RoutingPhase::PermissionRequired => {
            render_setup(ui, state, art, theme, &ctx, compact, actions)
        }
        RoutingPhase::SetupDeclined => render_setup_declined(ui, theme, actions),
        RoutingPhase::InstallingService => render_installing(ui, state, theme, actions),
        RoutingPhase::Preparing | RoutingPhase::Measuring => {
            render_checking(ui, state, art, theme, &ctx, compact, actions);
        }
        RoutingPhase::Ready => {
            if compact {
                render_compact_ready(ui, state, art, theme, &ctx, actions);
            } else {
                render_ready(ui, state, art, theme, &ctx, actions);
            }
        }
        RoutingPhase::DirectBest => {
            render_direct_best(ui, state, art, theme, &ctx, compact, actions)
        }
        RoutingPhase::NoEvidence => {
            render_insufficient(ui, state, art, theme, &ctx, compact, actions)
        }
        RoutingPhase::Unsupported => {
            render_unsupported(ui, state, art, theme, &ctx, compact, actions)
        }
        RoutingPhase::Starting => render_starting(ui, state, art, theme, &ctx, compact, actions),
        RoutingPhase::Connected => render_live(ui, state, art, theme, &ctx, compact, actions),
        RoutingPhase::DuringRecheck => render_during_recheck(ui, state, theme, &ctx, actions),
        RoutingPhase::DirectSession => {
            render_direct_session(ui, state, art, theme, &ctx, compact, actions)
        }
        RoutingPhase::GameOpened => render_game_opened(ui, state, theme, &ctx, actions),
        RoutingPhase::Degraded => render_degraded(ui, state, art, theme, &ctx, compact, actions),
        RoutingPhase::Reconnecting => {
            render_reconnect(ui, state, art, theme, &ctx, compact, actions)
        }
        RoutingPhase::Stopping => render_stopping(ui, state, art, theme, &ctx, compact, actions),
        RoutingPhase::ServiceUnavailable => {
            render_service_error(ui, state, art, theme, &ctx, compact, actions);
        }
        RoutingPhase::LowBalance => {
            render_low_balance(ui, state, art, theme, &ctx, compact, actions)
        }
        RoutingPhase::Exhausted | RoutingPhase::AccessDenied => {
            render_exhausted(ui, state, art, theme, &ctx, compact, actions);
        }
        RoutingPhase::Idle => render_idle_fallback(ui, state, art, theme, &ctx, compact, actions),
    }
}

fn breadcrumb_bar(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    state: &AppState,
    actions: &mut Vec<Action>,
) {
    ui.horizontal_wrapped(|ui| {
        if theme::secondary_button(ui, theme, "Games", Some(IconKind::Back)).clicked() {
            actions.push(Action::BackToGamesLibrary);
        }
        if !state.routing.phase.is_session_active()
            && !matches!(
                state.routing.phase,
                RoutingPhase::PermissionRequired
                    | RoutingPhase::SetupDeclined
                    | RoutingPhase::InstallingService
            )
            && theme::ghost_link(ui, theme, "Route setup").clicked()
        {
            actions.push(Action::BackToGameDetail);
        }
    });
    ui.add_space(SP_XS);
}

#[allow(clippy::too_many_arguments)]
fn render_game_hero(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    art: &ArtStore,
    ctx: &RouteContext<'_>,
    pill_tone: NoticeTone,
    pill_label: &str,
    compact: bool,
) {
    let avail_w = ui.available_width().max(260.0);
    let hero_h = if compact {
        (76.0 * theme.text_scale).round()
    } else {
        (152.0 * theme.text_scale).round()
    };
    let hero_rect = theme::game_cover(
        ui,
        theme,
        art,
        ctx.game_id,
        &ctx.game_name,
        Vec2::new(avail_w, hero_h),
        12,
        ArtVariant::Hero,
    );
    theme::paint_hero_scrim(ui.painter(), hero_rect);

    let inner = hero_rect.shrink2(Vec2::new(
        if compact { 14.0 } else { 22.0 },
        if compact { 5.0 } else { 14.0 },
    ));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = if compact { 1.5 } else { 5.0 };
            theme::status_pill(ui, theme, pill_tone, pill_label);
            ui.label(
                RichText::new(&ctx.game_name)
                    .size(theme.font_size(if compact { 20.0 } else { 30.0 }))
                    .semibold()
                    .color(theme.ink),
            );
            let sub = if compact {
                format!(
                    "Game server · {}  ·  Relay preference · {}",
                    ctx.region_label,
                    ctx.relay_preference.short_label()
                )
            } else {
                format!(
                    "Game server: {}  ·  Relay preference: {}  ·  Windows · {}",
                    ctx.region_label,
                    ctx.relay_preference.label(),
                    ctx.game_genre
                )
            };
            ui.label(
                RichText::new(sub)
                    .size(theme.font_size(12.5))
                    .color(theme.muted),
            );
        });
    });
    ui.add_space(if compact { SP_XS } else { SP_SM });
}

fn two_column_responsive(
    ui: &mut egui::Ui,
    actions: &mut Vec<Action>,
    left: impl FnOnce(&mut egui::Ui, &mut Vec<Action>),
    right: impl FnOnce(&mut egui::Ui, &mut Vec<Action>),
) {
    let avail_w = ui.available_width();
    if avail_w >= 720.0 {
        let left_w = (avail_w * 0.65).clamp(430.0, 760.0);
        let right_w = (avail_w - left_w - SP_MD).max(210.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(left_w);
                    left(ui, actions);
                },
            );
            ui.add_space(SP_MD);
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(right_w);
                    right(ui, actions);
                },
            );
        });
    } else {
        left(ui, actions);
        ui.add_space(SP_SM);
        right(ui, actions);
    }
}

fn detail_rows(ui: &mut egui::Ui, theme: &ThemeTokens, rows: &[(&str, &str)]) {
    let narrow = ui.available_width() < 270.0;
    for (idx, (label, value)) in rows.iter().enumerate() {
        if idx > 0 {
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);
        }
        if narrow {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(
                    RichText::new(*label)
                        .size(theme.font_size(11.5))
                        .color(theme.muted),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(*value)
                            .size(theme.font_size(12.5))
                            .semibold()
                            .color(theme.ink),
                    )
                    .wrap(),
                );
            });
        } else {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(*label)
                        .size(theme.font_size(12.5))
                        .color(theme.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(*value)
                                .size(theme.font_size(12.5))
                                .semibold()
                                .color(theme.ink),
                        )
                        .wrap(),
                    );
                });
            });
        }
    }
}

fn context_pair_boxes(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    region_label: &str,
    relay_label: &str,
    read_only_note: Option<&str>,
) {
    let avail_w = ui.available_width();
    let box_render = |ui: &mut egui::Ui, icon: IconKind, heading: &str, val: &str| {
        theme::inner_card(ui, theme, |ui| {
            ui.horizontal(|ui| {
                let (icon_rect, _) =
                    ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                theme::paint_icon(ui.painter(), icon_rect, icon, theme.dim, 1.6);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(heading)
                            .size(theme.font_size(12.0))
                            .color(theme.muted),
                    );
                    ui.label(
                        RichText::new(val)
                            .size(theme.font_size(14.5))
                            .semibold()
                            .color(theme.ink),
                    );
                });
            });
        });
    };

    if avail_w >= 440.0 {
        let half_w = ((avail_w - SP_SM) * 0.5).max(180.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(half_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(half_w);
                    box_render(ui, IconKind::Globe, "Game-server region", region_label);
                },
            );
            ui.add_space(SP_SM);
            ui.allocate_ui_with_layout(
                Vec2::new(half_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(half_w);
                    box_render(ui, IconKind::Signal, "Relay preference", relay_label);
                },
            );
        });
    } else {
        box_render(ui, IconKind::Globe, "Game-server region", region_label);
        ui.add_space(SP_XS);
        box_render(ui, IconKind::Signal, "Relay preference", relay_label);
    }

    if let Some(note) = read_only_note {
        ui.add_space(SP_XS);
        ui.label(
            RichText::new(note)
                .size(theme.font_size(11.5))
                .color(theme.muted),
        );
    }
}

fn render_progress_bar(ui: &mut egui::Ui, theme: &ThemeTokens, progress: f32) {
    let w = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 6.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 3.0, theme.raised);
    let clamped = progress.clamp(0.0, 1.0);
    if clamped > 0.0 {
        let fill_rect = Rect::from_min_size(rect.min, Vec2::new((w * clamped).max(6.0), 6.0));
        ui.painter().rect_filled(fill_rect, 3.0, theme.accent);
    }
}

fn render_access_rail_card(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    account: &AccountSnapshot,
    active_session: bool,
) {
    theme::section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Routing access")
                .size(theme.font_size(16.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        let status_text = if account.is_exhausted() {
            "Exhausted"
        } else if active_session {
            "Active"
        } else {
            "Available"
        };
        let remaining = account.remaining_display();
        detail_rows(
            ui,
            theme,
            &[
                ("Current plan", account.plan_label()),
                ("Remaining access", remaining.as_str()),
                ("Status", status_text),
            ],
        );
    });
}

fn push_previous_checks(actions: &mut Vec<Action>) {
    actions.push(Action::Navigate(Page::Activity));
    actions.push(Action::SetActivityTab(ActivityTab::Checks));
}

fn find_linked_check_id(state: &AppState, game_id: &str) -> String {
    if let Some(cmp) = &state.routing.comparison {
        let candidate = format!("chk-{}", cmp.attempt_id);
        if state.activity.checks.iter().any(|c| c.id == candidate) {
            return candidate;
        }
    }
    let region_code = state
        .routing
        .active_session
        .as_ref()
        .map(|s| s.game_region.as_str())
        .unwrap_or_else(|| {
            if state.selection.game_region.is_empty() {
                "sg"
            } else {
                state.selection.game_region.as_str()
            }
        });
    let region_label = game_region_label(region_code);
    state
        .activity
        .checks
        .iter()
        .find(|c| {
            c.game_id == game_id
                && (c.game_region.eq_ignore_ascii_case(region_code)
                    || c.game_region.eq_ignore_ascii_case(region_label))
        })
        .or_else(|| state.activity.checks.iter().find(|c| c.game_id == game_id))
        .map(|c| c.id.clone())
        .unwrap_or_else(|| {
            if region_code.eq_ignore_ascii_case("in") {
                "chk-cs2-in".into()
            } else {
                "chk-cs2-sg".into()
            }
        })
}

fn render_setup(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Warning,
        "Setup required",
        compact,
    );
    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Windows routing setup")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("Install the signed Flagg routing service on this PC.")
                        .size(theme.font_size(14.5))
                        .semibold()
                        .color(theme.ink),
                );
                ui.label(
                    RichText::new(
                        "Flagg scopes routing strictly to approved game processes — browsers, launcher downloads, and unrelated apps stay on your normal connection.",
                    )
                    .size(theme.font_size(13.5))
                    .color(theme.muted),
                );
                ui.label(
                    RichText::new(
                        "Windows may ask for administrator permission to register the signed service and WFP driver. Verify the publisher before approving.",
                    )
                    .size(theme.font_size(13.5))
                    .color(theme.muted),
                );
                ui.add_space(SP_SM);
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Warning,
                    "Approval required",
                    "Flagg remains disconnected until setup and paired route checks finish.",
                );
                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button(
                        ui,
                        theme,
                        "Install routing service",
                        Some(IconKind::Shield),
                    )
                    .clicked()
                    {
                        actions.push(Action::StartWindowsSetup);
                    }
                    if theme::secondary_button(ui, theme, "Cancel", Some(IconKind::Close)).clicked()
                    {
                        actions.push(Action::DeclineWindowsSetup);
                    }
                    if theme::secondary_button(ui, theme, "Play direct", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::PlayDirect);
                    }
                });
            });
        },
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("This PC")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Platform", "Windows"),
                        ("Service", "Setup required"),
                        ("Route", "Direct"),
                        ("Traffic scope", "Per-game process"),
                    ],
                );
                ui.add_space(SP_SM);
                if theme::ghost_link(ui, theme, "Support and diagnostics").clicked() {
                    actions.push(Action::OpenAccountSubPage(AccountSubPage::Support));
                }
            });
        },
    );
}

fn render_setup_declined(ui: &mut egui::Ui, theme: &ThemeTokens, actions: &mut Vec<Action>) {
    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            theme::page_heading(
                ui,
                theme,
                "Windows setup was canceled",
                "Windows installation",
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::ghost_link(ui, theme, "Back to account").clicked() {
                actions.push(Action::OpenAccountSubPage(AccountSubPage::Overview));
            }
        });
    });

    theme::section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Flagg’s routing service was not installed.")
                .size(theme.font_size(17.5))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        ui.label(
            RichText::new("Try setup again when an administrator can approve it.")
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        ui.label(
            RichText::new("You can play on your normal internet connection in the meantime.")
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        ui.add_space(SP_MD);
        ui.separator();
        ui.add_space(SP_XS);
        ui.horizontal_wrapped(|ui| {
            if theme::primary_button(ui, theme, "Try setup again", Some(IconKind::Refresh))
                .clicked()
            {
                actions.push(Action::CheckRoute);
            }
            if theme::secondary_button(ui, theme, "Play direct", Some(IconKind::Arrow)).clicked() {
                actions.push(Action::PlayDirect);
            }
        });
    });
}

fn render_installing(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            theme::page_heading(ui, theme, "Installing routing components", "Flagg");
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::ghost_link(ui, theme, "Back to account").clicked() {
                actions.push(Action::OpenAccountSubPage(AccountSubPage::Overview));
            }
        });
    });

    theme::section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Windows is applying the signed setup package.")
                .size(theme.font_size(17.5))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_SM);
        let step = state.routing.setup_step;
        let steps = [
            (
                "Verify signed publisher & package hash",
                if step >= 1 {
                    StepState::Done
                } else {
                    StepState::Active
                },
            ),
            (
                "Register privileged Windows routing service",
                if step > 2 {
                    StepState::Done
                } else if step >= 1 {
                    StepState::Active
                } else {
                    StepState::Pending
                },
            ),
            (
                "Validate WFP per-game process driver",
                if step > 3 {
                    StepState::Done
                } else if step >= 3 {
                    StepState::Active
                } else {
                    StepState::Pending
                },
            ),
        ];
        theme::progress_steps(ui, theme, &steps);
        ui.add_space(SP_MD);
        ui.separator();
        ui.add_space(SP_XS);
        if theme::secondary_button(ui, theme, "Cancel setup", Some(IconKind::Close)).clicked() {
            actions.push(Action::DeclineWindowsSetup);
        }
    });
}

fn render_checking(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Warning,
        "Checking route",
        compact,
    );

    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new(format!("Checking route · {}", ctx.game_name))
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.label(
                    RichText::new("Sampling the direct connection and the eligible Flagg route over a 5-second paired probe window.")
                        .size(theme.font_size(12.5))
                        .color(theme.muted),
                );
                ui.add_space(SP_SM);
                context_pair_boxes(
                    ui,
                    theme,
                    ctx.region_label,
                    ctx.relay_preference.short_label(),
                    None,
                );
                ui.add_space(SP_SM);

                let is_measuring = state.routing.phase == RoutingPhase::Measuring;
                let steps = [
                    (
                        "Confirm approved game profile & targets",
                        if is_measuring {
                            StepState::Done
                        } else {
                            StepState::Active
                        },
                    ),
                    (
                        "Sample direct & Flagg paths (5s paired window)",
                        if is_measuring {
                            StepState::Active
                        } else {
                            StepState::Pending
                        },
                    ),
                    (
                        "Compute median probe RTT, p95, jitter & loss",
                        StepState::Pending,
                    ),
                ];
                theme::progress_steps(ui, theme, &steps);
                ui.add_space(SP_XS);

                theme::inner_card(ui, theme, |ui| {
                    let completed = state.routing.probes_completed;
                    let total = state.routing.probes_total.max(20);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new("Measuring both paths")
                                .size(theme.font_size(14.5))
                                .semibold()
                                .color(theme.ink),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{completed} / {total} probes"))
                                    .size(theme.font_size(12.0))
                                    .color(theme.muted),
                            );
                        });
                    });
                    ui.label(
                        RichText::new("Probe traffic uses no free time.")
                            .size(theme.font_size(12.0))
                            .color(theme.muted),
                    );
                    ui.add_space(SP_XS);
                    render_progress_bar(ui, theme, state.routing.probe_progress);
                });

                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                if theme::primary_button(ui, theme, "Cancel", Some(IconKind::Close)).clicked() {
                    actions.push(Action::CancelRouteCheck);
                }
            });
        },
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("How the check works")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                let flagg_path = if ctx.relay_preference == RelayPreference::Auto {
                    "Automatic relay selection".to_owned()
                } else {
                    format!("{} (selected relay)", ctx.relay_preference.short_label())
                };
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Destination", ctx.game_name.as_str()),
                        ("Game-server region", ctx.region_label),
                        ("Direct path", "Your normal connection"),
                        ("Flagg path", flagg_path.as_str()),
                        ("Requirement", "≥ 15 valid replies / 5s"),
                    ],
                );
                ui.add_space(SP_SM);
                if theme::ghost_link(ui, theme, "Previous route checks").clicked() {
                    push_previous_checks(actions);
                }
            });
        },
    );
}

fn comparison_cohort_footer(ui: &mut egui::Ui, theme: &ThemeTokens, cmp: &RouteComparisonSnapshot) {
    let flagg_replies = cmp.flagg.as_ref().map_or(0, |f| f.on_time_replies);
    let flagg_sent = cmp.flagg.as_ref().map_or(0, |f| f.sent);
    let source_note = if cmp.is_sample_data {
        "Example probe measurements (not in-game ping)"
    } else {
        "Comparable-target probes (not in-game ping)"
    };
    ui.label(
        RichText::new(format!(
            "Target cohort: {} · Samples: {}/{} direct, {}/{} Flagg · {} · {}",
            cmp.comparable_target,
            cmp.direct.on_time_replies,
            cmp.direct.sent,
            flagg_replies,
            flagg_sent,
            cmp.checked_at_label,
            source_note
        ))
        .size(theme.font_size(11.5))
        .color(theme.muted),
    );
}

fn render_ready(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    actions: &mut Vec<Action>,
) {
    let exhausted = state.account.is_exhausted();
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        if exhausted {
            NoticeTone::Danger
        } else {
            NoticeTone::Success
        },
        if exhausted {
            "Free time used"
        } else {
            "Flagg route ready"
        },
        false,
    );

    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            if let Some(cmp) = &state.routing.comparison {
                theme::route_comparison_card(ui, theme, cmp);
                ui.add_space(SP_XS);
                comparison_cohort_footer(ui, theme, cmp);
            } else {
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Info,
                    &format!("Route ready · {}", ctx.game_name),
                    "Comparable route check finished. Enable the Flagg route or play direct.",
                );
            }

            ui.add_space(SP_SM);
            theme::section_card(ui, theme, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button_enabled(
                        ui,
                        theme,
                        "Enable Flagg route",
                        Some(IconKind::Bolt),
                        !exhausted,
                    )
                    .clicked()
                    {
                        actions.push(Action::EnableFlaggRoute);
                    }
                    if theme::secondary_button(ui, theme, "Play direct", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::PlayDirect);
                    }
                    if exhausted
                        && theme::secondary_button(
                            ui,
                            theme,
                            "View passes on website",
                            Some(IconKind::Arrow),
                        )
                        .clicked()
                    {
                        actions.push(Action::OpenWebsiteUrl {
                            url: WEBSITE_PRICING_URL.into(),
                            for_passes: true,
                        });
                    }
                });
                if exhausted {
                    ui.add_space(SP_SM);
                    theme::notice_banner(
                        ui,
                        theme,
                        NoticeTone::Danger,
                        "Free routing time used",
                        "Start buttons are blocked until a pass is active on your account. Manage passes on the website or play direct.",
                    );
                }
            });
        },
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Route details")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                let target = state
                    .routing
                    .comparison
                    .as_ref()
                    .map_or("Comparable target", |c| c.comparable_target.as_str());
                let checked = state
                    .routing
                    .comparison
                    .as_ref()
                    .map_or("Just now", |c| c.checked_at_label.as_str());
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Recommended relay", ctx.resolved_relay_label.as_str()),
                        ("Game-server region", ctx.region_label),
                        ("Relay preference", ctx.relay_preference.label()),
                        ("Target cohort", target),
                        ("Checked", checked),
                        ("Source", "Paired route checks"),
                    ],
                );
                ui.add_space(SP_SM);
                if theme::ghost_link(ui, theme, "See previous checks").clicked() {
                    push_previous_checks(actions);
                }
            });
            ui.add_space(SP_SM);
            render_access_rail_card(ui, theme, &state.account, false);
        },
    );
}

fn render_compact_ready(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    actions: &mut Vec<Action>,
) {
    let exhausted = state.account.is_exhausted();
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Route comparison")
                .size(theme.font_size(20.0))
                .semibold()
                .color(theme.ink),
        );
        ui.label(
            RichText::new("Direct vs Flagg paired probe summary")
                .size(theme.font_size(12.0))
                .color(theme.muted),
        );
    });
    ui.add_space(4.0);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        if exhausted {
            NoticeTone::Danger
        } else {
            NoticeTone::Success
        },
        if exhausted {
            "Free time used"
        } else {
            "Flagg route ready"
        },
        true,
    );

    two_column_responsive(
        ui,
        actions,
        |ui, _actions| {
            if let Some(cmp) = &state.routing.comparison {
                theme::route_comparison_card(ui, theme, cmp);
                ui.add_space(2.0);
                let flagg_replies = cmp.flagg.as_ref().map_or(0, |f| f.on_time_replies);
                let flagg_sent = cmp.flagg.as_ref().map_or(0, |f| f.sent);
                ui.label(
                    RichText::new(format!(
                        "Cohort: {} · {}/{} direct, {}/{} Flagg · Not in-game ping",
                        cmp.comparable_target,
                        cmp.direct.on_time_replies,
                        cmp.direct.sent,
                        flagg_replies,
                        flagg_sent,
                    ))
                    .size(theme.font_size(11.0))
                    .color(theme.muted),
                );
            }
        },
        |ui, actions| {
            theme::inner_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Route details")
                        .size(theme.font_size(15.5))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(2.0);
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Game-server region", ctx.region_label),
                        ("Recommended relay", ctx.resolved_relay_label.as_str()),
                        ("Source", "Paired route probes"),
                    ],
                );
                ui.add_space(4.0);
                if theme::ghost_link(ui, theme, "Previous checks").clicked() {
                    push_previous_checks(actions);
                }
            });
            ui.add_space(4.0);
            theme::inner_card(ui, theme, |ui| {
                if exhausted {
                    theme::notice_banner(
                        ui,
                        theme,
                        NoticeTone::Danger,
                        "Free routing time used",
                        "Start buttons are blocked until a pass is active.",
                    );
                    ui.add_space(4.0);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    if theme::primary_button_enabled(
                        ui,
                        theme,
                        "Enable Flagg route",
                        Some(IconKind::Bolt),
                        !exhausted,
                    )
                    .clicked()
                    {
                        actions.push(Action::EnableFlaggRoute);
                    }
                    if theme::secondary_button(ui, theme, "Play direct", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::PlayDirect);
                    }
                    if theme::ghost_link(ui, theme, "Back to setup").clicked() {
                        actions.push(Action::BackToGameDetail);
                    }
                });
            });
        },
    );
}

fn render_direct_best(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Info,
        "Direct is best",
        compact,
    );

    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            if let Some(cmp) = &state.routing.comparison {
                theme::route_comparison_card(ui, theme, cmp);
                ui.add_space(SP_XS);
                comparison_cohort_footer(ui, theme, cmp);
            } else {
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Info,
                    &format!("Direct is best · {}", ctx.game_name),
                    "Your normal connection measured as fast as or faster than Flagg relays in this check.",
                );
            }

            ui.add_space(SP_SM);
            theme::section_card(ui, theme, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button(ui, theme, "Play direct", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::PlayDirect);
                    }
                    if theme::secondary_button(ui, theme, "Recheck route", Some(IconKind::Refresh))
                        .clicked()
                    {
                        actions.push(Action::CheckRoute);
                    }
                });
            });
        },
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Route details")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Recommended path", "Direct"),
                        ("Game-server region", ctx.region_label),
                        ("Relay preference", ctx.relay_preference.label()),
                        ("Source", "Paired route checks"),
                    ],
                );
                ui.add_space(SP_SM);
                if theme::ghost_link(ui, theme, "See previous checks").clicked() {
                    push_previous_checks(actions);
                }
            });
            ui.add_space(SP_SM);
            render_access_rail_card(ui, theme, &state.account, false);
        },
    );
}

fn render_insufficient(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Warning,
        "Not enough route data",
        compact,
    );

    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Not enough route data")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.label(
                    RichText::new("Too few comparable replies arrived to recommend a relay.")
                        .size(theme.font_size(13.0))
                        .color(theme.muted),
                );
                ui.add_space(SP_SM);

                let (reply_title, reply_detail) = if let Some(cmp) = &state.routing.comparison {
                    let f_on = cmp.flagg.as_ref().map_or(0, |f| f.on_time_replies);
                    let f_sent = cmp.flagg.as_ref().map_or(0, |f| f.sent);
                    (
                        format!(
                            "{} of {} valid replies",
                            cmp.direct.on_time_replies.min(f_on),
                            cmp.direct.sent.max(f_sent)
                        ),
                        format!(
                            "Direct: {}/{} replies · Flagg: {}/{} replies. At least 15 comparable replies per path over 5 seconds are needed.",
                            cmp.direct.on_time_replies, cmp.direct.sent, f_on, f_sent
                        ),
                    )
                } else {
                    (
                        "Fewer than 15 valid replies".into(),
                        "At least 15 replies per path are needed for a recommendation.".into(),
                    )
                };

                theme::notice_banner(ui, theme, NoticeTone::Warning, &reply_title, &reply_detail);
                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button(
                        ui,
                        theme,
                        "Check route again",
                        Some(IconKind::Refresh),
                    )
                    .clicked()
                    {
                        actions.push(Action::CheckRoute);
                    }
                    if theme::secondary_button(ui, theme, "Play direct", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::PlayDirect);
                    }
                });
            });
        },
        |ui, _actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Your connection")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Game", ctx.game_name.as_str()),
                        ("Game-server region", ctx.region_label),
                        ("Relay preference", ctx.relay_preference.label()),
                        ("Free time", "Route checks use no free time"),
                    ],
                );
            });
        },
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum UnavailableCause {
    ExplicitRelayUnavailable,
    MissingDestinations,
    UnsupportedProfile,
}

fn classify_unavailable(state: &AppState) -> UnavailableCause {
    let detail_lower = state
        .routing
        .error_detail
        .as_deref()
        .unwrap_or("")
        .to_ascii_lowercase();
    if state.selection.unavailable_selected_relay.is_some()
        || state.routing.error_code == Some(ErrorCode::RegionUnavailable)
        || (state.selection.relay_preference != RelayPreference::Auto
            && detail_lower.contains("relay"))
    {
        UnavailableCause::ExplicitRelayUnavailable
    } else if detail_lower.contains("destination") {
        UnavailableCause::MissingDestinations
    } else {
        UnavailableCause::UnsupportedProfile
    }
}

fn render_unsupported(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Warning,
        "Route unavailable",
        compact,
    );

    let cause = classify_unavailable(state);
    let (code_label, heading, explanation) = match cause {
        UnavailableCause::ExplicitRelayUnavailable => {
            let relay_name = state
                .selection
                .unavailable_selected_relay
                .as_deref()
                .unwrap_or_else(|| ctx.relay_preference.label());
            (
                ErrorCode::RegionUnavailable.as_str(),
                "Selected relay unavailable",
                format!(
                    "Your explicitly selected relay ({relay_name}) is unavailable for {} on {}. Choose another relay or play direct.",
                    ctx.game_name, ctx.region_label
                ),
            )
        }
        UnavailableCause::MissingDestinations => (
            ErrorCode::ProfileUnsupported.as_str(),
            "Approved destinations unavailable",
            format!(
                "Verified destination endpoints for {} on {} are missing or temporarily stale. Flagg will not route incomplete traffic.",
                ctx.game_name, ctx.region_label
            ),
        ),
        UnavailableCause::UnsupportedProfile => (
            ErrorCode::ProfileUnsupported.as_str(),
            "Route unavailable",
            format!(
                "{} on {} does not have an approved Windows routing profile yet.",
                ctx.game_name, ctx.region_label
            ),
        ),
    };

    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(heading)
                            .size(theme.font_size(18.0))
                            .semibold()
                            .color(theme.ink),
                    );
                    theme::status_pill(ui, theme, NoticeTone::Warning, code_label);
                });
                ui.label(
                    RichText::new(&explanation)
                        .size(theme.font_size(13.0))
                        .color(theme.muted),
                );
                if let Some(detail) = &state.routing.error_detail {
                    ui.label(
                        RichText::new(detail)
                            .size(theme.font_size(12.0))
                            .color(theme.dim),
                    );
                }
                ui.add_space(SP_SM);
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Warning,
                    "Direct play is available",
                    "Flagg leaves your game traffic on your normal connection.",
                );
                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if cause == UnavailableCause::ExplicitRelayUnavailable {
                        if theme::primary_button(
                            ui,
                            theme,
                            "Choose another relay",
                            Some(IconKind::Signal),
                        )
                        .clicked()
                        {
                            actions.push(Action::OpenRelayPicker);
                        }
                        if theme::secondary_button(ui, theme, "Play direct", Some(IconKind::Arrow))
                            .clicked()
                        {
                            actions.push(Action::PlayDirect);
                        }
                    } else {
                        if theme::primary_button(ui, theme, "Play direct", Some(IconKind::Arrow))
                            .clicked()
                        {
                            actions.push(Action::PlayDirect);
                        }
                        if theme::secondary_button(
                            ui,
                            theme,
                            "Choose another relay",
                            Some(IconKind::Signal),
                        )
                        .clicked()
                        {
                            actions.push(Action::OpenRelayPicker);
                        }
                    }
                    if theme::secondary_button(
                        ui,
                        theme,
                        "Choose another game",
                        Some(IconKind::Back),
                    )
                    .clicked()
                    {
                        actions.push(Action::BackToGamesLibrary);
                    }
                });
            });
        },
        |ui, _actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Your connection")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Game", ctx.game_name.as_str()),
                        ("Game-server region", ctx.region_label),
                        ("Relay preference", ctx.relay_preference.label()),
                        ("Direct play", "Uses your normal connection"),
                    ],
                );
            });
        },
    );
}

fn render_starting(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(ui, theme, art, ctx, NoticeTone::Info, "Starting", compact);

    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Starting Flagg route")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.label(
                    RichText::new("Flagg is validating the route to your game server.")
                        .size(theme.font_size(14.0))
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);

                let s = state.routing.start_step;
                let steps = [
                    (
                        "Routing access confirmed",
                        if s >= 1 {
                            StepState::Done
                        } else {
                            StepState::Active
                        },
                    ),
                    (
                        "Relay authorized",
                        if s >= 2 {
                            StepState::Done
                        } else if s == 1 {
                            StepState::Active
                        } else {
                            StepState::Pending
                        },
                    ),
                    (
                        "Validating game traffic forwarding",
                        if s >= 2 {
                            StepState::Active
                        } else {
                            StepState::Pending
                        },
                    ),
                ];
                theme::progress_steps(ui, theme, &steps);

                ui.add_space(SP_SM);
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Info,
                    "Still on the direct path",
                    "The connection changes only after service and relay forwarding are confirmed.",
                );
                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                if theme::secondary_button(ui, theme, "Cancel start", Some(IconKind::Close))
                    .clicked()
                {
                    actions.push(Action::CancelStartRoute);
                }
            });
        },
        |ui, _actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Selected route")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Game server", ctx.region_label),
                        ("Relay", ctx.resolved_relay_label.as_str()),
                        ("Relay preference", ctx.relay_preference.short_label()),
                        ("Game", ctx.game_name.as_str()),
                        ("State", "Direct until forwarding confirmed"),
                    ],
                );
            });
        },
    );
}

fn active_balance_tile(account: &AccountSnapshot) -> (&'static str, String, bool) {
    if account.active_pass() {
        ("Routing access", account.remaining_display(), false)
    } else {
        (
            "Free time left",
            format_duration_short(account.free_remaining_seconds),
            true,
        )
    }
}

fn render_kpi_strip(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    sess: &ActiveSessionState,
    account: &AccountSnapshot,
) {
    let forwarded = format_duration_short(sess.elapsed_seconds);
    let (bal_label, bal_val, accent_val) = active_balance_tile(account);
    let tiles = [
        ("Forwarded", forwarded.as_str(), false),
        ("Relay", sess.relay_label.as_str(), false),
        (bal_label, bal_val.as_str(), accent_val),
    ];

    let avail_w = ui.available_width();
    let tile_render = |ui: &mut egui::Ui, label: &str, value: &str, highlight: bool| {
        theme::inner_card(ui, theme, |ui| {
            ui.label(
                RichText::new(label)
                    .size(theme.font_size(12.0))
                    .color(theme.muted),
            );
            ui.label(
                RichText::new(value)
                    .size(theme.font_size(24.0))
                    .semibold()
                    .color(if highlight { theme.accent } else { theme.ink }),
            );
        });
    };

    if avail_w >= 540.0 {
        let tile_w = ((avail_w - SP_SM * 2.0) / 3.0).max(150.0);
        ui.horizontal_top(|ui| {
            for (i, (label, val, hi)) in tiles.iter().enumerate() {
                if i > 0 {
                    ui.add_space(SP_SM);
                }
                ui.allocate_ui_with_layout(
                    Vec2::new(tile_w, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(tile_w);
                        tile_render(ui, label, val, *hi);
                    },
                );
            }
        });
    } else {
        for (i, (label, val, hi)) in tiles.iter().enumerate() {
            if i > 0 {
                ui.add_space(SP_XS);
            }
            tile_render(ui, label, val, *hi);
        }
    }
}

fn render_live(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Success,
        "Flagg connected",
        compact,
    );

    let Some(sess) = &state.routing.active_session else {
        theme::notice_banner(
            ui,
            theme,
            NoticeTone::Warning,
            "Session state syncing",
            "Waiting for active session confirmation from the routing service.",
        );
        return;
    };

    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("Connected · {}", sess.game_name))
                            .size(theme.font_size(18.0))
                            .semibold()
                            .color(theme.ink),
                    );
                    theme::status_pill(ui, theme, NoticeTone::Success, "Flagg connected");
                });
                ui.label(
                    RichText::new("Forwarding is active for this game on this PC.")
                        .size(theme.font_size(12.5))
                        .color(theme.muted),
                );
                ui.add_space(SP_SM);

                context_pair_boxes(
                    ui,
                    theme,
                    game_region_label(&sess.game_region),
                    state.selection.relay_preference.short_label(),
                    Some("Active route selections are read-only while forwarding is connected."),
                );
                ui.add_space(SP_SM);

                render_kpi_strip(ui, theme, sess, &state.account);
                ui.add_space(SP_XS);

                let basis = match sess.billing_basis {
                    BillingBasis::PaidPass => {
                        format!("Pass active ({})", state.account.plan_label())
                    }
                    BillingBasis::Free => "Free-hour allowance".into(),
                };
                let process_status = if sess.process_verified {
                    "Process verified"
                } else {
                    "Pending process verification"
                };
                ui.label(
                    RichText::new(format!(
                        "Session health: Forwarding confirmed · {process_status} · {basis}"
                    ))
                    .size(theme.font_size(12.0))
                    .color(theme.muted),
                );

                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);

                // W06 four live controls: Disconnect, View route, Recheck, Open game
                ui.horizontal_wrapped(|ui| {
                    if theme::secondary_button(ui, theme, "Disconnect", Some(IconKind::Close))
                        .clicked()
                    {
                        actions.push(Action::EndRoutingSession);
                    }
                    if theme::secondary_button(ui, theme, "View route", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::OpenRouteCheckReport(find_linked_check_id(
                            state,
                            &sess.game_id,
                        )));
                    }
                    if theme::secondary_button(ui, theme, "Recheck route", Some(IconKind::Refresh))
                        .clicked()
                    {
                        actions.push(Action::RecheckActiveRoute);
                    }
                    if theme::primary_button(ui, theme, "Open game", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::OpenGameWindow);
                    }
                });
            });
        },
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Session details")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Game server", game_region_label(&sess.game_region)),
                        ("Selected relay", sess.relay_label.as_str()),
                        ("Relay preference", state.selection.relay_preference.label()),
                        ("Connection", "Flagg forwarding"),
                        ("Traffic scope", "Selected game only"),
                    ],
                );
                ui.add_space(SP_SM);
                if theme::ghost_link(ui, theme, "Previous route checks").clicked() {
                    push_previous_checks(actions);
                }
            });
        },
    );
}

fn render_during_recheck(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    actions: &mut Vec<Action>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            theme::page_heading(ui, theme, "Rechecking active route", "Flagg");
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::ghost_link(ui, theme, "Back to session").clicked() {
                actions.push(Action::KeepCurrentRoute);
            }
            theme::status_pill(ui, theme, NoticeTone::Success, "Flagg connected");
        });
    });

    theme::section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("The current relay stays active while new probes run.")
                .size(theme.font_size(17.5))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        ui.label(
            RichText::new(format!(
                "Flagg keeps {} active for {} ({}) and will not change your egress IP mid-match.",
                ctx.resolved_relay_label, ctx.game_name, ctx.region_label
            ))
            .size(theme.font_size(13.5))
            .color(theme.muted),
        );
        ui.add_space(SP_SM);
        let steps = [
            (
                "Keep active relay steady (no egress IP change)",
                StepState::Done,
            ),
            (
                "Sample paired direct & Flagg probe paths",
                StepState::Active,
            ),
            (
                "Preserve active session unless you approve switching",
                StepState::Pending,
            ),
        ];
        theme::progress_steps(ui, theme, &steps);
        ui.add_space(SP_SM);
        render_progress_bar(ui, theme, state.routing.probe_progress.max(0.4));
        ui.add_space(SP_MD);
        ui.separator();
        ui.add_space(SP_XS);
        if theme::secondary_button(ui, theme, "Keep current route", Some(IconKind::Back)).clicked()
        {
            actions.push(Action::KeepCurrentRoute);
        }
    });
}

fn render_direct_session(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Info,
        "Direct connection",
        compact,
    );

    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Playing direct")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("Your game uses your normal internet connection.")
                        .size(theme.font_size(14.5))
                        .semibold()
                        .color(theme.ink),
                );
                ui.label(
                    RichText::new("No optimized route is active.")
                        .size(theme.font_size(13.5))
                        .color(theme.muted),
                );
                ui.label(
                    RichText::new("Direct play does not use your free balance.")
                        .size(theme.font_size(13.5))
                        .color(theme.muted),
                );
                ui.add_space(SP_MD);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button(ui, theme, "Back to game", Some(IconKind::Back))
                        .clicked()
                    {
                        actions.push(Action::EndDirectSession);
                    }
                    if theme::secondary_button(ui, theme, "Check route", Some(IconKind::Refresh))
                        .clicked()
                    {
                        actions.push(Action::CheckRoute);
                    }
                });
            });
        },
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Game")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Game", ctx.game_name.as_str()),
                        ("Game-server region", ctx.region_label),
                        ("Relay preference", ctx.relay_preference.label()),
                    ],
                );
                ui.add_space(SP_SM);
                if theme::ghost_link(ui, theme, "Previous route checks").clicked() {
                    push_previous_checks(actions);
                }
            });
        },
    );
}

fn render_game_opened(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    actions: &mut Vec<Action>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            theme::page_heading(ui, theme, "Game is open", "Flagg");
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::ghost_link(ui, theme, "Back to session").clicked() {
                actions.push(Action::KeepCurrentRoute);
            }
            theme::status_pill(ui, theme, NoticeTone::Success, "Flagg connected");
        });
    });

    theme::section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Flagg is still forwarding this game’s traffic.")
                .size(theme.font_size(17.5))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        let hint = install_hint(ctx.game_id);
        let elapsed = state.routing.active_session.as_ref().map_or_else(
            || "0 min".into(),
            |s| format_duration_short(s.elapsed_seconds),
        );
        detail_rows(
            ui,
            theme,
            &[
                ("Game", ctx.game_name.as_str()),
                ("Launcher", hint.launcher.label()),
                ("Game server", ctx.region_label),
                ("Active relay", ctx.resolved_relay_label.as_str()),
                ("Forwarded", elapsed.as_str()),
            ],
        );
        ui.add_space(SP_MD);
        ui.separator();
        ui.add_space(SP_XS);
        ui.horizontal_wrapped(|ui| {
            if theme::primary_button(ui, theme, "Return to session", Some(IconKind::Back)).clicked()
            {
                actions.push(Action::KeepCurrentRoute);
            }
            if theme::secondary_button(ui, theme, "Disconnect", Some(IconKind::Close)).clicked() {
                actions.push(Action::EndRoutingSession);
            }
        });
    });
}

fn render_degraded(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Warning,
        "Connection degraded",
        compact,
    );

    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Connection degraded")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                let reason = state
                    .routing
                    .active_session
                    .as_ref()
                    .and_then(|s| s.degraded_reason.as_deref())
                    .unwrap_or("Current route checks show delayed or missing replies.");
                ui.label(
                    RichText::new(reason)
                        .size(theme.font_size(14.5))
                        .semibold()
                        .color(theme.ink),
                );
                ui.label(
                    RichText::new("The route remains active while Flagg checks the connection.")
                        .size(theme.font_size(13.5))
                        .color(theme.muted),
                );
                ui.label(
                    RichText::new("Rechecking keeps the current relay. Switching relays requires your approval.")
                        .size(theme.font_size(13.5))
                        .color(theme.muted),
                );
                ui.add_space(SP_SM);
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Warning,
                    "Protect an active match",
                    "Changing relay or egress IP can interrupt the game connection.",
                );
                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button(ui, theme, "Recheck route", Some(IconKind::Refresh))
                        .clicked()
                    {
                        actions.push(Action::RecheckActiveRoute);
                    }
                    if theme::secondary_button(ui, theme, "Reconnect", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::OpenReconnectPrompt);
                    }
                    if theme::secondary_button(ui, theme, "Switch to direct", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::PlayDirect);
                    }
                    if theme::secondary_button(ui, theme, "Disconnect", Some(IconKind::Close))
                        .clicked()
                    {
                        actions.push(Action::EndRoutingSession);
                    }
                });
            });
        },
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Session health")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                let elapsed = state.routing.active_session.as_ref().map_or_else(
                    || "0 min".into(),
                    |s| format_duration_short(s.elapsed_seconds),
                );
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Status", "Intermittent replies"),
                        ("Current relay", ctx.resolved_relay_label.as_str()),
                        ("Game server", ctx.region_label),
                        ("Forwarded", elapsed.as_str()),
                    ],
                );
                ui.add_space(SP_SM);
                if theme::ghost_link(ui, theme, "View route report").clicked() {
                    actions.push(Action::OpenRouteCheckReport(find_linked_check_id(
                        state,
                        ctx.game_id,
                    )));
                }
            });
        },
    );
}

fn render_reconnect(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Warning,
        "Reconnecting",
        compact,
    );

    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Reconnect this game")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                let reason = state
                    .routing
                    .active_session
                    .as_ref()
                    .and_then(|s| s.reconnecting_reason.as_deref())
                    .unwrap_or("Your connection changed while routing was active.");
                ui.label(
                    RichText::new(reason)
                        .size(theme.font_size(14.5))
                        .semibold()
                        .color(theme.ink),
                );
                ui.label(
                    RichText::new("Reconnect through Flagg to try using the route again.")
                        .size(theme.font_size(13.5))
                        .color(theme.muted),
                );
                ui.label(
                    RichText::new("If the relay or egress IP changes, the game may ask you to reconnect and rejoin the match.")
                        .size(theme.font_size(13.5))
                        .color(theme.muted),
                );
                ui.add_space(SP_SM);
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Warning,
                    "Explicit reconnect consent required",
                    "Switching relay egress IP can drop an active match connection. Choose Use direct connection if you prefer normal networking.",
                );
                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button(
                        ui,
                        theme,
                        "Reconnect with Flagg",
                        Some(IconKind::Refresh),
                    )
                    .clicked()
                    {
                        actions.push(Action::ReconnectFlaggRoute);
                    }
                    if theme::secondary_button(
                        ui,
                        theme,
                        "Use direct connection",
                        Some(IconKind::Arrow),
                    )
                    .clicked()
                    {
                        actions.push(Action::PlayDirect);
                    }
                    if theme::secondary_button(ui, theme, "Disconnect", Some(IconKind::Close))
                        .clicked()
                    {
                        actions.push(Action::EndRoutingSession);
                    }
                });
            });
        },
        |ui, _actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Connection change")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Game", ctx.game_name.as_str()),
                        ("Destination", ctx.region_label),
                        ("Relay", ctx.resolved_relay_label.as_str()),
                        ("Current path", "Recovering"),
                    ],
                );
            });
        },
    );
}

fn render_stopping(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Info,
        "Disconnecting",
        compact,
    );

    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Disconnecting")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("Flagg is restoring your normal connection.")
                        .size(theme.font_size(14.5))
                        .semibold()
                        .color(theme.ink),
                );
                ui.label(
                    RichText::new("The routing service is waiting for the stop confirmation.")
                        .size(theme.font_size(13.5))
                        .color(theme.muted),
                );
                ui.label(
                    RichText::new(
                        "The session report will show the confirmed forwarding interval.",
                    )
                    .size(theme.font_size(13.5))
                    .color(theme.muted),
                );
                ui.add_space(SP_SM);
                let steps = [
                    ("Stop requested", StepState::Done),
                    (
                        "Waiting for Windows service teardown confirmation",
                        StepState::Active,
                    ),
                    ("Record confirmed forwarding interval", StepState::Pending),
                ];
                theme::progress_steps(ui, theme, &steps);
                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                if theme::secondary_button(ui, theme, "View activity", Some(IconKind::Arrow))
                    .clicked()
                {
                    actions.push(Action::Navigate(Page::Activity));
                }
            });
        },
        |ui, _actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Session")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Game", ctx.game_name.as_str()),
                        ("Game server", ctx.region_label),
                        ("Relay", ctx.resolved_relay_label.as_str()),
                        ("Status", "Stop requested"),
                    ],
                );
            });
        },
    );
}

fn render_service_error(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Danger,
        "Service unavailable",
        compact,
    );

    let corr_id = state.ui.diagnostics.correlation_id.as_str();
    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Routing service unavailable")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("Flagg couldn’t connect to its Windows routing service.")
                        .size(theme.font_size(14.5))
                        .semibold()
                        .color(theme.ink),
                );
                ui.label(
                    RichText::new("Your normal connection is still available.")
                        .size(theme.font_size(13.5))
                        .color(theme.muted),
                );
                ui.label(
                    RichText::new("Repair the service before starting an optimized session.")
                        .size(theme.font_size(13.5))
                        .color(theme.muted),
                );
                ui.add_space(SP_SM);
                let banner_detail = format!(
                    "Support code · {} · Correlation ID · {}",
                    ErrorCode::ServiceUnavailable.as_str(),
                    corr_id
                );
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Danger,
                    "Windows service unavailable",
                    &banner_detail,
                );
                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button(ui, theme, "Repair service", Some(IconKind::Shield))
                        .clicked()
                    {
                        actions.push(Action::BeginServiceRepair);
                    }
                    if theme::secondary_button(ui, theme, "Retry", Some(IconKind::Refresh))
                        .clicked()
                    {
                        actions.push(Action::RefreshServiceStatus);
                    }
                    if theme::secondary_button(ui, theme, "Play direct", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::PlayDirect);
                    }
                });
            });
        },
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Need help?")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Support code", ErrorCode::ServiceUnavailable.as_str()),
                        ("Correlation ID", corr_id),
                    ],
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("Review what is included before exporting a diagnostic report.")
                        .size(theme.font_size(12.5))
                        .color(theme.muted),
                );
                ui.add_space(SP_XS);
                if theme::ghost_link(ui, theme, "Help and support").clicked() {
                    actions.push(Action::OpenAccountSubPage(AccountSubPage::Support));
                }
            });
        },
    );
}

fn render_low_balance(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Warning,
        "Flagg connected",
        compact,
    );

    let remaining = format_duration_short(state.account.free_remaining_seconds);
    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("5 minutes of free time left")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new(format!(
                        "You have {remaining} of optimized routing remaining."
                    ))
                    .size(theme.font_size(14.5))
                    .semibold()
                    .color(theme.ink),
                );
                ui.label(
                    RichText::new("Your session can continue until the allowance reaches zero.")
                        .size(theme.font_size(13.5))
                        .color(theme.muted),
                );
                ui.label(
                    RichText::new(
                        "At zero, Flagg disconnects and restores your regular connection.",
                    )
                    .size(theme.font_size(13.5))
                    .color(theme.muted),
                );
                ui.add_space(SP_SM);
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Warning,
                    "Still connected",
                    "A paid pass preserves any unused free time while the pass is active.",
                );
                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button(
                        ui,
                        theme,
                        "View passes on website",
                        Some(IconKind::Arrow),
                    )
                    .clicked()
                    {
                        actions.push(Action::OpenWebsiteUrl {
                            url: WEBSITE_PRICING_URL.into(),
                            for_passes: true,
                        });
                    }
                    if theme::secondary_button(ui, theme, "Keep playing", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::DismissLowBalanceWarning);
                    }
                    if theme::secondary_button(ui, theme, "Disconnect", Some(IconKind::Close))
                        .clicked()
                    {
                        actions.push(Action::EndRoutingSession);
                    }
                });
            });
        },
        |ui, _actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Routing access")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Free time remaining", remaining.as_str()),
                        ("Optimized session", "Active"),
                        ("Game", ctx.game_name.as_str()),
                        ("Relay", ctx.resolved_relay_label.as_str()),
                    ],
                );
            });
        },
    );
}

fn render_exhausted(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Danger,
        "Direct connection",
        compact,
    );

    two_column_responsive(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Free routing time used")
                            .size(theme.font_size(18.0))
                            .semibold()
                            .color(theme.ink),
                    );
                    theme::status_pill(
                        ui,
                        theme,
                        NoticeTone::Danger,
                        ErrorCode::AccessExhausted.as_str(),
                    );
                });
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("Your lifetime free hour has been used.")
                        .size(theme.font_size(14.5))
                        .semibold()
                        .color(theme.ink),
                );
                ui.label(
                    RichText::new("Flagg has stopped the optimized session and restored your normal connection.")
                        .size(theme.font_size(13.5))
                        .color(theme.muted),
                );
                ui.label(
                    RichText::new("Manage routing access on the Flagg website. Reinstalling or switching devices does not reset the free hour.")
                        .size(theme.font_size(13.5))
                        .color(theme.muted),
                );
                ui.add_space(SP_SM);
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Danger,
                    "Optimized routing blocked",
                    "Start buttons remain disabled until a website pass is active on your account.",
                );
                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button(
                        ui,
                        theme,
                        "View passes on website",
                        Some(IconKind::Arrow),
                    )
                    .clicked()
                    {
                        actions.push(Action::OpenWebsiteUrl {
                            url: WEBSITE_PRICING_URL.into(),
                            for_passes: true,
                        });
                    }
                    if theme::secondary_button(ui, theme, "Recheck access", Some(IconKind::Refresh))
                        .clicked()
                    {
                        actions.push(Action::RecheckAccess);
                    }
                    if theme::secondary_button(ui, theme, "Play direct", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::PlayDirect);
                    }
                    // W07: start buttons must stay blocked when access is exhausted.
                    let _ = theme::primary_button_enabled(
                        ui,
                        theme,
                        "Enable Flagg route",
                        Some(IconKind::Bolt),
                        false,
                    );
                });
            });
        },
        |ui, _actions| {
            theme::section_card(ui, theme, |ui| {
                ui.label(
                    RichText::new("Routing access")
                        .size(theme.font_size(17.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);
                detail_rows(
                    ui,
                    theme,
                    &[
                        ("Free balance", "0 min"),
                        ("Optimized session", "Disconnected"),
                        ("Paid pass", "None"),
                    ],
                );
            });
        },
    );
}

fn render_idle_fallback(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    ctx: &RouteContext<'_>,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    breadcrumb_bar(ui, theme, state, actions);
    render_game_hero(
        ui,
        theme,
        art,
        ctx,
        NoticeTone::Info,
        "Direct connection",
        compact,
    );
    theme::section_card(ui, theme, |ui| {
        ui.label(
            RichText::new(format!("Route setup · {}", ctx.game_name))
                .size(theme.font_size(18.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        context_pair_boxes(
            ui,
            theme,
            ctx.region_label,
            ctx.relay_preference.label(),
            None,
        );
        ui.add_space(SP_SM);
        ui.horizontal_wrapped(|ui| {
            if theme::primary_button(ui, theme, "Check route", Some(IconKind::Bolt)).clicked() {
                actions.push(Action::CheckRoute);
            }
            if theme::secondary_button(ui, theme, "Back to game setup", Some(IconKind::Back))
                .clicked()
            {
                actions.push(Action::BackToGameDetail);
            }
            if theme::secondary_button(ui, theme, "Play direct", Some(IconKind::Arrow)).clicked() {
                actions.push(Action::PlayDirect);
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::EntitlementState;
    use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape};

    fn render_at(
        state: &AppState,
        size: Vec2,
        events: Vec<Event>,
    ) -> (egui::FullOutput, Vec<Action>) {
        let context = egui::Context::default();
        let theme = theme::configure(&context, &state.preferences, state.ui.minimized);
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let mut actions = Vec::new();
        let screen = Rect::from_min_size(Pos2::ZERO, size);

        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        show(ui, state, &catalog, &art, &theme, &mut actions);
                    });
                });
            },
        );
        output.textures_delta.clear();
        (output, actions)
    }

    fn text_center(output: &egui::FullOutput, needle: &str) -> Option<Pos2> {
        #[derive(Clone, Copy)]
        enum MatchMode {
            Exact,
            Prefix,
            Contains,
        }
        fn find(shape: &Shape, needle: &str, mode: MatchMode) -> Option<Pos2> {
            match shape {
                Shape::Text(text) => {
                    let txt = text.galley.text().trim();
                    let matches = match mode {
                        MatchMode::Exact => txt == needle,
                        MatchMode::Prefix => txt.starts_with(needle),
                        MatchMode::Contains => txt.contains(needle),
                    };
                    if matches {
                        Some(text.pos + text.galley.rect.center().to_vec2())
                    } else {
                        None
                    }
                }
                Shape::Vec(shapes) => shapes.iter().find_map(|s| find(s, needle, mode)),
                _ => None,
            }
        }
        [MatchMode::Exact, MatchMode::Prefix, MatchMode::Contains]
            .into_iter()
            .find_map(|mode| {
                output
                    .shapes
                    .iter()
                    .find_map(|shape| find(&shape.shape, needle, mode))
            })
    }

    fn all_text(output: &egui::FullOutput) -> String {
        fn collect(shape: &Shape, out: &mut String) {
            match shape {
                Shape::Text(text) => {
                    out.push_str(text.galley.text());
                    out.push('\n');
                }
                Shape::Vec(shapes) => {
                    for s in shapes {
                        collect(s, out);
                    }
                }
                _ => {}
            }
        }
        let mut out = String::new();
        for shape in &output.shapes {
            collect(&shape.shape, &mut out);
        }
        out
    }

    fn click_button(state: &AppState, size: Vec2, label: &str) -> Vec<Action> {
        let context = egui::Context::default();
        let theme = theme::configure(&context, &state.preferences, state.ui.minimized);
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let screen = Rect::from_min_size(Pos2::ZERO, size);

        let run = |events| {
            let mut actions = Vec::new();
            let mut output = context.run_ui(
                RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| {
                    egui::CentralPanel::default().show(ui, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            show(ui, state, &catalog, &art, &theme, &mut actions);
                        });
                    });
                },
            );
            output.textures_delta.clear();
            (output, actions)
        };

        let (first, _) = run(vec![]);
        let pos = text_center(&first, label).unwrap_or_else(|| {
            panic!(
                "expected control {label:?} to be rendered; text:\n{}",
                all_text(&first)
            )
        });
        let press = Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        };
        let release = Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        };
        run(vec![Event::PointerMoved(pos), press]);
        let (_, actions) = run(vec![release]);
        actions
    }

    #[test]
    fn renders_all_section_03_route_workflow_frames_at_standard_and_compact() {
        let keys = [
            ("setup", "Windows routing setup"),
            ("setupDeclined", "Windows setup was canceled"),
            ("installing", "Installing routing components"),
            ("checking", "Checking route"),
            ("ready", "Paired route comparison"),
            ("directResult", "Direct is best"),
            ("insufficient", "Not enough route data"),
            ("unsupported", "Route unavailable"),
            ("startingRoute", "Starting Flagg route"),
            ("live", "Flagg connected"),
            ("duringRecheck", "Rechecking active route"),
            ("directSession", "Playing direct"),
            ("gameOpened", "Game is open"),
            ("degraded", "Connection degraded"),
            ("reconnect", "Reconnect this game"),
            ("stopping", "Disconnecting"),
            ("serviceError", "Routing service unavailable"),
            ("lowBalance", "5 minutes of free time left"),
            ("exhausted", "Free routing time used"),
            ("gameMumbaiCheck", "Mumbai"),
            ("gameMumbaiCheckResult", "Mumbai"),
            ("gameMumbaiCheckStart", "Starting Flagg route"),
            ("gameMumbaiCheckLive", "Flagg connected"),
            ("gameMumbaiCheckRecheck", "Rechecking active route"),
            ("gameMumbaiCheckStop", "Disconnecting"),
            ("gameManualCheck", "Bengaluru"),
            ("gameManualCheckResult", "Bengaluru"),
            ("gameManualCheckStart", "Starting Flagg route"),
            ("gameManualCheckLive", "Flagg connected"),
            ("gameManualCheckRecheck", "Rechecking active route"),
            ("gameManualCheckStop", "Disconnecting"),
            ("compactReady", "Route comparison"),
        ];

        for (key, expected_text) in keys {
            let state = AppState::from_frame_key(key).expect(key);
            for size in [Vec2::new(1000.0, 756.0), Vec2::new(780.0, 638.0)] {
                let (out, _) = render_at(&state, size, vec![]);
                let txt = all_text(&out);
                assert!(
                    txt.contains(expected_text),
                    "frame {key} at {size:?} missing {expected_text:?}; got:\n{txt}"
                );
            }
        }
    }

    #[test]
    fn compact_ready_fits_within_960x680_shell_budget_without_clipping() {
        let state = AppState::from_frame_key("compactReady").unwrap();
        for viewport in [Vec2::new(780.0, 590.0), Vec2::new(748.0, 604.0)] {
            let (out, _) = render_at(&state, viewport, vec![]);
            let bounds = Rect::from_min_size(Pos2::ZERO, viewport);
            for label in [
                "Route comparison",
                "Counter-Strike 2",
                "Median probe RTT",
                "81 ms",
                "49 ms",
                "Enable Flagg route",
                "Play direct",
                "Back to setup",
            ] {
                let center = text_center(&out, label)
                    .unwrap_or_else(|| panic!("missing {label} at {viewport:?}"));
                assert!(
                    bounds.contains(center),
                    "{label} at {center:?} overflowed {bounds:?}"
                );
            }
        }
    }

    #[test]
    fn ready_vs_starting_vs_connected_enforces_forwarding_confirmation_boundary() {
        let mut state = AppState::from_frame_key("ready").unwrap();
        let (ready_out, _) = render_at(&state, Vec2::new(1000.0, 756.0), vec![]);
        let ready_txt = all_text(&ready_out);
        assert!(ready_txt.contains("Enable Flagg route"));
        assert!(ready_txt.contains("cs2-relay-echo"));
        assert!(ready_txt.contains("Comparable-target probes"));
        assert!(!ready_txt.contains("Flagg connected"));

        let actions = click_button(&state, Vec2::new(1000.0, 756.0), "Enable Flagg route");
        assert!(
            actions
                .iter()
                .any(|a| matches!(a, Action::EnableFlaggRoute))
        );

        state.apply(Action::EnableFlaggRoute);
        assert_eq!(state.routing.phase, RoutingPhase::Starting);
        let (start_out, _) = render_at(&state, Vec2::new(1000.0, 756.0), vec![]);
        let start_txt = all_text(&start_out);
        assert!(start_txt.contains("Starting Flagg route"));
        assert!(start_txt.contains("Still on the direct path"));
        assert!(!start_txt.contains("Flagg connected"));

        // Unconfirmed forwarding cannot transition to Connected.
        let attempt_id = state.routing.attempt_id;
        state.apply(Action::SessionConfirmed {
            attempt_id,
            session: ActiveSessionState {
                session_id: Some("s1".into()),
                request_id: "start-1".into(),
                game_id: "counter-strike-2".into(),
                game_name: "Counter-Strike 2".into(),
                game_region: "sg".into(),
                relay_id: "in-blr-01".into(),
                relay_label: "Bengaluru".into(),
                forwarding_confirmed: false,
                elapsed_seconds: 0,
                started_at: None,
                last_tick_at: None,
                billing_basis: BillingBasis::Free,
                process_verified: true,
                degraded_reason: None,
                reconnecting_reason: None,
                five_min_warning_shown: false,
                five_min_warning_dismissed: false,
            },
        });
        assert_eq!(state.routing.phase, RoutingPhase::Starting);

        // Confirmed forwarding transitions to Connected and shows all 4 W06 controls.
        state.apply(Action::SessionConfirmed {
            attempt_id,
            session: ActiveSessionState {
                session_id: Some("s1".into()),
                request_id: "start-1".into(),
                game_id: "counter-strike-2".into(),
                game_name: "Counter-Strike 2".into(),
                game_region: "sg".into(),
                relay_id: "in-blr-01".into(),
                relay_label: "Bengaluru".into(),
                forwarding_confirmed: true,
                elapsed_seconds: 120,
                started_at: None,
                last_tick_at: None,
                billing_basis: BillingBasis::Free,
                process_verified: true,
                degraded_reason: None,
                reconnecting_reason: None,
                five_min_warning_shown: false,
                five_min_warning_dismissed: false,
            },
        });
        assert_eq!(state.routing.phase, RoutingPhase::Connected);
        let (live_out, _) = render_at(&state, Vec2::new(1000.0, 756.0), vec![]);
        let live_txt = all_text(&live_out);
        for control in ["Disconnect", "View route", "Recheck route", "Open game"] {
            assert!(live_txt.contains(control), "missing live control {control}");
        }
    }

    #[test]
    fn mumbai_and_manual_relay_flows_preserve_independent_context() {
        for key in [
            "gameMumbaiCheck",
            "gameMumbaiCheckResult",
            "gameMumbaiCheckStart",
            "gameMumbaiCheckLive",
            "gameMumbaiCheckRecheck",
            "gameMumbaiCheckStop",
        ] {
            let state = AppState::from_frame_key(key).unwrap();
            let (out, _) = render_at(&state, Vec2::new(1000.0, 756.0), vec![]);
            let txt = all_text(&out);
            assert!(txt.contains("Mumbai"), "{key} must display Mumbai region");
            assert!(
                txt.contains("Automatic") || txt.contains("Bengaluru"),
                "{key} must display relay context"
            );
        }

        for key in [
            "gameManualCheck",
            "gameManualCheckResult",
            "gameManualCheckStart",
            "gameManualCheckLive",
            "gameManualCheckRecheck",
            "gameManualCheckStop",
        ] {
            let state = AppState::from_frame_key(key).unwrap();
            let (out, _) = render_at(&state, Vec2::new(1000.0, 756.0), vec![]);
            let txt = all_text(&out);
            assert!(
                txt.contains("Singapore"),
                "{key} must preserve Singapore region"
            );
            assert!(
                txt.contains("Bengaluru"),
                "{key} must preserve Bengaluru manual relay"
            );
        }
    }

    #[test]
    fn unsupported_distinguishes_explicit_relay_vs_missing_destinations_vs_profile() {
        let mut relay_unavail = AppState::from_frame_key("unsupported").unwrap();
        relay_unavail.selection.relay_preference = RelayPreference::Singapore;
        relay_unavail.selection.unavailable_selected_relay = Some("Singapore".into());
        relay_unavail.routing.error_code = Some(ErrorCode::RegionUnavailable);
        let (out_r, _) = render_at(&relay_unavail, Vec2::new(1000.0, 756.0), vec![]);
        assert!(all_text(&out_r).contains("Selected relay unavailable"));
        let pick_actions = click_button(
            &relay_unavail,
            Vec2::new(1000.0, 756.0),
            "Choose another relay",
        );
        assert!(
            pick_actions
                .iter()
                .any(|a| matches!(a, Action::OpenRelayPicker))
        );

        let mut dest_missing = AppState::from_frame_key("unsupported").unwrap();
        dest_missing.routing.error_detail = Some("DESTINATION_FEED_UNAVAILABLE".into());
        let (out_d, _) = render_at(&dest_missing, Vec2::new(1000.0, 756.0), vec![]);
        assert!(all_text(&out_d).contains("Approved destinations unavailable"));

        let profile_unavail = AppState::from_frame_key("unsupported").unwrap();
        let (out_p, _) = render_at(&profile_unavail, Vec2::new(1000.0, 756.0), vec![]);
        assert!(all_text(&out_p).contains("Route unavailable"));
    }

    #[test]
    fn low_balance_dismiss_preserves_session_and_exhausted_blocks_start() {
        let mut low = AppState::from_frame_key("lowBalance").unwrap();
        let dismiss = click_button(&low, Vec2::new(1000.0, 756.0), "Keep playing");
        assert!(
            dismiss
                .iter()
                .any(|a| matches!(a, Action::DismissLowBalanceWarning))
        );
        low.apply(Action::DismissLowBalanceWarning);
        assert_eq!(low.routing.phase, RoutingPhase::Connected);
        assert!(low.routing.active_session.is_some());

        let exhausted = AppState::from_frame_key("exhausted").unwrap();
        let blocked_actions =
            click_button(&exhausted, Vec2::new(1000.0, 756.0), "Enable Flagg route");
        assert!(
            !blocked_actions
                .iter()
                .any(|a| matches!(a, Action::EnableFlaggRoute)),
            "start button must stay blocked when exhausted"
        );

        let mut ready_exhausted = AppState::from_frame_key("ready").unwrap();
        ready_exhausted.account.free_remaining_seconds = 0;
        ready_exhausted.account.entitlement = EntitlementState::FreeTier {
            remaining_seconds: 0,
            total_seconds: 3600,
        };
        let ready_blocked = click_button(
            &ready_exhausted,
            Vec2::new(1000.0, 756.0),
            "Enable Flagg route",
        );
        assert!(
            !ready_blocked
                .iter()
                .any(|a| matches!(a, Action::EnableFlaggRoute)),
            "ready screen Enable Flagg route must stay blocked when free time is exhausted"
        );
        // Play direct remains enabled.
        let play_direct = click_button(&exhausted, Vec2::new(1000.0, 756.0), "Play direct");
        assert!(play_direct.iter().any(|a| matches!(a, Action::PlayDirect)));
    }

    #[test]
    fn reconnect_requires_explicit_consent_and_degraded_offers_all_recovery_actions() {
        let mut degraded = AppState::from_frame_key("degraded").unwrap();
        let (deg_out, _) = render_at(&degraded, Vec2::new(1000.0, 756.0), vec![]);
        let deg_txt = all_text(&deg_out);
        for action_label in [
            "Recheck route",
            "Reconnect",
            "Switch to direct",
            "Disconnect",
        ] {
            assert!(deg_txt.contains(action_label), "missing {action_label}");
        }

        let switch_direct = click_button(&degraded, Vec2::new(1000.0, 756.0), "Switch to direct");
        assert!(
            switch_direct
                .iter()
                .any(|a| matches!(a, Action::PlayDirect))
        );

        let reconnect_prompt = click_button(&degraded, Vec2::new(1000.0, 756.0), "Reconnect");
        assert!(
            reconnect_prompt
                .iter()
                .any(|a| matches!(a, Action::OpenReconnectPrompt))
        );
        degraded.apply(Action::OpenReconnectPrompt);
        assert_eq!(degraded.routing.phase, RoutingPhase::Reconnecting);

        let stop_effects = degraded.apply(Action::PlayDirect);
        assert_eq!(degraded.routing.phase, RoutingPhase::DirectSession);
        assert!(degraded.routing.active_session.is_none());
        assert!(!stop_effects.is_empty());

        let reconnect = AppState::from_frame_key("reconnect").unwrap();
        let (rec_out, _) = render_at(&reconnect, Vec2::new(1000.0, 756.0), vec![]);
        let rec_txt = all_text(&rec_out);
        assert!(rec_txt.contains("Reconnect this game"));
        assert!(rec_txt.contains("Explicit reconnect consent required"));
        let confirm = click_button(&reconnect, Vec2::new(1000.0, 756.0), "Reconnect with Flagg");
        assert!(
            confirm
                .iter()
                .any(|a| matches!(a, Action::ReconnectFlaggRoute))
        );
        let use_direct = click_button(
            &reconnect,
            Vec2::new(1000.0, 756.0),
            "Use direct connection",
        );
        assert!(use_direct.iter().any(|a| matches!(a, Action::PlayDirect)));
    }

    #[test]
    fn setup_cancel_transitions_to_declined_and_service_error_exposes_correlation_id() {
        let setup = AppState::from_frame_key("setup").unwrap();
        let cancel_actions = click_button(&setup, Vec2::new(1000.0, 756.0), "Cancel");
        assert!(
            cancel_actions
                .iter()
                .any(|a| matches!(a, Action::DeclineWindowsSetup))
        );

        let err = AppState::from_frame_key("serviceError").unwrap();
        let (err_out, _) = render_at(&err, Vec2::new(1000.0, 756.0), vec![]);
        let err_txt = all_text(&err_out);
        assert!(err_txt.contains("SERVICE_UNAVAILABLE"));
        assert!(err_txt.contains("flg-diag-8421"));
        assert!(err_txt.contains("Repair service"));
        assert!(err_txt.contains("Retry"));
        assert!(err_txt.contains("Play direct"));
    }

    #[test]
    fn hero_scales_for_larger_text_and_linked_check_prefers_matching_region() {
        let mut state = AppState::from_frame_key("compactReady").unwrap();
        state.preferences.larger_text = true;
        let viewport = Vec2::new(780.0, 590.0);
        let (out, _) = render_at(&state, viewport, vec![]);
        let txt = all_text(&out);
        assert!(txt.contains("Flagg route ready"));
        assert!(txt.contains("Counter-Strike 2"));
        assert!(txt.contains("Game server"));

        let mut mumbai = AppState::from_frame_key("gameMumbaiCheckLive").unwrap();
        let mut mumbai_check = mumbai.activity.checks[0].clone();
        mumbai_check.id = "chk-cs2-in".into();
        mumbai_check.game_id = "counter-strike-2".into();
        mumbai_check.game_region = "Mumbai".into();
        mumbai.activity.checks.push(mumbai_check);
        assert_eq!(
            find_linked_check_id(&mumbai, "counter-strike-2"),
            "chk-cs2-in"
        );
    }
}
