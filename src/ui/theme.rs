//! Shared visual system. UI-only styling; no 3D rendering or fake metrics.
use asterive::{catalog::Example, model::Page, settings::Preferences};
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Frame, Margin, Rect, RichText, Sense, Stroke, StrokeKind,
    TextStyle, Vec2,
};

pub const ACCENT: Color32 = Color32::from_rgb(55, 188, 241);
pub const BLUE: Color32 = Color32::from_rgb(13, 104, 151);
pub const BORDER: Color32 = Color32::from_rgb(38, 77, 102);
pub const PANEL: Color32 = Color32::from_rgb(13, 29, 43);
pub const BASE: Color32 = Color32::from_rgb(7, 17, 26);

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

fn chevron(ui: &egui::Ui, rect: Rect) {
    let c = rect.right_center() - egui::vec2(10.0, 0.0);
    let stroke = Stroke::new(1.4_f32, ui.visuals().text_color());
    ui.painter().line(
        vec![
            c + egui::vec2(-3.0, -2.0),
            c + egui::vec2(0.0, 2.0),
            c + egui::vec2(3.0, -2.0),
        ],
        stroke,
    );
}

/// Draw disclosure arrows, gear and filter without depending on fonts.
pub fn dropdown(ui: &mut egui::Ui, title: &str, contents: impl FnOnce(&mut egui::Ui)) {
    let response = ui.menu_button(format!("{title}    "), contents).response;
    chevron(ui, response.rect);
}

pub fn navigation_menu(
    ui: &mut egui::Ui,
    page: Page,
    selected: bool,
    contents: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let color = if ui.visuals().dark_mode { ACCENT } else { BLUE };
    let text = RichText::new(format!("{}    ", page.title())).size(16.0);
    let button = egui::Button::new(if selected { text.color(color).strong() } else { text })
        .frame(false)
        .min_size(Vec2::new(0.0, 34.0));
    let (response, popup) =
        egui::containers::menu::MenuButton::from_button(button).ui(ui, contents);
    chevron(ui, response.rect);
    if selected || response.hovered() || popup.is_some() {
        let r = response.rect;
        ui.painter().line_segment(
            [egui::pos2(r.left() + 8.0, r.bottom() - 2.0),
             egui::pos2(r.right() - 8.0, r.bottom() - 2.0)],
            Stroke::new(if selected { 2.0_f32 } else { 1.0_f32 }, color),
        );
    }
    response
}

pub fn settings_button(ui: &mut egui::Ui, selected: bool) -> egui::Response {
    let response = ui.add(
        egui::Button::new("     Réglages")
            .selected(selected)
            .min_size(Vec2::new(120.0, 30.0)),
    );
    let c = response.rect.left_center() + egui::vec2(14.0, 0.0);
    let color = if selected { Color32::WHITE } else { ui.visuals().text_color() };
    let stroke = Stroke::new(1.4_f32, color);
    let mut outline = Vec::with_capacity(33);
    // Eight teeth, drawn as a closed outline. All positions are logical UI points.
    for i in 0..=32 {
        let angle = i as f32 * std::f32::consts::TAU / 32.0;
        let radius = if i % 4 == 0 || i % 4 == 3 { 6.5 } else { 8.0 };
        outline.push(c + Vec2::new(angle.cos(), angle.sin()) * radius);
    }
    ui.painter().line(outline, stroke);
    ui.painter().circle_stroke(c, 2.8, stroke);
    response.on_hover_text("Ouvrir les réglages de l'application")
}

pub fn filter_menu(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    use egui::containers::menu::{MenuButton, MenuConfig};
    let button = egui::Button::new("     Fenêtres    ")
        .min_size(Vec2::new(132.0, 30.0));
    let (response, popup) = MenuButton::from_button(button)
        .config(MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside))
        .ui(ui, contents);
    let c = response.rect.left_center() + egui::vec2(14.0, 0.0);
    let color = if popup.is_some() || response.hovered() { ACCENT } else { ui.visuals().text_color() };
    ui.painter().line(
        vec![
            c + egui::vec2(-7.0, -6.0),
            c + egui::vec2(7.0, -6.0),
            c + egui::vec2(2.0, 0.0),
            c + egui::vec2(2.0, 6.0),
            c + egui::vec2(-2.0, 4.0),
            c + egui::vec2(-2.0, 0.0),
            c + egui::vec2(-7.0, -6.0),
        ],
        Stroke::new(1.4_f32, color),
    );
    chevron(ui, response.rect);
    response.on_hover_text("Filtrer les panneaux visibles dans l'éditeur")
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
