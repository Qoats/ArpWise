//! Small reusable drawing helpers shared by the GUI views.

use eframe::egui::{self, Color32, RichText};

use arpwise::devicetype::DeviceType;

use crate::theme::{
    accent, bad, border, border_soft, card_bg, fg, field_bg, good, surface, warn,
};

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
            .size(10.5),
    );
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 52.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 10.0, field_bg());
    painter.rect_stroke(
        rect,
        10.0,
        egui::Stroke::new(1.0, border_soft()),
        egui::StrokeKind::Inside,
    );

    let plot = rect.shrink(8.0);
    for fraction in [0.25, 0.5, 0.75] {
        let y = plot.top() + plot.height() * fraction;
        painter.line_segment(
            [
                egui::pos2(plot.left(), y),
                egui::pos2(plot.right(), y),
            ],
            egui::Stroke::new(1.0, border_soft()),
        );
    }

    let span = (max - min).max(1.0);
    let points: Vec<egui::Pos2> = series
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = plot.left() + plot.width() * i as f32 / (series.len() - 1) as f32;
            let y = plot.bottom() - plot.height() * ((v - min) / span) as f32;
            egui::pos2(x, y)
        })
        .collect();
    painter.add(egui::Shape::line(points.clone(), egui::Stroke::new(1.6, accent())));
    if let Some(last) = points.last() {
        painter.circle_filled(*last, 2.8, accent());
    }
    ui.label(
        RichText::new(format!(
            "min {min:.0} · moy {avg:.0} · max {max:.0} ms · {} mesures",
            series.len()
        ))
        .color(muted(ui))
        .small(),
    );
    ui.add_space(4.0);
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

/// Rounded surface used for the main panels, with a subtle outline.
pub(crate) fn panel_frame(_ui: &egui::Ui) -> egui::Frame {
    egui::Frame::new()
        .fill(surface())
        .stroke(egui::Stroke::new(1.0, border()))
        .corner_radius(egui::CornerRadius::same(16))
        .inner_margin(egui::Margin::same(16))
}

/// Background pill for segmented controls and view switches.
pub(crate) fn segmented_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(field_bg())
        .stroke(egui::Stroke::new(1.0, border_soft()))
        .corner_radius(egui::CornerRadius::same(11))
        .inner_margin(egui::Margin::same(3))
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
    ui.label(
        RichText::new(name.to_uppercase())
            .color(muted(ui))
            .size(10.5),
    );
    ui.add(
        egui::Label::new(
            RichText::new(if value.is_empty() { "—" } else { value }).size(14.0),
        )
        .selectable(true),
    );
    ui.add_space(7.0);
}

/// One label/value row inside a two-column `Grid`.
pub(crate) fn field_row(ui: &mut egui::Ui, name: &str, value: &str) {
    ui.label(RichText::new(name).color(muted(ui)).size(11.5));
    ui.add(
        egui::Label::new(
            RichText::new(if value.is_empty() { "—" } else { value }).size(13.5),
        )
        .selectable(true),
    );
    ui.end_row();
}

/// Small rounded badge used for statuses such as "NOUVEAU" or "en ligne".
pub(crate) fn pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let fill = if ui.visuals().dark_mode {
        Color32::from_white_alpha(18)
    } else {
        Color32::from_black_alpha(14)
    };
    egui::Frame::new()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, border_soft()))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).color(color));
        });
}

/// Bordered card used to group a section of the inspector.
pub(crate) fn section_card<R>(
    ui: &mut egui::Ui,
    title: &str,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    egui::Frame::new()
        .fill(card_bg())
        .stroke(egui::Stroke::new(1.0, border_soft()))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(title.to_uppercase())
                    .color(muted(ui))
                    .size(10.5),
            );
            ui.add_space(6.0);
            add_contents(ui)
        })
        .inner
}

/// Metric card used in the statistics row of the list view.
pub(crate) fn card(ui: &mut egui::Ui, width: f32, title: &str, value: &str, color: Color32) {
    let inner = (width - 32.0).max(60.0);
    egui::Frame::new()
        .fill(card_bg())
        .stroke(egui::Stroke::new(1.0, border_soft()))
        .corner_radius(egui::CornerRadius::same(14))
        .inner_margin(egui::Margin::symmetric(16, 9))
        .show(ui, |ui| {
            ui.set_min_width(inner);
            ui.set_max_width(inner);
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let (dot, _) =
                        ui.allocate_exact_size(egui::vec2(7.0, 7.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot.center(), 3.5, color);
                    ui.label(
                        RichText::new(title.to_uppercase())
                            .color(muted(ui))
                            .size(10.5),
                    );
                });
                ui.add_space(1.0);
                ui.label(RichText::new(value).size(23.0).color(color));
            });
        });
}
