//! Inicio: estado, un solo botón de acción y detalles del dump.

use eframe::egui::{self, RichText};

use launcher_core::detect::{self, Status};
use launcher_core::{dump, i18n, runner};

use crate::{theme, widgets};

use super::{App, Screen};

impl App {
    pub(crate) fn screen_inicio(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.heading(i18n::tr("Inicio"));
        ui.label(
            RichText::new(i18n::tr("Todo lo necesario para jugar, en un sitio"))
                .size(theme::NOTE)
                .color(theme::MUTED),
        );
        ui.add_space(12.0);

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.tiles(ui);
                ui.add_space(14.0);
                self.action_card(ui);
                ui.add_space(10.0);
                self.details(ui);
            });
    }

    fn tiles(&mut self, ui: &mut egui::Ui) {
        let gpu = self.selected.as_ref().map(|(_, g)| g);
        let backend = self.selected.as_ref().map(|(k, _)| *k);
        let mem = detect::memory();
        let dump_info = self.game.as_ref().and_then(|g| dump::validate(g).ok());

        let tiles: Vec<(String, &str, String)> = vec![
            (
                gpu.map(|g| short_gpu(&g.name))
                    .unwrap_or_else(|| "—".into()),
                "GPU",
                gpu.map(|g| {
                    let mem = g
                        .vram_mb
                        .map(|m| (m as f64 / 1024.0).round() as u64)
                        .unwrap_or(0);
                    match backend {
                        Some(detect::Backend::Nvidia) => format!("NVIDIA · {mem} GB"),
                        Some(detect::Backend::Amd) => {
                            format!("RDNA{} · {mem} GB", g.rdna.unwrap_or(0))
                        }
                        None => String::new(),
                    }
                })
                .unwrap_or_default(),
            ),
            (
                format!("{} GB", mem.total_mb / 1024),
                "RAM",
                format!("{} GB disponibles", mem.avail_mb / 1024),
            ),
            (
                match &dump_info {
                    Some(d) => format!("{:.0} GB", d.size_gb()),
                    None => "sin elegir".into(),
                },
                "Dump",
                dump_info
                    .as_ref()
                    .and_then(|d| d.version.clone())
                    .unwrap_or_else(|| "elige la carpeta del juego".into()),
            ),
            (
                if self.installed() {
                    "compilado".into()
                } else {
                    "sin compilar".into()
                },
                "Port",
                self.versions.repo.as_deref().unwrap_or("—").to_string(),
            ),
        ];

        // 4 columnas si caben; si no, 2; si no, 1. Siempre del mismo ancho y
        // alto, para que la rejilla quede alineada.
        let spacing = 8.0;
        let avail = ui.available_width();
        let min_tile = 168.0;
        let cols = if avail >= 4.0 * min_tile + 3.0 * spacing {
            4
        } else if avail >= 2.0 * min_tile + spacing {
            2
        } else {
            1
        };
        let width = (avail - (cols as f32 - 1.0) * spacing) / cols as f32;
        let height = 92.0;

        for row in tiles.chunks(cols) {
            ui.horizontal_top(|ui| {
                for (value, label, hint) in row {
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, height),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| widgets::stat_tile(ui, value, label, hint),
                    );
                }
            });
            ui.add_space(spacing);
        }
    }

    fn action_card(&mut self, ui: &mut egui::Ui) {
        widgets::card(ui, |ui| {
            let installed = self.installed();
            let has_game = self.game.is_some();

            if !has_game {
                ui.label(
                    RichText::new(i18n::tr("Elige la carpeta del juego"))
                        .size(theme::SECTION)
                        .strong(),
                );
                ui.label(
                    RichText::new(i18n::tr(
                        "Se validan los cinco archivos que el título necesita.",
                    ))
                    .size(theme::NOTE)
                    .color(theme::MUTED),
                );
                ui.add_space(8.0);
                if widgets::primary(ui, i18n::tr("Elegir carpeta del juego")).clicked() {
                    self.choose_game();
                }
                return;
            }

            if self.busy() {
                let title = self
                    .job
                    .as_ref()
                    .map(|j| j.title.clone())
                    .unwrap_or_default();
                ui.label(
                    RichText::new(i18n::tr("Trabajando…"))
                        .size(theme::SECTION)
                        .strong(),
                );
                ui.label(RichText::new(title).size(theme::NOTE).color(theme::WARN));
                ui.add_space(8.0);
                if ui.button(i18n::tr("Ver el progreso")).clicked() {
                    self.screen = Screen::Mantenimiento;
                }
                return;
            }

            for note in self.gpu_caveats() {
                ui.label(
                    RichText::new(format!("▲ {note}"))
                        .size(theme::NOTE)
                        .color(theme::WARN),
                );
                ui.add_space(2.0);
            }

            if !installed {
                ui.label(
                    RichText::new(i18n::tr("Instalar el port"))
                        .size(theme::SECTION)
                        .strong(),
                );
                ui.label(
                    RichText::new(
                        "Dependencias, compilación y caché en un solo paso (~30 min, ~9 GB).",
                    )
                    .size(theme::NOTE)
                    .color(theme::MUTED),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if widgets::primary(ui, i18n::tr("Instalar")).clicked() {
                        self.install();
                    }
                    if ui.button(i18n::tr("Detalles")).clicked() {
                        self.screen = Screen::Inicio;
                    }
                });
                return;
            }

            ui.label(
                RichText::new(i18n::tr("Todo listo para jugar"))
                    .size(theme::SECTION)
                    .strong(),
            );
            ui.label(
                RichText::new(i18n::tr("El lanzador se cierra al arrancar el juego; si ya había una partida, la reinicia."))
                    .size(theme::NOTE)
                    .color(theme::MUTED),
            );
            ui.add_space(10.0);
            if widgets::primary(ui, &format!("{}  Jugar", theme::ICON_PLAY)).clicked() {
                self.play();
            }
        });
    }

    fn details(&mut self, ui: &mut egui::Ui) {
        egui::CollapsingHeader::new(i18n::tr("Detalles"))
            .default_open(false)
            .show(ui, |ui| {
                widgets::card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(i18n::tr("Carpeta:")).color(theme::MUTED));
                        ui.monospace(
                            self.game
                                .as_ref()
                                .map(|g| g.display().to_string())
                                .unwrap_or_else(|| "sin elegir".into()),
                        );
                        if ui.button(i18n::tr("Cambiar…")).clicked() {
                            self.choose_game();
                        }
                        if let Some(game) = &self.game {
                            if ui.button(format!("{} Abrir", theme::ICON_FOLDER)).clicked() {
                                let _ = std::process::Command::new("xdg-open").arg(game).spawn();
                            }
                        }
                    });

                    ui.add_space(8.0);
                    if let Some(game) = self.game.clone() {
                        for name in dump::REQUIRED {
                            let ok = game.join(name).is_file();
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(if ok {
                                        theme::ICON_CHECK
                                    } else {
                                        theme::ICON_WARN
                                    })
                                    .color(if ok {
                                        theme::OK
                                    } else {
                                        theme::FAIL
                                    }),
                                );
                                ui.label(RichText::new(*name).size(theme::NOTE).color(if ok {
                                    theme::TEXT
                                } else {
                                    theme::FAIL
                                }));
                            });
                        }
                        if detect::is_rotational(&game) == Some(true) {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(
                                    "▲ el dump está en un disco giratorio: las cargas serán lentas",
                                )
                                .size(theme::NOTE)
                                .color(theme::WARN),
                            );
                        }
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        for check in &self.report.checks {
                            if check.name == "GPU" || check.name == "RAM" || check.name == "Dump" {
                                continue;
                            }
                            let color = match check.status {
                                Status::Ok => theme::OK,
                                Status::Warn => theme::WARN,
                                Status::Fail => theme::FAIL,
                            };
                            ui.label(
                                RichText::new(format!("● {}", check.name))
                                    .size(theme::NOTE)
                                    .color(color),
                            );
                        }
                    });

                    if !self.missing.is_empty() {
                        ui.add_space(8.0);
                        let names: Vec<&str> = self.missing.iter().map(|t| t.cmd).collect();
                        ui.label(
                            RichText::new(format!("Faltan herramientas: {}", names.join(", ")))
                                .size(theme::NOTE)
                                .color(theme::WARN),
                        );
                    }

                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!(
                            "mesa {} · vkd3d {} · lanzador {}",
                            self.versions.mesa.as_deref().unwrap_or("—"),
                            self.versions.vkd3d.as_deref().unwrap_or("—"),
                            self.versions.launcher
                        ))
                        .size(theme::NOTE)
                        .color(theme::MUTED),
                    );

                    if runner::looks_installed(&self.port_dir) {
                        if let Some(info) = &self.update {
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "▲ {} commits nuevos en el port",
                                        info.commits.len()
                                    ))
                                    .size(theme::NOTE)
                                    .color(theme::WARN),
                                );
                                if ui.button(i18n::tr("Ver en Mantenimiento")).clicked() {
                                    self.screen = Screen::Mantenimiento;
                                }
                            });
                        }
                    }
                });
            });
    }
}

/// "Advanced Micro Devices, Inc. [AMD/ATI] Navi 23 [Radeon RX 6650 XT / ...]"
/// → "Radeon RX 6650 XT".
fn short_gpu(name: &str) -> String {
    let inner = name
        .rfind('[')
        .and_then(|start| {
            name[start + 1..]
                .find(']')
                .map(|end| &name[start + 1..start + 1 + end])
        })
        .unwrap_or(name);
    inner
        .split(" / ")
        .next()
        .unwrap_or(inner)
        .trim_start_matches("Radeon ")
        .trim()
        .to_string()
}
