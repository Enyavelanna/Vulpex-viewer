//! The History page: the past sessions of the combat logs, and one of them
//! in detail. It works with Combat mode off: it only reads files.
use super::*;
use crate::combat::history::{History, Session, Totals};
use crate::{ui::widgets, world::World};
use egui::{RichText, vec2};
use uuid::Uuid;

/// Residents and weapons listed for a session.
const RESIDENTS: usize = 40;
const WEAPONS: usize = 6;

/// True when a setting changed. `names` gets the residents to name.
pub(crate) fn show(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, h: &mut History, world: &World, names: &mut Vec<Uuid>) -> bool {
    let folder = world.chat_log.dir().map(|dir| dir.join("combat"));
    if let Some(folder) = &folder {
        h.update(ui.ctx(), folder, world.agent_id);
    }
    let mut changed = false;
    Card::new("history", tr!("combat-history-title"))
        .help(tr!("combat-history-help"))
        .show(ui, p, |ui| {
            changed |= switch_row(ui, p, &mut s.combat.journal, tr!("combat-journal"), "");
            ui.horizontal_wrapped(|ui| {
                let size = vec2(0.0, 28.0);
                let flat = widgets::ActionKind::Flat;
                let open = tr!("combat-history-folder");
                if widgets::action_button_if(ui, p, "folder-open-filled", open, flat, size, folder.is_some()).clicked()
                    && let Some(folder) = &folder
                    && let Err(e) = std::fs::create_dir_all(folder).and_then(|()| crate::open_path::open(folder))
                {
                    log::warn!("combat history: {} not opened: {e}", folder.display());
                    h.failed = true;
                }
                let ready = folder.is_some() && !h.loading();
                if widgets::action_button_if(ui, p, "refresh", tr!("combat-history-refresh"), flat, size, ready).clicked() {
                    h.forget();
                }
            });
            if h.failed {
                ui.add(egui::Label::new(RichText::new(tr!("combat-history-failed")).color(p.warn)).wrap());
            }
        });
    gap(ui);
    if h.sessions.is_empty() {
        let text = if h.loading() {
            tr!("combat-history-loading")
        } else if s.combat.journal {
            tr!("combat-history-empty")
        } else {
            tr!("combat-history-empty-off")
        };
        widgets::surface(ui, p, |ui| {
            ui.set_width(ui.available_width());
            muted(ui, p, text);
        });
        return changed;
    }
    columns(
        ui,
        &mut (h, names),
        |ui, (h, _)| list(ui, p, h),
        |ui, (h, names)| {
            if let Some(session) = h.shown() {
                details(ui, p, session, world, names);
            }
        },
    );
    changed
}

/// The sessions, the latest first.
fn list(ui: &mut egui::Ui, p: &Palette, h: &mut History) {
    let mut pick = None;
    Card::new("list-details-filled", tr!("combat-history-sessions"))
        .badge(h.sessions.len().to_string())
        .show(ui, p, |ui| {
            let shown = h.shown().map(|s| s.path.clone());
            for session in &h.sessions {
                let label = tr!(
                    "combat-history-row",
                    date = started(session),
                    kills = session.mine.kills.to_string(),
                    deaths = session.mine.deaths.to_string()
                );
                let on = shown.as_ref() == Some(&session.path);
                if widgets::pill_tab(ui, p, "swords", &label, None, false, on, true).clicked() {
                    pick = Some(session.path.clone());
                }
            }
        });
    if pick.is_some() {
        h.selected = pick;
    }
}

/// When a session started, to the minute.
fn started(session: &Session) -> String {
    session.first.get(..16).unwrap_or(&session.first).to_owned()
}

fn ratio(totals: Totals) -> String {
    totals.ratio().map_or_else(|| "—".to_owned(), |r| format!("{r:.2}"))
}

fn details(ui: &mut egui::Ui, p: &Palette, session: &Session, world: &World, names: &mut Vec<Uuid>) {
    Card::new("award-filled", &started(session)).show(ui, p, |ui| {
        let mine = session.mine;
        let minutes = session.minutes().unwrap_or_default();
        for (label, value) in [
            (tr!("combat-history-kills"), mine.kills.to_string()),
            (tr!("combat-history-deaths"), mine.deaths.to_string()),
            (tr!("combat-history-ratio"), ratio(mine)),
            (tr!("combat-history-length"), tr!("combat-history-minutes", count = minutes)),
        ] {
            fact(ui, p, label, &value);
        }
        if !session.medals.is_empty() {
            section(ui, p, tr!("combat-history-medals"));
            for (award, count) in &session.medals {
                fact(ui, p, award.label(), &count.to_string());
            }
        }
        if !session.weapons.is_empty() {
            section(ui, p, tr!("combat-history-weapons"));
            for (weapon, count) in session.weapons.iter().take(WEAPONS) {
                fact(ui, p, weapon, &count.to_string());
            }
        }
        if !session.others.is_empty() {
            section(ui, p, tr!("combat-history-residents"));
            for (id, totals) in session.others.iter().take(RESIDENTS) {
                names.push(*id);
                let value = tr!(
                    "combat-history-score",
                    kills = totals.kills.to_string(),
                    deaths = totals.deaths.to_string()
                );
                fact(ui, p, &world.social.display_name_of(id), &value);
            }
            let more = session.others.len().saturating_sub(RESIDENTS);
            if more > 0 {
                muted(ui, p, &tr!("combat-history-more", count = more));
            }
        }
        ui.add_space(6.0);
        muted(ui, p, tr!("combat-history-note"));
        if session.unread > 0 {
            muted(ui, p, &tr!("combat-history-unread", count = session.unread));
        }
    });
}

/// A name on the left, cut when it is long, and its value on the right.
fn fact(ui: &mut egui::Ui, p: &Palette, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(value).strong().color(p.ink));
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(RichText::new(label).color(p.ink)).truncate());
            });
        });
    });
}
