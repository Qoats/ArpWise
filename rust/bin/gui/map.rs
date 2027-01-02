//! Radar-style network map: the gateway in the middle, devices around it.

use eframe::egui::{self, Color32, RichText};

use arpwise::labels::get_label;

use crate::state::{App, Tab};
use crate::theme::{accent, bad, border_soft, good, inv, is_dark, surface, warn};
use crate::widgets::{latency_color, muted};

impl App {
    /// Radar-style map: the router in the middle, devices around it, placed
    /// further out when they answer more slowly.
    pub(crate) fn map(&mut self, ui: &mut egui::Ui, visible: &[usize]) {
        let (response, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::click());
        let rect = response.rect;
        let center = rect.center();
        let radius = (rect.size().min_elem() * 0.5 - 40.0).max(80.0);
        let line = Color32::from_gray(if is_dark() { 0x2c } else { 0xd2 });
        let text_color = ui.visuals().text_color();
        let weak = muted(ui);
        let slow = self.settings.slow_ms;

        for fraction in [0.32, 0.56, 0.8, 1.0] {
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
                (true, Some(ms)) if ms < slow * 0.4 => 0.48,
                (true, Some(ms)) if ms < slow * 1.6 => 0.74,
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
        let hub_selected = hub_row.is_some_and(|row| {
            self.selected_mac.as_deref() == Some(row.device.mac.as_str())
        });
        if hub_selected || hovered == hub {
            painter.circle_stroke(center, 30.0, egui::Stroke::new(2.0, accent()));
        }
        painter.circle_filled(center, 28.0, surface());
        painter.circle_filled(center, 23.0, accent());
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            hub_row.map_or("LAN", |r| r.kind.short()),
            egui::FontId::proportional(12.0),
            inv(),
        );
        let hub_ip = hub_row.map_or("Réseau".to_string(), |r| r.device.ip.to_string());
        let hub_label_w = hub_ip.chars().count() as f32 * 6.0 + 12.0;
        if let (Some(pos), Some(i)) = (pointer, hub) {
            if pos.distance(center) < 23.0 {
                hovered = Some(i);
            }
        }

        for node in &nodes {
            let row = &self.rows[node.index];
            let selected = self.selected_mac.as_deref() == Some(row.device.mac.as_str());
            let color = if row.online {
                latency_color(row.device.latency_ms, slow)
            } else {
                Color32::from_gray(if is_dark() { 0x5a } else { 0x9c })
            };

            if pointer.is_some_and(|p| p.distance(node.pos) < 18.0) {
                hovered = Some(node.index);
            }
            if selected || hovered == Some(node.index) {
                painter.circle_stroke(node.pos, 21.0, egui::Stroke::new(2.0, accent()));
            }
            painter.circle_filled(node.pos, 18.0, surface());
            painter.circle_filled(node.pos, 15.5, color);
            painter.text(
                node.pos,
                egui::Align2::CENTER_CENTER,
                row.kind.short(),
                egui::FontId::proportional(9.0),
                inv(),
            );
        }

        // Labels are drawn after all nodes so their chips sit above the links.
        for node in &nodes {
            let row = &self.rows[node.index];
            let label = get_label(&self.labels, &row.device.mac);
            let name = if !label.is_empty() {
                label.to_string()
            } else if !row.device.hostname.is_empty() {
                row.device.hostname.clone()
            } else {
                row.device.ip.to_string()
            };
            let label_pos = node.pos + egui::vec2(0.0, 28.0);
            let label_w = name.chars().count() as f32 * 5.9 + 12.0;
            let label_rect = egui::Rect::from_center_size(
                label_pos,
                egui::vec2(label_w, 17.0),
            );
            painter.rect_filled(label_rect, 7.0, surface());
            painter.rect_stroke(
                label_rect,
                7.0,
                egui::Stroke::new(1.0, border_soft()),
                egui::StrokeKind::Inside,
            );
            painter.text(
                label_pos,
                egui::Align2::CENTER_CENTER,
                name,
                egui::FontId::proportional(11.0),
                if row.online { text_color } else { weak },
            );
        }

        // The gateway address stays on top so it remains readable when the
        // inner ring is crowded.
        let hub_label = egui::Rect::from_center_size(
            center + egui::vec2(0.0, 39.0),
            egui::vec2(hub_label_w, 18.0),
        );
        painter.rect_filled(hub_label, 7.0, surface());
        painter.rect_stroke(
            hub_label,
            7.0,
            egui::Stroke::new(1.0, border_soft()),
            egui::StrokeKind::Inside,
        );
        painter.text(
            center + egui::vec2(0.0, 39.0),
            egui::Align2::CENTER_CENTER,
            hub_ip,
            egui::FontId::proportional(11.0),
            weak,
        );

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

        // Legend in a compact floating card.
        let legend = [
            (good(), format!("< {:.0} ms", slow * 0.4)),
            (warn(), format!("< {:.0} ms", slow * 1.6)),
            (bad(), format!("≥ {:.0} ms", slow * 1.6)),
            (Color32::from_gray(if is_dark() { 0x5a } else { 0x9c }), "hors ligne".to_string()),
        ];
        let legend_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 10.0, rect.bottom() - 88.0),
            egui::vec2(126.0, 78.0),
        );
        painter.rect_filled(legend_rect, 10.0, surface());
        painter.rect_stroke(
            legend_rect,
            10.0,
            egui::Stroke::new(1.0, border_soft()),
            egui::StrokeKind::Inside,
        );
        for (n, (color, text)) in legend.iter().enumerate() {
            let y = legend_rect.top() + 14.0 + 15.5 * n as f32;
            painter.circle_filled(egui::pos2(legend_rect.left() + 14.0, y), 4.0, *color);
            painter.text(
                egui::pos2(legend_rect.left() + 25.0, y),
                egui::Align2::LEFT_CENTER,
                text.as_str(),
                egui::FontId::proportional(10.5),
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
