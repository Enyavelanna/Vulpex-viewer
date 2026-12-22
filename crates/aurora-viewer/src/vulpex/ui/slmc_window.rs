//! The SLMC activity window: the SLMC regions the relay hands out
//! (`vulpex/slmc.rs`), the busiest first, each on a card in the board's
//! colours with its traffic; the regions nobody is on fold away under them.
//! A click on a card (or its Teleport button) teleports to the region's
//! landing point, as a click on the board does (its llMapDestination), after
//! the usual teleport confirmation.

use crate::settings::Settings;
use crate::theme::Palette;
use crate::ui::sheet;
use crate::ui::widgets::{self, ActionKind, Floater};
use crate::vulpex::slmc::{self, Row, Shade};
use crate::world::World;
use aurora_i18n::tr;
use egui::{Color32, Pos2, Rect, RichText, Sense, Vec2};
use std::time::{Duration, Instant};

pub const WINDOW: &str = "slmc_activity";

/// The lines are rebuilt this often while the window is open, as the Region
/// Tracker's are; the map is asked at most once a minute a region.
const REDRAW: Duration = Duration::from_secs(5);
/// An active region's card, and a quiet one's (no traffic bar).
const CARD_H: f32 = 60.0;
const QUIET_H: f32 = 46.0;
/// The board colour's stripe at the card's left edge.
const STRIPE: f32 = 4.0;
const PAD: f32 = 12.0;

/// Where the list comes from, for the window's notes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Source {
    /// A relay is set (or the demo's list is used).
    pub configured: bool,
    /// The last request to the relay failed.
    pub failed: bool,
}

#[derive(Default)]
pub struct SlmcWindow {
    rows: Vec<Row>,
    /// None while closed, so that opening asks at once.
    refreshed: Option<Instant>,
}

/// The board's colours, made readable on the window's dark glass: its dark
/// shades are the light ones dimmed.
fn color(shade: Shade, p: &Palette) -> Color32 {
    // theme-guard: content — the SLMC board's neutral blue
    let blue = Color32::from_rgb(117, 184, 255);
    // theme-guard: content — the SLMC board's continent orange
    let orange = Color32::from_rgb(255, 128, 0);
    match shade {
        Shade::Normal => p.ink,
        Shade::Empty => p.muted,
        Shade::Safe => p.success,
        Shade::Restricted => p.danger,
        Shade::Neutral => blue,
        Shade::NeutralEmpty => blue.gamma_multiply(0.55),
        Shade::Continent => orange,
        Shade::ContinentEmpty => orange.gamma_multiply(0.55),
    }
}

fn status_text(row: &Row) -> &'static str {
    match row.shade() {
        Shade::Safe => tr!("slmc-status-safe"),
        Shade::Restricted => tr!("slmc-status-restricted"),
        Shade::Neutral | Shade::NeutralEmpty => tr!("slmc-status-neutral"),
        Shade::Continent | Shade::ContinentEmpty => tr!("slmc-status-continent"),
        Shade::Normal | Shade::Empty => tr!("slmc-status-normal"),
    }
}

/// The tag chip of a region that is not a plain combat region.
fn tag(row: &Row) -> Option<&'static str> {
    match row.shade() {
        Shade::Safe => Some(tr!("slmc-tag-safe")),
        Shade::Restricted => Some(tr!("slmc-tag-restricted")),
        Shade::Neutral | Shade::NeutralEmpty => Some(tr!("slmc-tag-neutral")),
        Shade::Continent | Shade::ContinentEmpty => Some(tr!("slmc-tag-continent")),
        Shade::Normal | Shade::Empty => None,
    }
}

/// "2 min ago", from the relay's last list.
fn age(updated: i64, now: i64) -> String {
    let minutes = (now - updated).max(0) / 60;
    if minutes < 1 {
        tr!("slmc-age-now").to_owned()
    } else if minutes < 120 {
        tr!("slmc-age-minutes", minutes = minutes)
    } else {
        tr!("slmc-age-hours", hours = minutes / 60)
    }
}

/// The note shown instead of the cards when there is no list.
fn empty_note(source: Source) -> &'static str {
    if !source.configured {
        tr!("slmc-relay-missing")
    } else if source.failed {
        tr!("slmc-relay-failed")
    } else {
        tr!("slmc-waiting")
    }
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// A region with people on it; the others go under "Quiet regions", the
/// ones whose count is not known yet at their end.
fn active(row: &Row) -> bool {
    !row.down && row.count.is_some_and(|n| n > 0)
}

/// The header's numbers: the people on every SLMC region, and the regions
/// with someone on them.
fn totals(rows: &[Row]) -> (u32, usize) {
    let active: Vec<_> = rows.iter().filter(|r| active(r)).collect();
    (active.iter().filter_map(|r| r.count).sum(), active.len())
}

/// The traffic bar's share of the card: the count against the busiest.
fn share(count: Option<u32>, busiest: u32) -> f32 {
    match count {
        Some(n) if busiest > 0 => (n as f32 / busiest as f32).clamp(0.0, 1.0),
        _ => 0.0,
    }
}

/// A chip of the header: an icon or a status dot, then its text.
fn chip(ui: &mut egui::Ui, p: &Palette, icon: Option<&str>, dot: Option<Color32>, label: &str) -> egui::Response {
    egui::Frame::new()
        .fill(p.bar)
        .corner_radius(ui.visuals().window_corner_radius)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                if let Some(c) = dot {
                    widgets::status_dot(ui, c);
                }
                if let Some(icon) = icon {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                    sheet::icon_at(ui, icon, rect.center(), 13.0, p.muted);
                }
                ui.label(sheet::semibold(ui, label, 12.0, p.ink));
            });
        })
        .response
}

/// A small tag painted on a card, right-aligned at `right`; returns its left.
fn paint_tag(ui: &egui::Ui, text: &str, tone: Color32, right: f32, center_y: f32) -> f32 {
    let galley = ui.painter().layout_job(sheet::semibold(ui, text, 11.0, tone));
    let size = Vec2::new(galley.size().x + 12.0, galley.size().y + 4.0);
    let rect = Rect::from_center_size(Pos2::new(right - size.x / 2.0, center_y), size);
    ui.painter()
        .rect_filled(rect, ui.visuals().widgets.inactive.corner_radius, tone.gamma_multiply(0.16));
    let pos = widgets::row_text_origin(ui.painter(), &galley, rect.left() + 6.0, rect.center().y);
    ui.painter().galley(pos, galley, tone);
    rect.left()
}

/// One region's card; true when it was clicked (card or button).
fn card(ui: &mut egui::Ui, p: &Palette, row: &Row, busiest: u32, top: bool, quiet: bool) -> bool {
    let h = if quiet { QUIET_H } else { CARD_H };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());
    let hovered = ui.rect_contains_pointer(rect);
    let radius = ui.visuals().window_corner_radius;
    let face = if hovered { p.raised.lerp_to_gamma(p.ink, 0.07) } else { p.raised };
    ui.painter().rect_filled(rect, radius, face);
    let board = color(row.shade(), p);
    // the stripe is the card's own rounded face, cut to its left edge
    let stripe = Rect::from_min_max(rect.min, Pos2::new(rect.left() + STRIPE, rect.bottom()));
    ui.painter().with_clip_rect(stripe).rect_filled(rect, radius, board);
    if top {
        ui.painter().rect_stroke(
            rect,
            radius,
            egui::Stroke::new(1.0, p.violet.gamma_multiply(0.7)),
            egui::StrokeKind::Inside,
        );
    }

    let left = rect.left() + STRIPE + PAD;
    let line1 = rect.top() + if quiet { 15.0 } else { 17.0 };
    let line2 = line1 + 18.0;

    // the count, large, with its label under it
    let count = row.count.map_or_else(|| "…".to_owned(), |n| n.to_string());
    let count_color = if quiet { p.muted } else { p.ink };
    let galley = ui.painter().layout_job(sheet::semibold(ui, &count, 20.0, count_color));
    let mut right = rect.right() - PAD;
    let count_left = right - galley.size().x;
    let pos = widgets::row_text_origin(ui.painter(), &galley, count_left, line1 + 2.0);
    ui.painter().galley(pos, galley, count_color);
    let unit = ui.painter().layout_no_wrap(
        tr!("slmc-players", count = row.count.unwrap_or(0)),
        egui::FontId::proportional(11.0),
        p.muted,
    );
    let unit_left = right - unit.size().x;
    let pos = widgets::row_text_origin(ui.painter(), &unit, unit_left, line2 + 2.0);
    ui.painter().galley(pos, unit, p.muted);
    right = count_left.min(unit_left) - 10.0;

    if top {
        sheet::icon_at(ui, "flame-filled", Pos2::new(right - 8.0, line1 + 2.0), 16.0, p.violet);
        right -= 22.0;
    }

    // the Teleport button under the pointer, the tag otherwise
    let mut clicked = false;
    if hovered {
        let size = Vec2::new(0.0, 26.0);
        let slot = Rect::from_min_max(Pos2::new(left, rect.center().y - 13.0), Pos2::new(right, rect.center().y + 13.0));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(slot)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        if widgets::action_button(&mut child, p, "world-filled", tr!("common-teleport"), ActionKind::Primary, size).clicked() {
            clicked = true;
        }
        right = child.min_rect().left() - 8.0;
    } else if let Some(text) = tag(row) {
        right = paint_tag(ui, text, board, right, line1) - 8.0;
    }

    // the army, bold, and its region under it
    let width = (right - left).max(0.0);
    let army_color = if quiet { p.muted } else { p.ink };
    let galley = widgets::elided_galley(
        ui,
        RichText::new(&row.region.army)
            .font(egui::FontId::new(13.5, crate::ui::fonts::semibold(ui.ctx())))
            .color(army_color),
        width,
    );
    let pos = widgets::row_text_origin(ui.painter(), &galley, left, line1);
    ui.painter().galley(pos, galley, army_color);
    let region_width = (count_left.min(unit_left) - 10.0 - left).max(0.0);
    let region_width = if hovered { width.min(region_width) } else { region_width };
    widgets::paint_elided(
        ui,
        &row.region.region,
        Pos2::new(left, line2),
        region_width,
        egui::FontId::proportional(12.0),
        p.muted,
    );

    // the traffic bar: the count against the busiest region's
    if !quiet {
        let track = Rect::from_min_max(
            Pos2::new(left, rect.bottom() - 10.0),
            Pos2::new(rect.right() - PAD, rect.bottom() - 7.0),
        );
        let bar_radius = ui.visuals().widgets.inactive.corner_radius;
        ui.painter().rect_filled(track, bar_radius, p.field);
        let fill = share(row.count, busiest);
        if fill > 0.0 {
            let mut bar = track;
            bar.set_width((track.width() * fill).max(track.height()));
            ui.painter().rect_filled(bar, bar_radius, board);
        }
    }

    let mut tip = format!("{} · {}", row.region.region, status_text(row));
    if top {
        tip.push('\n');
        tip.push_str(tr!("slmc-busiest"));
    }
    if !row.live && row.count.is_some() {
        tip.push('\n');
        tip.push_str(tr!("slmc-board-count"));
    }
    tip.push('\n');
    tip.push_str(tr!("slmc-click-teleport"));
    response.on_hover_text(tip).clicked() || clicked
}

impl SlmcWindow {
    fn rebuild(&mut self, world: &mut World, settings: &Settings) {
        let regions = settings.slmc.current();
        slmc::refresh(world, &regions);
        self.rows = slmc::rows(world, &regions);
        self.refreshed = Some(Instant::now());
    }

    /// A new list arrived: the cards are rebuilt at the next frame.
    pub fn invalidate(&mut self) {
        self.refreshed = None;
    }

    pub fn show(&mut self, ctx: &egui::Context, p: &Palette, settings: &Settings, world: &mut World, open: &mut bool, source: Source) {
        if !*open {
            self.refreshed = None;
            return;
        }
        if self.refreshed.is_none_or(|t| t.elapsed() >= REDRAW) {
            self.rebuild(world, settings);
        }
        let screen = ctx.content_rect();
        let pos = Pos2::new((screen.width() - 440.0).max(0.0) * 0.5, 100.0);
        let mut floater = Floater::new(WINDOW, tr!("slmc-title"), pos, Vec2::new(440.0, 560.0));
        floater.min_size = Vec2::new(360.0, 320.0);
        let has_list = !settings.slmc.current().is_empty();
        floater.show(ctx, p, open, |ui| {
            if has_list {
                let (players, regions) = totals(&self.rows);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    chip(ui, p, Some("user-filled"), None, &tr!("slmc-players-total", count = players));
                    chip(ui, p, Some("map-pin-filled"), None, &tr!("slmc-regions-active", count = regions));
                    if settings.slmc.updated > 0 {
                        chip(ui, p, Some("clock-filled"), None, &age(settings.slmc.updated, unix_now()));
                    }
                    let (dot, label, tip) = if source.failed {
                        (p.danger, tr!("slmc-stale"), tr!("slmc-relay-stale"))
                    } else {
                        (p.success, tr!("slmc-live"), tr!("slmc-live-tip"))
                    };
                    chip(ui, p, None, Some(dot), label).on_hover_text(tip);
                });
                ui.add_space(4.0);
            }
            // the cards take the room the footer leaves, measured
            let (mut list_ui, footer) = widgets::above_footer(ui);
            let mut teleport = None;
            crate::ui::scroll_area::ScrollArea::vertical()
                .id_salt("slmc_rows")
                .auto_shrink([false, false])
                .show(&mut list_ui, |ui| {
                    if !has_list {
                        ui.label(RichText::new(empty_note(source)).color(p.muted));
                        return;
                    }
                    ui.spacing_mut().item_spacing.y = 6.0;
                    let busiest = self.rows.iter().filter(|r| active(r)).filter_map(|r| r.count).max().unwrap_or(0);
                    let mut first = true;
                    for row in self.rows.iter().filter(|r| active(r)) {
                        if card(ui, p, row, busiest, first, false) {
                            teleport = Some(row);
                        }
                        first = false;
                    }
                    // quiet ones first, then those not known yet
                    let quiet: Vec<&Row> = self
                        .rows
                        .iter()
                        .filter(|r| !active(r) && r.count.is_some())
                        .chain(self.rows.iter().filter(|r| !active(r) && r.count.is_none()))
                        .collect();
                    if !quiet.is_empty() {
                        ui.add_space(4.0);
                        widgets::collapsing(ui, p, "slmc_quiet", tr!("slmc-quiet", count = quiet.len()), false, |ui| {
                            ui.spacing_mut().item_spacing.y = 6.0;
                            ui.multiply_opacity(0.6);
                            for row in quiet {
                                if card(ui, p, row, busiest, false, true) {
                                    teleport = Some(row);
                                }
                            }
                        });
                    }
                });
            footer.show(ui, |ui| {
                ui.label(RichText::new(tr!("slmc-footer")).size(11.0).color(p.muted));
            });
            if let Some(row) = teleport {
                let action =
                    crate::ui::context::CtxAction::TeleportToPlace(row.region.region.clone(), glam::Vec3::from_array(row.region.landing));
                crate::ui::context::request(ctx, action);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_age_reads_in_minutes_then_hours() {
        assert_eq!(age(1000, 1030), tr!("slmc-age-now"));
        assert_eq!(age(1000, 1000 + 5 * 60), tr!("slmc-age-minutes", minutes = 5));
        assert_eq!(age(1000, 1000 + 3 * 3600), tr!("slmc-age-hours", hours = 3));
        // a clock behind the list's time reads as now
        assert_eq!(age(2000, 1000), tr!("slmc-age-now"));
    }

    #[test]
    fn dark_shades_are_dimmer_than_their_light_ones() {
        let p = crate::theme::Theme::default().palette();
        assert!(color(Shade::ContinentEmpty, &p).r() < color(Shade::Continent, &p).r());
        assert!(color(Shade::NeutralEmpty, &p).b() < color(Shade::Neutral, &p).b());
    }

    #[test]
    fn the_empty_window_says_why() {
        let missing = Source::default();
        assert_eq!(empty_note(missing), tr!("slmc-relay-missing"));
        let failed = Source {
            configured: true,
            failed: true,
        };
        assert_eq!(empty_note(failed), tr!("slmc-relay-failed"));
        let waiting = Source {
            configured: true,
            failed: false,
        };
        assert_eq!(empty_note(waiting), tr!("slmc-waiting"));
    }

    fn settings() -> Settings {
        let body = br#"{"regions":"Iron Order, Alpha Region, 0, Ash Company., Beta Region, 4, Harbor Watch., Gamma Region, 6, Red Wing., Delta Region, 1","board":"12, Iron Order, Alpha Region, 0, <128,128,10>, 99, 4, Ash Company., Beta Region, 4, <128,128,10>, 99, 0, Harbor Watch., Gamma Region, 7, <128,128,10>, 99","updated":500}"#;
        let mut s = Settings::default();
        let relayed = slmc::read_relay(body).expect("a relay answer");
        assert!(s.slmc.apply_relay(&relayed));
        s
    }

    #[test]
    fn the_header_counts_only_regions_with_people() {
        let s = settings();
        let world = World::new(std::sync::Arc::new(crate::scene::avatar::AvatarLibrary::load()));
        let rows = slmc::rows(&world, &s.slmc.current());
        assert_eq!(totals(&rows), (16, 2));
        assert!(!active(rows.iter().find(|r| r.region.region == "Gamma Region").expect("Gamma")));
        assert!(rows.iter().any(|r| r.count.is_none()), "a region its board never counted");
    }

    #[test]
    fn the_traffic_bar_is_the_count_against_the_busiest() {
        assert_eq!(share(Some(12), 12), 1.0);
        assert_eq!(share(Some(3), 12), 0.25);
        assert_eq!(share(None, 12), 0.0);
        assert_eq!(share(Some(3), 0), 0.0);
    }

    #[test]
    fn tags_name_every_region_but_a_plain_combat_one() {
        let s = settings();
        let world = World::new(std::sync::Arc::new(crate::scene::avatar::AvatarLibrary::load()));
        let rows = slmc::rows(&world, &s.slmc.current());
        let tag_of = |name: &str| tag(rows.iter().find(|r| r.region.region == name).expect("row"));
        assert_eq!(tag_of("Alpha Region"), None);
        assert_eq!(tag_of("Beta Region"), Some(tr!("slmc-tag-neutral")));
        assert_eq!(tag_of("Gamma Region"), Some(tr!("slmc-tag-continent")));
        // safe land comes from the board's colour, not the region list's
        assert_eq!(tag_of("Delta Region"), None);
    }

    /// The cards take the room the footer leaves: the window keeps its size
    /// at every interface scale and text size, its footer in view.
    #[test]
    fn the_window_keeps_its_size() {
        let s = settings();
        let mut world = World::new(std::sync::Arc::new(crate::scene::avatar::AvatarLibrary::load()));
        let source = Source {
            configured: true,
            failed: false,
        };
        crate::ui::widgets::steady_tests::assert_window_steady(
            WINDOW,
            &[Vec2::new(440.0, 560.0), Vec2::new(360.0, 320.0)],
            tr!("slmc-footer"),
            SlmcWindow::default,
            |w, ctx, p| w.show(ctx, p, &s, &mut world, &mut true, source),
        );
    }
}
