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
    RightLower,
    Bottom,
    BottomRight,
}

impl Zone {
    pub(crate) const ALL: [Self; 6] = [
        Self::Left,
        Self::LeftLower,
        Self::Right,
        Self::RightLower,
        Self::Bottom,
        Self::BottomRight,
    ];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Left => "Gauche haute",
            Self::LeftLower => "Gauche basse",
            Self::Right => "Droite haute",
            Self::RightLower => "Droite basse",
            Self::Bottom => "Bas gauche",
            Self::BottomRight => "Bas droite",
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DragSource {
    Tab(Dock),
    Group(Zone),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DockLayout {
    pub(crate) places: [Place; 9],
    pub(crate) order: [Dock; 9],
    pub(crate) home: [Zone; 9],
    pub(crate) active: [Dock; 6],
    pub(crate) collapsed: [bool; 6],
    pub(crate) sizes: [f32; 6],
}

impl Default for DockLayout {
    fn default() -> Self {
        Self {
            places: Dock::ALL.map(|dock| Place::Docked(dock.default_zone())),
            order: Dock::ALL,
            home: Dock::ALL.map(Dock::default_zone),
            active: [
                Dock::Hierarchy,
                Dock::Files,
                Dock::Properties,
                Dock::Console,
                Dock::Console,
                Dock::Debug,
            ],
            collapsed: [false; 6],
            sizes: [245.0, 245.0, 305.0, 160.0, 225.0, 300.0],
        }
    }
}

impl DockLayout {
    pub(crate) fn place(&self, dock: Dock) -> Place {
        self.places[dock as usize]
    }

    pub(crate) fn group(&self, zone: Zone) -> impl Iterator<Item = Dock> + '_ {
        self.order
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

    /// Reorder a tab relative to another tab without changing any places.
    pub(crate) fn reorder(&mut self, dock: Dock, anchor: Dock, after: bool) {
        if dock == anchor {
            return;
        }
        let mut order: Vec<_> = self
            .order
            .into_iter()
            .filter(|&item| item != dock)
            .collect();
        let index = order.iter().position(|&item| item == anchor).unwrap();
        order.insert(index + after as usize, dock);
        self.order.copy_from_slice(&order);
    }

    pub(crate) fn apply_drop(
        &mut self,
        source: DragSource,
        place: Place,
        anchor: Option<(Dock, bool)>,
    ) {
        match source {
            DragSource::Tab(dock) => {
                if let Place::Docked(zone) = place {
                    if let Some((other, after)) = anchor
                        && self.place(other) == Place::Docked(zone)
                    {
                        self.reorder(dock, other, after);
                    }
                }
                self.move_to(dock, place);
            }
            DragSource::Group(from) => {
                if let Place::Docked(to) = place
                    && from != to
                {
                    let members: Vec<_> = self.group(from).collect();
                    let active = self.selected(from);
                    let mut last = self.group(to).last();
                    for dock in members {
                        if let Some(anchor) = last {
                            self.reorder(dock, anchor, true);
                        }
                        self.move_to(dock, place);
                        last = Some(dock);
                    }
                    if let Some(active) = active {
                        self.active[to as usize] = active;
                    }
                }
            }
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
        let mut out = String::from("version=3\norder=");
        for (i, dock) in self.order.into_iter().enumerate() {
            if i != 0 {
                out.push(' ');
            }
            let _ = write!(out, "{}", dock as usize);
        }
        out.push('\n');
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
        let version = match lines.next() {
            Some("version=1") => 1,
            Some("version=2") => 2,
            Some("version=3") => 3,
            _ => return Err("Version de disposition invalide".into()),
        };
        let mut layout = Self::default();
        // Slot 3 migrates the former top group to the lower right.
        let count = if version < 3 { 5 } else { Zone::ALL.len() };
        let zones = &Zone::ALL[..count];
        let mut seen_order = false;
        let mut seen_panel = [false; 9];
        let mut seen_zone = [false; 6];
        let invalid = || "Disposition invalide ou incomplète".to_owned();
        let index = |value: &str| value.parse::<usize>().map_err(|_| invalid());
        for line in lines {
            let (kind, values) = line.split_once('=').ok_or_else(invalid)?;
            let fields: Vec<_> = values.split_whitespace().collect();
            match kind {
                "order" if version >= 2 && fields.len() == 9 && !seen_order => {
                    let mut seen = [false; 9];
                    for (i, field) in fields.iter().enumerate() {
                        let j = index(field)?;
                        let item = *Dock::ALL.get(j).ok_or_else(invalid)?;
                        if seen[j] {
                            return Err(invalid());
                        }
                        seen[j] = true;
                        layout.order[i] = item;
                    }
                    seen_order = true;
                }
                "panel" if fields.len() == 3 => {
                    let i = index(fields[0])?;
                    let code = index(fields[1])?;
                    let home = *zones.get(index(fields[2])?).ok_or_else(invalid)?;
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
                        n => Place::Docked(*zones.get(n - 3).ok_or_else(invalid)?),
                    };
                }
                "zone" if fields.len() == 4 => {
                    let i = index(fields[0])?;
                    let seen = seen_zone[..count].get_mut(i).ok_or_else(invalid)?;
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
        if (version >= 2 && !seen_order)
            || !seen_panel.into_iter().all(|seen| seen)
            || !seen_zone[..count].iter().all(|&seen| seen)
        {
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

    /// The six zones and scene partition the available area. Sizes are
    /// logical points, bounded at render time without destroying preferences.
    pub(crate) fn plan(&self, area: Rect) -> Plan {
        let mut plan = Plan {
            zones: [None; 6],
            scene: area,
        };
        let present = |z| self.selected(z).is_some();
        let collapsed = |z: Zone| self.collapsed[z as usize];
        let mut r = area;
        for (upper, lower, min_width) in [
            (Zone::Left, Zone::LeftLower, 190.0),
            (Zone::Right, Zone::RightLower, 250.0),
        ] {
            if !present(upper) && !present(lower) {
                continue;
            }
            let expanded =
                (present(upper) && !collapsed(upper)) || (present(lower) && !collapsed(lower));
            let w = if expanded {
                self.sizes[upper as usize].clamp(min_width, (area.width() * 0.32).max(min_width))
            } else {
                132.0
            };
            let mut column = r;
            if upper == Zone::Left {
                r.min.x += w;
                column.max.x = r.min.x;
            } else {
                r.max.x -= w;
                column.min.x = r.max.x;
            }
            match (present(upper), present(lower)) {
                (true, true) => {
                    let h = if collapsed(lower) {
                        42.0
                    } else if collapsed(upper) {
                        (column.height() - 42.0).max(42.0)
                    } else {
                        self.sizes[lower as usize]
                            .clamp(110.0, (column.height() - 110.0).max(110.0))
                    };
                    let mut top = column;
                    top.max.y -= h;
                    column.min.y = top.max.y;
                    plan.zones[upper as usize] = Some(top);
                    plan.zones[lower as usize] = Some(column);
                }
                (true, false) => plan.zones[upper as usize] = Some(column),
                _ => plan.zones[lower as usize] = Some(column),
            }
        }
        let left = Zone::Bottom;
        let right = Zone::BottomRight;
        if present(left) || present(right) {
            let expanded =
                (present(left) && !collapsed(left)) || (present(right) && !collapsed(right));
            let h = if expanded {
                self.sizes[left as usize].clamp(120.0, (area.height() * 0.29).max(120.0))
            } else {
                40.0
            };
            let mut row = r;
            r.max.y -= h;
            row.min.y = r.max.y;
            if present(left) && present(right) {
                let min = (row.width() * 0.5).min(160.0);
                let width = self.sizes[right as usize].clamp(min, row.width() - min);
                let mut first = row;
                first.max.x -= width;
                row.min.x = first.max.x;
                plan.zones[left as usize] = Some(first);
                plan.zones[right as usize] = Some(row);
            } else {
                let only = if present(left) { left } else { right };
                plan.zones[only as usize] = Some(row);
            }
        }
        plan.scene = r;
        plan
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Plan {
    pub(crate) zones: [Option<Rect>; 6],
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
        if pos.y > area.bottom() {
            return Place::Docked(if pos.x <= self.scene.center().x {
                Zone::Bottom
            } else {
                Zone::BottomRight
            });
        }
        if pos.y >= area.top() && (pos.x < area.left() || pos.x > area.right()) {
            return Place::Docked(match (pos.x < area.left(), pos.y < area.center().y) {
                (true, true) => Zone::Left,
                (true, false) => Zone::LeftLower,
                (false, true) => Zone::Right,
                (false, false) => Zone::RightLower,
            });
        }
        Place::Floating
    }

    /// Broad, disjoint edge bands in the visible scene. The preview and hit
    /// testing share these exact rectangles, leaving the center for floating.
    pub(crate) fn drop_targets(&self) -> [(Zone, Rect); 6] {
        let s = self.scene;
        let edge_x = (s.width() * 0.16).clamp(44.0, 100.0).min(s.width() * 0.25);
        let edge_y = (s.height() * 0.16).clamp(32.0, 64.0).min(s.height() * 0.25);
        let left = s.left() + edge_x;
        let right = s.right() - edge_x;
        let middle = s.center().y;
        [
            (
                Zone::Left,
                Rect::from_min_max(s.min, Pos2::new(left, middle)),
            ),
            (
                Zone::LeftLower,
                Rect::from_min_max(Pos2::new(s.left(), middle), Pos2::new(left, s.bottom())),
            ),
            (
                Zone::Right,
                Rect::from_min_max(Pos2::new(right, s.top()), Pos2::new(s.right(), middle)),
            ),
            (
                Zone::RightLower,
                Rect::from_min_max(Pos2::new(right, middle), s.max),
            ),
            (
                Zone::Bottom,
                Rect::from_min_max(
                    Pos2::new(left, s.bottom() - edge_y),
                    Pos2::new(s.center().x, s.bottom()),
                ),
            ),
            (
                Zone::BottomRight,
                Rect::from_min_max(
                    Pos2::new(s.center().x, s.bottom() - edge_y),
                    Pos2::new(right, s.bottom()),
                ),
            ),
        ]
    }

    pub(crate) fn drag_target(&self, area: Rect, pos: Pos2) -> Place {
        self.drop_targets()
            .into_iter()
            .find(|(_, rect)| rect.contains(pos))
            .map_or_else(|| self.target(area, pos), |(zone, _)| Place::Docked(zone))
    }
}

/// Session-only interaction state. It cannot change a saved desktop layout
/// just because the user opens a panel in a smaller window.
#[derive(Default)]
pub(crate) struct EditorPanels {
    pub(crate) layout: DockLayout,
    pub(crate) compact: Option<Dock>,
    pub(crate) dragging: Option<DragSource>,
    pub(crate) locked: bool,
    pub(crate) tab_rects: [Option<Rect>; 9],
    pub(crate) reveal_tab: Option<Dock>,
    pub(crate) peek: Option<Zone>,
    pub(crate) rects: [Option<Rect>; 6],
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
        if wide {
            ui.checkbox(
                &mut self.locked,
                "Verrouiller le déplacement et le redimensionnement",
            );
            if self.locked {
                self.dragging = None;
            }
        }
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
        match i % 9 {
            0 => layout.move_to(dock, Place::Floating),
            1 => layout.move_to(dock, Place::Native),
            2 => layout.move_to(dock, Place::Hidden),
            3 => layout.open(dock),
            4 => layout.collapsed[zone as usize] = !layout.collapsed[zone as usize],
            5 => layout.apply_drop(
                DragSource::Tab(dock),
                Place::Docked(zone),
                layout.selected(zone).map(|anchor| (anchor, i % 2 == 0)),
            ),
            6 => layout.apply_drop(
                DragSource::Group(zone),
                Place::Docked(Zone::ALL[(zone as usize + 1) % Zone::ALL.len()]),
                None,
            ),
            _ => layout.move_to(dock, Place::Docked(zone)),
        }
        for item in Dock::ALL {
            if layout.order.iter().filter(|&&d| d == item).count() != 1 {
                return Err(format!("Ordre des onglets invalide à la transition {i}"));
            }
        }
        let occurrences = Zone::ALL
            .into_iter()
            .map(|z| layout.group(z).filter(|&p| p == dock).count())
            .sum::<usize>();
        let plan = layout.plan(area);
        for (zone, rect) in plan.drop_targets() {
            if !rect.is_positive()
                || !plan.scene.contains_rect(rect)
                || plan.drag_target(area, rect.center()) != Place::Docked(zone)
            {
                return Err(format!("Cible de dépôt invalide à la transition {i}"));
            }
        }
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
    fn split_bottom_and_migrate_old_top() {
        let mut layout = DockLayout::default();
        let area = Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 760.0));
        layout.move_to(Dock::Engine, Place::Docked(Zone::RightLower));
        let encoded = layout.encode().replace("version=3", "version=2");
        let old = encoded.split("zone=5 ").next().unwrap();
        assert_eq!(DockLayout::decode(old), Ok(layout.clone()));
        layout.move_to(Dock::Debug, Place::Docked(Zone::BottomRight));
        let plan = layout.plan(area);
        let rect = |zone: Zone| plan.zones[zone as usize].unwrap();
        assert_eq!(rect(Zone::Right).bottom(), rect(Zone::RightLower).top());
        assert_eq!(rect(Zone::Bottom).right(), rect(Zone::BottomRight).left());
        assert_eq!(rect(Zone::BottomRight).right(), plan.scene.right());
        assert_eq!(rect(Zone::Bottom).top(), plan.scene.bottom());
        assert_eq!(DockLayout::decode(&layout.encode()), Ok(layout.clone()));
        layout.move_to(Dock::Debug, Place::Hidden);
        let plan = layout.plan(area);
        let bottom = plan.zones[Zone::Bottom as usize].unwrap();
        assert_eq!(bottom.width(), plan.scene.width());
    }

    #[test]
    fn layout_roundtrip_and_bad_data() {
        let mut layout = DockLayout::default();
        layout.move_to(Dock::Files, Place::Native);
        layout.move_to(Dock::Debug, Place::Docked(Zone::RightLower));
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
    fn reorder_and_group_drop_preserve_order_active_and_legacy_layout() {
        let mut layout = DockLayout::default();
        let v2 = layout.encode();
        let v2 = v2.split("zone=5 ").next().unwrap();
        let legacy = v2.replace("version=3\norder=0 1 2 3 4 5 6 7 8\n", "version=1\n");
        assert_eq!(DockLayout::decode(&legacy), Ok(layout.clone()));
        layout.apply_drop(
            DragSource::Tab(Dock::Layers),
            Place::Docked(Zone::Left),
            Some((Dock::Hierarchy, false)),
        );
        assert_eq!(
            layout.group(Zone::Left).collect::<Vec<_>>(),
            vec![Dock::Layers, Dock::Hierarchy]
        );
        layout.apply_drop(DragSource::Group(Zone::Left), Place::Floating, None);
        assert_eq!(layout.selected(Zone::Left), Some(Dock::Layers));
        layout.apply_drop(
            DragSource::Group(Zone::Left),
            Place::Docked(Zone::Right),
            None,
        );
        assert_eq!(
            layout.group(Zone::Right).collect::<Vec<_>>(),
            vec![
                Dock::Properties,
                Dock::Engine,
                Dock::Layers,
                Dock::Hierarchy
            ]
        );
        assert_eq!(layout.selected(Zone::Right), Some(Dock::Layers));
        assert_eq!(layout.selected(Zone::Left), None);
        let encoded = layout.encode();
        assert_eq!(DockLayout::decode(&encoded), Ok(layout));
        let bad = encoded
            .lines()
            .map(|line| {
                if line.starts_with("order=") {
                    "order=0 0 2 3 4 5 6 7 8"
                } else {
                    line
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(DockLayout::decode(&bad).is_err());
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
            assert_eq!(layout.place(dock), Place::Docked(Zone::BottomRight));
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
        for (zone, rect) in p.drop_targets() {
            assert!(p.scene.contains_rect(rect));
            assert_eq!(p.drag_target(area, rect.center()), Place::Docked(zone));
        }
        layout.move_to(Dock::Engine, Place::Docked(Zone::RightLower));
        layout.sizes = [1200.0; 6];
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
    fn drag_bands_cover_both_sides_and_bottom() {
        let mut layout = DockLayout::default();
        layout.move_to(Dock::Console, Place::Hidden);
        layout.move_to(Dock::Debug, Place::Hidden);
        layout.move_to(Dock::Performance, Place::Hidden);
        layout.move_to(Dock::Stress, Place::Hidden);
        let area = Rect::from_min_size(Pos2::new(8.0, 96.0), Vec2::new(1440.0, 720.0));
        let p = layout.plan(area);
        assert!(p.zones[Zone::RightLower as usize].is_none());
        assert!(p.zones[Zone::Bottom as usize].is_none());
        let targets = p.drop_targets();
        for (i, (zone, rect)) in targets.iter().enumerate() {
            assert!(rect.is_positive());
            assert!(p.scene.contains_rect(*rect));
            for (_, other) in &targets[..i] {
                assert!(!rect.intersect(*other).is_positive());
            }
            let inset = rect.shrink(2.0);
            for point in [inset.center(), inset.left_top(), inset.right_bottom()] {
                assert_eq!(p.drag_target(area, point), Place::Docked(*zone));
            }
        }
        let x = p.scene.center().x;
        assert_eq!(
            p.drag_target(area, Pos2::new(x, area.top() - 10.0)),
            Place::Floating
        );
        assert_eq!(
            p.drag_target(area, Pos2::new(x, area.bottom() + 10.0)),
            Place::Docked(Zone::Bottom)
        );
        assert_eq!(p.drag_target(area, p.scene.center()), Place::Floating);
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
