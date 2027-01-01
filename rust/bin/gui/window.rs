//! Window controls, splash screen, logo and window placement.

use eframe::egui::{self, Color32};

use crate::state::App;

/// The splash screen stays at least this long, and at most `SPLASH_MAX`
/// seconds if the first scan is slow.
pub(crate) const SPLASH_MIN: f32 = 5.0;

pub(crate) const SPLASH_MAX: f32 = 20.0;

/// The white Qoats wordmark, shown on the splash screen and in the About dialog.
pub(crate) const LOGO_PNG: &[u8] = include_bytes!("../../../assets/qoats-wordmark.png");

/// Dark brand background the wordmark is drawn on (#0c0d0d, as on qoats.org).
pub(crate) const LOGO_BACKGROUND: Color32 = Color32::from_rgb(0x0c, 0x0d, 0x0d);

impl App {
    /// Small borderless loading window showing the wordmark, with room for the
    /// loading dots beneath it.
    pub(crate) fn splash(&self, ui: &mut egui::Ui, t: f32) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(self.splash_bg))
            .show(ui, |ui| {
                let rect = ui.max_rect();
                let alpha = ((t / 0.5).clamp(0.0, 1.0) * 255.0) as u8;

                // Keep the wordmark's aspect ratio: fit it above the loading
                // dots instead of stretching it over the whole window.
                let texture = self.logo.size_vec2();
                let aspect = texture.x / texture.y;
                let width = (rect.width() - 64.0).min((rect.height() - 48.0) * aspect);
                let size = egui::vec2(width, width / aspect);
                let center = egui::pos2(rect.center().x, rect.center().y - 6.0);
                ui.put(
                    egui::Rect::from_center_size(center, size),
                    egui::Image::new(egui::load::SizedTexture::new(self.logo.id(), size))
                        .tint(Color32::from_white_alpha(alpha)),
                );

                // Windows 10 style loading animation, as a line: five dots
                // slide from left to right, fast at the edges and slow in
                // the middle, one after the other.
                let ink = Color32::from_rgb(0xf4, 0xf2, 0xee);
                let y = rect.bottom() - 12.0;
                let cycle = (t / 2.2).fract();
                for i in 0..5 {
                    let p = cycle * 1.5 - i as f32 * 0.09;
                    if !(0.0..=1.0).contains(&p) {
                        continue;
                    }
                    let eased = p + 0.9 * (std::f32::consts::TAU * p).sin() / std::f32::consts::TAU;
                    let x = rect.left() + 6.0 + (rect.width() - 12.0) * eased.clamp(0.0, 1.0);
                    ui.painter().circle_filled(
                        egui::pos2(x, y),
                        1.5,
                        ink.gamma_multiply(alpha as f32 / 255.0),
                    );
                }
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

/// Decode the embedded Qoats wordmark (white on transparent); returns the
/// texture and the dark brand background the splash screen draws behind it.
pub(crate) fn load_logo(ctx: &egui::Context) -> (egui::TextureHandle, Color32) {
    let rgba = image::load_from_memory(LOGO_PNG)
        .expect("valid embedded logo")
        .to_rgba8();
    let (w, h) = (rgba.width() as usize, rgba.height() as usize);
    let color_image = egui::ColorImage::from_rgba_unmultiplied([w, h], rgba.as_raw());
    let texture = ctx.load_texture("qoats-wordmark", color_image, egui::TextureOptions::LINEAR);
    (texture, LOGO_BACKGROUND)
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
}
