//! Dialogs: manual tools (Wake-on-LAN, ping/ports) and help windows.

use std::net::Ipv4Addr;
use std::time::Duration;

use eframe::egui::{self, RichText};

use arpwise::tools::{
    COMMON_PORTS, format_ports, parse_ports, ping_command, run_command, scan_ports,
    traceroute_command, wake_on_lan,
};

use crate::state::App;
use crate::widgets::muted;
use crate::window::LOGO_BACKGROUND;

impl App {
    /// Dialogs for the manual tools (Wake-on-LAN, ping/ports on any address)
    /// and the help windows.
    pub(crate) fn tool_dialogs(&mut self, ctx: &egui::Context) {
        let enter = |ui: &egui::Ui, response: &egui::Response| {
            response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
        };

        // Wake-on-LAN by MAC address.
        if let Some(mac) = &mut self.wol_dialog {
            let mut send = false;
            let mut close = false;
            egui::Window::new("Wake-on-LAN")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Adresse MAC de la machine à réveiller :");
                    let response = ui.add(
                        egui::TextEdit::singleline(mac)
                            .hint_text("aa:bb:cc:dd:ee:ff")
                            .desired_width(280.0),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        send = ui.button("Envoyer").clicked() || enter(ui, &response);
                        close = ui.button("Fermer").clicked();
                    });
                });
            let text = mac.clone();
            if send {
                self.status = match wake_on_lan(&text, Ipv4Addr::BROADCAST) {
                    Ok(()) => format!("Paquet Wake-on-LAN envoyé à {text}"),
                    Err(error) => error,
                };
            }
            if close {
                self.wol_dialog = None;
            }
        }

        // Ping / traceroute / ports on any address.
        if let Some(tool) = &mut self.host_dialog {
            let mut choice: Option<u8> = None;
            let mut close = false;
            egui::Window::new("Outils réseau")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Adresse IPv4 :");
                    ui.add(
                        egui::TextEdit::singleline(&mut tool.ip)
                            .hint_text("192.168.1.10")
                            .desired_width(280.0),
                    );
                    ui.add_space(4.0);
                    ui.label("Ports (ex. 22,80,8000-8100) — vide = courants :");
                    ui.add(egui::TextEdit::singleline(&mut tool.ports).desired_width(280.0));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button("Ping").clicked() {
                            choice = Some(0);
                        }
                        if ui.button("Traceroute").clicked() {
                            choice = Some(1);
                        }
                        if ui.button("Ports").clicked() {
                            choice = Some(2);
                        }
                        close = ui.button("Fermer").clicked();
                    });
                });
            let (ip_text, ports_text) = (tool.ip.trim().to_string(), tool.ports.clone());

            if let Some(choice) = choice {
                match ip_text.parse::<Ipv4Addr>() {
                    Err(_) => self.status = format!("Adresse IPv4 invalide : {ip_text}"),
                    Ok(ip) => match choice {
                        0 => {
                            let (program, args) = ping_command(ip);
                            self.spawn_output(ctx, format!("Ping · {ip}"), move || {
                                run_command(program, &args)
                            });
                        }
                        1 => {
                            let (program, args) = traceroute_command(ip);
                            self.spawn_output(ctx, format!("Traceroute · {ip}"), move || {
                                run_command(program, &args)
                            });
                        }
                        _ => {
                            let ports = if ports_text.trim().is_empty() {
                                Ok(COMMON_PORTS.to_vec())
                            } else {
                                parse_ports(&ports_text)
                            };
                            match ports {
                                Ok(ports) => {
                                    self.spawn_output(ctx, format!("Ports · {ip}"), move || {
                                        let open =
                                            scan_ports(ip, &ports, Duration::from_millis(500));
                                        Ok(format_ports(ip, &open, ports.len()))
                                    })
                                }
                                Err(error) => self.status = error,
                            }
                        }
                    },
                }
            }
            if close {
                self.host_dialog = None;
            }
        }

        egui::Window::new("Raccourcis clavier")
            .open(&mut self.show_shortcuts)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                egui::Grid::new("shortcuts")
                    .num_columns(2)
                    .spacing([24.0, 8.0])
                    .show(ui, |ui| {
                        for (keys, text) in [
                            ("F5  ou  Ctrl+R", "Rescanner le réseau"),
                            ("Ctrl+F", "Rechercher"),
                            ("Ctrl+E", "Exporter la liste"),
                            ("Clic droit", "Menu d’actions sur un appareil"),
                            ("Clic sur un titre", "Trier le tableau"),
                        ] {
                            ui.label(RichText::new(keys).strong());
                            ui.label(text);
                            ui.end_row();
                        }
                    });
            });

        egui::Window::new("À propos d’ArpWise")
            .open(&mut self.show_about)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    // The wordmark is white: draw it on a dark brand plate so
                    // it stays readable in the light theme too.
                    let aspect = self.logo.size_vec2().x / self.logo.size_vec2().y;
                    let logo_size = egui::vec2(234.0, 234.0 / aspect);
                    egui::Frame::new()
                        .fill(LOGO_BACKGROUND)
                        .corner_radius(egui::CornerRadius::same(10))
                        .inner_margin(egui::Margin::symmetric(18, 10))
                        .show(ui, |ui| {
                            ui.add(egui::Image::new(egui::load::SizedTexture::new(
                                self.logo.id(),
                                logo_size,
                            )));
                        });
                    ui.add_space(8.0);
                    ui.label(RichText::new("ArpWise").size(20.0).strong());
                    ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
                    ui.add_space(6.0);
                    ui.label("Scanner réseau rapide, sans pilote,");
                    ui.label("pour Windows et Linux.");
                    ui.add_space(6.0);
                    ui.label(format!("Éditeur : {}", env!("CARGO_PKG_AUTHORS")));
                    ui.label(RichText::new("Licence GPL-3.0").color(muted(ui)).small());
                });
            });
    }

    pub(crate) fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(spec) = &mut self.ports_dialog {
            let mut launch = false;
            let mut cancel = false;
            egui::Window::new("Scanner les ports")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Ports (ex. 22,80,8000-8100) — vide = ports courants :");
                    let response = ui.add(egui::TextEdit::singleline(spec).desired_width(280.0));
                    ui.horizontal(|ui| {
                        launch = ui.button("Lancer").clicked()
                            || (response.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                        cancel = ui.button("Annuler").clicked();
                    });
                });

            if cancel {
                self.ports_dialog = None;
            } else if launch {
                let spec = std::mem::take(spec);
                let parsed = if spec.trim().is_empty() {
                    Ok(COMMON_PORTS.to_vec())
                } else {
                    parse_ports(&spec)
                };
                match (parsed, self.selected().map(|r| r.device.ip)) {
                    (Ok(ports), Some(ip)) => {
                        self.ports_dialog = None;
                        self.spawn_output(ctx, format!("Ports · {ip}"), move || {
                            let open = scan_ports(ip, &ports, Duration::from_millis(500));
                            Ok(format_ports(ip, &open, ports.len()))
                        });
                    }
                    (Err(error), _) => {
                        self.status = error;
                        self.ports_dialog = Some(spec);
                    }
                    (_, None) => self.ports_dialog = None,
                }
            }
        }

        let mut close = false;
        if let Some((title, text)) = &self.output {
            egui::Window::new(title.as_str())
                .collapsible(false)
                .default_size([560.0, 380.0])
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(300.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(RichText::new(text).monospace()).selectable(true),
                            );
                        });
                    ui.add_space(6.0);
                    close = ui.button("Fermer").clicked();
                });
        }
        if close {
            self.output = None;
        }
    }
}
