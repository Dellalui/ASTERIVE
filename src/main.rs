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
    // Keep an ordinary native window and OS controls. Wgpu is only used
    // by the interface in this milestone, not a 3D renderer.
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_title("ASTERIVE Engine | Atelier graphique")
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
            Ok(Box::new(Shell::new(
                PathBuf::from("asterive-settings.ui"),
                adapter,
                smoke,
            )))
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
            test.after(ctx);
        }
        self.smoke = smoke;
    }
}

const CAPTURES: [(Page, Option<Example>, &str); 8] = [
    (Page::Editor, None, "editor"),
    (Page::Examples, Some(Example::Geometry), "geometry"),
    (Page::Examples, Some(Example::Lighting), "lighting"),
    (Page::Examples, Some(Example::Bloom), "bloom"),
    (Page::Learn, None, "learn"),
    (Page::Debug, None, "debug"),
    (Page::Performance, None, "performance"),
    (Page::Settings, None, "settings"),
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
            let (page, example, _) = CAPTURES[self.stage];
            if let Some(example) = example {
                shell.state.select_example(example);
            }
            shell.state.select_page(page);
        }
    }

    fn after(&mut self, ctx: &egui::Context) {
        if self.stage == CAPTURES.len() {
            return;
        }
        self.frames = self.frames.saturating_add(1);
        if self.frames >= 5 && !self.requested {
            self.requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        ctx.request_repaint();
    }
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
    println!("ASTERIVE_UI_CAPTURE {name} red_pixels={red}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Pos2, RawInput, Rect, Vec2};

    #[test]
    fn all_pages_render_headlessly_at_desktop_and_compact_sizes() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(PathBuf::from("unused-test.ui"), "headless".into(), true);
        for size in [[1440.0, 900.0], [800.0, 640.0]] {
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
}
