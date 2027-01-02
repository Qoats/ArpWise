//! Device list: statistics cards, filters, sortable table and context menu.

use eframe::egui::{self, RichText};
use egui_extras::{Column, TableBuilder};

use arpwise::Device;
use arpwise::devicetype::DeviceType;
use arpwise::labels::get_label;

use crate::state::{Action, App, Filter, Row, SortBy, Tab, View};
use crate::theme::{accent, fg, good, inv, warn};
use crate::widgets::{
    card, latency_color, muted, pill, segmented_frame, type_color,
};

impl App {
    fn stats(&self, ui: &mut egui::Ui) {
        let online: Vec<&Row> = self.rows.iter().filter(|r| r.online).collect();
        let offline = self.rows.len() - online.len();
        let latencies: Vec<f64> = online.iter().filter_map(|r| r.device.latency_ms).collect();
        let average = if latencies.is_empty() {
            "—".to_string()
        } else {
            format!(
                "{:.0} ms",
                latencies.iter().sum::<f64>() / latencies.len() as f64
            )
        };

        let gap = 10.0;
        let width = ((ui.available_width() - 3.0 * gap) / 4.0).max(120.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            card(ui, width, "En ligne", &online.len().to_string(), good());
            card(
                ui,
                width,
                "Nouveaux",
                &self.new_macs.len().to_string(),
                warn(),
            );
            card(ui, width, "Hors ligne", &offline.to_string(), muted(ui));
            card(ui, width, "Latence moyenne", &average, accent());
        });
    }

    pub(crate) fn table(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.stats(ui);
        ui.add_space(14.0);

        let visible = self.visible();
        let count = if visible.len() == self.rows.len() {
            format!(
                "{} appareil{}",
                visible.len(),
                if visible.len() > 1 { "s" } else { "" }
            )
        } else {
            format!("{} sur {} appareils", visible.len(), self.rows.len())
        };

        ui.horizontal(|ui| {
            ui.label(RichText::new("Appareils").size(15.0).strong());
            ui.add_space(2.0);
            ui.label(RichText::new(count).color(muted(ui)).small());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                segmented_frame().show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    ui.with_layout(
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.selectable_value(&mut self.view, View::List, "Liste");
                            ui.selectable_value(&mut self.view, View::Map, "Carte");
                        },
                    );
                });
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .id(self.search_id)
                        .hint_text("Rechercher IP, MAC, hôte…")
                        .desired_width(210.0),
                )
                .on_hover_text("Ctrl+F");
            });
        });
        ui.add_space(8.0);

        let slow_label = format!("Lents (≥ {:.0} ms)", self.settings.slow_ms);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            for (filter, text) in [
                (Filter::All, "Tous"),
                (Filter::New, "Nouveaux"),
                (Filter::Slow, slow_label.as_str()),
                (Filter::NoPing, "Sans réponse au ping"),
            ] {
                ui.selectable_value(&mut self.filter, filter, text);
            }
            egui::ComboBox::from_id_salt("type_filter")
                .selected_text(self.type_filter.map_or("Tous les types", |k| k.label()))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.type_filter, None, "Tous les types");
                    for kind in [
                        DeviceType::Router,
                        DeviceType::NetworkGear,
                        DeviceType::Computer,
                        DeviceType::Mobile,
                        DeviceType::Printer,
                        DeviceType::Media,
                        DeviceType::Iot,
                        DeviceType::Unknown,
                    ] {
                        ui.selectable_value(&mut self.type_filter, Some(kind), kind.label());
                    }
                });
        });
        ui.add_space(8.0);

        if visible.is_empty() {
            ui.add_space(64.0);
            ui.vertical_centered(|ui| {
                if self.scanning {
                    ui.label(RichText::new("Analyse du réseau en cours…").size(17.0));
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Les appareils apparaîtront au fur et à mesure.")
                            .color(muted(ui)),
                    );
                } else if self.rows.is_empty() {
                    ui.label(
                        RichText::new("Aucun appareil détecté")
                            .size(19.0)
                            .strong(),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Vérifiez le sous-réseau puis lancez une analyse.")
                            .color(muted(ui)),
                    );
                    ui.add_space(14.0);
                    let scan = egui::Button::new(
                        RichText::new("Lancer une analyse").strong().color(inv()),
                    )
                    .fill(fg())
                    .min_size(egui::vec2(180.0, 32.0));
                    if ui.add(scan).clicked() {
                        self.start_scan(ctx);
                    }
                } else {
                    ui.label(RichText::new("Aucun résultat").size(19.0).strong());
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Aucun appareil ne correspond aux filtres ou à la recherche.")
                            .color(muted(ui)),
                    );
                    ui.add_space(14.0);
                    if ui.button("Réinitialiser les filtres").clicked() {
                        self.filter = Filter::All;
                        self.type_filter = None;
                        self.search.clear();
                    }
                }
            });
            return;
        }

        if self.view == View::Map {
            self.map(ui, &visible);
            return;
        }

        let mut clicked: Option<String> = None;
        let mut sort_request: Option<SortBy> = None;
        let mut pending: Option<(Action, Device)> = None;

        let st = self.settings.clone();
        let row_height = if st.compact { 25.0 } else { 34.0 };
        let slow = st.slow_ms;

        let mut cols: Vec<(SortBy, &str, Column)> =
            vec![(SortBy::Ip, "Adresse IP", Column::auto().at_least(100.0))];
        if st.col_mac {
            cols.push((SortBy::Mac, "Adresse MAC", Column::auto().at_least(135.0)));
        }
        if st.col_vendor {
            cols.push((
                SortBy::Vendor,
                "Fabricant",
                Column::initial(110.0).at_least(60.0).clip(true),
            ));
        }
        if st.col_type {
            cols.push((SortBy::Type, "Type", Column::auto().at_least(90.0)));
        }
        if st.col_host {
            cols.push((
                SortBy::Host,
                "Nom d’hôte",
                Column::initial(120.0).at_least(60.0).clip(true),
            ));
        }
        if st.col_latency {
            cols.push((SortBy::Latency, "Latence", Column::auto().at_least(80.0)));
        }
        if st.col_label {
            cols.push((
                SortBy::Label,
                "Étiquette",
                Column::initial(90.0).at_least(60.0).clip(true),
            ));
        }
        cols.push((SortBy::Status, "", Column::remainder().at_least(64.0)));

        let mut builder = TableBuilder::new(ui)
            .striped(true)
            .sense(egui::Sense::click())
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center));
        for (_, _, column) in &cols {
            builder = builder.column(*column);
        }

        builder
            .header(30.0, |mut header| {
                for (column, title, _) in &cols {
                    header.col(|ui| {
                        let arrow = if self.sort == *column {
                            if self.sort_desc { " ▼" } else { " ▲" }
                        } else {
                            ""
                        };
                        let text = RichText::new(format!("{}{arrow}", title.to_uppercase()))
                            .strong()
                            .color(muted(ui))
                            .size(10.5);
                        if ui
                            .add(egui::Label::new(text).sense(egui::Sense::click()))
                            .clicked()
                        {
                            sort_request = Some(*column);
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(row_height, visible.len(), |mut row| {
                    let item = &self.rows[visible[row.index()]];
                    let device = &item.device;
                    row.set_selected(self.selected_mac.as_deref() == Some(device.mac.as_str()));

                    let dim = |ui: &egui::Ui, text: &str| {
                        let color = if item.online {
                            ui.visuals().text_color()
                        } else {
                            muted(ui)
                        };
                        RichText::new(text).color(color)
                    };

                    for (column, _, _) in &cols {
                        row.col(|ui| match *column {
                            SortBy::Ip => {
                                ui.label(dim(ui, &device.ip.to_string()).monospace());
                            }
                            SortBy::Mac => {
                                ui.label(dim(ui, &device.mac).monospace());
                            }
                            SortBy::Vendor => {
                                ui.label(dim(ui, &device.vendor));
                            }
                            SortBy::Type => {
                                let color = if item.online {
                                    type_color(item.kind)
                                } else {
                                    muted(ui)
                                };
                                ui.label(RichText::new(item.kind.label()).color(color));
                            }
                            SortBy::Host => {
                                let host = if device.hostname.is_empty() {
                                    "—"
                                } else {
                                    &device.hostname
                                };
                                ui.label(dim(ui, host));
                            }
                            SortBy::Latency => {
                                if item.online {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        ui.label(
                                            RichText::new("●")
                                                .color(latency_color(device.latency_ms, slow)),
                                        );
                                        ui.label(
                                            device.latency_ms.map_or("—".to_string(), |ms| {
                                                format!("{ms:.0} ms")
                                            }),
                                        );
                                    });
                                } else {
                                    ui.label(RichText::new("hors ligne").color(muted(ui)));
                                }
                            }
                            SortBy::Label => {
                                ui.label(get_label(&self.labels, &device.mac));
                            }
                            SortBy::Status => {
                                if self.is_new(device) {
                                    pill(ui, "NOUVEAU", warn());
                                }
                            }
                        });
                    }

                    let response = row.response();
                    if response.clicked() || response.secondary_clicked() {
                        clicked = Some(device.mac.clone());
                    }
                    response.context_menu(|ui| {
                        let entries = [
                            (Action::CopyIp, "Copier l’IP"),
                            (Action::CopyMac, "Copier la MAC"),
                            (Action::Ping, "Ping"),
                            (Action::Traceroute, "Traceroute"),
                            (Action::Ports, "Scanner les ports…"),
                            (Action::Browser, "Ouvrir dans le navigateur"),
                            (Action::Wake, "Réveiller (Wake-on-LAN)"),
                        ];
                        for (action, text) in entries {
                            if ui.button(text).clicked() {
                                pending = Some((action, device.clone()));
                                ui.close();
                            }
                        }
                    });
                });
            });

        if let Some(column) = sort_request {
            if self.sort == column {
                self.sort_desc = !self.sort_desc;
            } else {
                self.sort = column;
                self.sort_desc = false;
            }
        }
        if let Some(mac) = clicked {
            self.selected_mac = Some(mac);
            self.sync_label_edit();
            self.tab = Tab::Device;
        }
        if let Some((action, device)) = pending {
            self.selected_mac = Some(device.mac.clone());
            self.sync_label_edit();
            self.do_action(ctx, action, &device);
        }
    }
}
