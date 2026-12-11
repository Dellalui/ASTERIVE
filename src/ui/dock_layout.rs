//! Persistent editor docking state, independent of the scene and renderer.
use eframe::egui::{self, Pos2, Rect, Vec2};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Dock {
    Hierarchy,
    Layers,
    Files,
    Properties,
    Engine,
    Console,
    Debug,
    Performance,
    Stress,
}

impl Dock {
    pub(crate) const ALL: [Self; 9] = [
        Self::Hierarchy,
        Self::Layers,
        Self::Files,
        Self::Properties,
        Self::Engine,
        Self::Console,
        Self::Debug,
        Self::Performance,
        Self::Stress,
    ];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Hierarchy => "Hiérarchie",
            Self::Layers => "Calques",
            Self::Files => "Fichiers du projet",
            Self::Properties => "Inspecteur de propriétés",
            Self::Engine => "Aperçu 3D de l'éditeur",
            Self::Console => "Console",
            Self::Debug => "Debug",
            Self::Performance => "Performances",
            Self::Stress => "Tests de stress",
        }
    }

    pub(crate) fn tab(self) -> &'static str {
        match self {
            Self::Hierarchy => "Objets",
            Self::Files => "Fichiers",
            Self::Properties => "Propriétés",
            Self::Engine => "Aperçu 3D",
            Self::Performance => "Perf.",
            Self::Stress => "Stress",
            _ => self.title(),
        }
    }

    pub(crate) fn default_zone(self) -> Zone {
        match self {
            Self::Hierarchy | Self::Layers => Zone::Left,
            Self::Files => Zone::LeftLower,
            Self::Properties | Self::Engine => Zone::Right,
            _ => Zone::Bottom,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Zone {
    Left,
    LeftLower,
    Right,
    Top,
    Bottom,
}

impl Zone {
    pub(crate) const ALL: [Self; 5] = [
        Self::Left,
        Self::LeftLower,
        Self::Right,
        Self::Top,
        Self::Bottom,
    ];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Left => "Gauche haute",
            Self::LeftLower => "Gauche basse",
            Self::Right => "Droite",
            Self::Top => "Haut",
            Self::Bottom => "Bas",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    Hidden,
    Docked(Zone),
    Floating,
    Native,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DockLayout {
    pub(crate) places: [Place; 9],
    pub(crate) home: [Zone; 9],
    pub(crate) active: [Dock; 5],
    pub(crate) collapsed: [bool; 5],
    pub(crate) sizes: [f32; 5],
}

impl Default for DockLayout {
    fn default() -> Self {
        Self {
            places: Dock::ALL.map(|dock| Place::Docked(dock.default_zone())),
            home: Dock::ALL.map(Dock::default_zone),
            active: [
                Dock::Hierarchy,
                Dock::Files,
                Dock::Properties,
                Dock::Console,
                Dock::Console,
            ],
            collapsed: [false; 5],
            sizes: [245.0, 245.0, 305.0, 160.0, 225.0],
        }
    }
}

impl DockLayout {
    pub(crate) fn place(&self, dock: Dock) -> Place {
        self.places[dock as usize]
    }

    pub(crate) fn group(&self, zone: Zone) -> impl Iterator<Item = Dock> + '_ {
        Dock::ALL
            .into_iter()
            .filter(move |dock| self.place(*dock) == Place::Docked(zone))
    }

    pub(crate) fn selected(&self, zone: Zone) -> Option<Dock> {
        let active = self.active[zone as usize];
        if self.place(active) == Place::Docked(zone) {
            Some(active)
        } else {
            self.group(zone).next()
        }
    }

    pub(crate) fn move_to(&mut self, dock: Dock, place: Place) {
        self.places[dock as usize] = place;
        if let Place::Docked(zone) = place {
            self.home[dock as usize] = zone;
            self.active[zone as usize] = dock;
            self.collapsed[zone as usize] = false;
        }
    }

    pub(crate) fn open(&mut self, dock: Dock) {
        match self.place(dock) {
            Place::Hidden => self.move_to(dock, Place::Docked(self.home[dock as usize])),
            Place::Docked(zone) => {
                self.active[zone as usize] = dock;
                self.collapsed[zone as usize] = false;
            }
            _ => {}
        }
    }

    pub(crate) fn encode(&self) -> String {
        use std::fmt::Write as _;
        let mut out = String::from("version=1\n");
        for dock in Dock::ALL {
            let code = match self.place(dock) {
                Place::Hidden => 0,
                Place::Floating => 1,
                Place::Native => 2,
                Place::Docked(zone) => 3 + zone as usize,
            };
            let _ = writeln!(
                out,
                "panel={} {code} {}",
                dock as usize, self.home[dock as usize] as usize
            );
        }
        for zone in Zone::ALL {
            let i = zone as usize;
            let _ = writeln!(
                out,
                "zone={i} {} {} {}",
                self.active[i] as usize, self.collapsed[i], self.sizes[i]
            );
        }
        out
    }

    pub(crate) fn decode(text: &str) -> Result<Self, String> {
        if text.len() > 16_384 {
            return Err("Disposition trop volumineuse".into());
        }
        let mut lines = text.lines();
        if lines.next() != Some("version=1") {
            return Err("Version de disposition invalide".into());
        }
        let mut layout = Self::default();
        let mut seen_panel = [false; 9];
        let mut seen_zone = [false; 5];
        let invalid = || "Disposition invalide ou incomplète".to_owned();
        let index = |value: &str| value.parse::<usize>().map_err(|_| invalid());
        for line in lines {
            let (kind, values) = line.split_once('=').ok_or_else(invalid)?;
            let fields: Vec<_> = values.split_whitespace().collect();
            match kind {
                "panel" if fields.len() == 3 => {
                    let i = index(fields[0])?;
                    let code = index(fields[1])?;
                    let home = *Zone::ALL.get(index(fields[2])?).ok_or_else(invalid)?;
                    let seen = seen_panel.get_mut(i).ok_or_else(invalid)?;
                    if *seen {
                        return Err(invalid());
                    }
                    *seen = true;
                    layout.home[i] = home;
                    layout.places[i] = match code {
                        0 => Place::Hidden,
                        1 => Place::Floating,
                        2 => Place::Native,
                        n => Place::Docked(*Zone::ALL.get(n - 3).ok_or_else(invalid)?),
                    };
                }
                "zone" if fields.len() == 4 => {
                    let i = index(fields[0])?;
                    let seen = seen_zone.get_mut(i).ok_or_else(invalid)?;
                    if *seen {
                        return Err(invalid());
                    }
                    *seen = true;
                    layout.active[i] = *Dock::ALL.get(index(fields[1])?).ok_or_else(invalid)?;
                    layout.collapsed[i] = fields[2].parse().map_err(|_| invalid())?;
                    let size: f32 = fields[3].parse().map_err(|_| invalid())?;
                    if !size.is_finite() || !(40.0..=1200.0).contains(&size) {
                        return Err(invalid());
                    }
                    layout.sizes[i] = size;
                }
                _ => return Err(invalid()),
            }
        }
        if !seen_panel.into_iter().all(|seen| seen) || !seen_zone.into_iter().all(|seen| seen) {
            return Err(invalid());
        }
        Ok(layout)
    }

    pub(crate) fn load(path: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::decode(&text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error.to_string()),
        }
    }

    pub(crate) fn save(&self, path: &Path) -> Result<(), String> {
        let temporary = path.with_extension("layout.tmp");
        std::fs::write(&temporary, self.encode()).map_err(|error| error.to_string())?;
        if let Err(error) = std::fs::rename(&temporary, path) {
            let _ = std::fs::remove_file(temporary);
            return Err(error.to_string());
        }
        Ok(())
    }

    /// The five zones and scene partition the available area. Sizes are
    /// logical points, bounded at render time without destroying preferences.
    pub(crate) fn plan(&self, area: Rect) -> Plan {
        let mut plan = Plan {
            zones: [None; 5],
            scene: area,
        };
        let present = |z| self.selected(z).is_some();
        let collapsed = |z: Zone| self.collapsed[z as usize];
        let horizontal = |z: Zone| {
            if collapsed(z) {
                40.0
            } else {
                self.sizes[z as usize].clamp(120.0, (area.height() * 0.29).max(120.0))
            }
        };
        let mut r = area;
        // Top and bottom occupy only the central column.
        if present(Zone::Left) || present(Zone::LeftLower) {
            let expanded = (present(Zone::Left) && !collapsed(Zone::Left))
                || (present(Zone::LeftLower) && !collapsed(Zone::LeftLower));
            let w = if expanded {
                self.sizes[Zone::Left as usize].clamp(190.0, (area.width() * 0.32).max(190.0))
            } else {
                132.0
            };
            let left = Rect::from_min_max(r.min, Pos2::new(r.left() + w, r.bottom()));
            r.min.x = left.right();
            match (present(Zone::Left), present(Zone::LeftLower)) {
                (true, true) => {
                    let h = if collapsed(Zone::LeftLower) {
                        42.0
                    } else if collapsed(Zone::Left) {
                        (left.height() - 42.0).max(42.0)
                    } else {
                        self.sizes[Zone::LeftLower as usize]
                            .clamp(110.0, (left.height() - 110.0).max(110.0))
                    };
                    let split = left.bottom() - h;
                    plan.zones[Zone::Left as usize] =
                        Some(Rect::from_min_max(left.min, Pos2::new(left.right(), split)));
                    plan.zones[Zone::LeftLower as usize] =
                        Some(Rect::from_min_max(Pos2::new(left.left(), split), left.max));
                }
                (true, false) => plan.zones[Zone::Left as usize] = Some(left),
                (false, true) => plan.zones[Zone::LeftLower as usize] = Some(left),
                _ => {}
            }
        }
        if present(Zone::Right) {
            let w = if collapsed(Zone::Right) {
                132.0
            } else {
                self.sizes[Zone::Right as usize].clamp(250.0, (area.width() * 0.32).max(250.0))
            };
            plan.zones[Zone::Right as usize] =
                Some(Rect::from_min_max(Pos2::new(r.right() - w, r.top()), r.max));
            r.max.x -= w;
        }
        if present(Zone::Top) {
            let h = horizontal(Zone::Top);
            plan.zones[Zone::Top as usize] =
                Some(Rect::from_min_max(r.min, Pos2::new(r.right(), r.top() + h)));
            r.min.y += h;
        }
        if present(Zone::Bottom) {
            let h = horizontal(Zone::Bottom);
            plan.zones[Zone::Bottom as usize] = Some(Rect::from_min_max(
                Pos2::new(r.left(), r.bottom() - h),
                r.max,
            ));
            r.max.y -= h;
        }
        plan.scene = r;
        plan
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Plan {
    pub(crate) zones: [Option<Rect>; 5],
    pub(crate) scene: Rect,
}

impl Plan {
    pub(crate) fn target(&self, area: Rect, pos: Pos2) -> Place {
        if let Some(zone) = Zone::ALL
            .into_iter()
            .find(|zone| self.zones[*zone as usize].is_some_and(|rect| rect.contains(pos)))
        {
            return Place::Docked(zone);
        }
        let margin = 65.0;
        if !area.contains(pos) {
            return Place::Floating;
        }
        if pos.x < area.left() + margin {
            return Place::Docked(if pos.y < area.center().y {
                Zone::Left
            } else {
                Zone::LeftLower
            });
        }
        if pos.x > area.right() - margin {
            return Place::Docked(Zone::Right);
        }
        if pos.y < area.top() + margin {
            return Place::Docked(Zone::Top);
        }
        if pos.y > area.bottom() - margin {
            return Place::Docked(Zone::Bottom);
        }
        Place::Floating
    }

    pub(crate) fn preview(&self, area: Rect, zone: Zone) -> Rect {
        self.zones[zone as usize].unwrap_or_else(|| {
            let mut r = area;
            match zone {
                Zone::Left => {
                    r.max.x = r.min.x + 180.0;
                    r.max.y = r.center().y;
                }
                Zone::LeftLower => {
                    r.max.x = r.min.x + 180.0;
                    r.min.y = r.center().y;
                }
                Zone::Right => r.min.x = r.max.x - 180.0,
                Zone::Top => r.max.y = r.min.y + 100.0,
                Zone::Bottom => r.min.y = r.max.y - 100.0,
            }
            r
        })
    }
}

/// Session-only interaction state. It cannot change a saved desktop layout
/// just because the user opens a panel in a smaller window.
#[derive(Default)]
pub(crate) struct EditorPanels {
    pub(crate) layout: DockLayout,
    pub(crate) compact: Option<Dock>,
    pub(crate) dragging: Option<Dock>,
    pub(crate) peek: Option<Zone>,
    pub(crate) rects: [Option<Rect>; 5],
}

impl EditorPanels {
    pub(crate) fn wide(width: f32, height: f32) -> bool {
        width >= 1240.0 && height >= 700.0
    }

    pub(crate) fn visible(&self, dock: Dock, wide: bool) -> bool {
        if wide {
            self.layout.place(dock) != Place::Hidden
        } else {
            self.compact == Some(dock)
        }
    }

    pub(crate) fn open(&mut self, dock: Dock, wide: bool) {
        if wide {
            self.peek = None;
            self.layout.open(dock);
        } else {
            self.compact = Some(dock);
        }
    }

    pub(crate) fn toggle(&mut self, dock: Dock, wide: bool) {
        if wide {
            self.peek = None;
            if self.visible(dock, true) {
                self.layout.move_to(dock, Place::Hidden);
            } else {
                self.layout.open(dock);
            }
        } else {
            self.compact = if self.compact == Some(dock) {
                None
            } else {
                Some(dock)
            };
        }
    }

    pub(crate) fn toolbar(&mut self, ui: &mut egui::Ui, wide: bool) {
        for (dock, label) in [
            (Dock::Hierarchy, "Afficher la hiérarchie"),
            (Dock::Layers, "Afficher les calques"),
            (Dock::Files, "Afficher les fichiers"),
            (Dock::Properties, "Afficher l'inspecteur"),
            (Dock::Engine, "Afficher l’aperçu 3D"),
            (Dock::Console, "Afficher le journal"),
            (Dock::Debug, "Afficher le debug"),
            (Dock::Performance, "Afficher les performances"),
            (Dock::Stress, "Afficher les tests de stress"),
        ] {
            let mut visible = self.visible(dock, wide);
            if ui.checkbox(&mut visible, label).changed() {
                self.toggle(dock, wide);
            }
        }
        ui.add_space(6.0);
        if ui.button("Rétablir la disposition").clicked() {
            *self = Self::default();
        }
    }
}

/// Isolated reproducible state exercise, also exposed by the UI stress
/// panel. Never modifies the user's saved layout or creates real windows.
pub(crate) fn exercise_layout(count: usize) -> Result<usize, String> {
    let area = Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 750.0));
    let mut layout = DockLayout::default();
    for i in 0..count {
        let dock = Dock::ALL[i % Dock::ALL.len()];
        let zone = Zone::ALL[(i / 9 + i) % Zone::ALL.len()];
        match i % 7 {
            0 => layout.move_to(dock, Place::Floating),
            1 => layout.move_to(dock, Place::Native),
            2 => layout.move_to(dock, Place::Hidden),
            3 => layout.open(dock),
            4 => layout.collapsed[zone as usize] = !layout.collapsed[zone as usize],
            _ => layout.move_to(dock, Place::Docked(zone)),
        }
        let occurrences = Zone::ALL
            .into_iter()
            .map(|z| layout.group(z).filter(|&p| p == dock).count())
            .sum::<usize>();
        let plan = layout.plan(area);
        if occurrences != matches!(layout.place(dock), Place::Docked(_)) as usize
            || !area.contains_rect(plan.scene)
            || plan.scene.width() < area.width() * 0.35
            || plan.scene.height() < area.height() * 0.40
        {
            return Err(format!("Disposition incohérente à la transition {i}"));
        }
    }
    if DockLayout::decode(&layout.encode())? != layout {
        return Err("La restauration de la disposition diffère de l'état attendu".into());
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_roundtrip_and_bad_data() {
        let mut layout = DockLayout::default();
        layout.move_to(Dock::Files, Place::Native);
        layout.move_to(Dock::Debug, Place::Docked(Zone::Top));
        layout.move_to(Dock::Stress, Place::Hidden);
        layout.collapsed[Zone::Right as usize] = true;
        layout.sizes[0] = 330.0;
        let encoded = layout.encode();
        assert_eq!(DockLayout::decode(&encoded), Ok(layout));
        for bad in [
            "",
            "version=2\n",
            "version=1\n",
            "version=1\npanel=99 0 0\n",
        ] {
            assert!(DockLayout::decode(bad).is_err());
        }
        assert!(DockLayout::decode(&encoded.replace("330", "NaN")).is_err());
        assert!(DockLayout::decode(&(encoded + "panel=0 0 0\n")).is_err());
    }

    #[test]
    fn moving_closing_reopening_and_grouping_never_duplicates() {
        let mut layout = DockLayout::default();
        for dock in Dock::ALL {
            for zone in Zone::ALL {
                layout.move_to(dock, Place::Docked(zone));
                assert_eq!(layout.selected(zone), Some(dock));
                assert_eq!(
                    Zone::ALL
                        .into_iter()
                        .map(|z| layout.group(z).filter(|&d| d == dock).count())
                        .sum::<usize>(),
                    1
                );
            }
            layout.move_to(dock, Place::Native);
            layout.move_to(dock, Place::Hidden);
            layout.open(dock);
            assert_eq!(layout.place(dock), Place::Docked(Zone::Bottom));
        }
    }

    #[test]
    fn compact_visibility_does_not_destroy_desktop_layout() {
        let mut panels = EditorPanels::default();
        let before = panels.layout.clone();
        for dock in Dock::ALL {
            panels.toggle(dock, false);
            assert_eq!(panels.compact, Some(dock));
        }
        assert_eq!(panels.layout, before);
        assert!(EditorPanels::wide(1240.0, 700.0));
        assert!(!EditorPanels::wide(1239.0, 900.0));
        assert!(!EditorPanels::wide(1920.0, 699.0));
    }

    #[test]
    fn default_files_are_left_and_extreme_sizes_preserve_scene() {
        let mut layout = DockLayout::default();
        let area = Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 760.0));
        let p = layout.plan(area);
        let files = p.zones[Zone::LeftLower as usize].unwrap();
        assert!(files.right() <= p.scene.left());
        assert!(files.top() >= p.zones[Zone::Left as usize].unwrap().bottom());
        assert_eq!(
            p.target(area, files.center()),
            Place::Docked(Zone::LeftLower)
        );
        assert_eq!(p.target(area, p.scene.center()), Place::Floating);
        layout.move_to(Dock::Engine, Place::Docked(Zone::Top));
        layout.sizes = [1200.0; 5];
        let p = layout.plan(area);
        assert!(p.scene.width() >= area.width() * 0.35);
        assert!(p.scene.height() >= area.height() * 0.40);
        for (i, rect) in p.zones.iter().enumerate() {
            if let Some(r) = rect {
                assert!(area.contains_rect(*r));
                for s in p.zones[..i].iter().flatten() {
                    let overlap = r.intersect(*s);
                    assert!(!overlap.is_positive());
                }
            }
        }
    }

    #[test]
    fn layout_file_replace_and_restore() {
        let dir = std::env::temp_dir().join(format!("asterive-dock-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("layout");
        let mut layout = DockLayout::default();
        layout.save(&path).unwrap();
        layout.move_to(Dock::Engine, Place::Floating);
        layout.save(&path).unwrap();
        assert_eq!(DockLayout::load(&path), Ok(layout));
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn deterministic_docking_stress_at_all_five_loads() {
        for count in asterive::model::STRESS_LOADS {
            assert_eq!(exercise_layout(count), Ok(count));
        }
    }
}
