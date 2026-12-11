//! Empty scene and project panels, reused in every dock or floating viewport.
use super::{dev, dev_row, theme};
use eframe::egui::{self, RichText};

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

pub(crate) fn elements(ui: &mut egui::Ui, sections: [bool; 2]) {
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
            ui.small("Aucun calque créé.").on_hover_text(
                "Organiser les éléments par calque, masquer ou verrouiller un groupe.",
            );
            dev_row(
                ui,
                "Nouveau calque",
                "La gestion des calques n'est pas encore disponible.",
            );
        });
    }
}

pub(crate) fn properties(ui: &mut egui::Ui) {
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

pub(crate) fn files(ui: &mut egui::Ui) {
    section(ui, "Fichiers du projet");
    ui.strong("Aucun projet ouvert");
    theme::well(ui).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        for kind in [
            "Scènes",
            "Code Rust",
            "Shaders WGSL",
            "Textures",
            "Modèles",
            "Ressources",
        ] {
            ui.label(format!(">  {kind}"))
                .on_hover_text("Catégorie prévue, pas un dossier existant.");
        }
    });
    ui.small("Gestion des fichiers : EN DEV")
        .on_hover_text("Les fichiers liés au projet et la création de modules, structures et scripts seront disponibles après implémentation du modèle de projet.");
}
