//! Menu bar, window controls and the top toolbar.

use std::sync::atomic::Ordering;

use eframe::egui::{self, RichText};

use arpwise::config::config_dir;
use arpwise::settings::Settings;
use arpwise::vendors::update_vendors;

use crate::state::{App, HostTool, MenuAct, Msg, View};
use crate::theme::{fg, inv};
use crate::widgets::{muted, open_folder};
use crate::window::window_controls;

impl App {
    pub(crate) fn menu_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let before = self.settings.clone();
        let mut act: Option<MenuAct> = None;

        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("Fichier", |ui| {
                if ui.button("Exporter en CSV…").clicked() {
                    act = Some(MenuAct::ExportCsv);
                }
                if ui.button("Exporter en JSON…").clicked() {
                    act = Some(MenuAct::ExportJson);
                }
                ui.add_space(4.0);
                if ui.button("Quitter").clicked() {
                    act = Some(MenuAct::Quit);
                }
            });

            ui.menu_button("Affichage", |ui| {
                ui.radio_value(&mut self.view, View::List, "Liste");
                ui.radio_value(&mut self.view, View::Map, "Carte");
                ui.add_space(4.0);
                ui.radio_value(&mut self.settings.dark_theme, true, "Thème sombre");
                ui.radio_value(&mut self.settings.dark_theme, false, "Thème clair");
                ui.add_space(4.0);
                ui.menu_button("Zoom", |ui| {
                    for scale in [0.85_f32, 1.0, 1.15, 1.3, 1.5] {
                        ui.radio_value(
                            &mut self.settings.ui_scale,
                            scale,
                            format!("{:.0} %", scale * 100.0),
                        );
                    }
                });
                ui.menu_button("Colonnes", |ui| {
                    ui.checkbox(&mut self.settings.col_mac, "Adresse MAC");
                    ui.checkbox(&mut self.settings.col_vendor, "Fabricant");
                    ui.checkbox(&mut self.settings.col_type, "Type");
                    ui.checkbox(&mut self.settings.col_host, "Nom d’hôte");
                    ui.checkbox(&mut self.settings.col_latency, "Latence");
                    ui.checkbox(&mut self.settings.col_label, "Étiquette");
                });
                ui.add_space(4.0);
                ui.checkbox(&mut self.settings.compact, "Lignes compactes");
                ui.checkbox(&mut self.settings.show_offline, "Appareils hors ligne");
                ui.checkbox(&mut self.settings.always_on_top, "Toujours au premier plan");
            });

            ui.menu_button("Outils", |ui| {
                if ui.button("Rescanner le réseau   F5").clicked() {
                    act = Some(MenuAct::Rescan);
                }
                if ui.button("Mettre à jour les fabricants").clicked() {
                    act = Some(MenuAct::UpdateVendors);
                }
                ui.add_space(4.0);
                if ui.button("Réveiller une machine (Wake-on-LAN)…").clicked() {
                    act = Some(MenuAct::WolDialog);
                }
                if ui
                    .button("Ping, traceroute, ports d’une adresse…")
                    .clicked()
                {
                    act = Some(MenuAct::HostTool);
                }
                ui.add_space(4.0);
                if ui.button("Ouvrir le dossier des données").clicked() {
                    act = Some(MenuAct::OpenData);
                }
                if ui.button("Réinitialiser les réglages").clicked() {
                    act = Some(MenuAct::ResetSettings);
                }
            });

            ui.menu_button("Aide", |ui| {
                if ui.button("Raccourcis clavier").clicked() {
                    act = Some(MenuAct::Shortcuts);
                }
                if ui.button("À propos d’ArpWise").clicked() {
                    act = Some(MenuAct::About);
                }
            });

            window_controls(ui, ctx);
        });

        self.settings_changed(ctx, &before);

        match act {
            Some(MenuAct::ExportCsv) => self.export_as(Some("csv")),
            Some(MenuAct::ExportJson) => self.export_as(Some("json")),
            Some(MenuAct::Quit) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Some(MenuAct::Rescan) => self.start_scan(ctx),
            Some(MenuAct::UpdateVendors) => {
                if self.demo {
                    self.status = "Mise à jour indisponible en mode démo.".into();
                } else {
                    self.update_vendors_async(ctx);
                }
            }
            Some(MenuAct::WolDialog) => self.wol_dialog = Some(String::new()),
            Some(MenuAct::HostTool) => {
                self.host_dialog = Some(HostTool {
                    ip: self
                        .selected()
                        .map(|r| r.device.ip.to_string())
                        .unwrap_or_default(),
                    ports: String::new(),
                })
            }
            Some(MenuAct::Shortcuts) => self.show_shortcuts = true,
            Some(MenuAct::About) => self.show_about = true,
            Some(MenuAct::OpenData) => {
                if self.demo {
                    self.status = "Dossier indisponible en mode démo.".into();
                } else {
                    open_folder(&config_dir());
                }
            }
            Some(MenuAct::ResetSettings) => {
                let before = self.settings.clone();
                self.settings = Settings::default();
                self.view = View::List;
                self.settings_changed(ctx, &before);
            }
            None => {}
        }
    }

    pub(crate) fn top_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.add_space(2.0);
            ui.add(egui::Image::new(egui::load::SizedTexture::new(
                self.app_icon.id(),
                egui::vec2(24.0, 24.0),
            )));
            ui.add_space(2.0);
            ui.label(RichText::new("ArpWise").size(18.0).strong());
            ui.add_space(10.0);
            ui.label(RichText::new("Réseau").color(muted(ui)));
            let automatic = self.local.as_ref().map_or_else(
                || "Détection automatique".to_string(),
                |info| format!("Automatique · {}", info.network),
            );
            ui.add(
                egui::TextEdit::singleline(&mut self.network_input)
                    .hint_text(automatic)
                    .desired_width(200.0),
            )
            .on_hover_text("Laissez le champ vide pour détecter le réseau automatiquement.");

            let scan = egui::Button::new(
                RichText::new(if self.scanning {
                    "Analyse…"
                } else {
                    "Scanner"
                })
                .strong()
                .color(inv()),
            )
            .fill(fg())
            .min_size(egui::vec2(98.0, 30.0));
            if ui.add_enabled(!self.scanning, scan).clicked() {
                self.start_scan(ctx);
            }
            if ui
                .add(
                    egui::Button::new("Exporter…")
                        .min_size(egui::vec2(86.0, 30.0)),
                )
                .clicked()
            {
                self.export();
            }
            let vendors = egui::Button::new("Fabricants").min_size(egui::vec2(88.0, 30.0));
            if ui
                .add_enabled(!self.busy && !self.demo, vendors)
                .on_hover_text("Télécharger la base IEEE des fabricants de cartes réseau")
                .clicked()
            {
                self.busy = true;
                self.status = "Téléchargement de la base des fabricants…".into();
                let (tx, ctx) = (self.tx.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let _ = tx.send(Msg::Vendors(update_vendors()));
                    ctx.request_repaint();
                });
            }
        });

        if self.scanning {
            ui.add_space(4.0);
            let total = self.total.load(Ordering::Relaxed).max(1);
            let done = self.done.load(Ordering::Relaxed);
            ui.add(
                egui::ProgressBar::new(done as f32 / total as f32)
                    .text(format!("{done}/{total}"))
                    .desired_height(10.0),
            );
        }
    }
}
