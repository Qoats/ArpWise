//! Window controls, splash screen, logo and window placement.

use eframe::egui::{self, Color32};

use crate::state::App;

/// The splash screen stays at least this long, and at most `SPLASH_MAX`
/// seconds if the first scan is slow.
pub(crate) const SPLASH_MIN: f32 = 5.0;

pub(crate) const SPLASH_MAX: f32 = 20.0;

/// Logical size of the borderless splash window; `main` passes the same size
/// to the viewport builder.
pub(crate) const SPLASH_WIDTH: f32 = 480.0;

pub(crate) const SPLASH_HEIGHT: f32 = 300.0;

/// The white Qoats wordmark, shown on the splash screen and in the About dialog.
pub(crate) const LOGO_PNG: &[u8] = include_bytes!("../../../assets/qoats-wordmark.png");

/// The ArpWise application icon, shown on the splash screen.
pub(crate) const ICON_PNG: &[u8] = include_bytes!("../../../assets/icon.png");

/// Dark brand background the wordmark is drawn on (#0c0d0d, as on qoats.org).
pub(crate) const LOGO_BACKGROUND: Color32 = Color32::from_rgb(0x0c, 0x0d, 0x0d);

impl App {
    /// Borderless loading window: the ArpWise icon in a rounded tile, the name
    /// and tagline, an indeterminate progress bar and the Qoats wordmark as a
    /// signature at the bottom.
    pub(crate) fn splash(&self, ui: &mut egui::Ui, t: f32) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(self.splash_bg))
            .show(ui, |ui| {
                let rect = ui.max_rect();
                let fade = (t / 0.45).clamp(0.0, 1.0);
                let alpha = (fade * 255.0) as u8;
                let painter = ui.painter().clone();
                let center_x = rect.center().x;
                let icon_center = egui::pos2(center_x, rect.top() + 92.0);

                // Soft white glow behind the icon. Low-alpha discs layered from
                // wide to narrow approximate a radial gradient.
                for step in 0..12 {
                    let radius = 190.0 - step as f32 * 15.0;
                    painter.circle_filled(
                        icon_center,
                        radius,
                        Color32::from_white_alpha((2.0 * fade) as u8),
                    );
                }

                // Two faint network ripples expand from the icon, echoing the
                // concentric rings of the logo.
                for i in 0..2 {
                    let p = (t / 2.8 + i as f32 * 0.5).fract();
                    let radius = 58.0 + p * 150.0;
                    let a = ((1.0 - p) * 0.11 * fade * 255.0) as u8;
                    painter.circle_stroke(
                        icon_center,
                        radius,
                        egui::Stroke::new(1.0, Color32::from_white_alpha(a)),
                    );
                }

                // Icon in a subtle rounded tile.
                let tile = egui::Rect::from_center_size(icon_center, egui::vec2(92.0, 92.0));
                painter.rect_filled(
                    tile,
                    24.0,
                    Color32::from_white_alpha((9.0 * fade) as u8),
                );
                painter.rect_stroke(
                    tile,
                    24.0,
                    egui::Stroke::new(1.0, Color32::from_white_alpha((26.0 * fade) as u8)),
                    egui::StrokeKind::Inside,
                );

                let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                let icon = egui::Rect::from_center_size(icon_center, egui::vec2(80.0, 80.0));
                painter.image(
                    self.app_icon.id(),
                    icon,
                    uv,
                    Color32::from_white_alpha(alpha),
                );

                // Name and tagline.
                painter.text(
                    egui::pos2(center_x, rect.top() + 170.0),
                    egui::Align2::CENTER_CENTER,
                    "ArpWise",
                    egui::FontId::proportional(31.0),
                    Color32::from_rgb(0xf4, 0xf4, 0xf4).gamma_multiply(fade),
                );
                painter.text(
                    egui::pos2(center_x, rect.top() + 198.0),
                    egui::Align2::CENTER_CENTER,
                    "Scanner de réseau local",
                    egui::FontId::proportional(13.0),
                    Color32::from_rgb(0x9c, 0x9c, 0x9c).gamma_multiply(fade),
                );

                // Indeterminate loading bar: a short pill glides from left to
                // right and back with an ease-in-out curve.
                let bar_width = 176.0;
                let bar_height = 4.0;
                let bar_y = rect.top() + 233.0;
                let track = egui::Rect::from_center_size(
                    egui::pos2(center_x, bar_y),
                    egui::vec2(bar_width, bar_height),
                );
                painter.rect_filled(track, 2.0, Color32::from_white_alpha((30.0 * fade) as u8));

                let pill_width = 56.0;
                let phase = (t / 1.5).fract();
                let linear = if phase < 0.5 {
                    phase * 2.0
                } else {
                    (1.0 - phase) * 2.0
                };
                let eased = linear * linear * (3.0 - 2.0 * linear);
                let pill = egui::Rect::from_min_size(
                    egui::pos2(
                        track.left() + eased * (bar_width - pill_width),
                        bar_y - bar_height / 2.0,
                    ),
                    egui::vec2(pill_width, bar_height),
                );
                painter.rect_filled(
                    pill,
                    2.0,
                    Color32::from_rgb(0xf4, 0xf4, 0xf4).gamma_multiply(fade),
                );

                // "Par Qoats" signature at the bottom, using the current wordmark.
                let mark_height = 18.0;
                let mark_width =
                    mark_height * self.logo.size_vec2().x / self.logo.size_vec2().y;
                let mark_center = egui::pos2(center_x, rect.top() + 267.0);
                let mark = egui::Rect::from_center_size(
                    mark_center,
                    egui::vec2(mark_width, mark_height),
                );
                painter.image(
                    self.logo.id(),
                    mark,
                    uv,
                    Color32::from_white_alpha((0.62 * fade * 255.0) as u8),
                );
                painter.text(
                    egui::pos2(mark.left() - 8.0, mark_center.y),
                    egui::Align2::RIGHT_CENTER,
                    "PAR",
                    egui::FontId::proportional(9.0),
                    Color32::from_rgb(0xb9, 0xb9, 0xb9).gamma_multiply(0.62 * fade),
                );
            });
    }
}

pub(crate) fn window_controls(ui: &mut egui::Ui, ctx: &egui::Context) {
    use egui::ViewportCommand::{Close, Maximized, Minimized, StartDrag};

    let maximized = ctx.input(|input| input.viewport().maximized == Some(true));
    let size_label = if maximized { "Restaurer" } else { "Agrandir" };

    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        for (label, command) in [
            ("Fermer", Close),
            (size_label, Maximized(!maximized)),
            ("Réduire", Minimized(true)),
        ] {
            let button = egui::Button::new("").min_size(egui::vec2(38.0, 30.0));
            let response = ui.add(button).on_hover_text(label);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
            paint_window_icon(ui, &response, &command);
            if response.clicked() {
                ctx.send_viewport_cmd(command);
            }
        }

        let drag = ui.allocate_response(ui.available_size(), egui::Sense::click_and_drag());
        if drag.double_clicked() {
            ctx.send_viewport_cmd(Maximized(!maximized));
        } else if drag.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(StartDrag);
        }
    });
}

fn paint_window_icon(ui: &egui::Ui, response: &egui::Response, command: &egui::ViewportCommand) {
    use egui::ViewportCommand::{Close, Maximized, Minimized};

    let center = response.rect.center();
    let point = |x, y| center + egui::vec2(x, y);
    let stroke = egui::Stroke::new(1.3, ui.style().interact(response).fg_stroke.color);
    let painter = ui.painter();
    let outline = |offset| {
        painter.rect_stroke(
            egui::Rect::from_center_size(center + offset, egui::vec2(9.0, 8.0)),
            0.5,
            stroke,
            egui::StrokeKind::Inside,
        );
    };

    match command {
        Close => {
            painter.line_segment([point(-4.0, -4.0), point(4.0, 4.0)], stroke);
            painter.line_segment([point(-4.0, 4.0), point(4.0, -4.0)], stroke);
        }
        Maximized(true) => outline(egui::Vec2::ZERO),
        Maximized(false) => {
            painter.add(egui::Shape::line(
                vec![point(-2.5, -5.5), point(5.5, -5.5), point(5.5, 2.5)],
                stroke,
            ));
            outline(egui::vec2(-1.5, 1.5));
        }
        Minimized(_) => {
            painter.line_segment([point(-4.5, 2.0), point(4.5, 2.0)], stroke);
        }
        _ => {}
    }
}

pub(crate) fn resize_window_from_edges(ctx: &egui::Context) {
    use egui::{CursorIcon, ResizeDirection};

    let (maximized, position, pressed) = ctx.input(|input| {
        (
            input.viewport().maximized == Some(true),
            input.pointer.hover_pos(),
            input.pointer.primary_pressed(),
        )
    });
    let Some(position) = position.filter(|_| !maximized) else {
        return;
    };
    let inner = ctx.content_rect().shrink(4.0);
    let horizontal = i8::from(position.x > inner.right()) - i8::from(position.x < inner.left());
    let vertical = i8::from(position.y > inner.bottom()) - i8::from(position.y < inner.top());
    let (direction, cursor) = match (horizontal, vertical) {
        (-1, -1) => (ResizeDirection::NorthWest, CursorIcon::ResizeNorthWest),
        (0, -1) => (ResizeDirection::North, CursorIcon::ResizeNorth),
        (1, -1) => (ResizeDirection::NorthEast, CursorIcon::ResizeNorthEast),
        (-1, 0) => (ResizeDirection::West, CursorIcon::ResizeWest),
        (1, 0) => (ResizeDirection::East, CursorIcon::ResizeEast),
        (-1, 1) => (ResizeDirection::SouthWest, CursorIcon::ResizeSouthWest),
        (0, 1) => (ResizeDirection::South, CursorIcon::ResizeSouth),
        (1, 1) => (ResizeDirection::SouthEast, CursorIcon::ResizeSouthEast),
        _ => return,
    };
    ctx.set_cursor_icon(cursor);
    if pressed {
        ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
    }
}

fn load_texture(ctx: &egui::Context, name: &str, png: &[u8]) -> egui::TextureHandle {
    let rgba = image::load_from_memory(png)
        .expect("valid embedded image")
        .to_rgba8();
    let (w, h) = (rgba.width() as usize, rgba.height() as usize);
    let color_image = egui::ColorImage::from_rgba_unmultiplied([w, h], rgba.as_raw());
    ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR)
}

/// Decode the embedded Qoats wordmark (white on transparent); returns the
/// texture and the dark brand background the splash screen draws behind it.
pub(crate) fn load_logo(ctx: &egui::Context) -> (egui::TextureHandle, Color32) {
    (
        load_texture(ctx, "qoats-wordmark", LOGO_PNG),
        LOGO_BACKGROUND,
    )
}

/// Decode the embedded ArpWise application icon for the splash screen.
pub(crate) fn load_app_icon(ctx: &egui::Context) -> egui::TextureHandle {
    load_texture(ctx, "arpwise-icon", ICON_PNG)
}

/// Put the window in the middle of the screen it is on.
pub(crate) fn center_window(ctx: &egui::Context) {
    if let Some(command) = egui::ViewportCommand::center_on_screen(ctx) {
        ctx.send_viewport_cmd(command);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_wordmark_decodes() {
        let rgba = image::load_from_memory(LOGO_PNG)
            .expect("valid embedded wordmark")
            .to_rgba8();
        assert_eq!((rgba.width(), rgba.height()), (1934, 460));
    }

    #[test]
    fn embedded_icon_decodes() {
        let rgba = image::load_from_memory(ICON_PNG)
            .expect("valid embedded icon")
            .to_rgba8();
        assert_eq!((rgba.width(), rgba.height()), (256, 256));
    }
}
