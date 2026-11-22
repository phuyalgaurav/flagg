#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod regions;

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;

use eframe::egui::{self, Color32, RichText};
use regions::RegionDirectory;

type LoadResult = Result<RegionDirectory, String>;

#[derive(Default)]
struct Flagg {
    origin: Option<String>,
    loading: Option<Receiver<LoadResult>>,
    directory: Option<LoadResult>,
}

impl Flagg {
    fn new() -> Self {
        let origin = std::env::var("FLAGG_ROUTING_ORIGIN")
            .ok()
            .filter(|value| !value.is_empty())
            .or_else(|| cfg!(debug_assertions).then(|| "http://127.0.0.1:8081".to_owned()));
        Self {
            origin,
            ..Default::default()
        }
    }

    fn refresh(&mut self, context: egui::Context) {
        let Some(origin) = self.origin.clone() else {
            return;
        };
        let (sender, receiver) = channel();
        match thread::Builder::new()
            .name("relay-directory".into())
            .spawn(move || {
                let _ = sender.send(regions::fetch(&origin));
                context.request_repaint();
            }) {
            Ok(_) => self.loading = Some(receiver),
            Err(_) => self.directory = Some(Err("Could not start the relay check.".to_owned())),
        }
    }
}

impl eframe::App for Flagg {
    fn logic(&mut self, _context: &egui::Context, _frame: &mut eframe::Frame) {
        let Some(receiver) = &self.loading else {
            return;
        };
        match receiver.try_recv() {
            Ok(result) => self.directory = Some(result),
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.directory = Some(Err("The relay check stopped unexpectedly.".to_owned()));
            }
        }
        self.loading = None;
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let palette = Color32::from_rgb(191, 181, 255);
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(20.0);
            ui.label(RichText::new("Flagg").size(32.0).strong().color(palette));
            ui.add_space(12.0);
            ui.heading("Game routing");
            ui.label("Traffic is using your normal connection.");
            ui.add_space(20.0);

            ui.group(|ui| {
                ui.heading("Regional relays");
                ui.label("Agent status shows relay availability.");
                let active = self.loading.is_none() && self.origin.is_some();
                if ui
                    .add_enabled(active, egui::Button::new("Refresh relays"))
                    .clicked()
                {
                    self.refresh(ui.ctx().clone());
                }
                if self.loading.is_some() {
                    ui.spinner();
                } else if self.origin.is_none() {
                    ui.label("Set FLAGG_ROUTING_ORIGIN to view live relays.");
                } else if let Some(result) = &self.directory {
                    match result {
                        Ok(directory) => {
                            for relay in &directory.nodes {
                                ui.horizontal_wrapped(|ui| {
                                    ui.strong(format!("{} · {}", relay.label, relay.id));
                                    ui.label(if relay.agent_reporting {
                                        "Reporting"
                                    } else {
                                        "No recent heartbeat"
                                    });
                                });
                            }
                        }
                        Err(error) => {
                            ui.label(error);
                        }
                    }
                }
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([690.0, 460.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Flagg",
        options,
        Box::new(|context| {
            context.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(Flagg::new()))
        }),
    )
}
