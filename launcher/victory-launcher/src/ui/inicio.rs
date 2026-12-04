//! Inicio: qué pasa ahora, en palabras simples, y un solo botón grande.
//! Mientras instala: porcentaje, pasos y el registro plegado. Si falla: la
//! causa y «Reintentar».

use eframe::egui::{self, RichText};

use launcher_core::detect::{self, Status};
use launcher_core::{dump, i18n, runner};

use crate::{theme, widgets};

use super::{App, Screen};

/// Acción pedida desde la pantalla; se ejecuta después de pintar.
enum Act {
    ChooseGame,
    Install,
    Play,
    Go(Screen),
    Cancel,
}

impl App {
    pub(crate) fn screen_inicio(&mut self, ui: &mut egui::Ui) {
        let mut act = None;
        ui.add_space(18.0);

        let busy = self.busy() || !self.queue.is_empty();
        let failed = !busy
            && self
                .job
                .as_ref()
                .is_some_and(|j| j.finished_ok() == Some(false))
            && (self.failed_step.is_some() || !self.installed());

        if busy {
            self.working_card(ui, &mut act);
        } else if failed {
            self.failure_card(ui, &mut act);
        } else {
            self.hero_card(ui, &mut act);
        }

        for note in self.gpu_caveats() {
            ui.add_space(6.0);
            widgets::notice(ui, widgets::Kind::Warn, &note);
        }

        widgets::section(ui, i18n::tr("Tu equipo"), |ui| {
            self.stats(ui);
            ui.add_space(10.0);
            widgets::hairline(ui);
            self.status_rows(ui, &mut act);
            ui.add_space(6.0);
            self.details(ui, &mut act);
        });

        match act {
            Some(Act::ChooseGame) => self.choose_game(),
            Some(Act::Install) => self.install(),
            Some(Act::Play) => self.play(),
            Some(Act::Go(screen)) => self.go(screen),
            Some(Act::Cancel) => {
                self.queue.clear();
                if let Some(job) = &self.job {
                    job.cancel();
                }
            }
            None => {}
        }
    }

    // --------------------------------------------------------------- tarjetas

    /// Estado en reposo: insignia, título, una frase y el botón grande.
    fn hero_card(&self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        let mood = self.mood();
        let (title, sub) = self.hero_text();
        widgets::glass_with(ui, theme::GLASS, theme::STROKE, 32, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 24.0;
                widgets::status_badge(ui, 96.0, mood);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    ui.add(
                        egui::Label::new(theme::strong(title, theme::DISPLAY).color(theme::TEXT))
                            .wrap(),
                    );
                    ui.add(
                        egui::Label::new(RichText::new(sub).size(theme::BODY).color(theme::DIM))
                            .wrap(),
                    );
                });
            });
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                if self.game.is_none() {
                    if widgets::primary_big(
                        ui,
                        &format!(
                            "{}   {}",
                            theme::ICON_FOLDER,
                            i18n::tr("Elegir carpeta del juego")
                        ),
                    )
                    .clicked()
                    {
                        *act = Some(Act::ChooseGame);
                    }
                } else if !self.installed() {
                    if widgets::primary_big(
                        ui,
                        &format!("{}   {}", theme::ICON_DOWNLOAD, i18n::tr("Instalar")),
                    )
                    .clicked()
                    {
                        *act = Some(Act::Install);
                    }
                    if widgets::text_link(ui, i18n::tr("Cambiar carpeta del juego")).clicked() {
                        *act = Some(Act::ChooseGame);
                    }
                } else {
                    if widgets::primary_big(
                        ui,
                        &format!("{}   {}", theme::ICON_PLAY, i18n::tr("Jugar")),
                    )
                    .clicked()
                    {
                        *act = Some(Act::Play);
                    }
                    ui.vertical(|ui| {
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(self.image_summary())
                                .size(theme::NOTE)
                                .color(theme::FAINT),
                        );
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if widgets::text_link(ui, i18n::tr("Ajustes de imagen")).clicked() {
                                *act = Some(Act::Go(Screen::Ajustes));
                            }
                            ui.label(RichText::new("·").color(theme::FAINT));
                            if widgets::text_link(ui, i18n::tr("Partidas")).clicked() {
                                *act = Some(Act::Go(Screen::Partidas));
                            }
                        });
                    });
                }
            });
        });
    }

    /// Mientras instala: qué hace ahora, cuánto falta y los pasos.
    fn working_card(&mut self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        let title = self
            .job
            .as_ref()
            .map(|j| j.title.clone())
            .unwrap_or_default();
        let fraction = self.queue_progress();
        let in_queue = self.steps_total > 0;
        let current = self
            .steps_total
            .saturating_sub(self.queue.len())
            .clamp(1, self.steps_total.max(1));
        let heading = if in_queue {
            i18n::tr("Instalando el port")
        } else {
            i18n::tr("Trabajando…")
        };
        widgets::glass_with(ui, theme::GLASS, theme::STROKE, 32, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 24.0;
                widgets::status_badge(ui, 96.0, self.mood());
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    ui.label(theme::strong(heading, 26.0).color(theme::TEXT));
                    ui.add(
                        egui::Label::new(
                            RichText::new(capitalize(&title))
                                .size(theme::BODY)
                                .color(theme::DIM),
                        )
                        .wrap(),
                    );
                });
            });
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                if in_queue {
                    ui.label(
                        theme::strong(format!("{:.0} %", fraction * 100.0), 34.0)
                            .color(theme::TEXT),
                    );
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    if in_queue {
                        ui.label(
                            theme::mid(
                                format!("Paso {current} de {}", self.steps_total),
                                theme::BODY,
                            )
                            .color(theme::TEXT),
                        );
                    }
                    if let Some(started) = self.queue_started {
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                i18n::tr("Tiempo:"),
                                clock(started.elapsed().as_secs())
                            ))
                            .size(theme::NOTE)
                            .color(theme::FAINT),
                        );
                    }
                });
            });
            ui.add_space(4.0);
            widgets::progress_bar(ui, if in_queue { fraction } else { 0.5 }, theme::ACCENT);
            if in_queue {
                ui.add_space(6.0);
                self.step_chips(ui);
            }
            ui.add_space(8.0);
            ui.add(
                egui::Label::new(
                    RichText::new(i18n::tr(
                        "Puedes seguir usando el equipo; deja el lanzador abierto hasta que termine.",
                    ))
                    .size(theme::NOTE + 0.5)
                    .color(theme::DIM),
                )
                .wrap(),
            );
            ui.add_space(6.0);
            if widgets::secondary(
                ui,
                &format!("{}  {}", theme::ICON_STOP, i18n::tr("Cancelar")),
            )
            .clicked()
            {
                *act = Some(Act::Cancel);
            }
        });
        ui.add_space(12.0);
        self.tech_details(ui);
    }

    /// Fallo: la causa en palabras simples y una forma de volver a intentarlo.
    fn failure_card(&mut self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        let title = self
            .job
            .as_ref()
            .map(|j| j.title.clone())
            .unwrap_or_default();
        let cause = self.job.as_ref().and_then(|job| {
            job.tail(200).into_iter().rev().find(|line| {
                let l = line.to_lowercase();
                l.contains("error") || l.contains("fall") || l.contains("failed")
            })
        });
        widgets::glass_with(
            ui,
            theme::FAIL.gamma_multiply(0.09),
            theme::FAIL.gamma_multiply(0.5),
            30,
            |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 24.0;
                    widgets::status_badge(ui, 96.0, widgets::Mood::Error);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 6.0;
                        ui.label(
                            theme::strong(i18n::tr("La instalación se detuvo"), 26.0)
                                .color(theme::TEXT),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "«{}» terminó con errores. Suele bastar con reintentar; si vuelve a fallar, el registro dice por qué.",
                                    capitalize(&title)
                                ))
                                .size(theme::BODY)
                                .color(theme::DIM),
                            )
                            .wrap(),
                        );
                    });
                });
                if self.steps_total > 0 {
                    ui.add_space(12.0);
                    self.step_chips(ui);
                }
                if let Some(cause) = cause {
                    ui.add_space(10.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(cause.trim())
                                .monospace()
                                .size(theme::MONO)
                                .color(theme::FAIL),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    if widgets::primary_big(
                        ui,
                        &format!("{}   {}", theme::ICON_REFRESH, i18n::tr("Reintentar")),
                    )
                    .clicked()
                    {
                        *act = Some(Act::Install);
                    }
                    if widgets::text_link(ui, i18n::tr("Abrir Mantenimiento")).clicked() {
                        *act = Some(Act::Go(Screen::Mantenimiento));
                    }
                });
            },
        );
        ui.add_space(12.0);
        self.tech_details(ui);
    }

    /// Pastillas de los pasos de la cola.
    fn step_chips(&self, ui: &mut egui::Ui) {
        let running = usize::from(self.busy());
        let done = self.steps_total.saturating_sub(self.queue.len() + running);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            for (i, step) in self.plan.iter().enumerate() {
                let state = if Some(i) == self.failed_step {
                    widgets::StepState::Failed
                } else if self.failed_step.is_some_and(|f| i < f) || i < done {
                    widgets::StepState::Done
                } else if i == done && running == 1 {
                    widgets::StepState::Running
                } else {
                    widgets::StepState::Pending
                };
                widgets::step_chip(ui, state, step.label());
            }
        });
    }

    /// «Detalles técnicos»: el registro del trabajo, plegado.
    fn tech_details(&mut self, ui: &mut egui::Ui) {
        let Some(job) = &self.job else { return };
        let lines = job.tail(400);
        let mut toggle = false;
        widgets::glass_with(ui, theme::GLASS, theme::STROKE, 10, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                let header = ui.add(
                    egui::Label::new(
                        theme::mid(i18n::tr("Detalles técnicos"), theme::BODY).color(theme::DIM),
                    )
                    .sense(egui::Sense::click()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let arrow = ui.add(
                        egui::Label::new(theme::icon(theme::ICON_DOWN, 18.0).color(theme::DIM))
                            .sense(egui::Sense::click()),
                    );
                    if widgets::text_link(ui, i18n::tr("Copiar registro")).clicked() {
                        ui.ctx().copy_text(lines.join("\n"));
                    }
                    if header.clicked() || arrow.clicked() {
                        toggle = true;
                    }
                });
            });
            if self.details_open {
                ui.add_space(6.0);
                let row_h = ui.text_style_height(&egui::TextStyle::Monospace) + 2.0;
                egui::ScrollArea::both()
                    .id_salt("detalles_tecnicos")
                    .max_height(220.0)
                    .stick_to_bottom(true)
                    .auto_shrink([false, true])
                    .show_rows(ui, row_h, lines.len(), |ui, range| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        for line in &lines[range] {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(line)
                                        .monospace()
                                        .size(theme::MONO)
                                        .color(theme::DIM),
                                )
                                .extend(),
                            );
                        }
                    });
            }
        });
        if toggle {
            self.details_open = !self.details_open;
        }
    }

    // ------------------------------------------------------------ contenido

    fn hero_text(&self) -> (String, String) {
        if self.game.is_none() {
            return (
                i18n::tr("Elige la carpeta del juego").into(),
                i18n::tr("Busca la carpeta de tu copia del juego; se comprueban los cinco archivos que necesita.").into(),
            );
        }
        if !self.installed() {
            return (
                i18n::tr("Instalar el port").into(),
                i18n::tr("Dependencias, compilación y caché en un solo paso. Tarda unos 30 minutos y ocupa unos 9 GB.").into(),
            );
        }
        (
            i18n::tr("Todo listo para jugar").into(),
            i18n::tr("El juego tarda un minuto en abrir su ventana. Si ya había una partida abierta, se reinicia.").into(),
        )
    }

    fn image_summary(&self) -> String {
        let console = if self.console == "series-s" {
            "Series S"
        } else {
            "Series X"
        };
        let mut s = format!("{console} · {}", self.output.replace('x', "×"));
        if self.fsr4 {
            s.push_str(&format!(
                " · FSR 4 {}",
                launcher_core::fsr::preset_label(&self.fsr_preset).to_lowercase()
            ));
        }
        if self.rt {
            s.push_str(" · RT");
        }
        s
    }

    fn stats(&self, ui: &mut egui::Ui) {
        let gpu = self.selected.as_ref().map(|(_, g)| g);
        let backend = self.selected.as_ref().map(|(k, _)| *k);
        let mem = self.memory;
        let dump_info = self.dump_info.as_ref();

        let items: Vec<(String, &str, String)> = vec![
            (
                gpu.map(|g| short_gpu(&g.name))
                    .unwrap_or_else(|| "—".into()),
                i18n::tr("GPU"),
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
                i18n::tr("RAM"),
                format!("{} GB libres", mem.avail_mb / 1024),
            ),
            (
                match dump_info {
                    Some(d) => format!("{:.0} GB", d.size_gb()),
                    None => "—".into(),
                },
                i18n::tr("Juego"),
                dump_info
                    .and_then(|d| d.version.clone())
                    .unwrap_or_else(|| i18n::tr("sin elegir").into()),
            ),
            (
                if self.installed() {
                    self.versions.repo.clone().unwrap_or_else(|| "—".into())
                } else {
                    i18n::tr("sin instalar").into()
                },
                i18n::tr("Port"),
                match backend {
                    Some(detect::Backend::Nvidia) => "NVIDIA".into(),
                    Some(detect::Backend::Amd) => "AMD · RADV".into(),
                    None => String::new(),
                },
            ),
        ];
        widgets::stats_row(ui, &items);
    }

    fn status_rows(&self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        if runner::looks_installed(&self.port_dir) {
            widgets::info_row(ui, i18n::tr("Actualización del port"), |ui| {
                match (&self.update, &self.update_rx) {
                    (_, Some(_)) => {
                        ui.label(
                            RichText::new(i18n::tr("buscando…"))
                                .size(theme::NOTE)
                                .color(theme::FAINT),
                        );
                    }
                    (Some(info), None) if !info.commits.is_empty() => {
                        if widgets::secondary(ui, i18n::tr("Ver")).clicked() {
                            *act = Some(Act::Go(Screen::Mantenimiento));
                        }
                        ui.label(
                            theme::mid(
                                format!("{} cambios nuevos", info.commits.len()),
                                theme::NOTE + 0.5,
                            )
                            .color(theme::WARN),
                        );
                    }
                    (Some(_), None) => {
                        ui.label(
                            RichText::new(i18n::tr("al día"))
                                .size(theme::NOTE)
                                .color(theme::OK),
                        );
                    }
                    (None, None) => {
                        ui.label(
                            RichText::new(if self.update_error.is_some() {
                                i18n::tr("no se pudo comprobar")
                            } else {
                                "—"
                            })
                            .size(theme::NOTE)
                            .color(theme::FAINT),
                        );
                    }
                }
            });
        }

        widgets::info_row(ui, i18n::tr("Imagen"), |ui| {
            if widgets::secondary(ui, i18n::tr("Cambiar")).clicked() {
                *act = Some(Act::Go(Screen::Ajustes));
            }
            ui.label(
                RichText::new(self.image_summary())
                    .size(theme::NOTE + 0.5)
                    .color(theme::TEXT),
            );
        });

        widgets::info_row(ui, i18n::tr("Dependencias"), |ui| {
            if self.missing.is_empty() {
                ui.label(
                    RichText::new(i18n::tr("todas instaladas"))
                        .size(theme::NOTE + 0.5)
                        .color(theme::OK),
                );
            } else {
                let names: Vec<&str> = self.missing.iter().map(|t| t.cmd).collect();
                ui.label(
                    RichText::new(format!("faltan: {}", names.join(", ")))
                        .size(theme::NOTE + 0.5)
                        .color(theme::WARN),
                );
            }
        });
    }

    fn details(&self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        egui::CollapsingHeader::new(
            theme::mid(i18n::tr("Detalles"), theme::BODY).color(theme::DIM),
        )
        .default_open(false)
        .show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(i18n::tr("Carpeta del juego")).color(theme::FAINT));
                ui.add(
                    egui::Label::new(
                        RichText::new(
                            self.game
                                .as_ref()
                                .map(|g| g.display().to_string())
                                .unwrap_or_else(|| i18n::tr("sin elegir").into()),
                        )
                        .monospace(),
                    )
                    .truncate(),
                );
            });
            ui.horizontal(|ui| {
                if widgets::secondary(ui, i18n::tr("Cambiar…")).clicked() {
                    *act = Some(Act::ChooseGame);
                }
                if let Some(game) = &self.game {
                    if widgets::secondary(
                        ui,
                        &format!("{}  {}", theme::ICON_FOLDER, i18n::tr("Abrir")),
                    )
                    .clicked()
                    {
                        super::mantenimiento::open_folder(game);
                    }
                }
            });

            if let Some(game) = &self.game {
                ui.add_space(8.0);
                for name in dump::REQUIRED {
                    let ok = game.join(name).is_file();
                    ui.horizontal(|ui| {
                        ui.label(
                            theme::icon(
                                if ok {
                                    theme::ICON_CHECK
                                } else {
                                    theme::ICON_ERROR
                                },
                                15.0,
                            )
                            .color(if ok {
                                theme::OK
                            } else {
                                theme::FAIL
                            }),
                        );
                        ui.label(
                            RichText::new(*name)
                                .monospace()
                                .size(theme::NOTE)
                                .color(if ok { theme::TEXT } else { theme::FAIL }),
                        );
                    });
                }
                if detect::is_rotational(game) == Some(true) {
                    ui.add_space(4.0);
                    widgets::notice(
                        ui,
                        widgets::Kind::Warn,
                        "El juego está en un disco mecánico: las cargas serán lentas.",
                    );
                }
            }

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for check in &self.report.checks {
                    if check.name == "GPU" || check.name == "RAM" || check.name == "Dump" {
                        continue;
                    }
                    let kind = match check.status {
                        Status::Ok => widgets::Kind::Ok,
                        Status::Warn => widgets::Kind::Warn,
                        Status::Fail => widgets::Kind::Fail,
                    };
                    widgets::chip(ui, kind, &check.name);
                }
            });

            ui.add_space(8.0);
            ui.label(
                RichText::new(format!(
                    "mesa {} · vkd3d {} · lanzador {}",
                    self.versions.mesa.as_deref().unwrap_or("—"),
                    self.versions.vkd3d.as_deref().unwrap_or("—"),
                    self.versions.launcher
                ))
                .monospace()
                .size(theme::NOTE)
                .color(theme::FAINT),
            );
        });
    }
}

/// "compilando el port" → "Compilando el port".
fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Segundos → "12:05" o "1:02:05".
fn clock(seconds: u64) -> String {
    let (h, m, s) = (seconds / 3600, (seconds / 60) % 60, seconds % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// "Advanced Micro Devices, Inc. [AMD/ATI] Navi 23 [Radeon RX 6650 XT / ...]"
/// → "RX 6650 XT".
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
        .split('/')
        .next()
        .unwrap_or(inner)
        .trim_start_matches("Radeon ")
        .trim()
        .to_string()
}
