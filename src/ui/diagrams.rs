//! Small, interactive educational drawings, not the future 3D renderer.
use asterive::catalog::{Example, lambert};
use eframe::egui::{self, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};

pub const CYAN: Color32 = Color32::from_rgb(63, 206, 232);
pub const GOLD: Color32 = Color32::from_rgb(245, 188, 90);
pub const VIEW: Color32 = Color32::from_rgb(7, 17, 27);

pub fn show(ui: &mut egui::Ui, example: Example, angle: f32, strength: f32) {
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width().max(1.0), 240.0),
        Sense::hover(),
    );
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, VIEW);
    let center = rect.center();
    let radius = (rect.width() * 0.18).clamp(20.0, 70.0);
    match example {
        Example::Geometry => {
            let a = angle.to_radians();
            let b = 0.45_f32;
            let (sa, ca) = a.sin_cos();
            let (sb, cb) = b.sin_cos();
            let mut points = [center; 8];
            for (i, p) in points.iter_mut().enumerate() {
                let x = if i & 1 == 0 { -1.0 } else { 1.0 };
                let y = if i & 2 == 0 { -1.0 } else { 1.0 };
                let z = if i & 4 == 0 { -1.0 } else { 1.0 };
                let rotated_x = ca * x + sa * z;
                let rotated_z = -sa * x + ca * z;
                let rotated_y = cb * y - sb * rotated_z;
                *p = center + Vec2::new(rotated_x * radius, -rotated_y * radius);
            }
            for i in 0..8 {
                for bit in [1, 2, 4] {
                    let j = i ^ bit;
                    if i < j {
                        painter.line_segment([points[i], points[j]], Stroke::new(2.0_f32, CYAN));
                    }
                }
            }
            for p in points {
                painter.circle_filled(p, 4.0, GOLD);
            }
        }
        Example::Lighting => {
            let incidence = lambert(angle);
            let shade = (30.0 + 205.0 * incidence) as u8;
            let surface = Rect::from_center_size(
                center + Vec2::new(0.0, 33.0),
                Vec2::new(radius * 2.4, 28.0),
            );
            painter.rect_filled(surface, 3.0, Color32::from_rgb(shade, shade, shade));
            let origin = Pos2::new(center.x, surface.top());
            let a = angle.to_radians();
            painter.arrow(origin, Vec2::new(0.0, -radius), Stroke::new(2.0_f32, CYAN));
            painter.arrow(
                origin,
                Vec2::new(a.sin(), -a.cos()) * radius,
                Stroke::new(3.0_f32, GOLD),
            );
            painter.text(
                rect.left_top() + Vec2::new(12.0, 12.0),
                egui::Align2::LEFT_TOP,
                format!("Incidence : {:.0} %", incidence * 100.0),
                FontId::proportional(15.0),
                Color32::WHITE,
            );
        }
        Example::Bloom => {
            let radius = radius.min(48.0);
            let strength = strength.clamp(0.0, 1.0);
            for i in (1..=16).rev() {
                let t = i as f32 / 16.0;
                let alpha = (55.0 * strength * (1.0 - t).powi(2)) as u8;
                painter.circle_filled(
                    center,
                    radius * (0.36 + t * 1.9),
                    Color32::from_rgba_unmultiplied(255, 153, 50, alpha),
                );
            }
            painter.circle_filled(center, radius * 0.36, Color32::from_rgb(255, 241, 192));
        }
        _ => {}
    }
    painter.text(
        rect.left_bottom() + Vec2::new(12.0, -10.0),
        egui::Align2::LEFT_BOTTOM,
        "Schéma pédagogique 2D · pas de rendu moteur",
        FontId::proportional(12.0),
        Color32::LIGHT_GRAY,
    );
}
