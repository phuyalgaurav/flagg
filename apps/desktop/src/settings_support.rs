use eframe::egui::{
    self, Align, Color32, Id, Key, Layout, Rect, RichText, Role, ScrollArea, Sense, Stroke,
    StrokeKind, TextEdit, Ui, Vec2, WidgetInfo,
};

use crate::{
    catalog::{ArtStore, Catalog},
    state::{
        AccountSubPage, Action, AppState, DiagnosticsExportOutcome, ErrorCode, Page, Preferences,
        RepairPhase, ThemeId, UpdatePhase, WEBSITE_SUPPORT_URL, contrast_ratio, game_region_label,
        relative_luminance, validate_custom_accent_hex,
    },
    theme::{self, IconKind, NoticeTone, SP_MD, SP_SM, SP_XS, StepState, TextWeight, ThemeTokens},
};

/// Renders all Section 06 screens (`Settings`, `Appearance`, `Accessibility`, `Tray`, `Support`,
/// `ServiceStatus`, `Diagnostics`, and `UpdateAndRepair`) inside the Account section shell.
pub fn show(
    ui: &mut Ui,
    state: &AppState,
    _catalog: &Catalog,
    _art: &ArtStore,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    match state.ui.account_subpage {
        AccountSubPage::Settings => settings_hub(ui, state, theme, actions),
        AccountSubPage::Appearance => appearance(ui, state, theme, actions),
        AccountSubPage::Accessibility => accessibility(ui, state, theme, actions),
        AccountSubPage::Tray => startup_and_tray(ui, state, theme, actions),
        AccountSubPage::Support => support_hub(ui, state, theme, actions),
        AccountSubPage::ServiceStatus => service_status(ui, state, theme, actions),
        AccountSubPage::Diagnostics => diagnostics(ui, state, theme, actions),
        AccountSubPage::UpdateAndRepair => update_and_repair(ui, state, theme, actions),
        _ => settings_hub(ui, state, theme, actions),
    }
}

fn settings_hub(ui: &mut Ui, state: &AppState, theme: &ThemeTokens, actions: &mut Vec<Action>) {
    page_header(
        ui,
        theme,
        "Settings",
        "Personalize Flagg and manage how it runs on your PC.",
        "Back to account",
        vec![Action::OpenAccountSubPage(AccountSubPage::Overview)],
        actions,
    );

    two_column_layout(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, "Preferences");
                let rows: [(&str, IconKind, &str, &str, String, AccountSubPage); 6] = [
                    (
                        "settings_appearance",
                        IconKind::Monitor,
                        "Appearance",
                        "Choose a theme and accent color.",
                        state.preferences.theme.label().to_owned(),
                        AccountSubPage::Appearance,
                    ),
                    (
                        "settings_accessibility",
                        IconKind::Check,
                        "Accessibility",
                        "Text size, high contrast, and reduced motion.",
                        accessibility_summary(&state.preferences),
                        AccountSubPage::Accessibility,
                    ),
                    (
                        "settings_tray",
                        IconKind::Monitor,
                        "Start-up and tray",
                        "Decide what happens when you close the window.",
                        if state.preferences.keep_paid_route_in_tray {
                            "Tray enabled".into()
                        } else {
                            "Default".into()
                        },
                        AccountSubPage::Tray,
                    ),
                    (
                        "settings_service_status",
                        IconKind::Signal,
                        "Connection status",
                        "Inspect relay heartbeats and the Windows routing service.",
                        if state.service.running && state.service.driver_healthy {
                            "Available".into()
                        } else {
                            "Needs attention".into()
                        },
                        AccountSubPage::ServiceStatus,
                    ),
                    (
                        "settings_support",
                        IconKind::Info,
                        "Help and support",
                        "Troubleshoot routing or prepare diagnostics for support.",
                        state.ui.diagnostics.correlation_id.clone(),
                        AccountSubPage::Support,
                    ),
                    (
                        "settings_update",
                        IconKind::Refresh,
                        "Updates and repair",
                        "Check for updates or repair the Windows service.",
                        state
                            .ui
                            .update
                            .available_version
                            .as_ref()
                            .map(|v| format!("v{v} available"))
                            .unwrap_or_else(|| "Up to date".into()),
                        AccountSubPage::UpdateAndRepair,
                    ),
                ];

                for (id_salt, icon, title, subtitle, trailing, subpage) in rows {
                    ui.separator();
                    if hub_row_button(ui, theme, id_salt, icon, title, subtitle, Some(&trailing))
                        .clicked()
                    {
                        actions.push(Action::OpenAccountSubPage(subpage));
                    }
                }
            });
        },
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, "Current installation");
                ui.add_space(SP_XS);
                kv_line(ui, theme, "Platform", &state.service.os_label);
                kv_line(
                    ui,
                    theme,
                    "Routing service",
                    if state.service.installed && state.service.running {
                        "Available"
                    } else {
                        "Unavailable"
                    },
                );
                kv_line(
                    ui,
                    theme,
                    "WFP driver",
                    if state.service.driver_healthy {
                        "Healthy"
                    } else {
                        "Attention needed"
                    },
                );
                ui.add_space(SP_SM);
                if theme::ghost_link(ui, theme, "Help and support").clicked() {
                    actions.push(Action::OpenAccountSubPage(AccountSubPage::Support));
                }
                if theme::ghost_link(ui, theme, "Connection status").clicked() {
                    actions.push(Action::OpenAccountSubPage(AccountSubPage::ServiceStatus));
                }
            });
        },
    );
}

fn appearance(ui: &mut Ui, state: &AppState, theme: &ThemeTokens, actions: &mut Vec<Action>) {
    let editor = &state.ui.theme_editor;

    if editor.saved_notice {
        let reset_action = Action::PreviewTheme(state.preferences.theme);
        page_header(
            ui,
            theme,
            "Appearance updated",
            "Settings",
            "Back to account",
            vec![
                reset_action.clone(),
                Action::OpenAccountSubPage(AccountSubPage::Overview),
            ],
            actions,
        );
        theme::section_card(ui, theme, |ui| {
            section_title(ui, theme, "Your appearance was saved.");
            ui.add_space(SP_XS);
            body_muted(ui, theme, "The theme applies to Flagg on this PC.");
            let active_label = match state.preferences.theme {
                ThemeId::Custom => {
                    format!("Custom ({})", state.preferences.custom_accent_hex)
                }
                other => other.label().to_owned(),
            };
            ui.add_space(SP_XS);
            theme::status_pill(
                ui,
                theme,
                NoticeTone::Success,
                &format!("Active theme · {active_label}"),
            );
            ui.add_space(SP_MD);
            ui.separator();
            ui.add_space(SP_SM);
            ui.horizontal_wrapped(|ui| {
                if theme::primary_button(ui, theme, "Return to settings", Some(IconKind::Back))
                    .clicked()
                {
                    actions.push(reset_action.clone());
                    actions.push(Action::OpenAccountSubPage(AccountSubPage::Settings));
                }
                if theme::secondary_button(ui, theme, "Back to appearance", None).clicked() {
                    actions.push(reset_action);
                }
            });
        });
        return;
    }

    let (heading, subtitle, back_label, back_actions) = match editor.preview_theme {
        ThemeId::Midnight => (
            "Midnight",
            "Preview this theme before you apply it.",
            "Back to settings",
            vec![Action::OpenAccountSubPage(AccountSubPage::Settings)],
        ),
        ThemeId::Ember => (
            "Ember",
            "Preview this theme before you apply it.",
            "Back to settings",
            vec![Action::OpenAccountSubPage(AccountSubPage::Settings)],
        ),
        ThemeId::Arcade => (
            "Arcade",
            "Preview this theme before you apply it.",
            "Back to settings",
            vec![Action::OpenAccountSubPage(AccountSubPage::Settings)],
        ),
        ThemeId::Custom => (
            "Custom accent",
            "Appearance",
            "Back to account",
            vec![Action::OpenAccountSubPage(AccountSubPage::Overview)],
        ),
        ThemeId::NightShift => (
            "Appearance",
            "Choose a theme and preview it before applying.",
            "Back to settings",
            vec![Action::OpenAccountSubPage(AccountSubPage::Settings)],
        ),
    };

    page_header(
        ui,
        theme,
        heading,
        subtitle,
        back_label,
        back_actions,
        actions,
    );

    let preview_tokens = ThemeTokens::for_theme(
        editor.preview_theme,
        &editor.custom_hex_input,
        state.preferences.larger_text,
        state.preferences.high_contrast,
        state.preferences.reduced_motion,
        state.ui.minimized,
    );

    two_column_layout(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, "Theme");
                ui.add_space(SP_XS);

                let presets = [
                    ThemeId::NightShift,
                    ThemeId::Midnight,
                    ThemeId::Ember,
                    ThemeId::Arcade,
                ];
                let available = ui.available_width();
                let min_card_width = 120.0 * theme.text_scale;
                let columns = if available >= 4.0 * min_card_width + 3.0 * SP_SM {
                    4
                } else if available >= 2.0 * min_card_width + SP_SM {
                    2
                } else {
                    1
                };
                let card_width = ((available - (columns - 1) as f32 * SP_SM) / columns as f32)
                    .min(166.0 * theme.text_scale);
                for row in presets.chunks(columns) {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = SP_SM;
                        for preset in row {
                            let preset_tokens = ThemeTokens::for_theme(
                                *preset,
                                &editor.custom_hex_input,
                                state.preferences.larger_text,
                                state.preferences.high_contrast,
                                state.preferences.reduced_motion,
                                state.ui.minimized,
                            );
                            let selected = editor.preview_theme == *preset;
                            let response = ui.allocate_ui_with_layout(
                                Vec2::new(card_width, 0.0),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    theme_preset_card(
                                        ui,
                                        theme,
                                        &preset_tokens,
                                        preset.label(),
                                        selected,
                                        card_width,
                                    )
                                },
                            );
                            if response.inner.clicked() {
                                actions.push(Action::PreviewTheme(*preset));
                            }
                        }
                    });
                }

                ui.add_space(SP_SM);
                ui.separator();
                if hub_row_button(
                    ui,
                    theme,
                    "custom_accent_row",
                    IconKind::Monitor,
                    "Custom accent",
                    "Enter a color and preview contrast before applying.",
                    Some(if editor.preview_theme == ThemeId::Custom {
                        editor.custom_hex_input.as_str()
                    } else {
                        "Configure"
                    }),
                )
                .clicked()
                {
                    actions.push(Action::PreviewTheme(ThemeId::Custom));
                }

                if editor.preview_theme == ThemeId::Custom {
                    ui.add_space(SP_SM);
                    custom_accent_editor(ui, state, theme, &preview_tokens, actions);
                } else {
                    ui.add_space(SP_SM);
                    ui.separator();
                    ui.add_space(SP_SM);
                    let apply_label = if editor.preview_theme == ThemeId::NightShift {
                        "Apply appearance"
                    } else {
                        "Apply theme"
                    };
                    ui.horizontal_wrapped(|ui| {
                        if theme::primary_button(ui, theme, apply_label, Some(IconKind::Check))
                            .clicked()
                        {
                            apply_theme_live(ui.ctx(), state, actions);
                        }
                        if editor.preview_theme != ThemeId::NightShift
                            && theme::secondary_button(ui, theme, "Back", Some(IconKind::Back))
                                .clicked()
                        {
                            actions.push(Action::PreviewTheme(ThemeId::NightShift));
                        }
                    });
                }
            });
        },
        |ui, _actions| {
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, "Theme preview");
                ui.add_space(SP_XS);
                body_muted(
                    ui,
                    theme,
                    &format!("Current theme · {}", state.preferences.theme.label()),
                );
                if editor.preview_theme != state.preferences.theme {
                    body_muted(
                        ui,
                        theme,
                        &format!("Previewing · {}", editor.preview_theme.label()),
                    );
                }
                ui.add_space(SP_XS);
                theme_preview_panel(ui, theme, &preview_tokens);
                ui.add_space(SP_XS);
                body_muted(ui, theme, "Windows title bar follows the app theme.");
            });
        },
    );
}

fn custom_accent_editor(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemeTokens,
    preview_tokens: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let editor = &state.ui.theme_editor;
    let validation = validate_custom_accent_hex(&editor.custom_hex_input);
    let has_error = editor.custom_hex_error.is_some() || validation.is_err();

    theme::inner_card(ui, theme, |ui| {
        ui.label(
            RichText::new(if editor.custom_hex_error.is_some() {
                "Enter a valid hex color"
            } else {
                "Set a custom accent color"
            })
            .size(theme.font_size(16.0))
            .semibold()
            .color(theme.ink),
        );
        ui.add_space(SP_XS);

        let mut hex_buf = editor.custom_hex_input.clone();
        let mut hex_resp = None;
        ui.horizontal_wrapped(|ui| {
            let (swatch_rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
            let swatch_color = match validation {
                Ok(rgb) => Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                Err(_) => preview_tokens.accent,
            };
            ui.painter().rect_filled(swatch_rect, 6.0, swatch_color);
            ui.painter().rect_stroke(
                swatch_rect,
                6.0,
                Stroke::new(1.0, theme.control_border),
                StrokeKind::Inside,
            );

            ui.label(
                RichText::new("Hex color")
                    .size(theme.font_size(13.5))
                    .color(theme.muted),
            );
            let edit = ui.add(
                TextEdit::singleline(&mut hex_buf)
                    .id(Id::unique("custom_accent_hex_input"))
                    .hint_text("#DEFC6C")
                    .desired_width(136.0),
            );
            edit.widget_info(|| {
                WidgetInfo::labeled(Role::TextInput, true, "Custom accent hex color")
            });
            theme::paint_focus_ring(ui, theme, &edit, 6.0);
            if edit.changed() {
                actions.push(Action::SetCustomThemeHex(hex_buf.clone()));
            }
            if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                apply_theme_live(ui.ctx(), state, actions);
            }
            hex_resp = Some(edit);
        });

        ui.add_space(SP_XS);
        body_muted(
            ui,
            theme,
            "Preview: primary action and current selection. Use six hexadecimal digits, for example #DEFC6C.",
        );
        ui.add_space(SP_XS);

        if let Some(err) = &editor.custom_hex_error {
            theme::notice_banner(
                ui,
                theme,
                NoticeTone::Warning,
                "Color is invalid",
                &format!("{err} Your current accent color is still active."),
            );
        } else {
            match validation {
                Ok(rgb) => {
                    let surface_lum = relative_luminance(0x1A, 0x1D, 0x22);
                    let accent_lum = relative_luminance(rgb[0], rgb[1], rgb[2]);
                    let ratio = contrast_ratio(accent_lum, surface_lum);
                    theme::notice_banner(
                        ui,
                        theme,
                        NoticeTone::Success,
                        "Contrast check passed",
                        &format!(
                            "Primary action and button text are clearly distinguishable ({ratio:.1}:1 on dark surface)."
                        ),
                    );
                }
                Err(err) => {
                    theme::notice_banner(
                        ui,
                        theme,
                        NoticeTone::Warning,
                        "Color cannot be saved yet",
                        &format!("{err} Your current accent color remains active."),
                    );
                }
            }
        }

        ui.add_space(SP_SM);
        ui.horizontal_wrapped(|ui| {
            if editor.custom_hex_error.is_some() {
                let edit_clicked =
                    theme::primary_button(ui, theme, "Edit accent color", Some(IconKind::Back))
                        .clicked();
                if let Some(edit) = hex_resp.take().filter(|_| edit_clicked) {
                    edit.request_focus();
                }
                if theme::secondary_button(ui, theme, "Apply custom color", Some(IconKind::Check))
                    .clicked()
                {
                    apply_theme_live(ui.ctx(), state, actions);
                }
                if theme::secondary_button(ui, theme, "Back to appearance", None).clicked() {
                    actions.push(Action::PreviewTheme(state.preferences.theme));
                }
            } else {
                if theme::primary_button_enabled(
                    ui,
                    theme,
                    "Apply custom color",
                    Some(IconKind::Check),
                    !has_error,
                )
                .clicked()
                {
                    apply_theme_live(ui.ctx(), state, actions);
                }
                if theme::secondary_button(ui, theme, "Cancel", Some(IconKind::Back)).clicked() {
                    actions.push(Action::PreviewTheme(state.preferences.theme));
                }
            }
        });
    });
}

fn apply_theme_live(ctx: &egui::Context, state: &AppState, actions: &mut Vec<Action>) {
    let editor = &state.ui.theme_editor;
    let can_apply = editor.preview_theme != ThemeId::Custom
        || validate_custom_accent_hex(&editor.custom_hex_input).is_ok();
    actions.push(Action::ApplyTheme);
    if can_apply {
        let mut next = state.preferences.clone();
        next.theme = editor.preview_theme;
        if editor.preview_theme == ThemeId::Custom {
            next.custom_accent_hex = editor.custom_hex_input.clone();
        }
        theme::configure(ctx, &next, state.ui.minimized);
    }
}

fn theme_preset_card(
    ui: &mut Ui,
    theme: &ThemeTokens,
    preset_tokens: &ThemeTokens,
    label: &str,
    selected: bool,
    width: f32,
) -> egui::Response {
    let (bg, border, label_color) = if selected {
        (
            theme.soft_accent_bg,
            Stroke::new(
                if theme.high_contrast { 2.0 } else { 1.4 },
                theme.soft_accent_border,
            ),
            theme.accent,
        )
    } else {
        (
            theme.inner_surface,
            Stroke::new(if theme.high_contrast { 1.5 } else { 1.0 }, theme.border),
            theme.ink,
        )
    };

    let frame = egui::Frame::new()
        .fill(bg)
        .stroke(border)
        .corner_radius(8)
        .inner_margin(9)
        .show(ui, |ui| {
            ui.set_width((width - 18.0 - 2.0 * border.width).max(0.0));
            let preview_w = ui.available_width();
            let (preview_rect, _) =
                ui.allocate_exact_size(Vec2::new(preview_w, 60.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(preview_rect, 6.0, preset_tokens.preview_bg);
            painter.rect_stroke(
                preview_rect,
                6.0,
                Stroke::new(1.0, theme.border),
                StrokeKind::Inside,
            );
            let rail = Rect::from_min_size(
                preview_rect.min + Vec2::new(8.0, 8.0),
                Vec2::new(24.0, 44.0),
            );
            painter.rect_filled(rail, 4.0, theme.raised);
            let bar = Rect::from_min_size(
                preview_rect.min + Vec2::new(42.0, 18.0),
                Vec2::new((preview_w - 54.0).max(24.0), 12.0),
            );
            painter.rect_filled(bar, 3.0, preset_tokens.accent);

            ui.add_space(6.0);
            ui.label(
                RichText::new(label)
                    .size(theme.font_size(13.0))
                    .semibold()
                    .color(label_color),
            );
        });

    let resp = ui.interact(
        frame.response.rect,
        ui.make_persistent_id(("theme_preset", label)),
        Sense::click(),
    );
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, selected, label));
    theme::paint_focus_ring(ui, theme, &resp, 8.0);
    resp
}

fn theme_preview_panel(ui: &mut Ui, outer_theme: &ThemeTokens, preview_tokens: &ThemeTokens) {
    let width = ui.available_width();
    egui::Frame::new()
        .fill(preview_tokens.preview_bg)
        .stroke(Stroke::new(1.0, outer_theme.border))
        .corner_radius(9)
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_min_width((width - 30.0).max(140.0));
            ui.label(
                RichText::new("Route ready")
                    .size(preview_tokens.font_size(18.0))
                    .semibold()
                    .color(preview_tokens.ink),
            );
            ui.add_space(SP_XS);
            egui::Frame::new()
                .fill(preview_tokens.accent)
                .corner_radius(7)
                .inner_margin(egui::Margin::symmetric(14, 9))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("Enable Flagg route")
                            .size(preview_tokens.font_size(13.5))
                            .semibold()
                            .color(preview_tokens.accent_ink),
                    );
                });
        });
}

fn accessibility(ui: &mut Ui, state: &AppState, theme: &ThemeTokens, actions: &mut Vec<Action>) {
    page_header(
        ui,
        theme,
        "Accessibility",
        "Adjust reading and interaction preferences.",
        "Back to settings",
        vec![Action::OpenAccountSubPage(AccountSubPage::Settings)],
        actions,
    );

    let prefs = &state.preferences;
    let dpi_percent = (ui.ctx().pixels_per_point() * 100.0).round() as u32;

    two_column_layout(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, "Display and interaction");
                ui.add_space(SP_XS);

                if let Some(enabled) = accessibility_toggle_section(
                    ui,
                    theme,
                    AccessibilityOption {
                        title: "Text size",
                        subtitle: &format!(
                            "Flagg follows Windows display scaling by default ({dpi_percent}% display scale · {}).",
                            if prefs.larger_text {
                                "Larger text 120%"
                            } else {
                                "100%"
                            }
                        ),
                        badge: if prefs.larger_text {
                            "Larger text"
                        } else {
                            "System default"
                        },
                        id_prefix: "text_size",
                        enabled: prefs.larger_text,
                        default_label: "Follow Windows",
                        enabled_label: "Larger text",
                    },
                ) {
                    let mut next = prefs.clone();
                    next.larger_text = enabled;
                    theme::configure(ui.ctx(), &next, state.ui.minimized);
                    actions.push(Action::SetLargerText(enabled));
                }

                ui.add_space(SP_XS);
                ui.separator();
                ui.add_space(SP_XS);

                if let Some(enabled) = accessibility_toggle_section(
                    ui,
                    theme,
                    AccessibilityOption {
                        title: "High contrast",
                        subtitle: "Increase contrast for fields, selected items and focus.",
                        badge: if prefs.high_contrast {
                            "Always on"
                        } else {
                            "System default"
                        },
                        id_prefix: "contrast",
                        enabled: prefs.high_contrast,
                        default_label: "Follow Windows",
                        enabled_label: "Always on",
                    },
                ) {
                    let mut next = prefs.clone();
                    next.high_contrast = enabled;
                    theme::configure(ui.ctx(), &next, state.ui.minimized);
                    actions.push(Action::SetHighContrast(enabled));
                }

                ui.add_space(SP_XS);
                ui.separator();
                ui.add_space(SP_XS);

                if let Some(enabled) = accessibility_toggle_section(
                    ui,
                    theme,
                    AccessibilityOption {
                        title: "Reduced motion",
                        subtitle: "Limit transitions and loading animations. Route status stays clear in text.",
                        badge: if prefs.reduced_motion {
                            "Always reduce"
                        } else {
                            "System default"
                        },
                        id_prefix: "motion",
                        enabled: prefs.reduced_motion,
                        default_label: "Follow Windows",
                        enabled_label: "Always reduce",
                    },
                ) {
                    let mut next = prefs.clone();
                    next.reduced_motion = enabled;
                    theme::configure(ui.ctx(), &next, state.ui.minimized);
                    actions.push(Action::SetReducedMotion(enabled));
                }

                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                ui.horizontal_wrapped(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Keyboard navigation")
                                .size(theme.font_size(14.5))
                                .semibold()
                                .color(theme.ink),
                        );
                        body_muted(ui, theme, "Use Tab and Shift+Tab to move between controls.");
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        theme::status_pill(ui, theme, NoticeTone::Success, "Enabled");
                    });
                });

                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_SM);
                if theme::primary_button(ui, theme, "Save preference", Some(IconKind::Check))
                    .clicked()
                {
                    actions.push(Action::OpenAccountSubPage(AccountSubPage::Settings));
                }
            });
        },
        |ui, _actions| {
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, "Keyboard support");
                ui.add_space(SP_XS);
                body_muted(ui, theme, "Enter or Space activates the focused control.");
                body_muted(
                    ui,
                    theme,
                    "Escape closes menus and returns to the prior view.",
                );
                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                kv_line(
                    ui,
                    theme,
                    "Text scale",
                    if prefs.larger_text { "120%" } else { "100%" },
                );
                kv_line(
                    ui,
                    theme,
                    "Contrast outlines",
                    if prefs.high_contrast {
                        "High contrast"
                    } else {
                        "Standard"
                    },
                );
                kv_line(
                    ui,
                    theme,
                    "Motion",
                    if prefs.reduced_motion {
                        "Reduced"
                    } else {
                        "Standard"
                    },
                );
            });
        },
    );
}

fn startup_and_tray(ui: &mut Ui, state: &AppState, theme: &ThemeTokens, actions: &mut Vec<Action>) {
    if state.ui.tray_consent_pending {
        page_header(
            ui,
            theme,
            "Keep a paid route active",
            "Start-up and tray",
            "Back to account",
            vec![
                Action::CancelTrayConsent,
                Action::OpenAccountSubPage(AccountSubPage::Overview),
            ],
            actions,
        );

        theme::section_card(ui, theme, |ui| {
            section_title(ui, theme, "Allow a paid route to keep running in the tray?");
            ui.add_space(SP_XS);
            body_muted(
                ui,
                theme,
                "Closing the window can keep an eligible paid session active.",
            );
            body_muted(
                ui,
                theme,
                "Choose Disconnect from the tray or game view to end the route.",
            );
            ui.add_space(SP_SM);
            theme::notice_banner(
                ui,
                theme,
                NoticeTone::Info,
                "Free-hour sessions still end on close",
                "Only an active paid pass can remain in the system tray when you close the Flagg window.",
            );
            ui.add_space(SP_MD);
            ui.separator();
            ui.add_space(SP_SM);
            ui.horizontal_wrapped(|ui| {
                if theme::primary_button(ui, theme, "Allow for paid routes", Some(IconKind::Check))
                    .clicked()
                {
                    actions.push(Action::ConfirmTrayConsent);
                }
                if theme::secondary_button(ui, theme, "Cancel", Some(IconKind::Back)).clicked() {
                    actions.push(Action::CancelTrayConsent);
                }
            });
        });
        return;
    }

    page_header(
        ui,
        theme,
        "Start-up and tray",
        "Choose how Flagg runs when the window is closed.",
        "Back to settings",
        vec![Action::OpenAccountSubPage(AccountSubPage::Settings)],
        actions,
    );

    two_column_layout(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, "Windows behavior");
                ui.add_space(SP_XS);
                ui.separator();
                if toggle_row_card(
                    ui,
                    theme,
                    "startup_launch_toggle",
                    state.preferences.launch_at_startup,
                    "Start Flagg when Windows signs in",
                    "Launch when I sign in · Start Flagg automatically after Windows sign-in.",
                )
                .clicked()
                {
                    actions.push(Action::SetLaunchAtStartup(
                        !state.preferences.launch_at_startup,
                    ));
                }

                ui.separator();
                if toggle_row_card(
                    ui,
                    theme,
                    "tray_paid_route_toggle",
                    state.preferences.keep_paid_route_in_tray,
                    "Keep a paid route active in the tray",
                    "Closing the window can keep an eligible paid session running.",
                )
                .clicked()
                {
                    actions.push(Action::RequestTrayPaidRoute(
                        !state.preferences.keep_paid_route_in_tray,
                    ));
                }

                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_SM);

                if state.ui.quit_disconnect_pending {
                    theme::notice_banner(
                        ui,
                        theme,
                        NoticeTone::Warning,
                        "Disconnecting active route before quitting…",
                        "Waiting for the Windows routing service to confirm teardown.",
                    );
                    if theme.animations_enabled {
                        ui.add_space(SP_XS);
                        ui.horizontal(|ui| {
                            ui.spinner();
                            body_muted(ui, theme, "Stopping active route…");
                        });
                    }
                } else if state.ui.quit_confirm_open {
                    theme::notice_banner(
                        ui,
                        theme,
                        NoticeTone::Warning,
                        "Disconnect and quit Flagg?",
                        "Closing Flagg now will stop your active optimized route cleanly.",
                    );
                    ui.add_space(SP_XS);
                    ui.horizontal_wrapped(|ui| {
                        if theme::primary_button(
                            ui,
                            theme,
                            "Quit and disconnect",
                            Some(IconKind::Close),
                        )
                        .clicked()
                        {
                            actions.push(Action::ConfirmQuitAndDisconnect);
                        }
                        if theme::secondary_button(ui, theme, "Cancel", Some(IconKind::Back))
                            .clicked()
                        {
                            actions.push(Action::CancelQuitConfirm);
                        }
                    });
                } else {
                    ui.horizontal_wrapped(|ui| {
                        if theme::secondary_button(
                            ui,
                            theme,
                            "Quit and disconnect",
                            Some(IconKind::Close),
                        )
                        .clicked()
                        {
                            actions.push(Action::ConfirmQuitAndDisconnect);
                        }
                        if state.preferences.keep_paid_route_in_tray
                            && state.account.active_pass()
                            && state.routing.phase.is_session_active()
                            && theme::secondary_button(
                                ui,
                                theme,
                                "Minimize to tray",
                                Some(IconKind::Minimize),
                            )
                            .clicked()
                        {
                            actions.push(Action::MinimizeToTray);
                        }
                    });
                }
            });
        },
        |ui, _actions| {
            theme::section_card(ui, theme, |ui| {
                if state.preferences.keep_paid_route_in_tray {
                    section_title(ui, theme, "Paid routes stay active");
                    ui.add_space(SP_XS);
                    body_muted(
                        ui,
                        theme,
                        "Closing the window keeps an eligible paid session running in the tray.",
                    );
                    body_muted(
                        ui,
                        theme,
                        "Free-hour routes still require disconnecting. Use Quit and disconnect to end any active route explicitly.",
                    );
                } else {
                    section_title(ui, theme, "Default behavior");
                    ui.add_space(SP_XS);
                    body_muted(ui, theme, "Closing Flagg ends its optimized route.");
                    body_muted(ui, theme, "Use Disconnect to end a route explicitly.");
                }
            });
        },
    );
}

fn support_hub(ui: &mut Ui, state: &AppState, theme: &ThemeTokens, actions: &mut Vec<Action>) {
    page_header(
        ui,
        theme,
        "Help and support",
        "Troubleshoot routing or prepare diagnostics for support.",
        "Back to account",
        vec![Action::OpenAccountSubPage(AccountSubPage::Overview)],
        actions,
    );

    two_column_layout(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, "Support tools");
                ui.add_space(SP_XS);

                ui.separator();
                if hub_row_button(
                    ui,
                    theme,
                    "support_connection_status",
                    IconKind::Signal,
                    "Connection status",
                    "Check the Windows service and current route status.",
                    None,
                )
                .clicked()
                {
                    actions.push(Action::OpenAccountSubPage(AccountSubPage::ServiceStatus));
                }

                ui.separator();
                if hub_row_button(
                    ui,
                    theme,
                    "support_preview_diagnostics",
                    IconKind::Info,
                    "Preview diagnostics",
                    "Review the report before you export it.",
                    None,
                )
                .clicked()
                {
                    actions.push(Action::BuildDiagnosticsPreview);
                    actions.push(Action::OpenAccountSubPage(AccountSubPage::Diagnostics));
                }

                ui.separator();
                if hub_row_button(
                    ui,
                    theme,
                    "support_updates_repair",
                    IconKind::Refresh,
                    "Updates and repair",
                    "Check installation health or run service repair.",
                    None,
                )
                .clicked()
                {
                    actions.push(Action::OpenAccountSubPage(AccountSubPage::UpdateAndRepair));
                }

                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_SM);
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button(ui, theme, "Open Flagg support", Some(IconKind::Arrow))
                        .clicked()
                    {
                        actions.push(Action::OpenWebsiteUrl {
                            url: WEBSITE_SUPPORT_URL.into(),
                            for_passes: false,
                        });
                    }
                    body_muted(ui, theme, WEBSITE_SUPPORT_URL);
                });
            });
        },
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, "Troubleshooting");
                ui.add_space(SP_XS);
                kv_line(ui, theme, "Routing service", &state.service.os_label);
                kv_line(
                    ui,
                    theme,
                    "Support reference",
                    &state.ui.diagnostics.correlation_id,
                );
                body_muted(ui, theme, "A diagnostic file is exported only on request.");

                ui.add_space(SP_XS);
                let copied_id = Id::unique("support_correlation_copied");
                let copied = ui
                    .ctx()
                    .data(|d| d.get_temp::<bool>(copied_id))
                    .unwrap_or(false);
                if theme::secondary_button(
                    ui,
                    theme,
                    if copied {
                        "Copied reference ID"
                    } else {
                        "Copy reference ID"
                    },
                    Some(if copied {
                        IconKind::Check
                    } else {
                        IconKind::Info
                    }),
                )
                .clicked()
                {
                    ui.ctx()
                        .copy_text(state.ui.diagnostics.correlation_id.clone());
                    ui.ctx().data_mut(|d| d.insert_temp(copied_id, true));
                }

                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                let mut analytics = state.preferences.analytics_enabled;
                if ui
                    .checkbox(&mut analytics, "Share routing reliability telemetry")
                    .changed()
                {
                    actions.push(Action::SetAnalyticsEnabled(analytics));
                }
                ui.label(
                    RichText::new(
                        "Sends connection timings, path status, and probe counts to improve Flagg.",
                    )
                    .size(theme.font_size(11.5))
                    .color(theme.muted),
                );
            });
        },
    );
}

fn service_status(ui: &mut Ui, state: &AppState, theme: &ThemeTokens, actions: &mut Vec<Action>) {
    page_header(
        ui,
        theme,
        "Connection status",
        "Flagg",
        "Back to account",
        vec![Action::OpenAccountSubPage(AccountSubPage::Overview)],
        actions,
    );

    let service_headline = if !state.service.installed {
        "The Windows routing service is not installed on this PC."
    } else if state.service.running && state.service.driver_healthy {
        "The Windows routing service is available on this PC."
    } else {
        "The Windows routing service needs attention."
    };

    two_column_layout(
        ui,
        actions,
        |ui, actions| {
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, service_headline);
                ui.add_space(SP_XS);

                kv_line(
                    ui,
                    theme,
                    "Windows service",
                    &format!(
                        "{} · {} (epoch #{}, seq #{})",
                        if state.service.installed {
                            "Installed"
                        } else {
                            "Not installed"
                        },
                        if state.service.running {
                            "Running"
                        } else {
                            "Stopped"
                        },
                        state.service.service_epoch,
                        state.service.last_sequence,
                    ),
                );
                kv_line(
                    ui,
                    theme,
                    "Signed WFP driver",
                    if state.service.driver_healthy {
                        "Healthy"
                    } else {
                        "Repair needed"
                    },
                );
                let route_state_text = match &state.routing.active_session {
                    Some(sess) if state.routing.phase.is_connected_forwarding() => format!(
                        "{} · {} ({} → {})",
                        state.routing.phase.label(),
                        sess.game_name,
                        game_region_label(&sess.game_region),
                        sess.relay_label
                    ),
                    _ => state.routing.phase.label().to_owned(),
                };
                kv_line(ui, theme, "Active route state", &route_state_text);

                if let Some(code) = state.service.last_error {
                    let detail = state
                        .service
                        .last_error_detail
                        .as_deref()
                        .unwrap_or(code.user_message());
                    kv_line(
                        ui,
                        theme,
                        "Last error",
                        &format!("{} · {detail}", code.as_str()),
                    );
                }

                ui.add_space(SP_SM);
                ui.separator();
                ui.add_space(SP_XS);
                ui.label(
                    RichText::new("Relay directory heartbeat & forwarding")
                        .size(theme.font_size(15.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.add_space(SP_XS);

                if state.service.relays_loading {
                    ui.horizontal(|ui| {
                        if theme.animations_enabled {
                            ui.spinner();
                        }
                        body_muted(ui, theme, "Checking relay directory…");
                    });
                } else {
                    if state.service.relays_stale {
                        theme::notice_banner(
                            ui,
                            theme,
                            NoticeTone::Warning,
                            "Relay status has expired",
                            "Refresh to read the latest relay heartbeat and forwarding status.",
                        );
                        ui.add_space(SP_XS);
                    }
                    if let Some(err) = &state.service.relays_error {
                        theme::notice_banner(
                            ui,
                            theme,
                            NoticeTone::Warning,
                            "Relay directory unavailable",
                            err,
                        );
                        ui.add_space(SP_XS);
                    }
                    if state.service.relays.is_empty() {
                        body_muted(ui, theme, "No regional relays are listed.");
                    } else {
                        for relay in &state.service.relays {
                            let (tone, summary) = if !relay.agent_reporting {
                                (NoticeTone::Warning, "No recent heartbeat")
                            } else if relay.forwarding_ready {
                                (
                                    NoticeTone::Success,
                                    "Heartbeat active · Forwarding reported",
                                )
                            } else {
                                (
                                    NoticeTone::Info,
                                    "Heartbeat active · Forwarding unconfirmed",
                                )
                            };
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(&relay.label)
                                        .size(theme.font_size(13.5))
                                        .semibold()
                                        .color(theme.ink),
                                );
                                body_muted(ui, theme, &relay.id);
                                theme::status_pill(ui, theme, tone, summary);
                            });
                        }
                    }
                }

                ui.add_space(SP_MD);
                ui.separator();
                ui.add_space(SP_SM);
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button_enabled(
                        ui,
                        theme,
                        "Refresh status",
                        Some(IconKind::Refresh),
                        !state.service.relays_loading,
                    )
                    .clicked()
                    {
                        actions.push(Action::RefreshServiceStatus);
                    }
                    if !state.service.installed {
                        if theme::secondary_button(ui, theme, "View setup", Some(IconKind::Arrow))
                            .clicked()
                        {
                            actions.push(Action::StartWindowsSetup);
                        }
                    } else if theme::secondary_button(
                        ui,
                        theme,
                        "Repair service",
                        Some(IconKind::Shield),
                    )
                    .clicked()
                    {
                        actions.push(Action::BeginServiceRepair);
                    }
                    if theme::secondary_button(ui, theme, "Back to support", Some(IconKind::Back))
                        .clicked()
                    {
                        actions.push(Action::OpenAccountSubPage(AccountSubPage::Support));
                    }
                });
            });
        },
        |ui, _actions| {
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, "Service health");
                ui.add_space(SP_XS);
                kv_line(ui, theme, "Version", &state.service.app_version);
                kv_line(ui, theme, "Platform", &state.service.os_label);
                kv_line(
                    ui,
                    theme,
                    "Support ID",
                    &state.ui.diagnostics.correlation_id,
                );
                kv_line(
                    ui,
                    theme,
                    "Reconciliation",
                    if state.service.needs_reconcile {
                        "GetState sync pending"
                    } else {
                        "In sync"
                    },
                );
            });
        },
    );
}

fn diagnostics(ui: &mut Ui, state: &AppState, theme: &ThemeTokens, actions: &mut Vec<Action>) {
    let diag = &state.ui.diagnostics;

    if let Some(DiagnosticsExportOutcome::Saved { path_display }) = &diag.export_outcome {
        page_header(
            ui,
            theme,
            "Diagnostics saved",
            "Help and support",
            "Back to account",
            vec![
                Action::BuildDiagnosticsPreview,
                Action::OpenAccountSubPage(AccountSubPage::Overview),
            ],
            actions,
        );
        theme::section_card(ui, theme, |ui| {
            section_title(ui, theme, "Your diagnostic report is ready");
            ui.add_space(SP_XS);
            body_muted(
                ui,
                theme,
                "Flagg saved the report to the location you chose.",
            );
            kv_line(ui, theme, "Saved location", path_display);
            body_muted(
                ui,
                theme,
                "You can share the file with support if you choose.",
            );
            ui.add_space(SP_SM);
            theme::notice_banner(
                ui,
                theme,
                NoticeTone::Success,
                "Personal identifiers excluded",
                "Tokens, email, raw destination IPs, and full executable paths were omitted.",
            );
            ui.add_space(SP_MD);
            ui.separator();
            ui.add_space(SP_SM);
            ui.horizontal_wrapped(|ui| {
                if theme::primary_button(ui, theme, "Back to help", Some(IconKind::Back)).clicked()
                {
                    actions.push(Action::BuildDiagnosticsPreview);
                    actions.push(Action::OpenAccountSubPage(AccountSubPage::Support));
                }
                if theme::secondary_button(ui, theme, "Preview again", Some(IconKind::Refresh))
                    .clicked()
                {
                    actions.push(Action::BuildDiagnosticsPreview);
                }
            });
        });
        return;
    }

    page_header(
        ui,
        theme,
        "Preview diagnostics",
        "Review the export before saving a copy.",
        "Back to help",
        vec![Action::OpenAccountSubPage(AccountSubPage::Support)],
        actions,
    );

    theme::section_card(ui, theme, |ui| {
        section_title(ui, theme, "Included in this export");
        body_muted(ui, theme, "Opt-in redacted preview");
        ui.add_space(SP_XS);

        kv_line(
            ui,
            theme,
            "App and Windows version",
            &format!("{} · {}", state.service.app_version, state.service.os_label),
        );
        kv_line(
            ui,
            theme,
            "Routing service state",
            if state.service.installed && state.service.running {
                "Available"
            } else {
                "Service unavailable"
            },
        );
        kv_line(
            ui,
            theme,
            "Last error",
            state
                .service
                .last_error
                .map(|c| c.as_str())
                .unwrap_or("None"),
        );
        kv_line(ui, theme, "Support reference", &diag.correlation_id);

        ui.add_space(SP_SM);
        ui.label(
            RichText::new("Redacted payload preview")
                .size(theme.font_size(14.0))
                .semibold()
                .color(theme.ink),
        );
        ui.add_space(4.0);
        theme::inner_card(ui, theme, |ui| {
            ScrollArea::vertical()
                .id_salt("diagnostics_payload_preview")
                .max_height(150.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(&diag.preview_text)
                            .monospace()
                            .size(theme.font_size(12.0))
                            .color(theme.ink),
                    );
                });
        });

        ui.add_space(SP_SM);
        theme::notice_banner(
            ui,
            theme,
            NoticeTone::Info,
            "Personal identifiers excluded",
            "The export excludes credentials, email, raw destination IPs, packet contents, and full file paths.",
        );

        match &diag.export_outcome {
            Some(DiagnosticsExportOutcome::Canceled) => {
                ui.add_space(SP_XS);
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Warning,
                    "Save canceled",
                    "The Windows Save As dialog was canceled. No file was written.",
                );
            }
            Some(DiagnosticsExportOutcome::WriteFailed { reason }) => {
                ui.add_space(SP_XS);
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Danger,
                    "Diagnostics export failed",
                    reason,
                );
            }
            _ => {}
        }

        ui.add_space(SP_SM);
        let mut opt_in = diag.opt_in_confirmed;
        if ui
            .checkbox(
                &mut opt_in,
                "I have reviewed this redacted diagnostics payload and want to save a copy.",
            )
            .changed()
        {
            actions.push(Action::SetDiagnosticsOptIn(opt_in));
        }

        ui.add_space(SP_SM);
        ui.separator();
        ui.add_space(SP_SM);
        ui.horizontal_wrapped(|ui| {
            if theme::primary_button_enabled(
                ui,
                theme,
                "Export diagnostics",
                Some(IconKind::Arrow),
                diag.opt_in_confirmed,
            )
            .clicked()
            {
                actions.push(Action::ExportDiagnostics);
            }
            if theme::secondary_button(ui, theme, "Refresh preview", Some(IconKind::Refresh))
                .clicked()
            {
                actions.push(Action::BuildDiagnosticsPreview);
            }
            if theme::secondary_button(ui, theme, "Cancel", Some(IconKind::Back)).clicked() {
                actions.push(Action::OpenAccountSubPage(AccountSubPage::Support));
            }
        });
    });
}

fn update_and_repair(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    let upd = &state.ui.update;

    match &upd.phase {
        UpdatePhase::ConfirmInstall => {
            page_header(
                ui,
                theme,
                "Install update",
                "Windows installation",
                "Back to account",
                vec![Action::OpenAccountSubPage(AccountSubPage::Overview)],
                actions,
            );
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, "Close active sessions before updating.");
                ui.add_space(SP_XS);
                body_muted(
                    ui,
                    theme,
                    "Flagg closes during the update and reopens when it finishes.",
                );
                body_muted(ui, theme, "Your account and purchases are preserved.");
                if state.routing.phase.is_session_active() {
                    ui.add_space(SP_SM);
                    theme::notice_banner(
                        ui,
                        theme,
                        NoticeTone::Warning,
                        "Active routing session detected",
                        "Disconnect your active game route before applying an update.",
                    );
                }
                ui.add_space(SP_MD);
                ui.separator();
                ui.add_space(SP_SM);
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button_enabled(
                        ui,
                        theme,
                        "Continue update",
                        Some(IconKind::Check),
                        !state.routing.phase.is_session_active(),
                    )
                    .clicked()
                    {
                        actions.push(Action::ConfirmInstallUpdate);
                    }
                    if theme::secondary_button(ui, theme, "Later", Some(IconKind::Back)).clicked() {
                        actions.push(Action::CancelInstallUpdate);
                    }
                });
            });
            return;
        }
        UpdatePhase::BlockedActiveSession => {
            page_header(
                ui,
                theme,
                "Updates and repair",
                "Update blocked while routing",
                "Back to account",
                vec![Action::OpenAccountSubPage(AccountSubPage::Overview)],
                actions,
            );
            theme::recovery_panel(
                ui,
                theme,
                Some(ErrorCode::SessionConflict),
                "End your active routing session before updating",
                "Flagg never replaces the signed service or WFP driver while a game route is active.",
                Some(("Return to Games", Action::Navigate(Page::Games))),
                Some(("Later", Action::CancelInstallUpdate)),
                actions,
            );
            return;
        }
        UpdatePhase::Installing { step } => {
            page_header(
                ui,
                theme,
                "Installing Flagg update",
                "Flagg",
                "Back to account",
                vec![Action::OpenAccountSubPage(AccountSubPage::Overview)],
                actions,
            );
            theme::section_card(ui, theme, |ui| {
                section_title(
                    ui,
                    theme,
                    "Windows is verifying the signed update and restarting the service.",
                );
                ui.add_space(SP_SM);
                let step_state = |idx: u8| {
                    if *step > idx {
                        StepState::Done
                    } else if *step == idx {
                        StepState::Active
                    } else {
                        StepState::Pending
                    }
                };
                theme::progress_steps(
                    ui,
                    theme,
                    &[
                        ("Verify signed publisher and artifact hash", step_state(1)),
                        (
                            "Verify monotonic release sequence and stop service",
                            step_state(2),
                        ),
                        ("Apply update and confirm service health", step_state(3)),
                    ],
                );
                ui.add_space(SP_MD);
                ui.separator();
                ui.add_space(SP_SM);
                if theme::secondary_button(ui, theme, "Back to support", Some(IconKind::Back))
                    .clicked()
                {
                    actions.push(Action::OpenAccountSubPage(AccountSubPage::Support));
                }
            });
            return;
        }
        UpdatePhase::Failed { message } => {
            page_header(
                ui,
                theme,
                "Update failed",
                "Windows installation",
                "Back to account",
                vec![Action::OpenAccountSubPage(AccountSubPage::Overview)],
                actions,
            );
            theme::recovery_panel(
                ui,
                theme,
                Some(ErrorCode::ServiceUnavailable),
                "Could not install the Flagg update",
                &format!(
                    "{message} Flagg kept the previous signed build and security rollback floor intact."
                ),
                Some(("Try again", Action::RequestInstallUpdate)),
                Some(("Repair service", Action::BeginServiceRepair)),
                actions,
            );
            return;
        }
        UpdatePhase::Idle => {}
    }

    match &upd.repair_phase {
        RepairPhase::Running => {
            page_header(
                ui,
                theme,
                "Repair Windows service",
                "Windows installation",
                "Back to account",
                vec![Action::OpenAccountSubPage(AccountSubPage::Overview)],
                actions,
            );
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, "Windows may request administrator approval.");
                ui.add_space(SP_XS);
                body_muted(
                    ui,
                    theme,
                    "Flagg checks its signed routing components and restarts the service.",
                );
                body_muted(
                    ui,
                    theme,
                    "No optimized route starts until the repair succeeds and you enable one.",
                );
                ui.add_space(SP_SM);
                theme::progress_steps(
                    ui,
                    theme,
                    &[
                        ("Inspect signed service and WFP driver", StepState::Done),
                        ("Restart Windows routing service", StepState::Active),
                        ("Verify local IPC health", StepState::Pending),
                    ],
                );
                ui.add_space(SP_SM);
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Info,
                    "Routing is paused",
                    "You can still use the normal connection while the service is repaired.",
                );
                ui.add_space(SP_MD);
                ui.separator();
                ui.add_space(SP_SM);
                if theme::secondary_button(ui, theme, "Cancel", Some(IconKind::Back)).clicked() {
                    actions.push(Action::OpenAccountSubPage(AccountSubPage::Support));
                }
            });
        }
        RepairPhase::Ready => {
            page_header(
                ui,
                theme,
                "Routing service ready",
                "Windows installation",
                "Back to account",
                vec![Action::OpenAccountSubPage(AccountSubPage::Overview)],
                actions,
            );
            theme::section_card(ui, theme, |ui| {
                section_title(ui, theme, "Repair finished");
                ui.add_space(SP_XS);
                body_muted(
                    ui,
                    theme,
                    "Flagg confirmed the Windows routing service is running.",
                );
                body_muted(ui, theme, "Return to your game to run a fresh route check.");
                ui.add_space(SP_SM);
                theme::notice_banner(
                    ui,
                    theme,
                    NoticeTone::Success,
                    "Setup complete",
                    "No optimized route is active.",
                );
                ui.add_space(SP_MD);
                ui.separator();
                ui.add_space(SP_SM);
                ui.horizontal_wrapped(|ui| {
                    if theme::primary_button(ui, theme, "Back to Games", Some(IconKind::Back))
                        .clicked()
                    {
                        actions.push(Action::Navigate(Page::Games));
                    }
                    if theme::secondary_button(
                        ui,
                        theme,
                        "Connection status",
                        Some(IconKind::Signal),
                    )
                    .clicked()
                    {
                        actions.push(Action::OpenAccountSubPage(AccountSubPage::ServiceStatus));
                    }
                    if upd.available_version.is_some()
                        && theme::secondary_button(
                            ui,
                            theme,
                            "Review update",
                            Some(IconKind::Arrow),
                        )
                        .clicked()
                    {
                        actions.push(Action::RequestInstallUpdate);
                    }
                });
            });
        }
        RepairPhase::Failed { message } => {
            page_header(
                ui,
                theme,
                "Service repair failed",
                "Windows installation",
                "Back to account",
                vec![Action::OpenAccountSubPage(AccountSubPage::Overview)],
                actions,
            );
            theme::recovery_panel(
                ui,
                theme,
                Some(ErrorCode::ServiceUnavailable),
                "Could not repair the Windows routing service",
                message,
                Some(("Retry repair", Action::BeginServiceRepair)),
                Some((
                    "Preview diagnostics",
                    Action::OpenAccountSubPage(AccountSubPage::Diagnostics),
                )),
                actions,
            );
        }
        RepairPhase::Idle => {
            page_header(
                ui,
                theme,
                "Updates and repair",
                "Windows installation",
                "Back to account",
                vec![Action::OpenAccountSubPage(AccountSubPage::Overview)],
                actions,
            );
            two_column_layout(
                ui,
                actions,
                |ui, actions| {
                    theme::section_card(ui, theme, |ui| {
                        if let Some(version) = &upd.available_version {
                            section_title(ui, theme, "A Flagg update is available");
                            ui.add_space(SP_XS);
                            body_muted(
                                ui,
                                theme,
                                &format!("Version {version} · {}", upd.release_notes),
                            );
                            body_muted(
                                ui,
                                theme,
                                "Schedule installation after ending an optimized session.",
                            );
                        } else {
                            section_title(ui, theme, "Flagg is up to date");
                            ui.add_space(SP_XS);
                            body_muted(
                                ui,
                                theme,
                                &format!(
                                    "Installed version {} is verified.",
                                    state.service.app_version
                                ),
                            );
                        }
                        ui.add_space(SP_SM);
                        theme::notice_banner(
                            ui,
                            theme,
                            NoticeTone::Info,
                            "Signed Windows installer",
                            "During a real update, Windows verifies the installer publisher, artifact hash, and monotonic version.",
                        );
                        if state.routing.phase.is_session_active() {
                            ui.add_space(SP_XS);
                            theme::notice_banner(
                                ui,
                                theme,
                                NoticeTone::Warning,
                                "Active routing session",
                                "Updates cannot be installed while a routing session is active.",
                            );
                        }
                        ui.add_space(SP_MD);
                        ui.separator();
                        ui.add_space(SP_SM);
                        ui.horizontal_wrapped(|ui| {
                            if upd.available_version.is_some()
                                && theme::primary_button(
                                    ui,
                                    theme,
                                    "Review update",
                                    Some(IconKind::Arrow),
                                )
                                .clicked()
                            {
                                actions.push(Action::RequestInstallUpdate);
                            }
                            if theme::secondary_button(
                                ui,
                                theme,
                                "Repair service",
                                Some(IconKind::Shield),
                            )
                            .clicked()
                            {
                                actions.push(Action::BeginServiceRepair);
                            }
                        });
                    });
                },
                |ui, _actions| {
                    theme::section_card(ui, theme, |ui| {
                        section_title(ui, theme, "Current installation");
                        ui.add_space(SP_XS);
                        kv_line(ui, theme, "Installed", &state.service.app_version);
                        kv_line(
                            ui,
                            theme,
                            "Service",
                            if state.service.running {
                                "Available"
                            } else {
                                "Unavailable"
                            },
                        );
                        kv_line(
                            ui,
                            theme,
                            "Driver",
                            if state.service.driver_healthy {
                                "Healthy"
                            } else {
                                "Needs repair"
                            },
                        );
                        body_muted(ui, theme, "No update has started.");
                    });
                },
            );
        }
    }
}

fn page_header(
    ui: &mut Ui,
    theme: &ThemeTokens,
    title: &str,
    subtitle: &str,
    back_label: &str,
    back_actions: Vec<Action>,
    actions: &mut Vec<Action>,
) {
    if ui.available_width() < 500.0 {
        if theme::ghost_link(ui, theme, back_label).clicked() {
            actions.extend(back_actions);
        }
        theme::page_heading(ui, theme, title, subtitle);
        return;
    }

    let avail = ui.available_width();
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width((avail - 190.0).max(220.0));
            theme::page_heading(ui, theme, title, subtitle);
        });
        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
            if theme::ghost_link(ui, theme, back_label).clicked() {
                actions.extend(back_actions);
            }
        });
    });
}

fn two_column_layout(
    ui: &mut Ui,
    actions: &mut Vec<Action>,
    left: impl FnOnce(&mut Ui, &mut Vec<Action>),
    right: impl FnOnce(&mut Ui, &mut Vec<Action>),
) {
    theme::panel_columns(ui, actions, 840.0, 0.64, left, right);
}

fn section_title(ui: &mut Ui, theme: &ThemeTokens, text: &str) {
    ui.label(
        RichText::new(text)
            .size(theme.font_size(17.5))
            .semibold()
            .color(theme.ink),
    );
}

fn body_muted(ui: &mut Ui, theme: &ThemeTokens, text: &str) {
    ui.label(
        RichText::new(text)
            .size(theme.font_size(13.0))
            .color(theme.muted),
    );
}

fn kv_line(ui: &mut Ui, theme: &ThemeTokens, key: &str, value: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!("{key} ·"))
                .size(theme.font_size(13.0))
                .color(theme.muted),
        );
        ui.label(
            RichText::new(value)
                .size(theme.font_size(13.0))
                .semibold()
                .color(theme.ink),
        );
    });
}

fn hub_row_button(
    ui: &mut Ui,
    theme: &ThemeTokens,
    id_salt: &str,
    icon: IconKind,
    title: &str,
    subtitle: &str,
    trailing: Option<&str>,
) -> egui::Response {
    let width = ui.available_width();
    let frame = egui::Frame::new()
        .fill(Color32::TRANSPARENT)
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(6, 10))
        .show(ui, |ui| {
            ui.set_min_width((width - 14.0).max(160.0));
            ui.horizontal(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(19.0), Sense::hover());
                theme::paint_icon(ui.painter(), icon_rect, icon, theme.blue, 1.7);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.set_max_width((width - 170.0).max(120.0));
                    ui.label(
                        RichText::new(title)
                            .size(theme.font_size(14.5))
                            .semibold()
                            .color(theme.ink),
                    );
                    body_muted(ui, theme, subtitle);
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (chev_rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    theme::paint_icon(ui.painter(), chev_rect, IconKind::Chevron, theme.dim, 1.6);
                    if let Some(value) = trailing {
                        ui.label(
                            RichText::new(value)
                                .size(theme.font_size(12.5))
                                .color(theme.muted),
                        );
                    }
                });
            });
        });
    let resp = ui.interact(
        frame.response.rect,
        ui.make_persistent_id(id_salt),
        Sense::click(),
    );
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, title));
    theme::paint_focus_ring(ui, theme, &resp, 8.0);
    resp
}

fn accessibility_group_header(
    ui: &mut Ui,
    theme: &ThemeTokens,
    title: &str,
    subtitle: &str,
    badge: &str,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(title)
                .size(theme.font_size(15.0))
                .semibold()
                .color(theme.ink),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(badge)
                    .size(theme.font_size(12.5))
                    .semibold()
                    .color(theme.muted),
            );
        });
    });
    body_muted(ui, theme, subtitle);
    ui.add_space(4.0);
}

struct AccessibilityOption<'a> {
    title: &'a str,
    subtitle: &'a str,
    badge: &'a str,
    id_prefix: &'a str,
    enabled: bool,
    default_label: &'a str,
    enabled_label: &'a str,
}

fn accessibility_toggle_section(
    ui: &mut Ui,
    theme: &ThemeTokens,
    opt: AccessibilityOption<'_>,
) -> Option<bool> {
    accessibility_group_header(ui, theme, opt.title, opt.subtitle, opt.badge);
    let option_w = ((ui.available_width() - SP_SM) * 0.5).clamp(150.0, 260.0);
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        if radio_option_pill(
            ui,
            theme,
            (opt.id_prefix, false),
            !opt.enabled,
            opt.default_label,
            option_w,
        )
        .clicked()
        {
            picked = Some(false);
        }
        if radio_option_pill(
            ui,
            theme,
            (opt.id_prefix, true),
            opt.enabled,
            opt.enabled_label,
            option_w,
        )
        .clicked()
        {
            picked = Some(true);
        }
    });
    picked
}

fn radio_option_pill(
    ui: &mut Ui,
    theme: &ThemeTokens,
    id_salt: (&str, bool),
    selected: bool,
    title: &str,
    width: f32,
) -> egui::Response {
    let (fill, stroke) = if selected {
        (
            theme.soft_accent_bg,
            Stroke::new(
                if theme.high_contrast { 2.0 } else { 1.3 },
                theme.soft_accent_border,
            ),
        )
    } else {
        (
            theme.inner_surface,
            Stroke::new(
                if theme.high_contrast { 1.5 } else { 1.0 },
                theme.control_border,
            ),
        )
    };
    let frame = egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_min_width((width - 26.0).max(120.0));
            ui.horizontal(|ui| {
                let (radio_rect, _) = ui.allocate_exact_size(Vec2::splat(17.0), Sense::hover());
                let center = radio_rect.center();
                let painter = ui.painter();
                if selected {
                    painter.circle_filled(center, 8.0, theme.accent);
                    painter.circle_filled(center, 3.0, theme.accent_ink);
                } else {
                    painter.circle_filled(center, 8.0, theme.inner_surface);
                    painter.circle_stroke(center, 8.0, Stroke::new(1.3, theme.control_border));
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new(title)
                        .size(theme.font_size(13.5))
                        .semibold()
                        .color(theme.ink),
                );
            });
        });
    let resp = ui.interact(
        frame.response.rect,
        ui.make_persistent_id(id_salt),
        Sense::click(),
    );
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, selected, title));
    theme::paint_focus_ring(ui, theme, &resp, 8.0);
    resp
}

fn toggle_row_card(
    ui: &mut Ui,
    theme: &ThemeTokens,
    id_salt: &str,
    checked: bool,
    title: &str,
    subtitle: &str,
) -> egui::Response {
    let width = ui.available_width();
    let frame = egui::Frame::new()
        .fill(Color32::TRANSPARENT)
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(6, 10))
        .show(ui, |ui| {
            ui.set_min_width((width - 14.0).max(160.0));
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width((width - 120.0).max(120.0));
                    ui.label(
                        RichText::new(title)
                            .size(theme.font_size(14.5))
                            .semibold()
                            .color(theme.ink),
                    );
                    body_muted(ui, theme, subtitle);
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    theme::status_pill(
                        ui,
                        theme,
                        if checked {
                            NoticeTone::Success
                        } else {
                            NoticeTone::Info
                        },
                        if checked { "On" } else { "Off" },
                    );
                });
            });
        });
    let resp = ui.interact(
        frame.response.rect,
        ui.make_persistent_id(id_salt),
        Sense::click(),
    );
    resp.widget_info(|| WidgetInfo::selected(Role::Switch, true, checked, title));
    theme::paint_focus_ring(ui, theme, &resp, 8.0);
    resp
}

fn accessibility_summary(prefs: &Preferences) -> String {
    let mut active = Vec::new();
    if prefs.larger_text {
        active.push("Larger text");
    }
    if prefs.high_contrast {
        active.push("High contrast");
    }
    if prefs.reduced_motion {
        active.push("Reduced motion");
    }
    if active.is_empty() {
        "System defaults".into()
    } else {
        active.join(" · ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::RoutingPhase;
    use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Shape};

    fn render_screen(
        state: &AppState,
        context: &egui::Context,
        size: [f32; 2],
        events: Vec<Event>,
    ) -> (egui::FullOutput, Vec<Action>) {
        let catalog = Catalog::bundled();
        let art = ArtStore::default();
        let theme = theme::configure(context, &state.preferences, state.ui.minimized);
        let mut actions = Vec::new();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(size[0], size[1]));
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| {
                ScrollArea::vertical().show(ui, |ui| {
                    show(ui, state, &catalog, &art, &theme, &mut actions);
                });
            },
        );
        output.textures_delta.clear();
        (output, actions)
    }

    fn text_center(output: &egui::FullOutput, needle: &str) -> Option<Pos2> {
        fn find(shape: &Shape, needle: &str, exact: bool) -> Option<Pos2> {
            match shape {
                Shape::Text(text)
                    if (exact && text.galley.text() == needle)
                        || (!exact && text.galley.text().contains(needle)) =>
                {
                    Some(text.pos + text.galley.rect.center().to_vec2())
                }
                Shape::Vec(shapes) => shapes.iter().find_map(|s| find(s, needle, exact)),
                _ => None,
            }
        }
        output
            .shapes
            .iter()
            .find_map(|s| find(&s.shape, needle, true))
            .or_else(|| {
                output
                    .shapes
                    .iter()
                    .find_map(|s| find(&s.shape, needle, false))
            })
    }

    fn click_text(state: &mut AppState, context: &egui::Context, size: [f32; 2], needle: &str) {
        for action in click_text_collect(state, context, size, needle) {
            state.apply(action);
        }
    }

    fn click_text_collect(
        state: &AppState,
        context: &egui::Context,
        size: [f32; 2],
        needle: &str,
    ) -> Vec<Action> {
        let (out, _) = render_screen(state, context, size, vec![]);
        let pos = text_center(&out, needle)
            .unwrap_or_else(|| panic!("expected text {needle:?} to be rendered"));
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
        let (_, _) = render_screen(state, context, size, vec![Event::PointerMoved(pos), press]);
        let (_, actions) = render_screen(state, context, size, vec![release]);
        actions
    }

    #[test]
    fn renders_all_28_section_06_frames_at_reference_and_compact_sizes() {
        let frames = [
            ("settings", "Settings"),
            ("appearance", "Appearance"),
            ("themeMidnight", "Midnight"),
            ("themeEmber", "Ember"),
            ("themeArcade", "Arcade"),
            ("customTheme", "Custom accent"),
            ("customInvalid", "Color is invalid"),
            ("themeSaved", "Appearance updated"),
            ("accessibility", "Accessibility"),
            ("largeText", "Follow Windows"),
            ("largeTextOn", "Larger text"),
            ("highContrast", "High contrast"),
            ("highContrastOn", "Always on"),
            ("reducedMotion", "Reduced motion"),
            ("reducedMotionOn", "Always reduce"),
            ("tray", "Start-up and tray"),
            ("trayLaunchOn", "Start Flagg when Windows signs in"),
            ("trayConsent", "Keep a paid route active"),
            ("trayAllowed", "Paid routes stay active"),
            ("support", "Help and support"),
            ("serviceStatus", "Connection status"),
            ("diagnostics", "Preview diagnostics"),
            ("diagnosticsSaved", "Diagnostics saved"),
            ("update", "Updates and repair"),
            ("updateConfirm", "Install update"),
            ("updating", "Installing Flagg update"),
            ("repairing", "Repair Windows service"),
            ("repairResult", "Routing service ready"),
        ];

        for (key, expected_text) in frames {
            let state =
                AppState::from_frame_key(key).unwrap_or_else(|| panic!("frame {key} must resolve"));
            for size in [[1200.0, 800.0], [960.0, 680.0]] {
                let ctx = egui::Context::default();
                let (out, _) = render_screen(&state, &ctx, size, vec![]);
                let center = text_center(&out, expected_text)
                    .unwrap_or_else(|| panic!("{key} must contain {expected_text:?} at {size:?}"));
                let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(size[0], size[1]));
                assert!(
                    screen.contains(center),
                    "{key} text {expected_text:?} clipped outside {size:?}: {center:?}"
                );
            }
        }
    }

    #[test]
    fn appearance_supports_all_five_themes_invalid_hex_contrast_and_saved_flow() {
        let ctx = egui::Context::default();
        let mut state = AppState::from_frame_key("appearance").unwrap();

        for (label, expected) in [
            ("Midnight", ThemeId::Midnight),
            ("Ember", ThemeId::Ember),
            ("Arcade", ThemeId::Arcade),
            ("Night Shift", ThemeId::NightShift),
        ] {
            click_text(&mut state, &ctx, [1200.0, 800.0], label);
            assert_eq!(state.ui.theme_editor.preview_theme, expected);
            let apply_label = if expected == ThemeId::NightShift {
                "Apply appearance"
            } else {
                "Apply theme"
            };
            click_text(&mut state, &ctx, [1200.0, 800.0], apply_label);
            assert_eq!(state.preferences.theme, expected);
            assert!(state.ui.theme_editor.saved_notice);
            let (saved_out, _) = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
            assert!(text_center(&saved_out, "Your appearance was saved.").is_some());
            click_text(&mut state, &ctx, [1200.0, 800.0], "Back to appearance");
            assert!(!state.ui.theme_editor.saved_notice);
        }

        // Custom accent: invalid hex and low-contrast hex fail cleanly; valid hex saves and configures context.
        click_text(&mut state, &ctx, [1200.0, 800.0], "Custom accent");
        assert_eq!(state.ui.theme_editor.preview_theme, ThemeId::Custom);

        state.apply(Action::SetCustomThemeHex("#12G86B".into()));
        state.apply(Action::ApplyTheme);
        assert!(state.ui.theme_editor.custom_hex_error.is_some());
        let (invalid_out, _) = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&invalid_out, "Color is invalid").is_some());

        state.apply(Action::SetCustomThemeHex("#1F2227".into()));
        state.apply(Action::ApplyTheme);
        assert!(state.ui.theme_editor.custom_hex_error.is_some());

        state.apply(Action::SetCustomThemeHex("#4CE0B3".into()));
        let (valid_out, _) = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&valid_out, "Contrast check passed").is_some());
        click_text(&mut state, &ctx, [1200.0, 800.0], "Apply custom color");
        assert_eq!(state.preferences.theme, ThemeId::Custom);
        assert_eq!(state.preferences.custom_accent_hex, "#4CE0B3");
        assert!(state.ui.theme_editor.saved_notice);
        let style = ctx.global_style();
        assert_eq!(
            style.visuals.hyperlink_color,
            Color32::from_rgb(0x4C, 0xE0, 0xB3)
        );
    }

    #[test]
    fn accessibility_toggles_update_egui_context_style_and_visuals_live() {
        let ctx = egui::Context::default();
        let mut state = AppState::from_frame_key("accessibility").unwrap();

        let (initial_out, _) = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&initial_out, "100%").is_some());
        let base_body = ctx
            .global_style()
            .text_styles
            .get(&egui::TextStyle::Body)
            .unwrap()
            .size;
        let base_stroke = ctx.global_style().visuals.widgets.inactive.bg_stroke.width;
        assert!(ctx.global_style().animation_time > 0.0);

        click_text(&mut state, &ctx, [1200.0, 800.0], "Larger text");
        assert!(state.preferences.larger_text);
        let _ = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        let scaled_body = ctx
            .global_style()
            .text_styles
            .get(&egui::TextStyle::Body)
            .unwrap()
            .size;
        assert!(scaled_body > base_body);

        click_text(&mut state, &ctx, [1200.0, 800.0], "Always on");
        assert!(state.preferences.high_contrast);
        let _ = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        let hc_stroke = ctx.global_style().visuals.widgets.inactive.bg_stroke.width;
        assert!(hc_stroke > base_stroke);
        assert_eq!(
            ctx.global_style().visuals.widgets.inactive.bg_stroke.color,
            Color32::from_rgb(0xF3, 0xF5, 0xF7)
        );

        click_text(&mut state, &ctx, [1200.0, 800.0], "Always reduce");
        assert!(state.preferences.reduced_motion);
        let _ = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        assert_eq!(ctx.global_style().animation_time, 0.0);
    }

    #[test]
    fn tray_requires_explicit_consent_and_quit_and_disconnect_shows_pending_state() {
        let ctx = egui::Context::default();
        let mut state = AppState::from_frame_key("tray").unwrap();

        click_text(
            &mut state,
            &ctx,
            [1200.0, 800.0],
            "Keep a paid route active in the tray",
        );
        assert!(!state.preferences.keep_paid_route_in_tray);
        assert!(state.ui.tray_consent_pending);

        let (consent_out, _) = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&consent_out, "Allow for paid routes").is_some());

        click_text(&mut state, &ctx, [1200.0, 800.0], "Cancel");
        assert!(!state.ui.tray_consent_pending);
        assert!(!state.preferences.keep_paid_route_in_tray);

        click_text(
            &mut state,
            &ctx,
            [1200.0, 800.0],
            "Keep a paid route active in the tray",
        );
        click_text(&mut state, &ctx, [1200.0, 800.0], "Allow for paid routes");
        assert!(!state.ui.tray_consent_pending);
        assert!(state.preferences.keep_paid_route_in_tray);

        // Active routing session triggers pending disconnect until service confirms stop.
        state.routing.phase = RoutingPhase::Connected;
        click_text(&mut state, &ctx, [1200.0, 800.0], "Quit and disconnect");
        assert!(state.ui.quit_disconnect_pending);
        assert_eq!(state.routing.phase, RoutingPhase::Stopping);
        let (pending_out, _) = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&pending_out, "Disconnecting active route before quitting").is_some());
    }

    #[test]
    fn diagnostics_preview_and_save_outcomes_render_distinctly() {
        let ctx = egui::Context::default();
        let mut state = AppState::from_frame_key("diagnostics").unwrap();
        state.ui.diagnostics.preview_text =
            "correlation_id=flg-diag-8421\nservice_epoch=1\ntoken=[REDACTED]".into();

        let (preview_out, _) = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&preview_out, "flg-diag-8421").is_some());
        assert!(text_center(&preview_out, "token=[REDACTED]").is_some());
        assert!(text_center(&preview_out, "Personal identifiers excluded").is_some());

        // Canceled Save As
        state.apply(Action::DiagnosticsExported(
            DiagnosticsExportOutcome::Canceled,
        ));
        let (canceled_out, _) = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&canceled_out, "Save canceled").is_some());

        // Write failed Save As
        state.apply(Action::DiagnosticsExported(
            DiagnosticsExportOutcome::WriteFailed {
                reason: "Disk is write-protected.".into(),
            },
        ));
        let (failed_out, _) = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&failed_out, "Diagnostics export failed").is_some());
        assert!(text_center(&failed_out, "Disk is write-protected.").is_some());

        // Saved
        state.apply(Action::DiagnosticsExported(
            DiagnosticsExportOutcome::Saved {
                path_display: "Documents\\flagg-diag.json".into(),
            },
        ));
        let (saved_out, _) = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&saved_out, "Diagnostics saved").is_some());
        assert!(text_center(&saved_out, "flagg-diag.json").is_some());
    }

    #[test]
    fn update_and_repair_flows_stay_distinct_and_block_update_mid_session() {
        let ctx = egui::Context::default();
        let mut state = AppState::from_frame_key("update").unwrap();

        // Repair flow
        click_text(&mut state, &ctx, [1200.0, 800.0], "Repair service");
        assert_eq!(state.ui.update.repair_phase, RepairPhase::Running);
        assert_eq!(state.ui.update.phase, UpdatePhase::Idle);
        let (repairing_out, _) = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&repairing_out, "Repair Windows service").is_some());

        state.apply(Action::RepairFinished(Ok(())));
        let (ready_out, _) = render_screen(&state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&ready_out, "Routing service ready").is_some());

        // Update flow while idle
        let mut upd_state = AppState::from_frame_key("update").unwrap();
        click_text(&mut upd_state, &ctx, [1200.0, 800.0], "Review update");
        assert_eq!(upd_state.ui.update.phase, UpdatePhase::ConfirmInstall);
        click_text(&mut upd_state, &ctx, [1200.0, 800.0], "Continue update");
        assert_eq!(
            upd_state.ui.update.phase,
            UpdatePhase::Installing { step: 1 }
        );
        let (installing_out, _) = render_screen(&upd_state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&installing_out, "Installing Flagg update").is_some());

        // Update blocked during active routing session
        let mut active_state = AppState::from_frame_key("update").unwrap();
        active_state.routing.phase = RoutingPhase::Connected;
        click_text(&mut active_state, &ctx, [1200.0, 800.0], "Review update");
        assert_eq!(
            active_state.ui.update.phase,
            UpdatePhase::BlockedActiveSession
        );
        let (blocked_out, _) = render_screen(&active_state, &ctx, [1200.0, 800.0], vec![]);
        assert!(
            text_center(
                &blocked_out,
                "End your active routing session before updating"
            )
            .is_some()
        );
    }

    #[test]
    fn support_status_and_diagnostics_opt_in_gate_work_cleanly() {
        let ctx = egui::Context::default();

        // Support hub emits Flagg support URL and navigates to Connection status
        let support_state = AppState::from_frame_key("support").unwrap();
        let (support_out, _) = render_screen(&support_state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&support_out, WEBSITE_SUPPORT_URL).is_some());
        assert!(text_center(&support_out, &support_state.ui.diagnostics.correlation_id).is_some());
        let support_actions =
            click_text_collect(&support_state, &ctx, [1200.0, 800.0], "Open Flagg support");
        assert!(support_actions.iter().any(|a| matches!(
            a,
            Action::OpenWebsiteUrl { url, for_passes: false } if url == WEBSITE_SUPPORT_URL
        )));

        // Connection status shows relays and dispatches Refresh status
        let status_state = AppState::from_frame_key("serviceStatus").unwrap();
        let (status_out, _) = render_screen(&status_state, &ctx, [1200.0, 800.0], vec![]);
        assert!(text_center(&status_out, "India · Bengaluru").is_some());
        let refresh_actions =
            click_text_collect(&status_state, &ctx, [1200.0, 800.0], "Refresh status");
        assert!(refresh_actions.contains(&Action::RefreshServiceStatus));

        // Diagnostics export is gated by opt-in confirmation
        let mut diag_state = AppState::from_frame_key("diagnostics").unwrap();
        diag_state.ui.diagnostics.opt_in_confirmed = false;
        let blocked_export =
            click_text_collect(&diag_state, &ctx, [1200.0, 800.0], "Export diagnostics");
        assert!(blocked_export.is_empty());

        diag_state.ui.diagnostics.opt_in_confirmed = true;
        let allowed_export =
            click_text_collect(&diag_state, &ctx, [1200.0, 800.0], "Export diagnostics");
        assert!(allowed_export.contains(&Action::ExportDiagnostics));

        // Idle Quit and disconnect emits ExitProcess side effect via reducer
        let mut tray_idle = AppState::from_frame_key("tray").unwrap();
        let quit_actions =
            click_text_collect(&tray_idle, &ctx, [1200.0, 800.0], "Quit and disconnect");
        assert!(quit_actions.contains(&Action::ConfirmQuitAndDisconnect));
        let effects = tray_idle.apply(Action::ConfirmQuitAndDisconnect);
        assert!(effects.contains(&crate::state::SideEffect::ExitProcess));
    }
}
