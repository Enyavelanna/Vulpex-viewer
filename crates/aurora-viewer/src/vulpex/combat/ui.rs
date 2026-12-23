//! What Combat draws over the world: the kill marker, the feed, the medal
//! banner and the scoreboard. Rendering never waits for name resolution.
use super::{Settings, State};
use crate::{theme::Palette, world::World};
use aurora_i18n::tr;
use egui::{Align2, Stroke, vec2};
use std::{collections::HashMap, time::Instant};
use uuid::Uuid;
/// The kill marker around `center`, `age` seconds after the kill: it fades
/// out. False once it is gone.
pub(crate) fn kill_marker(painter: &egui::Painter, center: egui::Pos2, cfg: &Settings, age: f32) -> bool {
    let duration = cfg.marker_seconds.clamp(0.05, 2.0);
    if age >= duration {
        return false;
    }
    let [r, g, b, a] = cfg.marker_color;
    let alpha = f32::from(a) * cfg.marker_opacity.clamp(0.0, 1.0) * (1.0 - age / duration);
    let c = egui::Color32::from_rgba_unmultiplied(r, g, b, alpha as u8);
    let size = cfg.marker_size.clamp(4.0, 80.0);
    for v in [vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(-1.0, 1.0), vec2(1.0, 1.0)] {
        painter.line_segment([center + v * size * 0.25, center + v * size * 0.5], Stroke::new(2.0, c));
    }
    true
}

/// The kill feed and the medal banner over the world. True when a saved
/// setting changed (the feed dragged to a new place).
pub(crate) fn overlays(
    ctx: &egui::Context,
    p: &Palette,
    world: &World,
    state: &mut State,
    cfg: &mut Settings,
    friendly: &std::collections::BTreeSet<Uuid>,
    friendly_color: egui::Color32,
    images: &HashMap<Uuid, egui::TextureHandle>,
    pics: &HashMap<Uuid, egui::TextureHandle>,
    mouselook: bool,
) -> bool {
    let mut changed = false;
    let now = Instant::now();
    if !cfg.enabled {
        return false;
    }
    let rect = ctx.content_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("combat-confirmations"),
    ));
    if cfg.killmarker
        && let Some(at) = state.last_kill
        && kill_marker(&painter, rect.center(), cfg, now.saturating_duration_since(at).as_secs_f32())
    {
        ctx.request_repaint();
    }
    let bar = super::hp_bar::show(ctx, p, world, &cfg.hp_bar, &mut state.hp_bar, mouselook, now);
    if let Some(position) = bar.position {
        cfg.hp_bar.position = position;
        changed = true;
    }
    if bar.done {
        cfg.hp_bar.test = false;
    }
    let mut edit = super::Edit::default();
    if cfg.feed || cfg.feed_test {
        let entries = if cfg.feed_test {
            super::feed::sample()
        } else {
            state
                .feed
                .iter()
                .rev()
                .filter(|r| now.saturating_duration_since(r.at).as_secs_f32() < cfg.feed_seconds.clamp(1.0, 30.0))
                .filter(|r| super::feed::keep(cfg, &r.event, world.agent_id, friendly))
                .take(cfg.feed_entries.clamp(1, 20))
                .map(|r| super::feed::entry(r, now, world, cfg.feed_medals, friendly))
                .collect()
        };
        for e in &entries {
            for id in e.killer.is_some().then_some(e.killer_id).into_iter().chain([e.victim_id]) {
                if !id.is_nil() {
                    state.wanted_pics.insert(id);
                }
            }
        }
        edit = super::feed::show(ctx, p, cfg, &entries, friendly_color, rect, pics);
    }
    if let Some(position) = edit.position {
        cfg.feed_position = position;
        changed = true;
    }
    if edit.done {
        cfg.feed_test = false;
    }
    if let Some(view) = state.medal(cfg, now) {
        let (award, alpha, reveal) = (view.award, view.alpha, view.reveal);
        let scale = cfg.banner_scale.clamp(0.5, 2.0);
        let accent = crate::ui::combat_rewards::accent(p, award);
        egui::Area::new(egui::Id::unique("combat-medal"))
            .anchor(Align2::CENTER_TOP, vec2(0.0, cfg.banner_top - (1.0 - reveal) * 18.0 * scale))
            .order(egui::Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_opacity(alpha);
                egui::Frame::new().inner_margin(8).show(ui, |ui| {
                    ui.set_width(310.0 * scale);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(crate::ui::combat_rewards::family_label(award))
                                .size(11.0 * scale)
                                .strong()
                                .color(accent),
                        );
                        ui.add_space(2.0);
                        let texture = cfg
                            .medal_textures
                            .get(award.slot())
                            .and_then(|s| super::asset_id(s).id())
                            .and_then(|id| images.get(&id));
                        let (medal_rect, _) = ui.allocate_exact_size(egui::Vec2::splat(104.0 * scale), egui::Sense::hover());
                        if let Some(texture) = texture {
                            let side = (72.0 + 22.0 * reveal) * scale;
                            ui.painter().image(
                                texture.id(),
                                egui::Rect::from_center_size(medal_rect.center(), egui::Vec2::splat(side)),
                                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                                crate::ui::widgets::PICTURE_TINT,
                            );
                        } else {
                            crate::ui::widgets::paint_glyph(
                                ui.painter(),
                                crate::ui::combat_rewards::icon(award),
                                medal_rect.center(),
                                (48.0 + 14.0 * reveal) * scale,
                                accent,
                            );
                        }
                        let confirmed = crate::ui::combat_rewards::caps(tr!("combat-reward-confirmed"));
                        for (text, size, color) in [
                            (cfg.medal_name(award), 22.0 * scale, p.ink),
                            (confirmed.as_str(), 11.0 * scale, p.muted),
                        ] {
                            let (rect, _) = ui.allocate_exact_size(vec2(310.0 * scale, size + 4.0), egui::Sense::hover());
                            crate::ui::minimap::text_shadow(ui.painter(), rect.center(), Align2::CENTER_CENTER, text, size, color);
                        }
                        chips(ui, p, cfg, &view.chips, scale);
                    });
                });
            });
        ctx.request_repaint();
    }
    changed
}
/// The other medals the same kill earned, small, side by side under the banner.
fn chips(ui: &mut egui::Ui, p: &Palette, cfg: &Settings, awards: &[super::awards::Award], scale: f32) {
    if awards.is_empty() {
        return;
    }
    let font = egui::FontId::proportional(11.0 * scale);
    let pad = vec2(8.0, 3.0) * scale;
    let gap = 6.0 * scale;
    let galleys: Vec<_> = awards
        .iter()
        .map(|a| ui.painter().layout_no_wrap(cfg.medal_name(*a).to_owned(), font.clone(), p.ink))
        .collect();
    let total: f32 = galleys.iter().map(|g| g.size().x + pad.x * 2.0).sum::<f32>() + gap * (galleys.len() - 1) as f32;
    let height = galleys.iter().map(|g| g.size().y).fold(0.0, f32::max) + pad.y * 2.0;
    ui.add_space(4.0 * scale);
    let (row, _) = ui.allocate_exact_size(vec2(310.0 * scale, height), egui::Sense::hover());
    let radius = ui.visuals().widgets.inactive.corner_radius;
    let mut x = row.center().x - total.min(row.width()) / 2.0;
    for (award, galley) in awards.iter().zip(galleys) {
        let width = galley.size().x + pad.x * 2.0;
        let pill = egui::Rect::from_min_size(egui::pos2(x, row.top()), vec2(width, height));
        ui.painter().rect_filled(pill, radius, p.raised.gamma_multiply(0.9));
        ui.painter().rect_stroke(
            pill,
            radius,
            Stroke::new(1.0, crate::ui::combat_rewards::accent(p, *award)),
            egui::StrokeKind::Inside,
        );
        ui.painter().galley(pill.min + pad, galley, p.ink);
        x += width + gap;
    }
}
/// The scoreboard over the world while its key is held down: the two sides
/// next to each other, best killer first. Reads only what the data layer
/// keeps; names follow the kill feed's resolution (`…` until one arrives),
/// and a resident no longer on the region keeps its row.
///
/// `cursor`: the mouse is the person's and not the camera's (out of
/// mouselook, or Alt held there): a side's name is then renamed with a click
/// and the buttons answer. True when a name changed.
pub(crate) fn scoreboard(
    ctx: &egui::Context,
    p: &Palette,
    world: &World,
    state: &mut State,
    cfg: &mut Settings,
    tactical: &super::tactical::Settings,
    cursor: bool,
) -> bool {
    use crate::ui::widgets;
    let State {
        scoreboard: table,
        scoreboard_view: view,
        ..
    } = state;
    let Some(alpha) = view.alpha(Instant::now()) else {
        return false;
    };
    let sides = table.by_side(world, tactical);
    let names = cfg.scoreboard_names();
    let colors = [
        super::color(tactical.sides.friendly_color),
        super::color(tactical.sides.hostile_color),
    ];
    let screen = ctx.content_rect();
    let width = ((screen.width() - 32.0 - 24.0 - BOARD_GAP) / 2.0).clamp(0.0, BOARD_W);
    // the frame, the heads, the totals and the buttons, then the rows
    let fixed = 20.0 + HEAD_H + 2.0 * ROW_H + 8.0;
    let limit = (((screen.height() * 0.6 - fixed) / ROW_H).floor() as usize).max(1);
    let mut typed = None;
    // the demo's captures choose which of the two they show
    let cursor = if view.force { view.demo_cursor } else { cursor };
    let clickable = cursor || view.edit.is_some();
    egui::Area::new(egui::Id::unique("combat-scoreboard"))
        .anchor(Align2::CENTER_TOP, vec2(0.0, screen.height() * 0.16))
        .order(egui::Order::Foreground)
        .interactable(clickable)
        .show(ctx, |ui| {
            ui.set_opacity(alpha);
            widgets::overlay(ui, p, egui::Margin::symmetric(12, 10), |ui| {
                ui.set_width(2.0 * width + BOARD_GAP);
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.horizontal_top(|ui| {
                    for side in 0..2 {
                        if side == 1 {
                            ui.add_space(BOARD_GAP);
                        }
                        ui.vertical(|ui| {
                            ui.set_width(width);
                            if let Some(name) = side_head(ui, p, view, side, &names[side], colors[side], cursor) {
                                typed = Some((side, name));
                            }
                            side_rows(ui, p, world, &sides[side], limit);
                        });
                    }
                });
                ui.add_space(8.0);
                board_buttons(ui, p, view, table.len() > 0, cursor);
            });
        });
    ctx.request_repaint();
    let Some((side, name)) = typed else {
        return false;
    };
    let name = super::scoreboard::typed_team_name(&name, Settings::scoreboard_usual_names()[side]);
    let kept = if side == 0 {
        &mut cfg.scoreboard_friendly
    } else {
        &mut cfg.scoreboard_hostile
    };
    let changed = *kept != name;
    *kept = name;
    changed
}
/// One side's width, and the room between the two.
const BOARD_W: f32 = 330.0;
const BOARD_GAP: f32 = 24.0;
const HEAD_H: f32 = 34.0;
const ROW_H: f32 = 30.0;
const PAD: f32 = 6.0;
/// The right edges of K, D and K/D, from the right of a side.
const COLUMNS: [f32; 3] = [112.0, 66.0, PAD];

/// `text` on one line from `left`, cut with an ellipsis at `width`.
fn board_name(ui: &egui::Ui, rect: egui::Rect, width: f32, text: String, color: egui::Color32) {
    let mut job = egui::text::LayoutJob::simple_singleline(text, egui::FontId::monospace(14.0), color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    let galley = ui.painter().layout_job(job);
    let at = egui::pos2(rect.left() + PAD, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, color);
}

fn board_numbers(ui: &egui::Ui, rect: egui::Rect, texts: [&str; 3], color: egui::Color32) {
    for (text, right) in texts.into_iter().zip(COLUMNS) {
        let at = egui::pos2(rect.right() - right, rect.center().y);
        ui.painter()
            .text(at, Align2::RIGHT_CENTER, text, egui::FontId::monospace(14.0), color);
    }
}

/// A side's name over its columns; a click on the name types another. The
/// name typed, once it is done.
fn side_head(
    ui: &mut egui::Ui,
    p: &Palette,
    view: &mut super::scoreboard::View,
    side: usize,
    name: &str,
    color: egui::Color32,
    cursor: bool,
) -> Option<String> {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, HEAD_H), egui::Sense::hover());
    let name_w = width - COLUMNS[0] - 36.0;
    let mut done = None;
    if let Some(edit) = view.edit.as_mut().filter(|edit| edit.side == side) {
        let field = egui::Rect::from_min_size(rect.min + vec2(0.0, 4.0), vec2(name_w + 24.0, HEAD_H - 10.0));
        let answer = ui.place(
            field,
            egui::TextEdit::singleline(&mut edit.text)
                .id(egui::Id::unique(("combat-scoreboard-name", side)))
                .font(egui::FontId::monospace(14.0))
                .text_color(color)
                .hint_text(Settings::scoreboard_usual_names()[side])
                .char_limit(super::scoreboard::TEAM_NAME),
        );
        if std::mem::take(&mut edit.fresh) {
            answer.request_focus();
        } else if !answer.has_focus() {
            // Enter, Tab or a click elsewhere keeps the name; Escape was
            // taken before this frame (`vulpex_scoreboard_escape`)
            done = view.edit.take().map(|edit| edit.text);
        }
    } else {
        let spot = egui::Rect::from_min_size(rect.min, vec2(name_w + 24.0, HEAD_H - 2.0));
        if cursor {
            let answer = ui
                .interact(spot, egui::Id::unique(("combat-scoreboard-head", side)), egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(tr!("combat-scoreboard-rename"));
            let hovered = answer.hovered();
            if hovered {
                let radius = ui.visuals().widgets.inactive.corner_radius;
                ui.painter().rect_filled(spot, radius, p.ink.gamma_multiply(0.08));
            }
            if answer.clicked() {
                view.edit = Some(super::scoreboard::Edit {
                    side,
                    text: name.to_owned(),
                    fresh: true,
                });
            }
            let tint = if hovered { p.ink } else { p.muted };
            crate::ui::widgets::paint_glyph(ui.painter(), "pencil-filled", spot.right_center() - vec2(12.0, 0.0), 14.0, tint);
        }
        board_name(ui, rect, name_w - PAD, name.to_owned(), color);
    }
    let heads = [
        tr!("combat-scoreboard-kills"),
        tr!("combat-scoreboard-deaths"),
        tr!("combat-scoreboard-ratio"),
    ];
    board_numbers(ui, rect, heads, p.muted);
    ui.painter().hline(rect.x_range(), rect.bottom() - 1.0, Stroke::new(2.0, color));
    done
}

/// A side's residents and their total. Past `limit` the last ones are left
/// out, but never me.
fn side_rows(ui: &mut egui::Ui, p: &Palette, world: &World, rows: &[super::scoreboard::Score], limit: usize) {
    let me = world.agent_id;
    let cut = limit.min(rows.len());
    let mine = rows[cut..].iter().find(|score| score.row.id == me);
    let shown = rows[..cut - usize::from(mine.is_some())].iter().chain(mine);
    let line = |ui: &mut egui::Ui| ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), egui::Sense::hover()).0;
    let ratio = |ratio: Option<f64>| ratio.map_or_else(|| "–".to_owned(), |r| format!("{r:.1}"));
    for score in shown {
        let rect = line(ui);
        let mut name = world.social.display_name_of(&score.row.id);
        if score.row.id == me {
            ui.painter()
                .rect_filled(rect, ui.visuals().window_corner_radius, p.violet.gamma_multiply(0.22));
            name = tr!("combat-scoreboard-you").to_owned();
        }
        board_name(ui, rect, rect.width() - COLUMNS[0] - 36.0, name, p.ink);
        let (kills, deaths) = (score.kills.to_string(), score.row.deaths.to_string());
        board_numbers(ui, rect, ["", &deaths, &ratio(score.ratio())], p.ink);
        // a score below zero is a team killer's
        board_numbers(ui, rect, [&kills, "", ""], if score.kills < 0 { p.warn } else { p.ink });
    }
    let rect = line(ui);
    ui.painter()
        .hline(rect.x_range(), rect.top(), Stroke::new(1.0, p.muted.gamma_multiply(0.4)));
    let total = tr!("combat-scoreboard-total");
    let label = if cut < rows.len() {
        format!("{total}  {cut}/{}", rows.len())
    } else {
        total.to_owned()
    };
    board_name(ui, rect, rect.width() - COLUMNS[0] - 36.0, label, p.muted);
    let kills: i64 = rows.iter().map(|score| score.kills).sum();
    let deaths: u64 = rows.iter().map(|score| u64::from(score.row.deaths)).sum();
    board_numbers(ui, rect, [&kills.to_string(), &deaths.to_string(), ""], p.muted);
}

/// The table's buttons, or how to reach them while the camera has the mouse.
fn board_buttons(ui: &mut egui::Ui, p: &Palette, view: &mut super::scoreboard::View, any: bool, cursor: bool) {
    use super::scoreboard_export::{Format, Request};
    use crate::ui::widgets::{ActionKind, action_button_if};
    let size = vec2(0.0, ROW_H - 4.0);
    let muted = |text: &str| egui::RichText::new(text.to_owned()).size(12.0).color(p.muted);
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), ROW_H),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_height(ROW_H);
            ui.spacing_mut().item_spacing.x = 6.0;
            if view.edit.is_some() {
                ui.label(muted(tr!("combat-scoreboard-rename-keys")));
            } else if cursor && view.sure {
                ui.label(egui::RichText::new(tr!("combat-scoreboard-reset-title")).color(p.ink));
                if action_button_if(ui, p, "eraser", tr!("combat-scoreboard-reset"), ActionKind::Danger, size, any).clicked() {
                    view.request = Some(Request::Reset);
                    view.sure = false;
                }
                if action_button_if(ui, p, "x", tr!("common-cancel"), ActionKind::Flat, size, true).clicked() {
                    view.sure = false;
                }
            } else if cursor {
                for (format, icon, label) in [
                    (Format::Png, "photo-filled", tr!("combat-scoreboard-save-png")),
                    (Format::Csv, "file-export", tr!("combat-scoreboard-save-csv")),
                ] {
                    if action_button_if(ui, p, icon, label, ActionKind::Flat, size, any).clicked() {
                        view.request = Some(Request::Save(format));
                    }
                }
                let reset = tr!("combat-scoreboard-reset");
                if action_button_if(ui, p, "eraser", reset, ActionKind::FlatDanger, size, any).clicked() {
                    view.sure = true;
                }
            }
        },
    );
}
