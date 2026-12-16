mod camera;
mod diagrams;
pub(crate) mod dock_layout;
mod dock_view;
pub(crate) mod editor_panels;
pub(crate) mod gpu;
pub(crate) mod theme;
mod window_chrome;
mod world;

use asterive::{
    catalog::Example,
    model::{self, Page, Severity, State, Workspace},
    settings::Preferences,
};
use dock_layout::{Dock, DockLayout, EditorPanels, Place};
use eframe::egui::{self, Color32, RichText, ScrollArea};
use std::{path::PathBuf, time::Instant};

const RED: Color32 = Color32::from_rgb(255, 112, 122);
const GREEN: Color32 = Color32::from_rgb(82, 202, 151);
const AMBER: Color32 = Color32::from_rgb(245, 188, 90);
const CYAN: Color32 = theme::ACCENT;

pub fn dev(ui: &mut egui::Ui) {
    egui::Frame::new()
        .fill(Color32::from_rgb(86, 24, 36))
        .corner_radius(4)
        .inner_margin(egui::Margin::symmetric(6, 3))
        .show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new("EN DEV").color(RED).strong().small()).extend());
        });
}

fn dev_row(ui: &mut egui::Ui, title: &str, reason: &str) {
    ui.horizontal_wrapped(|ui| {
        dev(ui);
        // A placeholder is explanatory text, not an enabled command.
        ui.label(title).on_hover_text(reason);
    });
}

fn dev_panel(ui: &mut egui::Ui, title: &str, reason: &str) {
    egui::Frame::new()
        .fill(Color32::from_rgb(48, 23, 31))
        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(112, 46, 58)))
        .corner_radius(6)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                dev(ui);
                ui.label(RichText::new(title).color(RED).strong());
            });
            ui.label(RichText::new(reason).color(Color32::from_rgb(238, 203, 208)));
        });
}

/// Bounds of the visible application panels, not estimates of GPU performance.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LayoutMetrics {
    pub(crate) header: egui::Rect,
    pub(crate) workspace: egui::Rect,
    pub(crate) settings: egui::Rect,
    pub(crate) filter: Option<egui::Rect>,
}

#[derive(Clone, Copy)]
struct HeaderTools {
    settings: egui::Rect,
    filter: Option<egui::Rect>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SettingsTab {
    #[default]
    Interface,
    Editor,
    Help,
}

impl SettingsTab {
    const ALL: [Self; 3] = [Self::Interface, Self::Editor, Self::Help];

    fn title(self) -> &'static str {
        match self {
            Self::Interface => "Interface",
            Self::Editor => "Éditeur",
            Self::Help => "Aide",
        }
    }
}

pub struct Shell {
    world: world::World,
    pub state: State,
    path: PathBuf,
    adapter: String,
    filter: Option<Severity>,
    stress_index: usize,
    stress_result: Option<(usize, f64)>,
    pub smoke: Option<super::Smoke>,
    appearance: Option<Preferences>,
    logo: Option<egui::TextureHandle>,
    pub(crate) panels: EditorPanels,
    layout_path: Option<PathBuf>,
    saved_layout: DockLayout,
    layout_needs_save: bool,
    editor_wide: bool,
    pub(crate) custom_chrome: bool,
    pub(crate) layout: Option<LayoutMetrics>,
    pub(crate) settings_open: bool,
    pub(crate) settings_tab: SettingsTab,
    pub(crate) settings_rect: Option<egui::Rect>,
    pub status: String,
}

impl Shell {
    pub fn new(path: PathBuf, adapter: String, smoke: bool) -> Self {
        let loaded = if smoke {
            Ok(Preferences::default())
        } else {
            Preferences::load(&path)
        };
        let mut state = State::new(loaded.as_ref().copied().unwrap_or_default());
        if let Err(error) = loaded {
            state.error(
                "Préférences invalides",
                error,
                "Réinitialiser les réglages, appliquer puis enregistrer.",
            );
        }
        let layout_path = (!smoke).then(|| path.with_extension("layout"));
        let mut layout = DockLayout::default();
        let mut layout_needs_save = false;
        if let Some(path) = &layout_path {
            layout_needs_save = !path.exists();
            match DockLayout::load(path) {
                Ok(loaded) => {
                    layout = loaded;
                    if path.exists() {
                        state.effective.console = layout.place(Dock::Console) != Place::Hidden;
                        state.draft.console = state.effective.console;
                    }
                }
                Err(error) => {
                    layout_needs_save = true;
                    state.error(
                        "Disposition invalide",
                        error,
                        "La disposition par défaut a été restaurée.",
                    );
                }
            }
        }
        if !state.effective.console {
            layout.move_to(Dock::Console, Place::Hidden);
        }
        let saved_layout = layout.clone();
        Self {
            world: world::World::default(),
            state,
            path,
            adapter,
            filter: None,
            stress_index: 0,
            stress_result: None,
            smoke: smoke.then(super::Smoke::new),
            appearance: None,
            logo: None,
            panels: EditorPanels {
                layout,
                ..Default::default()
            },
            layout_path,
            saved_layout,
            layout_needs_save,
            editor_wide: true,
            custom_chrome: true,
            layout: None,
            settings_open: false,
            settings_tab: SettingsTab::default(),
            settings_rect: None,
            status: "Monde 3D · F pour recadrer".into(),
        }
    }

    fn appearance(&mut self, ctx: &egui::Context) {
        let preferences = self.state.effective;
        if self.appearance == Some(preferences) {
            return;
        }
        self.appearance = Some(preferences);
        theme::apply(ctx, preferences);
    }

    pub fn draw(&mut self, ctx: &egui::Context) {
        self.appearance(ctx);
        if self.logo.is_none() {
            self.logo = Some(theme::logo_texture(ctx));
        }
        let viewport = ctx.content_rect();
        let width = viewport.width();
        let editor_wide = EditorPanels::wide(width, viewport.height());
        self.editor_wide = editor_wide;
        // Historical page values still work for existing links and tests.
        // The settings dialog is not a workspace and never replaces the scene.
        match self.state.page {
            Page::Debug => self.open_tool(Dock::Debug, editor_wide),
            Page::Performance => self.open_tool(Dock::Performance, editor_wide),
            Page::Settings => {
                self.state.select_page(Page::Editor);
                self.open_settings(ctx);
            }
            _ => {}
        }
        let (header, tools) = self.header(ctx, width, editor_wide);

        egui::TopBottomPanel::bottom("status")
            .show_separator_line(false)
            .frame(
                theme::surface(ctx, theme::Surface::Status)
                    .inner_margin(egui::Margin::symmetric(10, 4)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(GREEN, "● Interface active");
                    ui.add_space(8.0);
                    dev(ui);
                    ui.label("Moteur 3D");
                    ui.add_space(8.0);
                    let errors = self.state.real_errors();
                    ui.colored_label(
                        if errors > 0 {
                            RED
                        } else {
                            ui.visuals().text_color()
                        },
                        format!("Erreurs réelles : {errors}"),
                    );
                    ui.add_space(8.0);
                    ui.small(&self.status);
                });
            });

        // Each workspace owns its controls. Never mount global settings or
        // the example catalogue alongside an unrelated page.
        let page = self.state.page;
        let catalog_sidebar = page == Page::Examples && width >= 1000.0;
        if catalog_sidebar {
            egui::SidePanel::left("examples_catalog")
                .show_separator_line(false)
                .frame(theme::panel(ctx))
                .resizable(true)
                .default_width(300.0)
                .min_width(240.0)
                .max_width(360.0)
                .show(ctx, |ui| {
                    ScrollArea::vertical()
                        .id_salt("examples_catalog_scroll")
                        .show(ui, |ui| self.catalogue(ui));
                });
        }

        let workspace_frame = if page == Page::Editor {
            theme::panel(ctx)
                .fill(diagrams::VIEW)
                .inner_margin(egui::Margin::same(0))
        } else {
            theme::panel(ctx)
        };
        let workspace = egui::CentralPanel::default()
            .frame(workspace_frame)
            .show(ctx, |ui| {
                let visible = ui.max_rect().intersect(ui.clip_rect());
                match page {
                    Page::Editor => return self.draw_editor(ui, editor_wide),
                    _ => {
                        ScrollArea::vertical()
                            .id_salt(("workspace", page.title()))
                            .show(ui, |ui| match page {
                                Page::Examples => self.examples(ui),
                                Page::Learn => self.learn(ui),
                                Page::Debug | Page::Performance => {
                                    unreachable!("tools route to editor")
                                }
                                Page::Settings => unreachable!("settings route to modal"),
                                Page::Editor => unreachable!(),
                            });
                    }
                }
                visible
            })
            .inner;
        self.layout = Some(LayoutMetrics {
            header,
            workspace,
            settings: tools.settings,
            filter: tools.filter,
        });
        if page == Page::Editor {
            self.draw_floating_tools(ctx, editor_wide);
        } else {
            self.panels.dragging = None;
            self.panels.peek = None;
            self.panels.rects = [None; 6];
        }
        // Render last so the modal covers all embedded tools. The scene
        // keeps the same layout, and no new OS window is created.
        self.settings_rect = None;
        if self.settings_open {
            self.settings_dialog(ctx);
        } else if self.custom_chrome {
            window_chrome::resize_edges(ctx);
        }
        self.persist_layout(ctx);
    }

    fn persist_layout(&mut self, ctx: &egui::Context) {
        if (!self.layout_needs_save && self.panels.layout == self.saved_layout)
            || ctx.input(|i| i.pointer.any_down())
        {
            return;
        }
        let was_visible = self.saved_layout.place(Dock::Console) != Place::Hidden;
        let visible = self.panels.layout.place(Dock::Console) != Place::Hidden;
        if was_visible != visible {
            self.state.effective.console = visible;
            self.state.draft.console = visible;
        }
        self.saved_layout = self.panels.layout.clone();
        self.layout_needs_save = false;
        if let Some(path) = &self.layout_path {
            if let Err(error) = self.saved_layout.save(path) {
                self.state.error(
                    "Disposition non enregistrée",
                    error,
                    "Vérifier les droits d'écriture du dossier de lancement.",
                );
            }
        }
    }

    fn header(&mut self, ctx: &egui::Context, width: f32, wide: bool) -> (egui::Rect, HeaderTools) {
        let header = egui::TopBottomPanel::top("navigation")
            .show_separator_line(false)
            .frame(
                theme::surface(ctx, theme::Surface::Header)
                    .inner_margin(egui::Margin::symmetric(20, 6)),
            )
            .show(ctx, |ui| {
                theme::lit_surface(ui, theme::Surface::Header, egui::vec2(20.0, 6.0), |ui| {
                    let inline = ui.available_width() >= 1200.0;
                    let nav_rect =
                        window_chrome::title(ui, self.logo.as_ref(), self.custom_chrome, inline);
                    if let Some(nav_rect) = nav_rect {
                        let mut nav = ui.new_child(
                            egui::UiBuilder::new()
                                .id_salt("primary_navigation")
                                .max_rect(nav_rect)
                                .layout(egui::Layout::left_to_right(egui::Align::Center)),
                        );
                        nav.shrink_clip_rect(nav_rect);
                        self.navigation(&mut nav, false);
                    } else {
                        ui.horizontal_wrapped(|ui| self.navigation(ui, true));
                    }
                    // The context and utility commands share one reserved row.
                    // Neither child may inherit the height of the workspace.
                    let (row, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 32.0),
                        egui::Sense::hover(),
                    );
                    let split = row.right() - 174.0;
                    let context_rect =
                        egui::Rect::from_min_max(row.min, egui::pos2(split - 8.0, row.bottom()));
                    let tools_rect =
                        egui::Rect::from_min_max(egui::pos2(split, row.top()), row.max);
                    let mut context = ui.new_child(
                        egui::UiBuilder::new()
                            .id_salt("context_commands")
                            .max_rect(context_rect)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    );
                    context.shrink_clip_rect(context_rect);
                    self.context_menu(&mut context, width);
                    let mut tools = ui.new_child(
                        egui::UiBuilder::new()
                            .id_salt("header_utilities")
                            .max_rect(tools_rect)
                            .layout(egui::Layout::right_to_left(egui::Align::Center)),
                    );
                    tools.shrink_clip_rect(tools_rect);
                    self.utilities(&mut tools, wide)
                })
            });
        (header.response.rect, header.inner)
    }

    fn navigation(&mut self, ui: &mut egui::Ui, compact: bool) {
        ui.spacing_mut().item_spacing.x = if compact { 2.0 } else { 4.0 };
        for group in Workspace::ALL {
            let selected = self.state.page.workspace() == Some(group);
            if group == Workspace::Editor {
                if theme::navigation_link(ui, group.title(), selected).clicked() {
                    egui::Popup::close_all(ui.ctx());
                    self.state.select_page(Page::Editor);
                }
            } else if group == Workspace::Diagnostic {
                let _ = theme::navigation_menu(ui, group.title(), false, |ui| {
                    for dock in [Dock::Console, Dock::Debug, Dock::Performance, Dock::Stress] {
                        if ui.button(dock.title()).clicked() {
                            self.open_tool_for_context(dock);
                            ui.close();
                        }
                    }
                });
            } else {
                let _ = theme::navigation_menu(ui, group.title(), selected, |ui| {
                    for &page in group.pages() {
                        let label = if page == Page::Learn {
                            "Guide"
                        } else {
                            page.title()
                        };
                        if ui
                            .selectable_label(self.state.page == page, label)
                            .clicked()
                        {
                            self.state.select_page(page);
                            ui.close();
                        }
                    }
                });
            }
        }
    }

    fn related_pages(&mut self, ui: &mut egui::Ui, group: Workspace) {
        for &page in group.pages() {
            let label = if page == Page::Learn {
                "Guide"
            } else {
                page.title()
            };
            if theme::navigation_link(ui, label, self.state.page == page).clicked() {
                egui::Popup::close_all(ui.ctx());
                self.state.select_page(page);
            }
        }
        ui.add_space(6.0);
    }

    fn utilities(&mut self, ui: &mut egui::Ui, wide: bool) -> HeaderTools {
        ui.spacing_mut().item_spacing.x = 6.0;
        let settings = theme::settings_button(ui, self.settings_open);
        if settings.clicked() {
            self.open_settings(ui.ctx());
        }
        theme::dropdown(ui, "Vue", |ui| {
            theme::menu_section(ui, "Affichage");
            if ui.button("Plein écran / fenêtré").clicked() {
                window_chrome::fullscreen(ui);
                ui.close();
            }
            if self.state.page == Page::Editor {
                let mut grid = self.state.effective.grid;
                if ui.checkbox(&mut grid, "Grille 3D").changed() {
                    self.state.effective.grid = grid;
                    self.state.draft.grid = grid;
                }
            }
        });
        let filter = if self.state.page == Page::Editor {
            Some(
                theme::filter_menu(ui, |ui| {
                    theme::menu_section(ui, "Panneaux visibles");
                    self.panels.toolbar(ui, wide);
                })
                .rect,
            )
        } else {
            None
        };
        HeaderTools {
            settings: settings.rect,
            filter,
        }
    }

    fn context_menu(&mut self, ui: &mut egui::Ui, width: f32) {
        ui.spacing_mut().item_spacing.x = 3.0;
        match self.state.page.workspace() {
            Some(Workspace::Learn) => self.related_pages(ui, Workspace::Learn),
            Some(Workspace::Diagnostic) => {}
            Some(Workspace::Editor) => {
                ui.label(RichText::new("Atelier").weak());
                ui.add_space(6.0);
            }
            None => {}
        }
        match self.state.page {
            Page::Editor => {
                theme::dropdown(ui, "Projet", |ui| {
                    theme::menu_section(ui, "Gestion du projet");
                    dev_row(ui, "Nouveau projet", "Format de projet à définir");
                    dev_row(ui, "Ouvrir un projet", "Chargeur de projet non implémenté");
                    dev_row(ui, "Projets récents", "Historique non implémenté");
                });
                theme::dropdown(ui, "Scène", |ui| {
                    theme::menu_section(ui, "Outils de scène");
                    if ui.button("Réglages de l’aperçu 3D").clicked() {
                        self.open_tool_for_context(Dock::Engine);
                        ui.close();
                    }
                    dev_row(ui, "Exécuter", "Aucune scène 3D exécutable");
                    dev_row(ui, "Caméra libre", "Contrôleur 3D non implémenté");
                    dev_row(ui, "Transformations", "Pas encore de scène");
                    dev_row(ui, "Matériaux", "Renderer non implémenté");
                    dev_row(ui, "Scripts", "Scripting textuel non implémenté");
                });
            }
            Page::Examples if width < 1000.0 => {
                theme::dropdown(ui, "Sélection", |ui| {
                    theme::menu_section(ui, "Choisir un exemple");
                    for example in Example::ALL {
                        if ui
                            .selectable_label(self.state.example == example, example.title())
                            .clicked()
                        {
                            self.state.select_example(example);
                            ui.close();
                        }
                    }
                });
            }
            Page::Examples | Page::Learn => {}
            Page::Debug | Page::Performance => {}
            Page::Settings => {}
        }
    }

    fn catalogue(&mut self, ui: &mut egui::Ui) {
        ui.heading("Exemples prêts à l'emploi");
        ui.small("Schémas et futurs modules");
        for example in Example::ALL {
            let selected = self.state.example == example;
            theme::card(ui, selected).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    theme::thumbnail(ui, example);
                    ui.vertical(|ui| {
                        if ui
                            .selectable_label(selected, RichText::new(example.title()).strong())
                            .clicked()
                        {
                            self.state.select_example(example);
                        }
                        ui.small(example.summary());
                        ui.horizontal_wrapped(|ui| {
                            if example.has_diagram() {
                                ui.colored_label(GREEN, "Schéma 2D");
                                ui.small("3D");
                            }
                            dev(ui);
                        });
                    });
                });
            });
        }
    }

    fn open_settings(&mut self, ctx: &egui::Context) {
        if self.settings_open {
            return;
        }
        egui::Popup::close_all(ctx);
        self.state.cancel();
        self.panels.dragging = None;
        self.settings_tab = SettingsTab::default();
        self.settings_open = true;
        ctx.request_repaint();
    }

    fn settings_dialog(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let width = 460.0_f32.min((screen.width() - 64.0).max(120.0));
        let body_height = (screen.height() - 240.0).clamp(100.0, 170.0);
        let id = egui::Id::new("application_preferences_modal");
        let mut open_engine = false;
        let response = egui::Modal::new(id)
            .area(
                egui::Modal::default_area(id)
                    .movable(false)
                    .fade_in(false)
                    .default_size(egui::vec2(width + 36.0, 360.0)),
            )
            .backdrop_color(Color32::from_black_alpha(48))
            .frame(
                egui::Frame::popup(&ctx.style())
                    .fill(theme::surface_color(
                        ctx.style().visuals.dark_mode,
                        theme::Surface::Properties,
                    ))
                    .inner_margin(egui::Margin::same(18))
                    .corner_radius(10),
            )
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.heading("Réglages de l'application");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("×").on_hover_text("Fermer").clicked() {
                            ui.close();
                        }
                    });
                });
                ui.small("Préférences de l'éditeur uniquement");
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for tab in SettingsTab::ALL {
                        if theme::navigation_link(ui, tab.title(), self.settings_tab == tab)
                            .clicked()
                        {
                            self.settings_tab = tab;
                        }
                    }
                });
                theme::well(ui).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ScrollArea::vertical()
                        .id_salt(("application_preferences_body", self.settings_tab as usize))
                        .max_height(body_height)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_min_height(body_height);
                            match self.settings_tab {
                                SettingsTab::Interface => {
                                    ui.label("Apparence et lisibilité de l'application.");
                                    ui.add(
                                        egui::Slider::new(
                                            &mut self.state.draft.scale_percent,
                                            80..=125,
                                        )
                                        .text("Échelle (%)"),
                                    );
                                    ui.checkbox(&mut self.state.draft.dark, "Thème sombre");
                                }
                                SettingsTab::Editor => {
                                    ui.label("Affichage de l'atelier et outils de travail.");
                                    ui.checkbox(&mut self.state.draft.grid, "Grille 3D");
                                    ui.checkbox(
                                        &mut self.state.draft.console,
                                        "Console dans l'éditeur",
                                    );
                                    ui.add_space(5.0);
                                    if ui.button("Réglages de l’aperçu 3D").clicked() {
                                        open_engine = true;
                                    }
                                    ui.small("Aperçu de travail, pas les paramètres du jeu exporté.");
                                }
                                SettingsTab::Help => {
                                    ui.label("Explications et accompagnement dans l'éditeur.");
                                    ui.checkbox(&mut self.state.draft.help, "Aide contextuelle");
                                    ui.small("Affiche les indications associées aux outils et préférences.");
                                }
                            }
                        });
                });
                ui.add_space(6.0);
                self.preference_actions(ui);
                if self.state.effective.help {
                    ui.small("Appliquer modifie l'interface ; enregistrer conserve les préférences au redémarrage.");
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Fermer").clicked() {
                        ui.close();
                    }
                });
            });
        self.settings_rect = Some(response.response.rect);
        if open_engine || response.should_close() {
            // Applied preferences stay effective. Only unapplied edits
            // are discarded, including on Escape or backdrop click.
            self.state.cancel();
            self.settings_open = false;
            self.settings_rect = None;
            if open_engine {
                self.open_tool_for_context(Dock::Engine);
            }
            ctx.request_repaint();
        }
    }

    fn renderer_settings(ui: &mut egui::Ui) {
        ui.heading("Aperçu 3D de l'éditeur");
        ui.label("Réglages de la vue de travail, indépendants du jeu exporté.");
        ui.small("Les profils de rendu du jeu seront configurés séparément ; ils ne sont pas encore implémentés.");
        ui.small("Les réglages de l'aperçu 3D sont encore indisponibles.");
        engine_settings(ui);
    }

    fn examples(&mut self, ui: &mut egui::Ui) {
        ui.heading("Laboratoire d'exemples");
        ui.label("Manipuler un schéma, comprendre le principe, puis construire la version 3D.");
        ui.separator();
        let example = self.state.example;
        ui.heading(example.title());
        ui.label(example.explanation());
        ui.add_space(7.0);
        if example.has_diagram() {
            ui.colored_label(GREEN, "Démonstration pédagogique active");
            match example {
                Example::Geometry => {
                    ui.add(
                        egui::Slider::new(&mut self.state.demo_angle, 0.0..=360.0)
                            .text("Rotation (°)"),
                    );
                }
                Example::Lighting => {
                    ui.add(
                        egui::Slider::new(&mut self.state.demo_angle, 0.0..=180.0)
                            .text("Angle lumière (°)"),
                    );
                }
                Example::Bloom => {
                    ui.add(
                        egui::Slider::new(&mut self.state.demo_strength, 0.0..=1.0)
                            .text("Intensité du halo"),
                    );
                }
                _ => {}
            }
            diagrams::show(ui, example, self.state.demo_angle, self.state.demo_strength);
        } else if example == Example::Stress && ui.button("Ouvrir le panneau de stress").clicked() {
            self.open_tool_for_context(Dock::Stress);
        }
        if self.state.effective.help {
            ui.small("Les fiches de l'espace Apprendre expliquent ces principes.");
        }
        ui.add_space(8.0);
        dev_panel(
            ui,
            "Exemple 3D",
            "Le schéma et le texte ne constituent pas une scène 3D. Le chargement, le rendu et les mesures moteur seront ajoutés par étape.",
        );
    }

    fn learn(&mut self, ui: &mut egui::Ui) {
        ui.heading("Comprendre le rendu");
        ui.label("Des fiches courtes qui expliquent le rôle d'un réglage, ses limites et ce qu'il faut mesurer.");
        for example in Example::ALL {
            ui.separator();
            egui::CollapsingHeader::new(example.title())
                .default_open(example == Example::Geometry)
                .show(ui, |ui| {
                    ui.label(example.explanation());
                    if ui.button("Voir l'exemple").clicked() {
                        self.state.select_example(example);
                    }
                    ui.horizontal_wrapped(|ui| {
                        dev(ui);
                        ui.small("Application au moteur 3D");
                    });
                });
        }
        ui.add_space(8.0);
        dev_panel(
            ui,
            "Documentation interactive du renderer",
            "Les liens vers les passes GPU, ressources et objets de scène seront ajoutés après leur implémentation.",
        );
    }

    // Shared draft and actions for all preference tabs.
    fn preference_actions(&mut self, ui: &mut egui::Ui) {
        if self.state.draft == self.state.effective {
            ui.colored_label(GREEN, "Préférences actives");
        } else {
            ui.colored_label(AMBER, "Modifications non appliquées");
        }
        ui.horizontal_wrapped(|ui| {
            if ui.add(theme::primary("Appliquer")).clicked() {
                match self.state.apply() {
                    Ok(()) => {
                        self.status = "Préférences appliquées".into();
                        if self.state.effective.console {
                            if self.panels.layout.place(Dock::Console) == Place::Hidden {
                                self.panels.layout.open(Dock::Console);
                            }
                        } else {
                            self.panels.layout.move_to(Dock::Console, Place::Hidden);
                        }
                    }
                    Err(error) => self.state.error(
                        "Réglages invalides",
                        error.into(),
                        "Choisir une échelle valide.",
                    ),
                }
            }
            if ui.button("Annuler").clicked() {
                self.state.cancel();
                self.status = "Modifications annulées".into();
            }
            if ui.button("Défaut").clicked() {
                self.state.reset();
                self.status = "Valeurs par défaut proposées ; appliquer pour confirmer".into();
            }
        });
        if ui
            .add_enabled(
                self.state.draft == self.state.effective,
                egui::Button::new("Enregistrer les préférences"),
            )
            .clicked()
        {
            match self.state.effective.save(&self.path) {
                Ok(()) => {
                    self.status = "Préférences enregistrées".into();
                    self.state.info(
                        "Enregistrement réussi",
                        "Les préférences seront restaurées au prochain démarrage.",
                    );
                }
                Err(error) => self.state.error(
                    "Enregistrement impossible",
                    error,
                    "Vérifier les droits d'écriture du dossier de lancement.",
                ),
            }
        }
    }

    fn diagnostic_actions(&mut self, ui: &mut egui::Ui) {
        if ui.button("Contrôler l'interface").clicked() {
            if self.state.effective.valid() {
                self.state.info("Contrôle local réussi", "Préférences effectives valides. Aucun contrôle de scène ou de shader n'est disponible.");
            } else {
                self.state.error(
                    "Préférences hors limites",
                    "Contrôle local échoué".into(),
                    "Restaurer les valeurs par défaut.",
                );
            }
        }
        if ui.button("Exemple d'erreur").clicked() {
            self.state.demo_issue();
        }
        if ui.button("Exporter le diagnostic").clicked() {
            self.export();
        }
    }

    fn debug(&mut self, ui: &mut egui::Ui) {
        ui.heading("Diagnostic");
        ui.label("Distinguer ce qui est détecté, ce qui est expliqué et ce qui n'est pas encore implémenté.");
        ui.label(format!("Erreurs réelles : {}", self.state.real_errors()));
        ui.add_space(5.0);
        dev_panel(
            ui,
            "Debug 3D",
            "Le mode visuel de diagnostic sera connecté aux données réelles de la scène.",
        );
        for item in [
            "Normales",
            "Maillage / wireframe 3D",
            "Collisions",
            "Chunks / LOD",
            "Lumières",
            "Volumes",
            "Erreurs de shaders",
        ] {
            dev_row(ui, item, "Données 3D non disponibles");
        }
    }

    fn performance(&mut self, ui: &mut egui::Ui) {
        ui.heading("Performances");
        ui.heading("Mesures moteur");
        ui.label(format!("Adaptateur de l'interface : {}", self.adapter));
        ui.small("Adaptateur détecté par wgpu, pas un benchmark du moteur.");
        if ui.button("Ouvrir les tests de stress").clicked() {
            self.open_tool_for_context(Dock::Stress);
        }
        ui.add_space(5.0);
        for metric in [
            "FPS du moteur",
            "Temps d'image / p95 / p99",
            "1 % low / 0,1 % low",
            "Temps CPU / GPU",
            "RAM / VRAM",
            "Draw calls / triangles",
            "Charge de la scène",
        ] {
            dev_row(ui, metric, "Non mesuré : renderer 3D absent");
        }
        ui.separator();
        dev_panel(
            ui,
            "Profilage et stress GPU",
            "Aucun nombre de FPS ni consommation mémoire n'est inventé.",
        );
    }

    fn stress_controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("Stress de l'interface");
        ui.small(
            "Test CPU isolé : état et disposition, sans rendu 3D ni modification des préférences.",
        );
        egui::ComboBox::from_id_salt("dock_stress_load")
            .selected_text(model::STRESS_NAMES[self.stress_index])
            .show_ui(ui, |ui| {
                for (i, title) in model::STRESS_NAMES.iter().enumerate() {
                    ui.selectable_value(&mut self.stress_index, i, *title);
                }
            });
        ui.label(format!(
            "{} transitions d'état + autant de transitions de disposition",
            model::STRESS_LOADS[self.stress_index]
        ));
        if ui.button("Exécuter le stress interface").clicked() {
            let start = Instant::now();
            let load = model::STRESS_LOADS[self.stress_index];
            let count = model::stress(load);
            match dock_layout::exercise_layout(load) {
                Ok(dock_count) => {
                    let elapsed = start.elapsed().as_secs_f64() * 1000.0;
                    self.stress_result = Some((count + dock_count, elapsed));
                    self.state.info(
                        "Stress interface terminé",
                        &format!("{count} transitions d'état + {dock_count} de disposition en {elapsed:.3} ms (CPU, aucun rendu)."),
                    );
                }
                Err(error) => {
                    self.stress_result = None;
                    self.state.error(
                        "Stress disposition échoué",
                        error,
                        "Vérifier le gestionnaire d'ancrage.",
                    );
                }
            }
        }
        if ui.button("Comprendre le stress").clicked() {
            self.state.select_example(Example::Stress);
        }
        if let Some((count, ms)) = self.stress_result {
            ui.colored_label(GREEN, format!("{count} transitions validées · {ms:.3} ms"));
            ui.small("Durée réelle de ce test, ni FPS ni mesure GPU.");
        }
    }

    fn console(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| self.diagnostic_actions(ui));
        ui.horizontal_wrapped(|ui| {
            ui.heading("Console");
            ui.separator();
            for (filter, title) in [
                (None, "Tout"),
                (Some(Severity::Error), "Erreurs"),
                (Some(Severity::Warning), "Avertissements"),
                (Some(Severity::Info), "Infos"),
            ] {
                let selected = self.filter == filter;
                if ui
                    .add(egui::Button::new(title).selected(selected))
                    .clicked()
                {
                    self.filter = filter;
                }
            }
            if ui.button("Effacer").clicked() {
                self.state.clear();
            }
        });
        ui.columns(2, |columns| {
            theme::card(&columns[0], false).show(&mut columns[0], |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new("Événements").strong());
                ui.separator();
                ScrollArea::vertical()
                    .id_salt("log_rows")
                    .max_height(240.0)
                    .show(ui, |ui| {
                        for (i, item) in self.state.diagnostics.iter().enumerate().rev() {
                            if self.filter.is_some_and(|s| s != item.severity) {
                                continue;
                            }
                            let color = match item.severity {
                                Severity::Info => CYAN,
                                Severity::Warning => AMBER,
                                Severity::Error => RED,
                            };
                            let label = format!(
                                "[{}{}] {}",
                                item.severity.label(),
                                if item.example { " · DÉMO" } else { "" },
                                item.title
                            );
                            if ui
                                .selectable_label(
                                    self.state.detail == Some(i),
                                    RichText::new(label).color(color),
                                )
                                .clicked()
                            {
                                self.state.detail = Some(i);
                            }
                        }
                    });
            });
            theme::card(&columns[1], false).show(&mut columns[1], |ui| {
                ui.set_min_width(ui.available_width());
                ScrollArea::vertical()
                    .id_salt("log_detail")
                    .max_height(240.0)
                    .show(ui, |ui| self.detail(ui));
            });
        });
    }

    fn detail(&self, ui: &mut egui::Ui) {
        ui.strong("Explication");
        if let Some(item) = self
            .state
            .detail
            .and_then(|i| self.state.diagnostics.get(i))
        {
            if item.example {
                ui.colored_label(AMBER, "Exemple pédagogique, pas une erreur réelle.");
            }
            ui.label(RichText::new(&item.title).strong());
            ui.label(&item.explanation);
            if !item.suggestion.is_empty() {
                ui.colored_label(GREEN, "Comment corriger ?");
                ui.label(&item.suggestion);
            }
        } else {
            ui.small("Aucun événement sélectionné.");
        }
    }

    fn export(&mut self) {
        use std::fmt::Write as _;
        let mut report = String::from(
            "ASTERIVE diagnostic v1\nPérimètre : interface uniquement\nRenderer 3D : EN DEV\n",
        );
        let _ = writeln!(report, "Adaptateur interface : {}", self.adapter);
        let _ = writeln!(report, "Erreurs réelles : {}", self.state.real_errors());
        report.push_str(&self.state.effective.encode());
        for item in &self.state.diagnostics {
            let _ = writeln!(
                report,
                "[{}] exemple={} {}\n{}\n{}",
                item.severity.label(),
                item.example,
                item.title,
                item.explanation,
                item.suggestion
            );
        }
        let result = std::fs::create_dir_all("test-output")
            .and_then(|()| std::fs::write("test-output/diagnostic.txt", report));
        match result {
            Ok(()) => {
                self.status = "Diagnostic exporté : test-output/diagnostic.txt".into();
                self.state.info(
                    "Diagnostic exporté",
                    "Fichier local créé, sans envoi réseau.",
                );
            }
            Err(error) => self.state.error(
                "Export impossible",
                error.to_string(),
                "Vérifier les droits d'écriture.",
            ),
        }
    }
}

fn engine_settings(ui: &mut egui::Ui) {
    for (title, items) in [
        (
            "Affichage de l’aperçu",
            &[
                "Résolution interne",
                "VSync de l’aperçu",
                "Limite FPS de l’aperçu",
                "Échelle de rendu",
                "HDR",
            ][..],
        ),
        (
            "Qualité graphique",
            &[
                "Ombres",
                "Éclairage",
                "Réflexions",
                "Textures",
                "Anticrénelage",
                "Bloom",
            ][..],
        ),
        (
            "Caméra de l’éditeur",
            &["Vitesse", "Sensibilité", "Champ de vision", "Lissage"][..],
        ),
        (
            "Environnement d’aperçu",
            &["Ciel", "Soleil / Lune", "Atmosphère", "Terrain"][..],
        ),
        (
            "Optimisation",
            &["LOD", "Culling", "Instancing", "Streaming"][..],
        ),
    ] {
        theme::card(ui, false).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            egui::CollapsingHeader::new(RichText::new(format!("{title} · EN DEV")).strong().color(
                if ui.visuals().dark_mode {
                    RED
                } else {
                    Color32::from_rgb(150, 34, 48)
                },
            ))
            .default_open(false)
            .show(ui, |ui| {
                for item in items {
                    dev_row(ui, item, "Paramètre de l’aperçu 3D : indisponible");
                }
            });
        });
    }
}
