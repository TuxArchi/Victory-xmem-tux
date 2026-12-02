//! Registro: la última partida, con búsqueda y filtro de errores.

use eframe::egui::{self, RichText};

use crate::{theme, widgets};

use super::App;
use launcher_core::i18n;

impl App {
    pub(crate) fn screen_registro(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.heading(i18n::tr("Registro"));
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(i18n::tr("local/run/last.log"))
                    .size(theme::NOTE)
                    .color(theme::MUTED),
            );
            if ui
                .button(format!("{} Refrescar", theme::ICON_REFRESH))
                .clicked()
            {
                self.reload_log();
            }
            if ui.button(i18n::tr("Abrir carpeta")).clicked() {
                super::mantenimiento::open_folder(&self.port_dir.join("local/run"));
            }
        });
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label(i18n::tr("Buscar:"));
            let changed = ui
                .add(egui::TextEdit::singleline(&mut self.log_filter).desired_width(260.0))
                .changed();
            let toggled = ui
                .checkbox(&mut self.log_errors, i18n::tr("sólo errores"))
                .changed();
            if ui.button(i18n::tr("Copiar")).clicked() {
                ui.ctx().copy_text(self.filtered_log());
            }
            if changed || toggled {
                ui.ctx().request_repaint();
            }
        });
        ui.add_space(6.0);

        let text = self.filtered_log();
        if text.is_empty() {
            widgets::nota(
                ui,
                "No hay líneas que coincidan (o todavía no hay partida).",
            );
            return;
        }
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for line in text.lines() {
                    let color = if is_error(line) {
                        theme::FAIL
                    } else {
                        theme::TEXT
                    };
                    ui.label(
                        RichText::new(line)
                            .monospace()
                            .size(theme::MONO)
                            .color(color),
                    );
                }
            });
    }

    fn filtered_log(&self) -> String {
        let needle = self.log_filter.trim().to_lowercase();
        self.log_text
            .lines()
            .filter(|line| {
                (needle.is_empty() || line.to_lowercase().contains(&needle))
                    && (!self.log_errors || is_error(line))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn reload_log(&mut self) {
        let path = self.port_dir.join("local/run/last.log");
        self.log_text = std::fs::read_to_string(&path).unwrap_or_default();
        if self.log_text.is_empty() {
            self.say("no hay registro todavía; juega una vez", true);
        }
    }
}

fn is_error(line: &str) -> bool {
    let line = line.to_lowercase();
    [
        "error",
        "failed",
        "panic",
        "not found",
        "no such",
        "denied",
        "unhandled",
        "fatal",
    ]
    .iter()
    .any(|needle| line.contains(needle))
}
