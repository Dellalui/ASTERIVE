//! Shared visual system. UI-only styling; no 3D rendering or fake metrics.
use asterive::{catalog::Example, settings::Preferences};
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Frame, Margin, Rect, RichText, Sense, Stroke, StrokeKind,
    TextStyle, Vec2,
};

pub const ACCENT: Color32 = Color32::from_rgb(55, 188, 241);
pub const BLUE: Color32 = Color32::from_rgb(13, 104, 151);
pub const BORDER: Color32 = Color32::from_rgb(37, 52, 65);
pub const PANEL: Color32 = Color32::from_rgb(13, 29, 43);
pub const BASE: Color32 = Color32::from_rgb(7, 17, 26);
const MENU_ANIMATION_SECONDS: f32 = 0.06;
const MENU_TRAVEL_POINTS: f32 = 3.0;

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
    // egui's Area fade animates the complete popup (frame and contents).
    style.animation_time = MENU_ANIMATION_SECONDS;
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

/// Workspaces are separated by surface tone, not permanent outlines.
#[derive(Clone, Copy)]
pub(crate) enum Surface {
    Dock,
    Elements,
    Properties,
    Files,
    Header,
    Journal,
    Status,
}

pub(crate) fn surface_color(dark: bool, surface: Surface) -> Color32 {
    match (dark, surface) {
        (true, Surface::Dock) => PANEL,
        (true, Surface::Elements) => Color32::from_rgb(16, 29, 41),
        (true, Surface::Properties) => Color32::from_rgb(23, 39, 53),
        (true, Surface::Files) => Color32::from_rgb(32, 50, 65),
        (true, Surface::Header) => Color32::from_rgb(26, 43, 59),
        (true, Surface::Journal) => Color32::from_rgb(14, 25, 36),
        (true, Surface::Status) => Color32::from_rgb(7, 15, 23),
        (false, Surface::Dock) => Color32::from_rgb(245, 248, 252),
        (false, Surface::Elements) => Color32::from_rgb(236, 241, 247),
        (false, Surface::Properties) => Color32::from_rgb(247, 250, 253),
        (false, Surface::Files) => Color32::from_rgb(224, 233, 242),
        (false, Surface::Header) => Color32::from_rgb(230, 238, 246),
        (false, Surface::Journal) => Color32::from_rgb(219, 228, 237),
        (false, Surface::Status) => Color32::from_rgb(210, 220, 232),
    }
}

pub(crate) fn surface(ctx: &egui::Context, kind: Surface) -> Frame {
    Frame::new()
        .fill(surface_color(ctx.style().visuals.dark_mode, kind))
        .inner_margin(Margin::same(10))
}

pub fn panel(ctx: &egui::Context) -> Frame {
    surface(ctx, Surface::Dock)
}

/// Soft inset shading is drawn inside the receiving surface. Unlike a
/// drop shadow extending across dock boundaries, it cannot be covered by
/// the next panel's opaque background or clipped out of the viewport.
pub(crate) fn inset_shadow_mesh(rect: Rect) -> egui::Mesh {
    let mut mesh = egui::Mesh::default();
    let depth = 26.0_f32.min(rect.width() * 0.5).min(rect.height() * 0.5);
    if depth <= 0.0 {
        return mesh;
    }
    let dark = Color32::from_rgba_unmultiplied(0, 0, 0, 128);
    let mut strip = |points: [egui::Pos2; 4]| {
        let start = mesh.vertices.len() as u32;
        for (i, point) in points.into_iter().enumerate() {
            mesh.colored_vertex(point, if i < 2 { dark } else { Color32::TRANSPARENT });
        }
        mesh.add_triangle(start, start + 1, start + 2);
        mesh.add_triangle(start, start + 2, start + 3);
    };
    let dx = Vec2::new(depth, 0.0);
    let dy = Vec2::new(0.0, depth);
    strip([
        rect.left_top(),
        rect.right_top(),
        rect.right_top() + dy,
        rect.left_top() + dy,
    ]);
    strip([
        rect.right_bottom(),
        rect.left_bottom(),
        rect.left_bottom() - dy,
        rect.right_bottom() - dy,
    ]);
    strip([
        rect.left_bottom(),
        rect.left_top(),
        rect.left_top() + dx,
        rect.left_bottom() + dx,
    ]);
    strip([
        rect.right_top(),
        rect.right_bottom(),
        rect.right_bottom() - dx,
        rect.right_top() - dx,
    ]);
    mesh
}

/// Broad, directional lighting: brighter near the upper-left, darker
/// towards the bottom. Six opaque vertices, with no outlines or textures.
pub(crate) fn surface_gradient(rect: Rect, dark: bool, kind: Surface) -> egui::Mesh {
    let mut mesh = egui::Mesh::default();
    if !rect.is_positive() {
        return mesh;
    }
    let base = surface_color(dark, kind);
    let lighten = |amount: u8| {
        Color32::from_rgb(
            base.r().saturating_add(amount),
            base.g().saturating_add(amount),
            base.b().saturating_add(amount),
        )
    };
    let (top_left, top_right, mid_left, mid_right) =
        if dark { (18, 12, 6, 3) } else { (10, 6, 3, 1) };
    for (pos, color) in [
        (rect.left_top(), lighten(top_left)),
        (rect.right_top(), lighten(top_right)),
        (egui::pos2(rect.left(), rect.center().y), lighten(mid_left)),
        (
            egui::pos2(rect.right(), rect.center().y),
            lighten(mid_right),
        ),
        (rect.left_bottom(), base),
        (rect.right_bottom(), base),
    ] {
        mesh.colored_vertex(pos, color);
    }
    for [a, b, c] in [[0, 1, 2], [1, 3, 2], [2, 3, 4], [3, 5, 4]] {
        mesh.add_triangle(a, b, c);
    }
    mesh
}

/// Reserve the background before the contents; fill the measured rectangle
/// afterwards, so the top bar cannot accidentally take the full window.
pub(crate) fn lit_surface<R>(
    ui: &mut egui::Ui,
    kind: Surface,
    padding: Vec2,
    contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let painter = ui.painter().clone();
    let background = painter.add(egui::Shape::Noop);
    let result = contents(ui);
    let rect = ui
        .min_rect()
        .expand2(padding)
        .intersect(painter.clip_rect());
    painter.set(
        background,
        surface_gradient(rect, ui.visuals().dark_mode, kind),
    );
    result
}

/// Recessed content group: a translucent shade rather than another border.
pub(crate) fn well(ui: &egui::Ui) -> Frame {
    Frame::new()
        .fill(if ui.visuals().dark_mode {
            Color32::from_rgba_unmultiplied(0, 0, 0, 42)
        } else {
            Color32::from_rgba_unmultiplied(47, 76, 105, 18)
        })
        .corner_radius(6)
        .inner_margin(Margin::same(9))
}

/// Static file category, not an enabled project command.
pub(crate) fn category_tile(ui: &mut egui::Ui, title: &str) {
    let fill = if ui.visuals().dark_mode {
        Color32::from_rgb(44, 64, 81)
    } else {
        Color32::from_rgb(249, 251, 254)
    };
    Frame::new()
        .fill(fill)
        .corner_radius(5)
        .inner_margin(Margin::symmetric(10, 5))
        .shadow(egui::epaint::Shadow {
            offset: [0, 2],
            blur: 6,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 45),
        })
        .show(ui, |ui| {
            ui.label(RichText::new(title).strong())
                .on_hover_text("Catégorie prévue, pas un dossier existant.");
        });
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
        .stroke(if selected {
            Stroke::new(1.0_f32, if dark { ACCENT } else { BLUE })
        } else {
            Stroke::NONE
        })
        .corner_radius(7)
        .inner_margin(Margin::same(8))
}

pub fn primary(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).strong().color(Color32::WHITE))
        .fill(BLUE)
        .stroke(Stroke::new(1.0_f32, ACCENT))
        .min_size(Vec2::new(60.0, 30.0))
}

fn accent(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode { ACCENT } else { BLUE }
}

fn flat_control(ui: &mut egui::Ui, size: Vec2, title: &str, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), title)
    });
    if response.hovered() || response.has_focus() || selected {
        let fill = if ui.visuals().dark_mode {
            Color32::from_rgb(24, 48, 65)
        } else {
            Color32::from_rgb(221, 236, 247)
        };
        ui.painter().rect_filled(rect, 5.0, fill);
    }
    response
}

fn text_control(
    ui: &mut egui::Ui,
    title: &str,
    selected: bool,
    dropdown: bool,
) -> egui::Response {
    let color = if selected {
        accent(ui)
    } else {
        ui.visuals().text_color()
    };
    let galley = ui
        .painter()
        .layout_no_wrap(title.to_owned(), FontId::proportional(14.0), color);
    // Only dropdowns reserve room for the disclosure arrow.
    let extra = if dropdown { 30.0 } else { 16.0 };
    let response = flat_control(ui, Vec2::new(galley.size().x + extra, 26.0), title, false);
    let r = response.rect;
    ui.painter().galley(
        egui::pos2(r.left() + 8.0, r.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
    response
}

fn text_trigger(ui: &mut egui::Ui, title: &str, selected: bool) -> egui::Response {
    text_control(ui, title, selected, true)
}

fn menu_style(style: &mut egui::Style) {
    egui::containers::menu::menu_style(style);
    style.spacing.button_padding = Vec2::new(8.0, 3.0);
    style.spacing.item_spacing = Vec2::new(5.0, 2.0);
    style.spacing.interact_size.y = 24.0;
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(14.0));
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(14.0));
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(5);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(5);
    style.visuals.widgets.open.corner_radius = CornerRadius::same(5);
}

/// Reveal the final popup rectangle progressively, towards the free space.
/// The native popup keeps its final layout and position during this effect.
fn elevator_geometry(rect: Rect, trigger: Rect, progress: f32) -> (Rect, Vec2) {
    let progress = progress.clamp(0.0, 1.0);
    let upwards = rect.center().y < trigger.center().y;
    let mut reveal = rect.expand2(Vec2::new(24.0, 0.0));
    let travel = MENU_TRAVEL_POINTS * (1.0 - progress);
    if upwards {
        reveal.min.y = rect.bottom() - rect.height() * progress;
        (reveal, Vec2::new(0.0, travel))
    } else {
        reveal.max.y = rect.top() + rect.height() * progress;
        (reveal, Vec2::new(0.0, -travel))
    }
}

/// Apply the effect to the entire popup layer, including its frame, shadow
/// and text. Never modify the header or scene, and never resize the popup
/// itself. Native positioning and hit testing remain authoritative.
fn reveal_popup(
    ctx: &egui::Context,
    layer: egui::LayerId,
    rect: Rect,
    trigger: Rect,
    progress: f32,
) {
    if progress >= 1.0 {
        return;
    }
    let (reveal, translation) = elevator_geometry(rect, trigger, progress);
    let reveal = reveal.intersect(ctx.content_rect());
    ctx.graphics_mut(|graphics| {
        if let Some(list) = graphics.get_mut(layer) {
            for index in 0..list.next_idx().0 {
                list.mutate_shape(egui::layers::ShapeIdx(index), |shape| {
                    shape.clip_rect = shape.clip_rect.translate(translation).intersect(reveal);
                    if progress <= 0.0 || !shape.clip_rect.is_positive() {
                        shape.shape = egui::Shape::Noop;
                    } else {
                        shape.shape.translate(translation);
                    }
                });
            }
        }
    });
}

fn show_menu(
    ui: &egui::Ui,
    response: &egui::Response,
    keep_open: bool,
    contents: impl FnOnce(&mut egui::Ui),
) -> bool {
    let frame = Frame::popup(ui.style())
        .fill(ui.visuals().window_fill)
        .stroke(Stroke::new(
            1.0_f32,
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        ))
        .corner_radius(7)
        .shadow(egui::epaint::Shadow {
            offset: [0, 5],
            blur: 20,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 100),
        })
        .inner_margin(Margin::same(5));
    // The native Area fade provides the eased progress and repaint requests.
    // Reuse it for the reveal, with no second clock or permanent render loop.
    let mut animation = None;
    let popup = egui::Popup::menu(response)
        .gap(2.0)
        .frame(frame)
        .style(menu_style)
        .close_behavior(if keep_open {
            egui::PopupCloseBehavior::CloseOnClickOutside
        } else {
            egui::PopupCloseBehavior::CloseOnClick
        })
        .show(|ui| {
            ui.set_min_width(188.0);
            let progress = if ui.is_sizing_pass() {
                0.0
            } else {
                ui.opacity().clamp(0.0, 1.0)
            };
            animation = Some((ui.layer_id(), progress));
            // Paint positions differ temporarily from the hit-test geometry.
            // Suppress all actions until the menu reaches its final position,
            // including keyboard activation of entries not yet visible.
            if progress < 1.0 {
                ui.disable();
            }
            contents(ui);
        });
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(response));
    if let (Some(popup), Some((layer, progress))) = (popup, animation) {
        reveal_popup(
            ui.ctx(),
            layer,
            popup.response.rect,
            response.rect,
            if open { progress } else { 0.0 },
        );
    }
    open
}

fn chevron(ui: &egui::Ui, response: &egui::Response, open: bool) {
    let progress = ui.ctx().animate_bool_with_time(
        response.id.with("disclosure"),
        open,
        MENU_ANIMATION_SECONDS,
    );
    let (sin, cos) = (progress * std::f32::consts::PI).sin_cos();
    let center = response.rect.right_center() - egui::vec2(10.0, 0.0);
    let points = [(-3.5, -2.0), (0.0, 2.0), (3.5, -2.0)]
        .into_iter()
        .map(|(x, y)| center + Vec2::new(x * cos - y * sin, x * sin + y * cos))
        .collect();
    ui.painter()
        .line(points, Stroke::new(1.4_f32, ui.visuals().text_color()));
}

pub fn menu_section(ui: &mut egui::Ui, title: &str) {
    ui.label(RichText::new(title).size(12.0).weak().strong());
    ui.add_space(1.0);
}

pub fn dropdown(ui: &mut egui::Ui, title: &str, contents: impl FnOnce(&mut egui::Ui)) {
    let response = text_trigger(ui, title, false);
    let open = show_menu(ui, &response, false, contents);
    chevron(ui, &response, open);
}

fn active_marker(ui: &egui::Ui, response: &egui::Response, selected: bool) {
    let r = response.rect;
    ui.painter().line_segment(
        [
            egui::pos2(r.left() + 8.0, r.bottom() - 2.0),
            egui::pos2(r.right() - 8.0, r.bottom() - 2.0),
        ],
        Stroke::new(if selected { 2.0_f32 } else { 1.0_f32 }, accent(ui)),
    );
}

/// A single-destination workspace and the related-page tabs do not need a popup.
pub fn navigation_link(ui: &mut egui::Ui, title: &str, selected: bool) -> egui::Response {
    let response = text_control(ui, title, selected, false);
    if selected {
        active_marker(ui, &response, true);
    }
    response
}

pub fn navigation_menu(
    ui: &mut egui::Ui,
    title: &str,
    selected: bool,
    contents: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let response = text_trigger(ui, title, selected);
    let open = show_menu(ui, &response, false, contents);
    chevron(ui, &response, open);
    if selected || open {
        active_marker(ui, &response, selected);
    }
    response
}

pub fn settings_button(ui: &mut egui::Ui, selected: bool) -> egui::Response {
    let response = flat_control(ui, Vec2::new(34.0, 32.0), "Réglages", selected);
    let c = response.rect.center();
    let stroke = Stroke::new(
        1.5_f32,
        if selected {
            accent(ui)
        } else {
            ui.visuals().text_color()
        },
    );
    let mut outline = Vec::with_capacity(33);
    for i in 0..=32 {
        let angle = i as f32 * std::f32::consts::TAU / 32.0;
        let radius = if i % 4 == 1 || i % 4 == 2 { 8.0 } else { 6.5 };
        outline.push(c + Vec2::new(angle.cos(), angle.sin()) * radius);
    }
    ui.painter().line(outline, stroke);
    ui.painter().circle_stroke(c, 2.8, stroke);
    response.on_hover_text("Réglages de l'application")
}

pub fn filter_menu(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    let response = flat_control(ui, Vec2::new(34.0, 32.0), "Fenêtres", false);
    let open = show_menu(ui, &response, true, contents);
    let c = response.rect.center();
    let color = if open || response.hovered() {
        accent(ui)
    } else {
        ui.visuals().text_color()
    };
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
        Stroke::new(1.5_f32, color),
    );
    response.on_hover_text("Fenêtres : filtrer les panneaux visibles")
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
    #[test]
    fn actual_popup_fades_from_transparent_to_opaque_and_restarts() {
        let ctx = egui::Context::default();
        apply(&ctx, Preferences::default());
        let render = |time: f64| {
            let mut id = egui::Id::NULL;
            let mut opacity = None;
            let _ = ctx.run(
                egui::RawInput {
                    time: Some(time),
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(800.0, 600.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let response = text_trigger(ui, "Test menu", false);
                        id = egui::Popup::default_response_id(&response);
                        show_menu(ui, &response, false, |ui| {
                            opacity = Some(ui.opacity());
                            ui.label("Une entrée");
                        });
                    });
                },
            );
            (id, opacity)
        };
        let (id, closed) = render(0.0);
        assert!(closed.is_none());
        egui::Popup::open_id(&ctx, id);
        let _ = render(0.01);
        let early = render(0.02).1.expect("open popup");
        let middle = render(0.04).1.expect("animating popup");
        let end = render(0.08).1.expect("fully open popup");
        assert!((0.0..1.0).contains(&early), "early={early}");
        assert!(
            middle > early && middle < 1.0,
            "middle={middle}, early={early}"
        );
        assert!((end - 1.0).abs() < 0.001, "end={end}");
        egui::Popup::close_id(&ctx, id);
        assert!(render(0.40).1.is_none());
        egui::Popup::open_id(&ctx, id);
        let _ = render(0.50);
        let reopened = render(0.51).1.expect("reopened popup");
        assert!(reopened < 1.0, "reopen should animate again: {reopened}");
    }
    #[test]
    fn workspace_surfaces_have_no_outline_and_distinct_tones() {
        let ctx = egui::Context::default();
        for dark in [true, false] {
            apply(
                &ctx,
                Preferences {
                    dark,
                    ..Preferences::default()
                },
            );
            let kinds = [
                Surface::Dock,
                Surface::Elements,
                Surface::Properties,
                Surface::Files,
                Surface::Header,
                Surface::Journal,
                Surface::Status,
            ];
            let colors: Vec<_> = kinds
                .into_iter()
                .map(|kind| {
                    let frame = surface(&ctx, kind);
                    assert_eq!(frame.stroke, Stroke::NONE);
                    assert_eq!(frame.outer_margin, Margin::same(0));
                    frame.fill
                })
                .collect();
            for (i, color) in colors.iter().enumerate() {
                assert!(!colors[..i].contains(color));
            }
        }
    }
    #[test]
    fn inset_shadow_is_a_bounded_gradient_not_a_border() {
        for size in [Vec2::new(600.0, 400.0), Vec2::new(12.0, 8.0)] {
            let rect = Rect::from_min_size(egui::pos2(10.0, 20.0), size);
            let mesh = inset_shadow_mesh(rect);
            assert_eq!(mesh.vertices.len(), 16);
            assert_eq!(mesh.indices.len(), 24);
            for quad in mesh.vertices.chunks_exact(4) {
                assert!(quad.iter().all(|v| rect.contains(v.pos)));
                assert_eq!(quad[0].color.a(), 128);
                assert_eq!(quad[1].color.a(), 128);
                assert_eq!(quad[2].color.a(), 0);
                assert_eq!(quad[3].color.a(), 0);
                assert!((quad[2].pos - quad[1].pos).length() > 0.0);
            }
        }
        assert!(inset_shadow_mesh(Rect::NOTHING).vertices.is_empty());
    }
    #[test]
    fn directional_surface_light_has_six_vertices_and_real_tonal_range() {
        let rect = Rect::from_min_size(egui::pos2(5.0, 7.0), Vec2::new(220.0, 400.0));
        for dark in [true, false] {
            for kind in [
                Surface::Elements,
                Surface::Properties,
                Surface::Files,
                Surface::Header,
            ] {
                let mesh = surface_gradient(rect, dark, kind);
                assert_eq!(mesh.vertices.len(), 6);
                assert_eq!(mesh.indices.len(), 12);
                assert!(mesh.vertices.iter().all(|v| rect.contains(v.pos)));
                assert!(mesh.vertices.iter().all(|v| v.color.a() == 255));
                let base = surface_color(dark, kind);
                assert_eq!(mesh.vertices[4].color, base);
                assert_eq!(mesh.vertices[5].color, base);
                assert!(mesh.vertices[0].color.r() > mesh.vertices[2].color.r());
                assert!(mesh.vertices[2].color.r() >= base.r());
                assert!(mesh.vertices[0].color.r() >= mesh.vertices[1].color.r());
                if dark {
                    assert!(mesh.vertices[0].color.r() >= base.r() + 16);
                }
            }
        }
        assert!(
            surface_gradient(Rect::NOTHING, true, Surface::Header)
                .vertices
                .is_empty()
        );
    }
    #[test]
    fn elevator_geometry_anchors_both_directions_and_finishes_at_rest() {
        let trigger = Rect::from_min_size(egui::pos2(100.0, 200.0), Vec2::new(90.0, 30.0));
        for (top, upwards) in [(234.0, false), (76.0, true)] {
            let rect = Rect::from_min_size(egui::pos2(100.0, top), Vec2::new(224.0, 120.0));
            for progress in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let (clip, shift) = elevator_geometry(rect, trigger, progress);
                assert!((clip.height() - rect.height() * progress).abs() < 0.001);
                if upwards {
                    assert_eq!(clip.bottom(), rect.bottom());
                    assert!(shift.y >= 0.0);
                } else {
                    assert_eq!(clip.top(), rect.top());
                    assert!(shift.y <= 0.0);
                }
                assert_eq!(shift.x, 0.0);
                assert!(
                    (shift.y.abs() - MENU_TRAVEL_POINTS * (1.0 - progress)).abs() < 0.001
                );
            }
        }
    }

    #[test]
    fn actual_popup_reveals_its_layer_and_blocks_hidden_actions() {
        let ctx = egui::Context::default();
        apply(&ctx, Preferences::default());
        let render = |time: f64, events: Vec<egui::Event>, hits: &mut usize| {
            let mut id = egui::Id::NULL;
            let mut target = None;
            let output = ctx.run(
                egui::RawInput {
                    time: Some(time),
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(800.0, 600.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let response = text_trigger(ui, "Test ascenseur", false);
                        id = egui::Popup::default_response_id(&response);
                        show_menu(ui, &response, true, |ui| {
                            for n in 0..4 {
                                ui.label(format!("Entrée {n}"));
                                ui.add_space(12.0);
                            }
                            let response = ui.button("Dernière action");
                            target = Some(response.rect);
                            if response.clicked() {
                                *hits += 1;
                            }
                        });
                    });
                },
            );
            let painted = output.shapes.iter().find_map(|shape| {
                if let egui::Shape::Text(text) = &shape.shape {
                    if text.galley.text() == "Dernière action" {
                        return Some((shape.clip_rect, text.visual_bounding_rect()));
                    }
                }
                None
            });
            (id, target, painted)
        };
        let mut hits = 0;
        let (id, _, _) = render(0.0, Vec::new(), &mut hits);
        egui::Popup::open_id(&ctx, id);
        let _ = render(0.01, Vec::new(), &mut hits);
        let (_, target, early) = render(0.02, Vec::new(), &mut hits);
        let target = target.expect("menu has a final layout");
        let (early_clip, early_text) = early.expect("popup text is painted with a reveal clip");
        assert!(
            early_clip.bottom() < early_text.top(),
            "Last action must still be hidden: {early_clip:?} {early_text:?}"
        );

        let pos = target.center();
        let pointer = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = render(
            0.025,
            vec![egui::Event::PointerMoved(pos), pointer(true)],
            &mut hits,
        );
        let _ = render(0.03, vec![pointer(false)], &mut hits);
        assert_eq!(hits, 0, "Hidden entries must not execute");

        // Test a fresh opening after the interrupted animation, then verify
        // real painted geometry at an intermediate and a completed frame.
        egui::Popup::close_id(&ctx, id);
        let _ = render(0.20, Vec::new(), &mut hits);
        egui::Popup::open_id(&ctx, id);
        let _ = render(0.30, Vec::new(), &mut hits);
        let (_, _, early) = render(0.31, Vec::new(), &mut hits);
        let (_, _, middle) = render(0.335, Vec::new(), &mut hits);
        let (_, final_target, end) = render(0.37, Vec::new(), &mut hits);
        let (early_clip, early_text) = early.expect("reopened menu");
        let (middle_clip, _) = middle.expect("partially revealed menu");
        let (end_clip, end_text) = end.expect("fully revealed menu");
        assert!(middle_clip.bottom() > early_clip.bottom());
        assert!(end_clip.contains_rect(end_text));
        assert!(end_text.top() > early_text.top() + 0.5);
        let final_target = final_target.expect("settled menu layout");
        assert!((final_target.center() - target.center()).length() < 2.0);

        let _ = render(
            0.39,
            vec![egui::Event::PointerMoved(pos), pointer(true)],
            &mut hits,
        );
        let _ = render(0.40, vec![pointer(false)], &mut hits);
        assert_eq!(hits, 1, "The revealed entry must be usable");
    }
}
