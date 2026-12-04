//! Ajustes: única fuente de verdad. Todo se guarda solo.

use eframe::egui::{self, RichText};

use launcher_core::{detect, i18n};

use crate::{theme, widgets};

use super::{App, Screen};

impl App {
    pub(crate) fn screen_ajustes(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.heading(i18n::tr("Ajustes"));
        ui.label(
            RichText::new(i18n::tr(
                "Se guardan solos; lo que cambies se aplica al próximo arranque",
            ))
            .size(theme::NOTE)
            .color(theme::MUTED),
        );
        ui.add_space(12.0);

        let mut changed = false;

        if self.capturing_menu_key {
            let pressed = ui.input(|input| {
                input.events.iter().find_map(|event| match event {
                    egui::Event::Key {
                        key, pressed: true, ..
                    } => Some(*key),
                    _ => None,
                })
            });
            if let Some(key) = pressed {
                self.capturing_menu_key = false;
                if key == egui::Key::Escape {
                    // Cancelar sin cambiar la tecla.
                } else if let Some(name) = menu_key_from_egui(key) {
                    self.menu_key = name;
                    changed = true;
                } else {
                    self.say(
                        "esa tecla la usa el propio menú o no es válida; elige otra",
                        true,
                    );
                }
            }
        } else if self.capturing_zrox_key {
            let pressed = ui.input(|input| {
                input.events.iter().find_map(|event| match event {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => Some((*key, *modifiers)),
                    _ => None,
                })
            });
            if let Some((key, modifiers)) = pressed {
                let plain = !(modifiers.ctrl || modifiers.shift || modifiers.alt);
                if key == egui::Key::Escape && plain {
                    self.capturing_zrox_key = false;
                } else if let Some(name) = zrox_key_from_egui(key, modifiers) {
                    self.zrox_key = name;
                    self.capturing_zrox_key = false;
                    changed = true;
                } else {
                    self.say(
                        "Z-ROX no admite esa tecla; usa letras, números, F1–F12, flechas o Espacio",
                        true,
                    );
                    self.capturing_zrox_key = false;
                }
            }
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::section(ui, i18n::tr("Juego"), |ui| {
                    widgets::setting_row(ui, "Carpeta del juego", "la carpeta de datos del juego", |ui| {
                        ui.horizontal(|ui| {
                            ui.monospace(
                                self.game
                                    .as_ref()
                                    .map(|g| g.display().to_string())
                                    .unwrap_or_else(|| "sin elegir".into()),
                            );
                            if ui.button(i18n::tr("Cambiar…")).clicked() {
                                self.choose_game();
                            }
                        });
                    });

                    widgets::setting_row(ui, "Idioma del juego", "LANG/LC_ALL en run.conf", |ui| {
                        let mut lang = self.lang;
                        egui::ComboBox::from_id_salt("idioma_juego")
                            .selected_text(match lang {
                                i18n::Lang::Es => "Español",
                                i18n::Lang::En => "English",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut lang, i18n::Lang::Es, "Español");
                                ui.selectable_value(&mut lang, i18n::Lang::En, "English");
                            });
                        if lang != self.lang {
                            self.lang = lang;
                            i18n::set(lang);
                            changed = true;
                        }
                    });

                    widgets::setting_row(ui, "Perfil de consola", "el plan de memoria del título", |ui| {
                        let mut console = self.console.clone();
                        egui::ComboBox::from_id_salt("consola")
                            .selected_text(if console == "series-s" { "Series S" } else { "Series X" })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut console, "series-x".into(), "Series X");
                                ui.selectable_value(&mut console, "series-s".into(), "Series S");
                            });
                        if console != self.console {
                            self.console = console;
                            changed = true;
                        }
                    });

                    widgets::setting_row(ui, "Resolución de salida", "VICTORY_OUTPUT (modos del título)", |ui| {
                        egui::ComboBox::from_id_salt("resolucion")
                            .selected_text(output_label(&self.output))
                            .show_ui(ui, |ui| {
                                for value in launcher_core::fsr::OUTPUTS {
                                    if ui
                                        .selectable_label(self.output == value, output_label(value))
                                        .clicked()
                                    {
                                        self.output = value.to_string();
                                        changed = true;
                                    }
                                }
                                if ui
                                    .selectable_label(self.output == "native", "nativa")
                                    .clicked()
                                {
                                    self.output = "native".to_string();
                                    changed = true;
                                }
                            });
                    });

                    if self.console == "series-s"
                        && matches!(self.output.as_str(), "2560x1440" | "3840x2160")
                    {
                        ui.label(
                            RichText::new("▲ el perfil Series S está pensado para 1080p (pool de 82 MiB)")
                                .size(theme::NOTE)
                                .color(theme::WARN),
                        );
                    } else if self.output == "3840x2160" && !self.fsr4 {
                        ui.label(
                            RichText::new("▲ 4K sin FSR 4 en RDNA2 de 8 GB puede ir muy justo")
                                .size(theme::NOTE)
                                .color(theme::WARN),
                        );
                    }

                    widgets::setting_row(ui, "Ray tracing", "BVH; RDNA2 suele ir mejor sin él", |ui| {
                        if ui.checkbox(&mut self.rt, i18n::tr("activado")).changed() {
                            changed = true;
                        }
                    });

                    if self.console == "series-s" {
                        let rdna = self
                            .selected
                            .as_ref()
                            .filter(|(kind, _)| *kind == detect::Backend::Amd)
                            .and_then(|(_, gpu)| gpu.rdna);
                        if matches!(rdna, Some(1) | Some(2)) {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(
                                    "▲ Series S aborta en System Init en RDNA2 (issue #66); usa Series X",
                                )
                                .size(theme::NOTE)
                                .color(theme::WARN),
                            );
                        }
                    }
                });

                ui.add_space(10.0);
                widgets::section(ui, i18n::tr("GPU"), |ui| {
                    widgets::setting_row(
                        ui,
                        "Backend",
                        "Cualquier AMD o NVIDIA; Automático prefiere lo probado",
                        |ui| {
                            let mut backend = self.backend.clone();
                            egui::ComboBox::from_id_salt("backend")
                                .selected_text(match backend.as_str() {
                                    "amd" => "AMD (RADV)",
                                    "nvidia" => "NVIDIA (um-layer)",
                                    _ => "Automático",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut backend, "auto".into(), "Automático");
                                    ui.selectable_value(&mut backend, "amd".into(), "AMD (RADV)");
                                    ui.selectable_value(
                                        &mut backend,
                                        "nvidia".into(),
                                        "NVIDIA (um-layer)",
                                    );
                                });
                            if backend != self.backend {
                                self.backend = backend;
                                let kind = detect::choose(&detect::gpus(), &self.backend)
                                    .ok()
                                    .map(|(kind, _)| kind);
                                self.port_dir = match kind {
                                    Some(detect::Backend::Nvidia) => self.dir_nvidia.clone(),
                                    _ => self.dir_amd.clone(),
                                };
                                self.update = None;
                                self.update_error = None;
                                self.update_checked = false;
                                self.refresh();
                                self.check_updates();
                                changed = true;
                            }
                        },
                    );
                    match (&self.selected, &self.selection_error) {
                        (Some((kind, gpu)), _) => {
                            let vram = gpu
                                .vram_mb
                                .map(|m| format!("{:.0} GB", m as f64 / 1024.0))
                                .unwrap_or_else(|| "—".into());
                            let detail = match kind {
                                detect::Backend::Amd => format!(
                                    "{} · RDNA{} · {vram}",
                                    gpu.name,
                                    gpu.rdna.unwrap_or(0)
                                ),
                                detect::Backend::Nvidia => format!(
                                    "{} · {vram} · driver {}",
                                    gpu.name,
                                    gpu.driver.as_deref().unwrap_or("—")
                                ),
                            };
                            ui.label(
                                RichText::new(detail).size(theme::NOTE).color(theme::MUTED),
                            );
                            for note in detect::caveats(*kind, gpu) {
                                ui.label(
                                    RichText::new(format!("▲ {note}"))
                                        .size(theme::NOTE)
                                        .color(theme::WARN),
                                );
                            }
                        }
                        (None, Some(err)) => {
                            ui.label(
                                RichText::new(err.as_str())
                                    .size(theme::NOTE)
                                    .color(theme::FAIL),
                            );
                        }
                        _ => {}
                    }
                    if ui.button("Volver a detectar").clicked() {
                        self.refresh();
                    }
                    if self.installed() {
                        ui.label(
                            RichText::new(
                                "al cambiar de backend, vuelve a ejecutar Instalar / reparar",
                            )
                            .size(theme::NOTE)
                            .color(theme::WARN),
                        );
                    }
                    if self.port_outdated {
                        ui.label(
                            RichText::new(
                                "▲ el port instalado es de otra versión; ejecuta Instalar / reparar",
                            )
                            .size(theme::NOTE)
                            .color(theme::FAIL),
                        );
                    }
                });

                ui.add_space(10.0);
                widgets::section(ui, "Menú Z-ROX", |ui| {
                    let amd = self
                        .selected
                        .as_ref()
                        .is_some_and(|(kind, _)| *kind == detect::Backend::Amd);
                    if amd {
                        ui.label(
                            RichText::new(
                                "▲ En AMD, Z-ROX puede cerrar el juego al abrir el menú \
                                 (fallo de GPU 0x887A0005). Está desactivado por defecto; \
                                 actívalo solo cuando el mod se actualice.",
                            )
                            .size(theme::NOTE)
                            .color(theme::WARN),
                        );
                    }
                    widgets::setting_row(ui, "Activar menú", "inyecta Z-ROX al arrancar el juego", |ui| {
                        if ui.checkbox(&mut self.zrox_enabled, i18n::tr("activado")).changed() {
                            changed = true;
                        }
                    });
                    widgets::setting_row(
                        ui,
                        "Tecla del menú",
                        "F4, Ctrl+F4, K… (se aplica al próximo arranque)",
                        |ui| {
                            ui.horizontal(|ui| {
                                let mut key = self.zrox_key.clone();
                                let text = ui.add(
                                    egui::TextEdit::singleline(&mut key)
                                        .desired_width(110.0)
                                        .hint_text("F4"),
                                );
                                if text.changed() {
                                    self.zrox_key = key;
                                    changed = true;
                                }
                                let label = if self.capturing_zrox_key {
                                    "Pulsa una tecla…"
                                } else {
                                    "Grabar"
                                };
                                if ui.button(label).clicked() {
                                    if self.capturing_zrox_key {
                                        self.capturing_zrox_key = false;
                                    } else {
                                        text.surrender_focus();
                                        self.capturing_menu_key = false;
                                        self.capturing_zrox_key = true;
                                    }
                                }
                                if ui.small_button("F4").clicked() {
                                    self.zrox_key = launcher_core::zrox::DEFAULT_KEY.to_string();
                                    self.capturing_zrox_key = false;
                                    changed = true;
                                }
                            });
                            if self.capturing_zrox_key {
                                ui.label(
                                    RichText::new(
                                        "Pulsa la tecla o combinación (Ctrl+K, Shift+F5…); Esc cancela.",
                                    )
                                    .size(theme::NOTE)
                                    .color(theme::WARN),
                                );
                            }
                            if self.zrox_key.trim().is_empty() {
                                ui.label(
                                    RichText::new("vacío: se usará F4")
                                        .size(theme::NOTE)
                                        .color(theme::MUTED),
                                );
                            }
                            if let Some(warning) =
                                launcher_core::zrox::key_warning(&self.zrox_key)
                            {
                                ui.label(
                                    RichText::new(format!("▲ {warning}"))
                                        .size(theme::NOTE)
                                        .color(theme::WARN),
                                );
                            }
                        },
                    );
                    widgets::setting_row(
                        ui,
                        "Z-ROX.exe",
                        "mod externo; el lanzador no lo distribuye",
                        |ui| {
                            ui.horizontal(|ui| {
                                match launcher_core::zrox::exe_path(&self.port_dir) {
                                    Some(path) => ui.label(
                                        RichText::new(path.display().to_string())
                                            .size(theme::NOTE)
                                            .color(theme::MUTED),
                                    ),
                                    None => ui.label(
                                        RichText::new("no encontrado")
                                            .size(theme::NOTE)
                                            .color(theme::WARN),
                                    ),
                                };
                                if ui.button(i18n::tr("Importar…")).clicked() {
                                    self.import_zrox();
                                }
                            });
                        },
                    );
                    if self.zrox_enabled
                        && launcher_core::zrox::exe_path(&self.port_dir).is_none()
                    {
                        ui.label(
                            RichText::new(
                                "▲ importa Z-ROX.exe o el zip del mod para que se inyecte",
                            )
                            .size(theme::NOTE)
                            .color(theme::WARN),
                        );
                    }
                    widgets::setting_row(
                        ui,
                        "Inyectar en el juego",
                        "sin reiniciar la partida",
                        |ui| {
                            let running = launcher_core::zrox::game_running();
                            let found = launcher_core::zrox::exe_path(&self.port_dir).is_some();
                            let enabled = self.zrox_enabled && running && found;
                            if ui
                                .add_enabled(enabled, egui::Button::new("Inyectar ahora"))
                                .clicked()
                            {
                                self.start_zrox();
                            }
                            if !running {
                                ui.label(
                                    RichText::new("abre el juego primero")
                                        .size(theme::NOTE)
                                        .color(theme::MUTED),
                                );
                            } else if !found {
                                ui.label(
                                    RichText::new("importa Z-ROX.exe primero")
                                        .size(theme::NOTE)
                                        .color(theme::WARN),
                                );
                            } else if !self.zrox_enabled {
                                ui.label(
                                    RichText::new("activa el menú primero")
                                        .size(theme::NOTE)
                                        .color(theme::MUTED),
                                );
                            }
                        },
                    );
                    ui.label(
                        RichText::new(
                            "Se aplica al próximo arranque. Para quitarlo de una partida abierta, \
                             usa «Unload Z-ROX» en el menú del mod.",
                        )
                        .size(theme::NOTE)
                        .color(theme::MUTED),
                    );
                });

                ui.add_space(10.0);
                widgets::section(ui, "Menú del juego", |ui| {
                    let amd = self
                        .selected
                        .as_ref()
                        .is_some_and(|(kind, _)| *kind == detect::Backend::Amd);
                    if amd {
                        widgets::setting_row(
                            ui,
                            "Tecla del menú",
                            "cualquier tecla; F1 por defecto",
                            |ui| {
                                ui.horizontal(|ui| {
                                    let mut key = self.menu_key.clone();
                                    let text = ui.add(
                                        egui::TextEdit::singleline(&mut key)
                                            .desired_width(90.0)
                                            .hint_text("F1"),
                                    );
                                    if text.changed() {
                                        self.menu_key = key;
                                        changed = true;
                                    }
                                    let label = if self.capturing_menu_key {
                                        "Pulsa una tecla…"
                                    } else {
                                        "Grabar"
                                    };
                                    if ui.button(label).clicked() {
                                        if self.capturing_menu_key {
                                            self.capturing_menu_key = false;
                                        } else {
                                            text.surrender_focus();
                                            self.capturing_zrox_key = false;
                                            self.capturing_menu_key = true;
                                        }
                                    }
                                    if ui.small_button("F1").clicked() {
                                        self.menu_key = "F1".to_string();
                                        self.capturing_menu_key = false;
                                        changed = true;
                                    }
                                });
                                if self.capturing_menu_key {
                                    ui.label(
                                        RichText::new("Pulsa la tecla; Esc cancela.")
                                            .size(theme::NOTE)
                                            .color(theme::WARN),
                                    );
                                }
                                if let Some(warning) = menu_key_warning(&self.menu_key) {
                                    ui.label(
                                        RichText::new(format!("▲ {warning}"))
                                            .size(theme::NOTE)
                                            .color(theme::WARN),
                                    );
                                }
                            },
                        );
                        ui.label(
                            RichText::new(
                                "Al cerrar el menú con esa tecla o Esc se guardan los cambios. \
                                 Se aplican al reiniciar; F10 guarda y reinicia. Las flechas, \
                                 Enter, Esc, Supr, F3 y F10 quedan reservadas.",
                            )
                            .size(theme::NOTE)
                            .color(theme::MUTED),
                        );
                        if self.zrox_enabled
                            && matches!(
                                normalize_menu_key(&self.menu_key).as_str(),
                                "F4" | "F5" | "F6" | "F7" | "F8" | "F9" | "F11" | "F12"
                            )
                        {
                            ui.label(
                                RichText::new(
                                    "▲ esa tecla también la usa Z-ROX; elige otra o cambia la de Z-ROX",
                                )
                                .size(theme::NOTE)
                                .color(theme::WARN),
                            );
                        }
                    } else {
                        ui.label(
                            RichText::new(
                                "El menú F1 pertenece al port AMD; el port NVIDIA todavía no lo incluye.",
                            )
                            .size(theme::NOTE)
                            .color(theme::MUTED),
                        );
                    }
                });

                ui.add_space(10.0);
                widgets::section(ui, i18n::tr("Imagen"), |ui| {
                    let series_s = self.console == "series-s";
                    widgets::setting_row(
                        ui,
                        "FSR 4",
                        if series_s {
                            "en Series S sirve el upscaler del título (sin modos del SDK)"
                        } else {
                            "escala la imagen; se instala en Mantenimiento"
                        },
                        |ui| {
                            if ui.checkbox(&mut self.fsr4, i18n::tr("activado")).changed() {
                                changed = true;
                            }
                            if !self.port_dir.join("deps/fsr4/amd_fidelityfx_upscaler_dx12.dll").is_file() {
                                ui.label(
                                    RichText::new("▲ falta instalarlo (Mantenimiento → FSR 4)")
                                        .size(theme::NOTE)
                                        .color(theme::WARN),
                                );
                            }
                        },
                    );

                    widgets::setting_row(ui, "Preset", "calidad y esfuerzo", |ui| {
                        let enabled = self.fsr4;
                        ui.add_enabled_ui(enabled, |ui| {
                            egui::ComboBox::from_id_salt("preset")
                                .selected_text(launcher_core::fsr::preset_label(&self.fsr_preset))
                                .show_ui(ui, |ui| {
                                    for preset in launcher_core::fsr::PRESETS {
                                        if ui
                                            .selectable_label(
                                                self.fsr_preset == preset,
                                                launcher_core::fsr::preset_label(preset),
                                            )
                                            .clicked()
                                        {
                                            self.fsr_preset = preset.to_string();
                                            changed = true;
                                        }
                                    }
                                });
                        });
                        if enabled {
                            if let Some(out) = launcher_core::fsr::parse_output(&self.output) {
                                let render = launcher_core::fsr::render_size(
                                    &self.console,
                                    &self.fsr_preset,
                                    out,
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "render {}×{} de {}×{}",
                                        render.0, render.1, out.0, out.1
                                    ))
                                    .size(theme::NOTE)
                                    .color(theme::MUTED),
                                );
                            }
                        } else {
                            ui.label(
                                RichText::new(i18n::tr("requiere FSR 4"))
                                    .size(theme::NOTE)
                                    .color(theme::MUTED),
                            );
                        }
                    });

                    if series_s {
                        ui.label(
                            RichText::new(
                                "En Series S el preset ajusta la escala del upscaler del título; no baja de 2/3.",
                            )
                            .size(theme::NOTE)
                            .color(theme::MUTED),
                        );
                    }

                    widgets::setting_row(ui, "Generación de fotogramas", "x2; necesita FSR 4", |ui| {
                        let enabled = self.fsr4 && !series_s;
                        ui.add_enabled_ui(enabled, |ui| {
                            if ui.checkbox(&mut self.frame_gen, i18n::tr("activada")).changed() {
                                changed = true;
                            }
                        });
                        if series_s {
                            ui.label(
                                RichText::new("no aplica en Series S")
                                    .size(theme::NOTE)
                                    .color(theme::MUTED),
                            );
                        } else if !self.fsr4 {
                            ui.label(
                                RichText::new(i18n::tr("requiere FSR 4"))
                                    .size(theme::NOTE)
                                    .color(theme::MUTED),
                            );
                        }
                    });
                });

                ui.add_space(10.0);
                widgets::section(ui, i18n::tr("Comportamiento"), |ui| {
                    widgets::setting_row(ui, "Cerrar al jugar", "el juego sigue en su propio scope", |ui| {
                        if ui.checkbox(&mut self.close_on_play, i18n::tr("cerrar el lanzador al jugar")).changed() {
                            changed = true;
                        }
                    });
                    widgets::setting_row(ui, "Progreso de pipelines", "barra al prepararlos tras la primera partida", |ui| {
                        if ui.checkbox(&mut self.pipeline_progress, i18n::tr("mostrar la ventana")).changed() {
                            changed = true;
                        }
                        if self.pipeline_progress {
                            ui.label(
                                RichText::new("funciona aunque el lanzador esté cerrado")
                                    .size(theme::NOTE)
                                    .color(theme::MUTED),
                            );
                        }
                    });
                    widgets::setting_row(ui, "Precompilar al instalar", "shaders y pipelines tras compilar", |ui| {
                        if ui.checkbox(&mut self.auto_prepare, i18n::tr("precompilar la caché")).changed() {
                            changed = true;
                        }
                    });
                    widgets::setting_row(ui, "Actualizar el port", "comprueba el repo oficial al arrancar", |ui| {
                        if ui.checkbox(&mut self.auto_update, i18n::tr("actualizar automáticamente")).changed() {
                            changed = true;
                        }
                    });
                });


                ui.add_space(10.0);
                widgets::section(ui, i18n::tr("Interfaz"), |ui| {
                    widgets::setting_row(ui, "Idioma", "de la interfaz", |ui| {
                        let mut lang = self.lang;
                        egui::ComboBox::from_id_salt("idioma_ui")
                            .selected_text(match lang {
                                i18n::Lang::Es => "Español",
                                i18n::Lang::En => "English",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut lang, i18n::Lang::Es, "Español");
                                ui.selectable_value(&mut lang, i18n::Lang::En, "English");
                            });
                        if lang != self.lang {
                            self.lang = lang;
                            i18n::set(lang);
                            changed = true;
                        }
                    });
                    widgets::setting_row(ui, "Escala", "tamaño de la interfaz", |ui| {
                        let mut zoom = self.settings.zoom.clamp(0.85, 1.4);
                        if ui
                            .add(egui::Slider::new(&mut zoom, 0.85..=1.4).step_by(0.05))
                            .changed()
                        {
                            self.settings.zoom = zoom;
                            ui.ctx().set_zoom_factor(zoom);
                            changed = true;
                        }
                    });
                    widgets::setting_row(ui, "Versiones", "", |ui| {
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
                    });
                });

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.button(i18n::tr("Exportar diagnóstico")).clicked() {
                        self.export_report();
                    }
                    if widgets::danger(ui, "Restaurar valores").clicked() {
                        self.reset_defaults();
                    }
                    if ui.button(i18n::tr("Mantenimiento")).clicked() {
                        self.screen = Screen::Mantenimiento;
                    }
                });
            });

        if changed {
            self.save();
            self.say("ajustes guardados", false);
        }
    }

    fn export_report(&mut self) {
        let text = launcher_core::report::text(&self.port_dir, self.game.as_deref());
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("victory-diagnostico.txt")
            .save_file()
        {
            match std::fs::write(&path, text) {
                Ok(()) => self.say(format!("informe guardado en {}", path.display()), false),
                Err(err) => self.say(format!("no pude guardar el informe: {err}"), true),
            }
        }
    }

    fn import_zrox(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Elegir Z-ROX.exe o el zip del mod")
            .add_filter("Z-ROX (.exe, .zip)", &["exe", "zip"])
            .pick_file()
        else {
            return;
        };
        match launcher_core::zrox::install(&path, &self.port_dir) {
            Ok(dest) => self.say(format!("Z-ROX importado en {}", dest.display()), false),
            Err(err) => self.say(err, true),
        }
    }

    fn reset_defaults(&mut self) {
        let (rdna, vram, kind) = self
            .selected
            .as_ref()
            .map(|(kind, gpu)| (gpu.rdna, gpu.vram_mb, Some(*kind)))
            .unwrap_or((None, None, None));
        let (console, output, rt) = launcher_core::config::defaults_for_gpu(kind, rdna, vram);
        self.console = console.to_string();
        self.output = output.to_string();
        self.rt = rt;
        self.close_on_play = true;
        self.auto_prepare = true;
        self.pipeline_progress = true;
        self.menu_key = "F1".to_string();
        self.capturing_menu_key = false;
        self.capturing_zrox_key = false;
        self.zrox_enabled = false;
        self.zrox_key = launcher_core::zrox::DEFAULT_KEY.to_string();
        self.fsr4 = false;
        self.frame_gen = false;
        self.settings.zoom = 1.0;
        self.save();
        self.say("valores restaurados", false);
    }
}

fn output_label(value: &str) -> &'static str {
    match value {
        "1280x720" => "1280×720",
        "1664x936" => "1664×936",
        "1920x1080" => "1920×1080",
        "2560x1440" => "2560×1440",
        "3840x2160" => "3840×2160",
        "native" => "nativa",
        _ => "elegir…",
    }
}

fn normalize_menu_key(raw: &str) -> String {
    raw.trim().to_ascii_uppercase().replace(' ', "")
}

fn menu_key_reserved(name: &str) -> bool {
    matches!(
        name,
        "ESCAPE"
            | "ESC"
            | "UP"
            | "DOWN"
            | "LEFT"
            | "RIGHT"
            | "DELETE"
            | "DEL"
            | "ENTER"
            | "RETURN"
            | "F3"
            | "F10"
    )
}

fn menu_key_supported(name: &str) -> bool {
    if menu_key_reserved(name) {
        return false;
    }
    if name.len() == 1 {
        let byte = name.as_bytes()[0];
        return byte.is_ascii_uppercase() || byte.is_ascii_digit();
    }
    if let Some(number) = name.strip_prefix('F').and_then(|s| s.parse::<u16>().ok()) {
        return (1..=24).contains(&number) && number != 3 && number != 10;
    }
    matches!(
        name,
        "SPACE"
            | "TAB"
            | "BACKSPACE"
            | "INSERT"
            | "HOME"
            | "END"
            | "PAGEUP"
            | "PAGEDOWN"
            | "MINUS"
            | "EQUALS"
            | "PLUS"
            | "COMMA"
            | "PERIOD"
            | "SLASH"
            | "QUESTIONMARK"
            | "SEMICOLON"
            | "COLON"
            | "QUOTE"
            | "OPENBRACKET"
            | "CLOSEBRACKET"
            | "OPENCURLYBRACKET"
            | "CLOSECURLYBRACKET"
            | "BACKSLASH"
            | "PIPE"
            | "BACKTICK"
    )
}

fn menu_key_warning(raw: &str) -> Option<String> {
    let name = normalize_menu_key(raw);
    if name.is_empty() {
        return Some("vacío: se usará F1".to_string());
    }
    if menu_key_reserved(&name) {
        return Some(
            "esa tecla la usa el propio menú (flechas, Enter, Esc, Supr, F3 o F10); elige otra"
                .to_string(),
        );
    }
    if !menu_key_supported(&name) {
        return Some("tecla no reconocida; se usará F1".to_string());
    }
    None
}

fn menu_key_from_egui(key: egui::Key) -> Option<String> {
    let name = normalize_menu_key(key.name());
    menu_key_supported(&name).then(|| key.name().to_string())
}

fn zrox_key_from_egui(key: egui::Key, modifiers: egui::Modifiers) -> Option<String> {
    let name = key.name();
    let supported = if name.len() == 1 {
        let byte = name.as_bytes()[0];
        byte.is_ascii_uppercase() || byte.is_ascii_digit()
    } else if let Some(number) = name.strip_prefix('F').and_then(|s| s.parse::<u8>().ok()) {
        (1..=12).contains(&number)
    } else {
        matches!(
            name,
            "Backspace"
                | "Tab"
                | "Enter"
                | "Escape"
                | "Space"
                | "PageUp"
                | "PageDown"
                | "End"
                | "Home"
                | "Left"
                | "Up"
                | "Right"
                | "Down"
                | "Insert"
                | "Delete"
                | "Comma"
                | "Minus"
                | "Period"
        )
    };
    if !supported {
        return None;
    }
    let mut parts = Vec::new();
    if modifiers.ctrl {
        parts.push("Ctrl");
    }
    if modifiers.shift {
        parts.push("Shift");
    }
    if modifiers.alt {
        parts.push("Alt");
    }
    parts.push(name);
    Some(parts.join("+"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_keys_accept_letters_digits_and_more() {
        for key in ["K", "5", "F1", "F12", "F24", "Space", "PageUp", "Minus"] {
            assert!(menu_key_supported(&normalize_menu_key(key)), "{key}");
        }
        for key in [
            "F3", "F10", "Up", "Enter", "Escape", "Delete", "F25", "Nope",
        ] {
            assert!(!menu_key_supported(&normalize_menu_key(key)), "{key}");
        }
    }

    #[test]
    fn menu_key_warnings_explain_reserved_and_unknown() {
        assert!(menu_key_warning("K").is_none());
        assert!(menu_key_warning("F3").is_some());
        assert!(menu_key_warning("F25").is_some());
        assert!(menu_key_warning("").is_some());
    }

    #[test]
    fn egui_keys_map_to_names_the_port_understands() {
        assert_eq!(menu_key_from_egui(egui::Key::K).as_deref(), Some("K"));
        assert_eq!(menu_key_from_egui(egui::Key::Num7).as_deref(), Some("7"));
        assert_eq!(menu_key_from_egui(egui::Key::F12).as_deref(), Some("F12"));
        assert_eq!(menu_key_from_egui(egui::Key::F3), None);
        assert_eq!(menu_key_from_egui(egui::Key::Escape), None);
    }

    #[test]
    fn zrox_capture_builds_chords() {
        assert_eq!(
            zrox_key_from_egui(egui::Key::K, egui::Modifiers::default()).as_deref(),
            Some("K")
        );
        assert_eq!(
            zrox_key_from_egui(
                egui::Key::K,
                egui::Modifiers {
                    ctrl: true,
                    ..Default::default()
                }
            )
            .as_deref(),
            Some("Ctrl+K")
        );
        assert_eq!(
            zrox_key_from_egui(
                egui::Key::F5,
                egui::Modifiers {
                    shift: true,
                    ..Default::default()
                }
            )
            .as_deref(),
            Some("Shift+F5")
        );
        assert_eq!(
            zrox_key_from_egui(egui::Key::Slash, egui::Modifiers::default()),
            None
        );
        assert_eq!(
            zrox_key_from_egui(egui::Key::F13, egui::Modifiers::default()),
            None
        );
    }
}
