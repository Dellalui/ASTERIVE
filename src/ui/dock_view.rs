//! One renderer for docked, embedded floating and native tool windows.
use super::dock_layout::{Dock, DragSource, Place, Plan, Zone};
use super::{Shell, diagrams, editor_panels, theme};
use eframe::egui::{self, Color32, CursorIcon, Id, Pos2, Rect, ScrollArea, Sense, Stroke, Vec2};

impl Shell {
    pub(super) fn open_tool(&mut self, dock: Dock, wide: bool) {
        self.state.select_page(asterive::model::Page::Editor);
        self.panels.open(dock, wide);
    }

    pub(super) fn open_tool_for_context(&mut self, dock: Dock) {
        self.open_tool(dock, self.editor_wide);
    }

    pub(super) fn draw_editor(&mut self, ui: &mut egui::Ui, wide: bool) -> Rect {
        let (area, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        if !self.settings_open
            && let Some(zone) = self.panels.peek
        {
            let clicked_outside = ui.input(|input| {
                input.pointer.button_pressed(egui::PointerButton::Primary)
                    && input.pointer.interact_pos().is_some_and(|pos| {
                        !self.panels.rects[zone as usize].is_some_and(|rect| rect.contains(pos))
                    })
            });
            if (clicked_outside && !egui::Popup::is_any_open(ui.ctx()))
                || ui.input(|input| input.key_pressed(egui::Key::Escape))
            {
                self.panels.peek = None;
            }
        }
        let plan = if wide {
            if let Some(zone) = self.panels.peek {
                let mut temporary = self.panels.layout.clone();
                temporary.collapsed[zone as usize] = false;
                temporary.plan(area)
            } else {
                self.panels.layout.plan(area)
            }
        } else {
            Plan {
                zones: [None; 6],
                scene: area,
            }
        };
        self.panels.rects = plan.zones;
        self.panels.tab_rects = [None; 9];
        let scene_rect = plan.scene.shrink(4.0);
        let mut scene = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("permanent_scene")
                .max_rect(scene_rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        scene.shrink_clip_rect(scene_rect);
        diagrams::viewport(&mut scene, self.state.effective.grid);
        if wide {
            for zone in Zone::ALL {
                if let Some(rect) = plan.zones[zone as usize] {
                    self.dock_group(ui, zone, rect);
                }
            }
            if !self.panels.locked {
                self.resize_docks(ui, area, &plan);
            }
            self.finish_dock_drag(ui, area, &plan);
        } else {
            self.panels.dragging = None;
            self.panels.peek = None;
        }
        scene_rect
    }

    fn dock_group(&mut self, ui: &mut egui::Ui, zone: Zone, rect: Rect) {
        let members: Vec<_> = self.panels.layout.group(zone).collect();
        let Some(active) = self.panels.layout.selected(zone) else {
            return;
        };
        let surface = match zone {
            Zone::Left => theme::Surface::Elements,
            Zone::LeftLower => theme::Surface::Files,
            Zone::Right | Zone::RightLower => theme::Surface::Properties,
            Zone::Bottom | Zone::BottomRight => theme::Surface::Journal,
        };
        ui.painter_at(rect).add(theme::surface_gradient(
            rect,
            ui.visuals().dark_mode,
            surface,
        ));
        let content = rect.shrink(7.0);
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("dock_group", zone as usize))
                .max_rect(content)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.shrink_clip_rect(content);
        // Keep the tab bar independent of the scrolling body.
        ScrollArea::horizontal()
            .id_salt("dock_tabs")
            .scroll_source(
                egui::containers::scroll_area::ScrollSource::SCROLL_BAR
                    | egui::containers::scroll_area::ScrollSource::MOUSE_WHEEL,
            )
            .auto_shrink([false, true])
            .show(&mut child, |ui| {
                ui.horizontal(|ui| {
                    let grip = ui
                        .add_enabled(
                            !self.panels.locked,
                            egui::Button::new("::")
                                .frame_when_inactive(false)
                                .sense(Sense::drag()),
                        )
                        .on_hover_text("Glisser le groupe entier vers une zone d'ancrage");
                    if grip.hovered() && !self.panels.locked {
                        ui.ctx().set_cursor_icon(CursorIcon::Grab);
                    }
                    if grip.drag_started_by(egui::PointerButton::Primary) && !self.panels.locked {
                        self.panels.dragging = Some(DragSource::Group(zone));
                    }
                    for dock in members {
                        // A selected tab must remain readable on the blue fill.
                        let title = egui::RichText::new(dock.tab());
                        let title = if active == dock && ui.visuals().dark_mode {
                            title.color(Color32::from_rgb(240, 248, 255))
                        } else {
                            title
                        };
                        let tab = ui
                            .add(
                                egui::Button::new(title)
                                    .selected(active == dock)
                                    .frame_when_inactive(false)
                                    .sense(if self.panels.locked {
                                        Sense::click()
                                    } else {
                                        Sense::click_and_drag()
                                    }),
                            )
                            .on_hover_text(format!("{} — glisser pour déplacer", dock.title()));
                        if self.panels.reveal_tab == Some(dock) {
                            tab.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
                            self.panels.reveal_tab = None;
                            ui.ctx().request_repaint();
                        }
                        let visible = tab.rect.intersect(ui.clip_rect());
                        if visible.is_positive() {
                            self.panels.tab_rects[dock as usize] = Some(visible);
                        }
                        if tab.hovered() && !self.panels.locked {
                            ui.ctx().set_cursor_icon(CursorIcon::Grab);
                        }
                        if tab.clicked() {
                            if self.panels.layout.collapsed[zone as usize] {
                                self.panels.layout.active[zone as usize] = dock;
                                self.panels.peek = Some(zone);
                                ui.ctx().request_repaint();
                            } else {
                                self.panels.layout.open(dock);
                            }
                        }
                        if tab.drag_started_by(egui::PointerButton::Primary) && !self.panels.locked
                        {
                            self.panels.dragging = Some(DragSource::Tab(dock));
                        }
                        tab.context_menu(|ui| self.dock_options(ui, dock, Some(zone)));
                    }
                    ui.menu_button("...", |ui| self.dock_options(ui, active, Some(zone)))
                        .response
                        .on_hover_text("Ancrage, détachement, repli et fermeture");
                });
            });
        if !self.panels.layout.collapsed[zone as usize] || self.panels.peek == Some(zone) {
            if let Some(dock) = self.panels.layout.selected(zone) {
                child.add_space(5.0);
                self.dock_body(&mut child, dock);
            }
        }
    }

    fn dock_options(&mut self, ui: &mut egui::Ui, dock: Dock, zone: Option<Zone>) {
        ui.strong(dock.title());
        for target in Zone::ALL {
            if ui.button(format!("Ancrer : {}", target.title())).clicked() {
                self.panels.layout.move_to(dock, Place::Docked(target));
                self.panels.compact = None;
                self.panels.peek = None;
                ui.close();
            }
        }
        ui.add_space(4.0);
        if ui.button("Fenêtre flottante").clicked() {
            self.panels.layout.move_to(dock, Place::Floating);
            self.panels.compact = Some(dock);
            ui.close();
        }
        if ui.button("Fenêtre indépendante").clicked() {
            self.panels.layout.move_to(dock, Place::Native);
            self.panels.compact = Some(dock);
            ui.close();
        }
        if let Some(zone) = zone {
            let collapsed = &mut self.panels.layout.collapsed[zone as usize];
            if ui
                .button(if *collapsed {
                    "Épingler / développer"
                } else {
                    "Replier le groupe"
                })
                .clicked()
            {
                *collapsed = !*collapsed;
                self.panels.peek = None;
                ui.close();
            }
        }
        if ui.button("Fermer le panneau").clicked() {
            self.panels.layout.move_to(dock, Place::Hidden);
            if self.panels.compact == Some(dock) {
                self.panels.compact = None;
            }
            ui.close();
        }
    }

    fn dock_body(&mut self, ui: &mut egui::Ui, dock: Dock) {
        ScrollArea::vertical()
            .id_salt(("dock_content", dock as usize))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                match dock {
                    Dock::Hierarchy => editor_panels::elements(ui, [true, false]),
                    Dock::Layers => editor_panels::elements(ui, [false, true]),
                    Dock::Files => editor_panels::files(ui),
                    Dock::Properties => editor_panels::properties(ui),
                    Dock::Engine => Self::renderer_settings(ui),
                    Dock::Console => self.console(ui),
                    Dock::Debug => self.debug(ui),
                    Dock::Performance => self.performance(ui),
                    Dock::Stress => self.stress_controls(ui),
                }
            });
    }

    fn resize_docks(&mut self, ui: &egui::Ui, area: Rect, plan: &Plan) {
        let left = plan.zones[Zone::Left as usize];
        let lower = plan.zones[Zone::LeftLower as usize];
        if let Some(rect) = left.or(lower) {
            let x = rect.right();
            self.resize_handle(
                ui,
                area,
                Zone::Left,
                "editor_elements",
                Pos2::new(x, area.top()),
                Pos2::new(x, area.bottom()),
            );
        }
        if let (Some(_), Some(rect)) = (left, lower) {
            let y = rect.top();
            self.resize_handle(
                ui,
                area,
                Zone::LeftLower,
                "editor_files",
                Pos2::new(rect.left(), y),
                Pos2::new(rect.right(), y),
            );
        }
        let right = plan.zones[Zone::Right as usize];
        let lower = plan.zones[Zone::RightLower as usize];
        if let Some(rect) = right.or(lower) {
            self.resize_handle(
                ui,
                area,
                Zone::Right,
                "editor_properties",
                Pos2::new(rect.left(), area.top()),
                Pos2::new(rect.left(), area.bottom()),
            );
        }
        if let (Some(_), Some(rect)) = (right, lower) {
            self.resize_handle(
                ui,
                area,
                Zone::RightLower,
                "editor_right_lower",
                rect.left_top(),
                rect.right_top(),
            );
        }
        let first = plan.zones[Zone::Bottom as usize];
        let second = plan.zones[Zone::BottomRight as usize];
        if let Some(rect) = first.or(second) {
            self.resize_handle(
                ui,
                area,
                Zone::Bottom,
                "editor_bottom",
                Pos2::new(plan.scene.left(), rect.top()),
                Pos2::new(plan.scene.right(), rect.top()),
            );
        }
        if let (Some(_), Some(rect)) = (first, second) {
            self.resize_handle(
                ui,
                plan.scene,
                Zone::BottomRight,
                "editor_bottom_split",
                rect.left_top(),
                rect.left_bottom(),
            );
        }
    }

    fn resize_handle(
        &mut self,
        ui: &egui::Ui,
        area: Rect,
        zone: Zone,
        name: &str,
        a: Pos2,
        b: Pos2,
    ) {
        let hit = Rect::from_two_pos(a, b).expand(4.0);
        let response = ui.interact(hit, Id::new(name).with("__resize"), Sense::drag());
        let vertical = matches!(zone, Zone::Left | Zone::Right | Zone::BottomRight);
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(if vertical {
                CursorIcon::ResizeHorizontal
            } else {
                CursorIcon::ResizeVertical
            });
            ui.painter()
                .line_segment([a, b], Stroke::new(1.0_f32, theme::ACCENT));
        }
        if response.dragged() {
            if let Some(pos) = response.interact_pointer_pos() {
                let size = match zone {
                    Zone::Left => pos.x - area.left(),
                    Zone::Right | Zone::BottomRight => area.right() - pos.x,
                    Zone::LeftLower | Zone::RightLower | Zone::Bottom => area.bottom() - pos.y,
                };
                self.panels.layout.sizes[zone as usize] = size.clamp(40.0, 1200.0);
                self.panels.layout.collapsed[zone as usize] = false;
                self.panels.peek = None;
                ui.ctx().request_repaint();
            }
        }
    }

    fn finish_dock_drag(&mut self, ui: &egui::Ui, area: Rect, plan: &Plan) {
        let Some(source) = self.panels.dragging else {
            return;
        };
        let (pos, released, down, escape) = ui.input(|input| {
            (
                input.pointer.interact_pos(),
                input.pointer.button_released(egui::PointerButton::Primary),
                input.pointer.primary_down(),
                input.key_pressed(egui::Key::Escape),
            )
        });
        if escape || self.panels.locked || self.settings_open {
            self.panels.dragging = None;
            return;
        }
        if let Some(pos) = pos {
            if ui.ctx().content_rect().contains(pos) && pos.y < area.top() {
                if released || !down {
                    self.panels.dragging = None;
                    self.panels.peek = None;
                    ui.ctx().request_repaint();
                }
                return;
            }
            let target = if !ui.ctx().content_rect().contains(pos) {
                Place::Native
            } else {
                plan.drag_target(area, pos)
            };
            let anchor = if let (DragSource::Tab(_), Place::Docked(zone)) = (source, target) {
                self.panels.layout.group(zone).find_map(|dock| {
                    let rect = self.panels.tab_rects[dock as usize]?;
                    rect.contains(pos)
                        .then_some((dock, pos.x >= rect.center().x))
                })
            } else {
                None
            };
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            // Preview the exact layout after a drop rather than an arbitrary
            // strip; the saved layout remains untouched until release.
            if let Place::Docked(zone) = target {
                let mut projected = self.panels.layout.clone();
                projected.apply_drop(source, target, anchor);
                if let Some(rect) = projected.plan(area).zones[zone as usize] {
                    let rect = rect.intersect(area);
                    ui.painter().rect_filled(
                        rect,
                        5.0,
                        Color32::from_rgba_unmultiplied(44, 166, 220, 48),
                    );
                    ui.painter().rect_stroke(
                        rect,
                        5.0,
                        Stroke::new(1.5_f32, theme::ACCENT),
                        egui::StrokeKind::Inside,
                    );
                }
                if let Some((dock, after)) = anchor
                    && let Some(rect) = self.panels.tab_rects[dock as usize]
                {
                    let x = if after { rect.right() } else { rect.left() };
                    ui.painter().line_segment(
                        [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                        Stroke::new(3.0_f32, theme::ACCENT),
                    );
                }
            }
            for (zone, rect) in plan.drop_targets() {
                let selected = target == Place::Docked(zone);
                ui.painter().rect_filled(
                    rect,
                    4.0,
                    if selected {
                        Color32::from_rgba_unmultiplied(28, 121, 171, 190)
                    } else {
                        Color32::from_rgba_unmultiplied(20, 52, 73, 140)
                    },
                );
                ui.painter().rect_stroke(
                    rect,
                    4.0,
                    Stroke::new(1.0_f32, theme::ACCENT),
                    egui::StrokeKind::Inside,
                );
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    match zone {
                        Zone::Left => "G. haute",
                        Zone::LeftLower => "G. basse",
                        Zone::Right => "D. haute",
                        Zone::RightLower => "D. basse",
                        Zone::Bottom => "Bas G.",
                        Zone::BottomRight => "Bas D.",
                    },
                    egui::FontId::proportional(12.0),
                    Color32::WHITE,
                );
            }
            if area.contains(pos) && target == Place::Floating {
                let text = match source {
                    DragSource::Tab(_) => "Détacher",
                    DragSource::Group(_) => "Choisir un ancrage",
                };
                let r = Rect::from_center_size(pos, Vec2::new(140.0, 34.0)).intersect(area);
                ui.painter()
                    .rect_filled(r, 5.0, Color32::from_rgba_unmultiplied(26, 64, 87, 220));
                ui.painter().text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    text,
                    egui::FontId::proportional(13.0),
                    Color32::WHITE,
                );
            }
            if released {
                self.panels.layout.apply_drop(source, target, anchor);
                if let Place::Docked(zone) = target {
                    self.panels.reveal_tab = self.panels.layout.selected(zone);
                }
                self.panels.dragging = None;
                self.panels.peek = None;
                ui.ctx().request_repaint();
            }
        }
        if !down {
            self.panels.dragging = None;
        }
    }

    pub(super) fn draw_floating_tools(&mut self, ctx: &egui::Context, wide: bool) {
        let tools: Vec<_> = if wide {
            Dock::ALL
                .into_iter()
                .filter(|dock| {
                    matches!(
                        self.panels.layout.place(*dock),
                        Place::Floating | Place::Native
                    )
                })
                .collect()
        } else {
            self.panels.compact.into_iter().collect()
        };
        for dock in tools {
            let native = self.panels.layout.place(dock) == Place::Native;
            // Smoke/headless use embedded windows and never spawn OS windows.
            if native && self.layout_path.is_some() && !ctx.embed_viewports() {
                ctx.show_viewport_immediate(
                    egui::ViewportId::from_hash_of(("asterive_tool", dock as usize)),
                    egui::ViewportBuilder::default()
                        .with_title(format!("ASTERIVE | {}", dock.title()))
                        .with_inner_size([520.0, 420.0])
                        .with_min_inner_size([260.0, 180.0]),
                    |ctx, class| {
                        if class == egui::ViewportClass::Embedded {
                            self.embedded_tool(ctx, dock, wide);
                        } else if ctx.input(|i| i.viewport().close_requested()) {
                            self.panels.layout.move_to(dock, Place::Hidden);
                            self.panels.compact = None;
                        } else {
                            egui::CentralPanel::default().frame(theme::panel(ctx)).show(
                                ctx,
                                |ui| {
                                    if self.settings_open {
                                        ui.disable();
                                    }
                                    self.floating_toolbar(ui, dock, false);
                                    self.dock_body(ui, dock);
                                },
                            );
                        }
                    },
                );
            } else {
                self.embedded_tool(ctx, dock, wide);
            }
        }
    }

    fn floating_toolbar(&mut self, ui: &mut egui::Ui, dock: Dock, can_drag: bool) {
        ui.horizontal_wrapped(|ui| {
            if can_drag && !self.panels.locked {
                let grip = ui
                    .add(egui::Button::new(":: Glisser").sense(Sense::drag()))
                    .on_hover_text("Glisser vers une zone pour ré-ancrer");
                if grip.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::Grab);
                }
                if grip.drag_started_by(egui::PointerButton::Primary) {
                    self.panels.dragging = Some(DragSource::Tab(dock));
                }
            }
            if ui.button("Ré-ancrer").clicked() {
                let home = self.panels.layout.home[dock as usize];
                self.panels.layout.move_to(dock, Place::Docked(home));
                self.panels.compact = None;
            }
            ui.menu_button("Options", |ui| self.dock_options(ui, dock, None));
        });
        ui.add_space(5.0);
    }

    fn embedded_tool(&mut self, ctx: &egui::Context, dock: Dock, wide: bool) {
        let mut open = true;
        egui::Window::new(dock.title())
            .id(Id::new(("asterive_floating", dock as usize)))
            .open(&mut open)
            .default_size([420.0, 300.0])
            .resizable(!wide || !self.panels.locked)
            .movable(!wide || !self.panels.locked)
            .constrain(true)
            .show(ctx, |ui| {
                self.floating_toolbar(ui, dock, wide);
                self.dock_body(ui, dock);
            });
        if !open {
            if wide {
                self.panels.layout.move_to(dock, Place::Hidden);
            }
            self.panels.compact = None;
        }
    }
}
