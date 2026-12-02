//! Partidas: estado de los guardados. La exportación/importación llega en la
//! fase 4 del plan.

use std::path::{Path, PathBuf};

use eframe::egui::{self, RichText};

use crate::{theme, widgets};

use super::App;
use launcher_core::i18n;

struct Saves {
    root: PathBuf,
    profiles: usize,
    bytes: u64,
    newest: Option<std::time::SystemTime>,
}

impl App {
    pub(crate) fn screen_partidas(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.heading(i18n::tr("Partidas"));
        ui.label(
            RichText::new(i18n::tr("Guardados del título, en local/data"))
                .size(theme::NOTE)
                .color(theme::MUTED),
        );
        ui.add_space(12.0);

        let Some(saves) = self.find_saves() else {
            widgets::card(ui, |ui| {
                ui.label(i18n::tr("Todavía no hay partidas"));
                widgets::nota(
                    ui,
                    i18n::tr("Aparecerán aquí en cuanto guardes una partida."),
                );
            });
            return;
        };

        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(i18n::tr("Perfil")).strong());
                widgets::chip(
                    ui,
                    widgets::Kind::Ok,
                    &format!("{} perfil(es)", saves.profiles),
                );
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "{} · {}",
                    human_size(saves.bytes),
                    match saves.newest {
                        Some(t) => format!("última partida {}", human_age(t)),
                        None => "sin fecha".into(),
                    }
                ))
                .size(theme::NOTE)
                .color(theme::MUTED),
            );
            ui.add_space(6.0);
            ui.monospace(saves.root.display().to_string());
        });

        ui.add_space(10.0);
        widgets::card(ui, |ui| {
            ui.label(RichText::new(i18n::tr("Exportar e importar")).strong());
            widgets::nota(
                ui,
                "Llegará en la fase 4: un .zip con las partidas y un manifiesto, y copia automática antes de importar.",
            );
        });

        ui.add_space(10.0);
        if ui
            .button(format!("{} Abrir carpeta", theme::ICON_FOLDER))
            .clicked()
        {
            super::mantenimiento::open_folder(&saves.root);
        }
    }

    fn find_saves(&self) -> Option<Saves> {
        let data = self.port_dir.join("local/data");
        let title = std::fs::read_dir(&data)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .find(|p| p.join("saves").is_dir())?;
        let root = title.join("saves");

        let mut profiles = 0;
        let mut bytes = 0;
        let mut newest = None;
        for container in std::fs::read_dir(&root).ok()?.flatten() {
            for profile in std::fs::read_dir(container.path()).ok()?.flatten() {
                if !profile.path().is_dir() {
                    continue;
                }
                profiles += 1;
                walk(&profile.path(), &mut bytes, &mut newest);
            }
        }
        Some(Saves {
            root,
            profiles,
            bytes,
            newest,
        })
    }
}

fn walk(path: &Path, bytes: &mut u64, newest: &mut Option<std::time::SystemTime>) {
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                walk(&p, bytes, newest);
            } else if let Ok(meta) = entry.metadata() {
                *bytes += meta.len();
                if let Ok(modified) = meta.modified() {
                    if newest.map(|n| modified > n).unwrap_or(true) {
                        *newest = Some(modified);
                    }
                }
            }
        }
    }
}

fn human_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / 1024.0 / 1024.0)
    } else {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    }
}

fn human_age(when: std::time::SystemTime) -> String {
    let Ok(age) = std::time::SystemTime::now().duration_since(when) else {
        return "ahora".into();
    };
    let mins = age.as_secs() / 60;
    if mins < 1 {
        "ahora".into()
    } else if mins < 60 {
        format!("hace {mins} min")
    } else if mins < 60 * 24 {
        format!("hace {} h", mins / 60)
    } else {
        format!("hace {} días", mins / 60 / 24)
    }
}
