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

/// Panel surface, slightly lifted from the page background.
pub(crate) fn surface() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x10, 0x10, 0x10)
    } else {
        Color32::WHITE
    }
}

/// Card background used inside panels.
pub(crate) fn card_bg() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x16, 0x16, 0x16)
    } else {
        Color32::from_rgb(0xf5, 0xf5, 0xf2)
    }
}

/// Field and segmented-control background.
pub(crate) fn field_bg() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x1b, 0x1b, 0x1b)
    } else {
        Color32::from_rgb(0xef, 0xef, 0xec)
    }
}

/// Subtle outline for panels, cards and inputs.
pub(crate) fn border() -> Color32 {
    if is_dark() {
        Color32::from_white_alpha(18)
    } else {
        Color32::from_black_alpha(22)
    }
}

/// Fainter outline for dividers and nested elements.
pub(crate) fn border_soft() -> Color32 {
    if is_dark() {
        Color32::from_white_alpha(11)
    } else {
        Color32::from_black_alpha(13)
    }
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

/// Monochrome palette with subtle outlines and a soft card hierarchy.
pub(crate) fn apply_style(ctx: &egui::Context, dark: bool) {
    DARK.store(dark, Ordering::Relaxed);

    // (page, popup/window, field, hover, pressed, striped row, selection)
    let (page, popup, field, hover, pressed, striped, selection) = if dark {
        (
            Color32::from_rgb(0x07, 0x07, 0x07),
            Color32::from_rgb(0x16, 0x16, 0x16),
            field_bg(),
            Color32::from_rgb(0x28, 0x28, 0x28),
            Color32::from_rgb(0x34, 0x34, 0x34),
            Color32::from_rgb(0x15, 0x15, 0x15),
            Color32::from_rgb(0x2a, 0x2a, 0x2a),
        )
    } else {
        (
            Color32::from_rgb(0xf4, 0xf4, 0xf1),
            Color32::WHITE,
            field_bg(),
            Color32::from_rgb(0xe7, 0xe7, 0xe3),
            Color32::from_rgb(0xd9, 0xd9, 0xd4),
            Color32::from_rgb(0xf7, 0xf7, 0xf5),
            Color32::from_rgb(0xde, 0xde, 0xd8),
        )
    };
    let text = if dark {
        Color32::from_rgb(0xf4, 0xf4, 0xf2)
    } else {
        Color32::from_rgb(0x12, 0x12, 0x12)
    };

    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.override_text_color = Some(text);
    visuals.panel_fill = page;
    visuals.window_fill = popup;
    visuals.extreme_bg_color = field;
    visuals.faint_bg_color = striped;
    visuals.selection.bg_fill = selection;
    visuals.selection.stroke = egui::Stroke::new(1.0, text);
    visuals.hyperlink_color = text;

    visuals.widgets.noninteractive.bg_fill = page;
    visuals.widgets.noninteractive.weak_bg_fill = page;
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, text);
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
    visuals.widgets.inactive.bg_fill = field;
    visuals.widgets.inactive.weak_bg_fill = field;
    visuals.widgets.hovered.bg_fill = hover;
    visuals.widgets.hovered.weak_bg_fill = hover;
    visuals.widgets.open.bg_fill = hover;
    visuals.widgets.open.weak_bg_fill = hover;
    visuals.widgets.active.bg_fill = pressed;
    visuals.widgets.active.weak_bg_fill = pressed;

    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = egui::CornerRadius::same(9);
        widget.bg_stroke = egui::Stroke::new(1.0, border());
        widget.fg_stroke = egui::Stroke::new(1.0, text);
        widget.expansion = 0.0;
    }
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(9);

    visuals.window_corner_radius = egui::CornerRadius::same(16);
    visuals.menu_corner_radius = egui::CornerRadius::same(12);

    // No shadows under menus, popups and windows, and no outline either.
    visuals.window_shadow = egui::Shadow::NONE;
    visuals.popup_shadow = egui::Shadow::NONE;
    visuals.window_stroke = egui::Stroke::NONE;

    ctx.set_visuals(visuals);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(9.0, 8.0);
        style.spacing.button_padding = egui::vec2(13.0, 6.0);
        style.spacing.interact_size.y = 32.0;
        style.spacing.window_margin = egui::Margin::same(18);
    });
}
