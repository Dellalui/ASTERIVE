//! Shared visual system. UI-only styling; no 3D rendering or fake metrics.
use asterive::{catalog::Example, model::Page, settings::Preferences};
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke,
    StrokeKind, TextStyle, Vec2,
};

pub const ACCENT: Color32 = Color32::from_rgb(55, 188, 241);
pub const BLUE: Color32 = Color32::from_rgb(13, 104, 151);
pub const BORDER: Color32 = Color32::from_rgb(46, 75, 96);
pub const PANEL: Color32 = Color32::from_rgb(19, 34, 47);
pub const BASE: Color32 = Color32::from_rgb(10, 19, 28);

pub fn icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../../assets/branding/asterive.png"))
        .expect("embedded Asterive logo")
}

pub fn logo_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let icon = icon();
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [icon.width as usize, icon.height as usize],
        &icon.rgba,
    );
    ctx.load_texture("asterive-brand", image, egui::TextureOptions::LINEAR)
}

pub fn apply(ctx: &egui::Context, prefs: Preferences) {
    let mut style = (*ctx.style()).clone();
    style
        .text_styles
        .insert(TextStyle::Heading, FontId::proportional(21.0));
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(15.0));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(15.0));
    style
        .text_styles
        .insert(TextStyle::Small, FontId::proportional(12.0));
    style
        .text_styles
        .insert(TextStyle::Monospace, FontId::monospace(13.0));
    style.spacing.item_spacing = Vec2::new(8.0, 7.0);
    style.spacing.button_padding = Vec2::new(10.0, 5.0);
    style.spacing.interact_size = Vec2::new(40.0, 28.0);
    style.spacing.window_margin = Margin::same(10);
    style.spacing.indent = 15.0;
    style.spacing.slider_width = 100.0;
    let mut visuals = if prefs.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    if prefs.dark {
        visuals.panel_fill = BASE;
        visuals.window_fill = PANEL;
        visuals.extreme_bg_color = Color32::from_rgb(9, 17, 26);
        visuals.faint_bg_color = Color32::from_rgb(23, 40, 54);
        visuals.widgets.noninteractive.bg_fill = PANEL;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
        visuals.widgets.noninteractive.fg_stroke =
            Stroke::new(1.0_f32, Color32::from_rgb(215, 229, 239));
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(28, 48, 65);
        visuals.widgets.inactive.weak_bg_fill = visuals.widgets.inactive.bg_fill;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(222, 234, 243));
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(26, 73, 99);
        visuals.widgets.hovered.weak_bg_fill = visuals.widgets.hovered.bg_fill;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
        visuals.widgets.active.bg_fill = BLUE;
        visuals.widgets.active.weak_bg_fill = BLUE;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
        visuals.selection.bg_fill = BLUE;
        visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
        visuals.window_stroke = Stroke::new(1.0_f32, BORDER);
    }
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(6);
    }
    visuals.window_corner_radius = CornerRadius::same(8);
    visuals.menu_corner_radius = CornerRadius::same(7);
    style.visuals = visuals;
    ctx.set_style(style);
    ctx.set_zoom_factor(f32::from(prefs.scale_percent) / 100.0);
}

pub fn panel(ctx: &egui::Context) -> Frame {
    let dark = ctx.style().visuals.dark_mode;
    Frame::new()
        .fill(if dark {
            PANEL
        } else {
            Color32::from_rgb(245, 248, 252)
        })
        .stroke(Stroke::new(
            1.0_f32,
            if dark {
                BORDER
            } else {
                Color32::from_rgb(183, 199, 215)
            },
        ))
        .corner_radius(8)
        .inner_margin(Margin::same(12))
        .outer_margin(Margin::same(3))
}

pub fn card(ui: &egui::Ui, selected: bool) -> Frame {
    let dark = ui.visuals().dark_mode;
    let fill = match (dark, selected) {
        (true, true) => Color32::from_rgb(15, 58, 84),
        (true, false) => Color32::from_rgb(22, 39, 53),
        (false, true) => Color32::from_rgb(218, 241, 252),
        (false, false) => Color32::from_rgb(234, 241, 247),
    };
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(
            1.0_f32,
            if selected {
                ACCENT
            } else {
                ui.visuals().widgets.noninteractive.bg_stroke.color
            },
        ))
        .corner_radius(7)
        .inner_margin(Margin::same(8))
}

pub fn primary(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).strong().color(Color32::WHITE))
        .fill(BLUE)
        .stroke(Stroke::new(1.0_f32, ACCENT))
        .min_size(Vec2::new(60.0, 30.0))
}

pub fn nav(ui: &mut egui::Ui, page: Page, selected: bool, compact: bool) -> egui::Response {
    let label = page.title();
    let width = if compact { 92.0 } else { 124.0 };
    let response = ui.add(
        egui::Button::new(
            RichText::new(if compact {
                label.to_owned()
            } else {
                format!("    {label}")
            })
            .strong(),
        )
        .min_size(Vec2::new(width, 43.0))
        .selected(selected)
        .corner_radius(7)
        .fill(if selected {
            BLUE
        } else {
            ui.visuals().widgets.inactive.bg_fill
        })
        .stroke(Stroke::new(
            1.0_f32,
            if selected {
                ACCENT
            } else {
                ui.visuals().widgets.inactive.bg_stroke.color
            },
        )),
    );
    if !compact {
        let c = Pos2::new(response.rect.left() + 13.0, response.rect.center().y);
        let color = if selected { Color32::WHITE } else { ACCENT };
        let p = ui.painter();
        let stroke = Stroke::new(1.7_f32, color);
        let line = |a: (f32, f32), b: (f32, f32)| {
            p.line_segment([c + Vec2::new(a.0, a.1), c + Vec2::new(b.0, b.1)], stroke);
        };
        match page {
            Page::Editor => {
                line((-7.0, 0.0), (0.0, -7.0));
                line((0.0, -7.0), (7.0, 0.0));
                line((-5.0, -1.0), (-5.0, 6.0));
                line((5.0, -1.0), (5.0, 6.0));
                line((-5.0, 6.0), (5.0, 6.0));
            }
            Page::Examples => {
                line((0.0, -5.0), (0.0, 6.0));
                line((-7.0, -6.0), (-7.0, 4.0));
                line((-7.0, -6.0), (0.0, -5.0));
                line((7.0, -6.0), (0.0, -5.0));
                line((7.0, -6.0), (7.0, 4.0));
                line((-7.0, 4.0), (0.0, 6.0));
                line((7.0, 4.0), (0.0, 6.0));
            }
            Page::Learn => {
                line((-8.0, -1.0), (0.0, -6.0));
                line((0.0, -6.0), (8.0, -1.0));
                line((8.0, -1.0), (0.0, 4.0));
                line((0.0, 4.0), (-8.0, -1.0));
                line((0.0, 4.0), (0.0, 8.0));
            }
            Page::Debug => {
                for (a, b) in [
                    ((-8.0, 0.0), (-4.0, 0.0)),
                    ((-4.0, 0.0), (-1.0, -7.0)),
                    ((-1.0, -7.0), (2.0, 7.0)),
                    ((2.0, 7.0), (5.0, -2.0)),
                    ((5.0, -2.0), (8.0, -2.0)),
                ] {
                    line(a, b);
                }
            }
            Page::Performance => {
                line((-6.0, 6.0), (-6.0, 0.0));
                line((0.0, 6.0), (0.0, -4.0));
                line((6.0, 6.0), (6.0, -8.0));
            }
            Page::Settings => {
                p.circle_stroke(c, 5.0, stroke);
                p.circle_stroke(c, 2.0, stroke);
                for i in 0..8 {
                    let a = i as f32 * std::f32::consts::TAU / 8.0;
                    let v = Vec2::new(a.cos(), a.sin());
                    p.line_segment([c + v * 5.0, c + v * 8.0], stroke);
                }
            }
        }
    }
    response
}

/// Honest diagram thumbnails: generated UI primitives, not scene screenshots.
pub fn thumbnail(ui: &mut egui::Ui, example: Example) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(48.0, 45.0), Sense::hover());
    let p = ui.painter_at(r);
    p.rect_filled(r, 5.0, BASE);
    let c = r.center();
    let stroke = Stroke::new(1.5_f32, ACCENT);
    match example {
        Example::Geometry => {
            let pts = [
                c + Vec2::new(-15.0, -7.0),
                c + Vec2::new(0.0, -16.0),
                c + Vec2::new(15.0, -7.0),
                c + Vec2::new(15.0, 9.0),
                c + Vec2::new(0.0, 17.0),
                c + Vec2::new(-15.0, 9.0),
                c + Vec2::new(0.0, 2.0),
            ];
            for (a, b) in [
                (0, 1),
                (1, 2),
                (2, 3),
                (3, 4),
                (4, 5),
                (5, 0),
                (0, 6),
                (6, 2),
                (6, 4),
            ] {
                p.line_segment([pts[a], pts[b]], stroke);
            }
        }
        Example::Lighting | Example::Bloom => {
            p.circle_filled(c, 16.0, Color32::from_rgb(69, 48, 29));
            p.circle_filled(c, 10.0, Color32::from_rgb(142, 92, 42));
            p.circle_filled(c, 6.0, Color32::from_rgb(255, 221, 130));
        }
        Example::Atmosphere => {
            p.circle_filled(c, 15.0, Color32::from_rgb(32, 75, 119));
            p.circle_stroke(c, 18.0, stroke);
            p.circle_filled(c + Vec2::new(5.0, -2.0), 11.0, BASE);
        }
        Example::Terrain | Example::Stress => {
            for i in 0..3 {
                for j in 0..3 {
                    let q = c + Vec2::new((i as f32 - 1.0) * 11.0, (j as f32 - 1.0) * 11.0);
                    let color = if (i + j) % 2 == 0 {
                        ACCENT
                    } else {
                        Color32::from_rgb(50, 105, 117)
                    };
                    p.rect_filled(Rect::from_center_size(q, Vec2::splat(8.0)), 1.0, color);
                }
            }
        }
        Example::Particles => {
            for i in 0..9 {
                let a = i as f32 * 2.4;
                let v = Vec2::new(a.cos(), a.sin()) * (5.0 + i as f32 * 1.6);
                p.circle_filled(c + v, 2.3, Color32::from_rgb(240, 156, 71));
            }
        }
    }
    p.rect_stroke(r, 5.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_logo_is_transparent_and_blue() {
        let icon = icon();
        assert_eq!((icon.width, icon.height), (64, 64));
        assert_eq!(icon.rgba.len(), 64 * 64 * 4);
        assert!(icon.rgba.chunks_exact(4).any(|p| p[3] == 0));
        assert!(
            icon.rgba
                .chunks_exact(4)
                .filter(|p| p[3] > 180 && p[2] > p[0].saturating_add(60))
                .count()
                > 200
        );
    }

    #[test]
    fn theme_respects_preferences_and_readability() {
        let ctx = egui::Context::default();
        for dark in [true, false] {
            let p = Preferences {
                dark,
                scale_percent: 110,
                ..Preferences::default()
            };
            apply(&ctx, p);
            assert_eq!(ctx.style().visuals.dark_mode, dark);
            assert!(ctx.style().text_styles[&TextStyle::Body].size >= 15.0);
            assert!(ctx.style().spacing.interact_size.y >= 28.0);
        }
    }
}
