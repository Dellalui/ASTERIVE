//! Contextual editor docks. The scene and project backends do not exist yet.
//! Only the presentation, visibility and responsive layout are functional.
use eframe::egui::{self, RichText, ScrollArea};

use super::{dev, dev_row, theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dock {
    Elements,
    Properties,
    Files,
}

impl Dock {
    pub(crate) const ALL: [Self; 3] = [Self::Elements, Self::Properties, Self::Files];

    fn button(self) -> &'static str {
        match self {
            Self::Elements => "Hiérarchie / calques",
            Self::Properties => "Afficher l'inspecteur",
            Self::Files => "Afficher les fichiers",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Elements => "Organisation de la scène",
            Self::Properties => "Inspecteur",
            Self::Files => "Explorateur",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Elements => 0,
            Self::Properties => 1,
            Self::Files => 2,
        }
    }
}

pub(crate) struct EditorPanels {
    visible: [bool; 3],
    left_sections: [bool; 2],
    compact_sections: [bool; 2],
    pub(crate) compact: Option<Dock>,
}

impl Default for EditorPanels {
    fn default() -> Self {
        Self {
            visible: [true; 3],
            left_sections: [true; 2],
            compact_sections: [true; 2],
            compact: None,
        }
    }
}

impl EditorPanels {
    pub(crate) fn wide(width: f32, height: f32) -> bool {
        width >= 1240.0 && height >= 700.0
    }

    pub(crate) fn visible(&self, dock: Dock, wide: bool) -> bool {
        if wide {
            self.visible[dock.index()]
        } else {
            self.compact == Some(dock)
        }
    }

    pub(crate) fn toggle(&mut self, dock: Dock, wide: bool) {
        if wide {
            self.visible[dock.index()] = !self.visible[dock.index()];
            if dock == Dock::Elements && self.visible[0] && !self.left_sections.iter().any(|&v| v) {
                self.left_sections = [true; 2];
            }
        } else {
            self.compact = if self.compact == Some(dock) {
                None
            } else {
                Some(dock)
            };
            if self.compact == Some(Dock::Elements) && !self.compact_sections.iter().any(|&v| v) {
                self.compact_sections = [true; 2];
            }
        }
    }

    fn section_visible(&self, index: usize, wide: bool) -> bool {
        self.visible(Dock::Elements, wide)
            && if wide {
                self.left_sections[index]
            } else {
                self.compact_sections[index]
            }
    }

    fn set_section(&mut self, index: usize, wide: bool, shown: bool) {
        if wide {
            if shown && !self.visible[0] {
                self.left_sections = [false; 2];
            }
            self.left_sections[index] = shown;
            self.visible[0] = self.left_sections.iter().any(|&v| v);
        } else {
            if shown && self.compact != Some(Dock::Elements) {
                self.compact_sections = [false; 2];
            }
            self.compact_sections[index] = shown;
            self.compact = if self.compact_sections.iter().any(|&v| v) {
                Some(Dock::Elements)
            } else {
                None
            };
        }
    }

    pub(crate) fn toolbar(&mut self, ui: &mut egui::Ui, wide: bool) {
        for (index, label) in ["Afficher la hiérarchie", "Afficher les calques"]
            .into_iter()
            .enumerate()
        {
            let mut shown = self.section_visible(index, wide);
            if ui.checkbox(&mut shown, label).changed() {
                self.set_section(index, wide, shown);
            }
        }
        for dock in Dock::ALL.into_iter().filter(|d| *d != Dock::Elements) {
            let mut visible = self.visible(dock, wide);
            if ui.checkbox(&mut visible, dock.button()).changed() {
                self.toggle(dock, wide);
            }
        }
        ui.add_space(6.0);
        if ui.button("Rétablir la disposition").clicked() {
            *self = Self::default();
        }
    }

    pub(crate) fn docked(&self, ctx: &egui::Context) {
        // Bottom panel first: the file explorer spans the whole workspace.
        if self.visible(Dock::Files, true) {
            egui::TopBottomPanel::bottom("editor_files")
                .show_separator_line(false)
                .frame(theme::surface(ctx, theme::Surface::Files))
                .resizable(true)
                .default_height(140.0)
                .min_height(100.0)
                .max_height(240.0)
                .show(ctx, |ui| {
                    ui.set_min_height(ui.available_height());
                    theme::lit_surface(
                        ui,
                        theme::Surface::Files,
                        egui::Vec2::splat(10.0),
                        |ui| {
                            ScrollArea::vertical()
                                .id_salt("project_files_scroll")
                                .show(ui, files);
                        },
                    );
                });
        }
        if self.visible(Dock::Elements, true) {
            egui::SidePanel::left("editor_elements")
                .show_separator_line(false)
                .frame(theme::surface(ctx, theme::Surface::Elements))
                .resizable(true)
                .default_width(235.0)
                .min_width(190.0)
                .max_width(300.0)
                .show(ctx, |ui| {
                    // Preserve the actual dock width, even with empty content.
                    ui.set_min_width(ui.available_width());
                    theme::lit_surface(
                        ui,
                        theme::Surface::Elements,
                        egui::Vec2::splat(10.0),
                        |ui| {
                            ScrollArea::vertical()
                                .id_salt("scene_elements_scroll")
                                .show(ui, |ui| elements(ui, self.left_sections));
                        },
                    );
                });
        }
        if self.visible(Dock::Properties, true) {
            egui::SidePanel::right("editor_properties")
                .show_separator_line(false)
                .frame(theme::surface(ctx, theme::Surface::Properties))
                .resizable(true)
                .default_width(300.0)
                .min_width(260.0)
                .max_width(360.0)
                .show(ctx, |ui| {
                    // Preserve the actual dock width, even with empty content.
                    ui.set_min_width(ui.available_width());
                    theme::lit_surface(
                        ui,
                        theme::Surface::Properties,
                        egui::Vec2::splat(10.0),
                        |ui| {
                            ScrollArea::vertical()
                                .id_salt("properties_scroll")
                                .show(ui, properties);
                        },
                    );
                });
        }
    }

    pub(crate) fn floating(&mut self, ctx: &egui::Context) {
        let Some(dock) = self.compact else {
            return;
        };
        let mut open = true;
        egui::Window::new(dock.title())
            .id(egui::Id::new(("compact_editor_dock", dock.index())))
            .open(&mut open)
            .default_width(320.0)
            .default_height(270.0)
            .resizable(true)
            .vscroll(true)
            .show(ctx, |ui| match dock {
                Dock::Elements => elements(ui, self.compact_sections),
                Dock::Properties => properties(ui),
                Dock::Files => files(ui),
            });
        if !open {
            self.compact = None;
        }
    }
}

fn section(ui: &mut egui::Ui, title: &str) {
    let heading = ui.painter().layout_no_wrap(
        title.to_owned(),
        egui::FontId::proportional(18.0),
        ui.visuals().text_color(),
    );
    let label = |ui: &mut egui::Ui| {
        ui.label(RichText::new(title).size(18.0).strong());
    };
    // Never split the development badge or clip a long heading.
    if ui.available_width() >= heading.size().x + 80.0 {
        ui.horizontal(|ui| {
            label(ui);
            dev(ui);
        });
    } else {
        label(ui);
        dev(ui);
    }
    ui.add_space(3.0);
}

fn elements(ui: &mut egui::Ui, sections: [bool; 2]) {
    if sections[0] {
        section(ui, "Hiérarchie");
        theme::well(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.small("Aucun élément dans la scène.")
                .on_hover_text("Les objets, caméras, lumières et groupes apparaîtront ici.");
            dev_row(
                ui,
                "Ajouter un élément",
                "Le modèle de scène reste à implémenter.",
            );
        });
    }
    if sections[0] && sections[1] {
        ui.add_space(17.0);
    }
    if sections[1] {
        section(ui, "Calques");
        theme::well(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.small("Aucun calque créé.")
                .on_hover_text("Organiser les éléments par calque, masquer ou verrouiller un groupe.");
            dev_row(
                ui,
                "Nouveau calque",
                "La gestion des calques n'est pas encore disponible.",
            );
        });
    }
}

fn properties(ui: &mut egui::Ui) {
    section(ui, "Inspecteur de propriétés");
    ui.strong("Aucun élément sélectionné");
    ui.small("Sélectionner un élément pour afficher ses propriétés.");
    ui.add_space(8.0);
    // One recessed group for the property table. No editable dummy values,
    // zebra stripes, permanent row lines or new controls.
    theme::well(ui).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        egui::Grid::new("empty_property_grid")
            .num_columns(2)
            .striped(false)
            .spacing([12.0, 7.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Propriété").small().strong());
                ui.label(RichText::new("Valeur").small().strong());
                ui.end_row();
                for label in [
                    "Nom",
                    "Type",
                    "Calque",
                    "Position X / Y / Z",
                    "Rotation X / Y / Z",
                    "Échelle X / Y / Z",
                    "Visibilité",
                    "Matériau",
                    "Composants",
                ] {
                    ui.label(label);
                    ui.label(RichText::new("—").weak());
                    ui.end_row();
                }
            });
    });
    ui.small("Grille indicative.")
        .on_hover_text("Aucun objet ni valeur de scène n'est créé.");
}

fn files(ui: &mut egui::Ui) {
    section(ui, "Fichiers du projet");
    ui.strong("Aucun projet ouvert");
    ui.horizontal_wrapped(|ui| {
        for kind in ["Scènes", "Code Rust", "Shaders WGSL", "Ressources"] {
            theme::category_tile(ui, kind);
        }
    });
    ui.small("Gestion des fichiers : EN DEV")
        .on_hover_text("Les fichiers liés au projet et la création de modules, structures et scripts seront disponibles après implémentation du modèle de projet.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_and_compact_selection_are_independent() {
        let mut panels = EditorPanels::default();
        for dock in Dock::ALL {
            assert!(panels.visible(dock, true));
            assert!(!panels.visible(dock, false));
            panels.toggle(dock, true);
            assert!(!panels.visible(dock, true));
            panels.toggle(dock, true);
        }
        panels.toggle(Dock::Elements, false);
        assert!(panels.visible(Dock::Elements, false));
        panels.toggle(Dock::Properties, false);
        assert!(!panels.visible(Dock::Elements, false));
        assert!(panels.visible(Dock::Properties, false));
        panels.toggle(Dock::Properties, false);
        assert_eq!(panels.compact, None);
        assert!(Dock::ALL.into_iter().all(|dock| panels.visible(dock, true)));
    }

    #[test]
    fn filters_independently_control_hierarchy_and_layers() {
        let mut panels = EditorPanels::default();
        for wide in [true, false] {
            panels.set_section(0, wide, true);
            panels.set_section(1, wide, true);
            panels.set_section(0, wide, false);
            assert!(!panels.section_visible(0, wide));
            assert!(panels.section_visible(1, wide));
            assert!(panels.visible(Dock::Elements, wide));
            panels.set_section(1, wide, false);
            assert!(!panels.visible(Dock::Elements, wide));
            panels.set_section(0, wide, true);
            assert!(panels.section_visible(0, wide));
            assert!(!panels.section_visible(1, wide));
        }
        // Opening a different compact dock must not affect wide filters.
        panels.toggle(Dock::Properties, false);
        assert!(panels.visible(Dock::Properties, false));
        assert!(panels.section_visible(0, true));
        assert!(!panels.section_visible(1, true));
    }

    #[test]
    fn responsive_layout_preserves_room_for_scene() {
        assert!(EditorPanels::wide(1440.0, 900.0));
        assert!(EditorPanels::wide(1240.0, 700.0));
        assert!(!EditorPanels::wide(1239.0, 900.0));
        assert!(!EditorPanels::wide(1920.0, 699.0));
        assert!(!EditorPanels::wide(960.0, 720.0));
    }
}
