//! Black and white palette and egui style.

use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::{self, Color32};

// ---- Black and white palette -----------------------------------------

static DARK: AtomicBool = AtomicBool::new(true);

pub(crate) fn is_dark() -> bool {
    DARK.load(Ordering::Relaxed)
}

/// Main foreground: white on black, black on white.
pub(crate) fn fg() -> Color32 {
    if is_dark() {
        Color32::WHITE
    } else {
        Color32::BLACK
    }
}

/// Colour to draw on top of `fg()` (text inside a filled shape).
pub(crate) fn inv() -> Color32 {
    if is_dark() {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

pub(crate) fn accent() -> Color32 {
    fg()
}

/// Strong, medium and faint greys used where colour used to carry meaning.
pub(crate) fn good() -> Color32 {
    Color32::from_gray(if is_dark() { 0xF2 } else { 0x0D })
}

pub(crate) fn warn() -> Color32 {
    Color32::from_gray(if is_dark() { 0xA6 } else { 0x59 })
}

pub(crate) fn bad() -> Color32 {
    Color32::from_gray(if is_dark() { 0x6B } else { 0x99 })
}

/// Pure black and white, no outlines, no shadows.
pub(crate) fn apply_style(ctx: &egui::Context, dark: bool) {
    DARK.store(dark, Ordering::Relaxed);
    let grey = Color32::from_gray;

    // (page, popup/window, field, hover, pressed, striped row, selection, text)
    let (page, popup, field, hover, pressed, striped, selection, text) = if dark {
        (
            Color32::BLACK,
            grey(0x18),
            grey(0x1C),
            grey(0x2B),
            grey(0x3A),
            grey(0x12),
            grey(0x3A),
            Color32::WHITE,
        )
    } else {
        (
            Color32::WHITE,
            grey(0xF6),
            grey(0xE4),
            grey(0xD6),
            grey(0xC8),
            grey(0xF7),
            grey(0xC8),
            Color32::BLACK,
        )
    };

    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = page;
    visuals.window_fill = popup;
    visuals.extreme_bg_color = field;
    visuals.faint_bg_color = striped;
    visuals.selection.bg_fill = selection;
    visuals.selection.stroke = egui::Stroke::new(1.0, text);
    visuals.hyperlink_color = text;

    visuals.widgets.noninteractive.bg_fill = page;
    visuals.widgets.noninteractive.weak_bg_fill = page;
    visuals.widgets.inactive.bg_fill = field;
    visuals.widgets.inactive.weak_bg_fill = field;
    visuals.widgets.hovered.bg_fill = hover;
    visuals.widgets.hovered.weak_bg_fill = hover;
    visuals.widgets.open.bg_fill = hover;
    visuals.widgets.open.weak_bg_fill = hover;
    visuals.widgets.active.bg_fill = pressed;
    visuals.widgets.active.weak_bg_fill = pressed;

    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = egui::CornerRadius::same(8);
        // No outlines anywhere: this also removes the lines between panels.
        widget.bg_stroke = egui::Stroke::NONE;
        widget.fg_stroke = egui::Stroke::new(1.0, text);
        widget.expansion = 0.0;
    }
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, text);

    visuals.window_corner_radius = egui::CornerRadius::same(14);
    visuals.menu_corner_radius = egui::CornerRadius::same(10);

    // No shadows under menus, popups and windows, and no outline either.
    visuals.window_shadow = egui::Shadow::NONE;
    visuals.popup_shadow = egui::Shadow::NONE;
    visuals.window_stroke = egui::Stroke::NONE;

    ctx.set_visuals(visuals);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 7.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = 30.0;
        style.spacing.window_margin = egui::Margin::same(16);
    });
}
