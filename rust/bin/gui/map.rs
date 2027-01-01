//! Radar-style network map: the gateway in the middle, devices around it.

use eframe::egui::{self, Color32, RichText};

use arpwise::labels::get_label;

use crate::state::{App, Tab};
use crate::theme::{accent, bad, good, inv, is_dark, warn};
use crate::widgets::{latency_color, muted};

impl App {
    /// Radar-style map: the router in the middle, devices around it, placed
    /// further out when they answer more slowly.
    pub(crate) fn map(&mut self, ui: &mut egui::Ui, visible: &[usize]) {
        let (response, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::click());
        let rect = response.rect;
        let center = rect.center();
        let radius = (rect.size().min_elem() * 0.5 - 40.0).max(80.0);
        let line = Color32::from_gray(if is_dark() { 0x40 } else { 0xB8 });
        let text_color = ui.visuals().text_color();
        let weak = muted(ui);
        let slow = self.settings.slow_ms;

        for fraction in [0.35, 0.65, 1.0] {
            painter.circle_stroke(center, radius * fraction, egui::Stroke::new(1.0, line));
        }

        // The gateway sits in the middle; everyone else around it.
        let hub = visible
            .iter()
            .copied()
            .find(|&i| Some(self.rows[i].device.ip) == self.gateway);
        let others: Vec<usize> = visible
            .iter()
            .copied()
            .filter(|&i| Some(i) != hub)
            .collect();

        struct Node {
            index: usize,
            pos: egui::Pos2,
        }
        let mut nodes: Vec<Node> = Vec::new();
        let count = others.len().max(1) as f32;
        for (n, &index) in others.iter().enumerate() {
            let row = &self.rows[index];
            let distance = match (row.online, row.device.latency_ms) {
                (false, _) => 1.0,
                (true, None) => 0.85,
                (true, Some(ms)) if ms < slow * 0.4 => 0.38,
                (true, Some(ms)) if ms < slow * 1.6 => 0.68,
                (true, Some(_)) => 0.95,
            };
            let angle = std::f32::consts::TAU * n as f32 / count - std::f32::consts::FRAC_PI_2;
            nodes.push(Node {
                index,
                pos: center + egui::vec2(angle.cos(), angle.sin()) * radius * distance,
            });
        }

        let pointer = response.hover_pos();
        let mut hovered: Option<usize> = None;
        let mut clicked_mac: Option<String> = None;

        for node in &nodes {
            let alpha = if self.rows[node.index].online { 70 } else { 30 };
            painter.line_segment(
                [center, node.pos],
                egui::Stroke::new(
                    1.0,
                    Color32::from_rgba_unmultiplied(line.r(), line.g(), line.b(), alpha),
                ),
            );
        }

        // Hub.
        let hub_row = hub.map(|i| &self.rows[i]);
        painter.circle_filled(center, 22.0, accent());
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            hub_row.map_or("LAN", |r| r.kind.short()),
            egui::FontId::proportional(12.0),
            inv(),
        );
        painter.text(
            center + egui::vec2(0.0, 34.0),
            egui::Align2::CENTER_CENTER,
            hub_row.map_or("Réseau".to_string(), |r| r.device.ip.to_string()),
            egui::FontId::proportional(11.0),
            weak,
        );
        if let (Some(pos), Some(i)) = (pointer, hub) {
            if pos.distance(center) < 22.0 {
                hovered = Some(i);
            }
        }

        for node in &nodes {
            let row = &self.rows[node.index];
            let selected = self.selected_mac.as_deref() == Some(row.device.mac.as_str());
            let color = if row.online {
                latency_color(row.device.latency_ms, slow)
            } else {
                Color32::from_gray(0x6a)
            };

            if pointer.is_some_and(|p| p.distance(node.pos) < 17.0) {
                hovered = Some(node.index);
            }
            if selected || hovered == Some(node.index) {
                painter.circle_stroke(node.pos, 20.0, egui::Stroke::new(2.0, accent()));
            }
            painter.circle_filled(node.pos, 15.0, color);
            painter.text(
                node.pos,
                egui::Align2::CENTER_CENTER,
                row.kind.short(),
                egui::FontId::proportional(9.0),
                inv(),
            );

            let label = get_label(&self.labels, &row.device.mac);
            let name = if !label.is_empty() {
                label.to_string()
            } else if !row.device.hostname.is_empty() {
                row.device.hostname.clone()
            } else {
                row.device.ip.to_string()
            };
            painter.text(
                node.pos + egui::vec2(0.0, 26.0),
                egui::Align2::CENTER_CENTER,
                name,
                egui::FontId::proportional(11.0),
                if row.online { text_color } else { weak },
            );
        }

        if let Some(index) = hovered {
            let row = &self.rows[index];
            let device = &row.device;
            response.clone().on_hover_ui_at_pointer(|ui| {
                ui.label(RichText::new(row.kind.label()).strong());
                ui.label(format!("{}  ·  {}", device.ip, device.mac));
                if !device.vendor.is_empty() {
                    ui.label(&device.vendor);
                }
                if !device.hostname.is_empty() {
                    ui.label(&device.hostname);
                }
                ui.label(if row.online {
                    device
                        .latency_ms
                        .map_or("en ligne".to_string(), |ms| format!("{ms:.0} ms"))
                } else {
                    "hors ligne".to_string()
                });
            });
            if response.clicked() {
                clicked_mac = Some(device.mac.clone());
            }
        }

        // Legend.
        let legend = [
            (good(), format!("< {:.0} ms", slow * 0.4)),
            (warn(), format!("< {:.0} ms", slow * 1.6)),
            (bad(), format!("≥ {:.0} ms", slow * 1.6)),
            (Color32::from_gray(0x6a), "hors ligne".to_string()),
        ];
        for (n, (color, text)) in legend.iter().enumerate() {
            let y = rect.bottom() - 14.0 - 16.0 * (legend.len() - 1 - n) as f32;
            painter.circle_filled(egui::pos2(rect.left() + 14.0, y), 5.0, *color);
            painter.text(
                egui::pos2(rect.left() + 26.0, y),
                egui::Align2::LEFT_CENTER,
                text.as_str(),
                egui::FontId::proportional(11.0),
                weak,
            );
        }

        if let Some(mac) = clicked_mac {
            self.selected_mac = Some(mac);
            self.sync_label_edit();
            self.tab = Tab::Device;
        }
    }
}
