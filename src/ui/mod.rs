mod diagrams;
pub(crate) mod theme;

use asterive::{
    catalog::Example,
    model::{self, Page, Severity, State},
    settings::Preferences,
};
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
            ui.label(RichText::new("EN DEV").color(RED).strong().small());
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

pub struct Shell {
    pub state: State,
    path: PathBuf,
    adapter: String,
    filter: Option<Severity>,
    stress_index: usize,
    stress_result: Option<(usize, f64)>,
    pub smoke: Option<super::Smoke>,
    appearance: Option<Preferences>,
    logo: Option<egui::TextureHandle>,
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
        Self {
            state,
            path,
            adapter,
            filter: None,
            stress_index: 0,
            stress_result: None,
            smoke: smoke.then(super::Smoke::new),
            appearance: None,
            logo: None,
            status: "Interface native · scène 3D en développement".into(),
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
        let width = ctx.content_rect().width();
        egui::TopBottomPanel::top("navigation")
            .frame(theme::panel(ctx).inner_margin(egui::Margin::symmetric(12, 6)))
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if let Some(logo) = &self.logo {
                        ui.image((logo.id(), egui::Vec2::splat(56.0)));
                    }
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("ASTERIVE").size(23.0).strong());
                            ui.label(RichText::new("Engine").size(17.0));
                        });
                        ui.small("Atelier graphique · v0.1.0-dev");
                    });
                    ui.separator();
                    for page in Page::ALL {
                        if theme::nav(ui, page, self.state.page == page, width < 1100.0).clicked() {
                            self.state.select_page(page);
                        }
                    }
                });
            });

        egui::TopBottomPanel::bottom("status")
            .frame(theme::panel(ctx).inner_margin(egui::Margin::symmetric(10, 4)))
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(GREEN, "● Interface active");
                    ui.separator();
                    dev(ui);
                    ui.label("Moteur 3D");
                    ui.separator();
                    let errors = self.state.real_errors();
                    ui.colored_label(
                        if errors > 0 {
                            RED
                        } else {
                            ui.visuals().text_color()
                        },
                        format!("Erreurs réelles : {errors}"),
                    );
                    ui.separator();
                    ui.small(&self.status);
                });
            });

        if self.state.effective.console {
            egui::TopBottomPanel::bottom("console")
                .frame(theme::panel(ctx))
                .resizable(true)
                .default_height(if width < 1000.0 { 145.0 } else { 205.0 })
                .min_height(100.0)
                .max_height(if width < 1000.0 { 160.0 } else { 285.0 })
                .show(ctx, |ui| self.console(ui));
        }

        // At smaller logical widths, the catalog and preferences remain
        // reachable through their dedicated pages without crowding the view.
        if width >= 1000.0 {
            egui::SidePanel::left("project")
                .frame(theme::panel(ctx))
                .resizable(true)
                .default_width(260.0)
                .min_width(220.0)
                .max_width(305.0)
                .show(ctx, |ui| {
                    ScrollArea::vertical()
                        .id_salt("left_scroll")
                        .show(ui, |ui| self.sidebar(ui));
                });
        }
        if width >= 1240.0 && self.state.page != Page::Settings {
            egui::SidePanel::right("parameters")
                .frame(theme::panel(ctx))
                .resizable(true)
                .default_width(330.0)
                .min_width(280.0)
                .max_width(375.0)
                .show(ctx, |ui| {
                    ScrollArea::vertical().id_salt("right_scroll").show(ui, |ui| {
                        ui.heading("Paramètres");
                        ui.small("Réglages disponibles et futurs");
                        ui.separator();
                        self.preferences(ui);
                        engine_settings(ui);
                        if self.state.effective.help {
                            theme::card(ui, false).show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(RichText::new("À retenir").color(CYAN).strong());
                                ui.label("Les options rouges ne sont pas encore reliées à un moteur. Les préférences d'interface, elles, sont fonctionnelles.");
                            });
                        }
                    });
                });
        }

        egui::CentralPanel::default().frame(theme::panel(ctx)).show(ctx, |ui| {
            match self.state.page {
                Page::Editor => self.editor(ui),
                page => {
                    ScrollArea::vertical().id_salt("central_scroll").show(ui, |ui| {
                        match page {
                            Page::Examples => self.examples(ui),
                            Page::Learn => self.learn(ui),
                            Page::Debug => self.debug(ui),
                            Page::Performance => self.performance(ui),
                            Page::Settings => {
                                ui.heading("Réglages de l'application");
                                ui.label("Préférences réelles de cette interface. Les paramètres du futur renderer sont séparés.");
                                ui.separator();
                                self.preferences(ui);
                                ui.separator();
                                if ui.button("Basculer plein écran / fenêtré").clicked() {
                                    let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
                                }
                                ui.separator();
                                engine_settings(ui);
                            }
                            Page::Editor => unreachable!(),
                        }
                    });
                }
            }
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        theme::card(ui, false).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.heading("Projet");
            dev_row(ui, "Nouveau projet", "Format de projet à définir");
            dev_row(ui, "Ouvrir un projet", "Chargeur de projet non implémenté");
            dev_row(ui, "Projets récents", "Historique non implémenté");
        });
        ui.add_space(5.0);
        ui.heading("Exemples prêts à l'emploi");
        ui.small("Schémas et futurs modules");
        for example in Example::ALL {
            let selected = self.state.example == example && self.state.page == Page::Examples;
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
        if self.state.effective.help {
            ui.add_space(5.0);
            theme::card(ui, false).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new("Découvrir Asterive").color(AMBER).strong());
                ui.label(
                    "Les exemples permettent de comprendre les effets avant de les implémenter.",
                );
                if ui.add(theme::primary("Ouvrir le guide")).clicked() {
                    self.state.select_page(Page::Learn);
                }
            });
        }
    }

    fn editor(&mut self, ui: &mut egui::Ui) {
        theme::card(ui, false).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.heading("Atelier");
                ui.separator();
                dev_row(ui, "Exécuter", "Aucune scène 3D exécutable");
                dev_row(ui, "Caméra libre", "Contrôleur 3D non implémenté");
                dev_row(ui, "Transformations", "Pas encore de scène");
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                let mut grid = self.state.effective.grid;
                if ui.checkbox(&mut grid, "Grille 2D").changed() {
                    self.state.effective.grid = grid;
                    self.state.draft.grid = grid;
                }
                if ui.add(theme::primary("Ouvrir un exemple")).clicked() {
                    self.state.select_page(Page::Examples);
                }
            });
        });
        diagrams::viewport(ui, self.state.effective.grid);
    }

    fn examples(&mut self, ui: &mut egui::Ui) {
        ui.heading("Laboratoire d'exemples");
        ui.label("Manipuler un schéma, comprendre le principe, puis construire la version 3D.");
        egui::ComboBox::from_id_salt("example_select")
            .selected_text(self.state.example.title())
            .show_ui(ui, |ui| {
                for example in Example::ALL {
                    if ui
                        .selectable_label(self.state.example == example, example.title())
                        .clicked()
                    {
                        self.state.select_example(example);
                    }
                }
            });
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
        } else if example == Example::Stress {
            self.stress_controls(ui);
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

    fn preferences(&mut self, ui: &mut egui::Ui) {
        theme::card(ui, false).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            egui::CollapsingHeader::new(RichText::new("Interface").strong())
                .default_open(true)
                .show(ui, |ui| {
                    ui.colored_label(GREEN, "Préférences actives");
                    ui.add(
                        egui::Slider::new(&mut self.state.draft.scale_percent, 80..=125)
                            .text("Échelle (%)"),
                    );
                    ui.checkbox(&mut self.state.draft.dark, "Thème sombre");
                    ui.checkbox(&mut self.state.draft.grid, "Grille 2D");
                    ui.checkbox(&mut self.state.draft.console, "Console visible");
                    ui.checkbox(&mut self.state.draft.help, "Aide contextuelle");
                    if self.state.draft != self.state.effective {
                        ui.colored_label(AMBER, "Modifications non appliquées");
                    }
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(theme::primary("Appliquer")).clicked() {
                            match self.state.apply() {
                                Ok(()) => self.status = "Préférences appliquées".into(),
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
                            self.status =
                                "Valeurs par défaut proposées ; appliquer pour confirmer".into();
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
                });
        });
    }

    fn debug(&mut self, ui: &mut egui::Ui) {
        ui.heading("Diagnostic");
        ui.label("Distinguer ce qui est détecté, ce qui est expliqué et ce qui n'est pas encore implémenté.");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Contrôler l'interface").clicked() {
                if self.state.effective.valid() {
                    self.state.info("Contrôle local réussi", "Préférences effectives valides. Aucun contrôle de scène ou de shader n'est disponible.");
                } else {
                    self.state.error("Préférences hors limites", "Contrôle local échoué".into(), "Restaurer les valeurs par défaut.");
                }
            }
            if ui.button("Exemple d'erreur").clicked() {
                self.state.demo_issue();
            }
            if ui.button("Exporter le diagnostic").clicked() {
                self.export();
            }
            if ui.button("Vider le journal").clicked() {
                self.state.clear();
            }
        });
        ui.label(format!("Erreurs réelles : {}", self.state.real_errors()));
        ui.separator();
        self.detail(ui);
        ui.separator();
        self.stress_controls(ui);
        ui.separator();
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
        ui.label("Les mesures doivent être réelles, reproductibles et associées à leur périmètre.");
        ui.label(format!("Adaptateur de l'interface : {}", self.adapter));
        ui.small("Adaptateur détecté par wgpu pour la fenêtre, pas un benchmark du moteur.");
        ui.separator();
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
        self.stress_controls(ui);
        dev_panel(
            ui,
            "Profilage et stress GPU",
            "Aucun nombre de FPS ni consommation mémoire n'est inventé.",
        );
    }

    fn stress_controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("Stress de l'interface");
        ui.small("Test CPU isolé des transitions d'état, sans rendu 3D ni modification de tes préférences.");
        egui::ComboBox::from_id_salt("stress_load")
            .selected_text(model::STRESS_NAMES[self.stress_index])
            .show_ui(ui, |ui| {
                for (i, name) in model::STRESS_NAMES.iter().enumerate() {
                    ui.selectable_value(&mut self.stress_index, i, *name);
                }
            });
        ui.label(format!(
            "{} transitions",
            model::STRESS_LOADS[self.stress_index]
        ));
        if ui.button("Exécuter le stress interface").clicked() {
            let start = Instant::now();
            let count = model::stress(model::STRESS_LOADS[self.stress_index]);
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            self.stress_result = Some((count, elapsed));
            self.state.info(
                "Stress interface terminé",
                &format!("{count} transitions validées en {elapsed:.3} ms (CPU état uniquement)."),
            );
        }
        if let Some((count, ms)) = self.stress_result {
            ui.colored_label(GREEN, format!("{count} transitions validées · {ms:.3} ms"));
            ui.small("Durée réelle de ce test, ni FPS ni mesure GPU.");
        }
    }

    fn console(&mut self, ui: &mut egui::Ui) {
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
                ScrollArea::vertical().id_salt("log_rows").show(ui, |ui| {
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
            "Affichage moteur",
            &[
                "Résolution interne",
                "VSync moteur",
                "Limite FPS moteur",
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
            "Caméra 3D",
            &["Vitesse", "Sensibilité", "Champ de vision", "Lissage"][..],
        ),
        (
            "Environnement",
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
                    dev_row(ui, item, "Paramètre du moteur 3D : indisponible");
                }
            });
        });
    }
}
