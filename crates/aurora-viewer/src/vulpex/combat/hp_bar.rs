//! The health bar of Combat mode: one bar for the hit points that count
//! right now. Seated in a vehicle that shows LBA or LLCS2 armour, it is the
//! vehicle's armour (`vehicle::seated`): Combat 2.0 does not damage an
//! avatar seated in such a vehicle, the vehicle takes the hits. Anywhere else
//! where damage is on (the region's or the parcel's flag, as
//! `LLViewerParcelMgr::allowAgentDamage` reads them), it is our own Combat
//! 2.0 health, from the simulator's HealthMessage (`World::health`).
//!
//! Its look is the person's: a bar, segments, a ring or numbers alone, its
//! size, colours, thresholds, effects (a trail of the lost part, a flash, a
//! shake, a pulse when low), when it shows, where it sits (dragged on screen
//! in the preview), and a sound on a hit and when it falls low.
//!
//! Vulpex only: Firestorm shows the health percentage in its status bar and
//! nothing like this. Nothing is written or sent.
use super::{Edit, MARGIN, vehicle};
use crate::{theme::Palette, world::World};
use aurora_i18n::tr;
use egui::{Align2, Color32, Rect, Stroke, StrokeKind, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::time::Instant;
use uuid::Uuid;

pub(crate) const LOOK_BAR: u8 = 0;
pub(crate) const LOOK_SEGMENTS: u8 = 1;
pub(crate) const LOOK_RING: u8 = 2;
pub(crate) const LOOK_NUMBERS: u8 = 3;

pub(crate) const NUMBERS_VALUE: u8 = 1;
pub(crate) const NUMBERS_PERCENT: u8 = 2;
pub(crate) const NUMBERS_BOTH: u8 = 3;

/// The longest name the person can give a source.
pub(crate) const NAME_CHARS: usize = 24;
/// How long the edge flashes and the bar shakes after a hit.
const HIT_SECONDS: f32 = 0.6;
const SHAKE_SECONDS: f32 = 0.35;
/// The lost part waits this long after the last hit, then drains.
const TRAIL_HOLD: f32 = 0.5;
/// How much of the bar the trail drains a second.
const TRAIL_SPEED: f32 = 1.2;
/// How far, as a share of the window, a dragged bar is pulled to an edge
/// or the middle.
const SNAP: f32 = 0.02;

/// How the bar looks and behaves (Combat window › Feedback).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Style {
    pub enabled: bool,
    /// Seated in an LBA or LLCS2 vehicle: its armour.
    pub vehicle: bool,
    /// Elsewhere, where damage is on: our Combat 2.0 health.
    pub health: bool,
    /// The bar's middle, as shares of the window.
    pub position: [f32; 2],
    pub snap: bool,
    pub width: f32,
    pub height: f32,
    pub text_size: f32,
    pub look: u8,
    pub segments: u8,
    pub numbers: u8,
    pub label: bool,
    /// The names shown for each source; empty keeps the default name.
    pub vehicle_name: String,
    pub health_name: String,
    pub panel: bool,
    pub opacity: f32,
    /// The theme's success, warning and danger colours, or `colors`.
    pub themed: bool,
    /// High, medium and low.
    pub colors: [[u8; 4]; 3],
    pub mid_at: f32,
    pub low_at: f32,
    pub blend: bool,
    pub trail: bool,
    pub flash: bool,
    pub flash_color: [u8; 4],
    pub shake: bool,
    pub pulse: bool,
    pub hide_full: bool,
    pub mouselook_only: bool,
    pub damage_sound: bool,
    pub damage_asset: String,
    pub damage_volume: f32,
    pub low_sound: bool,
    pub low_asset: String,
    pub low_volume: f32,
    /// A sample bar that loses hit points and can be dragged; never saved.
    #[serde(skip)]
    pub test: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            enabled: true,
            vehicle: true,
            health: true,
            position: [0.5, 0.84],
            snap: true,
            width: 240.0,
            height: 8.0,
            text_size: 13.0,
            look: LOOK_BAR,
            segments: 10,
            numbers: NUMBERS_VALUE,
            label: true,
            vehicle_name: String::new(),
            health_name: String::new(),
            panel: true,
            opacity: 1.0,
            themed: true,
            colors: [[90, 200, 120, 255], [240, 180, 60, 255], [230, 70, 60, 255]],
            mid_at: 0.5,
            low_at: 0.25,
            blend: false,
            trail: true,
            flash: true,
            flash_color: [255, 255, 255, 220],
            shake: true,
            pulse: true,
            hide_full: false,
            mouselook_only: false,
            damage_sound: false,
            damage_asset: String::new(),
            damage_volume: 0.6,
            low_sound: false,
            low_asset: String::new(),
            low_volume: 0.7,
            test: false,
        }
    }
}

/// Whose hit points the bar shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    Vehicle,
    /// Still seated in the same vehicle, which hides its armour text for
    /// now (some SLMC vehicles blank it while the driver is in mouselook):
    /// its last reading, until the text comes back.
    VehicleLastSeen,
    Health,
    /// The preview's made-up bar.
    Sample,
}

/// One frame's hit points, and whose they are: a change of `key` is a new
/// source, never a hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Reading {
    pub key: Uuid,
    pub source: Source,
    pub value: f32,
    pub max: f32,
}

impl Reading {
    pub fn fraction(&self) -> f32 {
        if self.max > 0.0 {
            (self.value / self.max).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

/// Damage is on where we stand: the region's flag or the parcel's
/// (`LLViewerParcelMgr::allowAgentDamage`).
pub(crate) fn damage_here(world: &World) -> bool {
    let region = world
        .main()
        .and_then(|r| r.info.as_ref())
        .is_some_and(|i| i.region_flags & aurora_net::region_flags::ALLOW_DAMAGE != 0);
    let parcel = world
        .parcel
        .as_ref()
        .is_some_and(|p| p.flags & aurora_net::parcel_flags::ALLOW_DAMAGE != 0);
    region || parcel
}

/// The hit points that count now: the vehicle's armour while seated in an
/// armoured one, else our health where damage is on, else none. `memory`
/// is the last armour read in a vehicle: still seated in that one while it
/// shows no armour text, the bar keeps it, marked as last seen.
pub(crate) fn read(world: &World, style: &Style, memory: Option<Reading>) -> Option<Reading> {
    let seated = vehicle::seated(world);
    if let Some((key, armour)) = seated {
        // Seated in an armoured vehicle, our own health does not move:
        // with the vehicle source off, no bar rather than a frozen one.
        return style.vehicle.then_some(Reading {
            key,
            source: Source::Vehicle,
            value: armour.hp,
            max: armour.max,
        });
    }
    if let Some(memory) = memory
        && vehicle::seat_root(world) == Some(memory.key)
    {
        return style.vehicle.then_some(Reading {
            source: Source::VehicleLastSeen,
            ..memory
        });
    }
    (style.health && damage_here(world)).then_some(Reading {
        key: world.agent_id,
        source: Source::Health,
        value: world.health.clamp(0.0, 100.0),
        max: 100.0,
    })
}

/// The preview's bar: it loses a share every 1.4 s, holds empty, and fills
/// again, so every effect shows while the person tunes them.
pub(crate) fn sample(seconds: f32) -> Reading {
    const STEPS: [f32; 8] = [250.0, 210.0, 165.0, 120.0, 80.0, 45.0, 15.0, 0.0];
    let step = (seconds / 1.4) as usize % (STEPS.len() + 1);
    Reading {
        key: Uuid::from_u128(1),
        source: Source::Sample,
        value: STEPS.get(step).copied().unwrap_or(250.0),
        max: 250.0,
    }
}

/// A sound the bar asks the app to play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cue {
    Hit,
    Low,
}

/// What the bar remembers between frames.
#[derive(Default)]
pub(crate) struct Tracker {
    key: Option<Uuid>,
    last: f32,
    trail: f32,
    hit_at: Option<Instant>,
    frame_at: Option<Instant>,
    /// The bar's own clock, for the preview, the shake and the pulse.
    epoch: Option<Instant>,
    /// The last armour read in the vehicle we sit in (`read`).
    vehicle_memory: Option<Reading>,
    /// Sounds to play, taken by the app (`App::vulpex_network_events`).
    pub cues: Vec<Cue>,
}

/// What the tracker makes of a frame, for the drawing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Moment {
    /// Where the trail of the lost part ends (at least the fraction).
    pub trail: f32,
    /// Seconds since the last hit, if it is recent enough to show.
    pub since_hit: Option<f32>,
}

impl Tracker {
    /// Takes this frame's reading.
    pub fn update(&mut self, reading: Option<Reading>, style: &Style, now: Instant) -> Moment {
        let dt = self
            .frame_at
            .map_or(0.0, |at| now.saturating_duration_since(at).as_secs_f32().min(0.25));
        self.frame_at = Some(now);
        let Some(reading) = reading else {
            self.key = None;
            self.hit_at = None;
            return Moment::default();
        };
        let fraction = reading.fraction();
        if self.key != Some(reading.key) {
            // a new vehicle, standing up, the preview: a new bar, no hit
            self.key = Some(reading.key);
            self.last = fraction;
            self.trail = fraction;
            self.hit_at = None;
        } else if fraction < self.last {
            self.hit_at = Some(now);
            self.cues.push(Cue::Hit);
            if self.last > style.low_at && fraction <= style.low_at && fraction > 0.0 {
                self.cues.push(Cue::Low);
            }
            self.trail = self.trail.max(self.last);
        }
        self.last = fraction;
        let since_hit = self.hit_at.map(|at| now.saturating_duration_since(at).as_secs_f32());
        if fraction >= self.trail || since_hit.is_none_or(|s| s > TRAIL_HOLD) {
            self.trail = (self.trail - TRAIL_SPEED * dt).max(fraction);
        }
        Moment {
            trail: self.trail,
            since_hit: since_hit.filter(|s| *s < HIT_SECONDS.max(SHAKE_SECONDS)),
        }
    }
}

/// High, medium and low: the theme's or the person's.
pub(crate) fn colors(p: &Palette, style: &Style) -> [Color32; 3] {
    if style.themed {
        [p.success, p.warn, p.danger]
    } else {
        style.colors.map(crate::combat::color)
    }
}

/// The colour of a fraction: one of three, or blended between them.
pub(crate) fn tint([high, mid, low]: [Color32; 3], mid_at: f32, low_at: f32, fraction: f32, blend: bool) -> Color32 {
    let low_at = low_at.clamp(0.0, 1.0);
    let mid_at = mid_at.clamp(low_at, 1.0);
    if !blend {
        return if fraction > mid_at {
            high
        } else if fraction > low_at {
            mid
        } else {
            low
        };
    }
    if fraction >= mid_at {
        mid.lerp_to_gamma(high, (fraction - mid_at) / (1.0 - mid_at).max(f32::EPSILON))
    } else if fraction >= low_at {
        low.lerp_to_gamma(mid, (fraction - low_at) / (mid_at - low_at).max(f32::EPSILON))
    } else {
        low
    }
}

/// Pulls a dragged bar (`pos`, its middle as shares of the window) to the
/// edges and the middle of the window when it comes close. `room` is the
/// window, `size` the bar's.
pub(crate) fn snap(mut pos: [f32; 2], room: egui::Vec2, size: egui::Vec2) -> [f32; 2] {
    let half_x = (size.x / 2.0 + MARGIN) / room.x.max(1.0);
    let half_y = (size.y / 2.0 + MARGIN) / room.y.max(1.0);
    for (axis, half) in [(0, half_x), (1, half_y)] {
        for target in [half, 0.5, 1.0 - half] {
            if (pos[axis] - target).abs() < SNAP {
                pos[axis] = target;
                break;
            }
        }
    }
    pos
}

/// The name shown over the bar.
fn label(style: &Style, source: Source) -> String {
    let (custom, default) = match source {
        Source::Vehicle | Source::VehicleLastSeen | Source::Sample => (&style.vehicle_name, tr!("combat-hp-vehicle-label")),
        Source::Health => (&style.health_name, tr!("combat-hp-health-label")),
    };
    let custom = custom.trim();
    let name: String = if custom.is_empty() {
        default.to_owned()
    } else {
        custom.chars().take(NAME_CHARS).collect()
    };
    if source == Source::VehicleLastSeen {
        format!("{name} · {}", tr!("combat-hp-last-seen"))
    } else {
        name
    }
}

/// The numbers shown with the bar.
fn numbers(style: &Style, reading: &Reading) -> Option<String> {
    let value = format!("{:.0} / {:.0}", reading.value, reading.max);
    let percent = format!("{:.0} %", reading.fraction() * 100.0);
    let text = match style.numbers {
        NUMBERS_VALUE => value,
        NUMBERS_PERCENT => percent,
        NUMBERS_BOTH => format!("{value}  ·  {percent}"),
        _ => return None,
    };
    Some(aurora_i18n::number_text(&text))
}

/// `AURORA_DEMO_HP_LOOK` (bar, segments, ring, numbers): the look the bar
/// takes for this launch only, for the captures; the settings keep theirs.
fn demo_look() -> Option<u8> {
    static LOOK: std::sync::OnceLock<Option<u8>> = std::sync::OnceLock::new();
    *LOOK.get_or_init(|| {
        let value = std::env::var("AURORA_DEMO_HP_LOOK").ok()?;
        match value.as_str() {
            "bar" => Some(LOOK_BAR),
            "segments" => Some(LOOK_SEGMENTS),
            "ring" => Some(LOOK_RING),
            "numbers" => Some(LOOK_NUMBERS),
            _ => None,
        }
    })
}

/// The bar over the world, when there are hit points to show.
pub(crate) fn show(
    ctx: &egui::Context,
    p: &Palette,
    world: &World,
    style: &Style,
    tracker: &mut Tracker,
    mouselook: bool,
    now: Instant,
) -> Edit {
    let mut edit = Edit::default();
    let epoch = *tracker.epoch.get_or_insert(now);
    let demo;
    let style = match demo_look() {
        Some(look) => {
            demo = Style { look, ..style.clone() };
            &demo
        }
        None => style,
    };
    let test = style.test;
    let reading = if test {
        Some(sample(now.saturating_duration_since(epoch).as_secs_f32()))
    } else if style.enabled {
        read(world, style, tracker.vehicle_memory)
    } else {
        None
    };
    match reading {
        Some(r) if r.source == Source::Vehicle => tracker.vehicle_memory = Some(r),
        Some(r) if r.source == Source::VehicleLastSeen => {}
        _ if !test => tracker.vehicle_memory = None,
        _ => {}
    }
    let moment = tracker.update(reading, style, now);
    if !test {
        // the preview's cues are its own; a real one plays only when shown
        if !style.enabled || style.mouselook_only && !mouselook {
            tracker.cues.clear();
        }
    }
    let Some(reading) = reading else {
        return edit;
    };
    let fraction = reading.fraction();
    if !test && (style.mouselook_only && !mouselook || style.hide_full && fraction >= 1.0 && moment.since_hit.is_none()) {
        return edit;
    }
    let rect = ctx.content_rect();
    let mut position = pos2(
        rect.left() + rect.width() * style.position[0].clamp(0.0, 1.0),
        rect.top() + rect.height() * style.position[1].clamp(0.0, 1.0),
    );
    let seconds = now.saturating_duration_since(epoch).as_secs_f32();
    if style.shake
        && let Some(since) = moment.since_hit
        && since < SHAKE_SECONDS
    {
        let fade = 1.0 - since / SHAKE_SECONDS;
        position += vec2((seconds * 70.0).sin(), (seconds * 53.0).cos() * 0.5) * 5.0 * fade;
    }
    let colors = colors(p, style);
    let fill = tint(colors, style.mid_at, style.low_at, fraction, style.blend);
    let low = fraction <= style.low_at.clamp(0.0, 1.0);
    let pulse = if style.pulse && low && fraction > 0.0 {
        0.55 + 0.45 * (seconds * 6.0).cos().abs()
    } else {
        1.0
    };
    let flash = (style.flash)
        .then_some(moment.since_hit)
        .flatten()
        .filter(|s| *s < HIT_SECONDS)
        .map(|s| 1.0 - s / HIT_SECONDS);
    let id = egui::Id::unique("combat-hp-bar");
    let opacity = style.opacity.clamp(0.1, 1.0);
    let response = egui::Area::new(id)
        .pivot(Align2::CENTER_CENTER)
        .fixed_pos(position)
        .order(egui::Order::Foreground)
        .interactable(test)
        .show(ctx, |ui| {
            ui.set_opacity(opacity);
            let body = |ui: &mut egui::Ui| {
                draw(ui, p, style, &reading, fill, colors, moment.trail, pulse, flash);
            };
            if style.panel {
                crate::ui::widgets::overlay(ui, p, egui::Margin::symmetric(10, 6), body);
            } else {
                egui::Frame::new().inner_margin(egui::Margin::symmetric(4, 2)).show(ui, body);
            }
            if test {
                let used = ui.min_rect();
                if let Some(mut pos) = super::test_drag(ui, p, id, used, position, rect) {
                    if style.snap {
                        pos = snap(pos, rect.size(), used.size());
                    }
                    edit.position = Some(pos);
                }
                ui.add_space(6.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(tr!("combat-hp-test-hint")).color(p.violet_light));
                    if super::test_done(ui, p) {
                        edit.done = true;
                    }
                });
            }
        });
    if let Some(flash) = flash {
        let [r, g, b, a] = style.flash_color;
        let edge = Color32::from_rgba_unmultiplied(r, g, b, (a as f32 * flash * opacity) as u8);
        ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("combat-hp-flash")))
            .rect_stroke(
                response.response.rect,
                ctx.global_style().visuals.window_corner_radius,
                Stroke::new(2.0, edge),
                StrokeKind::Outside,
            );
    }
    if test || moment.since_hit.is_some() || moment.trail > fraction + 0.001 || pulse < 1.0 {
        ctx.request_repaint();
    }
    edit
}

/// The name, the numbers and the bar in the chosen look.
fn draw(
    ui: &mut egui::Ui,
    p: &Palette,
    style: &Style,
    reading: &Reading,
    fill: Color32,
    colors: [Color32; 3],
    trail: f32,
    pulse: f32,
    flash: Option<f32>,
) {
    let fraction = reading.fraction();
    let size = style.text_size.clamp(8.0, 40.0);
    let name = style.label.then(|| label(style, reading.source));
    let numbers = numbers(style, reading);
    let bright = |c: Color32| match flash {
        Some(f) => c.lerp_to_gamma(p.ink, f * 0.5),
        None => c,
    };
    // a reading the vehicle no longer shows is dimmed until it comes back
    let stale = if reading.source == Source::VehicleLastSeen { 0.5 } else { 1.0 };
    let fill = bright(fill).gamma_multiply(pulse * stale);
    let width = style.width.clamp(40.0, 800.0);
    let thick = style.height.clamp(2.0, 48.0);
    ui.spacing_mut().item_spacing.y = 4.0;
    match style.look {
        LOOK_RING => {
            ui.vertical_centered(|ui| {
                let diameter = (width / 2.0).clamp(32.0, 400.0);
                let (rect, _) = ui.allocate_exact_size(vec2(diameter, diameter), egui::Sense::hover());
                ring(
                    ui.painter(),
                    p,
                    rect,
                    thick.min(diameter / 4.0),
                    fraction,
                    trail,
                    fill,
                    colors[2],
                    style.trail,
                );
                if let Some(numbers) = numbers {
                    let text_size = size.min(diameter / 4.0);
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        numbers,
                        egui::FontId::proportional(text_size),
                        p.ink,
                    );
                }
                if let Some(name) = name {
                    ui.label(egui::RichText::new(name).size(size * 0.85).color(p.muted));
                }
            });
        }
        LOOK_NUMBERS => {
            ui.vertical_centered(|ui| {
                if let Some(name) = name {
                    ui.label(egui::RichText::new(name).size(size * 0.85).color(p.muted));
                }
                let text = numbers.unwrap_or_else(|| aurora_i18n::number_text(&format!("{:.0}", reading.value)));
                ui.label(egui::RichText::new(text).size(size * 2.0).strong().color(fill));
            });
        }
        look => {
            if name.is_some() || numbers.is_some() {
                ui.horizontal(|ui| {
                    ui.set_width(width);
                    if let Some(name) = name {
                        ui.label(egui::RichText::new(name).size(size * 0.85).color(p.muted));
                    }
                    if let Some(numbers) = numbers {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(numbers).size(size).strong().color(p.ink));
                        });
                    }
                });
            }
            let (rect, _) = ui.allocate_exact_size(vec2(width, thick), egui::Sense::hover());
            if look == LOOK_SEGMENTS {
                segments(
                    ui.painter(),
                    p,
                    rect,
                    style.segments.clamp(2, 40),
                    fraction,
                    trail,
                    fill,
                    colors[2],
                    style.trail,
                );
            } else {
                bar(ui.painter(), p, rect, fraction, trail, fill, colors[2], style.trail);
            }
        }
    }
}

/// A plain bar: the track, the lost part fading, the hit points.
fn bar(painter: &egui::Painter, p: &Palette, rect: Rect, fraction: f32, trail: f32, fill: Color32, lost: Color32, show_trail: bool) {
    let radius = crate::ui::widgets::TRACK_RADIUS;
    painter.rect_filled(rect, radius, p.raised);
    let part = |from: f32, to: f32| {
        Rect::from_min_max(
            pos2(rect.left() + rect.width() * from, rect.top()),
            pos2(rect.left() + rect.width() * to, rect.bottom()),
        )
    };
    if show_trail && trail > fraction {
        painter.rect_filled(part(fraction, trail), radius, lost.gamma_multiply(0.55));
    }
    if fraction > 0.0 {
        painter.rect_filled(part(0.0, fraction), radius, fill);
    }
}

/// The bar cut in equal cells; the last one filled only in part.
fn segments(
    painter: &egui::Painter,
    p: &Palette,
    rect: Rect,
    count: u8,
    fraction: f32,
    trail: f32,
    fill: Color32,
    lost: Color32,
    show_trail: bool,
) {
    let radius = crate::ui::widgets::TRACK_RADIUS;
    let count = f32::from(count);
    let gap = (rect.width() / count * 0.12).clamp(1.0, 4.0);
    let cell = (rect.width() - gap * (count - 1.0)) / count;
    for i in 0..count as usize {
        let left = rect.left() + i as f32 * (cell + gap);
        let r = Rect::from_min_size(pos2(left, rect.top()), vec2(cell, rect.height()));
        painter.rect_filled(r, radius, p.raised);
        let start = i as f32 / count;
        let share = |to: f32| ((to - start) * count).clamp(0.0, 1.0);
        let lost_share = share(trail);
        if show_trail && lost_share > 0.0 {
            painter.rect_filled(
                Rect::from_min_size(r.min, vec2(cell * lost_share, r.height())),
                radius,
                lost.gamma_multiply(0.55),
            );
        }
        let filled = share(fraction);
        if filled > 0.0 {
            painter.rect_filled(Rect::from_min_size(r.min, vec2(cell * filled, r.height())), radius, fill);
        }
    }
}

/// A ring that empties clockwise from the top.
fn ring(
    painter: &egui::Painter,
    p: &Palette,
    rect: Rect,
    thick: f32,
    fraction: f32,
    trail: f32,
    fill: Color32,
    lost: Color32,
    show_trail: bool,
) {
    let centre = rect.center();
    let radius = rect.width() / 2.0 - thick / 2.0;
    let arc = |to: f32, color: Color32| {
        if to <= 0.0 {
            return;
        }
        let steps = (to * 96.0).ceil().max(2.0) as usize;
        let points: Vec<egui::Pos2> = (0..=steps)
            .map(|i| {
                let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * to * i as f32 / steps as f32;
                centre + vec2(a.cos(), a.sin()) * radius
            })
            .collect();
        painter.add(egui::Shape::line(points, Stroke::new(thick, color)));
    };
    painter.circle_stroke(centre, radius, Stroke::new(thick, p.raised));
    if show_trail && trail > fraction {
        arc(trail, lost.gamma_multiply(0.55));
    }
    arc(fraction, fill);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn reading(key: u128, value: f32) -> Option<Reading> {
        Some(Reading {
            key: Uuid::from_u128(key),
            source: Source::Vehicle,
            value,
            max: 100.0,
        })
    }

    #[test]
    fn a_drop_on_the_same_source_is_a_hit_and_a_new_source_is_not() {
        let style = Style::default();
        let now = Instant::now();
        let mut t = Tracker::default();
        assert_eq!(t.update(reading(1, 100.0), &style, now).since_hit, None);
        assert_eq!(t.update(reading(1, 80.0), &style, now).since_hit, Some(0.0));
        assert_eq!(t.cues, vec![Cue::Hit]);
        t.cues.clear();
        let later = now + Duration::from_secs(2);
        // another vehicle with less armour, then standing up: no hit
        assert_eq!(t.update(reading(2, 10.0), &style, later).since_hit, None);
        assert_eq!(t.update(None, &style, later), Moment::default());
        assert!(t.cues.is_empty());
        // repairs are no hits either
        t.update(reading(3, 40.0), &style, later);
        assert_eq!(t.update(reading(3, 90.0), &style, later).since_hit, None);
    }

    #[test]
    fn falling_under_the_low_mark_cues_once() {
        let style = Style::default();
        let now = Instant::now();
        let mut t = Tracker::default();
        t.update(reading(1, 60.0), &style, now);
        t.update(reading(1, 20.0), &style, now);
        assert_eq!(t.cues, vec![Cue::Hit, Cue::Low]);
        t.cues.clear();
        t.update(reading(1, 10.0), &style, now);
        assert_eq!(t.cues, vec![Cue::Hit], "already low");
        t.cues.clear();
        t.update(reading(1, 50.0), &style, now);
        t.update(reading(1, 0.0), &style, now);
        assert_eq!(t.cues, vec![Cue::Hit], "dead is not low");
    }

    #[test]
    fn the_trail_holds_then_drains_to_the_hit_points() {
        let style = Style::default();
        let now = Instant::now();
        let mut t = Tracker::default();
        t.update(reading(1, 100.0), &style, now);
        let hit = t.update(reading(1, 40.0), &style, now);
        assert_eq!(hit.trail, 1.0);
        let held = t.update(reading(1, 40.0), &style, now + Duration::from_millis(200));
        assert_eq!(held.trail, 1.0, "held right after the hit");
        let mut at = now + Duration::from_millis(600);
        let mut trail = 1.0;
        for _ in 0..40 {
            at += Duration::from_millis(50);
            trail = t.update(reading(1, 40.0), &style, at).trail;
        }
        assert!((trail - 0.4).abs() < 1e-4, "drained to the hit points: {trail}");
    }

    #[test]
    fn the_colour_steps_or_blends_between_the_marks() {
        let p = crate::theme::Theme::default().skin_palette();
        let c = [p.success, p.warn, p.danger];
        assert_eq!(tint(c, 0.5, 0.25, 0.9, false), p.success);
        assert_eq!(tint(c, 0.5, 0.25, 0.4, false), p.warn);
        assert_eq!(tint(c, 0.5, 0.25, 0.1, false), p.danger);
        assert_eq!(tint(c, 0.5, 0.25, 1.0, true), p.success);
        assert_eq!(tint(c, 0.5, 0.25, 0.5, true), p.warn);
        assert_eq!(tint(c, 0.5, 0.25, 0.1, true), p.danger);
        let between = tint(c, 0.5, 0.25, 0.75, true);
        assert_ne!(between, p.success);
        assert_ne!(between, p.warn);
        // marks out of order do not panic
        let _ = tint(c, 0.1, 0.9, 0.5, true);
    }

    #[test]
    fn the_theme_gives_the_colours_unless_the_person_picks_them() {
        let p = crate::theme::Theme::default().skin_palette();
        let mut style = Style::default();
        assert_eq!(colors(&p, &style), [p.success, p.warn, p.danger]);
        style.themed = false;
        style.colors[0] = [1, 2, 3, 255];
        assert_eq!(colors(&p, &style)[0], crate::combat::color([1, 2, 3, 255]));
    }

    #[test]
    fn a_dragged_bar_is_pulled_to_the_middle_and_the_edges() {
        let room = vec2(1000.0, 800.0);
        let size = vec2(200.0, 40.0);
        assert_eq!(snap([0.51, 0.3], room, size)[0], 0.5);
        assert_eq!(snap([0.3, 0.495], room, size)[1], 0.5);
        let left = (100.0 + MARGIN) / 1000.0;
        assert_eq!(snap([left + 0.01, 0.3], room, size)[0], left);
        assert_eq!(snap([0.3, 0.3], room, size), [0.3, 0.3], "left alone elsewhere");
    }

    #[test]
    fn the_preview_loses_hit_points_and_fills_again() {
        let full = sample(0.0);
        assert_eq!(full.fraction(), 1.0);
        assert!(sample(1.5).value < full.value);
        assert_eq!(sample(1.4 * 7.0 + 0.1).value, 0.0);
        assert_eq!(sample(1.4 * 8.0 + 0.1).value, 250.0);
        assert_eq!(full.source, Source::Sample);
    }

    #[test]
    fn hiding_the_armour_text_is_not_a_hit() {
        let style = Style::default();
        let now = Instant::now();
        let mut t = Tracker::default();
        let seen = reading(1, 80.0).expect("a reading");
        t.update(Some(seen), &style, now);
        let hidden = Reading {
            source: Source::VehicleLastSeen,
            ..seen
        };
        assert_eq!(t.update(Some(hidden), &style, now).since_hit, None);
        assert!(t.cues.is_empty());
        assert!(label(&style, Source::VehicleLastSeen).contains(&*tr!("combat-hp-last-seen")));
    }

    #[test]
    fn a_reading_without_maximum_is_empty() {
        let r = Reading {
            key: Uuid::nil(),
            source: Source::Health,
            value: 5.0,
            max: 0.0,
        };
        assert_eq!(r.fraction(), 0.0);
    }

    #[test]
    fn old_settings_files_get_the_default_style() {
        let style: Style = serde_json::from_str("{\"width\": 300.0}").expect("a partial style reads");
        assert_eq!(style.width, 300.0);
        assert_eq!(style.look, LOOK_BAR);
        assert!(!style.test);
    }
}
