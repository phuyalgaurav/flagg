use eframe::egui::{
    self, Align, Align2, Color32, Id, Layout, Margin, Pos2, Rect, RichText, Role, Sense, Stroke,
    StrokeKind, UiBuilder, Vec2, WidgetInfo,
};

use crate::{
    catalog::{self, ArtStore, ArtVariant, Catalog, Game, GameInstallHint},
    state::{
        Action, ActivityTab, AppState, ErrorCode, GameSelection, GamesFilter, GamesSubPage, Page,
        RelayPreference, game_region_label,
    },
    theme::{
        IconKind, NoticeTone, SP_MD, SP_SM, SP_XS, TextWeight, ThemeTokens, empty_state_card,
        game_cover, ghost_link, inner_card, notice_banner, page_heading, paint_focus_ring,
        paint_hero_scrim, paint_icon, panel_columns, primary_button, primary_button_enabled,
        recovery_panel, secondary_button, section_card, status_pill,
    },
};

#[derive(Clone, Copy)]
struct CatalogCtx<'a> {
    state: &'a AppState,
    catalog: &'a Catalog,
    art: &'a ArtStore,
    theme: &'a ThemeTokens,
}

/// Renders the Games catalog, filtering, installation verification, and route-setup views.
pub fn show(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    match state.ui.games_subpage {
        GamesSubPage::Library => render_library(ui, state, catalog, art, theme, actions),
        GamesSubPage::FullCatalog => render_full_catalog(ui, state, catalog, art, theme, actions),
        GamesSubPage::GameDetail | GamesSubPage::RouteWorkflow => {
            render_game_detail(ui, state, catalog, art, theme, actions)
        }
        GamesSubPage::RegionPicker => render_region_picker(ui, state, catalog, theme, actions),
        GamesSubPage::RelayPicker => render_relay_picker(ui, state, catalog, theme, actions),
        GamesSubPage::MissingInstall => {
            render_missing_install(ui, state, catalog, art, theme, actions)
        }
        GamesSubPage::LocateGame => render_locate_game(ui, state, catalog, art, theme, actions),
        GamesSubPage::LocatedVerified => {
            render_located_verified(ui, state, catalog, theme, actions)
        }
    }
}

fn render_library(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let subtitle = if state.ui.catalog_offline {
        "Offline · Showing the library saved on this PC."
    } else {
        "Find your game. Flagg checks for a faster connection before you queue."
    };
    page_heading(ui, theme, "Games", subtitle);

    render_catalog_status_bar(ui, state, catalog, theme, actions);

    // Search and Locate toolbar.
    let avail_w = ui.available_width();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(SP_SM, SP_XS);
        let search_w = if avail_w >= 620.0 {
            (avail_w - 260.0).clamp(220.0, 520.0)
        } else {
            (avail_w - 16.0).max(200.0)
        };
        let mut query = state.ui.search_query.clone();
        let search_resp = ui.add_sized(
            Vec2::new(search_w, 38.0),
            egui::TextEdit::singleline(&mut query)
                .id(Id::unique("games_search_input"))
                .align(Align2::LEFT_CENTER)
                .hint_text("Search games by name, genre, or publisher")
                .text_color(theme.ink)
                .margin(Margin::symmetric(12, 9))
                .frame(
                    egui::Frame::new()
                        .fill(theme.inner_surface)
                        .stroke(Stroke::new(
                            if theme.high_contrast { 1.5 } else { 1.0 },
                            theme.border,
                        ))
                        .corner_radius(10),
                ),
        );
        search_resp.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Search games"));
        paint_focus_ring(ui, theme, &search_resp, 8.0);
        if search_resp.changed() || query != state.ui.search_query {
            actions.push(Action::SetSearchQuery(query));
        }

        if !state.ui.search_query.is_empty()
            && secondary_button(ui, theme, "Clear search", Some(IconKind::Close)).clicked()
        {
            actions.push(Action::SetSearchQuery(String::new()));
        }

        if secondary_button(ui, theme, "Locate a game", Some(IconKind::Search)).clicked() {
            actions.push(Action::OpenLocateGame(None));
        }
    });

    ui.add_space(SP_XS);

    let filtered: Vec<&Game> = catalog
        .games
        .iter()
        .filter(|game| matches_library_filter(game, state))
        .collect();

    // Filter tabs, count, and Full Catalog directory link.
    let render_filter_row = |ui: &mut egui::Ui, actions: &mut Vec<Action>| {
        ui.spacing_mut().item_spacing = Vec2::new(SP_XS, SP_XS);
        for (filter, label) in [
            (GamesFilter::All, "All games"),
            (GamesFilter::Installed, "Installed"),
            (GamesFilter::Favorites, "Favorites"),
        ] {
            let active = state.ui.games_filter == filter;
            if filter_tab_button(ui, theme, label, active).clicked() {
                actions.push(Action::SetGamesFilter(filter));
            }
        }

        ui.add_space(SP_XS);
        if ghost_link(ui, theme, "All Windows titles").clicked() {
            actions.push(Action::OpenFullCatalog);
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let count_text = match (state.ui.search_query.trim().is_empty(), filtered.len()) {
                (false, 1) => "1 match".to_owned(),
                (false, n) => format!("{n} matches"),
                (true, 1) => "1 game".to_owned(),
                (true, n) => format!("{n} games"),
            };
            ui.label(
                RichText::new(count_text)
                    .size(theme.font_size(12.5))
                    .color(theme.muted),
            );
        });
    };
    if avail_w >= 620.0 && theme.text_scale <= 1.1 {
        ui.horizontal(|ui| render_filter_row(ui, actions));
    } else {
        ui.horizontal_wrapped(|ui| render_filter_row(ui, actions));
    }

    ui.add_space(SP_XS);
    ui.separator();
    ui.add_space(SP_SM);

    if filtered.is_empty() {
        render_empty_library_state(ui, state, theme, actions);
        return;
    }

    let grid_w = ui.available_width();
    let columns = library_column_count(grid_w, state.is_compact());
    let gap = SP_SM;
    let card_w = ((grid_w - gap * (columns.saturating_sub(1)) as f32) / columns as f32).max(200.0);

    for row in filtered.chunks(columns) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
            for game in row {
                ui.vertical(|ui| {
                    ui.set_width(card_w);
                    ui.push_id(&game.id, |ui| {
                        render_game_card(
                            ui,
                            CatalogCtx {
                                state,
                                catalog,
                                art,
                                theme,
                            },
                            game,
                            card_w,
                            actions,
                        );
                    });
                });
            }
        });
        ui.add_space(gap);
    }

    ui.add_space(SP_XS);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if ghost_link(ui, theme, "View all 16 games").clicked() {
            actions.push(Action::OpenFullCatalog);
        }
    });
}

fn render_catalog_status_bar(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    if state.ui.catalog_offline || state.ui.catalog_error.is_some() {
        let body = match &state.ui.catalog_error {
            Some(err) => format!(
                "{err} · {} · Search and browsing remain usable.",
                catalog.age_summary()
            ),
            None => format!(
                "{} · Search and browsing remain usable.",
                catalog.age_summary()
            ),
        };
        section_card(ui, theme, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    notice_banner(
                        ui,
                        theme,
                        NoticeTone::Warning,
                        "Cached library offline",
                        &body,
                    );
                });
            });
            ui.add_space(SP_XS);
            ui.horizontal_wrapped(|ui| {
                if state.ui.catalog_loading {
                    if theme.animations_enabled {
                        ui.spinner();
                    }
                    ui.label(
                        RichText::new("Refreshing library…")
                            .size(theme.font_size(12.5))
                            .color(theme.muted),
                    );
                } else if secondary_button(ui, theme, "Retry", Some(IconKind::Refresh)).clicked() {
                    actions.push(Action::RefreshCatalog);
                }
            });
        });
        ui.add_space(SP_SM);
    } else if !catalog.is_live {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(catalog.age_summary())
                    .size(theme.font_size(12.0))
                    .color(theme.muted),
            );
            if state.ui.catalog_loading {
                if theme.animations_enabled {
                    ui.spinner();
                }
                ui.label(
                    RichText::new("Refreshing…")
                        .size(theme.font_size(12.0))
                        .color(theme.muted),
                );
            } else if ghost_link(ui, theme, "Refresh library").clicked() {
                actions.push(Action::RefreshCatalog);
            }
        });
        ui.add_space(4.0);
    }
}

fn render_empty_library_state(
    ui: &mut egui::Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    if !state.ui.search_query.trim().is_empty() {
        let secondary = if state.ui.games_filter != GamesFilter::All {
            Some(("Show all games", Action::SetGamesFilter(GamesFilter::All)))
        } else {
            None
        };
        empty_state_card(
            ui,
            theme,
            IconKind::Search,
            "No games found",
            "Check the spelling or browse all games.",
            Some(("Clear search", Action::SetSearchQuery(String::new()))),
            secondary,
            actions,
        );
    } else if state.ui.games_filter == GamesFilter::Favorites {
        empty_state_card(
            ui,
            theme,
            IconKind::Games,
            "No favorites yet",
            "Add any game to favorites for quick access before a match.",
            Some(("Browse all games", Action::SetGamesFilter(GamesFilter::All))),
            None,
            actions,
        );
    } else {
        empty_state_card(
            ui,
            theme,
            IconKind::Search,
            "No installed games detected",
            "Locate an installed game folder or browse the full Windows catalog.",
            Some(("Locate a game", Action::OpenLocateGame(None))),
            Some(("All games", Action::SetGamesFilter(GamesFilter::All))),
            actions,
        );
    }
}

fn render_game_card(
    ui: &mut egui::Ui,
    ctx: CatalogCtx<'_>,
    game: &Game,
    card_w: f32,
    actions: &mut Vec<Action>,
) {
    let CatalogCtx {
        state,
        catalog,
        art,
        theme,
    } = ctx;
    let installed = state.selection.installed_games.contains_key(&game.id);
    let favorite = state.preferences.favorites.contains(&game.id);
    let compact = state.is_compact();
    let border_w = if theme.high_contrast { 1.5 } else { 1.0 };
    let pad = if compact { 10 } else { 12 };
    let inner_w = (card_w - (pad as f32 * 2.0 + 2.0)).max(160.0);
    let art_h = if compact {
        64.0
    } else if card_w >= 320.0 {
        96.0
    } else {
        86.0
    };

    egui::Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(border_w, theme.border))
        .corner_radius(10)
        .inner_margin(pad)
        .show(ui, |ui| {
            ui.set_width(inner_w);

            let art_rect = game_cover(
                ui,
                theme,
                art,
                &game.id,
                &game.name,
                Vec2::new(inner_w, art_h),
                8,
                ArtVariant::Cover,
            );
            interact_game_art(ui, theme, art_rect, "cover_click", 8.0, game, actions);

            ui.add_space(if compact { 4.0 } else { SP_XS });

            // Title + favorite toggle row without overlapping hit boxes.
            let fav_w = 34.0;
            let title_w = (inner_w - fav_w - SP_XS).max(110.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = SP_XS;
                let title_size = Vec2::new(title_w, 30.0);
                let open_btn = ui
                    .allocate_ui_with_layout(
                        title_size,
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.add(
                                egui::Button::new((
                                    RichText::new(&game.name)
                                        .size(theme.font_size(14.5))
                                        .semibold()
                                        .color(theme.ink),
                                    egui::Atom::grow(),
                                ))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE)
                                .min_size(title_size)
                                .truncate(),
                            )
                        },
                    )
                    .inner;
                open_btn.widget_info(|| {
                    WidgetInfo::labeled(Role::Button, true, format!("Open {}", game.name))
                });
                paint_focus_ring(ui, theme, &open_btn, 6.0);
                if open_btn.clicked() {
                    actions.push(Action::SelectGame(game.id.clone()));
                }

                if favorite_toggle_button(ui, theme, &game.name, favorite, fav_w).clicked() {
                    actions.push(Action::ToggleFavorite(game.id.clone()));
                }
            });

            ui.label(
                RichText::new(format!("{} · {}", game.genre, game.publisher))
                    .size(theme.font_size(11.5))
                    .color(theme.muted),
            );

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                if installed {
                    status_pill(ui, theme, NoticeTone::Success, "Installed");
                } else {
                    status_pill(ui, theme, NoticeTone::Info, "Install needed");
                }
                let (tone, approval_label) = routing_badge_for_game(game, catalog, state);
                status_pill(ui, theme, tone, approval_label);
            });
        });
}

fn render_full_catalog(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            page_heading(
                ui,
                theme,
                "All Windows games",
                &format!("{} games in the Windows catalog.", catalog.games.len()),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ghost_link(ui, theme, "Back to Games").clicked() {
                actions.push(Action::BackToGamesLibrary);
            }
        });
    });

    section_card(ui, theme, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("All titles")
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.label(
                    RichText::new("Open a game to check availability for the server you play on.")
                        .size(theme.font_size(12.5))
                        .color(theme.muted),
                );
            });
        });
        ui.add_space(SP_SM);

        let inner_w = ui.available_width();
        let columns = if inner_w >= 640.0 { 2 } else { 1 };
        let gap = SP_SM;
        let row_w = ((inner_w - gap * (columns - 1) as f32) / columns as f32).max(240.0);

        for chunk in catalog.games.chunks(columns) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                for game in chunk {
                    ui.vertical(|ui| {
                        ui.set_width(row_w);
                        ui.push_id(("full_cat", &game.id), |ui| {
                            render_catalog_row(
                                ui,
                                CatalogCtx {
                                    state,
                                    catalog,
                                    art,
                                    theme,
                                },
                                game,
                                row_w,
                                actions,
                            );
                        });
                    });
                }
            });
            ui.add_space(SP_XS);
        }
    });
}

fn render_catalog_row(
    ui: &mut egui::Ui,
    ctx: CatalogCtx<'_>,
    game: &Game,
    row_w: f32,
    actions: &mut Vec<Action>,
) {
    let CatalogCtx {
        state,
        catalog,
        art,
        theme,
    } = ctx;
    let installed = state.selection.installed_games.contains_key(&game.id);
    let favorite = state.preferences.favorites.contains(&game.id);
    let border_w = if theme.high_contrast { 1.5 } else { 1.0 };
    let inner_w = (row_w - 22.0).max(200.0);

    egui::Frame::new()
        .fill(theme.inner_surface)
        .stroke(Stroke::new(border_w, theme.border))
        .corner_radius(8)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_width(inner_w);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = SP_SM;
                let thumb = game_cover(
                    ui,
                    theme,
                    art,
                    &game.id,
                    &game.name,
                    Vec2::new(76.0, 44.0),
                    5,
                    ArtVariant::Cover,
                );
                interact_game_art(ui, theme, thumb, "full_thumb", 5.0, game, actions);

                let text_w = (inner_w - 76.0 - 44.0 - SP_SM * 2.0).max(100.0);
                ui.vertical(|ui| {
                    ui.set_width(text_w);
                    let open = ui.add(
                        egui::Button::new(
                            RichText::new(&game.name)
                                .size(theme.font_size(14.0))
                                .semibold()
                                .color(theme.ink),
                        )
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE)
                        .min_size(Vec2::new(text_w, 24.0)),
                    );
                    open.widget_info(|| {
                        WidgetInfo::labeled(Role::Button, true, format!("Open {}", game.name))
                    });
                    paint_focus_ring(ui, theme, &open, 6.0);
                    if open.clicked() {
                        actions.push(Action::SelectGame(game.id.clone()));
                    }

                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                        ui.label(
                            RichText::new(&game.genre)
                                .size(theme.font_size(11.5))
                                .color(theme.muted),
                        );
                        if installed {
                            status_pill(ui, theme, NoticeTone::Success, "Installed");
                        } else {
                            status_pill(ui, theme, NoticeTone::Info, "Install needed");
                        }
                        if catalog.is_live {
                            let (tone, badge) = routing_badge_for_game(game, catalog, state);
                            status_pill(ui, theme, tone, badge);
                        }
                    });
                });

                if favorite_toggle_button(ui, theme, &game.name, favorite, 32.0).clicked() {
                    actions.push(Action::ToggleFavorite(game.id.clone()));
                }
            });
        });
}

fn render_game_detail(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let game = resolve_selected_game(state, catalog);
    let hint = catalog::install_hint(&game.id);
    let installed = state.selection.installed_games.get(&game.id);
    let compact = state.is_compact() || ui.available_width() < 800.0;

    if secondary_button(ui, theme, "Games", Some(IconKind::Back)).clicked() {
        actions.push(Action::BackToGamesLibrary);
    }
    ui.add_space(SP_SM);

    render_game_hero_banner(
        ui,
        CatalogCtx {
            state,
            catalog,
            art,
            theme,
        },
        &game,
        installed.is_some(),
        compact,
        actions,
    );
    ui.add_space(SP_MD);

    let avail_w = ui.available_width();
    let side_by_side = avail_w >= 680.0 && theme.text_scale <= 1.1;

    if side_by_side {
        let left_w = (avail_w * 0.62).floor();
        let right_w = (avail_w - left_w - SP_MD).max(220.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = SP_MD;
            ui.vertical(|ui| {
                ui.set_width(left_w);
                render_route_setup_card(ui, state, catalog, theme, &game, actions);
            });
            ui.vertical(|ui| {
                ui.set_width(right_w);
                render_game_installation_card(ui, theme, &game, hint, installed, actions);
                ui.add_space(SP_SM);
                render_routing_access_summary_card(ui, state, theme);
            });
        });
    } else {
        render_route_setup_card(ui, state, catalog, theme, &game, actions);
        ui.add_space(SP_SM);
        render_game_installation_card(ui, theme, &game, hint, installed, actions);
        ui.add_space(SP_SM);
        render_routing_access_summary_card(ui, state, theme);
    }
}

fn render_game_hero_banner(
    ui: &mut egui::Ui,
    ctx: CatalogCtx<'_>,
    game: &Game,
    is_installed: bool,
    compact: bool,
    actions: &mut Vec<Action>,
) {
    let CatalogCtx {
        state,
        catalog,
        art,
        theme,
    } = ctx;
    let hero_w = ui.available_width().max(260.0);
    let hero_h = (if compact { 154.0 } else { 196.0 }) * theme.text_scale;
    let hero_rect = game_cover(
        ui,
        theme,
        art,
        &game.id,
        &game.name,
        Vec2::new(hero_w, hero_h),
        12,
        ArtVariant::Hero,
    );
    paint_hero_scrim(ui.painter(), hero_rect);

    let inner = hero_rect.shrink2(Vec2::new(20.0, 14.0));
    let mut overlay = ui.new_child(
        UiBuilder::new()
            .id_salt(("hero_overlay", game.id.as_str()))
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    overlay.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(SP_XS, 4.0);
        if is_installed {
            status_pill(ui, theme, NoticeTone::Success, "Installed on this PC");
        } else {
            status_pill(ui, theme, NoticeTone::Warning, "Install needed");
        }
        let (tone, badge) = routing_badge_for_game(game, catalog, state);
        status_pill(ui, theme, tone, badge);
    });

    overlay.add_space(if compact { 4.0 } else { 8.0 });
    overlay.label(
        RichText::new(&game.name)
            .size(theme.font_size(if compact { 25.0 } else { 32.0 }))
            .semibold()
            .color(theme.ink),
    );
    overlay.label(
        RichText::new(format!(
            "Windows · {} · {} · Game server · {}",
            game.genre,
            game.publisher,
            game_region_label(&state.selection.game_region)
        ))
        .size(theme.font_size(12.5))
        .color(theme.muted),
    );

    overlay.add_space(if compact { 4.0 } else { 8.0 });
    let is_fav = state.preferences.favorites.contains(&game.id);
    let fav_label = if is_fav {
        "Remove from favorites"
    } else {
        "Add to favorites"
    };
    let fav_icon = if is_fav { Some(IconKind::Check) } else { None };
    if secondary_button(&mut overlay, theme, fav_label, fav_icon).clicked() {
        actions.push(Action::ToggleFavorite(game.id.clone()));
    }
}

fn render_route_setup_card(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    theme: &ThemeTokens,
    game: &Game,
    actions: &mut Vec<Action>,
) {
    if state.selection.regions_loading {
        section_card(ui, theme, |ui| {
            ui.label(
                RichText::new("Route setup")
                    .size(theme.font_size(18.0))
                    .semibold()
                    .color(theme.ink),
            );
            ui.add_space(SP_XS);
            ui.horizontal(|ui| {
                if theme.animations_enabled {
                    ui.spinner();
                }
                ui.label(
                    RichText::new("Loading approved Windows server regions…")
                        .size(theme.font_size(13.0))
                        .color(theme.muted),
                );
            });
        });
        return;
    }

    if let Some(err) = &state.selection.regions_error {
        recovery_panel(
            ui,
            theme,
            Some(ErrorCode::RegionUnavailable),
            "Approved server regions unavailable",
            err,
            Some(("Retry", Action::SelectGame(game.id.clone()))),
            Some(("Connect", Action::Connect)),
            actions,
        );
        return;
    }

    if !is_game_profile_approved(game, catalog, &state.selection) {
        section_card(ui, theme, |ui| {
            ui.label(
                RichText::new("Route availability")
                    .size(theme.font_size(18.0))
                    .semibold()
                    .color(theme.ink),
            );
            ui.label(
                RichText::new("Select an actual in-game server when checking a supported route.")
                    .size(theme.font_size(12.5))
                    .color(theme.muted),
            );
            ui.add_space(SP_SM);
            notice_banner(
                ui,
                theme,
                NoticeTone::Info,
                "No approved Windows routing profile yet",
                "This title does not have an approved Windows routing profile yet. Direct play uses your normal internet connection.",
            );
            ui.add_space(SP_SM);
            ui.separator();
            ui.add_space(SP_SM);
            ui.horizontal_wrapped(|ui| {
                if primary_button(ui, theme, "Connect", Some(IconKind::Bolt)).clicked() {
                    actions.push(Action::Connect);
                }
                if secondary_button(ui, theme, "View all Windows games", None).clicked() {
                    actions.push(Action::OpenFullCatalog);
                }
                if secondary_button(ui, theme, "Back to Games", Some(IconKind::Back)).clicked() {
                    actions.push(Action::BackToGamesLibrary);
                }
            });
        });
        return;
    }

    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Route setup")
                .size(theme.font_size(18.0))
                .semibold()
                .color(theme.ink),
        );
        ui.label(
            RichText::new("Pick the region you queue in. Flagg can choose a relay automatically.")
                .size(theme.font_size(12.5))
                .color(theme.muted),
        );
        ui.add_space(SP_SM);

        let inner_w = ui.available_width();
        let region_value = game_region_label(&state.selection.game_region);
        let relay_value = state.selection.relay_preference.label();

        if inner_w >= 430.0 {
            let tile_w = ((inner_w - SP_SM) / 2.0).max(190.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = SP_SM;
                if render_selector_tile(
                    ui,
                    theme,
                    IconKind::Globe,
                    "Game-server region",
                    region_value,
                    tile_w,
                )
                .clicked()
                {
                    actions.push(Action::OpenRegionPicker);
                }
                if render_selector_tile(
                    ui,
                    theme,
                    IconKind::Signal,
                    "Relay preference",
                    relay_value,
                    tile_w,
                )
                .clicked()
                {
                    actions.push(Action::OpenRelayPicker);
                }
            });
        } else {
            if render_selector_tile(
                ui,
                theme,
                IconKind::Globe,
                "Game-server region",
                region_value,
                inner_w,
            )
            .clicked()
            {
                actions.push(Action::OpenRegionPicker);
            }
            ui.add_space(SP_XS);
            if render_selector_tile(
                ui,
                theme,
                IconKind::Signal,
                "Relay preference",
                relay_value,
                inner_w,
            )
            .clicked()
            {
                actions.push(Action::OpenRelayPicker);
            }
        }

        ui.add_space(SP_SM);
        notice_banner(
            ui,
            theme,
            NoticeTone::Info,
            "Connection checks are free",
            "Save your free minutes for playing with Flagg.",
        );

        if let Some(unavailable) = &state.selection.unavailable_selected_relay {
            ui.add_space(SP_XS);
            notice_banner(
                ui,
                theme,
                NoticeTone::Warning,
                "Selected relay unavailable",
                &format!(
                    "{unavailable} is currently unavailable for this region. Choose another relay or play direct."
                ),
            );
        }

        ui.add_space(SP_SM);
        ui.separator();
        ui.add_space(SP_SM);

        let region_chosen = !state.selection.game_region.trim().is_empty();
        ui.horizontal_wrapped(|ui| {
            if primary_button_enabled(ui, theme, "Connect", Some(IconKind::Bolt), region_chosen)
                .clicked()
            {
                actions.push(Action::Connect);
            }
            if secondary_button(ui, theme, "Play direct", Some(IconKind::Arrow)).clicked() {
                actions.push(Action::PlayDirect);
            }
        });
        if !region_chosen {
            ui.add_space(4.0);
            ui.label(
                RichText::new("Choose a game-server region before checking routes.")
                    .size(theme.font_size(12.0))
                    .color(theme.amber),
            );
        }
    });
}

fn render_game_installation_card(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    game: &Game,
    hint: GameInstallHint,
    installed: Option<&crate::state::InstalledGameInfo>,
    actions: &mut Vec<Action>,
) {
    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Game installation")
                .size(theme.font_size(17.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        if let Some(info) = installed {
            ui.label(
                RichText::new(format!("{} installation detected.", info.launcher))
                    .size(theme.font_size(13.0))
                    .semibold()
                    .color(theme.green),
            );
            ui.label(
                RichText::new(&info.install_path)
                    .size(theme.font_size(11.5))
                    .color(theme.muted),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Flagg only forwards approved game traffic. Other apps keep using your normal connection.",
                )
                .size(theme.font_size(12.5))
                .color(theme.muted),
            );
            ui.add_space(SP_XS);
            if ghost_link(ui, theme, "Update folder").clicked() {
                actions.push(Action::OpenLocateGame(Some(game.id.clone())));
            }
        } else {
            ui.label(
                RichText::new(format!(
                    "Installation not detected ({})",
                    hint.launcher.label()
                ))
                .size(theme.font_size(13.0))
                .semibold()
                .color(theme.amber),
            );
            ui.label(
                RichText::new(
                    "Direct launch needs a verified game folder, while route checks still work.",
                )
                .size(theme.font_size(12.5))
                .color(theme.muted),
            );
            ui.add_space(SP_XS);
            if secondary_button(ui, theme, "Locate installed game", Some(IconKind::Search))
                .clicked()
            {
                actions.push(Action::OpenLocateGame(Some(game.id.clone())));
            }
        }
        ui.add_space(4.0);
        if ghost_link(ui, theme, "Previous route checks").clicked() {
            actions.push(Action::Navigate(Page::Activity));
            actions.push(Action::SetActivityTab(ActivityTab::Checks));
        }
    });
}

fn render_routing_access_summary_card(ui: &mut egui::Ui, state: &AppState, theme: &ThemeTokens) {
    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Routing access")
                .size(theme.font_size(17.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);

        let status_label = if state.account.is_exhausted() {
            "Free time used"
        } else if state.account.is_low_free_balance() {
            "5 min remaining"
        } else {
            "Available"
        };
        for (idx, (k, v)) in [
            ("Current plan", state.account.plan_label().to_owned()),
            ("Remaining access", state.account.remaining_display()),
            ("Status", status_label.to_owned()),
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.separator();
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(k)
                        .size(theme.font_size(12.5))
                        .color(theme.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(v)
                            .size(theme.font_size(12.5))
                            .semibold()
                            .color(theme.ink),
                    );
                });
            });
        }
    });
}

fn render_region_picker(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let game = resolve_selected_game(state, catalog);
    page_heading(ui, theme, "Game-server region", &game.name);

    let mut options: Vec<(String, String, String)> = vec![(
        "auto".into(),
        "Automatic region".into(),
        "Use the game’s region when Flagg can detect it.".into(),
    )];
    for code in &state.selection.approved_regions {
        if code == "auto" || options.iter().any(|(c, _, _)| c == code) {
            continue;
        }
        let (title, desc) = match code.as_str() {
            "sg" => (
                "Singapore".to_owned(),
                "Use when the match server is in Singapore.".to_owned(),
            ),
            "in" => (
                "Mumbai".to_owned(),
                "Use when the match server is in India.".to_owned(),
            ),
            other => (
                other.to_ascii_uppercase(),
                "Use when the match server is in this region.".to_owned(),
            ),
        };
        options.push((code.clone(), title, desc));
    }

    let render_list = |ui: &mut egui::Ui, actions: &mut Vec<Action>| {
        section_card(ui, theme, |ui| {
            ui.label(
                RichText::new("Choose the region you will join in the game.")
                    .size(theme.font_size(12.5))
                    .color(theme.muted),
            );
            ui.add_space(SP_SM);

            for (code, title, desc) in &options {
                let selected = state.selection.game_region == *code;
                if render_picker_option(ui, theme, IconKind::Globe, title, desc, selected).clicked()
                {
                    actions.push(Action::SelectGameRegion(code.clone()));
                }
                ui.add_space(SP_XS);
            }

            ui.separator();
            ui.add_space(SP_XS);
            if secondary_button(ui, theme, "Back to game", Some(IconKind::Back)).clicked() {
                actions.push(Action::BackToGameDetail);
            }
        });
    };

    panel_columns(ui, actions, 720.0, 0.62, render_list, |ui, _| {
        render_region_and_relay_info_card(ui, theme);
    });
}

fn render_relay_picker(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let game = resolve_selected_game(state, catalog);
    page_heading(ui, theme, "Relay preference", &game.name);

    let render_list = |ui: &mut egui::Ui, actions: &mut Vec<Action>| {
        section_card(ui, theme, |ui| {
            ui.label(
                RichText::new("Choose where Flagg should look for an eligible relay.")
                    .size(theme.font_size(12.5))
                    .color(theme.muted),
            );
            ui.add_space(SP_SM);

            if render_picker_option(
                ui,
                theme,
                IconKind::Signal,
                "Automatic",
                "Choose an eligible relay from the route check.",
                state.selection.relay_preference == RelayPreference::Auto,
            )
            .clicked()
            {
                actions.push(Action::SelectRelayPreference(RelayPreference::Auto));
            }
            ui.add_space(SP_XS);

            let mut locations = std::collections::BTreeMap::new();
            if let Some(options) = &state.selection.relay_locations {
                for option in options.iter().filter(|option| option.id != "auto") {
                    locations
                        .entry(option.id.as_str())
                        .or_insert(option.label.as_str());
                }
            } else if !state.service.relays_stale {
                for relay in &state.service.relays {
                    if relay.agent_reporting && relay.forwarding_ready && !relay.region.is_empty() {
                        locations
                            .entry(relay.region.as_str())
                            .or_insert(relay.location_label.as_deref().unwrap_or(&relay.label));
                    }
                }
            }
            for (&id, &label) in &locations {
                let selected = state.selection.relay_preference.wire_value() == id;
                if render_picker_option(
                    ui,
                    theme,
                    IconKind::Signal,
                    label,
                    "Use a relay in this location.",
                    selected,
                )
                .clicked()
                {
                    actions.push(Action::SelectRelayPreference(RelayPreference::Location {
                        id: id.into(),
                        label: label.into(),
                    }));
                }
                ui.add_space(SP_XS);
            }

            if locations.is_empty() {
                let message = if state.service.relays_loading {
                    "Checking relay availability…"
                } else if state.service.relays_error.is_some() {
                    "Relay status unavailable. Connect can still use your normal connection."
                } else {
                    "No relay is available right now. You can still connect directly."
                };
                ui.label(
                    RichText::new(message)
                        .size(theme.font_size(12.5))
                        .color(theme.muted),
                );
                ui.add_space(SP_XS);
            }

            ui.separator();
            ui.add_space(SP_XS);
            if secondary_button(ui, theme, "Back to game", Some(IconKind::Back)).clicked() {
                actions.push(Action::BackToGameDetail);
            }
        });
    };

    panel_columns(ui, actions, 720.0, 0.62, render_list, |ui, _| {
        render_region_and_relay_info_card(ui, theme);
    });
}

fn render_region_and_relay_info_card(ui: &mut egui::Ui, theme: &ThemeTokens) {
    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Region and relay")
                .size(theme.font_size(17.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        for line in [
            "Game-server region is where the game runs.",
            "A relay is where Flagg sends the game traffic.",
            "Changing either requires a fresh route check.",
        ] {
            ui.label(
                RichText::new(line)
                    .size(theme.font_size(12.5))
                    .color(theme.muted),
            );
        }
    });
}

fn render_missing_install(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let game = resolve_selected_game(state, catalog);
    let hint = catalog::install_hint(&game.id);
    let compact = state.is_compact() || ui.available_width() < 800.0;

    if secondary_button(ui, theme, "Games", Some(IconKind::Back)).clicked() {
        actions.push(Action::BackToGamesLibrary);
    }
    ui.add_space(SP_SM);

    let hero_w = ui.available_width().max(260.0);
    let hero_h = (if compact { 140.0 } else { 180.0 }) * theme.text_scale;
    let hero_rect = game_cover(
        ui,
        theme,
        art,
        &game.id,
        &game.name,
        Vec2::new(hero_w, hero_h),
        12,
        ArtVariant::Hero,
    );
    paint_hero_scrim(ui.painter(), hero_rect);
    let mut overlay = ui.new_child(
        UiBuilder::new()
            .id_salt(("missing_hero", game.id.as_str()))
            .max_rect(hero_rect.shrink2(Vec2::new(20.0, 14.0)))
            .layout(Layout::top_down(Align::Min)),
    );
    status_pill(&mut overlay, theme, NoticeTone::Warning, "Game not found");
    overlay.add_space(6.0);
    overlay.label(
        RichText::new(&game.name)
            .size(theme.font_size(if compact { 25.0 } else { 32.0 }))
            .semibold()
            .color(theme.ink),
    );
    overlay.label(
        RichText::new(format!("Windows · {} · {}", game.genre, game.publisher))
            .size(theme.font_size(12.5))
            .color(theme.muted),
    );

    ui.add_space(SP_MD);

    let avail_w = ui.available_width();
    let side_by_side = avail_w >= 680.0;
    let main_w = if side_by_side {
        (avail_w * 0.64).floor()
    } else {
        avail_w
    };
    let info_w = (avail_w - main_w - SP_MD).max(210.0);

    let render_card = |ui: &mut egui::Ui, actions: &mut Vec<Action>| {
        section_card(ui, theme, |ui| {
            ui.label(
                RichText::new(format!("{} · Installation missing", game.name))
                    .size(theme.font_size(18.0))
                    .semibold()
                    .color(theme.ink),
            );
            ui.label(
                RichText::new(format!(
                    "Flagg couldn’t find the {} installation on this PC.",
                    game.name
                ))
                .size(theme.font_size(12.5))
                .color(theme.muted),
            );
            ui.add_space(SP_SM);
            notice_banner(
                ui,
                theme,
                NoticeTone::Warning,
                "Check your launcher",
                &format!(
                    "Direct launch needs a verified {} folder, while route checks still work.",
                    hint.launcher.label()
                ),
            );
            ui.add_space(SP_SM);
            ui.separator();
            ui.add_space(SP_SM);
            ui.horizontal_wrapped(|ui| {
                if primary_button(ui, theme, "Locate installed game", Some(IconKind::Search))
                    .clicked()
                {
                    actions.push(Action::OpenLocateGame(Some(game.id.clone())));
                }
                if is_game_profile_approved(&game, catalog, &state.selection)
                    && !state.selection.game_region.is_empty()
                    && secondary_button(ui, theme, "Connect", Some(IconKind::Bolt)).clicked()
                {
                    actions.push(Action::Connect);
                }
                if secondary_button(ui, theme, "Back to Games", Some(IconKind::Back)).clicked() {
                    actions.push(Action::BackToGamesLibrary);
                }
            });
        });
    };

    if side_by_side {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = SP_MD;
            ui.vertical(|ui| {
                ui.set_width(main_w);
                render_card(ui, actions);
            });
            ui.vertical(|ui| {
                ui.set_width(info_w);
                render_your_connection_card(ui, theme, Some(hint.launcher.label()));
            });
        });
    } else {
        render_card(ui, actions);
        ui.add_space(SP_SM);
        render_your_connection_card(ui, theme, Some(hint.launcher.label()));
    }
}

fn render_locate_game(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let target_id = state
        .ui
        .locate_game_id
        .as_deref()
        .or(state.selection.game_id.as_deref())
        .unwrap_or("counter-strike-2");
    let game = catalog
        .find(target_id)
        .cloned()
        .unwrap_or_else(|| resolve_selected_game(state, catalog));
    let hint = catalog::install_hint(&game.id);
    let compact = state.is_compact() || ui.available_width() < 800.0;

    if secondary_button(ui, theme, "Games", Some(IconKind::Back)).clicked() {
        actions.push(Action::BackToGamesLibrary);
    }
    ui.add_space(SP_XS);

    let hero_w = ui.available_width().max(260.0);
    let hero_h = (if compact { 112.0 } else { 124.0 }) * theme.text_scale;
    let hero_rect = game_cover(
        ui,
        theme,
        art,
        &game.id,
        &game.name,
        Vec2::new(hero_w, hero_h),
        12,
        ArtVariant::Hero,
    );
    paint_hero_scrim(ui.painter(), hero_rect);
    let mut overlay = ui.new_child(
        UiBuilder::new()
            .id_salt(("locate_hero", game.id.as_str()))
            .max_rect(hero_rect.shrink2(Vec2::new(18.0, 10.0)))
            .layout(Layout::top_down(Align::Min)),
    );
    status_pill(
        &mut overlay,
        theme,
        NoticeTone::Warning,
        "Locate an installed game",
    );
    overlay.add_space(4.0);
    overlay.label(
        RichText::new(&game.name)
            .size(theme.font_size(if compact { 22.0 } else { 26.0 }))
            .semibold()
            .color(theme.ink),
    );
    overlay.label(
        RichText::new(format!("Windows · {} · {}", game.genre, game.publisher))
            .size(theme.font_size(12.5))
            .color(theme.muted),
    );

    ui.add_space(SP_SM);

    let avail_w = ui.available_width();
    let side_by_side = avail_w >= 680.0;
    let main_w = if side_by_side {
        (avail_w * 0.64).floor()
    } else {
        avail_w
    };
    let info_w = (avail_w - main_w - SP_MD).max(210.0);

    let render_form = |ui: &mut egui::Ui, actions: &mut Vec<Action>| {
        section_card(ui, theme, |ui| {
            ui.label(
                RichText::new("Locate an installed game")
                    .size(theme.font_size(18.0))
                    .semibold()
                    .color(theme.ink),
            );
            ui.label(
                RichText::new("Choose the installed game folder from your launcher.")
                    .size(theme.font_size(12.5))
                    .color(theme.muted),
            );
            ui.add_space(SP_SM);

            let mut selected_target = game.id.clone();
            egui::ComboBox::from_label("Game title")
                .selected_text(&game.name)
                .show_ui(ui, |ui| {
                    for entry in &catalog.games {
                        ui.selectable_value(&mut selected_target, entry.id.clone(), &entry.name);
                    }
                });
            if selected_target != game.id {
                actions.push(Action::OpenLocateGame(Some(selected_target)));
            }

            ui.add_space(SP_XS);
            let mut path_buf = state.ui.locate_path_input.clone();
            let input_w = ui.available_width().max(200.0);
            let path_resp = ui.add_sized(
                Vec2::new(input_w, 38.0),
                egui::TextEdit::singleline(&mut path_buf)
                    .id(Id::unique("locate_path_input"))
                    .hint_text(suggested_install_path(hint)),
            );
            path_resp
                .widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Game folder path"));
            paint_focus_ring(ui, theme, &path_resp, 8.0);
            if path_resp.changed() || path_buf != state.ui.locate_path_input {
                actions.push(Action::SetLocatePathInput(path_buf));
            }

            ui.add_space(SP_XS);
            inner_card(ui, theme, |ui| {
                ui.label(
                    RichText::new(format!(
                        "Documented {} manifest hints",
                        hint.launcher.label()
                    ))
                    .size(theme.font_size(13.0))
                    .semibold()
                    .color(theme.ink),
                );
                if !hint.folder_names.is_empty() {
                    ui.label(
                        RichText::new(format!(
                            "Expected folder: {}",
                            hint.folder_names.join(" or ")
                        ))
                        .size(theme.font_size(12.0))
                        .color(theme.muted),
                    );
                }
                if !hint.executable_names.is_empty() {
                    ui.label(
                        RichText::new(format!(
                            "Expected executable: {}",
                            hint.executable_names.join(" or ")
                        ))
                        .size(theme.font_size(12.0))
                        .color(theme.muted),
                    );
                }
                if let Some(app_id) = hint.steam_app_id {
                    ui.label(
                        RichText::new(format!("Steam AppID: {app_id}"))
                            .size(theme.font_size(12.0))
                            .color(theme.muted),
                    );
                }
                ui.add_space(4.0);
                if ghost_link(ui, theme, "Use documented launcher path").clicked() {
                    actions.push(Action::SetLocatePathInput(suggested_install_path(hint)));
                }
            });

            if let Some(err) = &state.ui.locate_error {
                ui.add_space(SP_XS);
                notice_banner(ui, theme, NoticeTone::Danger, "Folder check failed", err);
            }

            ui.add_space(SP_XS);
            notice_banner(
                ui,
                theme,
                NoticeTone::Warning,
                "Supported installations",
                "Flagg checks only the selected location and documented launcher paths.",
            );

            ui.add_space(SP_XS);
            ui.separator();
            ui.add_space(SP_XS);
            ui.horizontal_wrapped(|ui| {
                if primary_button(ui, theme, "Verify folder", Some(IconKind::Search)).clicked() {
                    actions.push(Action::VerifyLocatePath);
                }
                if secondary_button(ui, theme, "Cancel", Some(IconKind::Close)).clicked() {
                    if state.selection.game_id.is_some() {
                        actions.push(Action::BackToGameDetail);
                    } else {
                        actions.push(Action::BackToGamesLibrary);
                    }
                }
            });
        });
    };

    if side_by_side {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = SP_MD;
            ui.vertical(|ui| {
                ui.set_width(main_w);
                render_form(ui, actions);
            });
            ui.vertical(|ui| {
                ui.set_width(info_w);
                render_your_connection_card(ui, theme, Some(hint.launcher.label()));
            });
        });
    } else {
        render_form(ui, actions);
        ui.add_space(SP_SM);
        render_your_connection_card(ui, theme, Some(hint.launcher.label()));
    }
}

fn render_located_verified(
    ui: &mut egui::Ui,
    state: &AppState,
    catalog: &Catalog,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let target_id = state
        .ui
        .locate_game_id
        .as_deref()
        .or(state.selection.game_id.as_deref())
        .unwrap_or("counter-strike-2");
    let game = catalog
        .find(target_id)
        .cloned()
        .unwrap_or_else(|| resolve_selected_game(state, catalog));

    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            page_heading(ui, theme, "Game folder verified", &game.name);
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ghost_link(ui, theme, "Back to Games").clicked() {
                actions.push(Action::BackToGamesLibrary);
            }
        });
    });

    section_card(ui, theme, |ui| {
        status_pill(ui, theme, NoticeTone::Success, "Installation verified");
        ui.add_space(SP_XS);
        ui.label(
            RichText::new("Flagg recognized this installed game from its launcher files.")
                .size(theme.font_size(17.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        if let Some(info) = state.selection.installed_games.get(&game.id) {
            ui.label(
                RichText::new(format!("Launcher: {}", info.launcher))
                    .size(theme.font_size(13.0))
                    .color(theme.ink),
            );
            ui.label(
                RichText::new(format!("Folder: {}", info.install_path))
                    .size(theme.font_size(12.5))
                    .color(theme.muted),
            );
        }
        ui.add_space(SP_SM);
        ui.separator();
        ui.add_space(SP_SM);
        ui.horizontal_wrapped(|ui| {
            if primary_button(
                ui,
                theme,
                &format!("Return to {}", game.name),
                Some(IconKind::Arrow),
            )
            .clicked()
            {
                actions.push(Action::SelectGame(game.id.clone()));
            }
            if secondary_button(ui, theme, "Back to Games", Some(IconKind::Back)).clicked() {
                actions.push(Action::BackToGamesLibrary);
            }
        });
    });
}

fn render_your_connection_card(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    expected_launcher: Option<&str>,
) {
    section_card(ui, theme, |ui| {
        ui.label(
            RichText::new("Your connection")
                .size(theme.font_size(17.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(SP_XS);
        ui.label(
            RichText::new("Direct play uses your normal connection.")
                .size(theme.font_size(12.5))
                .color(theme.muted),
        );
        ui.label(
            RichText::new("Route checks use no free time.")
                .size(theme.font_size(12.5))
                .color(theme.muted),
        );
        if let Some(launcher) = expected_launcher {
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!("Expected launcher: {launcher}"))
                    .size(theme.font_size(12.5))
                    .color(theme.ink),
            );
        }
    });
}

fn interact_game_art(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    rect: Rect,
    id_prefix: &str,
    corner_radius: f32,
    game: &Game,
    actions: &mut Vec<Action>,
) {
    let click = ui.interact(
        rect,
        ui.make_persistent_id((id_prefix, game.id.as_str())),
        Sense::click(),
    );
    click.widget_info(|| {
        WidgetInfo::labeled(Role::Button, true, format!("Open {} cover", game.name))
    });
    let hover = theme.animate(ui.ctx(), click.id.with("hover"), click.hovered());
    if hover > 0.01 {
        let stroke = Stroke::new(
            1.5,
            Color32::from_rgba_unmultiplied(
                theme.accent.r(),
                theme.accent.g(),
                theme.accent.b(),
                (hover * 210.0).round() as u8,
            ),
        );
        ui.painter()
            .rect_stroke(rect, corner_radius, stroke, StrokeKind::Inside);
    }
    paint_focus_ring(ui, theme, &click, corner_radius);
    if click.clicked() {
        actions.push(Action::SelectGame(game.id.clone()));
    }
}

fn render_selector_tile(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    icon: IconKind,
    caption: &str,
    value: &str,
    width: f32,
) -> egui::Response {
    render_choice_row(
        ui,
        theme,
        width,
        (icon, IconKind::Down),
        || WidgetInfo::labeled(Role::ComboBox, true, format!("{caption}: {value}")),
        false,
        |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(caption)
                        .size(theme.font_size(11.5))
                        .color(theme.muted),
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new(
                    RichText::new(value)
                        .size(theme.font_size(14.0))
                        .semibold()
                        .color(theme.ink),
                )
                .wrap(),
            );
        },
    )
}

fn render_picker_option(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    icon: IconKind,
    title: &str,
    description: &str,
    selected: bool,
) -> egui::Response {
    let trailing = if selected {
        IconKind::Check
    } else {
        IconKind::Chevron
    };
    let title_color = if selected { theme.accent } else { theme.ink };
    render_choice_row(
        ui,
        theme,
        ui.available_width(),
        (icon, trailing),
        || {
            WidgetInfo::selected(
                Role::RadioButton,
                true,
                selected,
                format!("{title}. {description}"),
            )
        },
        selected,
        |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(title)
                        .size(theme.font_size(14.5))
                        .semibold()
                        .color(title_color),
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new(
                    RichText::new(description)
                        .size(theme.font_size(12.5))
                        .color(theme.muted),
                )
                .wrap(),
            );
        },
    )
}

fn render_choice_row(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    width: f32,
    (leading, trailing): (IconKind, IconKind),
    info: impl Fn() -> WidgetInfo,
    selected: bool,
    content: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let border_width = if theme.high_contrast || selected {
        1.5
    } else {
        1.0
    };
    let mut row = egui::Frame::new()
        .corner_radius(8)
        .stroke(Stroke::new(border_width, theme.border))
        .inner_margin(egui::Margin {
            left: 44,
            right: 36,
            top: 12,
            bottom: 12,
        })
        .begin(ui);
    row.content_ui
        .set_width((width - 80.0 - 2.0 * border_width).max(0.0));
    row.content_ui.spacing_mut().item_spacing.y = 4.0;
    row.content_ui.style_mut().interaction.selectable_labels = false;
    content(&mut row.content_ui);

    let response = row.allocate_space(ui).interact(Sense::click());
    response.widget_info(info);
    let selection = theme.animate(ui.ctx(), response.id.with("selection"), selected);
    let hover = theme.animate(ui.ctx(), response.id.with("hover"), response.hovered());
    let base_fill = theme
        .inner_surface
        .lerp_to_gamma(theme.soft_accent_bg, selection);
    let hover_fill = if selected {
        theme.soft_accent_bg
    } else {
        theme.raised
    };
    row.frame.fill = base_fill.lerp_to_gamma(hover_fill, hover);
    let base_stroke = theme
        .border
        .lerp_to_gamma(theme.soft_accent_border, selection);
    row.frame.stroke.color = if response.has_focus() {
        theme.accent
    } else {
        base_stroke.lerp_to_gamma(theme.accent, hover)
    };
    row.paint(ui);
    paint_focus_ring(ui, theme, &response, 8.0);

    let rect = response.rect;
    let icon_color = theme.blue.lerp_to_gamma(theme.accent, selection);
    let trailing_color = theme.muted.lerp_to_gamma(theme.accent, selection);
    let center = |x| Pos2::new(x, rect.center().y);
    paint_icon(
        ui.painter(),
        Rect::from_center_size(center(rect.left() + 23.0), Vec2::splat(19.0)),
        leading,
        icon_color,
        1.7,
    );
    paint_icon(
        ui.painter(),
        Rect::from_center_size(center(rect.right() - 20.0), Vec2::splat(16.0)),
        trailing,
        trailing_color,
        1.7,
    );
    response
}

fn filter_tab_button(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    label: &str,
    active: bool,
) -> egui::Response {
    let id = ui.make_persistent_id(("filter_tab", label));
    let selection = theme.animate(ui.ctx(), id, active);
    let fill = theme
        .inner_surface
        .lerp_to_gamma(theme.soft_accent_bg, selection);
    let text_color = theme.muted.lerp_to_gamma(theme.accent, selection);
    let stroke_color = theme
        .control_border
        .lerp_to_gamma(theme.soft_accent_border, selection);
    let stroke_w = if theme.high_contrast || active {
        1.5
    } else {
        1.0
    };
    let resp = ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(theme.font_size(13.0))
                .semibold()
                .color(text_color),
        )
        .fill(fill)
        .stroke(Stroke::new(stroke_w, stroke_color))
        .corner_radius(7)
        .min_size(Vec2::new(88.0, 34.0)),
    );
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, active, label));
    paint_focus_ring(ui, theme, &resp, 7.0);
    resp
}

fn favorite_toggle_button(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    game_name: &str,
    favorite: bool,
    width: f32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
    let selection = theme.animate(ui.ctx(), resp.id.with("selection"), favorite);
    let hover = theme.animate(ui.ctx(), resp.id.with("hover"), resp.hovered());
    let press = theme.animate(
        ui.ctx(),
        resp.id.with("press"),
        resp.is_pointer_button_down_on(),
    );
    let fill = theme.raised.lerp_to_gamma(theme.soft_accent_bg, selection);
    let stroke = theme
        .control_border
        .lerp_to_gamma(theme.soft_accent_border, selection);
    let color = theme.muted.lerp_to_gamma(theme.accent, selection);
    let fill = fill
        .lerp_to_gamma(theme.ink, 0.12 * hover)
        .lerp_to_gamma(theme.canvas_bg, 0.12 * press);
    ui.painter().rect(
        rect,
        7.0,
        fill,
        Stroke::new(1.0 + 0.4 * selection, stroke),
        StrokeKind::Inside,
    );
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(theme.font_size(17.0)));
    paint_icon(ui.painter(), icon_rect, IconKind::Star, color, 1.6);
    resp.widget_info(|| {
        WidgetInfo::selected(
            Role::CheckBox,
            true,
            favorite,
            format!("Favorite {game_name}"),
        )
    });
    paint_focus_ring(ui, theme, &resp, 7.0);
    resp
}

fn matches_library_filter(game: &Game, state: &AppState) -> bool {
    if !game.matches(&state.ui.search_query) {
        return false;
    }
    match state.ui.games_filter {
        GamesFilter::All => true,
        GamesFilter::Installed => state.selection.installed_games.contains_key(&game.id),
        GamesFilter::Favorites => state.preferences.favorites.contains(&game.id),
    }
}

fn library_column_count(available_width: f32, compact: bool) -> usize {
    if available_width < 460.0 {
        1
    } else if !compact && available_width >= 840.0 {
        3
    } else {
        2
    }
}

fn routing_badge_for_game(
    game: &Game,
    catalog: &Catalog,
    state: &AppState,
) -> (NoticeTone, &'static str) {
    if catalog.is_live {
        if game.is_profile_approved() {
            (NoticeTone::Success, "Route approved")
        } else {
            (NoticeTone::Info, "Direct play")
        }
    } else if state.ui.catalog_offline {
        (NoticeTone::Warning, "Offline cache")
    } else {
        (NoticeTone::Info, "Status offline")
    }
}

fn is_game_profile_approved(game: &Game, catalog: &Catalog, selection: &GameSelection) -> bool {
    if selection.approved_regions.is_empty() {
        return false;
    }
    if catalog.is_live {
        game.is_profile_approved()
    } else {
        true
    }
}

fn resolve_selected_game(state: &AppState, catalog: &Catalog) -> Game {
    let id = state
        .selection
        .game_id
        .as_deref()
        .unwrap_or("counter-strike-2");
    catalog
        .find(id)
        .or_else(|| catalog.games.first())
        .cloned()
        .unwrap_or_else(|| Game {
            id: id.to_owned(),
            name: id.to_owned(),
            genre: "Windows game".into(),
            platforms: vec!["windows".into()],
            routing_status: String::new(),
            publisher: "Publisher".into(),
        })
}

fn suggested_install_path(hint: GameInstallHint) -> String {
    let folder = hint.folder_names.first().copied().unwrap_or("FlaggGame");
    match hint.launcher {
        catalog::LauncherKind::Steam => {
            format!("C:\\Program Files (x86)\\Steam\\steamapps\\common\\{folder}")
        }
        catalog::LauncherKind::Riot => format!("C:\\Riot Games\\{folder}"),
        catalog::LauncherKind::Epic => format!("C:\\Program Files\\Epic Games\\{folder}"),
        catalog::LauncherKind::BattleNet => format!("C:\\Program Files (x86)\\{folder}"),
        catalog::LauncherKind::Ubisoft => {
            format!("C:\\Program Files (x86)\\Ubisoft\\Ubisoft Game Launcher\\games\\{folder}")
        }
        catalog::LauncherKind::Standalone => {
            format!("C:\\Users\\Player\\AppData\\Local\\{folder}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{InstalledGameInfo, SideEffect};
    use egui::{Event, Modifiers, PointerButton, RawInput, Shape};

    fn run_frame(
        context: &egui::Context,
        screen: Rect,
        state: &mut AppState,
        catalog: &Catalog,
        art: &ArtStore,
        events: Vec<Event>,
    ) -> (egui::FullOutput, Vec<SideEffect>) {
        let theme = crate::theme::configure(context, &state.preferences, state.ui.minimized);
        let mut actions = Vec::new();
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| {
                egui::Panel::left("test_nav")
                    .resizable(false)
                    .exact_size(if screen.width() < 1040.0 {
                        148.0
                    } else {
                        196.0
                    })
                    .show(ui, |ui| {
                        ui.label("Games");
                    });
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(theme.canvas_bg).inner_margin(24))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| show(ui, state, catalog, art, &theme, &mut actions));
                    });
            },
        );
        output.textures_delta.clear();
        let mut effects = Vec::new();
        for action in actions {
            effects.extend(state.apply(action));
        }
        (output, effects)
    }

    fn collect_texts(output: &egui::FullOutput) -> Vec<(String, Rect)> {
        fn visit(shape: &Shape, out: &mut Vec<(String, Rect)>) {
            match shape {
                Shape::Text(text) => {
                    let rect = text.galley.rect.translate(text.pos.to_vec2());
                    out.push((text.galley.text().to_owned(), rect));
                }
                Shape::Vec(shapes) => {
                    for s in shapes {
                        visit(s, out);
                    }
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for clipped in &output.shapes {
            visit(&clipped.shape, &mut out);
        }
        out
    }

    fn text_center(output: &egui::FullOutput, needle: &str) -> Option<Pos2> {
        collect_texts(output)
            .into_iter()
            .find(|(txt, _)| txt.contains(needle))
            .map(|(_, rect)| rect.center())
    }

    fn exact_text_center(output: &egui::FullOutput, exact: &str) -> Option<Pos2> {
        collect_texts(output)
            .into_iter()
            .find(|(txt, _)| txt == exact)
            .map(|(_, rect)| rect.center())
    }

    fn click_pos(
        context: &egui::Context,
        screen: Rect,
        state: &mut AppState,
        catalog: &Catalog,
        art: &ArtStore,
        pos: Pos2,
    ) -> Vec<SideEffect> {
        let press = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let (_, mut e1) = run_frame(
            context,
            screen,
            state,
            catalog,
            art,
            vec![Event::PointerMoved(pos), press(true)],
        );
        let (_, e2) = run_frame(context, screen, state, catalog, art, vec![press(false)]);
        e1.extend(e2);
        e1
    }

    #[test]
    fn relay_picker_hides_offline_manual_relays_and_keeps_automatic() {
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let context = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(960.0, 680.0));
        let mut state = AppState::from_frame_key("relay").unwrap();
        state.service.relays[0].forwarding_ready = false;

        let (output, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        assert!(exact_text_center(&output, "Automatic").is_some());
        assert!(exact_text_center(&output, "India").is_none());
        assert!(exact_text_center(&output, "Singapore").is_none());
        assert!(
            collect_texts(&output)
                .iter()
                .any(|(text, _)| text.contains("still connect directly"))
        );
    }

    #[test]
    fn picker_descriptions_fit_inside_clickable_rows_at_supported_sizes() {
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        for (key, descriptions) in [
            (
                "region",
                &[
                    "Use the game’s region when Flagg can detect it.",
                    "Use when the match server is in India.",
                    "Use when the match server is in Singapore.",
                ][..],
            ),
            (
                "relay",
                &[
                    "Choose an eligible relay from the route check.",
                    "Use a relay in this location.",
                ][..],
            ),
        ] {
            for width in [960.0, 1040.0, 1200.0] {
                for larger_text in [false, true] {
                    let mut state = AppState::from_frame_key(key).unwrap();
                    state.preferences.window_size = [width, 680.0];
                    state.preferences.larger_text = larger_text;
                    let context = egui::Context::default();
                    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 680.0));
                    let (output, _) =
                        run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
                    let theme = ThemeTokens::from_preferences(&state.preferences, false);
                    fn collect_rows(shape: &Shape, theme: &ThemeTokens, rows: &mut Vec<Rect>) {
                        match shape {
                            Shape::Rect(rect) => {
                                if rect.stroke.width > 0.0
                                    && (rect.fill == theme.inner_surface
                                        || rect.fill == theme.soft_accent_bg)
                                {
                                    rows.push(rect.rect);
                                }
                            }
                            Shape::Vec(shapes) => {
                                for shape in shapes {
                                    collect_rows(shape, theme, rows);
                                }
                            }
                            _ => {}
                        }
                    }
                    let mut rows = Vec::new();
                    for painted in &output.shapes {
                        collect_rows(&painted.shape, &theme, &mut rows);
                    }
                    let texts = collect_texts(&output);
                    for description in descriptions {
                        let (_, bounds) = texts
                            .iter()
                            .find(|(text, _)| text == *description)
                            .unwrap_or_else(|| panic!("{key} ({width}px): missing {description}"));
                        assert!(
                            rows.iter()
                                .any(|row| row.shrink(2.0).contains_rect(*bounds)),
                            "{key} ({width}px, larger text {larger_text}): description spills outside its row: {description}",
                        );
                    }
                    let choice = exact_text_center(&output, descriptions[1]).unwrap();
                    click_pos(&context, screen, &mut state, &catalog, &art, choice);
                    if key == "region" {
                        assert_eq!(state.selection.game_region, "in");
                    } else {
                        assert_eq!(state.selection.relay_preference.wire_value(), "in");
                    }
                }
            }
        }
    }

    #[test]
    fn renders_all_section_02_and_compact_frames_at_both_window_sizes() {
        let keys = [
            "games",
            "installed",
            "favorites",
            "search",
            "emptySearch",
            "gamesOffline",
            "fullCatalog",
            "game",
            "gameMumbai",
            "gameManual",
            "region",
            "relay",
            "missingInstall",
            "locate",
            "located",
            "dota",
            "valorant",
            "apex",
            "league",
            "fortnite",
            "rocket",
            "marvel",
            "siege",
            "destiny-2",
            "pubg-battlegrounds",
            "call-of-duty-warzone",
            "overwatch",
            "the-finals",
            "warframe",
            "roblox",
            "compactGames",
            "compactGame",
        ];
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let context = egui::Context::default();

        for key in keys {
            for (w, h) in [(1200.0, 800.0), (960.0, 680.0)] {
                let mut state =
                    AppState::from_frame_key(key).unwrap_or_else(|| panic!("missing frame {key}"));
                if w < 1040.0 {
                    state.ui.compact_layout = true;
                } else if !key.starts_with("compact") {
                    state.ui.compact_layout = false;
                    state.preferences.window_size = [w, h];
                }
                let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
                let (out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
                assert!(
                    !out.shapes.is_empty(),
                    "frame {key} at {w}x{h} rendered empty output"
                );
            }
        }
    }

    #[test]
    fn search_installed_favorites_and_empty_recovery_cover_all_16_titles() {
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let context = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0));
        let mut state = AppState::from_frame_key("games").unwrap();

        // Multi-term case-insensitive search.
        state.apply(Action::SetSearchQuery("STRIKE tactical".into()));
        let (out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        assert!(text_center(&out, "Counter-Strike 2").is_some());
        assert!(text_center(&out, "1 match").is_some());
        assert!(text_center(&out, "Dota 2").is_none());

        // Empty search -> Clear search recovery CTA.
        state.apply(Action::SetSearchQuery("left 5 dead".into()));
        let (empty_out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        assert!(text_center(&empty_out, "No games found").is_some());
        let clear_pos = text_center(&empty_out, "Clear search").expect("Clear search CTA");
        assert!(screen.contains(clear_pos));
        click_pos(&context, screen, &mut state, &catalog, &art, clear_pos);
        assert!(state.ui.search_query.is_empty());

        // Installed filter.
        let (lib_out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        let installed_tab = text_center(&lib_out, "Installed").expect("Installed tab");
        click_pos(&context, screen, &mut state, &catalog, &art, installed_tab);
        assert_eq!(state.ui.games_filter, GamesFilter::Installed);
        let (inst_out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        assert!(text_center(&inst_out, "3 games").is_some());

        // Favorites empty -> ToggleFavorite -> Favorites populated.
        let fav_tab = text_center(&inst_out, "Favorites").expect("Favorites tab");
        click_pos(&context, screen, &mut state, &catalog, &art, fav_tab);
        let (fav_empty, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        assert!(text_center(&fav_empty, "No favorites yet").is_some());

        state.apply(Action::ToggleFavorite("dota-2".into()));
        let (fav_pop, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        assert!(text_center(&fav_pop, "Dota 2").is_some());
        assert!(text_center(&fav_pop, "1 game").is_some());
    }

    #[test]
    fn offline_cached_library_shows_age_retry_and_allows_browsing() {
        let mut catalog = Catalog::bundled();
        catalog.cached_age_secs = Some(180);
        let art = ArtStore::default();
        let context = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0));
        let mut state = AppState::from_frame_key("gamesOffline").unwrap();

        let (out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        assert!(text_center(&out, "Cached library offline").is_some());
        assert!(text_center(&out, "Cached 3 min ago").is_some());
        let retry = text_center(&out, "Retry").expect("Retry CTA in offline catalog");
        let effects = click_pos(&context, screen, &mut state, &catalog, &art, retry);
        assert!(effects.contains(&SideEffect::RefreshCatalog));

        // Browsing & searching still works while offline.
        state.apply(Action::SetSearchQuery("destiny".into()));
        let (search_out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        assert!(text_center(&search_out, "Destiny 2").is_some());
    }

    #[test]
    fn locate_and_verify_folder_flow_updates_install_status_and_returns_to_game() {
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let context = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0));
        let mut state = AppState::from_frame_key("missingInstall").unwrap();

        let (missing_out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        assert!(text_center(&missing_out, "Dota 2 · Installation missing").is_some());
        let locate_btn =
            text_center(&missing_out, "Locate installed game").expect("Locate installed game CTA");
        click_pos(&context, screen, &mut state, &catalog, &art, locate_btn);
        assert_eq!(state.ui.games_subpage, GamesSubPage::LocateGame);

        // Empty input produces actionable validation error.
        let (locate_out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        assert!(text_center(&locate_out, "570").is_some());
        let verify_btn = text_center(&locate_out, "Verify folder").expect("Verify folder CTA");
        click_pos(&context, screen, &mut state, &catalog, &art, verify_btn);
        assert!(state.ui.locate_error.is_some());

        // Filling path and verifying triggers VerifyGameFolder -> LocatedVerified -> Dota 2 detail.
        let path = "C:\\Program Files (x86)\\Steam\\steamapps\\common\\dota 2 beta".to_owned();
        state.apply(Action::SetLocatePathInput(path.clone()));
        let (locate_ready, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        let verify_btn2 = text_center(&locate_ready, "Verify folder").expect("Verify folder CTA");
        let effects = click_pos(&context, screen, &mut state, &catalog, &art, verify_btn2);
        assert!(effects.contains(&SideEffect::VerifyGameFolder {
            game_id: "dota-2".into(),
            path: path.clone(),
        }));

        state.apply(Action::LocateVerificationResult {
            game_id: "dota-2".into(),
            result: Ok(InstalledGameInfo {
                game_id: "dota-2".into(),
                install_path: path,
                launcher: "Steam".into(),
                verified_by_user: true,
            }),
        });
        assert_eq!(state.ui.games_subpage, GamesSubPage::LocatedVerified);

        let (verified_out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        assert!(text_center(&verified_out, "Game folder verified").is_some());
        let return_btn =
            text_center(&verified_out, "Return to Dota 2").expect("Return to Dota 2 CTA");
        click_pos(&context, screen, &mut state, &catalog, &art, return_btn);
        assert_eq!(state.ui.games_subpage, GamesSubPage::GameDetail);
        assert_eq!(state.selection.game_id.as_deref(), Some("dota-2"));
        assert!(state.selection.installed_games.contains_key("dota-2"));

        let (detail_out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        assert!(text_center(&detail_out, "Installed on this PC").is_some());
    }

    #[test]
    fn region_and_relay_remain_independent_across_all_16_titles_and_unsupported_states() {
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let context = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0));
        let mut state = AppState::from_frame_key("game").unwrap();

        // Check all 16 catalog titles render and preserve independent region + relay.
        for game in &catalog.games {
            state.apply(Action::SelectGame(game.id.clone()));
            let (out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
            assert!(
                text_center(&out, &game.name).is_some(),
                "detail must render {}",
                game.name
            );
        }

        // Choose Mumbai game server while leaving relay Auto.
        state.apply(Action::SelectGame("counter-strike-2".into()));
        let (detail_out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        let region_btn =
            exact_text_center(&detail_out, "Game-server region").expect("Region selector");
        click_pos(&context, screen, &mut state, &catalog, &art, region_btn);
        assert_eq!(state.ui.games_subpage, GamesSubPage::RegionPicker);

        let (region_out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        let mumbai = exact_text_center(&region_out, "Mumbai").expect("Mumbai region option");
        click_pos(&context, screen, &mut state, &catalog, &art, mumbai);
        assert_eq!(state.selection.game_region, "in");
        assert_eq!(state.selection.relay_preference, RelayPreference::Auto);

        // The live directory adds a location on the same client build.
        for id in ["jp-01", "jp-02"] {
            state.service.relays.push(crate::state::RelayStatusItem {
                id: id.into(),
                region: "jp".into(),
                label: "Japan".into(),
                location_label: None,
                agent_reporting: true,
                forwarding_ready: true,
            });
        }

        // Changing relay preference leaves the game-server choice intact.
        let (detail2, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        let relay_btn = exact_text_center(&detail2, "Relay preference").expect("Relay selector");
        click_pos(&context, screen, &mut state, &catalog, &art, relay_btn);
        assert_eq!(state.ui.games_subpage, GamesSubPage::RelayPicker);

        let (relay_out, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        assert!(exact_text_center(&relay_out, "Singapore").is_none());
        let japan = exact_text_center(&relay_out, "Japan").expect("New Japan relay location");
        click_pos(&context, screen, &mut state, &catalog, &art, japan);
        assert_eq!(state.selection.game_region, "in");
        assert_eq!(state.selection.relay_preference.wire_value(), "jp");

        // Preserved across Check route -> Cancel -> Play direct -> End direct.
        let (detail3, _) = run_frame(&context, screen, &mut state, &catalog, &art, vec![]);
        let check_btn = exact_text_center(&detail3, "Connect").expect("Connect CTA");
        let effects = click_pos(&context, screen, &mut state, &catalog, &art, check_btn);
        assert!(effects.iter().any(|e| matches!(
            e,
            SideEffect::RunRouteCheck {
                game_region,
                relay_preference,
                ..
            } if game_region == "in" && relay_preference.wire_value() == "jp"
        )));
        state.apply(Action::CancelRouteCheck);
        state.apply(Action::PlayDirect);
        state.apply(Action::EndDirectSession);
        assert_eq!(state.selection.game_region, "in");
        assert_eq!(state.selection.relay_preference.wire_value(), "jp");

        // Unsupported profile (no approved regions) explains direct play instead of Check route.
        let mut live_catalog = catalog.clone().with_live_metadata("Just now");
        if let Some(roblox) = live_catalog.games.iter_mut().find(|g| g.id == "roblox") {
            roblox.routing_status = "planned".into();
        }
        state.apply(Action::SelectGame("roblox".into()));
        state.selection.approved_regions.clear();
        let (unsup_out, _) = run_frame(&context, screen, &mut state, &live_catalog, &art, vec![]);
        assert!(text_center(&unsup_out, "No approved Windows routing profile yet").is_some());
        assert!(text_center(&unsup_out, "Check route").is_none());
        assert!(text_center(&unsup_out, "Connect").is_some());
    }

    #[test]
    fn responsive_grid_and_compact_960x680_fit_without_clipping() {
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let context = egui::Context::default();

        // 1200x800 uses 3 columns.
        let mut wide = AppState::from_frame_key("games").unwrap();
        wide.ui.compact_layout = false;
        wide.preferences.window_size = [1200.0, 800.0];
        let screen_wide = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0));
        let (wide_out, _) = run_frame(&context, screen_wide, &mut wide, &catalog, &art, vec![]);
        let wide_xs: Vec<f32> = ["Apex Legends", "Call of Duty: Warzone", "Counter-Strike 2"]
            .into_iter()
            .filter_map(|name| text_center(&wide_out, name).map(|p| (p.x / 50.0).round()))
            .collect();
        assert_eq!(wide_xs.len(), 3);
        assert!(wide_xs[0] < wide_xs[1] && wide_xs[1] < wide_xs[2]);

        // 960x680 compactGames uses 2 columns and keeps controls in bounds.
        let mut compact = AppState::from_frame_key("compactGames").unwrap();
        let screen_compact = Rect::from_min_size(Pos2::ZERO, Vec2::new(960.0, 680.0));
        let (cmp_out, _) = run_frame(
            &context,
            screen_compact,
            &mut compact,
            &catalog,
            &art,
            vec![],
        );
        let row1_xs: Vec<f32> = ["Apex Legends", "Call of Duty: Warzone"]
            .into_iter()
            .filter_map(|name| text_center(&cmp_out, name).map(|p| (p.x / 50.0).round()))
            .collect();
        let row2_y = text_center(&cmp_out, "Counter-Strike 2")
            .expect("Row 2 title visible in compactGames")
            .y;
        let row1_y = text_center(&cmp_out, "Apex Legends").unwrap().y;
        assert!(row1_xs[0] < row1_xs[1]);
        assert!(
            row2_y > row1_y + 40.0,
            "3rd title wraps to row 2 at 960x680"
        );
        for label in [
            "Games",
            "All games",
            "Installed",
            "Favorites",
            "Locate a game",
        ] {
            let pos = text_center(&cmp_out, label).expect(label);
            assert!(screen_compact.contains(pos), "{label} must fit in 960x680");
        }

        // compactGame fits Route setup controls cleanly inside 960x680.
        let mut cmp_game = AppState::from_frame_key("compactGame").unwrap();
        let (game_out, _) = run_frame(
            &context,
            screen_compact,
            &mut cmp_game,
            &catalog,
            &art,
            vec![],
        );
        for label in [
            "Counter-Strike 2",
            "Game-server region",
            "Relay preference",
            "Connect",
            "Play direct",
        ] {
            let pos = text_center(&game_out, label).expect(label);
            assert!(screen_compact.contains(pos), "{label} must fit in 960x680");
        }
    }
}
