//! Ventana independiente con el progreso de preparación de pipelines.
//!
//! La abre el vigilante (`--wait-pipelines`) cuando el juego cierra para
//! preparar los pipelines de la primera partida. Es un proceso aparte para que
//! siga funcionando aunque el lanzador se haya cerrado al jugar.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Layout, RichText};
use launcher_core::{i18n, pipelines};

use crate::theme;

const TAIL_PENDING: usize = 256 * 1024;

pub fn run(port_dir: PathBuf, run_pid: u32) -> eframe::Result {
    let settings = launcher_core::settings::Settings::load();
    let lang = std::env::var("VICTORY_LAUNCHER_LANG")
        .ok()
        .map(|code| i18n::from_code(&code))
        .unwrap_or_else(|| i18n::from_code(&settings.lang));
    i18n::set(lang);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([520.0, 300.0])
            .with_min_inner_size([440.0, 260.0])
            .with_resizable(false)
            .with_always_on_top()
            .with_title(i18n::tr("Preparando pipelines")),
        ..Default::default()
    };
    eframe::run_native(
        i18n::tr("Preparando pipelines"),
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(ProgressApp::new(port_dir, run_pid)))
        }),
    )
}

struct ProgressApp {
    tracker: pipelines::LogTracker,
    pending: String,
    run_pid: u32,
    progress: Option<pipelines::Progress>,
    made: Option<u64>,
    finished_at: Option<Instant>,
    interrupted: bool,
}

impl ProgressApp {
    fn new(port_dir: PathBuf, run_pid: u32) -> Self {
        Self {
            tracker: pipelines::LogTracker::from_start(&port_dir),
            pending: String::new(),
            run_pid,
            progress: None,
            made: None,
            finished_at: None,
            interrupted: false,
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let chunk = self.tracker.poll();
        if !chunk.is_empty() {
            self.ingest(&chunk);
        }
        self.tick(pipelines::process_is_run(self.run_pid));

        if self.finished_at.is_some() {
            ctx.request_repaint_after(Duration::from_millis(200));
        } else {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }

    /// Procesa un trozo nuevo del log, conservando la última línea incompleta.
    fn ingest(&mut self, chunk: &str) {
        self.pending.push_str(chunk);
        if self.pending.len() > TAIL_PENDING {
            let cut = self.pending.len() - TAIL_PENDING;
            let cut = self
                .pending
                .char_indices()
                .find(|(index, _)| *index >= cut)
                .map(|(index, _)| index)
                .unwrap_or(0);
            self.pending.drain(..cut);
        }
        if let Some(progress) = pipelines::last_progress(&self.pending) {
            self.progress = Some(match self.progress {
                Some(old) if old.total == progress.total => pipelines::Progress {
                    done: old.done.max(progress.done),
                    ..progress
                },
                _ => progress,
            });
        }
        if let Some(made) = pipelines::last_made(&self.pending) {
            self.made = Some(made);
            self.finished_at.get_or_insert(Instant::now());
        }
        // Conserva solo la línea incompleta para la siguiente lectura.
        if let Some(end) = self.pending.rfind('\n') {
            self.pending.drain(..=end);
        }
    }

    fn tick(&mut self, run_alive: bool) {
        if self.finished_at.is_none() && !run_alive {
            self.interrupted = true;
            self.finished_at = Some(Instant::now());
        }
    }

    fn eta(&self) -> Option<u64> {
        self.progress.map(|progress| progress.eta_seconds())
    }
}

impl eframe::App for ProgressApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll(ctx);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::symmetric(26, 22)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(i18n::tr("Preparando pipelines"))
                            .size(theme::TITLE)
                            .strong()
                            .color(theme::TEXT),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.progress.is_some() {
                            let seconds = self
                                .progress
                                .map(|progress| progress.seconds)
                                .unwrap_or(0);
                            ui.label(
                                RichText::new(format!(
                                    "{} {}",
                                    i18n::tr("tiempo"),
                                    human_duration(seconds)
                                ))
                                .size(theme::NOTE)
                                .color(theme::MUTED),
                            );
                        }
                    });
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(i18n::tr(
                        "El juego cerró para preparar los pipelines de la primera partida.",
                    ))
                    .size(theme::BODY)
                    .color(theme::MUTED),
                );
                ui.add_space(16.0);

                if self.interrupted {
                    ui.label(
                        RichText::new(format!(
                            "{} {}",
                            theme::ICON_WARN,
                            i18n::tr(
                                "La preparación se interrumpió. Se reanudará en el próximo arranque."
                            )
                        ))
                        .size(theme::BODY)
                        .color(theme::WARN),
                    );
                } else if self.finished_at.is_some() {
                    let done = self
                        .made
                        .or_else(|| self.progress.map(|progress| progress.done))
                        .unwrap_or(0);
                    let total = self
                        .progress
                        .map(|progress| progress.total)
                        .unwrap_or(done);
                    ui.add(
                        egui::ProgressBar::new(1.0)
                            .desired_width(ui.available_width())
                            .show_percentage()
                            .animate(false),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!(
                            "{} {}",
                            theme::ICON_CHECK,
                            i18n::tr("Listo. Abriendo el juego…"),
                        ))
                        .size(theme::BODY)
                        .color(theme::OK),
                    );
                    ui.label(
                        RichText::new(i18n::tr_args(
                            "{} de {} pipelines preparados",
                            &[&done, &total],
                        ))
                        .size(theme::NOTE)
                        .color(theme::MUTED),
                    );
                } else if let Some(progress) = self.progress {
                    ui.add(
                        egui::ProgressBar::new(progress.fraction())
                            .desired_width(ui.available_width())
                            .show_percentage()
                            .animate(true),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.monospace(
                            RichText::new(format!("{} / {}", progress.done, progress.total))
                                .size(theme::MONO)
                                .color(theme::TEXT),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let rate = progress.per_second();
                            if rate > 0.0 {
                                ui.label(
                                    RichText::new(format!(
                                        "{:.0} {}",
                                        rate,
                                        i18n::tr("pipelines/s")
                                    ))
                                    .size(theme::NOTE)
                                    .color(theme::MUTED),
                                );
                            }
                        });
                    });
                    if let Some(eta) = self.eta() {
                        if eta > 0 {
                            ui.label(
                                RichText::new(i18n::tr_args(
                                    "Quedan ~{}",
                                    &[&human_duration(eta)],
                                ))
                                .size(theme::NOTE)
                                .color(theme::MUTED),
                            );
                        }
                    }
                } else {
                    ui.add(egui::ProgressBar::new(0.0).desired_width(ui.available_width()));
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(
                            RichText::new(i18n::tr(
                                "Esperando el primer avance del compilador…",
                            ))
                            .size(theme::BODY)
                            .color(theme::MUTED),
                        );
                    });
                }

                ui.add_space(14.0);
                ui.label(
                    RichText::new(i18n::tr(
                        "Puedes cerrar esta ventana; la preparación sigue en segundo plano.",
                    ))
                    .size(theme::NOTE)
                    .color(theme::MUTED),
                );

                if self.finished_at.is_some() {
                    if let Some(finished) = self.finished_at {
                        if finished.elapsed() > Duration::from_secs(6) {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                }
            });
    }
}

fn human_duration(seconds: u64) -> String {
    if seconds < 60 {
        format!("{seconds} s")
    } else if seconds < 3600 {
        format!("{} min {} s", seconds / 60, seconds % 60)
    } else {
        format!("{} h {} min", seconds / 3600, (seconds % 3600) / 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> ProgressApp {
        ProgressApp::new(PathBuf::from("/tmp/victory-progress-test"), 1)
    }

    #[test]
    fn initial_readiness_does_not_finish() {
        let mut app = app();
        app.ingest(
            "2743 of 2743 native pipelines on disk\n\
             0 made in 3 s (0 have no host pipeline, 0 ended their process)\n",
        );
        assert!(app.progress.is_none());
        assert!(app.finished_at.is_none());
        app.tick(true);
        assert!(app.finished_at.is_none());
    }

    #[test]
    fn progress_and_final_made_line_finish() {
        let mut app = app();
        app.ingest("1 of 100, 4 s\n");
        assert_eq!(app.progress.unwrap().done, 1);
        app.ingest("100 of 100, 50 s\n100 made in 50 s (0 ended their process)\n");
        let progress = app.progress.unwrap();
        assert_eq!((progress.done, progress.total), (100, 100));
        assert_eq!(app.made, Some(100));
        assert!(app.finished_at.is_some());
        assert!(!app.interrupted);
    }

    #[test]
    fn split_lines_are_joined() {
        let mut app = app();
        app.ingest("53 of 100,");
        assert!(app.progress.is_none());
        app.ingest(" 30 s\n");
        assert_eq!(app.progress.unwrap().done, 53);
    }

    #[test]
    fn run_death_before_finish_is_interrupted() {
        let mut app = app();
        app.ingest("53 of 100, 30 s\n");
        app.tick(false);
        assert!(app.interrupted);
        assert!(app.finished_at.is_some());
    }
}
