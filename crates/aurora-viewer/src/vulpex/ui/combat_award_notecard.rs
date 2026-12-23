//! Awards <-> notecard: the Awards tab's Export and Load buttons and the
//! window they open, the same one Aurora's other notecard exports use (a
//! name to save under, or a list of the notecards of the inventory).
use crate::combat::{Settings, award_notecard};
use crate::theme::Palette;
use crate::ui::widgets;
use crate::world::{World, inventory::actions};
use aurora_i18n::tr;
use egui::RichText;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Export,
    Load,
}

/// What the window asks the app for: it alone can reach the inventory.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Request {
    /// Save `text` as a new notecard called `name`.
    Export { name: String, text: String },
    /// Read the notecard `0` and apply it.
    Load(Uuid),
}

#[derive(Default)]
pub(crate) struct State {
    pub open: Option<Mode>,
    name: String,
    filter: String,
    selected: Option<Uuid>,
    pub pending_save: Option<Uuid>,
    pub pending_load: Option<Uuid>,
    /// What the last trip said, under the buttons.
    pub message: String,
    pub request: Option<Request>,
}

impl State {
    pub fn open(&mut self, mode: Mode) {
        self.open = Some(mode);
        if mode == Mode::Export && self.name.is_empty() {
            self.name = tr!("combat-award-notecard-default-name").into();
        }
    }

    pub fn busy(&self) -> bool {
        self.pending_save.is_some() || self.pending_load.is_some()
    }

    /// The notecard saved (or not): true when the answer was for it.
    pub fn saved(&mut self, request: Uuid, result: &Result<aurora_net::inventory::InvItem, String>) -> bool {
        if self.pending_save != Some(request) {
            return false;
        }
        self.pending_save = None;
        self.message = match result {
            Ok(_) => tr!("combat-award-notecard-saved").into(),
            Err(reason) => reason.clone(),
        };
        true
    }

    /// The notecard downloaded: its medals go into `cfg`. True when the
    /// answer was for it, and the settings may have changed.
    pub fn loaded(&mut self, cfg: &mut Settings, item: Uuid, result: &Result<Vec<u8>, String>) -> bool {
        if self.pending_load != Some(item) {
            return false;
        }
        self.pending_load = None;
        let medals = result
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|data| aurora_net::inventory::notecard::Notecard::decode(data))
            .and_then(|note| award_notecard::read(&note.text));
        self.message = match medals {
            Ok(medals) => {
                award_notecard::apply(cfg, &medals);
                tr!("combat-award-notecard-loaded", count = medals.len())
            }
            Err(reason) => reason,
        };
        true
    }
}

/// A notecard the person may read: a copy of it, outside the trash.
pub(crate) fn usable(world: &World, id: Uuid) -> bool {
    world.inventory.items.get(&id).is_some_and(|item| {
        item.asset_type == 7 && actions::held(&world.inventory, item) & actions::COPY != 0 && !world.inventory.in_folder_type(id, 14)
    })
}

/// The Export and Load window, when one is asked for.
pub(crate) fn show(ctx: &egui::Context, p: &Palette, state: &mut State, world: &World, cfg: &Settings) {
    let Some(mode) = state.open else { return };
    let saving = mode == Mode::Export;
    let mut close = false;
    let modal = widgets::Modal::new(egui::Id::unique("combat-award-notecard")).show(ctx, |ui| {
        ui.set_width(330.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(if saving {
                    tr!("combat-award-notecard-export-title")
                } else {
                    tr!("combat-award-notecard-load-title")
                })
                .strong()
                .size(15.0),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                close |= widgets::icon_button(ui, p, "x", tr!("common-close"), true);
            });
        });
        ui.add_space(4.0);
        if saving {
            ui.label(
                RichText::new(tr!("combat-award-notecard-export-help"))
                    .size(crate::ui::combat_cards::HELP_SIZE)
                    .color(p.muted),
            );
            ui.add_space(4.0);
            ui.label(RichText::new(tr!("common-name-2")).strong());
            ui.add(
                egui::TextEdit::singleline(&mut state.name)
                    .desired_width(ui.available_width())
                    .char_limit(63),
            );
        } else {
            ui.label(
                RichText::new(tr!("combat-award-notecard-load-help"))
                    .size(crate::ui::combat_cards::HELP_SIZE)
                    .color(p.muted),
            );
            ui.add_space(4.0);
            let width = ui.available_width();
            widgets::search_text_edit(ui, p, &mut state.filter, |edit| {
                edit.desired_width(width).hint_text(tr!("build-layout-filter-notecards"))
            });
            let filter = state.filter.to_lowercase();
            let mut items: Vec<_> = world
                .inventory
                .items
                .values()
                .filter(|item| usable(world, item.id) && item.name.to_lowercase().contains(&filter))
                .map(|item| (item.id, item.name.clone()))
                .collect();
            items.sort_by(|a, b| crate::natural_order::cmp(&a.1, &b.1).then(a.0.cmp(&b.0)));
            crate::ui::scroll_area::ScrollArea::vertical()
                .id_salt("combat-award-notecard-list")
                .max_height(260.0)
                .show(ui, |ui| {
                    if items.is_empty() {
                        ui.label(
                            RichText::new(tr!("build-layout-no-notecards"))
                                .size(crate::ui::combat_cards::HELP_SIZE)
                                .color(p.muted),
                        );
                    }
                    for (id, name) in items {
                        if widgets::search_list_item(ui, state.selected == Some(id), name).clicked() {
                            state.selected = Some(id);
                        }
                    }
                });
        }
        if !state.message.is_empty() {
            ui.label(
                RichText::new(&state.message)
                    .size(crate::ui::combat_cards::HELP_SIZE)
                    .color(p.muted),
            );
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            close |= ui.button(tr!("common-cancel")).clicked();
            let enabled = !state.busy()
                && world.inventory.can_preview(7)
                && if saving {
                    !state.name.trim().is_empty()
                } else {
                    state.selected.is_some_and(|id| usable(world, id))
                };
            let label = if saving {
                tr!("combat-award-notecard-export")
            } else {
                tr!("combat-award-notecard-load")
            };
            if widgets::default_button(ui.add_enabled(enabled, egui::Button::new(label))).clicked() {
                if saving {
                    match award_notecard::write(cfg) {
                        Ok(text) => {
                            state.request = Some(Request::Export {
                                name: state.name.trim().into(),
                                text,
                            });
                            close = true;
                        }
                        Err(reason) => state.message = reason,
                    }
                } else if let Some(id) = state.selected {
                    state.request = Some(Request::Load(id));
                    close = true;
                }
            }
        });
    });
    if close || modal.should_close() {
        state.open = None;
    }
}
