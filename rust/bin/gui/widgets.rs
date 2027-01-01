//! Small reusable drawing helpers shared by the GUI views.

use eframe::egui::{self, Color32, RichText};

use arpwise::devicetype::DeviceType;

use crate::theme::{accent, bad, fg, good, warn};

pub(crate) fn type_color(kind: DeviceType) -> Color32 {
    if kind == DeviceType::Unknown {
        bad()
    } else {
        fg()
    }
}

/// A small latency graph for one device.
pub(crate) fn sparkline(ui: &mut egui::Ui, series: &[f64]) {
    let min = series.iter().cloned().fold(f64::MAX, f64::min);
    let max = series.iter().cloned().fold(f64::MIN, f64::max);
    let avg = series.iter().sum::<f64>() / series.len() as f64;

    ui.label(
        RichText::new("Latence (cette session)")
            .color(muted(ui))
            .small(),
    );
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 46.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, ui.visuals().extreme_bg_color);

    let span = (max - min).max(1.0);
    let points: Vec<egui::Pos2> = series
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = rect.left() + 4.0 + (rect.width() - 8.0) * i as f32 / (series.len() - 1) as f32;
            let y = rect.bottom() - 4.0 - (rect.height() - 8.0) * ((v - min) / span) as f32;
            egui::pos2(x, y)
        })
        .collect();
    painter.add(egui::Shape::line(points, egui::Stroke::new(1.5, accent())));
    ui.label(
        RichText::new(format!(
            "min {min:.0} · moy {avg:.0} · max {max:.0} ms · {} mesures",
            series.len()
        ))
        .color(muted(ui))
        .small(),
    );
    ui.add_space(6.0);
}

pub(crate) fn muted(ui: &egui::Ui) -> Color32 {
    ui.visuals().weak_text_color()
}

/// Green below 40 % of the "slow" threshold, orange below 160 %, red above.
pub(crate) fn latency_color(latency: Option<f64>, slow: f64) -> Color32 {
    match latency {
        None => Color32::from_gray(0x80),
        Some(ms) if ms < slow * 0.4 => good(),
        Some(ms) if ms < slow * 1.6 => warn(),
        Some(_) => bad(),
    }
}

pub(crate) fn open_folder(path: &std::path::Path) {
    let program = if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(program).arg(path).spawn();
}

/// Rounded card used for the main panels (no outline: a slightly lighter
/// fill is enough).
pub(crate) fn panel_frame(ui: &egui::Ui) -> egui::Frame {
    let dark = ui.visuals().dark_mode;
    egui::Frame::new()
        .fill(Color32::from_gray(if dark { 0x0F } else { 0xF3 }))
        .corner_radius(egui::CornerRadius::same(14))
        .inner_margin(egui::Margin::same(14))
}

/// `2026-11-18T14:03:09` -> `18/11/2026 14:03`.
pub(crate) fn pretty_time(stamp: &str) -> String {
    let Some((date, time)) = stamp.split_once('T') else {
        return "—".into();
    };
    let parts: Vec<&str> = date.split('-').collect();
    match parts.as_slice() {
        [y, m, d] => format!("{d}/{m}/{y} {}", time.get(..5).unwrap_or(time)),
        _ => stamp.into(),
    }
}

pub(crate) fn field(ui: &mut egui::Ui, name: &str, value: &str) {
    ui.label(RichText::new(name).color(muted(ui)).small());
    ui.add(egui::Label::new(if value.is_empty() { "—" } else { value }).selectable(true));
    ui.add_space(6.0);
}

pub(crate) fn card(ui: &mut egui::Ui, title: &str, value: &str, color: Color32) {
    egui::Frame::new()
        .fill(Color32::from_gray(if ui.visuals().dark_mode {
            0x1A
        } else {
            0xE6
        }))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(16, 10))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(110.0);
                ui.label(RichText::new(title).color(muted(ui)).small());
                ui.label(RichText::new(value).size(22.0).strong().color(color));
            });
        });
}
