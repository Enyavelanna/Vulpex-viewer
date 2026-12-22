//! Dedicated Combat workspace, using Aurora's shared floater and preference rows.
use crate::ui::{options, widgets};
use crate::{settings::Settings, theme::Palette};
use aurora_i18n::tr;

pub const WINDOW: &str = "combat_workspace";
/// The column of the tabs: wide enough for the longest name (the French
/// "Pings et marqueurs").
const TABS_W: f32 = 196.0;
// The six pages, in the order of the column: Overview, HUD, Map, Pings & Markers,
// Sides, Sharing. Only the Overview works with Combat mode off; the HUD does not
// need the mini-map tools, the pages from the Map on do.
/// The Map page, the first that needs the mini-map tools.
pub(crate) const MINIMAP_TAB: usize = 2;
/// Pings & Markers, which has the editor's button.
pub(crate) const PINGS_TAB: usize = 3;
/// Sides, which the Sharing page links to.
pub(crate) const SIDES_TAB: usize = 4;
/// Sharing.
pub(crate) const SHARING_TAB: usize = 5;
/// Awards, the last page: the medals, with their export to a notecard.
pub(crate) const AWARDS_TAB: usize = 6;

#[derive(Default)]
pub(crate) struct CombatWindow {
    pub tab: usize,
    controls: options::OptionsUi,
    editor: crate::ui::combat_editor::Editor,
    /// The Awards page's Export and Load window.
    pub award_notes: crate::ui::combat_award_notecard::State,
}

impl CombatWindow {
    pub fn editor_open(&self) -> bool {
        self.editor.open
    }
    pub fn map_images(&mut self, images: Vec<crate::ui::minimap::RegionImage>) {
        self.editor.images = images;
    }
    pub fn open_editor(&mut self) {
        self.editor.open = true;
    }
    /// A picture of the map the person asked for, once.
    pub fn take_export(&mut self) -> Option<crate::ui::combat_editor::ExportJob> {
        self.editor.take_export()
    }
    /// A picture is being made: the editor's button waits for it.
    pub fn set_exporting(&mut self, exporting: bool) {
        self.editor.exporting = exporting;
    }
    /// The scoreboard's buttons, on the Overview.
    pub fn scoreboard(&mut self) -> &mut crate::combat::scoreboard_export::Panel {
        &mut self.controls.combat_scoreboard
    }
    pub fn show_editor_map(&mut self) {
        self.editor.open = true;
        self.editor.show_map();
    }
    pub fn show_editor_layers(&mut self) {
        self.editor.open = true;
        self.editor.show_layers();
    }
    pub fn show_editor_set(&mut self) {
        self.editor.open = true;
        self.editor.show_set();
    }
    /// Residents whose pictures the Sides list asked for since the last call.
    pub fn take_wanted_pics(&mut self) -> Vec<uuid::Uuid> {
        self.controls.combat_sides.wanted.drain().collect()
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        p: &Palette,
        settings: &mut Settings,
        world: &crate::world::World,
        images: &std::collections::HashMap<uuid::Uuid, egui::TextureHandle>,
        pics: &std::collections::HashMap<uuid::Uuid, egui::TextureHandle>,
        open: &mut bool,
    ) -> options::OptionsResult {
        let mut result = options::OptionsResult::default();
        if !*open {
            // the windows that show "Undo" are closed: the removal is final
            if !self.editor.open {
                settings.maps.tactical.session.undo = None;
            }
            self.editor.show(ctx, p, &mut settings.maps.tactical, world);
            return result;
        }
        self.controls.combat_sides.pics = pics.clone();
        self.controls.combat_medal_images.clear();
        for asset in &settings.combat.medal_textures {
            if let Ok(id) = uuid::Uuid::parse_str(asset)
                && let Some(image) = images.get(&id)
            {
                self.controls.combat_medal_images.insert(id, image.clone());
            }
        }
        let room = ctx.content_rect();
        let size = egui::vec2(1100.0, 740.0).min(room.size() - egui::vec2(40.0, 80.0));
        widgets::Floater::new(WINDOW, tr!("combat-title"), room.min + egui::vec2(20.0, 50.0), size)
            .steady_size()
            .show(ctx, p, open, |ui| {
                result.changed |= widgets::switch_labeled(ui, p, &mut settings.combat.enabled, tr!("combat-mode")).changed();
                widgets::divider(ui, p);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(TABS_W);
                        for (tab, (icon, label)) in [
                            ("layout-dashboard-filled", tr!("monitor-tab-overview")),
                            ("bolt-filled", tr!("combat-page-hud")),
                            ("map", tr!("combat-page-map")),
                            ("flag-filled", tr!("combat-page-pings-markers")),
                            ("heart-handshake", tr!("combat-page-sides")),
                            ("share", tr!("combat-page-sharing")),
                            ("award-filled", tr!("combat-page-awards")),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            // from the left edge, so the icons stand in one column
                            if widgets::pill_tab(ui, p, icon, label, None, false, self.tab == tab, true).clicked() {
                                self.tab = tab;
                            }
                        }
                    });
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        if self.tab == PINGS_TAB
                            && widgets::action_button(
                                ui,
                                p,
                                "pencil-filled",
                                tr!("combat-editor-open"),
                                widgets::ActionKind::Primary,
                                egui::vec2(0.0, 30.0),
                            )
                            .clicked()
                        {
                            self.editor.open = true;
                        }
                        if self.tab == AWARDS_TAB {
                            ui.horizontal(|ui| {
                                use crate::ui::combat_award_notecard::Mode;
                                let size = egui::vec2(0.0, 30.0);
                                for (mode, icon, label) in [
                                    (Mode::Export, "file-export", tr!("combat-award-export-button")),
                                    (Mode::Load, "file-import", tr!("combat-award-load-button")),
                                ] {
                                    if widgets::action_button(ui, p, icon, label, widgets::ActionKind::Flat, size).clicked() {
                                        self.award_notes.open(mode);
                                    }
                                }
                            });
                            if !self.award_notes.message.is_empty() && self.award_notes.open.is_none() {
                                ui.label(egui::RichText::new(&self.award_notes.message).size(11.5).color(p.muted));
                            }
                            ui.add_space(6.0);
                        }
                        if self.tab >= PINGS_TAB {
                            self.controls.tactical_context = crate::combat::tactical::Context::from_world(world, &settings.maps.tactical);
                        }
                        crate::ui::scroll_area::ScrollArea::vertical().id_salt((WINDOW, self.tab)).show(ui, |ui| {
                            // The preference row engine, native cogs included, draws the cards.
                            let mut r = options::OptionsResult::default();
                            result.changed |= crate::ui::combat_pages::show(ui, p, settings, &mut self.controls, &mut r, self.tab);
                            result.combat_preview = r.combat_preview;
                            result.combat_test_sound = r.combat_test_sound;
                        });
                        if let Some(tab) = self.controls.combat_goto.take() {
                            self.tab = tab;
                        }
                    });
                });
                let now = std::time::Instant::now();
                let text = crate::combat::undo::current(&mut settings.maps.tactical, now).map(|u| u.text.clone());
                if let Some(text) = text
                    && crate::ui::combat_cards::undo_strip(ui, p, ui.max_rect(), &text)
                    && let Some(step) = settings.maps.tactical.session.undo.take()
                {
                    result.changed |= step.restore(Some(&mut settings.combat), &mut settings.maps.tactical);
                }
            });
        crate::ui::combat_award_notecard::show(ctx, p, &mut self.award_notes, world, &settings.combat);
        self.editor.show(ctx, p, &mut settings.maps.tactical, world);
        result
    }

    /// What the Export and Load window asked of the app, once.
    pub fn take_award_request(&mut self) -> Option<crate::ui::combat_award_notecard::Request> {
        self.award_notes.request.take()
    }
}
