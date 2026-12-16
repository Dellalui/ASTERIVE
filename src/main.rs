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

fn window_options(args: impl IntoIterator<Item = String>) -> eframe::NativeOptions {
    let mut native = false;
    // Windows desktop drag was smoother with AutoNoVsync on the reported setup.
    let mut no_vsync = cfg!(target_os = "windows");
    for arg in args {
        match arg.as_str() {
            "--native-titlebar" => native = true,
            "--vsync" => no_vsync = false,
            "--no-vsync" => no_vsync = true,
            _ => {}
        }
    }
    let mut options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default().with_decorations(native),
        ..Default::default()
    };
    if no_vsync {
        options.vsync = false;
        options.wgpu_options.present_mode = wgpu::PresentMode::AutoNoVsync;
    }
    options
}

#[cfg(windows)]
fn instance_lock(path: &std::path::Path) -> std::io::Result<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .share_mode(0)
        .open(path)
}

fn main() -> eframe::Result {
    #[cfg(windows)]
    let _instance = {
        let path = std::env::temp_dir().join("asterive-desktop.instance");
        match instance_lock(&path) {
            Ok(file) => file,
            Err(error) if error.raw_os_error() == Some(32) => {
                eprintln!("ASTERIVE est déjà ouvert. Aucun second démarrage.");
                return Ok(());
            }
            Err(error) => {
                eprintln!("Impossible de verrouiller le démarrage : {error}");
                std::process::exit(1);
            }
        }
    };
    let smoke = std::env::args().any(|arg| arg == "--smoke-ui");
    let base = window_options(std::env::args().skip(1));
    let custom_chrome = base.viewport.decorations == Some(false);
    let options = eframe::NativeOptions {
        viewport: base
            .viewport
            .with_title("ASTERIVE Engine | Atelier graphique")
            .with_icon(Arc::new(ui::theme::icon()))
            .with_resizable(true)
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([960.0, 640.0]),
        persist_window: false,
        ..base
    };
    eframe::run_native(
        "Asterive",
        options,
        Box::new(move |cc| {
            let adapter = cc
                .wgpu_render_state
                .as_ref()
                .map(|state| {
                    ui::gpu::install(state);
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

const CAPTURES: [(Page, Option<Example>, &str); 16] = [
    (Page::Editor, None, "editor"),
    (Page::Examples, Some(Example::Geometry), "geometry"),
    (Page::Examples, Some(Example::Lighting), "lighting"),
    (Page::Examples, Some(Example::Bloom), "bloom"),
    (Page::Learn, None, "learn"),
    (Page::Debug, None, "debug"),
    (Page::Performance, None, "performance"),
    (Page::Settings, None, "settings"),
    (Page::Settings, None, "settings-light"),
    (Page::Editor, None, "engine-settings"),
    (Page::Editor, None, "stress-dock"),
    (Page::Editor, None, "floating-engine"),
    (Page::Editor, None, "redocked-right"),
    (Page::Editor, None, "editor-compact"),
    (Page::Editor, None, "editor-compact-properties"),
    (Page::Settings, None, "settings-compact"),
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
            if name.starts_with("settings") {
                assert_settings_geometry(
                    shell.settings_rect.expect("visible preferences modal"),
                    ctx.content_rect(),
                );
                assert_eq!(shell.state.page, Page::Editor);
            }
            if name == "editor" {
                check_editor_depth(
                    &image,
                    ctx,
                    shell.layout.expect("captured editor layout"),
                    shell.panels.rects,
                );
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
            shell.settings_open = false;
            let (page, example, name) = CAPTURES[self.stage];
            if let Some(example) = example {
                shell.state.select_example(example);
            }
            shell.state.select_page(page);
            if name == "settings-light" {
                shell.state.effective.dark = false;
                shell.state.draft = shell.state.effective;
            } else if matches!(
                name,
                "engine-settings" | "stress-dock" | "floating-engine" | "redocked-right"
            ) {
                use ui::dock_layout::{Dock, Place, Zone};
                shell.state.effective.dark = true;
                shell.state.draft = shell.state.effective;
                match name {
                    "engine-settings" => shell.panels.layout.open(Dock::Engine),
                    "stress-dock" => shell.panels.layout.open(Dock::Stress),
                    "floating-engine" => shell.panels.layout.move_to(Dock::Engine, Place::Floating),
                    "redocked-right" => shell
                        .panels
                        .layout
                        .move_to(Dock::Engine, Place::Docked(Zone::RightLower)),
                    _ => unreachable!(),
                }
            } else if name == "editor-compact-properties" {
                shell.panels.compact = Some(ui::dock_layout::Dock::Properties);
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

fn assert_settings_geometry(rect: egui::Rect, screen: egui::Rect) {
    assert!(
        screen.expand(1.0).contains_rect(rect),
        "Preferences outside screen: {rect:?} / {screen:?}"
    );
    assert!(
        (rect.center() - screen.center()).length() <= 4.0,
        "Preferences not centered: {rect:?} / {screen:?}"
    );
    assert!(
        rect.width() <= 510.0 && rect.height() <= screen.height() - 20.0,
        "Preferences take too much room: {rect:?} / {screen:?}"
    );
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
fn check_editor_depth(
    image: &ColorImage,
    ctx: &egui::Context,
    layout: ui::LayoutMetrics,
    zones: [Option<egui::Rect>; 6],
) {
    use egui::{Color32, Pos2};
    use ui::dock_layout::Zone;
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
    for (zone, kind) in [
        (Zone::Left, Surface::Elements),
        (Zone::Right, Surface::Properties),
        (Zone::LeftLower, Surface::Files),
    ] {
        let id = zone.title();
        let rect = zones[zone as usize].expect("visible wide editor panel");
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
    // The projected grid replaces the flat card. Check the cube and both world axes.
    let view = layout.workspace;
    let center = sample(view.center() + egui::vec2(0.0, 14.0));
    assert!(rgb_sum(center) > 250, "Missing cube: {center:?}");
    let (mut red, mut blue, mut dark) = (0, 0, 0);
    for y in 48..view.height() as usize - 30 {
        for x in 12..view.width() as usize - 12 {
            let c = sample(view.min + egui::vec2(x as f32, y as f32));
            red += usize::from(c.r() > 140 && c.b() < 110);
            blue += usize::from(c.b() > 140 && c.r() < 110);
            dark += usize::from(rgb_sum(c) < 60);
        }
    }
    assert!(
        red > 20 && blue > 20 && dark > 1000,
        "Grid: {red} {blue} {dark}"
    );
    println!("ASTERIVE_EDITOR_DEPTH_OK panels={colors:?} cube={center:?}");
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

    #[cfg(windows)]
    #[test]
    fn exclusive_instance_releases_on_drop() {
        let name = format!("asterive-{}.test-lock", std::process::id());
        let path = std::env::temp_dir().join(name);
        let first = instance_lock(&path).unwrap();
        let other = instance_lock(&path).unwrap_err();
        assert_eq!(other.raw_os_error(), Some(32));
        drop(first);
        drop(instance_lock(&path).unwrap());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn titlebar_and_presentation_are_independent() {
        let options = |args: &[&str]| window_options(args.iter().map(|s| s.to_string()));
        let normal = options(&[]);
        assert_eq!(normal.viewport.decorations, Some(false));
        assert_eq!(normal.vsync, !cfg!(target_os = "windows"));
        let synced = options(&["--vsync"]);
        assert!(synced.vsync);
        let default_mode = eframe::NativeOptions::default().wgpu_options.present_mode;
        assert_eq!(synced.wgpu_options.present_mode, default_mode);
        assert!(options(&["--no-vsync", "--vsync"]).vsync);
        assert!(!options(&["--vsync", "--no-vsync"]).vsync);
        let fast = options(&["--no-vsync"]);
        assert_eq!(fast.viewport.decorations, Some(false));
        assert!(!fast.vsync);
        assert_eq!(
            fast.wgpu_options.present_mode,
            wgpu::PresentMode::AutoNoVsync
        );
        let expected = if cfg!(target_os = "windows") {
            wgpu::PresentMode::AutoNoVsync
        } else {
            default_mode
        };
        assert_eq!(normal.wgpu_options.present_mode, expected);
        for args in [
            ["--native-titlebar", "--custom-titlebar"],
            ["--custom-titlebar", "--native-titlebar"],
        ] {
            let native = options(&args);
            assert_eq!(native.viewport.decorations, Some(true));
            assert_eq!(native.vsync, normal.vsync);
            assert_eq!(native.wgpu_options.present_mode, expected);
        }
    }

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
                shell.settings_open = false;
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
                shell.settings_open = false;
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
                shell.settings_open = false;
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
                let editor = matches!(
                    page,
                    Page::Editor | Page::Debug | Page::Performance | Page::Settings
                );
                assert_eq!(layout.filter.is_some(), editor);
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
                    // Diagnostics are no longer page-level tabs; they live in the scene workspace.
                ] {
                    assert_eq!(
                        header_labels.iter().any(|text| text == title),
                        page.workspace() == Some(owner),
                        "Related tab {title}: {page:?} {size:?} {scale}%"
                    );
                }
                if editor {
                    assert!(
                        visible.iter().any(|text| text == "Perspective"),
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
        use ui::dock_layout::{Dock, Zone};
        for size in [[1440.0, 900.0], [800.0, 640.0]] {
            let wide = size[0] >= 1240.0;
            for page in Page::ALL {
                let ctx = egui::Context::default();
                let mut shell =
                    Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
                shell.state.select_page(page);
                let mut labels = Vec::new();
                for _ in 0..4 {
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
                let has = |label: &str| labels.iter().any(|s| s == label);
                let editor = matches!(
                    page,
                    Page::Editor | Page::Debug | Page::Performance | Page::Settings
                );
                assert_eq!(has("Projet"), editor);
                assert_eq!(has("Scène"), editor);
                assert_eq!(has("Préférences actives"), page == Page::Settings);
                if page == Page::Settings {
                    assert!(shell.settings_open);
                    assert_settings_geometry(shell.settings_rect.unwrap(), ctx.content_rect());
                }
                assert_eq!(
                    has("Exemples prêts à l'emploi"),
                    page == Page::Examples && size[0] >= 1000.0
                );
                assert_eq!(has("Laboratoire d'exemples"), page == Page::Examples);
                assert_eq!(has("Aucun projet ouvert"), editor && wide);
                assert_eq!(has("Aucun élément sélectionné"), editor && wide);
                assert_eq!(
                    has("Contrôler l'interface"),
                    matches!(page, Page::Editor | Page::Settings) && wide
                );
                assert_eq!(has("Debug 3D"), page == Page::Debug);
                assert_eq!(has("Mesures moteur"), page == Page::Performance);
                assert!(!has("Stress de l'interface"), "stress has its own dock");
                assert_eq!(shell.layout.unwrap().filter.is_some(), editor);
                if editor {
                    assert!(has("Perspective"), "{page:?} {size:?}");
                    if wide {
                        assert!(shell.panels.rects[Zone::LeftLower as usize].is_some());
                        let expected = match page {
                            Page::Debug => Dock::Debug,
                            Page::Performance => Dock::Performance,
                            _ => Dock::Console,
                        };
                        assert_eq!(shell.panels.layout.selected(Zone::Bottom), Some(expected));
                    }
                } else {
                    assert!(shell.panels.rects.iter().all(Option::is_none));
                }
            }
        }
    }

    #[test]
    fn editor_docks_hide_reopen_and_compact_inspector_renders() {
        use ui::dock_layout::Dock;
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        let paint = |shell: &mut Shell, size: [f32; 2]| {
            let mut labels = Vec::new();
            for _ in 0..4 {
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
            (Dock::Hierarchy, "Cube · 1 m"),
            (Dock::Layers, "Aucun calque créé."),
            (Dock::Properties, "Aucun élément sélectionné"),
            (Dock::Files, "Aucun projet ouvert"),
        ] {
            shell.panels.open(dock, true);
            assert!(
                paint(&mut shell, [1440.0, 900.0])
                    .iter()
                    .any(|s| s == title)
            );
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
        let before = shell.panels.layout.clone();
        shell.panels.toggle(Dock::Properties, false);
        let labels = paint(&mut shell, [800.0, 640.0]);
        assert!(labels.iter().any(|s| s == "Aucun élément sélectionné"));
        assert!(!labels.iter().any(|s| s == "Cube · 1 m"));
        assert_eq!(shell.panels.layout, before);
        shell.state.select_page(Page::Examples);
        assert!(
            !paint(&mut shell, [800.0, 640.0])
                .iter()
                .any(|s| s == "Aucun élément sélectionné")
        );
    }

    fn menu_target(output: &egui::FullOutput, label: &str) -> Pos2 {
        header_menu_target(output, Rect::EVERYTHING, label)
    }

    fn header_menu_target(output: &egui::FullOutput, header: Rect, label: &str) -> Pos2 {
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
        use ui::dock_layout::{Dock, Place, Zone};
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let mut output = menu_frame(&ctx, &mut shell, Vec::new());
        for (group, destination, page) in [
            ("Apprendre", "Exemples", Page::Examples),
            ("Diagnostic", "Performances", Page::Editor),
            ("Apprendre", "Guide", Page::Learn),
            ("Diagnostic", "Debug", Page::Editor),
        ] {
            output = menu_click(&ctx, &mut shell, &output, group);
            output = menu_click(&ctx, &mut shell, &output, destination);
            assert_eq!(shell.state.page, page);
        }
        assert_eq!(
            shell.panels.layout.selected(Zone::Bottom),
            Some(Dock::Debug)
        );
        let bottom = shell.panels.rects[Zone::Bottom as usize].unwrap();
        let pos = header_menu_target(&output, bottom, "Perf.");
        output = menu_click_at(&ctx, &mut shell, pos, "Perf.");
        assert_eq!(
            shell.panels.layout.selected(Zone::Bottom),
            Some(Dock::Performance)
        );
        let pos = header_menu_target(&output, bottom, "Stress");
        output = menu_click_at(&ctx, &mut shell, pos, "Stress");
        assert_eq!(
            shell.panels.layout.selected(Zone::Bottom),
            Some(Dock::Stress)
        );
        let output = menu_click(&ctx, &mut shell, &output, "Exécuter le stress interface");
        assert!(
            shell
                .state
                .diagnostics
                .iter()
                .any(|item| item.title == "Stress interface terminé")
        );
        let right = shell.panels.rects[Zone::Right as usize].unwrap();
        let pos = header_menu_target(&output, right, "Aperçu 3D");
        let _ = menu_click_at(&ctx, &mut shell, pos, "Aperçu 3D");
        assert_eq!(
            shell.panels.layout.selected(Zone::Right),
            Some(Dock::Engine)
        );
        let filter = shell.layout.unwrap().filter.unwrap().center();
        let mut output = menu_click_at(&ctx, &mut shell, filter, "Fenêtres");
        output = menu_click(&ctx, &mut shell, &output, "Afficher la hiérarchie");
        assert_eq!(shell.panels.layout.place(Dock::Hierarchy), Place::Hidden);
        assert_eq!(shell.panels.layout.selected(Zone::Left), Some(Dock::Layers));
        output = menu_click(&ctx, &mut shell, &output, "Afficher le journal");
        assert!(!shell.state.effective.console);
        let _ = menu_click(&ctx, &mut shell, &output, "Afficher la hiérarchie");
        assert_eq!(
            shell.panels.layout.selected(Zone::Left),
            Some(Dock::Hierarchy)
        );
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
        let settings = shell.layout.unwrap().settings.center();
        let _ = menu_click_at(&ctx, &mut shell, settings, "Réglages");
        assert_eq!(shell.state.page, Page::Editor);
        assert!(shell.settings_open);
    }

    #[test]
    fn application_preferences_are_centered_modal_and_keep_workspace() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let output = menu_frame(&ctx, &mut shell, Vec::new());
        let before_layout = shell.panels.layout.clone();
        let before_scene = shell.layout.unwrap().workspace;
        let settings_pos = shell.layout.unwrap().settings.center();
        let output = menu_click_at(&ctx, &mut shell, settings_pos, "Réglages");
        assert!(shell.settings_open);
        assert_eq!(shell.state.page, Page::Editor);
        assert_eq!(shell.panels.layout, before_layout);
        assert_eq!(shell.layout.unwrap().workspace, before_scene);
        let rect = shell.settings_rect.unwrap();
        assert_settings_geometry(rect, ctx.content_rect());
        let title = header_menu_target(&output, rect, "Réglages de l'application");
        let output = drag_tab(&ctx, &mut shell, title, title + Vec2::new(40.0, 30.0));
        assert!(shell.settings_open);
        assert_eq!(shell.settings_rect.unwrap(), rect, "Modal must not move");
        let effective = shell.state.effective;
        let _ = menu_click(&ctx, &mut shell, &output, "Thème sombre");
        assert_ne!(shell.state.draft, effective);
        assert_eq!(shell.state.effective, effective);
        // A click on a background navigation control dismisses the modal,
        // but must not execute that background control.
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let output = menu_frame(&ctx, &mut shell, Vec::new());
        let header = shell.layout.unwrap().header;
        let pos = header_menu_target(&output, header, "Apprendre");
        let _ = menu_click_at(&ctx, &mut shell, pos, "Background navigation");
        assert!(!shell.settings_open);
        assert_eq!(shell.state.page, Page::Editor);
        assert!(!egui::Popup::is_any_open(&ctx));
        assert_eq!(shell.state.draft, effective);
        assert_eq!(shell.panels.layout, before_layout);
        assert_eq!(shell.layout.unwrap().workspace, before_scene);
    }

    #[test]
    fn preferences_modal_applies_and_closes_without_leaving_learning() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        shell.state.select_example(Example::Lighting);
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let pos = shell.layout.unwrap().settings.center();
        let output = menu_click_at(&ctx, &mut shell, pos, "Réglages");
        assert_eq!(shell.state.page, Page::Examples);
        let dark = shell.state.effective.dark;
        let output = menu_click(&ctx, &mut shell, &output, "Thème sombre");
        let output = menu_click(&ctx, &mut shell, &output, "Appliquer");
        assert_eq!(shell.state.effective.dark, !dark);
        assert!(shell.settings_open);
        let pos = header_menu_target(&output, shell.settings_rect.unwrap(), "Éditeur");
        let output = menu_click_at(&ctx, &mut shell, pos, "Éditeur");
        assert_eq!(shell.settings_tab, ui::SettingsTab::Editor);
        let _ = menu_click(&ctx, &mut shell, &output, "Grille 3D");
        assert_ne!(shell.state.draft, shell.state.effective);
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
        assert!(!shell.settings_open);
        assert_eq!(shell.state.draft, shell.state.effective);
        assert_eq!(shell.state.effective.dark, !dark);
        assert_eq!(shell.state.page, Page::Examples);
        assert_eq!(shell.state.example, Example::Lighting);
        let pos = shell.layout.unwrap().settings.center();
        let output = menu_click_at(&ctx, &mut shell, pos, "Réglages");
        let pos = header_menu_target(&output, shell.settings_rect.unwrap(), "Éditeur");
        let output = menu_click_at(&ctx, &mut shell, pos, "Éditeur");
        let _ = menu_click(&ctx, &mut shell, &output, "Réglages de l’aperçu 3D");
        assert!(!shell.settings_open);
        assert_eq!(shell.state.page, Page::Editor);
        assert_eq!(
            shell.panels.layout.selected(ui::dock_layout::Zone::Right),
            Some(ui::dock_layout::Dock::Engine)
        );
    }

    #[test]
    fn preference_tabs_share_draft_and_keep_dialog_centered() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let pos = shell.layout.unwrap().settings.center();
        let output = menu_click_at(&ctx, &mut shell, pos, "Réglages");
        let before = shell.state.effective;
        let output = menu_click(&ctx, &mut shell, &output, "Thème sombre");
        assert_ne!(shell.state.draft.dark, before.dark);
        let pos = header_menu_target(&output, shell.settings_rect.unwrap(), "Éditeur");
        let output = menu_click_at(&ctx, &mut shell, pos, "Éditeur");
        assert_eq!(shell.settings_tab, ui::SettingsTab::Editor);
        assert_settings_geometry(shell.settings_rect.unwrap(), ctx.content_rect());
        let mut labels = Vec::new();
        for shape in &output.shapes {
            collect_visible_text(
                &shape.shape,
                shape.clip_rect.intersect(shell.settings_rect.unwrap()),
                &mut labels,
            );
        }
        assert!(!labels.iter().any(|label| label == "Thème sombre"));
        assert!(labels.iter().any(|label| label == "Grille 3D"));
        let output = menu_click(&ctx, &mut shell, &output, "Grille 3D");
        assert_ne!(shell.state.draft.grid, before.grid);
        let pos = header_menu_target(&output, shell.settings_rect.unwrap(), "Aide");
        let output = menu_click_at(&ctx, &mut shell, pos, "Aide");
        assert_eq!(shell.settings_tab, ui::SettingsTab::Help);
        let output = menu_click(&ctx, &mut shell, &output, "Aide contextuelle");
        assert_ne!(shell.state.draft.help, before.help);
        assert_eq!(shell.state.effective, before);
        assert_ne!(shell.state.draft.dark, before.dark);
        assert_ne!(shell.state.draft.grid, before.grid);
        let _ = menu_click(&ctx, &mut shell, &output, "Appliquer");
        assert_eq!(shell.state.effective, shell.state.draft);
        assert_ne!(shell.state.effective.dark, before.dark);
        assert_ne!(shell.state.effective.grid, before.grid);
        assert_ne!(shell.state.effective.help, before.help);
        assert!(shell.settings_open);
        assert_settings_geometry(shell.settings_rect.unwrap(), ctx.content_rect());
    }

    fn drag_tab(
        ctx: &egui::Context,
        shell: &mut Shell,
        start: Pos2,
        end: Pos2,
    ) -> egui::FullOutput {
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = menu_frame(
            ctx,
            shell,
            vec![egui::Event::PointerMoved(start), button(start, true)],
        );
        let _ = menu_frame(
            ctx,
            shell,
            vec![egui::Event::PointerMoved(start.lerp(end, 0.25))],
        );
        let _ = menu_frame(ctx, shell, vec![egui::Event::PointerMoved(end)]);
        let _ = menu_frame(ctx, shell, Vec::new());
        let _ = menu_frame(ctx, shell, vec![button(end, false)]);
        let _ = menu_frame(ctx, shell, Vec::new());
        menu_frame(ctx, shell, Vec::new())
    }

    #[test]
    fn actual_tabs_drag_group_detach_and_redock() {
        use ui::dock_layout::{Dock, Place, Zone};
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let output = menu_frame(&ctx, &mut shell, Vec::new());
        let files = shell.panels.rects[Zone::LeftLower as usize].unwrap();
        let right = shell.panels.rects[Zone::Right as usize].unwrap();
        let start = header_menu_target(&output, files, "Fichiers");
        let output = drag_tab(&ctx, &mut shell, start, right.center());
        assert_eq!(
            shell.panels.layout.place(Dock::Files),
            Place::Docked(Zone::Right)
        );
        assert_eq!(shell.panels.layout.selected(Zone::Right), Some(Dock::Files));
        let right = shell.panels.rects[Zone::Right as usize].unwrap();
        let start = header_menu_target(&output, right, "Fichiers");
        let scene = shell.layout.unwrap().workspace.center();
        let output = drag_tab(&ctx, &mut shell, start, scene);
        assert_eq!(shell.panels.layout.place(Dock::Files), Place::Floating);
        let _ = menu_click(&ctx, &mut shell, &output, "Ré-ancrer");
        assert_eq!(
            shell.panels.layout.place(Dock::Files),
            Place::Docked(Zone::Right)
        );
        assert_layout(shell.layout.unwrap(), ctx.content_rect());
    }

    #[test]
    fn actual_drag_reorders_tabs_and_moves_entire_group() {
        use ui::dock_layout::{Dock, Place, Zone};
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let layers = shell.panels.tab_rects[Dock::Layers as usize].unwrap();
        let hierarchy = shell.panels.tab_rects[Dock::Hierarchy as usize].unwrap();
        let end = Pos2::new(hierarchy.left() + 4.0, hierarchy.center().y);
        let output = drag_tab(&ctx, &mut shell, layers.center(), end);
        assert_eq!(
            shell.panels.layout.group(Zone::Left).collect::<Vec<_>>(),
            vec![Dock::Layers, Dock::Hierarchy]
        );
        let left = shell.panels.rects[Zone::Left as usize].unwrap();
        let right = shell.panels.rects[Zone::Right as usize].unwrap();
        let grip = header_menu_target(&output, left, "::");
        let _ = drag_tab(&ctx, &mut shell, grip, right.center());
        assert_eq!(
            shell.panels.layout.place(Dock::Layers),
            Place::Docked(Zone::Right)
        );
        assert_eq!(
            shell.panels.layout.place(Dock::Hierarchy),
            Place::Docked(Zone::Right)
        );
        assert_eq!(shell.panels.layout.selected(Zone::Left), None);
        assert_eq!(
            shell.panels.layout.selected(Zone::Right),
            Some(Dock::Layers)
        );
    }

    #[test]
    fn tab_context_keeps_collapse_without_position_choices() {
        use ui::dock_layout::{Dock, Zone};
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let pos = shell.panels.tab_rects[Dock::Files as usize]
            .unwrap()
            .center();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let events = vec![egui::Event::PointerMoved(pos), button(true)];
        let _ = menu_frame(&ctx, &mut shell, events);
        let _ = menu_frame(&ctx, &mut shell, vec![button(false)]);
        for _ in 0..6 {
            let _ = menu_frame(&ctx, &mut shell, Vec::new());
        }
        let output = menu_frame(&ctx, &mut shell, Vec::new());
        let mut visible = Vec::new();
        for shape in &output.shapes {
            collect_visible_text(&shape.shape, shape.clip_rect, &mut visible);
        }
        assert!(!visible.iter().any(|text| text.starts_with("Ancrer :")));
        let before = shell.panels.layout.places;
        let _ = menu_click(&ctx, &mut shell, &output, "Replier le groupe");
        assert!(shell.panels.layout.collapsed[Zone::LeftLower as usize]);
        assert_eq!(shell.panels.layout.places, before);
    }

    #[test]
    fn actual_drag_reaches_six_bands_and_rejects_header() {
        use ui::dock_layout::{Dock, Place, Plan, Zone};
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        // Remove the bottom group first: both horizontal anchors start empty.
        for dock in [Dock::Console, Dock::Debug, Dock::Performance, Dock::Stress] {
            shell.panels.layout.move_to(dock, Place::Hidden);
        }
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        for zone in [
            Zone::RightLower,
            Zone::BottomRight,
            Zone::Bottom,
            Zone::Right,
            Zone::Left,
            Zone::LeftLower,
        ] {
            let start = shell.panels.tab_rects[Dock::Files as usize]
                .unwrap()
                .center();
            let plan = Plan {
                zones: shell.panels.rects,
                scene: shell.layout.unwrap().workspace.expand(4.0),
            };
            let (_, target) = plan
                .drop_targets()
                .into_iter()
                .find(|(candidate, _)| *candidate == zone)
                .unwrap();
            let _ = drag_tab(&ctx, &mut shell, start, target.center());
            assert_eq!(shell.panels.layout.place(Dock::Files), Place::Docked(zone));
            assert_eq!(shell.panels.layout.selected(zone), Some(Dock::Files));
        }
        let layout = shell.layout.unwrap();
        let start = shell.panels.tab_rects[Dock::Files as usize]
            .unwrap()
            .center();
        let top = Pos2::new(layout.workspace.center().x, layout.header.center().y);
        let before = shell.panels.layout.clone();
        let _ = drag_tab(&ctx, &mut shell, start, top);
        assert_eq!(shell.panels.layout, before);
        assert!(shell.panels.dragging.is_none());
        let start = shell.panels.tab_rects[Dock::Files as usize]
            .unwrap()
            .center();
        let bottom = Pos2::new(
            layout.workspace.center().x,
            ctx.content_rect().bottom() - 3.0,
        );
        let _ = drag_tab(&ctx, &mut shell, start, bottom);
        assert_eq!(
            shell.panels.layout.place(Dock::Files),
            Place::Docked(Zone::Bottom)
        );
        assert_layout(shell.layout.unwrap(), ctx.content_rect());
    }

    #[test]
    fn locked_docking_does_not_move_tabs() {
        use ui::dock_layout::{Dock, Zone};
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        shell.panels.locked = true;
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let before = shell.panels.layout.clone();
        let start = shell.panels.tab_rects[Dock::Files as usize]
            .unwrap()
            .center();
        let end = shell.panels.rects[Zone::Right as usize].unwrap().center();
        let _ = drag_tab(&ctx, &mut shell, start, end);
        assert_eq!(shell.panels.layout, before);
        assert_eq!(shell.panels.dragging, None);
    }

    #[test]
    fn collapsed_group_opens_temporarily_and_closes_outside() {
        use ui::dock_layout::{Dock, Zone};
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        shell.panels.layout.collapsed[Zone::Right as usize] = true;
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let output = menu_frame(&ctx, &mut shell, Vec::new());
        let right = shell.panels.rects[Zone::Right as usize].unwrap();
        let pos = header_menu_target(&output, right, "Propriétés");
        let _ = menu_click_at(&ctx, &mut shell, pos, "Propriétés");
        assert_eq!(shell.panels.peek, Some(Zone::Right));
        assert!(shell.panels.layout.collapsed[Zone::Right as usize]);
        assert_eq!(
            shell.panels.layout.selected(Zone::Right),
            Some(Dock::Properties)
        );
        let pos = shell.layout.unwrap().workspace.center();
        let _ = menu_click_at(&ctx, &mut shell, pos, "Scène");
        assert_eq!(shell.panels.peek, None);
        assert!(shell.panels.layout.collapsed[Zone::Right as usize]);
    }

    #[test]
    fn native_tool_falls_back_to_embedded_and_reanchors() {
        use ui::dock_layout::{Dock, Place, Zone};
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        shell.panels.layout.move_to(Dock::Engine, Place::Native);
        let _ = menu_frame(&ctx, &mut shell, Vec::new());
        let output = menu_frame(&ctx, &mut shell, Vec::new());
        assert_eq!(shell.panels.layout.place(Dock::Engine), Place::Native);
        let _ = menu_click(&ctx, &mut shell, &output, "Ré-ancrer");
        assert_eq!(
            shell.panels.layout.place(Dock::Engine),
            Place::Docked(Zone::Right)
        );
        assert_eq!(shell.state.page, Page::Editor);
        assert_layout(shell.layout.unwrap(), ctx.content_rect());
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
