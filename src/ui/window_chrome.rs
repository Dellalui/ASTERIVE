//! Custom desktop chrome. The OS still owns the native window lifecycle.
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
    ViewportCommand, viewport::ResizeDirection,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Minimize,
    Maximize,
    Close,
}

impl Control {
    fn command(self, maximized: bool, fullscreen: bool) -> ViewportCommand {
        match self {
            Self::Minimize => ViewportCommand::Minimized(true),
            Self::Maximize if fullscreen => ViewportCommand::Fullscreen(false),
            Self::Maximize => ViewportCommand::Maximized(!maximized),
            Self::Close => ViewportCommand::Close,
        }
    }

    fn label(self, maximized: bool, fullscreen: bool) -> &'static str {
        match self {
            Self::Minimize => "Réduire",
            Self::Maximize if maximized || fullscreen => "Restaurer",
            Self::Maximize => "Agrandir",
            Self::Close => "Fermer",
        }
    }
}

pub(crate) fn fullscreen(ui: &egui::Ui) {
    let full = ui.input(|i| i.viewport().fullscreen.unwrap_or(false));
    ui.ctx()
        .send_viewport_cmd(ViewportCommand::Fullscreen(!full));
}

/// Reserve one finite title row. Menu rectangles and native drag targets
/// are disjoint, so opening a dropdown cannot initiate a window move.
pub(crate) fn title(
    ui: &mut egui::Ui,
    logo: Option<&egui::TextureHandle>,
    custom: bool,
    inline_navigation: bool,
) -> Option<Rect> {
    let (row, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 54.0),
        Sense::hover(),
    );
    let controls_width = if custom { 141.0 } else { 0.0 };
    let title_end = row.right() - controls_width;
    let brand_end = if inline_navigation {
        (row.left() + 285.0).min(title_end)
    } else {
        title_end
    };
    let brand = Rect::from_min_max(row.min, Pos2::new(brand_end, row.bottom()));
    let nav = inline_navigation.then(|| {
        Rect::from_min_max(
            Pos2::new(brand_end + 38.0, row.top()),
            Pos2::new(title_end - 56.0, row.bottom()),
        )
    });
    let painter = ui.painter_at(row);
    let dark = ui.visuals().dark_mode;
    let accent = if dark { super::theme::ACCENT } else { super::theme::BLUE };
    // Subtle luminous identity line. A few vector strokes, no post-process.
    let y = row.bottom() - 2.0;
    painter.line_segment(
        [Pos2::new(row.left(), y), Pos2::new(row.right(), y)],
        Stroke::new(1.0_f32, super::theme::BORDER),
    );
    if inline_navigation {
        let points = vec![
            Pos2::new(row.left(), y),
            Pos2::new(brand_end - 18.0, y),
            Pos2::new(brand_end - 7.0, y - 3.0),
            Pos2::new(brand_end + 27.0, row.top() + 4.0),
            Pos2::new(brand_end + 34.0, row.top() + 2.0),
        ];
        if dark {
            painter.line(points.clone(), Stroke::new(7.0_f32, Color32::from_rgba_unmultiplied(25, 167, 224, 18)));
            painter.line(points.clone(), Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(25, 167, 224, 60)));
        }
        painter.line(points, Stroke::new(1.4_f32, accent));
    } else {
        painter.line_segment(
            [Pos2::new(row.left(), y), Pos2::new((row.left() + 265.0).min(row.right()), y)],
            Stroke::new(1.4_f32, accent),
        );
    }
    if let Some(logo) = logo {
        painter.image(
            logo.id(),
            Rect::from_min_size(row.min + Vec2::new(1.0, 1.0), Vec2::splat(48.0)),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    painter.text(
        row.min + Vec2::new(58.0, 4.0),
        Align2::LEFT_TOP,
        "ASTERIVE Engine",
        FontId::proportional(23.0),
        ui.visuals().text_color(),
    );
    painter.text(
        row.min + Vec2::new(59.0, 31.0),
        Align2::LEFT_TOP,
        "Atelier graphique · v0.1.0-dev",
        FontId::proportional(12.0),
        ui.visuals().weak_text_color(),
    );
    if custom {
        let (maximized, full) = ui.input(|i| {
            (i.viewport().maximized.unwrap_or(false), i.viewport().fullscreen.unwrap_or(false))
        });
        let drag = |rect: Rect, id: &str| {
            let response = ui.interact(rect, ui.id().with(id), Sense::click_and_drag());
            if response.double_clicked() {
                ui.ctx().send_viewport_cmd(Control::Maximize.command(maximized, full));
            } else if response.drag_started_by(egui::PointerButton::Primary) && !full {
                ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
            }
        };
        drag(brand, "brand_drag");
        if let Some(nav) = nav {
            drag(
                Rect::from_min_max(
                    Pos2::new(nav.right() + 2.0, row.top()),
                    Pos2::new(title_end, row.bottom()),
                ),
                "free_title_drag",
            );
        }
        let mut buttons = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("native_window_controls")
                .max_rect(Rect::from_min_max(Pos2::new(title_end, row.top()), row.max))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        buttons.spacing_mut().item_spacing.x = 5.0;
        for control in [Control::Minimize, Control::Maximize, Control::Close] {
            let _ = button(&mut buttons, control, maximized, full);
        }
    }
    nav
}

fn button(ui: &mut egui::Ui, control: Control, maximized: bool, full: bool) -> egui::Response {
    let label = control.label(maximized, full);
    let response = ui
        .add(
            egui::Button::new("")
                .min_size(Vec2::new(42.0, 34.0))
                .frame(false),
        )
        .on_hover_text(label);
    let r = response.rect;
    let c = r.center();
    let p = ui.painter();
    if response.hovered() || response.has_focus() {
        let color = if control == Control::Close {
            Color32::from_rgb(180, 39, 56)
        } else {
            ui.visuals().widgets.hovered.bg_fill
        };
        p.rect_filled(r, 6.0, color);
    }
    let color = if control == Control::Close && response.hovered() {
        Color32::WHITE
    } else {
        ui.visuals().text_color()
    };
    let stroke = Stroke::new(1.6_f32, color);
    let line = |a: (f32, f32), b: (f32, f32)| {
        p.line_segment([c + Vec2::new(a.0, a.1), c + Vec2::new(b.0, b.1)], stroke);
    };
    match control {
        Control::Minimize => {
            line((-6.0, 3.0), (6.0, 3.0));
        }
        Control::Maximize if maximized || full => {
            line((-3.0, -6.0), (6.0, -6.0));
            line((6.0, -6.0), (6.0, 3.0));
            p.rect_stroke(
                Rect::from_center_size(c + Vec2::new(-2.0, 2.0), Vec2::splat(10.0)),
                0.0,
                stroke,
                StrokeKind::Inside,
            );
        }
        Control::Maximize => {
            p.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(12.0)),
                0.0,
                stroke,
                StrokeKind::Inside,
            );
        }
        Control::Close => {
            line((-5.0, -5.0), (5.0, 5.0));
            line((-5.0, 5.0), (5.0, -5.0));
        }
    }
    if response.clicked() {
        ui.ctx().send_viewport_cmd(control.command(maximized, full));
    }
    response
}

// Five logical points along the outer edges. No overlay widget or per-frame
// resizing: hand the interaction back to the operating system on mouse down.
fn edge(rect: Rect, pos: Pos2) -> Option<(ResizeDirection, CursorIcon)> {
    use ResizeDirection as D;
    if !rect.contains(pos) {
        return None;
    }
    let left = pos.x - rect.left() <= 5.0;
    let right = rect.right() - pos.x <= 5.0;
    let top = pos.y - rect.top() <= 5.0;
    let bottom = rect.bottom() - pos.y <= 5.0;
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => (D::NorthWest, CursorIcon::ResizeNwSe),
        (_, true, true, _) => (D::NorthEast, CursorIcon::ResizeNeSw),
        (true, _, _, true) => (D::SouthWest, CursorIcon::ResizeNeSw),
        (_, true, _, true) => (D::SouthEast, CursorIcon::ResizeNwSe),
        (true, _, _, _) => (D::West, CursorIcon::ResizeHorizontal),
        (_, true, _, _) => (D::East, CursorIcon::ResizeHorizontal),
        (_, _, true, _) => (D::North, CursorIcon::ResizeVertical),
        (_, _, _, true) => (D::South, CursorIcon::ResizeVertical),
        _ => return None,
    })
}

pub(crate) fn resize_edges(ctx: &egui::Context) {
    let (pos, pressed, blocked) = ctx.input(|i| {
        (
            i.pointer.hover_pos(),
            i.pointer.button_pressed(egui::PointerButton::Primary),
            i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false),
        )
    });
    if blocked {
        return;
    }
    if let Some((direction, cursor)) = pos.and_then(|p| edge(ctx.content_rect(), p)) {
        ctx.set_cursor_icon(cursor);
        if pressed {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_commands_follow_actual_window_state() {
        assert_eq!(
            Control::Minimize.command(false, false),
            ViewportCommand::Minimized(true)
        );
        assert_eq!(
            Control::Maximize.command(false, false),
            ViewportCommand::Maximized(true)
        );
        assert_eq!(
            Control::Maximize.command(true, false),
            ViewportCommand::Maximized(false)
        );
        assert_eq!(
            Control::Maximize.command(false, true),
            ViewportCommand::Fullscreen(false)
        );
        assert_eq!(Control::Close.command(true, false), ViewportCommand::Close);
    }

    #[test]
    fn actual_button_clicks_dispatch_native_commands() {
        for (control, expected) in [
            (Control::Minimize, ViewportCommand::Minimized(true)),
            (Control::Maximize, ViewportCommand::Maximized(true)),
            (Control::Close, ViewportCommand::Close),
        ] {
            let ctx = egui::Context::default();
            let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0));
            let pos = {
                let mut center = Pos2::ZERO;
                let _ = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            center = button(ui, control, false, false).rect.center();
                        });
                    },
                );
                center
            };
            let render = |events| {
                ctx.run(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            let _ = button(ui, control, false, false);
                        });
                    },
                )
            };
            let _ = render(vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ]);
            let output = render(vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }]);
            assert!(
                output.viewport_output[&egui::ViewportId::ROOT]
                    .commands
                    .contains(&expected),
                "{control:?} did not dispatch {expected:?}"
            );
        }
    }

    #[test]
    fn all_eight_resize_edges_and_interior() {
        use ResizeDirection::*;
        let r = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(1000.0, 700.0));
        for (x, y, d) in [
            (11.0, 21.0, NorthWest),
            (1009.0, 21.0, NorthEast),
            (11.0, 719.0, SouthWest),
            (1009.0, 719.0, SouthEast),
            (11.0, 300.0, West),
            (1009.0, 300.0, East),
            (500.0, 21.0, North),
            (500.0, 719.0, South),
        ] {
            assert_eq!(edge(r, Pos2::new(x, y)).map(|(d, _)| d), Some(d));
        }
        assert!(edge(r, r.center()).is_none());
        assert!(edge(r, Pos2::new(9.0, 21.0)).is_none());
    }
}
