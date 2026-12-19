use eframe::egui::{
    self, Color32, CornerRadius, Mesh, Pos2, Rect, RichText, Role, Shape, Stroke, StrokeKind,
    TextureHandle, Vec2, WidgetInfo,
};

use crate::{
    catalog::{ArtStore, ArtVariant},
    state::{
        Action, ErrorCode, Preferences, RouteComparisonSnapshot, ThemeId, contrast_ratio,
        relative_luminance, validate_custom_accent_hex,
    },
};

const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");

pub const SP_XS: f32 = 8.0;
pub const SP_SM: f32 = 12.0;
pub const SP_MD: f32 = 20.0;
pub const SP_LG: f32 = 24.0;

/// Shared motion timings. Keep every transition short and interruptible.
pub const MOTION_FAST: f32 = 0.16;
pub const MOTION_MEDIUM: f32 = 0.24;

fn semibold_family() -> egui::FontFamily {
    egui::FontFamily::Name("Inter SemiBold".into())
}

pub trait TextWeight {
    fn semibold(self) -> Self;
}

impl TextWeight for RichText {
    fn semibold(self) -> Self {
        self.family(semibold_family()).strong()
    }
}

pub fn install_fonts(context: &egui::Context) {
    let mut defs = egui::FontDefinitions::default();
    defs.font_data.insert(
        "Inter Regular".into(),
        egui::FontData::from_static(INTER_REGULAR).into(),
    );
    defs.font_data.insert(
        "Inter SemiBold".into(),
        egui::FontData::from_static(INTER_SEMIBOLD).into(),
    );
    let regular = defs
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default();
    let mut semibold = regular.clone();
    regular.insert(0, "Inter Regular".into());
    semibold.insert(0, "Inter SemiBold".into());
    defs.families.insert(semibold_family(), semibold);
    context.set_fonts(defs);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeTone {
    Info,
    Success,
    Warning,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    Pending,
    Active,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconKind {
    Minimize,
    Maximize,
    Close,
    Arrow,
    Back,
    Shield,
    Info,
    Refresh,
    Home,
    Games,
    Activity,
    Account,
    Monitor,
    Search,
    Chevron,
    Check,
    Globe,
    Down,
    Signal,
    Bolt,
    Card,
    Clock,
    Star,
}

#[derive(Clone, Debug)]
pub struct ThemeTokens {
    pub window_bg: Color32,
    pub sidebar_bg: Color32,
    pub canvas_bg: Color32,
    pub surface: Color32,
    pub inner_surface: Color32,
    pub raised: Color32,
    pub border: Color32,
    pub control_border: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub accent_ink: Color32,
    pub soft_accent_bg: Color32,
    pub soft_accent_border: Color32,
    pub preview_bg: Color32,
    pub green: Color32,
    pub green_bg: Color32,
    pub amber: Color32,
    pub amber_bg: Color32,
    pub blue: Color32,
    pub blue_bg: Color32,
    pub danger: Color32,
    pub danger_bg: Color32,
    pub text_scale: f32,
    pub high_contrast: bool,
    pub animations_enabled: bool,
}

impl ThemeTokens {
    pub fn from_preferences(preferences: &Preferences, minimized: bool) -> Self {
        Self::for_theme(
            preferences.theme,
            &preferences.custom_accent_hex,
            preferences.larger_text,
            preferences.high_contrast,
            preferences.reduced_motion,
            minimized,
        )
    }

    pub fn for_theme(
        theme_id: ThemeId,
        custom_hex: &str,
        larger_text: bool,
        high_contrast: bool,
        reduced_motion: bool,
        minimized: bool,
    ) -> Self {
        let (accent, accent_ink, soft_accent_bg, soft_accent_border, preview_bg) = match theme_id {
            ThemeId::NightShift => (
                Color32::from_rgb(0xDE, 0xFC, 0x6C),
                Color32::from_rgb(0x1D, 0x25, 0x11),
                Color32::from_rgb(0x25, 0x2D, 0x1F),
                Color32::from_rgb(0x72, 0x90, 0x4E),
                Color32::from_rgb(0x15, 0x18, 0x1C),
            ),
            ThemeId::Midnight => (
                Color32::from_rgb(0xA0, 0xBD, 0xEB),
                Color32::from_rgb(0x17, 0x19, 0x1C),
                Color32::from_rgb(0x15, 0x1A, 0x29),
                Color32::from_rgb(0x5A, 0x74, 0x9E),
                Color32::from_rgb(0x15, 0x1A, 0x29),
            ),
            ThemeId::Ember => (
                Color32::from_rgb(0xF7, 0xA5, 0x78),
                Color32::from_rgb(0x17, 0x19, 0x1C),
                Color32::from_rgb(0x28, 0x20, 0x1D),
                Color32::from_rgb(0x9E, 0x63, 0x45),
                Color32::from_rgb(0x28, 0x20, 0x1D),
            ),
            ThemeId::Arcade => (
                Color32::from_rgb(0xE0, 0xAB, 0xFF),
                Color32::from_rgb(0x17, 0x19, 0x1C),
                Color32::from_rgb(0x22, 0x19, 0x31),
                Color32::from_rgb(0x87, 0x63, 0xA3),
                Color32::from_rgb(0x22, 0x19, 0x31),
            ),
            ThemeId::Custom => {
                let rgb = validate_custom_accent_hex(custom_hex).unwrap_or([0xDE, 0xFC, 0x6C]);
                let accent = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                let accent_lum = relative_luminance(rgb[0], rgb[1], rgb[2]);
                let dark_ink = Color32::from_rgb(0x17, 0x19, 0x1C);
                let light_ink = Color32::from_rgb(0xF3, 0xF5, 0xF7);
                let dark_c = contrast_ratio(accent_lum, relative_luminance(0x17, 0x19, 0x1C));
                let light_c = contrast_ratio(accent_lum, relative_luminance(0xF3, 0xF5, 0xF7));
                let ink = if dark_c >= light_c {
                    dark_ink
                } else {
                    light_ink
                };
                let soft_bg = Color32::from_rgb(
                    (rgb[0] as u16 / 6 + 18) as u8,
                    (rgb[1] as u16 / 6 + 20) as u8,
                    (rgb[2] as u16 / 6 + 24) as u8,
                );
                let soft_border = Color32::from_rgb(
                    (rgb[0] as u16 / 2 + 24) as u8,
                    (rgb[1] as u16 / 2 + 24) as u8,
                    (rgb[2] as u16 / 2 + 24) as u8,
                );
                (accent, ink, soft_bg, soft_border, soft_bg)
            }
        };

        let border = if high_contrast {
            Color32::from_rgb(0x9A, 0xA6, 0xB8)
        } else {
            Color32::from_rgb(0x2B, 0x32, 0x3D)
        };
        let control_border = if high_contrast {
            Color32::from_rgb(0xF3, 0xF5, 0xF7)
        } else {
            Color32::from_rgb(0x68, 0x73, 0x83)
        };

        Self {
            window_bg: Color32::from_rgb(0x10, 0x13, 0x18),
            sidebar_bg: Color32::from_rgb(0x11, 0x14, 0x19),
            canvas_bg: Color32::from_rgb(0x0E, 0x11, 0x15),
            surface: Color32::from_rgb(0x18, 0x1C, 0x22),
            inner_surface: Color32::from_rgb(0x12, 0x16, 0x1B),
            raised: Color32::from_rgb(0x24, 0x2A, 0x33),
            border,
            control_border,
            ink: Color32::from_rgb(0xF4, 0xF7, 0xFA),
            muted: if high_contrast {
                Color32::from_rgb(0xD4, 0xDA, 0xE4)
            } else {
                Color32::from_rgb(0xAD, 0xB7, 0xC4)
            },
            dim: Color32::from_rgb(0x7F, 0x8A, 0x99),
            accent,
            accent_ink,
            soft_accent_bg,
            soft_accent_border,
            preview_bg,
            green: Color32::from_rgb(0x83, 0xE5, 0xB5),
            green_bg: Color32::from_rgb(0x20, 0x32, 0x2A),
            amber: Color32::from_rgb(0xFA, 0xC8, 0x8B),
            amber_bg: Color32::from_rgb(0x33, 0x27, 0x1F),
            blue: Color32::from_rgb(0xA0, 0xBD, 0xEB),
            blue_bg: Color32::from_rgb(0x20, 0x2B, 0x3A),
            danger: Color32::from_rgb(0xF7, 0x8D, 0x8D),
            danger_bg: Color32::from_rgb(0x36, 0x20, 0x22),
            text_scale: if larger_text { 1.2 } else { 1.0 },
            high_contrast,
            animations_enabled: !reduced_motion && !minimized,
        }
    }

    pub fn font_size(&self, base: f32) -> f32 {
        base * self.text_scale
    }

    pub fn animate(&self, ctx: &egui::Context, id: egui::Id, active: bool) -> f32 {
        if !self.animations_enabled {
            return if active { 1.0 } else { 0.0 };
        }
        ctx.animate_bool_with_time_and_easing(
            id,
            active,
            MOTION_FAST,
            egui::emath::easing::cubic_out,
        )
    }

    /// Smoothly interpolate a bounded numeric value (progress bars, meters, charts).
    pub fn animate_progress(&self, ctx: &egui::Context, id: egui::Id, target: f32) -> f32 {
        let target = target.clamp(0.0, 1.0);
        if !self.animations_enabled {
            return target;
        }
        let value = ctx.animate_value_with_time(id, target, MOTION_MEDIUM);
        egui::emath::easing::cubic_out(value.clamp(0.0, 1.0))
    }

    pub fn tone_colors(&self, tone: NoticeTone) -> (Color32, Color32, IconKind) {
        match tone {
            NoticeTone::Info => (self.blue, self.blue_bg, IconKind::Info),
            NoticeTone::Success => (self.green, self.green_bg, IconKind::Check),
            NoticeTone::Warning => (self.amber, self.amber_bg, IconKind::Info),
            NoticeTone::Danger => (self.danger, self.danger_bg, IconKind::Close),
        }
    }
}

/// Applies the active Flagg theme, adaptive scaling, high-contrast outlines, and motion settings to `egui::Context`.
pub fn configure(
    context: &egui::Context,
    preferences: &Preferences,
    minimized: bool,
) -> ThemeTokens {
    let tokens = ThemeTokens::from_preferences(preferences, minimized);
    context.set_theme(egui::ThemePreference::Dark);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = tokens.canvas_bg;
    visuals.window_fill = tokens.surface;
    visuals.faint_bg_color = tokens.sidebar_bg;
    visuals.extreme_bg_color = tokens.inner_surface;
    visuals.override_text_color = Some(tokens.ink);
    visuals.hyperlink_color = tokens.accent;
    visuals.selection.bg_fill = tokens.soft_accent_bg;
    visuals.selection.stroke =
        Stroke::new(if tokens.high_contrast { 2.0 } else { 1.2 }, tokens.accent);
    let border_w = if tokens.high_contrast { 1.6 } else { 1.0 };
    visuals.widgets.noninteractive.bg_fill = tokens.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(border_w, tokens.border);
    visuals.widgets.inactive.bg_fill = tokens.raised;
    visuals.widgets.inactive.bg_stroke = Stroke::new(border_w, tokens.control_border);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x2C, 0x32, 0x3B);
    visuals.widgets.hovered.bg_stroke = Stroke::new(border_w, tokens.accent);
    visuals.widgets.active.bg_fill = tokens.soft_accent_bg;
    visuals.widgets.active.bg_stroke = Stroke::new(2.0, tokens.accent);
    let radius = CornerRadius::same(8);
    visuals.widgets.noninteractive.corner_radius = radius;
    visuals.widgets.inactive.corner_radius = radius;
    visuals.widgets.hovered.corner_radius = radius;
    visuals.widgets.active.corner_radius = radius;
    visuals.widgets.open.corner_radius = radius;
    visuals.window_stroke = Stroke::new(border_w, tokens.border);
    context.set_visuals(visuals);

    context.style_mut_of(egui::Theme::Dark, |style| {
        style.spacing.item_spacing = Vec2::new(SP_SM, SP_SM);
        style.spacing.interact_size.y = 36.0;
        style.animation_time = if tokens.animations_enabled {
            MOTION_FAST
        } else {
            0.0
        };
        for (text_style, size, family) in [
            (egui::TextStyle::Small, 11.5, egui::FontFamily::Proportional),
            (egui::TextStyle::Body, 13.5, egui::FontFamily::Proportional),
            (egui::TextStyle::Button, 13.5, semibold_family()),
            (egui::TextStyle::Heading, 19.0, semibold_family()),
        ] {
            style.text_styles.insert(
                text_style,
                egui::FontId::new(tokens.font_size(size), family),
            );
        }
    });

    tokens
}

/// Paints a crisp 24×24 SVG-derived icon from `docs/design/windows/components.json`.
pub fn paint_icon(painter: &egui::Painter, rect: Rect, icon: IconKind, color: Color32, width: f32) {
    let pt = |x: f32, y: f32| -> Pos2 {
        Pos2::new(
            rect.left() + (x / 24.0) * rect.width(),
            rect.top() + (y / 24.0) * rect.height(),
        )
    };
    let stroke = Stroke::new(width.max(1.2), color);
    // Draw consecutive segments directly: icons are painted every frame, so
    // avoiding a temporary Vec per polyline removes steady per-frame allocations.
    let poly = |pts: &[(f32, f32)]| {
        let mut previous = None;
        for &(x, y) in pts {
            let point = pt(x, y);
            if let Some(last) = previous {
                painter.line_segment([last, point], stroke);
            }
            previous = Some(point);
        }
    };

    match icon {
        IconKind::Minimize => {
            painter.line_segment([pt(6.0, 12.0), pt(18.0, 12.0)], stroke);
        }
        IconKind::Maximize => {
            let r = Rect::from_min_max(pt(5.0, 5.0), pt(19.0, 19.0));
            painter.rect_stroke(r, 1.0, stroke, StrokeKind::Middle);
        }
        IconKind::Close => {
            painter.line_segment([pt(6.0, 6.0), pt(18.0, 18.0)], stroke);
            painter.line_segment([pt(18.0, 6.0), pt(6.0, 18.0)], stroke);
        }
        IconKind::Arrow => {
            painter.line_segment([pt(4.0, 12.0), pt(19.0, 12.0)], stroke);
            poly(&[(13.0, 6.0), (19.0, 12.0), (13.0, 18.0)]);
        }
        IconKind::Back => {
            painter.line_segment([pt(20.0, 12.0), pt(5.0, 12.0)], stroke);
            poly(&[(11.0, 6.0), (5.0, 12.0), (11.0, 18.0)]);
        }
        IconKind::Shield => {
            poly(&[
                (12.0, 2.0),
                (21.0, 6.0),
                (21.0, 12.0),
                (17.0, 19.0),
                (12.0, 22.0),
                (7.0, 19.0),
                (3.0, 12.0),
                (3.0, 6.0),
                (12.0, 2.0),
            ]);
            poly(&[(8.0, 12.0), (11.0, 15.0), (16.0, 9.0)]);
        }
        IconKind::Info => {
            painter.circle_stroke(pt(12.0, 12.0), rect.width() * (10.0 / 24.0), stroke);
            painter.line_segment([pt(12.0, 10.5), pt(12.0, 17.0)], stroke);
            painter.circle_filled(pt(12.0, 7.5), (rect.width() * 0.06).max(1.0), color);
        }
        IconKind::Refresh => {
            let r = rect.width() * (8.0 / 24.0);
            let center = pt(12.0, 12.0);
            let mut arc = Vec::with_capacity(18);
            for i in 0..=16 {
                let a = (i as f32 / 16.0) * std::f32::consts::TAU * 0.78;
                arc.push(Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r));
            }
            painter.add(Shape::line(arc, stroke));
            poly(&[(20.0, 7.0), (20.0, 12.0), (15.0, 12.0)]);
        }
        IconKind::Home => {
            poly(&[
                (3.0, 10.0),
                (12.0, 3.0),
                (21.0, 10.0),
                (21.0, 20.0),
                (15.0, 20.0),
                (15.0, 14.0),
                (9.0, 14.0),
                (9.0, 20.0),
                (3.0, 20.0),
                (3.0, 10.0),
            ]);
        }
        IconKind::Games => {
            for (x, y) in [(3.0, 3.0), (14.0, 3.0), (3.0, 14.0), (14.0, 14.0)] {
                let r = Rect::from_min_max(pt(x, y), pt(x + 7.0, y + 7.0));
                painter.rect_stroke(r, 1.5, stroke, StrokeKind::Middle);
            }
        }
        IconKind::Activity => {
            poly(&[
                (2.0, 12.0),
                (7.0, 12.0),
                (10.0, 5.0),
                (14.0, 19.0),
                (17.0, 12.0),
                (22.0, 12.0),
            ]);
        }
        IconKind::Account => {
            painter.circle_stroke(pt(12.0, 7.5), rect.width() * (4.0 / 24.0), stroke);
            poly(&[
                (4.0, 21.0),
                (6.0, 16.0),
                (12.0, 14.5),
                (18.0, 16.0),
                (20.0, 21.0),
            ]);
        }
        IconKind::Monitor => {
            let r = Rect::from_min_max(pt(3.0, 4.0), pt(21.0, 16.0));
            painter.rect_stroke(r, 1.5, stroke, StrokeKind::Middle);
            painter.line_segment([pt(12.0, 16.0), pt(12.0, 21.0)], stroke);
            painter.line_segment([pt(8.0, 21.0), pt(16.0, 21.0)], stroke);
        }
        IconKind::Search => {
            painter.circle_stroke(pt(10.0, 10.0), rect.width() * (6.0 / 24.0), stroke);
            painter.line_segment([pt(14.5, 14.5), pt(20.0, 20.0)], stroke);
        }
        IconKind::Chevron => {
            poly(&[(9.0, 5.0), (16.0, 12.0), (9.0, 19.0)]);
        }
        IconKind::Check => {
            poly(&[(4.0, 12.0), (9.0, 17.0), (20.0, 6.0)]);
        }
        IconKind::Globe => {
            painter.circle_stroke(pt(12.0, 12.0), rect.width() * (10.0 / 24.0), stroke);
            painter.line_segment([pt(2.0, 12.0), pt(22.0, 12.0)], stroke);
            poly(&[
                (12.0, 2.0),
                (16.0, 12.0),
                (12.0, 22.0),
                (8.0, 12.0),
                (12.0, 2.0),
            ]);
        }
        IconKind::Down => {
            poly(&[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)]);
        }
        IconKind::Signal => {
            for (x, top) in [(4.0, 17.0), (9.0, 14.0), (14.0, 10.0), (19.0, 5.0)] {
                painter.line_segment([pt(x, 20.0), pt(x, top)], stroke);
            }
        }
        IconKind::Bolt => {
            poly(&[
                (13.0, 2.0),
                (4.0, 14.0),
                (11.0, 14.0),
                (10.0, 22.0),
                (20.0, 10.0),
                (13.0, 10.0),
                (13.0, 2.0),
            ]);
        }
        IconKind::Card => {
            let r = Rect::from_min_max(pt(3.0, 6.0), pt(21.0, 18.0));
            painter.rect_stroke(r, 1.5, stroke, StrokeKind::Middle);
            painter.line_segment([pt(3.0, 10.0), pt(21.0, 10.0)], stroke);
            painter.line_segment([pt(6.0, 15.0), pt(10.0, 15.0)], stroke);
        }
        IconKind::Clock => {
            painter.circle_stroke(pt(12.0, 12.0), rect.width() * (10.0 / 24.0), stroke);
            poly(&[(12.0, 6.0), (12.0, 12.0), (16.0, 14.0)]);
        }
        IconKind::Star => {
            poly(&[
                (12.0, 2.5),
                (14.8, 8.8),
                (21.6, 9.5),
                (16.5, 14.0),
                (18.0, 20.7),
                (12.0, 17.2),
                (6.0, 20.7),
                (7.5, 14.0),
                (2.4, 9.5),
                (9.2, 8.8),
                (12.0, 2.5),
            ]);
        }
    }
}

pub fn paint_flagg_mark(
    ui: &mut egui::Ui,
    mark: Option<&TextureHandle>,
    size: f32,
    theme: &ThemeTokens,
) {
    if let Some(tex) = mark {
        ui.add(egui::Image::new((tex.id(), Vec2::splat(size))).corner_radius(6));
    } else {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, 6.0, theme.soft_accent_bg);
        painter.rect_stroke(
            rect,
            6.0,
            Stroke::new(1.0, theme.accent),
            StrokeKind::Middle,
        );
        paint_icon(
            painter,
            rect.shrink(size * 0.2),
            IconKind::Bolt,
            theme.accent,
            2.0,
        );
    }
}

/// Paints a visible keyboard focus ring around any focused interactive `egui::Response`.
pub fn paint_focus_ring(
    ui: &egui::Ui,
    theme: &ThemeTokens,
    response: &egui::Response,
    radius: f32,
) {
    if response.has_focus() {
        let stroke = Stroke::new(if theme.high_contrast { 2.5 } else { 2.0 }, theme.accent);
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            radius + 2.0,
            stroke,
            StrokeKind::Outside,
        );
    }
}

pub fn page_heading(ui: &mut egui::Ui, theme: &ThemeTokens, title: &str, subtitle: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let (marker, _) =
            ui.allocate_exact_size(Vec2::new(4.0, theme.font_size(22.0)), egui::Sense::hover());
        ui.painter().rect_filled(marker, 2.0, theme.accent);
        ui.label(
            RichText::new(title)
                .size(theme.font_size(28.0))
                .semibold()
                .color(theme.ink),
        );
    });
    if !subtitle.is_empty() {
        ui.label(
            RichText::new(subtitle)
                .size(theme.font_size(13.0))
                .color(theme.muted),
        );
    }
    ui.add_space(SP_SM);
}

/// Draws a small rounded icon tile used in card headers and empty states.
pub fn icon_badge(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    icon: IconKind,
    tone: NoticeTone,
    size: f32,
) -> Rect {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    let (fg, bg, _) = theme.tone_colors(tone);
    ui.painter().rect_filled(rect, size * 0.28, bg);
    ui.painter().rect_stroke(
        rect,
        size * 0.28,
        Stroke::new(1.0, fg.linear_multiply(0.28)),
        StrokeKind::Inside,
    );
    paint_icon(ui.painter(), rect.shrink(size * 0.24), icon, fg, 1.7);
    rect
}

/// Standard card header with icon tile, title, and optional caption.
pub fn card_heading(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    icon: IconKind,
    tone: NoticeTone,
    title: &str,
    caption: Option<&str>,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        icon_badge(ui, theme, icon, tone, 28.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(
                RichText::new(title)
                    .size(theme.font_size(16.0))
                    .semibold()
                    .color(theme.ink),
            );
            if let Some(caption) = caption {
                ui.add(
                    egui::Label::new(
                        RichText::new(caption)
                            .size(theme.font_size(11.5))
                            .color(theme.muted),
                    )
                    .wrap(),
                );
            }
        });
    });
}

// Reserve both column bounds before laying out content so a wider card can’t
// push the neighboring panel past the edge of the window.
pub fn panel_columns<T>(
    ui: &mut egui::Ui,
    state: &mut T,
    min_width: f32,
    left_fraction: f32,
    left: impl FnOnce(&mut egui::Ui, &mut T),
    right: impl FnOnce(&mut egui::Ui, &mut T),
) {
    let available = ui.available_rect_before_wrap();
    if available.width() < min_width {
        left(ui, state);
        ui.add_space(SP_SM);
        right(ui, state);
        return;
    }

    let split = available.left() + ((available.width() - SP_MD) * left_fraction).floor();
    let mut left_column = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                available.min,
                Pos2::new(split, available.bottom()),
            ))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    let mut right_column = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                Pos2::new(split + SP_MD, available.top()),
                available.max,
            ))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    left(&mut left_column, state);
    right(&mut right_column, state);
    let bottom = left_column
        .min_rect()
        .bottom()
        .max(right_column.min_rect().bottom());
    ui.advance_cursor_after_rect(Rect::from_min_max(
        available.min,
        Pos2::new(available.right(), bottom),
    ));
}

pub fn card_shadow(theme: &ThemeTokens) -> egui::epaint::Shadow {
    if theme.high_contrast {
        egui::epaint::Shadow::NONE
    } else {
        egui::epaint::Shadow {
            offset: [0, 6],
            blur: 18,
            spread: 0,
            color: Color32::from_black_alpha(64),
        }
    }
}

pub fn section_card(ui: &mut egui::Ui, theme: &ThemeTokens, contents: impl FnOnce(&mut egui::Ui)) {
    let width = ui.available_width();
    let border_w = if theme.high_contrast { 1.5 } else { 1.0 };
    egui::Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(border_w, theme.border))
        .corner_radius(14)
        .inner_margin(16)
        .shadow(card_shadow(theme))
        .show(ui, |ui| {
            ui.set_min_width((width - 34.0).max(160.0));
            contents(ui);
        });
}

pub fn inner_card(ui: &mut egui::Ui, theme: &ThemeTokens, contents: impl FnOnce(&mut egui::Ui)) {
    let border_w = if theme.high_contrast { 1.5 } else { 1.0 };
    egui::Frame::new()
        .fill(theme.inner_surface)
        .stroke(Stroke::new(border_w, theme.border))
        .corner_radius(10)
        .inner_margin(12)
        .show(ui, contents);
}

pub fn status_pill(ui: &mut egui::Ui, theme: &ThemeTokens, tone: NoticeTone, label: &str) {
    paint_status_pill(ui, theme, tone, label, egui::TextWrapMode::Truncate);
}

pub fn wrapped_status_pill(ui: &mut egui::Ui, theme: &ThemeTokens, tone: NoticeTone, label: &str) {
    paint_status_pill(ui, theme, tone, label, egui::TextWrapMode::Wrap);
}

fn paint_status_pill(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    tone: NoticeTone,
    label: &str,
    wrap_mode: egui::TextWrapMode,
) {
    let (fg, bg, _) = theme.tone_colors(tone);
    let padding = 8.0;
    let dot_size = 6.0;
    let text_offset = padding + dot_size + 5.0;
    let text = egui::WidgetText::from(
        RichText::new(label)
            .size(theme.font_size(11.5))
            .semibold()
            .color(fg),
    );
    let galley = text.into_galley(
        ui,
        Some(wrap_mode),
        (ui.available_width() - text_offset - padding).max(0.0),
        egui::TextStyle::Small,
    );
    let size = Vec2::new(
        galley.size().x + text_offset + padding,
        galley.size().y + 8.0,
    );
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, label));
    ui.painter().rect_filled(rect, 13.0, bg);
    ui.painter().rect_stroke(
        rect,
        13.0,
        Stroke::new(1.0, fg.linear_multiply(0.30)),
        StrokeKind::Inside,
    );
    ui.painter().circle_filled(
        Pos2::new(rect.left() + padding + dot_size / 2.0, rect.center().y),
        dot_size / 2.0,
        fg,
    );
    let text_pos = Pos2::new(rect.left() + text_offset, rect.top() + 4.0);
    if galley.elided {
        response.on_hover_text(label);
    }
    ui.painter().galley(text_pos, galley, fg);
}

pub fn notice_banner(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    tone: NoticeTone,
    title: &str,
    body: &str,
) {
    let (fg, bg, icon) = theme.tone_colors(tone);
    let width = ui.available_width();
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(
            if theme.high_contrast { 1.5 } else { 1.0 },
            fg.linear_multiply(0.45),
        ))
        .corner_radius(8)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_min_width((width - 26.0).max(140.0));
            ui.horizontal_top(|ui| {
                let (icon_rect, _) =
                    ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                paint_icon(ui.painter(), icon_rect, icon, fg, 1.7);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(title)
                            .size(theme.font_size(14.0))
                            .semibold()
                            .color(theme.ink),
                    );
                    if !body.is_empty() {
                        ui.label(
                            RichText::new(body)
                                .size(theme.font_size(12.5))
                                .color(theme.muted),
                        );
                    }
                });
            });
        });
}

pub fn primary_button(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    label: &str,
    icon: Option<IconKind>,
) -> egui::Response {
    action_button(ui, theme, label, icon, true, true)
}

pub fn secondary_button(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    label: &str,
    icon: Option<IconKind>,
) -> egui::Response {
    action_button(ui, theme, label, icon, false, true)
}

pub fn primary_button_enabled(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    label: &str,
    icon: Option<IconKind>,
    enabled: bool,
) -> egui::Response {
    action_button(ui, theme, label, icon, true, enabled)
}

fn action_button(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    label: &str,
    icon: Option<IconKind>,
    primary: bool,
    enabled: bool,
) -> egui::Response {
    let (fill, fg, stroke) = if primary {
        (
            theme.accent,
            theme.accent_ink,
            Stroke::new(if theme.high_contrast { 2.0 } else { 0.0 }, theme.ink),
        )
    } else {
        (
            theme.raised,
            theme.ink,
            Stroke::new(
                if theme.high_contrast { 1.6 } else { 1.0 },
                theme.control_border,
            ),
        )
    };
    let text = RichText::new(label)
        .size(theme.font_size(13.0))
        .semibold()
        .color(fg);
    let button = if let Some(icon) = icon {
        let icon_atom = egui::Atom::paint(Vec2::splat(theme.font_size(15.0)), move |ui, args| {
            paint_icon(ui.painter(), args.rect, icon, fg, 1.6)
        });
        if icon == IconKind::Back {
            egui::Button::new((icon_atom, text))
        } else {
            egui::Button::new((text, icon_atom))
        }
    } else {
        egui::Button::new(text)
    }
    .gap(6.0)
    .fill(Color32::TRANSPARENT)
    .stroke(Stroke::NONE)
    .min_size(Vec2::new(0.0, ui.spacing().interact_size.y.max(38.0)));

    let resp = ui
        .scope(|ui| {
            if !enabled {
                ui.disable();
            }
            let background = ui.painter().add(Shape::Noop);
            let resp = ui.add(button);
            let hover = theme.animate(ui.ctx(), resp.id.with("hover"), resp.hovered());
            let press = theme.animate(
                ui.ctx(),
                resp.id.with("press"),
                resp.is_pointer_button_down_on(),
            );
            let hover_fill = if primary {
                fill.lerp_to_gamma(Color32::WHITE, 0.2)
            } else {
                fill.lerp_to_gamma(theme.ink, 0.12)
            };
            let pressed_fill = fill.lerp_to_gamma(theme.canvas_bg, 0.18);
            let fill = fill
                .lerp_to_gamma(hover_fill, hover)
                .lerp_to_gamma(pressed_fill, press);
            ui.painter()
                .set(background, Shape::rect_filled(resp.rect, 8.0, fill));
            if stroke != Stroke::NONE {
                ui.painter()
                    .rect_stroke(resp.rect, 8.0, stroke, StrokeKind::Inside);
            }
            // A soft animated rim gives hover feedback without shifting layout.
            if hover > 0.01 {
                let rim = if primary {
                    Color32::from_rgba_unmultiplied(255, 255, 255, (hover * 70.0).round() as u8)
                } else {
                    Color32::from_rgba_unmultiplied(
                        theme.accent.r(),
                        theme.accent.g(),
                        theme.accent.b(),
                        (hover * 200.0).round() as u8,
                    )
                };
                ui.painter().rect_stroke(
                    resp.rect.expand(1.0),
                    9.0,
                    Stroke::new(1.0, rim),
                    StrokeKind::Outside,
                );
            }
            resp
        })
        .inner;
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    paint_focus_ring(ui, theme, &resp, 8.0);
    resp
}

pub fn ghost_link(ui: &mut egui::Ui, theme: &ThemeTokens, label: &str) -> egui::Response {
    let resp = ui.add(
        egui::Button::new(
            RichText::new(format!("{label} ›"))
                .size(theme.font_size(13.0))
                .semibold()
                .color(theme.accent),
        )
        .frame(false)
        .min_size(Vec2::new(0.0, 28.0)),
    );
    resp.widget_info(|| WidgetInfo::labeled(Role::Link, true, label));
    paint_focus_ring(ui, theme, &resp, 6.0);
    resp
}

/// W02 `GameCover`: renders authentic cover/hero artwork or neutral Flagg fallback when unavailable.
#[allow(clippy::too_many_arguments)]
pub fn game_cover(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    art: &ArtStore,
    game_id: &str,
    game_name: &str,
    size: Vec2,
    radius: u8,
    variant: ArtVariant,
) -> Rect {
    let texture = art.get(game_id, variant);
    if let Some(tex) = texture {
        let tex_size = tex.size_vec2();
        let ratio = (size.x / tex_size.x.max(1.0)) / (size.y / tex_size.y.max(1.0));
        let uv_size = Vec2::new(ratio.min(1.0), ratio.recip().min(1.0));
        let uv = Rect::from_center_size(Pos2::new(0.5, 0.45_f32.max(uv_size.y / 2.0)), uv_size);
        let resp = ui.add(
            egui::Image::new((tex.id(), size))
                .uv(uv)
                .corner_radius(CornerRadius::same(radius)),
        );
        resp.rect
    } else {
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, radius as f32, theme.sidebar_bg);
        painter.rect_stroke(
            rect,
            radius as f32,
            Stroke::new(1.0, theme.border),
            StrokeKind::Inside,
        );
        let initials: String = game_name
            .split_whitespace()
            .filter_map(|w| w.chars().next())
            .take(2)
            .collect();
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            if initials.is_empty() { "FL" } else { &initials },
            egui::FontId::proportional(theme.font_size(18.0)),
            theme.muted,
        );
        rect
    }
}

/// Paints a dark left-to-right gradient scrim over hero game artwork so text meets legibility requirements.
pub fn paint_hero_scrim(painter: &egui::Painter, rect: Rect) {
    let mut mesh = Mesh::default();
    let stops = [(0.0_f32, 245_u8), (0.36, 224), (0.70, 80), (1.0, 28)];
    for (i, (t, alpha)) in stops.iter().enumerate() {
        let x = rect.left() + rect.width() * *t;
        let c = Color32::from_rgba_unmultiplied(16, 20, 26, *alpha);
        mesh.colored_vertex(Pos2::new(x, rect.top()), c);
        mesh.colored_vertex(Pos2::new(x, rect.bottom()), c);
        if i > 0 {
            let base = (i as u32 - 1) * 2;
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base + 1, base + 3, base + 2);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// W02 `RouteComparison`: renders paired probe metrics with units, source, sample count, and recommendation rationale.
pub fn route_comparison_card(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    cmp: &RouteComparisonSnapshot,
) {
    section_card(ui, theme, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Paired route comparison")
                    .size(theme.font_size(17.0))
                    .semibold()
                    .color(theme.ink),
            );
            if cmp.is_sample_data {
                status_pill(ui, theme, NoticeTone::Info, "Sample data");
            }
        });
        ui.label(
            RichText::new(format!(
                "{} game server · Comparable-target probes (not in-game ping) · {}",
                crate::state::game_region_label(&cmp.game_region),
                cmp.checked_at_label
            ))
            .size(theme.font_size(12.0))
            .color(theme.muted),
        );
        ui.add_space(SP_SM);

        let flagg_col = cmp
            .relay_label
            .as_deref()
            .map(|r| format!("Flagg via {r}"))
            .unwrap_or_else(|| "Flagg route".into());

        let column_gap = 12.0;
        let column_width = ((ui.available_width() - 2.0 * column_gap) / 3.0).floor();
        egui::Grid::new(("route_cmp_grid", cmp.attempt_id))
            .num_columns(3)
            .spacing([column_gap, 8.0])
            .min_col_width(column_width)
            .max_col_width(column_width)
            .show(ui, |ui| {
                ui.label(RichText::new("Metric").semibold().color(theme.muted));
                ui.label(RichText::new("Direct path").semibold().color(theme.muted));
                ui.label(RichText::new(flagg_col).semibold().color(theme.muted));
                ui.end_row();

                let fmt_ms = |v: Option<f32>| match v {
                    Some(ms) => format!("{ms:.0} ms"),
                    None => "Unavailable".into(),
                };
                let flagg_m = cmp.flagg.as_ref();

                comparison_row(
                    ui,
                    theme,
                    "Median probe RTT",
                    &fmt_ms(cmp.direct.median_ms),
                    &fmt_ms(flagg_m.and_then(|m| m.median_ms)),
                    !cmp.direct_won,
                );
                comparison_row(
                    ui,
                    theme,
                    "95th percentile RTT",
                    &fmt_ms(cmp.direct.p95_ms),
                    &fmt_ms(flagg_m.and_then(|m| m.p95_ms)),
                    !cmp.direct_won,
                );
                comparison_row(
                    ui,
                    theme,
                    "Jitter",
                    &fmt_ms(cmp.direct.jitter_ms),
                    &fmt_ms(flagg_m.and_then(|m| m.jitter_ms)),
                    !cmp.direct_won,
                );
                comparison_row(
                    ui,
                    theme,
                    "Probe loss",
                    &cmp.direct.loss_label(),
                    &flagg_m
                        .map(|m| m.loss_label())
                        .unwrap_or_else(|| "Unavailable".into()),
                    !cmp.direct_won,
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
        let detail = match (
            cmp.direct.median_ms,
            cmp.flagg.as_ref().and_then(|f| f.median_ms),
            cmp.paired_diff_ms,
        ) {
            (Some(d), Some(f), Some(diff)) => format!(
                "Policy {} · Direct {d:.0} ms − Flagg {f:.0} ms = {diff:+.0} ms",
                cmp.policy_revision
            ),
            _ => format!(
                "Policy {} · Incomplete comparable replies",
                cmp.policy_revision
            ),
        };
        notice_banner(ui, theme, tone, &cmp.recommendation_reason, &detail);
    });
}

fn comparison_row(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    metric: &str,
    direct_val: &str,
    flagg_val: &str,
    highlight_flagg: bool,
) {
    ui.label(RichText::new(metric).semibold().color(theme.ink));
    ui.label(RichText::new(direct_val).color(theme.ink));
    ui.label(
        RichText::new(flagg_val)
            .semibold()
            .color(if highlight_flagg {
                theme.accent
            } else {
                theme.ink
            }),
    );
    ui.end_row();
}

/// W02 `ProgressSteps`: step checklist honoring `reduced_motion` and `minimized`.
pub fn progress_steps(ui: &mut egui::Ui, theme: &ThemeTokens, steps: &[(&str, StepState)]) {
    for (idx, (label, state)) in steps.iter().enumerate() {
        ui.horizontal(|ui| match state {
            StepState::Done => {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                paint_icon(ui.painter(), r, IconKind::Check, theme.green, 1.8);
                ui.label(RichText::new(*label).semibold().color(theme.ink));
            }
            StepState::Active => {
                if theme.animations_enabled {
                    ui.spinner();
                } else {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 4.5, theme.accent);
                }
                ui.label(RichText::new(*label).semibold().color(theme.accent));
            }
            StepState::Pending => {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                ui.painter()
                    .circle_stroke(r.center(), 4.0, Stroke::new(1.2, theme.dim));
                ui.label(RichText::new(format!("{}. {}", idx + 1, label)).color(theme.muted));
            }
        });
    }
}

/// W02 `EmptyState`: aligned empty card with icon, heading, body, and optional actions.
#[allow(clippy::too_many_arguments)]
pub fn empty_state_card(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    icon: IconKind,
    title: &str,
    body: &str,
    primary_cta: Option<(&str, Action)>,
    secondary_cta: Option<(&str, Action)>,
    actions: &mut Vec<Action>,
) {
    section_card(ui, theme, |ui| {
        ui.horizontal_top(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(24.0), egui::Sense::hover());
            paint_icon(ui.painter(), r, icon, theme.muted, 1.8);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(title)
                        .size(theme.font_size(18.0))
                        .semibold()
                        .color(theme.ink),
                );
                ui.label(
                    RichText::new(body)
                        .size(theme.font_size(13.5))
                        .color(theme.muted),
                );
                if primary_cta.is_some() || secondary_cta.is_some() {
                    ui.add_space(SP_XS);
                    ui.horizontal_wrapped(|ui| {
                        if let Some((label, act)) = primary_cta
                            && primary_button(ui, theme, label, Some(IconKind::Arrow)).clicked()
                        {
                            actions.push(act);
                        }
                        if let Some((label, act)) = secondary_cta
                            && secondary_button(ui, theme, label, None).clicked()
                        {
                            actions.push(act);
                        }
                    });
                }
            });
        });
    });
}

/// W02 `RecoveryPanel`: structured error/recovery notice with actionable error code and recovery actions.
#[allow(clippy::too_many_arguments)]
pub fn recovery_panel(
    ui: &mut egui::Ui,
    theme: &ThemeTokens,
    code: Option<ErrorCode>,
    title: &str,
    body: &str,
    primary_cta: Option<(&str, Action)>,
    secondary_cta: Option<(&str, Action)>,
    actions: &mut Vec<Action>,
) {
    section_card(ui, theme, |ui| {
        if let Some(code) = code {
            status_pill(ui, theme, NoticeTone::Warning, code.as_str());
            ui.add_space(SP_XS);
        }
        notice_banner(ui, theme, NoticeTone::Warning, title, body);
        if primary_cta.is_some() || secondary_cta.is_some() {
            ui.add_space(SP_SM);
            ui.horizontal_wrapped(|ui| {
                if let Some((label, act)) = primary_cta
                    && primary_button(ui, theme, label, Some(IconKind::Refresh)).clicked()
                {
                    actions.push(act);
                }
                if let Some((label, act)) = secondary_cta
                    && secondary_button(ui, theme, label, Some(IconKind::Arrow)).clicked()
                {
                    actions.push(act);
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_fonts_render_regular_and_semibold_inter() {
        let context = egui::Context::default();
        install_fonts(&context);
        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            ui.fonts_mut(|fonts| {
                for (family, name, bytes) in [
                    (
                        egui::FontFamily::Proportional,
                        "Inter Regular",
                        INTER_REGULAR,
                    ),
                    (semibold_family(), "Inter SemiBold", INTER_SEMIBOLD),
                ] {
                    let definitions = fonts.definitions();
                    assert_eq!(definitions.families[&family][0], name);
                    assert_eq!(definitions.font_data[name].font.as_ref().as_ref(), bytes);
                    let font = egui::FontId::new(16.0, family);
                    assert!(fonts.has_glyph(&font, 'A'));
                    assert!(fonts.has_glyph(&font, 'é'));
                }
            });
        });
        output.textures_delta.clear();
    }

    #[test]
    fn configures_all_five_contract_themes_and_accessibility_modes() {
        let context = egui::Context::default();

        let expected_accents = [
            (ThemeId::NightShift, Color32::from_rgb(0xDE, 0xFC, 0x6C)),
            (ThemeId::Midnight, Color32::from_rgb(0xA0, 0xBD, 0xEB)),
            (ThemeId::Ember, Color32::from_rgb(0xF7, 0xA5, 0x78)),
            (ThemeId::Arcade, Color32::from_rgb(0xE0, 0xAB, 0xFF)),
            (ThemeId::Custom, Color32::from_rgb(0x4C, 0xE0, 0xB3)),
        ];
        assert_eq!(ThemeId::ALL.len(), expected_accents.len());

        for (theme, expected_accent) in expected_accents {
            let mut prefs = Preferences {
                theme,
                custom_accent_hex: "#4CE0B3".into(),
                larger_text: true,
                high_contrast: true,
                reduced_motion: true,
                ..Default::default()
            };
            let tokens = configure(&context, &prefs, false);
            assert_eq!(tokens.accent, expected_accent);
            assert!(!tokens.animations_enabled);
            assert_eq!(tokens.text_scale, 1.2);
            assert_eq!(context.global_style().animation_time, 0.0);

            prefs.reduced_motion = false;
            let minimized_tokens = configure(&context, &prefs, true);
            assert!(!minimized_tokens.animations_enabled);
        }
    }

    #[test]
    fn reduced_motion_returns_animation_targets_immediately() {
        let context = egui::Context::default();
        let preferences = Preferences {
            reduced_motion: true,
            ..Default::default()
        };
        let tokens = ThemeTokens::from_preferences(&preferences, false);
        let hover = egui::Id::unique("test_hover");
        assert_eq!(tokens.animate(&context, hover, true), 1.0);
        assert_eq!(tokens.animate(&context, hover, false), 0.0);
        let progress = egui::Id::unique("test_progress");
        assert_eq!(tokens.animate_progress(&context, progress, 0.42), 0.42);
    }

    #[test]
    fn loads_flagg_mark_png_cleanly() {
        let decoded = crate::catalog::DecodedArt::decode_hero_art();
        assert!(decoded.flagg_mark.is_some());
    }
}
