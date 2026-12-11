#![forbid(unsafe_code)]
#![deny(future_incompatible)]

mod ui;

use asterive::{catalog::Example, model::Page};
use eframe::egui::{self, ColorImage};
use std::{
    io::{BufWriter, Write},
    path::PathBuf,
    sync::Arc,
    time::Instant,
};
use ui::Shell;

fn main() -> eframe::Result {
    let smoke = std::env::args().any(|arg| arg == "--smoke-ui");
    // The fallback preserves ordinary OS decorations when a compositor
    // does not support custom window move/resize reliably.
    let custom_chrome = !std::env::args().any(|arg| arg == "--native-titlebar");
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_title("ASTERIVE Engine | Atelier graphique")
            .with_icon(Arc::new(ui::theme::icon()))
            .with_decorations(!custom_chrome)
            .with_resizable(true)
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([960.0, 640.0]),
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Asterive",
        options,
        Box::new(move |cc| {
            let adapter = cc
                .wgpu_render_state
                .as_ref()
                .map(|state| {
                    let info = state.adapter.get_info();
                    format!("{} · {:?}", info.name, info.backend)
                })
                .unwrap_or_else(|| "Non détecté".into());
            let mut shell = Shell::new(PathBuf::from("asterive-settings.ui"), adapter, smoke);
            shell.custom_chrome = custom_chrome;
            Ok(Box::new(shell))
        }),
    )
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // The smoke harness drives real frames and screenshot readback.
        // It never reads or writes normal user preferences.
        let mut smoke = self.smoke.take();
        if let Some(test) = &mut smoke {
            test.before(self, ctx);
        }
        self.draw(ctx);
        if let Some(test) = &mut smoke {
            test.after(ctx, self.layout.expect("layout after drawing"));
        }
        self.smoke = smoke;
    }
}

const CAPTURES: [(Page, Option<Example>, &str); 11] = [
    (Page::Editor, None, "editor"),
    (Page::Examples, Some(Example::Geometry), "geometry"),
    (Page::Examples, Some(Example::Lighting), "lighting"),
    (Page::Examples, Some(Example::Bloom), "bloom"),
    (Page::Learn, None, "learn"),
    (Page::Debug, None, "debug"),
    (Page::Performance, None, "performance"),
    (Page::Settings, None, "settings"),
    (Page::Settings, None, "settings-light"),
    (Page::Editor, None, "editor-compact"),
    (Page::Editor, None, "editor-compact-properties"),
];

pub struct Smoke {
    stage: usize,
    frames: u8,
    requested: bool,
    start: Instant,
}

impl Smoke {
    pub fn new() -> Self {
        Self {
            stage: 0,
            frames: 0,
            requested: false,
            start: Instant::now(),
        }
    }

    fn before(&mut self, shell: &mut Shell, ctx: &egui::Context) {
        assert!(self.start.elapsed().as_secs() < 90, "UI screenshot timeout");
        let screenshot = ctx.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(Arc::clone(image)),
                _ => None,
            })
        });
        if self.requested
            && let Some(image) = screenshot
        {
            let (_, _, name) = CAPTURES[self.stage];
            check_capture(&image, name);
            if name == "editor" {
                check_editor_depth(&image, ctx, shell.layout.expect("captured editor layout"));
            }
            self.stage += 1;
            self.frames = 0;
            self.requested = false;
        }
        if self.stage == CAPTURES.len() {
            println!("ASTERIVE_UI_SMOKE_OK captures={}", CAPTURES.len());
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if self.frames == 0 {
            let (page, example, name) = CAPTURES[self.stage];
            if let Some(example) = example {
                shell.state.select_example(example);
            }
            shell.state.select_page(page);
            if name == "settings-light" {
                shell.state.effective.dark = false;
                shell.state.draft = shell.state.effective;
            } else if name == "editor-compact-properties" {
                shell.panels.compact = Some(ui::editor_panels::Dock::Properties);
            } else if name == "editor-compact" {
                shell.state.effective.dark = true;
                shell.state.effective.scale_percent = 125;
                shell.state.draft = shell.state.effective;
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::Vec2::new(
                    960.0, 720.0,
                )));
            }
        }
    }

    fn after(&mut self, ctx: &egui::Context, layout: ui::LayoutMetrics) {
        if self.stage == CAPTURES.len() {
            return;
        }
        self.frames = self.frames.saturating_add(1);
        if self.frames >= 5 && !self.requested {
            assert_layout(layout, ctx.content_rect());
            self.requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        ctx.request_repaint();
    }
}

fn assert_layout(layout: ui::LayoutMetrics, screen: egui::Rect) {
    // All bounds are in logical points. A screenshot containing a logo is
    // not sufficient evidence that the workspace is still visible.
    let max_header = if screen.width() >= 1280.0 {
        140.0
    } else if screen.width() >= 1150.0 {
        205.0
    } else {
        250.0
    };
    assert!(
        layout.header.height() > 0.0 && layout.header.height() <= max_header,
        "Header consumes the window: {layout:?}, screen={screen:?}"
    );
    assert!(
        layout.header.contains_rect(layout.settings),
        "Settings icon outside header: {layout:?}"
    );
    if let Some(filter) = layout.filter {
        assert!(
            layout.header.contains_rect(filter),
            "Filter icon outside header: {layout:?}"
        );
        assert!(
            !layout.settings.intersects(filter),
            "Overlapping utility icons: {layout:?}"
        );
    }
    assert!(
        layout.workspace.height() >= (screen.height() * 0.22).max(100.0)
            && layout.workspace.width() >= 100.0,
        "Workspace too small: {layout:?}, screen={screen:?}"
    );
    assert!(
        layout.workspace.top() >= layout.header.bottom() - 1.0,
        "Header overlaps workspace: {layout:?}"
    );
}

/// Read pixels from the actual native screenshot, not merely from palette
/// constants. Coordinates are derived from the panel bounds of that frame.
fn check_editor_depth(image: &ColorImage, ctx: &egui::Context, layout: ui::LayoutMetrics) {
    use egui::{Color32, Id, Pos2, containers::panel::PanelState};
    use ui::theme::{Surface, surface_color};

    let screen = ctx.content_rect();
    let sample = |point: Pos2| -> Color32 {
        let x =
            (((point.x - screen.left()) / screen.width()) * image.size[0] as f32).floor() as usize;
        let y =
            (((point.y - screen.top()) / screen.height()) * image.size[1] as f32).floor() as usize;
        image.pixels[y.min(image.size[1] - 1) * image.size[0] + x.min(image.size[0] - 1)]
    };
    let rgb_sum = |c: Color32| u16::from(c.r()) + u16::from(c.g()) + u16::from(c.b());
    let delta = |a: Color32, b: Color32| {
        a.r()
            .abs_diff(b.r())
            .max(a.g().abs_diff(b.g()))
            .max(a.b().abs_diff(b.b()))
    };
    let mut colors = Vec::new();
    for (id, kind) in [
        ("editor_elements", Surface::Elements),
        ("editor_properties", Surface::Properties),
        ("editor_files", Surface::Files),
    ] {
        let rect = PanelState::load(ctx, Id::new(id))
            .expect("visible wide editor panel")
            .rect;
        // The narrow outer padding is free of text and nested groups.
        let x = rect.right() - 4.0;
        let point = Pos2::new(x, rect.bottom() - 5.0);
        let actual = sample(point);
        let upper = sample(Pos2::new(x, rect.top() + 5.0));
        assert!(
            rgb_sum(upper) >= rgb_sum(actual) + 18,
            "Surface is flat: {id}, upper={upper:?}, bottom={actual:?}"
        );
        let expected = surface_color(true, kind);
        assert!(
            delta(actual, expected) <= 8,
            "Rendered {id} differs from intended surface: {actual:?} / {expected:?}"
        );
        colors.push(actual);
    }
    assert!(rgb_sum(colors[1]) >= rgb_sum(colors[0]) + 15);
    assert!(rgb_sum(colors[2]) >= rgb_sum(colors[1]) + 15);
    let x = layout.header.right() - 5.0;
    let header_top = sample(Pos2::new(x, layout.header.top() + 5.0));
    let header_bottom = sample(Pos2::new(x, layout.header.bottom() - 5.0));
    assert!(
        rgb_sum(header_top) >= rgb_sum(header_bottom) + 18,
        "Header surface is flat: {header_top:?} / {header_bottom:?}"
    );
    // Stay between the 32-point grid lines, away from the empty-scene card.
    let origin = layout.workspace.left_top();
    let near = sample(origin + egui::vec2(4.0, 48.0));
    let far = sample(origin + egui::vec2(28.0, 48.0));
    assert!(
        rgb_sum(far) >= rgb_sum(near) + 10,
        "Inset shadow not visible: near={near:?}, far={far:?}"
    );
    println!("ASTERIVE_EDITOR_DEPTH_OK panels={colors:?} edge={near:?} interior={far:?}");
}

fn check_capture(image: &ColorImage, name: &str) {
    assert!(
        image.size[0] >= 800 && image.size[1] >= 500,
        "Invalid native window size"
    );
    let red = image
        .pixels
        .iter()
        .filter(|p| {
            p.r() > 120 && p.r() > p.g().saturating_add(35) && p.r() > p.b().saturating_add(25)
        })
        .count();
    assert!(
        red >= 40,
        "Red EN DEV markers absent in {name}: {red} pixels"
    );
    // Branding must actually be rendered in the upper-left header, not
    // merely embedded as an unused asset.
    let logo_blue = (0..image.size[1].min(110))
        .flat_map(|y| (0..image.size[0].min(105)).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let p = image.pixels[y * image.size[0] + x];
            p.b() > 110 && p.b() > p.r().saturating_add(55) && p.g() > 65
        })
        .count();
    assert!(
        logo_blue >= 70,
        "Asterive logo not visible in {name}: {logo_blue}"
    );
    std::fs::create_dir_all("test-output/ui-smoke").expect("create output directory");
    let file = std::fs::File::create(format!("test-output/ui-smoke/{name}.ppm"))
        .expect("create screenshot");
    let mut writer = BufWriter::new(file);
    writeln!(writer, "P6\n{} {}\n255", image.size[0], image.size[1]).expect("PPM header");
    for pixel in &image.pixels {
        writer
            .write_all(&[pixel.r(), pixel.g(), pixel.b()])
            .expect("PPM pixel");
    }
    writer.flush().expect("flush screenshot");
    println!("ASTERIVE_UI_CAPTURE {name} red_pixels={red} logo_pixels={logo_blue}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Pos2, RawInput, Rect, Vec2};

    #[test]
    fn all_pages_render_headlessly_at_desktop_and_compact_sizes() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        for (size, dark, scale) in [
            ([1440.0, 900.0], true, 100),
            ([800.0, 640.0], true, 100),
            ([1440.0, 900.0], false, 100),
            ([960.0, 720.0], true, 125),
        ] {
            shell.state.effective.dark = dark;
            shell.state.effective.scale_percent = scale;
            shell.state.draft = shell.state.effective;
            for page in Page::ALL {
                shell.state.select_page(page);
                let output = ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::from(size))),
                        ..Default::default()
                    },
                    |ctx| shell.draw(ctx),
                );
                assert!(!output.shapes.is_empty(), "{page:?} {size:?}");
            }
            for example in Example::ALL {
                shell.state.select_example(example);
                let output = ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::from(size))),
                        ..Default::default()
                    },
                    |ctx| shell.draw(ctx),
                );
                assert!(!output.shapes.is_empty(), "{example:?}");
            }
        }
    }
    #[test]
    fn header_reserves_only_its_rows_across_sizes_and_pages() {
        for (size, scale) in [
            ([1920.0, 1080.0], 100),
            ([1440.0, 900.0], 100),
            ([1150.0, 760.0], 100),
            ([800.0, 640.0], 100),
            ([960.0, 720.0], 125),
            ([1650.0, 896.0], 90),
        ] {
            let ctx = egui::Context::default();
            let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
            shell.state.effective.scale_percent = scale;
            shell.state.draft = shell.state.effective;
            for page in Page::ALL {
                shell.state.select_page(page);
                let mut output = None;
                for _ in 0..4 {
                    output = Some(ctx.run(
                        RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::from(size))),
                            ..Default::default()
                        },
                        |ctx| shell.draw(ctx),
                    ));
                }
                let layout = shell.layout.expect("panel geometry");
                assert_layout(layout, ctx.content_rect());
                assert_eq!(layout.filter.is_some(), page == Page::Editor);
                let output = output.expect("painted frame");
                let mut visible = Vec::new();
                for shape in &output.shapes {
                    collect_visible_text(&shape.shape, shape.clip_rect, &mut visible);
                }
                let mut header_labels = Vec::new();
                for shape in &output.shapes {
                    collect_visible_text(
                        &shape.shape,
                        shape.clip_rect.intersect(layout.header),
                        &mut header_labels,
                    );
                }
                for label in ["Éditeur", "Apprendre", "Diagnostic"] {
                    assert!(
                        header_labels.iter().any(|text| text == label),
                        "Hidden {label}, {page:?} {size:?} {scale}%"
                    );
                }
                for (title, owner) in [
                    ("Guide", asterive::model::Workspace::Learn),
                    ("Exemples", asterive::model::Workspace::Learn),
                    ("Debug", asterive::model::Workspace::Diagnostic),
                    ("Performances", asterive::model::Workspace::Diagnostic),
                ] {
                    assert_eq!(
                        header_labels.iter().any(|text| text == title),
                        page.workspace() == Some(owner),
                        "Related tab {title}: {page:?} {size:?} {scale}%"
                    );
                }
                if page == Page::Editor {
                    assert!(
                        visible.iter().any(|text| text == "SCÈNE VIERGE"),
                        "Scene hidden at {size:?} {scale}%"
                    );
                }
            }
        }
    }

    fn collect_visible_text(shape: &egui::epaint::Shape, clip: Rect, labels: &mut Vec<String>) {
        match shape {
            egui::epaint::Shape::Text(text) => {
                let bounds = text.visual_bounding_rect();
                if clip.expand(1.0).contains_rect(bounds) {
                    labels.push(text.galley.text().trim().to_owned());
                }
            }
            egui::epaint::Shape::Vec(children) => {
                for child in children {
                    collect_visible_text(child, clip, labels);
                }
            }
            _ => {}
        }
    }

    fn collect_text(shape: &egui::epaint::Shape, labels: &mut Vec<String>) {
        match shape {
            egui::epaint::Shape::Text(text) => labels.push(text.galley.text().trim().to_owned()),
            egui::epaint::Shape::Vec(children) => {
                for child in children {
                    collect_text(child, labels);
                }
            }
            _ => {}
        }
    }

    #[test]
    fn workspace_controls_do_not_leak_into_other_pages() {
        for size in [[1440.0, 900.0], [800.0, 640.0]] {
            for page in Page::ALL {
                let ctx = egui::Context::default();
                let mut shell =
                    Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
                shell.state.select_page(page);
                let mut labels = Vec::new();
                // Let the layout settle before reading the actual painted text.
                for _ in 0..3 {
                    let output = ctx.run(
                        RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::from(size))),
                            ..Default::default()
                        },
                        |ctx| shell.draw(ctx),
                    );
                    labels.clear();
                    for shape in &output.shapes {
                        collect_text(&shape.shape, &mut labels);
                    }
                }
                let count = |label: &str| labels.iter().filter(|s| s.as_str() == label).count();
                for (title, owner) in [
                    ("Projet", Page::Editor),
                    ("Scène", Page::Editor),
                    ("Outils de diagnostic", Page::Debug),
                ] {
                    // egui menu buttons may include a disclosure glyph in the
                    // same galley; inspect the actual visible text.
                    let present = labels
                        .iter()
                        .any(|label| label.trim_end_matches(['▾', '▼', ' ']) == title);
                    assert_eq!(present, page == owner, "{title}: {page:?} {size:?}");
                }
                let layout = shell.layout.expect("rendered utility icons");
                assert_eq!(
                    layout.filter.is_some(),
                    page == Page::Editor,
                    "{page:?} {size:?}"
                );
                assert!(layout.header.contains_rect(layout.settings));
                assert_eq!(
                    count("Préférences actives"),
                    (page == Page::Settings) as usize,
                    "{page:?} {size:?}"
                );
                assert_eq!(
                    count("Exemples prêts à l'emploi"),
                    (page == Page::Examples && size[0] >= 1000.0) as usize,
                    "{page:?} {size:?}"
                );
                assert_eq!(
                    count("Laboratoire d'exemples"),
                    (page == Page::Examples) as usize,
                    "{page:?} {size:?}"
                );
                assert_eq!(
                    count("Journal de l'éditeur"),
                    (page == Page::Editor) as usize,
                    "{page:?} {size:?}"
                );
                assert_eq!(
                    count("Console"),
                    (page == Page::Debug) as usize,
                    "{page:?} {size:?}"
                );
                for title in [
                    "Hiérarchie",
                    "Calques",
                    "Inspecteur de propriétés",
                    "Fichiers du projet",
                ] {
                    assert_eq!(
                        count(title),
                        (page == Page::Editor && size[0] >= 1240.0 && size[1] >= 700.0) as usize,
                        "{title}: {page:?} {size:?}"
                    );
                }
                assert_eq!(
                    count("Stress de l'interface"),
                    (page == Page::Performance) as usize,
                    "{page:?} {size:?}"
                );
            }
        }
    }
    #[test]
    fn editor_docks_hide_reopen_and_compact_inspector_renders() {
        use ui::editor_panels::Dock;
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        let paint = |shell: &mut Shell, size: [f32; 2]| {
            let mut labels = Vec::new();
            for _ in 0..3 {
                let output = ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::from(size))),
                        ..Default::default()
                    },
                    |ctx| shell.draw(ctx),
                );
                labels.clear();
                for shape in &output.shapes {
                    collect_text(&shape.shape, &mut labels);
                }
            }
            labels
        };
        for (dock, title) in [
            (Dock::Elements, "Hiérarchie"),
            (Dock::Properties, "Inspecteur de propriétés"),
            (Dock::Files, "Fichiers du projet"),
        ] {
            shell.panels.toggle(dock, true);
            assert!(
                !paint(&mut shell, [1440.0, 900.0])
                    .iter()
                    .any(|s| s == title)
            );
            shell.panels.toggle(dock, true);
            assert!(
                paint(&mut shell, [1440.0, 900.0])
                    .iter()
                    .any(|s| s == title)
            );
        }
        shell.panels.toggle(Dock::Properties, false);
        let labels = paint(&mut shell, [800.0, 640.0]);
        assert!(labels.iter().any(|s| s == "Inspecteur de propriétés"));
        assert!(labels.iter().any(|s| s == "Aucun élément sélectionné"));
        assert!(!labels.iter().any(|s| s == "Hiérarchie"));
        shell.state.select_page(Page::Examples);
        assert!(
            !paint(&mut shell, [800.0, 640.0])
                .iter()
                .any(|s| s == "Inspecteur de propriétés")
        );
    }
    fn menu_target(output: &egui::FullOutput, label: &str) -> Pos2 {
        header_menu_target(output, Rect::EVERYTHING, label)
    }

    fn header_menu_target(
        output: &egui::FullOutput,
        header: Rect,
        label: &str,
    ) -> Pos2 {
        fn target(shape: &egui::epaint::Shape, clip: Rect, label: &str) -> Option<Pos2> {
            match shape {
                egui::epaint::Shape::Text(text) if text.galley.text().trim() == label => {
                    let bounds = text.visual_bounding_rect();
                    clip.expand(1.0)
                        .contains_rect(bounds)
                        .then(|| bounds.center())
                }
                egui::epaint::Shape::Vec(children) => children
                    .iter()
                    .rev()
                    .find_map(|child| target(child, clip, label)),
                _ => None,
            }
        }
        output
            .shapes
            .iter()
            .rev()
            .find_map(|shape| target(&shape.shape, shape.clip_rect.intersect(header), label))
            .unwrap_or_else(|| panic!("Missing visible menu target: {label}"))
    }

    fn menu_frame(
        ctx: &egui::Context,
        shell: &mut Shell,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 900.0))),
                events,
                ..Default::default()
            },
            |ctx| shell.draw(ctx),
        )
    }

    fn menu_click(
        ctx: &egui::Context,
        shell: &mut Shell,
        output: &egui::FullOutput,
        label: &str,
    ) -> egui::FullOutput {
        menu_click_at(ctx, shell, menu_target(output, label), label)
    }

    fn menu_click_at(
        ctx: &egui::Context,
        shell: &mut Shell,
        pos: Pos2,
        label: &str,
    ) -> egui::FullOutput {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let press = menu_frame(
            ctx,
            shell,
            vec![egui::Event::PointerMoved(pos), button(true)],
        );
        let release = menu_frame(ctx, shell, vec![button(false)]);
        for frame in [press, release] {
            assert!(
                !frame.viewport_output[&egui::ViewportId::ROOT]
                    .commands
                    .contains(&egui::ViewportCommand::StartDrag),
                "Menu click initiated native drag: {label}"
            );
        }
        // The popup has an initial sizing pass and a 60 ms reveal.
        // Allow six frames at the default test dt, including hit-test refresh.
        for _ in 0..6 {
            let _ = menu_frame(ctx, shell, Vec::new());
        }
        menu_frame(ctx, shell, Vec::new())
    }

    #[test]
    fn dropdowns_navigate_and_filter_the_actual_editor() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let mut output = menu_frame(&ctx, &mut shell, Vec::new());
        for (group, page, action) in [
            ("Apprendre", Page::Examples, "Exemples"),
            ("Diagnostic", Page::Performance, "Performances"),
            ("Apprendre", Page::Learn, "Guide"),
            ("Diagnostic", Page::Debug, "Console et debug"),
        ] {
            output = menu_click(&ctx, &mut shell, &output, group);
            output = menu_click(&ctx, &mut shell, &output, action);
            assert_eq!(shell.state.page, page);
        }
        // Related pages are accessible directly, without opening another popup.
        let pos = header_menu_target(
            &output,
            shell.layout.expect("layout").header,
            "Performances",
        );
        output = menu_click_at(&ctx, &mut shell, pos, "Performances");
        assert_eq!(shell.state.page, Page::Performance);
        output = menu_click(&ctx, &mut shell, &output, "Debug");
        assert_eq!(shell.state.page, Page::Debug);
        output = menu_click(&ctx, &mut shell, &output, "Apprendre");
        output = menu_click(&ctx, &mut shell, &output, "Guide");
        output = menu_click(&ctx, &mut shell, &output, "Exemples");
        assert_eq!(shell.state.page, Page::Examples);
        output = menu_click(&ctx, &mut shell, &output, "Guide");
        assert_eq!(shell.state.page, Page::Learn);
        let _ = menu_click(&ctx, &mut shell, &output, "Éditeur");
        assert_eq!(shell.state.page, Page::Editor);
        let filter_pos = shell
            .layout
            .expect("editor layout")
            .filter
            .expect("filter icon")
            .center();
        output = menu_click_at(&ctx, &mut shell, filter_pos, "Fenêtres");
        output = menu_click(&ctx, &mut shell, &output, "Afficher la hiérarchie");
        let mut labels = Vec::new();
        for shape in &output.shapes {
            collect_text(&shape.shape, &mut labels);
        }
        assert!(!labels.iter().any(|s| s == "Hiérarchie"));
        assert!(labels.iter().any(|s| s == "Calques"));
        output = menu_click(&ctx, &mut shell, &output, "Afficher le journal");
        assert!(!shell.state.effective.console);
        output = menu_click(&ctx, &mut shell, &output, "Afficher la hiérarchie");
        labels.clear();
        for shape in &output.shapes {
            collect_text(&shape.shape, &mut labels);
        }
        assert!(labels.iter().any(|s| s == "Hiérarchie"));
        // Escape closes the popup; the gear must remain a genuine button.
        let _ = menu_frame(
            &ctx,
            &mut shell,
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let settings_pos = shell.layout.expect("editor layout").settings.center();
        let _ = menu_click_at(&ctx, &mut shell, settings_pos, "Réglages");
        assert_eq!(shell.state.page, Page::Settings);
    }
    fn has_vertical_divider(shape: &egui::epaint::Shape, x: f32) -> bool {
        match shape {
            egui::epaint::Shape::LineSegment { points, stroke } => {
                stroke.width > 0.0
                    && stroke.color != egui::Color32::TRANSPARENT
                    && (points[0].x - x).abs() <= 1.5
                    && (points[1].x - x).abs() <= 1.5
                    && (points[1].y - points[0].y).abs() > 80.0
            }
            egui::epaint::Shape::Vec(children) => {
                children.iter().any(|child| has_vertical_divider(child, x))
            }
            _ => false,
        }
    }

    #[test]
    fn editor_resize_handle_is_quiet_until_hover_and_remains_draggable() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        let id = egui::Id::new("editor_elements").with("__resize");
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let idle = menu_frame(&ctx, &mut shell, Vec::new());
        let pos = ctx
            .read_response(id)
            .expect("left dock resize grip")
            .rect
            .center();
        assert!(
            !idle
                .shapes
                .iter()
                .any(|s| has_vertical_divider(&s.shape, pos.x))
        );
        let _ = menu_frame(&ctx, &mut shell, vec![egui::Event::PointerMoved(pos)]);
        let hover = menu_frame(&ctx, &mut shell, Vec::new());
        assert_eq!(
            hover.platform_output.cursor_icon,
            egui::CursorIcon::ResizeHorizontal
        );
        assert!(
            hover
                .shapes
                .iter()
                .any(|s| has_vertical_divider(&s.shape, pos.x))
        );

        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = menu_frame(&ctx, &mut shell, vec![button(pos, true)]);
        let moved = pos + Vec2::new(32.0, 0.0);
        let _ = menu_frame(&ctx, &mut shell, vec![egui::Event::PointerMoved(moved)]);
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let _ = menu_frame(&ctx, &mut shell, vec![button(moved, false)]);
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let new_pos = ctx
            .read_response(id)
            .expect("resized left dock")
            .rect
            .center();
        assert!(
            new_pos.x > pos.x + 10.0,
            "resize grip did not move: {pos:?} -> {new_pos:?}"
        );
        assert_layout(shell.layout.expect("resized workspace"), ctx.content_rect());
    }
}
