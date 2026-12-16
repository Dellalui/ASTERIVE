use super::{camera::Camera, gpu};
use eframe::{
    egui::{self, Key, PointerButton, Sense},
    egui_wgpu,
};

const NAMES: [&str; 4] = ["Perspective", "Dessus", "Face", "Droite"];

pub struct World {
    cameras: [Camera; 4],
    open: [bool; 4],
    active: usize,
}

impl Default for World {
    fn default() -> Self {
        Self {
            cameras: std::array::from_fn(Camera::new),
            open: [true; 4],
            active: 0,
        }
    }
}

impl World {
    fn toggle(&mut self, i: usize) {
        if self.open[i] {
            if let Some(other) = (0..4).find(|&j| j != i && self.open[j]) {
                self.open[i] = false;
                if self.active == i {
                    self.active = other;
                }
            }
        } else {
            self.open[i] = true;
            self.active = i;
        }
    }

    fn tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.menu_button("+", |ui| {
                for (i, label) in NAMES.iter().enumerate() {
                    let mut shown = self.open[i];
                    if ui.checkbox(&mut shown, *label).changed() {
                        self.toggle(i);
                    }
                }
            });
            if ui.button("F").on_hover_text("Recadrer le cube").clicked() {
                self.cameras[self.active] = Camera::new(self.active);
            }
            egui::ScrollArea::horizontal()
                .id_salt("views")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        for (i, label) in NAMES.iter().enumerate() {
                            if !self.open[i] {
                                continue;
                            }
                            if ui.selectable_label(i == self.active, *label).clicked() {
                                self.active = i;
                            }
                            if self.open.iter().filter(|v| **v).count() > 1
                                && ui.small_button("×").clicked()
                            {
                                self.toggle(i);
                            }
                        }
                    });
                });
        });
    }

    pub fn draw(&mut self, ui: &mut egui::Ui, grid: bool, enabled: bool) {
        ui.add_enabled_ui(enabled, |ui| self.tabs(ui));
        let size = ui.available_size();
        if size.x < 2.0 || size.y < 2.0 {
            return;
        }
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let c = &mut self.cameras[self.active];
        // Response::dragged_by reads the context. Never call it inside ui.input.
        let hovered = response.hovered();
        let dragging = response.dragged();
        let held = response.is_pointer_button_down_on();
        let secondary = ui.input(|i| i.pointer.secondary_down() && i.focused);
        let fly = self.active == 0 && held && secondary;
        if enabled
            && (hovered || dragging || fly)
            && !egui::Popup::is_any_open(ui.ctx())
        {
            let keyboard_free = !ui.ctx().wants_keyboard_input();
            ui.input(|input| {
                if !input.focused {
                    return;
                }
                if input.key_pressed(Key::F) && keyboard_free {
                    *c = Camera::new(self.active);
                    return;
                }
                let delta = input.pointer.delta();
                let (x, y) = (delta.x as f64, delta.y as f64);
                if hovered {
                    c.zoom(input.smooth_scroll_delta.y as f64);
                }
                if dragging && input.pointer.button_down(PointerButton::Middle) {
                    let scale = c.distance * 1.15470054 / rect.height() as f64;
                    c.translate(-x * scale, y * scale, 0.0);
                } else if fly {
                    if dragging && input.pointer.button_down(PointerButton::Secondary) {
                        c.rotate(x, y, true);
                    }
                    let key = |k| input.key_down(k);
                    let axis = |a: bool, b: bool| (a as i32 - b as i32) as f64;
                    let dx = axis(key(Key::D), key(Key::Q) || key(Key::A));
                    let dz = axis(key(Key::Z) || key(Key::W), key(Key::S));
                    let dy = axis(key(Key::E), key(Key::C));
                    let speed = if input.modifiers.shift { 16.0 } else { 4.0 };
                    let dt = input.stable_dt.min(0.1) as f64;
                    let step = speed * dt / (dx * dx + dy * dy + dz * dz).sqrt().max(1.0);
                    c.translate(dx * step, dy * step, dz * step);
                } else if input.modifiers.alt && dragging && input.pointer.primary_down() {
                    c.rotate(x, y, false);
                }
            });
            if fly {
                ui.ctx().request_repaint();
            }
        }
        let painter = ui.painter_at(rect);
        let frame = gpu::Frame(c.uniforms(rect.aspect_ratio(), grid));
        painter.add(egui_wgpu::Callback::new_paint_callback(rect, frame));
        painter.add(super::theme::inset_shadow_mesh(rect));
        let [x, y, z] = c.eye();
        let label = format!("Pas {} m   ·   X {x:.2}   Y {y:.2}   Z {z:.2}", c.step());
        painter.text(
            rect.left_bottom() + egui::vec2(10.0, -8.0),
            egui::Align2::LEFT_BOTTOM,
            label,
            egui::FontId::monospace(11.0),
            egui::Color32::LIGHT_GRAY,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_releases_and_next_frame_accepts_input() {
        let ctx = egui::Context::default();
        let mut world = World::default();
        let mut frame = |events| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| world.draw(ui, true, true));
            });
            world.cameras[0]
        };
        let start = egui::pos2(350.0, 300.0);
        let end = egui::pos2(410.0, 330.0);
        for button in [PointerButton::Secondary, PointerButton::Middle] {
            let click = |pos, pressed| egui::Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(vec![egui::Event::PointerMoved(start)]);
            let before = frame(vec![click(start, true)]);
            let after = frame(vec![egui::Event::PointerMoved(end)]);
            assert_ne!(before.pivot, after.pivot);
            frame(vec![click(end, false)]);
            let idle = frame(vec![egui::Event::PointerMoved(start)]);
            assert_eq!(idle.pivot, after.pivot);
        }
    }

    #[test]
    fn wheel_only_changes_the_hovered_world() {
        let ctx = egui::Context::default();
        let mut world = World::default();
        let mut frame = |scroll: f32, enabled: bool| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                events: vec![
                    egui::Event::PointerMoved(egui::pos2(350.0, 300.0)),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0.0, scroll),
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| world.draw(ui, true, enabled));
            });
            world.cameras[0].distance
        };
        let initial = frame(0.0, true);
        assert_eq!(frame(100.0, false), initial);
        assert!(frame(100.0, true) < initial);
    }

    #[test]
    fn closing_views_keeps_one_and_restores_camera() {
        let mut world = World::default();
        world.cameras[0].distance = 42.0;
        for i in 0..4 {
            world.toggle(i);
            assert!(world.open[world.active]);
        }
        assert_eq!(world.open, [false, false, false, true]);
        world.toggle(0);
        assert_eq!(world.cameras[world.active].distance, 42.0);
    }
}
