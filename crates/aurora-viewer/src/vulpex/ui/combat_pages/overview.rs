//! The Overview page: the way to the guide, the switches and their count.
use super::*;
use crate::{
    combat::scoreboard_export::{Format, Panel, Request},
    ui::{combat_cards::confirm, combat_window::GUIDE, widgets},
};

/// The switches the overview draws, in its order: its count says how many
/// of these are on, so it never disagrees with what is under it.
pub(super) fn overview_switches(c: &crate::combat::Settings, t: &Tactical) -> [bool; 12] {
    [
        c.journal,
        c.feed,
        c.killmarker,
        c.rez_backlog,
        c.kill_sound,
        c.hp_bar.enabled,
        c.voices,
        c.medals,
        c.scoreboard,
        t.tools_enabled,
        t.enabled,
        t.pings_enabled,
    ]
}

pub(super) fn overview(
    ui: &mut egui::Ui,
    p: &Palette,
    s: &mut Settings,
    board: &mut Panel,
    d: &Settings,
    goto: &mut Option<usize>,
) -> bool {
    let mut changed = false;
    let c = &s.combat;
    let t = &s.maps.tactical;
    let switches = overview_switches(c, t);
    let (on, total) = (switches.iter().filter(|v| **v).count(), switches.len());
    Card::new("swords", tr!("combat-preferences-title"))
        .badge(tr!("combat-overview-count", count = on, total = total))
        .help(tr!("combat-preferences-about"))
        .show(ui, p, |ui| {
            let (label, flat) = (tr!("combat-guide-open"), widgets::ActionKind::Flat);
            if widgets::action_button(ui, p, "bulb-filled", label, flat, egui::vec2(0.0, 28.0)).clicked() {
                *goto = Some(GUIDE);
            }
        });
    gap(ui);
    columns(
        ui,
        &mut (s, &mut changed, board),
        // what a fight shows
        |ui, (s, changed, board)| {
            Card::new("bolt-filled", tr!("combat-page-feedback")).show(ui, p, |ui| {
                **changed |= switch_row(ui, p, &mut s.combat.journal, tr!("combat-journal"), "");
                **changed |= switch_row(ui, p, &mut s.combat.feed, tr!("combat-feed"), "");
                **changed |= switch_row(ui, p, &mut s.combat.killmarker, tr!("combat-killmarker"), "");
                **changed |= switch_row(
                    ui,
                    p,
                    &mut s.combat.rez_backlog,
                    tr!("combat-rez-queue-warning"),
                    tr!("combat-rez-queue-warning-help"),
                );
                **changed |= switch_row(ui, p, &mut s.combat.kill_sound, tr!("combat-kill-sound"), "");
                **changed |= switch_row(ui, p, &mut s.combat.hp_bar.enabled, tr!("combat-hp"), "");
            });
            gap(ui);
            // the session scoreboard: its switch and the key that shows it
            let modified = s.combat.scoreboard != d.combat.scoreboard || s.combat.scoreboard_bind != d.combat.scoreboard_bind;
            if Card::new("list-details-filled", tr!("combat-scoreboard"))
                .help(tr!("combat-scoreboard-help"))
                .modified(modified)
                .show(ui, p, |ui| {
                    let (c, t) = (&mut s.combat, &mut s.maps.tactical);
                    **changed |= switch_row(ui, p, &mut c.scoreboard, tr!("combat-scoreboard-switch"), "");
                    let on = c.scoreboard;
                    **changed |= under(ui, on, |ui| {
                        field_row(ui, tr!("combat-scoreboard-key"), "", |ui| {
                            let label = if c.capture_scoreboard {
                                tr!("ping-key-press").to_owned()
                            } else {
                                c.scoreboard_input().label()
                            };
                            if ui.button(label).clicked() {
                                c.capture_scoreboard = true;
                                t.session.capture_key = false;
                            }
                            false
                        })
                    });
                    scoreboard_actions(ui, p, board);
                })
            {
                before_combat(&mut s.maps.tactical, &s.combat, tr!("combat-scoreboard"));
                s.combat.scoreboard = d.combat.scoreboard;
                s.combat.scoreboard_bind = d.combat.scoreboard_bind.clone();
                s.combat.capture_scoreboard = false;
                **changed = true;
            }
            gap(ui);
            Card::new("star-filled", tr!("combat-page-rewards")).show(ui, p, |ui| {
                **changed |= switch_row(ui, p, &mut s.combat.voices, tr!("combat-voices"), "");
                **changed |= switch_row(ui, p, &mut s.combat.medals, tr!("combat-medals"), "");
            });
        },
        // the mini-map, then how the avatar and the camera handle
        |ui, (s, changed, _)| {
            let off = tools_off(s);
            Card::new("map", tr!("combat-overview-tactical")).show(ui, p, |ui| {
                **changed |= switch_row(
                    ui,
                    p,
                    &mut s.maps.tactical.tools_enabled,
                    tr!("tactical-tools"),
                    tr!("tactical-tools-note"),
                );
                ui.add_enabled_ui(!off, |ui| {
                    **changed |= switch_row(ui, p, &mut s.maps.tactical.enabled, tr!("tactical-markers"), "");
                    **changed |= switch_row(ui, p, &mut s.maps.tactical.pings_enabled, tr!("tactical-pings"), "");
                });
            });
            gap(ui);
            let c = &mut s.combat;
            if Card::new("tag-filled", tr!("combat-name-tags"))
                .help(tr!("combat-name-tags-help"))
                .modified(c.mouselook_tags != d.combat.mouselook_tags || c.side_tags != d.combat.side_tags)
                .show(ui, p, |ui| {
                    **changed |= switch_row(ui, p, &mut c.mouselook_tags, tr!("combat-mouselook-tags"), "");
                    **changed |= switch_row(ui, p, &mut c.side_tags, tr!("combat-side-tags"), "");
                })
            {
                before_combat(&mut s.maps.tactical, c, tr!("combat-name-tags"));
                c.mouselook_tags = d.combat.mouselook_tags;
                c.side_tags = d.combat.side_tags;
                **changed = true;
            }
            gap(ui);
            let c = &mut s.combat;
            if Card::new("walk", tr!("combat-shift-walk"))
                .help(tr!("combat-shift-walk-help"))
                .modified(c.shift_walk != d.combat.shift_walk)
                .show(ui, p, |ui| {
                    **changed |= switch_row(ui, p, &mut c.shift_walk, tr!("combat-shift-walk"), "");
                })
            {
                before_combat(&mut s.maps.tactical, c, tr!("combat-shift-walk"));
                c.shift_walk = d.combat.shift_walk;
                **changed = true;
            }
            gap(ui);
            // how mouselook handles while zoomed: with the main switches, not
            // among the feedback of a kill
            let c = &mut s.combat;
            if Card::new("crosshair", tr!("combat-zoom-sensitivity"))
                .help(tr!("combat-zoom-sensitivity-help"))
                .modified(c.zoom_sensitivity != d.combat.zoom_sensitivity)
                .show(ui, p, |ui| {
                    **changed |= percent_row(ui, tr!("combat-zoom-sensitivity-slider"), "", &mut c.zoom_sensitivity, 0.0..=1.0);
                })
            {
                before_combat(&mut s.maps.tactical, c, tr!("combat-zoom-sensitivity"));
                c.zoom_sensitivity = d.combat.zoom_sensitivity;
                **changed = true;
            }
            gap(ui);
            // the Alt-camera drags, for those who orbit around a fight: their
            // own speed, not the aiming mouse's sensitivity (the low
            // Mouse › Sensitivity of combat had slowed the Alt-camera
            // since 0.1.6)
            let c = &mut s.combat;
            if Card::new("camera-filled", tr!("combat-alt-cam-sensitivity"))
                .help(tr!("combat-alt-cam-sensitivity-help"))
                .modified(c.alt_cam_sensitivity != d.combat.alt_cam_sensitivity)
                .show(ui, p, |ui| {
                    **changed |= slider_row(
                        ui,
                        tr!("combat-alt-cam-sensitivity-slider"),
                        "",
                        &mut c.alt_cam_sensitivity,
                        0.1..=5.0,
                        "×",
                    );
                })
            {
                before_combat(&mut s.maps.tactical, c, tr!("combat-alt-cam-sensitivity"));
                c.alt_cam_sensitivity = d.combat.alt_cam_sensitivity;
                **changed = true;
            }
        },
    );
    changed
}

/// The scoreboard's saves and its reset: they need a table with someone in it.
fn scoreboard_actions(ui: &mut egui::Ui, p: &Palette, board: &mut Panel) {
    ui.add_space(6.0);
    muted(ui, p, &tr!("combat-scoreboard-count", count = board.rows));
    ui.add_space(4.0);
    let any = board.rows > 0;
    let save = any && !board.busy();
    ui.horizontal_wrapped(|ui| {
        let size = egui::vec2(0.0, 28.0);
        let flat = widgets::ActionKind::Flat;
        for (format, icon, label) in [
            (Format::Png, "photo-filled", tr!("combat-scoreboard-save-png")),
            (Format::Csv, "file-export", tr!("combat-scoreboard-save-csv")),
        ] {
            if widgets::action_button_if(ui, p, icon, label, flat, size, save).clicked() {
                board.request = Some(Request::Save(format));
            }
        }
        let danger = widgets::ActionKind::FlatDanger;
        if widgets::action_button_if(ui, p, "eraser", tr!("combat-scoreboard-reset"), danger, size, any).clicked() {
            board.confirm = true;
        }
    });
    if let Some((text, ok)) = &board.note {
        ui.add_space(4.0);
        ui.add(egui::Label::new(egui::RichText::new(text).color(if *ok { p.success } else { p.warn })).wrap());
    }
    if board.reveal {
        ui.scroll_to_cursor(Some(egui::Align::Max));
    }
    if board.confirm {
        let (title, body) = (tr!("combat-scoreboard-reset-title"), tr!("combat-scoreboard-reset-body"));
        if let Some(yes) = confirm(
            ui.ctx(),
            p,
            "scoreboard-reset",
            title,
            body,
            "eraser",
            tr!("combat-scoreboard-reset"),
        ) {
            board.confirm = false;
            if yes {
                board.request = Some(Request::Reset);
            }
        }
    }
}
