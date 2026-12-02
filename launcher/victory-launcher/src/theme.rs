//! Paleta, tipografía, iconos y estilos globales.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke,
    TextStyle,
};
use std::sync::Arc;

// Dark UI: negros azulados en capas, de la más profunda (barra lateral) a la
// más elevada (controles). Acento azul eléctrico con azul claro para resaltar.
pub const SIDEBAR: Color32 = Color32::from_rgb(0x06, 0x08, 0x0d);
pub const BG: Color32 = Color32::from_rgb(0x0a, 0x0d, 0x14);
pub const SURFACE: Color32 = Color32::from_rgb(0x11, 0x16, 0x21);
pub const SURFACE_2: Color32 = Color32::from_rgb(0x18, 0x1f, 0x2d);
pub const SURFACE_3: Color32 = Color32::from_rgb(0x21, 0x2b, 0x3d);
pub const BORDER: Color32 = Color32::from_rgb(0x1b, 0x23, 0x33);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x2a, 0x36, 0x4c);
pub const TEXT: Color32 = Color32::from_rgb(0xe8, 0xee, 0xf7);
pub const MUTED: Color32 = Color32::from_rgb(0x82, 0x90, 0xa8);
pub const ACCENT: Color32 = Color32::from_rgb(0x1f, 0x7a, 0xff);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x3d, 0x8e, 0xff);
pub const ACCENT_LIGHT: Color32 = Color32::from_rgb(0x6c, 0xc4, 0xff);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0x0e, 0x22, 0x44);
pub const OK: Color32 = Color32::from_rgb(0x3d, 0xd6, 0x8c);
pub const WARN: Color32 = Color32::from_rgb(0xf2, 0xc1, 0x4e);
pub const FAIL: Color32 = Color32::from_rgb(0xff, 0x5c, 0x6c);

pub const RADIUS: u8 = 10;
pub const RADIUS_SM: u8 = 6;

pub const TITLE: f32 = 26.0;
pub const SECTION: f32 = 15.0;
pub const BODY: f32 = 13.5;
pub const MONO: f32 = 12.5;
pub const NOTE: f32 = 11.5;

// Iconos (Remix Icon, ver assets/REMIXICON-LICENSE).
pub const ICON_HOME: &str = "\u{ee1d}";
pub const ICON_SAVES: &str = "\u{ed54}";
pub const ICON_TOOLS: &str = "\u{f21b}";
pub const ICON_LOGS: &str = "\u{ecef}";
pub const ICON_SETTINGS: &str = "\u{f0e6}";
pub const ICON_PLAY: &str = "\u{f00a}";
pub const ICON_FOLDER: &str = "\u{ed70}";
pub const ICON_REFRESH: &str = "\u{f064}";
pub const ICON_CHECK: &str = "\u{eb81}";
pub const ICON_WARN: &str = "\u{eca1}";

/// Aplica el tema y la fuente de iconos al arrancar.
pub fn apply(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "remix".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/remixicon.ttf"
        ))),
    );
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .push("remix".to_owned());
    }
    // Hack (incluida en egui) cubre símbolos como ▲ y → que la fuente
    // proporcional no trae.
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .push("Hack".to_owned());
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();

    let r = CornerRadius::same(RADIUS_SM);
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    v.extreme_bg_color = SIDEBAR;
    v.code_bg_color = SURFACE_2;
    v.faint_bg_color = SURFACE;
    v.hyperlink_color = ACCENT_LIGHT;
    v.warn_fg_color = WARN;
    v.error_fg_color = FAIL;
    v.window_stroke = Stroke::new(1.0_f32, BORDER_STRONG);
    v.window_corner_radius = CornerRadius::same(RADIUS);
    v.menu_corner_radius = CornerRadius::same(RADIUS_SM);
    v.window_shadow = egui::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    v.popup_shadow = egui::Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };
    v.selection.bg_fill = ACCENT.linear_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT_LIGHT);
    v.text_cursor.stroke = Stroke::new(2.0_f32, ACCENT);
    v.striped = true;
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;

    // Etiquetas, separadores y marcos sin interacción.
    v.widgets.noninteractive.bg_fill = SURFACE;
    v.widgets.noninteractive.weak_bg_fill = SURFACE;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.noninteractive.corner_radius = r;

    // Controles en reposo: con borde visible, para que casillas y campos de
    // texto no se pierdan sobre el fondo.
    v.widgets.inactive.bg_fill = SURFACE_2;
    v.widgets.inactive.weak_bg_fill = SURFACE_2;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_STRONG);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.inactive.corner_radius = r;
    v.widgets.inactive.expansion = 0.0;

    v.widgets.hovered.bg_fill = SURFACE_3;
    v.widgets.hovered.weak_bg_fill = SURFACE_3;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT_HOVER);
    v.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
    v.widgets.hovered.corner_radius = r;
    v.widgets.hovered.expansion = 0.0;

    v.widgets.active.bg_fill = ACCENT_SOFT;
    v.widgets.active.weak_bg_fill = ACCENT_SOFT;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT_LIGHT);
    v.widgets.active.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
    v.widgets.active.corner_radius = r;
    v.widgets.active.expansion = 0.0;

    v.widgets.open.bg_fill = SURFACE_3;
    v.widgets.open.weak_bg_fill = SURFACE_3;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.open.corner_radius = r;

    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.interact_size.y = 28.0;
    style.spacing.icon_width = 18.0;
    style.spacing.icon_width_inner = 10.0;
    style.spacing.menu_margin = Margin::same(8);
    style.spacing.window_margin = Margin::same(14);
    style.spacing.indent = 16.0;
    style.spacing.scroll = egui::style::ScrollStyle::floating();
    style.text_styles = [
        (
            TextStyle::Heading,
            FontId::new(TITLE, FontFamily::Proportional),
        ),
        (TextStyle::Body, FontId::new(BODY, FontFamily::Proportional)),
        (
            TextStyle::Button,
            FontId::new(BODY, FontFamily::Proportional),
        ),
        (
            TextStyle::Small,
            FontId::new(NOTE, FontFamily::Proportional),
        ),
        (
            TextStyle::Monospace,
            FontId::new(MONO, FontFamily::Monospace),
        ),
    ]
    .into();

    ctx.set_style(style);
}

/// Texto con la fuente de iconos.
pub fn icon(text: &str, size: f32) -> egui::RichText {
    egui::RichText::new(text)
        .family(FontFamily::Proportional)
        .size(size)
}
