//! Right-hand inspector: device details, network information and settings.

use eframe::egui::{self, RichText};

use arpwise::config::{config_dir, normalize_mac};
use arpwise::labels::save_labels;
use arpwise::settings::Settings;
use arpwise::vendors::has_vendor_database;

use crate::state::{Action, App, Tab, View};
use crate::theme::{bad, good};
use crate::widgets::{field, muted, open_folder, pretty_time, sparkline};

impl App {
    pub(crate) fn side_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.tab, Tab::Device, "Appareil");
            ui.selectable_value(&mut self.tab, Tab::Network, "Réseau");
            ui.selectable_value(&mut self.tab, Tab::Settings, "Réglages");
        });
        ui.add_space(4.0);

        egui::ScrollArea::vertical().show(ui, |ui| match self.tab {
            Tab::Device => self.device_tab(ui, ctx),
            Tab::Network => self.network_tab(ui, ctx),
            Tab::Settings => self.settings_tab(ui, ctx),
        });
    }

    fn device_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(row) = self.selected().cloned() else {
            ui.label(RichText::new("Aucun appareil sélectionné.").color(muted(ui)));
            return;
        };
        let device = row.device.clone();

        ui.horizontal(|ui| {
            ui.label(RichText::new("Appareil").size(14.0).strong());
            let (text, color) = if row.online {
                ("en ligne", good())
            } else {
                ("hors ligne", bad())
            };
            ui.label(RichText::new(format!("● {text}")).color(color));
        });
        ui.add_space(6.0);
        field(ui, "Adresse IP", &device.ip.to_string());
        field(ui, "Adresse MAC", &device.mac);
        field(ui, "Type", row.kind.label());
        field(
            ui,
            "Fabricant",
            if device.vendor.is_empty() {
                "Inconnu"
            } else {
                &device.vendor
            },
        );
        field(
            ui,
            "Nom d’hôte",
            if device.hostname.is_empty() {
                "Inconnu"
            } else {
                &device.hostname
            },
        );
        if row.online {
            field(
                ui,
                "Latence",
                &device
                    .latency_ms
                    .map_or("—".into(), |ms| format!("{ms:.0} ms")),
            );
        }
        if let Some(series) = self.latency_history.get(&device.mac) {
            if series.len() >= 2 {
                sparkline(ui, series);
            }
        }
        field(ui, "Premier passage", &pretty_time(&row.first_seen));
        field(ui, "Dernier passage", &pretty_time(&row.last_seen));

        ui.label(RichText::new("Étiquette").color(muted(ui)).small());
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.label_edit).desired_width(170.0));
            if ui.button("Enregistrer").clicked() {
                self.labels.insert(
                    normalize_mac(&device.mac),
                    self.label_edit.trim().to_string(),
                );
                self.status = if self.demo {
                    "Étiquette enregistrée (démo)".into()
                } else {
                    match save_labels(&self.labels) {
                        Ok(()) => "Étiquette enregistrée".into(),
                        Err(error) => error,
                    }
                };
            }
        });

        ui.add_space(10.0);
        ui.label(RichText::new("Actions").color(muted(ui)).small());
        let width = ui.available_width();
        let entries = [
            (Action::Ping, "Ping", !self.busy),
            (Action::Traceroute, "Traceroute", !self.busy),
            (Action::Ports, "Scanner les ports…", !self.busy),
            (Action::Browser, "Ouvrir dans le navigateur", true),
            (Action::Wake, "Réveiller (Wake-on-LAN)", true),
            (Action::CopyIp, "Copier l’IP", true),
            (Action::CopyMac, "Copier la MAC", true),
        ];
        for (action, text, enabled) in entries {
            let button = egui::Button::new(text).min_size(egui::vec2(width, 30.0));
            if ui.add_enabled(enabled, button).clicked() {
                self.do_action(ctx, action, &device);
            }
        }
    }

    fn network_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.label(RichText::new("Réseau local").size(14.0).strong());
        ui.add_space(6.0);
        match &self.local {
            Some(local) => {
                field(ui, "Interface", &local.interface);
                field(ui, "IP locale", &local.ip.to_string());
                field(ui, "Masque", &local.netmask.to_string());
                field(ui, "Sous-réseau", &local.network.to_string());
            }
            None => {
                ui.label(RichText::new("Aucun réseau local détecté.").color(muted(ui)));
            }
        }

        ui.add_space(8.0);
        ui.label(RichText::new("Connexion Internet").size(14.0).strong());
        ui.add_space(6.0);
        match &self.public {
            None if self.public_loading => {
                ui.label(RichText::new("Chargement…").color(muted(ui)));
            }
            None => {
                ui.label(
                    RichText::new("Cliquez sur « Actualiser » pour interroger ipapi.co.")
                        .color(muted(ui)),
                );
            }
            Some(Err(error)) => {
                ui.label(RichText::new(error).color(muted(ui)));
            }
            Some(Ok(info)) => {
                field(ui, "IP publique", &info.ip);
                field(ui, "Localisation", &info.location());
                field(
                    ui,
                    "Latitude / longitude",
                    &format!("{}, {}", info.latitude, info.longitude),
                );
                field(ui, "Opérateur / organisation", &info.organization);
                field(ui, "ASN", &info.asn);
                field(ui, "Fuseau horaire", &info.timezone);
            }
        }

        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    !self.public_loading && !self.demo,
                    egui::Button::new("Actualiser"),
                )
                .clicked()
            {
                self.refresh_public(ctx);
            }
            let map_url = match &self.public {
                Some(Ok(info)) => info.map_url(),
                _ => None,
            };
            if ui
                .add_enabled(map_url.is_some(), egui::Button::new("Carte"))
                .clicked()
            {
                if let Some(url) = map_url {
                    ctx.open_url(egui::OpenUrl::new_tab(url));
                }
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new("La géolocalisation IP est approximative et concerne l’IP publique.")
                .color(muted(ui))
                .small(),
        );
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.label(RichText::new("Réglages").size(15.0).strong());
        ui.add_space(6.0);

        let before = self.settings.clone();

        egui::CollapsingHeader::new("Apparence")
            .default_open(true)
            .show(ui, |ui| {
                ui.label(RichText::new("Thème").color(muted(ui)).small());
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.settings.dark_theme, true, "Sombre");
                    ui.selectable_value(&mut self.settings.dark_theme, false, "Clair");
                });
                ui.add_space(6.0);

                ui.label(
                    RichText::new("Zoom de l’interface")
                        .color(muted(ui))
                        .small(),
                );
                ui.add(
                    egui::Slider::new(&mut self.settings.ui_scale, 0.8..=1.6)
                        .custom_formatter(|v, _| format!("{:.0} %", v * 100.0))
                        .step_by(0.05),
                );
                ui.add_space(4.0);
                ui.checkbox(&mut self.settings.compact, "Lignes compactes");
                ui.checkbox(
                    &mut self.settings.show_offline,
                    "Afficher les appareils hors ligne",
                );
                ui.checkbox(&mut self.settings.always_on_top, "Toujours au premier plan");
            });

        egui::CollapsingHeader::new("Analyse")
            .default_open(true)
            .show(ui, |ui| {
                ui.label(RichText::new("Scan automatique").color(muted(ui)).small());
                egui::ComboBox::from_id_salt("auto_scan")
                    .selected_text(match self.settings.auto_scan_secs {
                        0 => "Désactivé".to_string(),
                        s if s < 60 => format!("Toutes les {s} s"),
                        s => format!("Toutes les {} min", s / 60),
                    })
                    .show_ui(ui, |ui| {
                        for (secs, text) in [
                            (0, "Désactivé"),
                            (30, "Toutes les 30 s"),
                            (60, "Toutes les minutes"),
                            (300, "Toutes les 5 minutes"),
                            (900, "Toutes les 15 minutes"),
                        ] {
                            ui.selectable_value(&mut self.settings.auto_scan_secs, secs, text);
                        }
                    });
                ui.add_space(6.0);

                ui.label(
                    RichText::new("Délai de réponse du ping")
                        .color(muted(ui))
                        .small(),
                );
                ui.add(
                    egui::Slider::new(&mut self.settings.ping_timeout, 0.3..=3.0)
                        .custom_formatter(|v, _| format!("{v:.1} s"))
                        .step_by(0.1),
                );
                ui.add_space(4.0);

                ui.label(
                    RichText::new("Seuil « appareil lent »")
                        .color(muted(ui))
                        .small(),
                );
                ui.add(
                    egui::Slider::new(&mut self.settings.slow_ms, 10.0..=300.0)
                        .custom_formatter(|v, _| format!("{v:.0} ms"))
                        .step_by(5.0),
                );
                ui.add_space(4.0);

                ui.checkbox(&mut self.settings.scan_on_start, "Scanner au démarrage");
                ui.checkbox(
                    &mut self.settings.show_splash,
                    "Écran de chargement (5 s min.)",
                )
                .on_hover_text("Pris en compte au prochain lancement");
            });

        egui::CollapsingHeader::new("Colonnes du tableau").show(ui, |ui| {
            ui.checkbox(&mut self.settings.col_mac, "Adresse MAC");
            ui.checkbox(&mut self.settings.col_vendor, "Fabricant");
            ui.checkbox(&mut self.settings.col_type, "Type");
            ui.checkbox(&mut self.settings.col_host, "Nom d’hôte");
            ui.checkbox(&mut self.settings.col_latency, "Latence");
            ui.checkbox(&mut self.settings.col_label, "Étiquette");
        });

        egui::CollapsingHeader::new("Données").show(ui, |ui| {
            let shown = if self.demo {
                "%APPDATA%\\ArpWise".to_string()
            } else {
                config_dir().display().to_string()
            };
            ui.add(egui::Label::new(shown).selectable(true).wrap());
            let vendor_status = if self.demo {
                "Base des fabricants : absente (mode démo)"
            } else if has_vendor_database() {
                "Base des fabricants : installée"
            } else {
                "Base des fabricants : absente (bouton « Fabricants »)"
            };
            ui.label(RichText::new(vendor_status).color(muted(ui)).small());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!self.demo, egui::Button::new("Ouvrir le dossier"))
                    .clicked()
                {
                    open_folder(&config_dir());
                }
                if ui.button("Réinitialiser").clicked() {
                    self.settings = Settings::default();
                    self.view = View::List;
                }
            });
        });

        egui::CollapsingHeader::new("À propos").show(ui, |ui| {
            ui.label(format!(
                "ArpWise {} · Éditeur : {}",
                env!("CARGO_PKG_VERSION"),
                env!("CARGO_PKG_AUTHORS")
            ));
            if ui.button("Détails…").clicked() {
                self.show_about = true;
            }
        });

        self.settings_changed(ctx, &before);
    }
}
