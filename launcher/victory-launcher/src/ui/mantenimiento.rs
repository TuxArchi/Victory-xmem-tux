//! Mantenimiento: instalar, dependencias, caché, FSR 4, actualizar y el log.

use eframe::egui::{self, RichText};
use std::path::Path;
use std::process::Command;

use launcher_core::updater::ApplyOptions;

use crate::{theme, widgets};

use super::{App, Step};
use launcher_core::i18n;

impl App {
    pub(crate) fn screen_mantenimiento(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.heading(i18n::tr("Mantenimiento"));
        ui.label(
            RichText::new(i18n::tr("Reparar el port, preparar la caché o actualizar"))
                .size(theme::NOTE)
                .color(theme::MUTED),
        );
        ui.add_space(12.0);

        ui.horizontal_top(|ui| {
            let left = (ui.available_width() * 0.42).clamp(300.0, 420.0);
            ui.allocate_ui_with_layout(
                egui::vec2(left, ui.available_height()),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.actions(ui));
                },
            );
            ui.add_space(10.0);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), ui.available_height()),
                egui::Layout::top_down(egui::Align::Min),
                |ui| self.log_panel(ui),
            );
        });
    }

    fn actions(&mut self, ui: &mut egui::Ui) {
        let busy = self.busy();

        widgets::card(ui, |ui| {
            ui.label(RichText::new(i18n::tr("Instalar / reparar")).strong());
            widgets::nota(
                ui,
                "Clona el port si falta y compila el backend de la GPU, vkd3d y victory.exe.",
            );
            ui.add_space(6.0);
            ui.add_enabled_ui(!busy, |ui| {
                if widgets::primary(ui, i18n::tr("Instalar / reparar")).clicked() {
                    self.install();
                }
            });
        });

        if !self.missing.is_empty() {
            ui.add_space(8.0);
            widgets::card(ui, |ui| {
                ui.label(RichText::new(i18n::tr("Dependencias")).strong());
                let names: Vec<&str> = self.missing.iter().map(|t| t.cmd).collect();
                widgets::nota(ui, &format!("Faltan: {}", names.join(", ")));
                ui.add_space(6.0);
                ui.add_enabled_ui(!busy, |ui| {
                    if widgets::primary(ui, i18n::tr("Instalar dependencias")).clicked() {
                        self.enqueue(&[Step::Deps]);
                    }
                });
            });
        }

        ui.add_space(8.0);
        widgets::card(ui, |ui| {
            ui.label(RichText::new(i18n::tr("Caché de shaders y pipelines")).strong());
            widgets::nota(
                ui,
                "La primera vez tarda ~15-20 min y ocupa ~9 GB. Sin caché, el juego compila mientras juega.",
            );
            ui.add_space(6.0);
            ui.add_enabled_ui(!busy && self.installed(), |ui| {
                if widgets::primary(ui, i18n::tr("Preparar caché")).clicked() {
                    self.enqueue(&[Step::Prepare]);
                }
            });
        });

        if self.port_dir.join("tools/doctor.sh").is_file() {
            ui.add_space(8.0);
            widgets::card(ui, |ui| {
                ui.label(RichText::new("Diagnóstico del port").strong());
                widgets::nota(
                    ui,
                    "Comprueba driver, módulos, ReBAR, Vulkan y memoria para el backend elegido.",
                );
                ui.add_space(6.0);
                ui.add_enabled_ui(!busy && self.installed(), |ui| {
                    if widgets::primary(ui, "Ejecutar doctor").clicked() {
                        let job = crate::job::Job::spawn(
                            &self.port_dir,
                            "./run.sh",
                            &["doctor".to_string()],
                            &[],
                            "doctor del port",
                        );
                        self.start_job(job, "diagnóstico del port");
                    }
                });
            });
        }

        ui.add_space(8.0);
        widgets::card(ui, |ui| {
            ui.label(RichText::new("Repos oficiales").strong());
            widgets::nota(
                ui,
                "Comprueba si AMD/NVIDIA tienen commits nuevos; no cambia el port.",
            );
            ui.add_space(6.0);
            ui.add_enabled_ui(!busy && self.installed(), |ui| {
                if widgets::primary(ui, "Comprobar").clicked() {
                    match launcher_core::check::script_path(&self.port_dir) {
                        Ok(path) => {
                            let job = crate::job::Job::spawn(
                                &self.port_dir,
                                "bash",
                                &[path.to_string_lossy().to_string()],
                                &[],
                                "repos oficiales",
                            );
                            self.start_job(job, "comprobando repos oficiales");
                        }
                        Err(err) => {
                            self.say(format!("no pude preparar la comprobación: {err}"), true)
                        }
                    }
                }
            });
        });

        ui.add_space(8.0);
        let fsr4 = self
            .port_dir
            .join("deps/fsr4/amd_fidelityfx_upscaler_dx12.dll")
            .is_file();
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(i18n::tr("FSR 4")).strong());
                widgets::chip(
                    ui,
                    if fsr4 {
                        widgets::Kind::Ok
                    } else {
                        widgets::Kind::Warn
                    },
                    if fsr4 { "instalado" } else { "no instalado" },
                );
            });
            widgets::nota(
                ui,
                "Escala la imagen y añade generación de fotogramas. Necesita amdxc64.dll de Proton.",
            );
            ui.add_space(6.0);
            ui.add_enabled_ui(!busy && self.installed(), |ui| {
                if widgets::primary(
                    ui,
                    if fsr4 {
                        "Reinstalar FSR 4"
                    } else {
                        "Instalar FSR 4"
                    },
                )
                .clicked()
                {
                    self.install_fsr4();
                }
            });
        });

        ui.add_space(8.0);
        widgets::card(ui, |ui| {
            ui.label(RichText::new(i18n::tr("Actualizaciones")).strong());
            widgets::nota(
                ui,
                "El port se actualiza desde el repositorio oficial clonado; usa Repos oficiales para comprobar AMD/NVIDIA.",
            );
            if let Some(err) = &self.update_error {
                ui.label(RichText::new(err).size(theme::NOTE).color(theme::WARN));
            }
            if let Some(info) = &self.update {
                if info.commits.is_empty() {
                    widgets::nota(ui, &format!("Al día ({}).", info.current));
                } else {
                    widgets::nota(
                        ui,
                        &format!(
                            "{} commits nuevos ({} → {}). {}",
                            info.commits.len(),
                            info.current,
                            info.target,
                            info.plan.summary()
                        ),
                    );
                }
            } else {
                widgets::nota(
                    ui,
                    i18n::tr("Comprueba si hay cambios en el repositorio oficial."),
                );
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!busy && self.installed(), |ui| {
                    if ui.button(i18n::tr("Buscar")).clicked() {
                        self.update = None;
                        self.update_error = None;
                        self.check_updates();
                    }
                });
                let has_update = self.update.as_ref().is_some_and(|i| !i.commits.is_empty());
                ui.add_enabled_ui(!busy && has_update, |ui| {
                    if widgets::primary(ui, i18n::tr("Actualizar")).clicked() {
                        self.apply_update();
                    }
                });
                let patch_failed = self
                    .update_error
                    .as_deref()
                    .is_some_and(|err| err.contains("parche"));
                if patch_failed {
                    ui.add_enabled_ui(!busy && has_update, |ui| {
                        if ui.button("Actualizar sin parches").clicked() {
                            self.apply_update_without_patches();
                        }
                    });
                }
            });
            if self
                .update_error
                .as_deref()
                .is_some_and(|err| err.contains("parche"))
            {
                widgets::nota(
                    ui,
                    "Actualizar sin parches deja el port al día, pero sin el fix de Series S. \
                     Sirve para desbloquearte hasta que salga un launcher con el parche revisado.",
                );
            }
        });
    }

    fn log_panel(&mut self, ui: &mut egui::Ui) {
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                match &self.job {
                    Some(job) => {
                        ui.label(RichText::new(&job.title).strong());
                        if job.is_running() {
                            widgets::chip(ui, widgets::Kind::Info, "en curso");
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button(i18n::tr("Cancelar")).clicked() {
                                        job.cancel();
                                    }
                                },
                            );
                        } else {
                            match job.finished_ok() {
                                Some(true) => widgets::chip(ui, widgets::Kind::Ok, "terminado"),
                                Some(false) => {
                                    widgets::chip(ui, widgets::Kind::Fail, "con errores")
                                }
                                None => {}
                            }
                        }
                    }
                    None => {
                        ui.label(RichText::new(i18n::tr("Registro del trabajo")).strong());
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(i18n::tr("Copiar")).clicked() {
                        if let Some(job) = &self.job {
                            ui.ctx().copy_text(job.tail(4000).join("\n"));
                        }
                    }
                });
            });
            ui.separator();

            let lines = self
                .job
                .as_ref()
                .map(|j| j.tail(800))
                .unwrap_or_else(|| vec![String::new()]);
            let empty = self.job.is_none();
            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if empty {
                        widgets::nota(ui, i18n::tr("Aquí aparecerá lo que haga cada trabajo."));
                    } else {
                        for line in lines {
                            ui.monospace(line);
                        }
                    }
                });
        });
    }

    // ------------------------------------------------------------ acciones

    fn install_fsr4(&mut self) {
        let job = crate::job::Job::spawn(
            &self.port_dir,
            "./setup.sh",
            &["fsr4".to_string()],
            &[("XWIN_ACCEPT_LICENSE", "true"), ("ACCEPT_MS_LICENSE", "1")],
            "instalando FSR 4",
        );
        match job {
            Ok(job) => {
                self.job = Some(job);
                self.job_reported = false;
                self.say("instalando FSR 4 (necesita amdxc64.dll de Proton)", false);
            }
            Err(err) => self.say(format!("no pude instalar FSR 4: {err}"), true),
        }
    }

    pub(crate) fn apply_update(&mut self) {
        self.start_update(false);
    }

    /// Última salida: actualizar el port saltándose los parches propios.
    pub(crate) fn apply_update_without_patches(&mut self) {
        self.start_update(true);
    }

    fn start_update(&mut self, skip_patches: bool) {
        let Some(info) = self.update.clone() else {
            return;
        };
        self.update_error = None;
        let dir = self.port_dir.clone();
        let backend = self
            .selected
            .as_ref()
            .map(|(kind, _)| *kind)
            .unwrap_or(launcher_core::detect::Backend::Amd);
        let opts = ApplyOptions {
            rebuild: true,
            warm: info.plan.warm,
            backend,
        };
        let patches = if skip_patches {
            &[][..]
        } else {
            launcher_core::patches::for_backend(backend)
        };
        let job = crate::job::Job::spawn_task("actualizando el port", move |sink| {
            match launcher_core::updater::apply(&dir, &info, opts, patches, sink) {
                Ok(commit) => {
                    sink(format!("==> actualizado a {commit}"));
                    true
                }
                Err(err) => {
                    sink(format!("error: {err}"));
                    false
                }
            }
        });
        match job {
            Ok(job) => {
                self.job = Some(job);
                self.job_reported = false;
                self.say("actualizando el port desde GitHub", false);
            }
            Err(err) => self.say(format!("no pude actualizar: {err}"), true),
        }
    }
}

/// Abre una carpeta con el gestor del escritorio.
pub fn open_folder(path: &Path) {
    let _ = Command::new("xdg-open").arg(path).spawn();
}
