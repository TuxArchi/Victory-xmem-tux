//! Componentes visuales reutilizables.

use eframe::egui::{self, Color32, CornerRadius, Margin, Response, RichText, Stroke, Ui};

use crate::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_LIGHT, ACCENT_SOFT, BORDER, FAIL, MUTED, OK, RADIUS, RADIUS_SM,
    SURFACE, SURFACE_2, TEXT, WARN,
};

fn soft_shadow(blur: u8, alpha: u8) -> egui::Shadow {
    egui::Shadow {
        offset: [0, 6],
        blur,
        spread: 0,
        color: Color32::from_black_alpha(alpha),
    }
}

fn glow_shadow(color: Color32, blur: u8) -> egui::Shadow {
    egui::Shadow {
        offset: [0, 4],
        blur,
        spread: 0,
        color,
    }
}

/// Tarjeta con borde y relleno propio.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::same(18))
        .shadow(soft_shadow(22, 110))
        .show(ui, |ui| {
            // Todas las tarjetas de una columna ocupan el mismo ancho.
            ui.set_min_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Tarjeta con título de sección encima.
pub fn section(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        let (bar, _) = ui.allocate_exact_size(egui::vec2(4.0, 18.0), egui::Sense::hover());
        ui.painter().rect_filled(
            bar.expand(2.0),
            CornerRadius::same(4),
            ACCENT.gamma_multiply(0.25),
        );
        ui.painter()
            .rect_filled(bar, CornerRadius::same(2), ACCENT_LIGHT);
        ui.add_space(2.0);
        ui.label(
            RichText::new(title)
                .size(crate::theme::SECTION)
                .strong()
                .color(TEXT),
        );
    });
    ui.add_space(6.0);
    card(ui, add);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Ok,
    Warn,
    Fail,
    Info,
}

impl Kind {
    pub fn color(self) -> Color32 {
        match self {
            Kind::Ok => OK,
            Kind::Warn => WARN,
            Kind::Fail => FAIL,
            Kind::Info => ACCENT_LIGHT,
        }
    }
}

/// Etiqueta compacta de estado.
pub fn chip(ui: &mut Ui, kind: Kind, text: &str) {
    let color = kind.color();
    egui::Frame::new()
        .fill(color.linear_multiply(0.14))
        .stroke(Stroke::new(1.0_f32, color.linear_multiply(0.6)))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin::symmetric(10, 2))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .size(crate::theme::NOTE)
                    .strong()
                    .color(color),
            );
        });
}

/// Cifra grande con etiqueta y detalle.
pub fn stat_tile(ui: &mut Ui, value: &str, label: &str, hint: &str) {
    let response = egui::Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::same(18))
        .shadow(soft_shadow(22, 110))
        .show(ui, |ui| {
            // Todas las tarjetas miden lo mismo: sin esto, un texto largo
            // cambia la altura y desalinea la fila.
            ui.set_min_width(ui.available_width());
            ui.set_min_height(54.0);
            ui.add(
                egui::Label::new(
                    RichText::new(label.to_uppercase())
                        .size(crate::theme::NOTE)
                        .strong()
                        .color(ACCENT_LIGHT),
                )
                .truncate(),
            );
            ui.add(
                egui::Label::new(RichText::new(value).size(22.0).strong().color(TEXT)).truncate(),
            );
            if !hint.is_empty() {
                ui.add(
                    egui::Label::new(RichText::new(hint).size(crate::theme::NOTE).color(MUTED))
                        .truncate(),
                );
            }
        })
        .response;

    // Línea de acento azul en el borde superior.
    let rect = response.rect;
    let top = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 18.0, rect.top()),
        egui::vec2(40.0, 3.0),
    );
    ui.painter().rect_filled(top, CornerRadius::same(2), ACCENT);
}

/// Botón de acción principal.
pub fn primary(ui: &mut Ui, text: &str) -> Response {
    // El relleno se decide antes de pintar: se mira si el puntero ya está
    // encima del botón en el cuadro anterior.
    let id = ui.next_auto_id();
    let hovered = ui.ctx().read_response(id).is_some_and(|r| r.hovered());
    let enabled = ui.is_enabled();
    let fill = if hovered && enabled {
        ACCENT_HOVER
    } else {
        ACCENT
    };

    // Resplandor azul: se pinta antes que el botón para quedar detrás.
    let where_ = ui.painter().add(egui::Shape::Noop);
    let response = ui.add(
        egui::Button::new(RichText::new(text).color(Color32::WHITE).strong())
            .fill(fill)
            .stroke(Stroke::new(1.0_f32, ACCENT_LIGHT.gamma_multiply(0.55)))
            .corner_radius(CornerRadius::same(RADIUS_SM))
            .min_size(egui::vec2(0.0, 34.0)),
    );
    if enabled {
        let glow = ACCENT.gamma_multiply(if hovered { 0.6 } else { 0.35 });
        ui.painter().set(
            where_,
            glow_shadow(glow, 18).as_shape(response.rect, CornerRadius::same(RADIUS_SM)),
        );
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    response
}

/// Botón de acción destructiva.
pub fn danger(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(FAIL))
            .fill(FAIL.linear_multiply(0.10))
            .stroke(Stroke::new(1.0_f32, FAIL.linear_multiply(0.45)))
            .corner_radius(CornerRadius::same(RADIUS_SM))
            .min_size(egui::vec2(0.0, 34.0)),
    )
}

/// Nota pequeña y atenuada.
pub fn nota(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(crate::theme::NOTE).color(MUTED));
}

/// Fila de ajuste: etiqueta, control y ayuda opcional.
pub fn setting_row<R>(ui: &mut Ui, label: &str, help: &str, control: impl FnOnce(&mut Ui) -> R) {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(190.0, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.label(RichText::new(label).color(TEXT));
                if !help.is_empty() {
                    ui.label(RichText::new(help).size(crate::theme::NOTE).color(MUTED));
                }
            },
        );
        ui.add_space(8.0);
        control(ui);
    });
}

/// Entrada de la barra lateral: azul con borde y halo si está elegida.
pub fn nav_item(ui: &mut Ui, selected: bool, icon: &str, label: &str, compact: bool) -> Response {
    let height = 40.0;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::click(),
    );
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let hovered = response.hovered();
        let radius = CornerRadius::same(RADIUS_SM);
        if selected {
            painter.add(glow_shadow(ACCENT.gamma_multiply(0.30), 16).as_shape(rect, radius));
            painter.rect(
                rect,
                radius,
                ACCENT_SOFT,
                Stroke::new(1.0_f32, ACCENT.gamma_multiply(0.8)),
                egui::StrokeKind::Inside,
            );
            let bar = egui::Rect::from_min_size(
                egui::pos2(rect.left() + 1.0, rect.top() + 10.0),
                egui::vec2(3.0, height - 20.0),
            );
            painter.rect_filled(bar, CornerRadius::same(2), ACCENT_LIGHT);
        } else if hovered {
            painter.rect_filled(rect, radius, SURFACE_2);
        }
        let color = if selected {
            Color32::WHITE
        } else if hovered {
            TEXT
        } else {
            MUTED
        };
        let icon_color = if selected { ACCENT_LIGHT } else { color };
        let icon_font = egui::FontId::proportional(17.0);
        if compact {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                icon,
                icon_font,
                icon_color,
            );
        } else {
            let y = rect.center().y;
            painter.text(
                egui::pos2(rect.left() + 16.0, y),
                egui::Align2::LEFT_CENTER,
                icon,
                icon_font,
                icon_color,
            );
            painter.text(
                egui::pos2(rect.left() + 44.0, y),
                egui::Align2::LEFT_CENTER,
                label,
                egui::FontId::proportional(14.5),
                color,
            );
        }
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// Fondo de los paneles fijos (barra lateral y barra de estado).
pub fn panel_frame(fill: Color32, margin: Margin) -> egui::Frame {
    egui::Frame::new().fill(fill).inner_margin(margin)
}

/// Halo azul difuso para el fondo (degradado radial).
pub fn glow(painter: &egui::Painter, center: egui::Pos2, radius: f32, color: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, color);
    let steps: u32 = 64;
    for i in 0..=steps {
        let a = i as f32 / steps as f32 * std::f32::consts::TAU;
        mesh.colored_vertex(
            center + radius * egui::vec2(a.cos(), a.sin()),
            Color32::TRANSPARENT,
        );
    }
    for i in 1..=steps {
        mesh.add_triangle(0, i, i + 1);
    }
    painter.add(mesh);
}

/// Insignia del logotipo: cuadrado azul con la inicial.
pub fn logo_badge(ui: &mut Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter();
    let radius = CornerRadius::same(RADIUS_SM + 3);
    painter.add(glow_shadow(ACCENT.gamma_multiply(0.5), 18).as_shape(rect, radius));
    painter.rect(
        rect,
        radius,
        ACCENT,
        Stroke::new(1.0_f32, ACCENT_LIGHT),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "V",
        egui::FontId::proportional(size * 0.55),
        Color32::WHITE,
    );
}
