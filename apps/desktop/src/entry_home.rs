//! Entry, authentication, and signed-in Home UI (`Section 01` + `compactHome` / `compactHome30`).

use eframe::egui::{
    self, Align2, Color32, FontId, Margin, Mesh, Pos2, Rect, RichText, Role, Sense, Shape, Stroke,
    StrokeKind, TextureHandle, Vec2, WidgetInfo, epaint::RectShape,
};

use crate::{
    catalog::{ArtStore, ArtVariant, Catalog},
    state::{
        AccountSnapshot, AccountSubPage, Action, AppState, AuthFlowState, EntitlementState,
        FREE_ALLOWANCE_SECONDS, Page, RoutingPhase, SignInFailure, TrendDays, TrendPoint,
        WEBSITE_PRICING_URL, format_duration_short, game_region_label,
    },
    theme::{
        IconKind, NoticeTone, SP_LG, SP_MD, SP_SM, SP_XS, TextWeight, ThemeTokens, card_heading,
        card_shadow, game_cover, ghost_link, icon_badge, inner_card, notice_banner, page_heading,
        paint_flagg_mark, paint_focus_ring, paint_icon, primary_button, secondary_button,
        section_card, status_pill,
    },
};

const COMPACT_BREAKPOINT: f32 = 860.0;

/// Renders the signed-out entry/authentication flow or the signed-in Home dashboard.
pub fn show(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    if !state.auth_flow.is_signed_in() {
        show_auth_flow(ui, state, art, theme, actions);
    } else {
        show_home(ui, state, catalog, art, theme, actions);
    }
}

fn show_auth_flow(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    if state.auth_flow == AuthFlowState::Welcome {
        show_welcome(ui, art, theme, actions);
        return;
    }

    let returning = !state.account.account_id.is_empty();
    let sign_in = Action::StartGoogleSignIn { returning };
    let (heading, detail, primary, secondary) = match state.auth_flow {
        AuthFlowState::Consent => (
            "What Flagg routes",
            "Flagg looks for a faster path to your game. Your first hour with Flagg is free and connection checks leave your balance intact.",
            ("Continue with Google", sign_in),
            Some(("Back", Action::BackToWelcome)),
        ),
        AuthFlowState::BrowserAuth { returning } => (
            "Continue in your browser",
            "Choose your Google account, then select “Connect Windows app”. Flagg will reopen automatically.",
            ("Restart sign-in", Action::StartGoogleSignIn { returning }),
            Some(("Cancel sign-in", Action::CancelSignIn)),
        ),
        AuthFlowState::Verifying => {
            centered_entry(ui, 620.0, 330.0, |ui| {
                entry_panel(ui, theme, 0.0, |ui| {
                    paint_flagg_mark(ui, art.flagg_mark(), 42.0, theme);
                    ui.add_space(SP_MD);
                    entry_heading(ui, theme, "Connecting this PC", 32.0);
                    entry_detail(
                        ui,
                        theme,
                        "Checking your account and saving your sign-in on this device.",
                    );
                    if theme.animations_enabled {
                        ui.add(egui::Spinner::new().size(24.0).color(theme.accent));
                    }
                });
            });
            return;
        }
        AuthFlowState::AuthCanceled => (
            "Sign-in canceled",
            "You can open a new sign-in link whenever you’re ready.",
            ("Try again on Flagg website", sign_in),
            Some(("Back to welcome", Action::BackToWelcome)),
        ),
        AuthFlowState::AuthExpired => (
            "Sign in again",
            "Reconnect this PC with the Google account you use on the Flagg website.",
            (
                "Continue with Google",
                Action::StartGoogleSignIn { returning: true },
            ),
            Some(("Back to welcome", Action::BackToWelcome)),
        ),
        AuthFlowState::SignedOut => (
            "You’re signed out",
            "Sign in on the website to connect this PC to your Flagg account.",
            (
                "Continue with Google",
                Action::StartGoogleSignIn { returning: true },
            ),
            None,
        ),
        AuthFlowState::AuthFailure(SignInFailure::VerificationUnavailable) => (
            "Connection interrupted",
            "Google sign-in finished. Reconnect to the internet and retry the account check here.",
            ("Retry account check", Action::RetryVerification),
            Some(("Cancel sign-in", Action::CancelSignIn)),
        ),
        AuthFlowState::AuthOffline | AuthFlowState::AuthFailure(_) => {
            let (heading, detail) = match state.auth_flow {
                AuthFlowState::AuthFailure(SignInFailure::AccountVerification) => (
                    "Couldn’t verify your Flagg account",
                    "Open a new sign-in link and try again.",
                ),
                AuthFlowState::AuthFailure(SignInFailure::Browser) => (
                    "Couldn’t open your browser",
                    "Set a default web browser on this computer and try again.",
                ),
                AuthFlowState::AuthFailure(SignInFailure::TimedOut) => (
                    "Sign-in link expired",
                    "Open a new link and complete sign-in on the Flagg website.",
                ),
                AuthFlowState::AuthFailure(SignInFailure::DeviceLimit) => (
                    "This account has no free device slots",
                    "Check your devices on the Flagg website or connect using a different account.",
                ),
                AuthFlowState::AuthFailure(SignInFailure::LocalStorage) => (
                    "Couldn’t save sign-in on this PC",
                    "Check that Flagg can write to your user profile, then try again.",
                ),
                _ => (
                    "Couldn’t complete sign-in",
                    "Check your connection and start again from Flagg.",
                ),
            };
            (
                heading,
                detail,
                ("Try again on Flagg website", sign_in),
                Some(("Back to welcome", Action::BackToWelcome)),
            )
        }
        AuthFlowState::Welcome | AuthFlowState::SignedIn => return,
    };

    centered_entry(ui, 660.0, 460.0, |ui| {
        entry_panel(ui, theme, 0.0, |ui| {
            paint_flagg_mark(ui, art.flagg_mark(), 42.0, theme);
            ui.add_space(SP_MD);
            entry_heading(ui, theme, heading, 30.0);
            ui.add_space(SP_SM);
            entry_detail(ui, theme, detail);
            if matches!(state.auth_flow, AuthFlowState::BrowserAuth { .. }) {
                ui.add_space(SP_MD);
                ui.horizontal(|ui| {
                    if theme.animations_enabled {
                        ui.add(egui::Spinner::new().size(15.0).color(theme.accent));
                    }
                    status_pill(ui, theme, NoticeTone::Info, "Waiting for sign-in");
                });
            }
            ui.add_space(SP_LG);
            ui.horizontal_wrapped(|ui| {
                if primary_button(ui, theme, primary.0, Some(IconKind::Arrow)).clicked() {
                    actions.push(primary.1);
                }
                if let Some((label, action)) = secondary
                    && secondary_button(ui, theme, label, None).clicked()
                {
                    actions.push(action);
                }
            });
        });
    });
}

fn centered_entry(
    ui: &mut egui::Ui,
    max_width: f32,
    height: f32,
    content: impl FnOnce(&mut egui::Ui),
) {
    let available = ui.available_width();
    let width = available.min(max_width);
    let top = ((ui.ctx().content_rect().height() - 88.0 - height) / 2.0).clamp(16.0, 110.0);
    ui.add_space(top);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space((available - width) / 2.0);
        ui.allocate_ui_with_layout(
            Vec2::new(width, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_max_width(width);
                ui.set_min_width(width);
                content(ui);
            },
        );
    });
}

fn entry_panel(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    height: f32,
    contents: impl FnOnce(&mut egui::Ui),
) {
    let width = ui.available_width();
    egui::Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(
            if theme.high_contrast { 1.5 } else { 1.0 },
            theme.border,
        ))
        .corner_radius(16)
        .inner_margin(Margin::same(38))
        .shadow(card_shadow(theme))
        .show(ui, |ui| {
            ui.set_min_width((width - 78.0).max(140.0));
            ui.set_min_height((height - 78.0).max(0.0));
            contents(ui);
        });
}

fn entry_heading(ui: &mut egui::Ui, theme: &ThemeTokens, text: &str, size: f32) {
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .size(theme.font_size(size))
                .semibold()
                .color(theme.ink),
        )
        .wrap(),
    );
}

fn entry_detail(ui: &mut egui::Ui, theme: &ThemeTokens, text: &str) {
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .size(theme.font_size(16.0))
                .color(theme.muted),
        )
        .wrap(),
    );
}

fn show_welcome(ui: &mut egui::Ui, art: &ArtStore, theme: &ThemeTokens, actions: &mut Vec<Action>) {
    const HEIGHT: f32 = 536.0;
    centered_entry(ui, 1120.0, HEIGHT, |ui| {
        let width = ui.available_width();
        let gap = SP_MD;
        let split = width >= 730.0;
        let form_width = if split { (width - gap) * 0.53 } else { width };
        let form = |ui: &mut egui::Ui, actions: &mut Vec<Action>| {
            entry_panel(ui, theme, if split { HEIGHT } else { 0.0 }, |ui| {
                let compact = form_width < 470.0;
                ui.spacing_mut().button_padding = Vec2::new(20.0, 12.0);
                ui.spacing_mut().interact_size.y = 48.0;
                ui.add_space(if compact { SP_XS } else { SP_SM });
                paint_flagg_mark(ui, art.flagg_mark(), 54.0, theme);
                ui.add_space(SP_MD);
                ui.label(
                    RichText::new("FLAGG DESKTOP")
                        .size(theme.font_size(10.5))
                        .semibold()
                        .color(theme.accent),
                );
                ui.add_space(4.0);
                entry_heading(
                    ui,
                    theme,
                    "Stay in the fight.",
                    if compact { 34.0 } else { 42.0 },
                );
                ui.add_space(SP_SM);
                ui.label(
                    RichText::new("Your first hour is free.")
                        .size(theme.font_size(21.0))
                        .semibold()
                        .color(theme.accent),
                );
                entry_detail(
                    ui,
                    theme,
                    "Find a faster route to your game. Setup and connection checks are free.",
                );
                ui.add_space(SP_LG);
                if primary_button(ui, theme, "Continue with Google", Some(IconKind::Arrow))
                    .clicked()
                {
                    actions.push(Action::StartGoogleSignIn { returning: false });
                }
                ui.add_space(SP_XS);
                ui.add(
                    egui::Label::new(
                        RichText::new("Your browser will open to connect this PC.")
                            .size(theme.font_size(13.0))
                            .color(theme.muted),
                    )
                    .wrap(),
                );
                ui.add_space(SP_MD);
                if ghost_link(ui, theme, "How routing works").clicked() {
                    actions.push(Action::OpenConsent);
                }
            });
        };
        if split {
            two_up_columns(
                ui,
                form_width,
                width - form_width - gap,
                gap,
                actions,
                form,
                |ui, _| {
                    let hero = art.welcome_hero();
                    let reveal = theme.animate(
                        ui.ctx(),
                        ui.scope_id().with("welcome-reveal"),
                        hero.is_some(),
                    );
                    paint_hero_container(ui, theme, hero, HEIGHT, 0, 0.5, |ui| {
                        if reveal < 1.0 && theme.animations_enabled {
                            ui.painter().rect_filled(
                                ui.min_rect(),
                                12,
                                theme.surface.gamma_multiply(1.0 - reveal),
                            );
                        }
                    });
                },
            );
        } else {
            form(ui, actions);
        }
    });
}

fn show_home(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let available_w = ui.available_width();
    let compact = state.ui.compact_layout || available_w < COMPACT_BREAKPOINT;
    let is_loading = state.ui.home_loading || state.analytics.loading;
    let is_offline = state.ui.home_offline || state.analytics.offline;
    let is_fresh = !is_loading
        && !is_offline
        && state.analytics.points_7d.is_empty()
        && state.analytics.points_30d.is_empty()
        && state.analytics.latest_check.is_none()
        && state.activity.sessions.is_empty();

    let subtitle = if is_loading {
        "Checking your account and recent activity."
    } else if is_offline {
        "Connection unavailable · Your last access status is shown below."
    } else {
        "Get ready to play and see what Flagg did for your games."
    };

    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            page_heading(ui, theme, "Home", subtitle);
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
            if is_offline {
                status_pill(ui, theme, NoticeTone::Warning, "Offline");
            } else if state.analytics.is_sample_data || state.activity.is_sample_data {
                status_pill(ui, theme, NoticeTone::Info, "Sample data");
            }
        });
    });

    if is_loading {
        show_home_hero(ui, state, catalog, art, theme, true, actions);
        ui.add_space(SP_SM);
        show_home_loading(ui, theme, compact);
        return;
    }

    if is_offline {
        show_home_offline_banner(ui, state, theme, actions);
        ui.add_space(SP_SM);
    }

    let gap = SP_MD;
    let plan_w = (available_w * 0.32).max(244.0 * theme.text_scale);
    let play_w = available_w - gap - plan_w;
    let show_split = play_w >= 370.0 * theme.text_scale;

    if show_split {
        two_up_columns(
            ui,
            play_w,
            plan_w,
            gap,
            actions,
            |ui, actions| show_home_hero(ui, state, catalog, art, theme, is_fresh, actions),
            |ui, actions| show_plan_card(ui, &state.account, theme, actions),
        );
    } else {
        show_home_hero(ui, state, catalog, art, theme, is_fresh, actions);
        ui.add_space(SP_SM);
        show_plan_card(ui, &state.account, theme, actions);
    }
    ui.add_space(SP_MD);

    if !compact && show_split {
        two_up_columns(
            ui,
            play_w,
            plan_w,
            gap,
            actions,
            |ui, actions| {
                show_route_performance_card(ui, state, theme, is_offline, actions);
                ui.add_space(SP_SM);
                show_recent_sessions_card(ui, state, art, theme, actions);
            },
            |ui, _| show_account_limits_card(ui, &state.account, theme),
        );
    } else {
        show_route_performance_card(ui, state, theme, is_offline, actions);
        ui.add_space(SP_SM);
        show_recent_sessions_card(ui, state, art, theme, actions);
        ui.add_space(SP_SM);
        show_account_limits_card(ui, &state.account, theme);
    }
}

fn show_home_loading(ui: &mut egui::Ui, theme: &ThemeTokens, compact: bool) {
    section_card(ui, theme, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Loading your account")
                    .size(theme.font_size(20.0))
                    .semibold()
                    .color(theme.ink),
            );
            if theme.animations_enabled {
                ui.spinner();
            }
        });
        ui.label(
            RichText::new("Checking routing access, device limits, and recent sessions.")
                .size(theme.font_size(14.0))
                .color(theme.muted),
        );
        ui.add_space(SP_SM);
        notice_banner(
            ui,
            theme,
            NoticeTone::Info,
            "Account status pending",
            "Flagg will show the latest plan and history after the account loads.",
        );
    });
    ui.add_space(SP_SM);

    // Preserve the signed-in dashboard grid geometry so loading transitions do not jump.
    let available_w = ui.available_width();
    if !compact && available_w >= COMPACT_BREAKPOINT {
        let gap = SP_MD;
        let left_w = ((available_w - gap) * 0.68).clamp(480.0, 900.0);
        let right_w = (available_w - gap - left_w).max(250.0);
        let mut empty = ();
        two_up_columns(
            ui,
            left_w,
            right_w,
            gap,
            &mut empty,
            |ui, _| {
                loading_placeholder_card(ui, theme, "Connection history", 180.0);
                ui.add_space(SP_SM);
                loading_placeholder_card(ui, theme, "Recent sessions", 120.0);
            },
            |ui, _| {
                loading_placeholder_card(ui, theme, "Your play time", 150.0);
                ui.add_space(SP_SM);
                loading_placeholder_card(ui, theme, "Account limits", 110.0);
            },
        );
    } else {
        loading_placeholder_card(ui, theme, "Connection history", 160.0);
        ui.add_space(SP_SM);
        loading_placeholder_card(ui, theme, "Your plan & limits", 120.0);
        ui.add_space(SP_SM);
        loading_placeholder_card(ui, theme, "Recent sessions", 110.0);
    }
}

fn loading_placeholder_card(ui: &mut egui::Ui, theme: &ThemeTokens, heading: &str, min_h: f32) {
    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new(heading)
                .size(theme.font_size(16.0))
                .semibold()
                .color(theme.muted),
        );
        ui.add_space(SP_XS);
        let bar_w = ui.available_width().max(60.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(bar_w, min_h), Sense::hover());
        let fill = if theme.animations_enabled {
            let time = ui.ctx().input(|input| input.time);
            let pulse = ((time * 2.6).sin() * 0.5 + 0.5) as f32;
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(50));
            theme.inner_surface.lerp_to_gamma(theme.raised, pulse)
        } else {
            theme.inner_surface
        };
        ui.painter().rect_filled(rect, 8.0, fill);
    });
}

fn show_home_offline_banner(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let last_confirmed = state
        .account
        .last_confirmed_at
        .as_deref()
        .unwrap_or("Not yet confirmed");
    let last_updated = state
        .analytics
        .last_updated
        .as_deref()
        .unwrap_or(last_confirmed);

    section_card(ui, theme, |ui| {
        let detail = format!(
            "Last confirmed {last_confirmed} · Last updated {last_updated}. Cached data never alters active routing or access."
        );
        notice_banner(
            ui,
            theme,
            NoticeTone::Warning,
            state
                .analytics
                .error
                .as_deref()
                .unwrap_or("Connection unavailable · Showing last verified snapshot"),
            &detail,
        );
        ui.add_space(SP_XS);
        ui.horizontal_wrapped(|ui| {
            if primary_button(ui, theme, "Retry", Some(IconKind::Refresh)).clicked() {
                actions.push(Action::RetryHomeLoad);
            }
            if secondary_button(ui, theme, "Manage access", Some(IconKind::Arrow)).clicked() {
                actions.push(Action::OpenAccountSubPage(AccountSubPage::Passes));
            }
        });
    });
}

fn show_home_hero(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    is_fresh: bool,
    actions: &mut Vec<Action>,
) {
    let compact = state.ui.compact_layout || ui.available_width() < 550.0;
    let live = state.routing.active_session.as_ref();
    let direct = state.routing.direct_session.as_ref();
    let session_in_progress = state.routing.phase.is_session_active()
        || state.routing.phase == RoutingPhase::DirectSession
        || state.routing.phase == RoutingPhase::Measuring;
    let game_id = live
        .map(|session| session.game_id.as_str())
        .or_else(|| direct.map(|session| session.game_id.as_str()))
        .or(state.selection.game_id.as_deref())
        .unwrap_or("counter-strike-2");
    let game_name = live
        .map(|session| session.game_name.as_str())
        .or_else(|| catalog.find(game_id).map(|game| game.name.as_str()))
        .unwrap_or("Counter-Strike 2");
    let game_region = live
        .map(|session| session.game_region.as_str())
        .or_else(|| direct.map(|session| session.game_region.as_str()))
        .unwrap_or(&state.selection.game_region);
    let eyebrow = match state.routing.phase {
        RoutingPhase::DirectSession => "Direct session",
        RoutingPhase::Connected | RoutingPhase::LowBalance | RoutingPhase::GameOpened => {
            "Relay connected"
        }
        RoutingPhase::DuringRecheck => "Rechecking relay",
        phase if session_in_progress => phase.label(),
        _ => "Get ready to play",
    };
    let title = if is_fresh && !session_in_progress {
        "Pick a game to get started"
    } else {
        game_name
    };
    let detail = if let Some(session) = live.filter(|session| session.forwarding_confirmed)
        && state.routing.phase.is_connected_forwarding()
    {
        format!(
            "{} server · {} with Flagg",
            game_region_label(game_region),
            format_duration_short(session.elapsed_seconds)
        )
    } else if state.routing.phase == RoutingPhase::DirectSession {
        format!(
            "Direct connection · {} server",
            game_region_label(game_region)
        )
    } else if is_fresh && !session_in_progress {
        "Choose a game and connect in one click.".to_owned()
    } else if game_region.trim().is_empty() {
        "Choose where you play to get started.".to_owned()
    } else {
        format!("{} server", game_region_label(game_region))
    };
    let detail = if !is_fresh
        && !session_in_progress
        && let Some(game) = catalog.find(game_id)
    {
        format!("{detail} · {} · {}", game.genre, game.publisher)
    } else {
        detail
    };

    let hero_tex = art.get(game_id, ArtVariant::Hero);
    let pad = if compact { 14 } else { 22 };
    let min_h = if compact { 154.0 } else { 172.0 };
    paint_hero_container(ui, theme, hero_tex, min_h, pad, 0.36, |ui| {
        let tone = match state.routing.phase {
            RoutingPhase::Degraded | RoutingPhase::Reconnecting => NoticeTone::Warning,
            _ if state.routing.phase.is_connected_forwarding()
                || state.routing.phase == RoutingPhase::DirectSession =>
            {
                NoticeTone::Success
            }
            _ => NoticeTone::Info,
        };
        status_pill(ui, theme, tone, eyebrow);
        ui.add_space(2.0);
        ui.add(
            egui::Label::new(
                RichText::new(title)
                    .size(theme.font_size(if compact { 26.0 } else { 34.0 }))
                    .semibold()
                    .color(theme.ink),
            )
            .wrap(),
        );
        ui.add(
            egui::Label::new(
                RichText::new(detail)
                    .size(theme.font_size(13.0))
                    .color(theme.ink),
            )
            .wrap(),
        );
        ui.add_space(SP_SM);
        ui.horizontal_wrapped(|ui| {
            if session_in_progress {
                if primary_button(ui, theme, "View session", Some(IconKind::Arrow)).clicked() {
                    actions.push(Action::OpenCurrentSession);
                }
            } else if is_fresh {
                if primary_button(ui, theme, "Find your game", Some(IconKind::Arrow)).clicked() {
                    actions.push(Action::BackToGamesLibrary);
                }
            } else {
                if primary_button(ui, theme, "Connect", Some(IconKind::Bolt)).clicked() {
                    actions.push(Action::Connect);
                }
                if secondary_button(ui, theme, "Change game", None).clicked() {
                    actions.push(Action::BackToGamesLibrary);
                }
            }
        });
    });
}

fn two_up_columns<S>(
    ui: &mut egui::Ui,
    left_w: f32,
    right_w: f32,
    gap: f32,
    state: &mut S,
    add_left: impl FnOnce(&mut egui::Ui, &mut S),
    add_right: impl FnOnce(&mut egui::Ui, &mut S),
) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_min_width(left_w);
                ui.set_max_width(left_w);
                add_left(ui, state);
            },
        );
        ui.allocate_ui_with_layout(
            Vec2::new(right_w, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_min_width(right_w);
                ui.set_max_width(right_w);
                add_right(ui, state);
            },
        );
    });
}

fn show_plan_card(
    ui: &mut egui::Ui,
    account: &AccountSnapshot,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let width = ui.available_width();
    egui::Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(
            if theme.high_contrast { 1.5 } else { 1.0 },
            theme.soft_accent_border,
        ))
        .corner_radius(14)
        .inner_margin(16)
        .shadow(card_shadow(theme))
        .show(ui, |ui| {
            ui.set_min_width((width - 34.0).max(160.0));
            card_heading(
                ui,
                theme,
                IconKind::Clock,
                NoticeTone::Info,
                "Your play time",
                None,
            );
            ui.add_space(SP_XS);

            let (headline, subtitle, detail_line, value_color, bar_color) =
                match &account.entitlement {
                    EntitlementState::FreeTier { .. } => {
                        let headline = if !account.free_balance_known {
                            "Balance unavailable".to_owned()
                        } else if account.free_remaining_seconds == FREE_ALLOWANCE_SECONDS {
                            "1 hour".to_owned()
                        } else {
                            format_duration_short(account.free_remaining_seconds)
                        };
                        let subtitle = if !account.free_balance_known {
                            "Your free time will be checked when you start routing"
                        } else if account.is_exhausted() {
                            "Your lifetime free hour is used"
                        } else if account.free_remaining_seconds == FREE_ALLOWANCE_SECONDS {
                            "of optimized play, on us"
                        } else {
                            "left of your free hour"
                        };
                        let color = if account.is_exhausted() {
                            theme.danger
                        } else if account.is_low_free_balance() {
                            theme.amber
                        } else {
                            theme.ink
                        };
                        let bar = if account.is_exhausted() {
                            theme.danger
                        } else if account.is_low_free_balance() {
                            theme.amber
                        } else {
                            theme.accent
                        };
                        (headline, subtitle.to_owned(), None, color, bar)
                    }
                    EntitlementState::PaidPass {
                        expires_at_label,
                        remaining_hours,
                        ..
                    } => {
                        let headline = paid_pass_remaining_value(*remaining_hours);
                        let soon = account.is_pass_expiring_soon();
                        let subtitle = if soon {
                            format!("Expires soon · {expires_at_label}")
                        } else {
                            format!("remaining on your pass · Expires {expires_at_label}")
                        };
                        let free_note = (account.free_balance_known
                            && account.free_remaining_seconds > 0)
                            .then(|| {
                                format!(
                                    "Free balance intact: {}",
                                    format_duration_short(account.free_remaining_seconds)
                                )
                            });
                        let color = if soon { theme.amber } else { theme.ink };
                        let bar = if soon { theme.amber } else { theme.green };
                        (headline, subtitle, free_note, color, bar)
                    }
                    EntitlementState::ExpiredPass {
                        plan_name,
                        expired_at_label,
                        free_remaining_seconds,
                    } => {
                        let headline = "Pass expired".to_owned();
                        let subtitle = format!("{plan_name} expired on {expired_at_label}");
                        let balance_note = if *free_remaining_seconds > 0 {
                            format!(
                                "Free balance available: {} of 60 min",
                                format_duration_short(*free_remaining_seconds)
                            )
                        } else {
                            "No free balance remaining · Renew to start routing".to_owned()
                        };
                        (
                            headline,
                            subtitle,
                            Some(balance_note),
                            theme.amber,
                            theme.amber,
                        )
                    }
                };

            ui.label(
                RichText::new(headline)
                    .size(theme.font_size(26.0))
                    .semibold()
                    .color(value_color),
            );
            ui.add(
                egui::Label::new(
                    RichText::new(subtitle)
                        .size(theme.font_size(12.5))
                        .color(theme.muted),
                )
                .wrap(),
            );
            if let Some(detail) = detail_line {
                ui.add(
                    egui::Label::new(
                        RichText::new(detail)
                            .size(theme.font_size(12.0))
                            .color(theme.ink),
                    )
                    .wrap(),
                );
            }

            ui.add_space(SP_XS);
            let bar_w = ui.available_width();
            let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(bar_w, 6.0), Sense::hover());
            ui.painter().rect_filled(bar_rect, 3.0, theme.raised);
            let frac = theme.animate_progress(
                ui.ctx(),
                ui.scope_id().with("plan_progress_fraction"),
                account.progress_fraction(),
            );
            if frac > 0.001 {
                let fill_w = (bar_w * frac).max(4.0).min(bar_w);
                let fill_rect = Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, 6.0));
                ui.painter().rect_filled(fill_rect, 3.0, bar_color);
            }

            ui.add_space(SP_SM);
            let needs_website_cta = account.is_exhausted()
                || matches!(account.entitlement, EntitlementState::ExpiredPass { .. });
            if needs_website_cta {
                ui.horizontal_wrapped(|ui| {
                    if primary_button(ui, theme, "View passes on website", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::OpenWebsiteUrl {
                            url: WEBSITE_PRICING_URL.into(),
                            for_passes: true,
                        });
                    }
                });
            } else if ghost_link(ui, theme, "Passes and free time").clicked() {
                actions.push(Action::OpenAccountSubPage(AccountSubPage::Passes));
            }
        });
}

fn show_account_limits_card(ui: &mut egui::Ui, account: &AccountSnapshot, theme: &ThemeTokens) {
    section_card(ui, theme, |ui| {
        card_heading(
            ui,
            theme,
            IconKind::Shield,
            NoticeTone::Success,
            "Account limits",
            None,
        );
        ui.add_space(SP_XS);
        limit_row(
            ui,
            theme,
            IconKind::Monitor,
            "Registered devices",
            &format!("{} of {}", account.devices.len(), account.max_devices),
        );
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(6.0);
        limit_row(
            ui,
            theme,
            IconKind::Bolt,
            "Optimized sessions",
            &format!(
                "{} of {}",
                account.active_sessions_count, account.max_sessions
            ),
        );
    });
}

fn limit_row(ui: &mut egui::Ui, theme: &ThemeTokens, icon: IconKind, label: &str, value: &str) {
    ui.horizontal_wrapped(|ui| {
        let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
        paint_icon(ui.painter(), icon_rect, icon, theme.muted, 1.5);
        ui.label(
            RichText::new(label)
                .size(theme.font_size(12.5))
                .color(theme.muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(value)
                    .size(theme.font_size(12.5))
                    .semibold()
                    .color(theme.ink),
            );
        });
    });
}

fn show_route_performance_card(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    is_offline: bool,
    actions: &mut Vec<Action>,
) {
    let points = state.analytics.active_points();
    let summary = state
        .analytics
        .latest_check
        .as_ref()
        .and_then(|check| check.paired_diff_ms)
        .filter(|gain| state.preferences.analytics_enabled && gain.is_finite() && *gain >= 1.0)
        .map_or_else(
            || "Paired target probe RTT · Median ms".to_owned(),
            |gain| format!("Latest check: {gain:.0} ms lower median"),
        );
    section_card(ui, theme, |ui| {
        if ui.available_width() >= 420.0 {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        icon_badge(ui, theme, IconKind::Signal, NoticeTone::Info, 32.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(
                                RichText::new("Connection history")
                                    .size(theme.font_size(16.5))
                                    .semibold()
                                    .color(theme.ink),
                            );
                            ui.label(
                                RichText::new(&summary)
                                    .size(theme.font_size(12.0))
                                    .color(theme.muted),
                            );
                        });
                    });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !points.is_empty() && state.preferences.analytics_enabled {
                        trend_range_toggle(ui, theme, state.analytics.days, actions);
                    }
                });
            });
        } else {
            card_heading(
                ui,
                theme,
                IconKind::Signal,
                NoticeTone::Info,
                "Connection history",
                Some(&summary),
            );
            if !points.is_empty() && state.preferences.analytics_enabled {
                ui.add_space(4.0);
                trend_range_toggle(ui, theme, state.analytics.days, actions);
            }
        }

        if !state.preferences.analytics_enabled {
            ui.add_space(SP_SM);
            notice_banner(
                ui,
                theme,
                NoticeTone::Info,
                "Route history collection is disabled",
                "Turn on analytics collection in Settings to record paired probe trends. Account access and recent sessions remain available.",
            );
            ui.add_space(SP_XS);
            if secondary_button(ui, theme, "Open settings", Some(IconKind::Arrow)).clicked() {
                actions.push(Action::OpenAccountSubPage(AccountSubPage::Settings));
            }
            return;
        }

        if points.is_empty() && state.analytics.latest_check.is_none() {
            ui.add_space(SP_SM);
            inner_card(ui, theme, |ui| {
                ui.set_min_width((ui.available_width() - 26.0).max(160.0));
                ui.horizontal_top(|ui| {
                    let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                    paint_icon(
                        ui.painter(),
                        icon_rect,
                        IconKind::Signal,
                        if is_offline {
                            theme.amber
                        } else {
                            theme.accent
                        },
                        1.8,
                    );
                    ui.vertical(|ui| {
                        let (title, body) = if is_offline {
                            (
                                "Route history unavailable",
                                "Reconnect to refresh paired route history.",
                            )
                        } else {
                            (
                                "No route checks yet",
                                "Run a connection check to start your history.",
                            )
                        };
                        ui.label(
                            RichText::new(title)
                                .size(theme.font_size(16.0))
                                .semibold()
                                .color(theme.ink),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(body)
                                    .size(theme.font_size(13.0))
                                    .color(theme.muted),
                            )
                            .wrap(),
                        );
                        ui.add_space(SP_XS);
                        ui.horizontal_wrapped(|ui| {
                            if secondary_button(ui, theme, "Choose a game", Some(IconKind::Arrow))
                                .clicked()
                            {
                                actions.push(Action::Navigate(Page::Games));
                            }
                            if is_offline
                                && primary_button(ui, theme, "Retry", Some(IconKind::Refresh))
                                    .clicked()
                            {
                                actions.push(Action::RetryHomeLoad);
                            }
                        });
                    });
                });
            });
            return;
        }

        ui.add_space(SP_XS);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().interact_size.y = 18.0;
            paint_legend_swatch(ui, theme.blue, true);
            ui.label(
                RichText::new("Direct (dashed)")
                    .size(theme.font_size(11.5))
                    .color(theme.muted),
            );
            ui.add_space(SP_XS);
            paint_legend_swatch(ui, theme.accent, false);
            ui.label(
                RichText::new("Flagg (solid)")
                    .size(theme.font_size(11.5))
                    .color(theme.muted),
            );
        });
        if let Some(cohort) = &state.analytics.cohort {
            ui.label(
                RichText::new(format!(
                    "{} · {} server · Relay: {} · {}",
                    cohort.game_name, cohort.game_region, cohort.relay_label, cohort.device_label
                ))
                .size(theme.font_size(11.5))
                .color(theme.muted),
            );
        }

        let viewport_is_compact = state.is_compact()
            || ui.ctx().content_rect().width() < crate::state::COMPACT_WIDTH_BREAKPOINT;
        if viewport_is_compact && let Some(latest) = &state.analytics.latest_check {
            ui.add_space(SP_XS);
            show_latest_check_strip(ui, theme, latest);
        }
        ui.add_space(SP_XS);
        paint_paired_probe_chart(ui, theme, points, state.analytics.days);

        if !viewport_is_compact && let Some(latest) = &state.analytics.latest_check {
            ui.add_space(SP_SM);
            show_latest_check_strip(ui, theme, latest);
        }

        ui.add_space(SP_SM);
        show_accessible_summary_table(ui, theme, points, state.analytics.days);
    });
}

fn trend_range_toggle(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    active: TrendDays,
    actions: &mut Vec<Action>,
) {
    egui::Frame::new()
        .fill(theme.inner_surface)
        .stroke(Stroke::new(1.0, theme.border))
        .corner_radius(7)
        .inner_margin(3)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (days, label) in [(TrendDays::Days7, "7 days"), (TrendDays::Days30, "30 days")]
                {
                    let selected = active == days;
                    let btn = egui::Button::new(
                        RichText::new(label)
                            .size(theme.font_size(12.0))
                            .semibold()
                            .color(if selected { theme.ink } else { theme.muted }),
                    )
                    .fill(if selected {
                        theme.raised
                    } else {
                        Color32::TRANSPARENT
                    })
                    .stroke(Stroke::new(
                        if selected && theme.high_contrast {
                            1.5
                        } else {
                            0.0
                        },
                        theme.accent,
                    ))
                    .corner_radius(5)
                    .min_size(Vec2::new(66.0, 28.0));
                    let resp = ui.add(btn);
                    resp.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, label));
                    paint_focus_ring(ui, theme, &resp, 5.0);
                    if resp.clicked() && !selected {
                        actions.push(Action::SetTrendDays(days));
                    }
                }
            });
        });
}

fn paint_legend_swatch(ui: &mut egui::Ui, color: Color32, dashed: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(22.0, 14.0), Sense::hover());
    let y = rect.center().y;
    let stroke = Stroke::new(2.0, color);
    if dashed {
        paint_dashed_segment(
            ui.painter(),
            Pos2::new(rect.left(), y),
            Pos2::new(rect.right(), y),
            5.0,
            3.0,
            stroke,
        );
    } else {
        ui.painter().line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            stroke,
        );
    }
    ui.painter().circle_filled(rect.center(), 3.0, color);
}

#[derive(Clone, Debug, PartialEq)]
struct ChartBounds {
    min_ms: f32,
    max_ms: f32,
    ticks: [f32; 4],
}

fn compute_chart_bounds(points: &[TrendPoint]) -> ChartBounds {
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    for pt in points {
        if pt.pairs == 0 {
            continue;
        }
        for val in [pt.direct_median_ms, pt.flagg_median_ms]
            .into_iter()
            .flatten()
        {
            if val.is_finite() && val >= 0.0 {
                lo = lo.min(val);
                hi = hi.max(val);
            }
        }
    }
    if !lo.is_finite() || !hi.is_finite() {
        return ChartBounds {
            min_ms: 25.0,
            max_ms: 100.0,
            ticks: [25.0, 50.0, 75.0, 100.0],
        };
    }
    let min_ms = ((lo / 25.0).floor() * 25.0).clamp(0.0, 25.0);
    let mut max_ms = ((hi / 25.0).ceil() * 25.0).max(100.0);
    if max_ms <= min_ms {
        max_ms = min_ms + 75.0;
    }
    let step = (max_ms - min_ms) / 3.0;
    ChartBounds {
        min_ms,
        max_ms,
        ticks: [min_ms, min_ms + step, min_ms + step * 2.0, max_ms],
    }
}

/// Splits a daily series into contiguous runs, breaking on days with `pairs == 0` or missing RTT.
fn contiguous_series_runs(
    points: &[TrendPoint],
    pick: impl Fn(&TrendPoint) -> Option<f32>,
) -> Vec<Vec<(usize, f32)>> {
    let mut runs: Vec<Vec<(usize, f32)>> = Vec::new();
    let mut current: Vec<(usize, f32)> = Vec::new();
    for (idx, pt) in points.iter().enumerate() {
        let valid = if pt.pairs == 0 {
            None
        } else {
            pick(pt).filter(|v| v.is_finite() && *v >= 0.0)
        };
        if let Some(ms) = valid {
            current.push((idx, ms));
        } else if !current.is_empty() {
            runs.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        runs.push(current);
    }
    runs
}

fn paint_paired_probe_chart(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    points: &[TrendPoint],
    days: TrendDays,
) {
    let bounds = compute_chart_bounds(points);
    let chart_w = ui.available_width().max(220.0);
    let chart_h = 128.0;
    let (outer_rect, response) =
        ui.allocate_exact_size(Vec2::new(chart_w, chart_h), Sense::hover());

    let valid_days = points.iter().filter(|p| p.pairs > 0).count();
    let a11y_label = format!(
        "{}-day paired target probe RTT chart with {} measured days and {} gap days.",
        days.count(),
        valid_days,
        points.len().saturating_sub(valid_days),
    );
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &a11y_label));

    let painter = ui.painter();
    let left_pad = theme.font_size(46.0);
    let right_pad = 12.0;
    let top_pad = 10.0;
    let bottom_pad = theme.font_size(24.0);
    let plot = Rect::from_min_max(
        Pos2::new(outer_rect.left() + left_pad, outer_rect.top() + top_pad),
        Pos2::new(
            (outer_rect.right() - right_pad).max(outer_rect.left() + left_pad + 40.0),
            (outer_rect.bottom() - bottom_pad).max(outer_rect.top() + top_pad + 40.0),
        ),
    );

    let map_y = |ms: f32| -> f32 {
        let t = ((ms - bounds.min_ms) / (bounds.max_ms - bounds.min_ms).max(1.0)).clamp(0.0, 1.0);
        plot.bottom() - t * plot.height()
    };
    let count = points.len();
    let map_x = |idx: usize| -> f32 {
        if count <= 1 {
            plot.center().x
        } else {
            plot.left() + (idx as f32 / (count - 1) as f32) * plot.width()
        }
    };

    let axis_font = FontId::proportional(theme.font_size(10.5));
    for (i, tick) in bounds.ticks.iter().enumerate() {
        let y = map_y(*tick);
        painter.line_segment(
            [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
            Stroke::new(1.0, theme.border),
        );
        let label = if i == 3 {
            format!("{tick:.0} ms")
        } else {
            format!("{tick:.0}")
        };
        painter.text(
            Pos2::new(outer_rect.left() + 2.0, y),
            Align2::LEFT_CENTER,
            label,
            axis_font.clone(),
            theme.dim,
        );
    }

    // Plot Direct (dashed) first so Flagg (solid) sits cleanly above when overlapping.
    let direct_runs = contiguous_series_runs(points, |p| p.direct_median_ms);
    let direct_stroke = Stroke::new(1.8, theme.blue);
    for run in &direct_runs {
        for pair in run.windows(2) {
            let p0 = Pos2::new(map_x(pair[0].0), map_y(pair[0].1));
            let p1 = Pos2::new(map_x(pair[1].0), map_y(pair[1].1));
            paint_dashed_segment(painter, p0, p1, 6.0, 4.0, direct_stroke);
        }
        for &(idx, ms) in run {
            let center = Pos2::new(map_x(idx), map_y(ms));
            painter.circle_filled(center, 3.5, theme.blue);
            painter.circle_stroke(center, 3.5, Stroke::new(1.0, theme.inner_surface));
        }
    }

    let flagg_runs = contiguous_series_runs(points, |p| p.flagg_median_ms);
    let flagg_stroke = Stroke::new(2.4, theme.accent);
    for run in &flagg_runs {
        if run.len() >= 2 {
            let pts: Vec<Pos2> = run
                .iter()
                .map(|&(i, ms)| Pos2::new(map_x(i), map_y(ms)))
                .collect();
            painter.add(Shape::line(pts, flagg_stroke));
        }
        for &(idx, ms) in run {
            let center = Pos2::new(map_x(idx), map_y(ms));
            painter.circle_filled(center, 3.8, theme.accent);
            painter.circle_stroke(center, 3.8, Stroke::new(1.2, theme.inner_surface));
        }
    }

    // X-axis date ticks.
    if !points.is_empty() {
        let label_indices: Vec<usize> = if (count <= 8 && plot.width() >= 360.0) || count <= 2 {
            (0..count).collect()
        } else {
            let mut idxs = Vec::new();
            let steps = 4usize;
            for s in 0..=steps {
                let idx = (s * (count - 1)) / steps;
                if idxs.last() != Some(&idx) {
                    idxs.push(idx);
                }
            }
            idxs
        };
        for idx in label_indices {
            let align = if idx == 0 {
                Align2::LEFT_TOP
            } else if idx == count - 1 {
                Align2::RIGHT_TOP
            } else {
                Align2::CENTER_TOP
            };
            painter.text(
                Pos2::new(map_x(idx), plot.bottom() + 6.0),
                align,
                &points[idx].date_label,
                axis_font.clone(),
                theme.dim,
            );
        }
    }

    // Interactive hover inspection showing date, RTTs, and pair count.
    let hovered_idx = response.hover_pos().and_then(|pos| {
        if points.is_empty() || !plot.expand(8.0).contains(pos) {
            return None;
        }
        if count == 1 {
            return Some(0);
        }
        let frac = ((pos.x - plot.left()) / plot.width().max(1.0)).clamp(0.0, 1.0);
        Some((frac * (count - 1) as f32).round() as usize)
    });

    if let Some(idx) = hovered_idx {
        let hx = map_x(idx);
        painter.line_segment(
            [Pos2::new(hx, plot.top()), Pos2::new(hx, plot.bottom())],
            Stroke::new(1.0, theme.control_border),
        );
        let pt = &points[idx];
        let inspect = if pt.pairs == 0 {
            format!("{} · No paired measurements", pt.date_label)
        } else {
            let d = pt
                .direct_median_ms
                .map(|v| format!("{v:.0} ms"))
                .unwrap_or_else(|| "—".into());
            let f = pt
                .flagg_median_ms
                .map(|v| format!("{v:.0} ms"))
                .unwrap_or_else(|| "—".into());
            format!(
                "{} · Direct {d} / Flagg {f} · {} pair{}",
                pt.date_label,
                pt.pairs,
                if pt.pairs == 1 { "" } else { "s" }
            )
        };
        ui.label(
            RichText::new(inspect)
                .size(theme.font_size(11.5))
                .semibold()
                .color(theme.accent),
        );
    }
}

fn paint_dashed_segment(
    painter: &egui::Painter,
    p0: Pos2,
    p1: Pos2,
    dash_len: f32,
    gap_len: f32,
    stroke: Stroke,
) {
    let delta = p1 - p0;
    let total = delta.length();
    if total <= 0.5 {
        return;
    }
    let dir = delta / total;
    let mut dist = 0.0;
    while dist < total {
        let end = (dist + dash_len).min(total);
        painter.line_segment([p0 + dir * dist, p0 + dir * end], stroke);
        dist += dash_len + gap_len;
    }
}

fn show_latest_check_strip(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    check: &crate::state::RouteComparisonSnapshot,
) {
    ui.label(
        RichText::new(format!(
            "Latest eligible check · {} · Target probe RTT ({} sent/path)",
            check.checked_at_label, check.direct.sent
        ))
        .size(theme.font_size(11.5))
        .color(theme.muted),
    );
    ui.add_space(4.0);

    let flagg_m = check.flagg.as_ref();
    let fmt_ms = |v: Option<f32>| -> String {
        v.map(|ms| format!("{ms:.0} ms"))
            .unwrap_or_else(|| "Unavailable".into())
    };
    let diff_note = check
        .paired_diff_ms
        .map(|d| format!("Direct − Flagg = {d:+.0} ms"))
        .unwrap_or_else(|| "Single-path check".into());

    let cells = [
        (
            "Median probe RTT",
            fmt_ms(flagg_m.and_then(|f| f.median_ms)),
            format!("Direct {} · {}", fmt_ms(check.direct.median_ms), diff_note),
        ),
        (
            "95th percentile RTT",
            fmt_ms(flagg_m.and_then(|f| f.p95_ms)),
            format!("Direct {}", fmt_ms(check.direct.p95_ms)),
        ),
        (
            "Probe jitter",
            fmt_ms(flagg_m.and_then(|f| f.jitter_ms)),
            format!("Direct {}", fmt_ms(check.direct.jitter_ms)),
        ),
        (
            "Probe loss",
            flagg_m
                .map(|f| f.loss_label())
                .unwrap_or_else(|| "Unavailable".into()),
            format!("Direct {}", check.direct.loss_label()),
        ),
    ];

    let total_w = ui.available_width();
    let cols = if total_w >= 540.0 && theme.text_scale <= 1.05 {
        4
    } else if total_w >= 340.0 {
        2
    } else {
        1
    };
    let gap = SP_XS;
    let card_w = ((total_w - gap * (cols - 1) as f32) / cols as f32).max(120.0);

    for row in cells.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (label, primary, secondary) in row.iter() {
                ui.allocate_ui_with_layout(
                    Vec2::new(card_w, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_min_width(card_w);
                        ui.set_max_width(card_w);
                        inner_card(ui, theme, |ui| {
                            ui.set_min_width((card_w - 28.0).max(80.0));
                            ui.label(
                                RichText::new(*label)
                                    .size(theme.font_size(11.0))
                                    .color(theme.muted),
                            );
                            ui.label(
                                RichText::new(primary.as_str())
                                    .size(theme.font_size(15.0))
                                    .semibold()
                                    .color(theme.accent),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(secondary.as_str())
                                        .size(theme.font_size(11.0))
                                        .color(theme.muted),
                                )
                                .wrap(),
                            );
                        });
                    },
                );
            }
        });
        ui.add_space(4.0);
    }
}

fn show_accessible_summary_table(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    points: &[TrendPoint],
    days: TrendDays,
) {
    let collapsible = points.len() > 8;
    let toggle_id = ui.scope_id().with("trend_summary_expanded");
    let expanded = if collapsible {
        ui.ctx()
            .data_mut(|d| *d.get_temp_mut_or_default::<bool>(toggle_id))
    } else {
        true
    };

    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!("Route probe data table ({} days)", days.count()))
                .size(theme.font_size(12.5))
                .semibold()
                .color(theme.ink),
        );
        if collapsible {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let toggle_text = if expanded {
                    "Compact table"
                } else {
                    "Expand all rows"
                };
                let btn = ui.add(
                    egui::Button::new(
                        RichText::new(toggle_text)
                            .size(theme.font_size(11.5))
                            .color(theme.accent),
                    )
                    .frame(false),
                );
                btn.widget_info(|| {
                    WidgetInfo::selected(
                        Role::Button,
                        true,
                        expanded,
                        "Toggle full route probe data table",
                    )
                });
                paint_focus_ring(ui, theme, &btn, 4.0);
                if btn.clicked() {
                    ui.ctx().data_mut(|d| d.insert_temp(toggle_id, !expanded));
                }
            });
        }
    });
    ui.add_space(4.0);

    if collapsible && !expanded {
        let compact_h = 168.0;
        egui::ScrollArea::vertical()
            .id_salt(("home_trend_table", days.count()))
            .min_scrolled_height(compact_h)
            .max_height(compact_h)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                show_trend_table_grid(ui, theme, points, days);
            });
    } else {
        show_trend_table_grid(ui, theme, points, days);
    }
}

fn show_trend_table_grid(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    points: &[TrendPoint],
    days: TrendDays,
) {
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = 20.0;
        ui.spacing_mut().item_spacing.y = 4.0;
        egui::Grid::new(("home_trend_table_grid", days.count()))
            .num_columns(4)
            .spacing([18.0, 4.0])
            .striped(true)
            .show(ui, |ui| {
                for hdr in ["Date", "Direct ms", "Flagg ms", "Pairs"] {
                    ui.label(
                        RichText::new(hdr)
                            .size(theme.font_size(11.0))
                            .semibold()
                            .color(theme.muted),
                    );
                }
                ui.end_row();

                for pt in points {
                    let direct_str = if pt.pairs == 0 {
                        "No data".into()
                    } else {
                        pt.direct_median_ms
                            .map(|v| format!("{v:.0} ms"))
                            .unwrap_or_else(|| "No data".into())
                    };
                    let flagg_str = if pt.pairs == 0 {
                        "No data".into()
                    } else {
                        pt.flagg_median_ms
                            .map(|v| format!("{v:.0} ms"))
                            .unwrap_or_else(|| "No data".into())
                    };
                    let row_a11y = format!(
                        "{}: Direct {direct_str}, Flagg {flagg_str}, {} paired checks",
                        pt.date_label, pt.pairs
                    );
                    let date_resp = ui.add(
                        egui::Label::new(
                            RichText::new(pt.date_label.as_str())
                                .size(theme.font_size(11.5))
                                .color(theme.ink),
                        )
                        .sense(Sense::focusable_noninteractive()),
                    );
                    date_resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, &row_a11y));
                    paint_focus_ring(ui, theme, &date_resp, 4.0);

                    ui.label(
                        RichText::new(direct_str.as_str())
                            .size(theme.font_size(11.5))
                            .color(if pt.pairs == 0 { theme.dim } else { theme.ink }),
                    );
                    ui.label(
                        RichText::new(flagg_str.as_str())
                            .size(theme.font_size(11.5))
                            .color(if pt.pairs == 0 {
                                theme.dim
                            } else {
                                theme.accent
                            }),
                    );
                    ui.label(
                        RichText::new(pt.pairs.to_string())
                            .size(theme.font_size(11.5))
                            .color(theme.muted),
                    );
                    ui.end_row();
                }
            });
    });
}

fn show_recent_sessions_card(
    ui: &mut egui::Ui,
    state: &AppState,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    section_card(ui, theme, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            icon_badge(ui, theme, IconKind::Activity, NoticeTone::Info, 28.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(
                    RichText::new("Recent sessions")
                        .size(theme.font_size(16.0))
                        .semibold()
                        .color(theme.ink),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ghost_link(ui, theme, "All activity").clicked() {
                    actions.push(Action::Navigate(Page::Activity));
                }
            });
        });

        if state.activity.sessions.is_empty() {
            ui.add_space(SP_SM);
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                paint_icon(ui.painter(), r, IconKind::Clock, theme.muted, 1.7);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("No sessions yet")
                            .size(theme.font_size(15.0))
                            .semibold()
                            .color(theme.ink),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "Play with Flagg to see your games and time played here.",
                            )
                            .size(theme.font_size(12.5))
                            .color(theme.muted),
                        )
                        .wrap(),
                    );
                });
            });
            return;
        }

        ui.add_space(SP_XS);
        ui.spacing_mut().interact_size.y = 20.0;
        ui.spacing_mut().item_spacing.y = 5.0;
        let row_w = ui.available_width().max(200.0);
        let wide_cols = row_w >= 540.0;
        let w_game = (row_w * 0.36).max(160.0);
        let w_region = (row_w * 0.18).max(76.0);
        let w_dur = (row_w * 0.14).max(64.0);
        let cell_box = |ui: &mut egui::Ui, w: f32, add: &mut dyn FnMut(&mut egui::Ui)| {
            ui.allocate_ui_with_layout(
                Vec2::new(w, 28.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.set_min_width(w);
                    ui.set_max_width(w);
                    add(ui);
                },
            );
        };
        if wide_cols {
            egui::Frame::new()
                .inner_margin(Margin::symmetric(6, 2))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        cell_box(ui, w_game, &mut |ui| {
                            ui.label(
                                RichText::new("Game")
                                    .size(theme.font_size(11.0))
                                    .semibold()
                                    .color(theme.dim),
                            );
                        });
                        cell_box(ui, w_region, &mut |ui| {
                            ui.label(
                                RichText::new("Server region")
                                    .size(theme.font_size(11.0))
                                    .semibold()
                                    .color(theme.dim),
                            );
                        });
                        cell_box(ui, w_dur, &mut |ui| {
                            ui.label(
                                RichText::new("Time with Flagg")
                                    .size(theme.font_size(11.0))
                                    .semibold()
                                    .color(theme.dim),
                            );
                        });
                        ui.label(
                            RichText::new("When")
                                .size(theme.font_size(11.0))
                                .semibold()
                                .color(theme.dim),
                        );
                    });
                });
        }

        for sess in state.activity.sessions.iter().take(4) {
            ui.separator();
            let duration = sess
                .forwarded_seconds
                .map(format_duration_short)
                .unwrap_or_else(|| "Provisional".into());
            let bg_idx = ui.painter().add(Shape::Noop);
            let frame_resp = egui::Frame::new()
                .corner_radius(7)
                .inner_margin(Margin::symmetric(6, 5))
                .show(ui, |ui| {
                    ui.set_min_width((row_w - 14.0).max(160.0));
                    if wide_cols {
                        ui.horizontal(|ui| {
                            cell_box(ui, w_game, &mut |ui| {
                                game_cover(
                                    ui,
                                    theme,
                                    art,
                                    &sess.game_id,
                                    &sess.game_name,
                                    Vec2::new(38.0, 28.0),
                                    5,
                                    ArtVariant::Cover,
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(sess.game_name.as_str())
                                            .size(theme.font_size(12.5))
                                            .semibold()
                                            .color(theme.ink),
                                    )
                                    .truncate(),
                                );
                            });
                            cell_box(ui, w_region, &mut |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(sess.game_region.as_str())
                                            .size(theme.font_size(12.0))
                                            .color(theme.muted),
                                    )
                                    .truncate(),
                                );
                            });
                            cell_box(ui, w_dur, &mut |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(duration.as_str())
                                            .size(theme.font_size(12.5))
                                            .semibold()
                                            .color(theme.ink),
                                    )
                                    .truncate(),
                                );
                            });
                            ui.add(
                                egui::Label::new(
                                    RichText::new(sess.started_label.as_str())
                                        .size(theme.font_size(12.0))
                                        .color(theme.muted),
                                )
                                .truncate(),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let (chev_rect, _) =
                                        ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                                    paint_icon(
                                        ui.painter(),
                                        chev_rect,
                                        IconKind::Chevron,
                                        theme.dim,
                                        1.6,
                                    );
                                },
                            );
                        });
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            game_cover(
                                ui,
                                theme,
                                art,
                                &sess.game_id,
                                &sess.game_name,
                                Vec2::new(38.0, 28.0),
                                5,
                                ArtVariant::Cover,
                            );
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(sess.game_name.as_str())
                                        .size(theme.font_size(12.5))
                                        .semibold()
                                        .color(theme.ink),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{} · {} · {}",
                                        sess.game_region, duration, sess.started_label
                                    ))
                                    .size(theme.font_size(11.5))
                                    .color(theme.muted),
                                );
                            });
                        });
                    }
                });

            let click_resp = ui.interact(
                frame_resp.response.rect,
                ui.scope_id().with(("home_session_row", &sess.id)),
                Sense::click(),
            );
            let hover = theme.animate(ui.ctx(), click_resp.id.with("hover"), click_resp.hovered());
            if hover > 0.01 {
                ui.painter().set(
                    bg_idx,
                    Shape::from(RectShape::filled(
                        frame_resp.response.rect,
                        7,
                        theme.raised.gamma_multiply(hover),
                    )),
                );
            }
            click_resp.widget_info(|| {
                WidgetInfo::labeled(
                    Role::Button,
                    true,
                    format!(
                        "Open session report for {} on {} ({}, {})",
                        sess.game_name, sess.game_region, duration, sess.started_label
                    ),
                )
            });
            paint_focus_ring(ui, theme, &click_resp, 7.0);
            if click_resp.clicked() {
                actions.push(Action::OpenSessionReport(sess.id.clone()));
            }
        }
    });
}

fn paid_pass_remaining_value(remaining_hours: u32) -> String {
    if remaining_hours < 24 {
        let hrs = remaining_hours.max(1);
        if hrs == 1 {
            "1 hour".into()
        } else {
            format!("{hrs} hours")
        }
    } else {
        let days = remaining_hours / 24;
        if days == 1 {
            "1 day".into()
        } else {
            format!("{days} days")
        }
    }
}

fn paint_hero_container(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    hero_tex: Option<&TextureHandle>,
    min_height: f32,
    pad: i8,
    focal_y: f32,
    contents: impl FnOnce(&mut egui::Ui),
) {
    let width = ui.available_width();
    let bg_idx = ui.painter().add(Shape::Noop);
    let resp = egui::Frame::new()
        .corner_radius(12)
        .inner_margin(Margin::same(pad))
        .show(ui, |ui| {
            ui.set_min_width((width - pad as f32 * 2.0 - 2.0).max(160.0));
            ui.set_min_height((min_height - pad as f32 * 2.0).max(60.0));
            contents(ui);
        });

    let rect = resp.response.rect;
    let mut shapes = Vec::with_capacity(4);
    shapes.push(Shape::from(RectShape::filled(rect, 12, theme.surface)));
    if let Some(tex) = hero_tex {
        let tex_size = tex.size_vec2();
        let ratio = (rect.width() / tex_size.x.max(1.0)) / (rect.height() / tex_size.y.max(1.0));
        let uv_size = Vec2::new(ratio.min(1.0), ratio.recip().min(1.0));
        // Keep the cropped title lettering out of the portrait welcome panel.
        let focal_x = if pad == 0 {
            0.39_f32.max(uv_size.x * 0.5)
        } else {
            0.5
        };
        let uv = Rect::from_center_size(Pos2::new(focal_x, focal_y.max(uv_size.y * 0.5)), uv_size);
        shapes.push(Shape::from(
            RectShape::filled(rect, 12, Color32::WHITE).with_texture(tex.id(), uv),
        ));
    }
    shapes.push(rounded_hero_scrim_shape(rect, 12.0));
    shapes.push(Shape::from(RectShape::stroke(
        rect,
        12,
        Stroke::new(if theme.high_contrast { 1.5 } else { 1.0 }, theme.border),
        StrokeKind::Inside,
    )));
    ui.painter().set(bg_idx, Shape::Vec(shapes));
}

fn rounded_hero_scrim_shape(rect: Rect, radius: f32) -> Shape {
    let r = radius.min(rect.width() * 0.25).min(rect.height() * 0.4);
    let corner = r / rect.width();
    let stops = [
        (0.0_f32, 248_u8),
        (corner * 0.25, 248),
        (corner * 0.5, 247),
        (corner, 246),
        (0.32, 232),
        (0.62, 105),
        (1.0 - corner, 26),
        (1.0 - corner * 0.5, 29),
        (1.0 - corner * 0.25, 31),
        (1.0, 32),
    ];
    let mut mesh = Mesh::default();
    for (i, &(t, alpha)) in stops.iter().enumerate() {
        let x = rect.left() + rect.width() * t;
        let dx_left = (x - rect.left()).max(0.0);
        let dx_right = (rect.right() - x).max(0.0);
        let inset = if dx_left < r {
            r - (r * r - (r - dx_left) * (r - dx_left)).max(0.0).sqrt()
        } else if dx_right < r {
            r - (r * r - (r - dx_right) * (r - dx_right)).max(0.0).sqrt()
        } else {
            0.0
        };
        let c = Color32::from_rgba_unmultiplied(18, 22, 28, alpha);
        mesh.colored_vertex(Pos2::new(x, rect.top() + inset), c);
        mesh.colored_vertex(Pos2::new(x, rect.bottom() - inset), c);
        if i > 0 {
            let base = (i as u32 - 1) * 2;
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base + 1, base + 3, base + 2);
        }
    }
    Shape::mesh(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{PathMetrics, RouteComparisonSnapshot};
    use crate::theme::configure;
    use egui::{Event, Modifiers, PointerButton, RawInput};

    fn render_at(
        context: &egui::Context,
        state: &AppState,
        catalog: &Catalog,
        art: &ArtStore,
        width: f32,
        height: f32,
        events: Vec<Event>,
    ) -> (egui::FullOutput, Vec<Action>) {
        let theme = configure(context, &state.preferences, state.ui.minimized);
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height));
        let mut actions = Vec::new();
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| {
                egui::Panel::left("test_sidebar")
                    .resizable(false)
                    .exact_size(if width < 1040.0 { 140.0 } else { 184.0 })
                    .show(ui, |ui| {
                        ui.label("Flagg");
                    });
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().inner_margin(24))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                show(ui, state, catalog, art, &theme, &mut actions);
                            });
                    });
            },
        );
        output.textures_delta.clear();
        (output, actions)
    }

    fn collect_texts(output: &egui::FullOutput) -> Vec<(String, Rect)> {
        fn walk(shape: &Shape, out: &mut Vec<(String, Rect)>) {
            match shape {
                Shape::Text(t) => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    out.push((t.galley.text().to_owned(), r));
                }
                Shape::Vec(list) => {
                    for s in list {
                        walk(s, out);
                    }
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for clipped in &output.shapes {
            walk(&clipped.shape, &mut out);
        }
        out
    }

    fn text_center(output: &egui::FullOutput, needle: &str) -> Option<Pos2> {
        let texts = collect_texts(output);
        let btn_prefix = format!("{needle}  ");
        texts
            .iter()
            .find(|(txt, _)| txt == needle || txt.starts_with(&btn_prefix))
            .or_else(|| texts.iter().find(|(txt, _)| txt.contains(needle)))
            .map(|(_, rect)| rect.center())
    }

    fn click_pos(
        context: &egui::Context,
        state: &mut AppState,
        catalog: &Catalog,
        art: &ArtStore,
        pos: Pos2,
    ) -> Vec<Action> {
        click_pos_at(context, state, catalog, art, 1200.0, 800.0, pos)
    }

    fn click_pos_at(
        context: &egui::Context,
        state: &mut AppState,
        catalog: &Catalog,
        art: &ArtStore,
        width: f32,
        height: f32,
        pos: Pos2,
    ) -> Vec<Action> {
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
        let (_, mut actions) = render_at(
            context,
            state,
            catalog,
            art,
            width,
            height,
            vec![Event::PointerMoved(pos), press],
        );
        let (_, more) = render_at(context, state, catalog, art, width, height, vec![release]);
        actions.extend(more);
        for act in &actions {
            state.apply(act.clone());
        }
        actions
    }

    #[test]
    fn welcome_consent_browser_auth_and_cancel_flow_works() {
        let context = egui::Context::default();
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let mut state = AppState::from_frame_key("welcome").unwrap();

        let (out, _) = render_at(&context, &state, &catalog, &art, 1200.0, 800.0, vec![]);
        let get_started = text_center(&out, "How routing works").expect("routing info link");
        click_pos(&context, &mut state, &catalog, &art, get_started);
        assert_eq!(state.auth_flow, AuthFlowState::Consent);

        let (out, _) = render_at(&context, &state, &catalog, &art, 1200.0, 800.0, vec![]);
        assert!(text_center(&out, "What Flagg routes").is_some());
        let continue_btn = text_center(&out, "Continue with Google").expect("consent CTA");
        click_pos(&context, &mut state, &catalog, &art, continue_btn);
        assert_eq!(
            state.auth_flow,
            AuthFlowState::BrowserAuth { returning: false }
        );

        let (out, _) = render_at(&context, &state, &catalog, &art, 1200.0, 800.0, vec![]);
        assert!(text_center(&out, "Waiting for sign-in").is_some());
        let cancel_btn = text_center(&out, "Cancel sign-in").expect("cancel button");
        click_pos(&context, &mut state, &catalog, &art, cancel_btn);
        assert_eq!(state.auth_flow, AuthFlowState::AuthCanceled);

        let (out, _) = render_at(&context, &state, &catalog, &art, 1200.0, 800.0, vec![]);
        assert!(text_center(&out, "Sign-in canceled").is_some());
    }

    #[test]
    fn home_returns_to_the_active_session_for_the_game_that_started_it() {
        let context = egui::Context::default();
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let mut state = AppState::from_frame_key("live").unwrap();
        state.apply(Action::SelectGame("valorant".into()));
        state.apply(Action::Navigate(Page::Home));
        let session = state.routing.active_session.clone();

        let (out, _) = render_at(&context, &state, &catalog, &art, 1200.0, 800.0, vec![]);
        assert!(text_center(&out, "Counter-Strike 2").is_some());
        assert!(text_center(&out, "12 min with Flagg").is_some());
        assert!(text_center(&out, "Check connection").is_none());

        let cta = text_center(&out, "View session").expect("active session CTA");
        let actions = click_pos(&context, &mut state, &catalog, &art, cta);
        assert!(actions.contains(&Action::OpenCurrentSession));
        assert_eq!(state.ui.page, Page::Games);
        assert_eq!(
            state.ui.games_subpage,
            crate::state::GamesSubPage::RouteWorkflow
        );
        assert_eq!(state.routing.active_session, session);
        assert!(state.apply(Action::OpenGameWindow).iter().any(|effect| matches!(
            effect,
            crate::state::SideEffect::OpenGameLauncher { game_id } if game_id == "counter-strike-2"
        )));
    }

    #[test]
    fn returning_browser_cancel_preserves_plan_balance_and_history() {
        let context = egui::Context::default();
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let mut state = AppState::from_frame_key("browserExisting").unwrap();
        let expected_balance = state.account.free_remaining_seconds;
        let expected_sessions = state.activity.sessions.len();

        let (out, _) = render_at(&context, &state, &catalog, &art, 1200.0, 800.0, vec![]);
        let cancel_btn = text_center(&out, "Cancel sign-in").unwrap();
        click_pos(&context, &mut state, &catalog, &art, cancel_btn);

        assert_eq!(state.auth_flow, AuthFlowState::AuthCanceled);
        assert_eq!(state.account.free_remaining_seconds, expected_balance);
        assert_eq!(state.activity.sessions.len(), expected_sessions);
    }

    #[test]
    fn fresh_home_and_home30_preserve_account_and_render_expected_copy() {
        let context = egui::Context::default();
        let catalog = Catalog::bundled();
        let art = ArtStore::default();

        let fresh = AppState::from_frame_key("fresh").unwrap();
        let (out, _) = render_at(&context, &fresh, &catalog, &art, 1200.0, 800.0, vec![]);
        assert!(text_center(&out, "Pick a game to get started").is_some());
        assert!(text_center(&out, "No route checks yet").is_some());
        assert!(text_center(&out, "No sessions yet").is_some());
        assert!(text_center(&out, "1 hour").is_some());

        let mut home = AppState::from_frame_key("home").unwrap();
        let original_id = home.account.account_id.clone();
        let original_balance = home.account.free_remaining_seconds;
        let (out, _) = render_at(&context, &home, &catalog, &art, 1200.0, 800.0, vec![]);
        assert!(text_center(&out, "0% (24/24)").is_some());
        assert!(text_center(&out, "18 Nov").is_some());
        let (out_full, _) = render_at(&context, &home, &catalog, &art, 1200.0, 1400.0, vec![]);
        assert!(text_center(&out_full, "No data").is_some());
        assert!(
            collect_texts(&out_full)
                .iter()
                .all(|(txt, _)| !txt.to_lowercase().contains("in-game ping")),
            "Probe RTT must never be labeled as in-game ping"
        );

        let btn_30 = text_center(&out, "30 days").expect("30 days toggle");
        let actions = click_pos(&context, &mut home, &catalog, &art, btn_30);
        assert!(actions.contains(&Action::SetTrendDays(TrendDays::Days30)));
        assert_eq!(home.analytics.days, TrendDays::Days30);
        assert_eq!(home.account.account_id, original_id);
        assert_eq!(home.account.free_remaining_seconds, original_balance);

        let (out30, _) = render_at(&context, &home, &catalog, &art, 1200.0, 1400.0, vec![]);
        assert!(text_center(&out30, "26 Oct").is_some());
        assert!(text_center(&out30, "Route probe data table (30 days)").is_some());

        // Clicking a recent session row opens its session report.
        let val_pos = text_center(&out30, "VALORANT").expect("VALORANT recent session row");
        let sess_actions =
            click_pos_at(&context, &mut home, &catalog, &art, 1200.0, 1400.0, val_pos);
        assert!(sess_actions.contains(&Action::OpenSessionReport("sess-val-in".into())));
    }

    #[test]
    fn offline_soon_expired_and_used_states_render_accurate_entitlement_and_recovery() {
        let context = egui::Context::default();
        let catalog = Catalog::bundled();
        let art = ArtStore::default();

        let offline = AppState::from_frame_key("homeOffline").unwrap();
        let (out, _) = render_at(&context, &offline, &catalog, &art, 1200.0, 800.0, vec![]);
        assert!(text_center(&out, "Last confirmed Today, 19:18").is_some());
        assert!(text_center(&out, "Retry").is_some());
        assert!(text_center(&out, "42 min").is_some());

        // Soon below 24h switches to hours; 24..=72h highlights expiry timestamp.
        let mut soon = AppState::from_frame_key("soon").unwrap();
        let (out_day, _) = render_at(&context, &soon, &catalog, &art, 1200.0, 800.0, vec![]);
        assert!(text_center(&out_day, "1 day").is_some());
        assert!(text_center(&out_day, "Expires soon · 26 Nov 2026, 23:59 NPT").is_some());

        soon.account.entitlement = EntitlementState::PaidPass {
            plan_name: "30-day pass".into(),
            days_total: 30,
            expires_at_label: "25 Nov 2026, 22:00 NPT".into(),
            remaining_hours: 14,
        };
        let (out_hrs, _) = render_at(&context, &soon, &catalog, &art, 1200.0, 800.0, vec![]);
        assert!(text_center(&out_hrs, "14 hours").is_some());

        let expired = AppState::from_frame_key("expired").unwrap();
        let (out_exp, _) = render_at(&context, &expired, &catalog, &art, 1200.0, 800.0, vec![]);
        assert!(text_center(&out_exp, "Pass expired").is_some());
        assert!(text_center(&out_exp, "23 Nov 2026").is_some());
        assert!(text_center(&out_exp, "18 min").is_some());
        assert!(text_center(&out_exp, "View passes on website").is_some());

        let used = AppState::from_frame_key("used").unwrap();
        let (out_used, _) = render_at(&context, &used, &catalog, &art, 1200.0, 800.0, vec![]);
        assert!(text_center(&out_used, "0 min").is_some());
        assert!(text_center(&out_used, "Your lifetime free hour is used").is_some());
        assert!(text_center(&out_used, "Check connection").is_none());
        assert!(text_center(&out_used, "View passes on website").is_some());
    }

    #[test]
    fn chart_breaks_segments_on_gaps_and_never_plots_missing_as_zero() {
        let points = vec![
            TrendPoint {
                date_label: "18 Nov".into(),
                pairs: 2,
                direct_median_ms: Some(75.0),
                flagg_median_ms: Some(50.0),
            },
            TrendPoint {
                date_label: "19 Nov".into(),
                pairs: 0,
                direct_median_ms: None,
                flagg_median_ms: None,
            },
            TrendPoint {
                date_label: "20 Nov".into(),
                pairs: 1,
                direct_median_ms: Some(80.0),
                flagg_median_ms: Some(48.0),
            },
            TrendPoint {
                date_label: "21 Nov".into(),
                pairs: 0,
                direct_median_ms: Some(0.0), // Even corrupt 0 with pairs=0 must remain a gap
                flagg_median_ms: Some(0.0),
            },
            TrendPoint {
                date_label: "22 Nov".into(),
                pairs: 3,
                direct_median_ms: Some(82.0),
                flagg_median_ms: Some(49.0),
            },
            TrendPoint {
                date_label: "23 Nov".into(),
                pairs: 2,
                direct_median_ms: Some(78.0),
                flagg_median_ms: Some(46.0),
            },
        ];

        let flagg_runs = contiguous_series_runs(&points, |p| p.flagg_median_ms);
        assert_eq!(
            flagg_runs,
            vec![vec![(0, 50.0)], vec![(2, 48.0)], vec![(4, 49.0), (5, 46.0)]]
        );
        let bounds = compute_chart_bounds(&points);
        assert!(
            bounds.min_ms >= 25.0,
            "missing gap values must not pull axis to 0"
        );
    }

    #[test]
    fn all_section01_and_compact_frames_render_without_clipped_controls() {
        let context = egui::Context::default();
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let frames = [
            "welcome",
            "consent",
            "browserAuth",
            "browserExisting",
            "authCancel",
            "authOffline",
            "authExpired",
            "homeLoading",
            "fresh",
            "home",
            "home30",
            "homeOffline",
            "paid",
            "soon",
            "expired",
            "used",
            "signedOut",
            "compactHome",
            "compactHome30",
        ];

        for key in frames {
            let state = AppState::from_frame_key(key).expect(key);
            let (out_compact, _) =
                render_at(&context, &state, &catalog, &art, 960.0, 680.0, vec![]);
            let texts = collect_texts(&out_compact);
            assert!(!texts.is_empty(), "{key} must render text at 960x680");
            for (txt, rect) in texts {
                assert!(
                    rect.left() >= 0.0 && rect.right() <= 960.0,
                    "{key} text {txt:?} clipped horizontally at 960x680: {rect:?}"
                );
            }
            let (out_wide, _) = render_at(&context, &state, &catalog, &art, 1200.0, 800.0, vec![]);
            assert!(
                !collect_texts(&out_wide).is_empty(),
                "{key} must render at 1200x800"
            );
        }

        // Verify accessibility modes at 960x680 compact size do not clip horizontally.
        let mut a11y_compact = AppState::from_frame_key("compactHome").unwrap();
        a11y_compact.preferences.larger_text = true;
        a11y_compact.preferences.high_contrast = true;
        a11y_compact.preferences.reduced_motion = true;
        let (out_a11y, _) = render_at(
            &context,
            &a11y_compact,
            &catalog,
            &art,
            960.0,
            680.0,
            vec![],
        );
        for (txt, rect) in collect_texts(&out_a11y) {
            assert!(
                rect.left() >= 0.0 && rect.right() <= 960.0,
                "a11y compact text {txt:?} clipped horizontally at 960x680: {rect:?}"
            );
        }

        // Verify latest check metrics also render cleanly when single-pair is provided.
        let mut single = AppState::from_frame_key("fresh").unwrap();
        single.analytics.points_7d = vec![TrendPoint {
            date_label: "24 Nov".into(),
            pairs: 1,
            direct_median_ms: Some(80.0),
            flagg_median_ms: Some(47.0),
        }];
        single.analytics.latest_check = Some(RouteComparisonSnapshot {
            checked_at_label: "Just now".into(),
            direct: PathMetrics {
                median_ms: Some(80.0),
                p95_ms: Some(98.0),
                jitter_ms: Some(6.0),
                sent: 24,
                on_time_replies: 24,
            },
            flagg: Some(PathMetrics {
                median_ms: Some(47.0),
                p95_ms: Some(62.0),
                jitter_ms: Some(3.0),
                sent: 24,
                on_time_replies: 24,
            }),
            paired_diff_ms: Some(33.0),
            ..Default::default()
        });
        let (out_single, _) = render_at(&context, &single, &catalog, &art, 960.0, 680.0, vec![]);
        assert!(text_center(&out_single, "47 ms").is_some());
        assert!(text_center(&out_single, "0% (24/24)").is_some());
    }
}
