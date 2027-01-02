#![cfg_attr(windows, windows_subsystem = "windows")]

mod actions;
mod dialogs;
mod map;
mod menu;
mod scan;
mod side_panel;
mod state;
mod table;
mod theme;
mod widgets;
mod window;

use std::time::{Duration, Instant};

use eframe::egui::{self, RichText};

use arpwise::settings::{Settings, load_settings, save_settings};

use crate::state::{App, View};
use crate::widgets::{muted, panel_frame};
use crate::window::{
    SPLASH_HEIGHT, SPLASH_MAX, SPLASH_MIN, SPLASH_WIDTH, center_window, resize_window_from_edges,
};

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_messages();

        // Centre the window on screen as soon as it exists.
        if !self.splash_centered {
            self.splash_centered = true;
            center_window(&ctx);
        }

        // Loading screen: a small borderless window, shown at least SPLASH_MIN
        // seconds and until the first scan is done (SPLASH_MAX cap). Then the
        // real window opens, centred on screen.
        if !self.splash_done {
            let t = self.splash_start.elapsed().as_secs_f32();

            if self.splash_closing == 0 && t >= SPLASH_MIN && (!self.scanning || t >= SPLASH_MAX) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(
                    1040.0, 600.0,
                )));
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1280.0, 760.0)));
                self.splash_closing = 14;
            }

            if self.splash_closing > 0 {
                // Blank frames while the window grows. Centring has to wait
                // until it has its new size, so it is done a few frames later
                // (and once more to be safe).
                self.splash_closing -= 1;
                if self.splash_closing == 8 || self.splash_closing == 3 {
                    center_window(&ctx);
                }
                if self.splash_closing == 0 {
                    self.splash_done = true;
                    self.last_scan = Instant::now();
                    ctx.set_zoom_factor(self.settings.ui_scale);
                }
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(self.splash_bg))
                    .show(ui, |_| {});
                ctx.request_repaint_after(Duration::from_millis(25));
                return;
            }

            self.splash(ui, t);
            ctx.request_repaint_after(Duration::from_millis(33));
            return;
        }

        // Keyboard shortcuts.
        let (rescan, find, export) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::F5)
                    || (i.modifiers.command && i.key_pressed(egui::Key::R)),
                i.modifiers.command && i.key_pressed(egui::Key::F),
                i.modifiers.command && i.key_pressed(egui::Key::E),
            )
        });
        if rescan {
            self.start_scan(&ctx);
        }
        if find {
            ctx.memory_mut(|m| m.request_focus(self.search_id));
        }
        if export {
            self.export();
        }

        // Automatic rescan.
        if self.settings.auto_scan_secs > 0 {
            let interval = Duration::from_secs(self.settings.auto_scan_secs);
            if !self.scanning && self.last_scan.elapsed() >= interval {
                self.start_scan(&ctx);
            }
            ctx.request_repaint_after(Duration::from_secs(1));
        }

        let bg = ui.visuals().panel_fill;

        egui::Panel::top("menu")
            .frame(
                egui::Frame::new()
                    .fill(bg)
                    .inner_margin(egui::Margin::symmetric(12, 5)),
            )
            .show(ui, |ui| self.menu_bar(ui, &ctx));

        egui::Panel::top("toolbar")
            .frame(
                egui::Frame::new()
                    .fill(bg)
                    .inner_margin(egui::Margin::symmetric(16, 10)),
            )
            .show(ui, |ui| self.top_bar(ui, &ctx));

        egui::Panel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(bg)
                    .inner_margin(egui::Margin::symmetric(18, 7)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&self.status).color(muted(ui)).small());
                    if ui.available_width() > 300.0 {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(
                                    "F5 Rescanner  ·  Ctrl+F Rechercher  ·  Ctrl+E Exporter",
                                )
                                .color(muted(ui))
                                .small(),
                            );
                        });
                    }
                });
            });

        egui::Panel::right("inspector")
            .exact_size(372.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(bg).inner_margin(egui::Margin {
                left: 0,
                right: 14,
                top: 6,
                bottom: 6,
            }))
            .show(ui, |ui| {
                panel_frame(ui).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    self.side_panel(ui, &ctx);
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(bg).inner_margin(egui::Margin {
                left: 14,
                right: 14,
                top: 6,
                bottom: 6,
            }))
            .show(ui, |ui| {
                panel_frame(ui).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    self.table(ui, &ctx);
                });
            });

        self.dialogs(&ctx);
        self.tool_dialogs(&ctx);
        resize_window_from_edges(&ctx);

        // Remember the chosen view.
        let map_view = self.view == View::Map;
        if map_view != self.settings.map_view {
            self.settings.map_view = map_view;
            if !self.demo {
                save_settings(&self.settings);
            }
        }
    }
}

fn main() -> eframe::Result {
    // Read the demo flag before loading settings: demo mode never touches the
    // user's configuration folder.
    let demo = std::env::var_os("ARPWISE_DEMO").is_some();
    let settings = if demo {
        Settings::default()
    } else {
        load_settings()
    };
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("ArpWise")
        .with_decorations(false)
        .with_icon(
            eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/icon.png"))
                .expect("valid embedded icon"),
        );
    viewport = if settings.show_splash {
        // Splash: borderless loading window at the size laid out by
        // `window::App::splash`; it grows into the main window afterwards.
        viewport
            .with_resizable(false)
            .with_inner_size([SPLASH_WIDTH, SPLASH_HEIGHT])
    } else {
        viewport
            .with_inner_size([1280.0, 760.0])
            .with_min_inner_size([1040.0, 600.0])
    };
    if settings.always_on_top {
        viewport = viewport.with_always_on_top();
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "ArpWise",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
