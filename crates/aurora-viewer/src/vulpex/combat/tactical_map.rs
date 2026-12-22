//! Overhead prims are cut away within 12 m along each screen axis while a
//! vertical probe above the selected level hits a blocker. Named tree prims
//! use small outlined markers.
//!
//! The tactical look of the mini-map, while Combat mode is on and
//! Combat › Mini-map › Tactical look is switched on.
//!
//! Terrain and map tiles say little about cover where fights happen (builds
//! and skyboxes), so this look leaves them out: a plain dark ground, the
//! outlines of the blocks around you (solid at your level, dashed above you,
//! faint below you), a lettered grid anchored to each region so that a squad
//! can call a cell ("C3"), contacts in friendly, hostile and unmarked colours with a short
//! tag, and the places of recent deaths as danger zones.
//!
//! Only your level is drawn: `Settings::level_band` metres above and below
//! you (100 by default). A sim with two groups of builds at different
//! heights (a ground build and a skybox) shows one of them, with a marker
//! saying how far the other one is. Avatars past the band are drawn hollow,
//! with their height difference.
//!
//! It reads like a radar: a round disc centred on you and turned so that
//! your look direction points up, a compass bezel (ticks, N E S W), faint
//! range rings and a crosshair. Only the sim you are on is drawn: its grid,
//! its blocks and the avatars in it; an avatar of that sim past the edge of
//! the disc (the map zoomed in) is a pin on the bezel at its bearing, with
//! its distance. The wheel zooms as on Aurora's mini-map.
//!
//! The blocks of each kind are drawn as one shape: its outlines first,
//! then its fills, before the next kind. This keeps wall edges visible on
//! floors while hiding the inner seams of overlapping wall prims. Walls taller
//! than your chest are lighter than low cover; thin slabs and specks are left
//! out. Broad, shallow decks at your height draw under the walls rather than
//! masking the rooms and passages below them. The floor of your level (a
//! block whose top is less than 5 m under your feet) is drawn with it,
//! darker than the walls, so that a walkway or a deck a few steps down
//! is not lost in the faint "below". Further down, the blocks are
//! grouped by height, the nearest lightest,
//! so that a building stands out of the floor it is built on. On the
//! ground, the level of a block standing on the terrain is
//! taken from the terrain under it, so that a sloped sim reads as one
//! level; off the ground (a floor, a skybox) it is your height.
//!
//! Vulpex only: Firestorm has no such map. It draws what the viewer already
//! knows and writes nothing anywhere. Aurora's `ui::minimap::MiniMap::draw`
//! calls in through short hooks (`active`, `Cache::under`, `contact`,
//! `Cache::take`, `Cache::pin`, `Cache::ping_names`, `me`, `me_area`,
//! `Cache::over`).
use super::tactical::Settings;
use crate::{ui::minimap::View, world::World};
use aurora_i18n::tr;
use egui::{Align2, Color32, FontId, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};
use glam::{Quat, Vec3};
use std::time::{Duration, Instant};
use uuid::Uuid;

/// The default and the bounds of `Settings::level_band`, in metres.
pub(crate) const LEVEL_BAND: f32 = 250.0;
pub(crate) const LEVEL_BAND_MIN: f32 = 5.0;
pub(crate) const LEVEL_BAND_MAX: f32 = 500.0;

/// Above your feet and below your head: the slice of a block that makes it
/// stand at your level (the avatar's position is its middle, about 0.9 m
/// above the feet). A floor under you stays "below".
const FEET: f32 = 0.6;
const HEAD: f32 = 1.0;
/// Under your feet, how far a block still belongs to your level: the floor
/// you stand on, a deck a few steps down, the lower half of a ramp. Drawn
/// with your level (low cover) instead of the faint "below", so that one
/// build reads as one level. Only downwards: a ceiling or a roof within a
/// few metres over you would cover the walls of the room you are in.
pub(crate) const FLOOR_MARGIN: f32 = 5.0;
/// The default and the bounds of `Settings::map_below_limit`, in metres.
pub(crate) const BELOW_LIMIT: f32 = 250.0;
pub(crate) const BELOW_LIMIT_MIN: f32 = 20.0;
pub(crate) const BELOW_LIMIT_MAX: f32 = 1000.0;
/// The default and the bounds of `Settings::hide_height`, in metres.
pub(crate) const HIDE_HEIGHT: f32 = 250.0;
pub(crate) const HIDE_HEIGHT_MIN: f32 = 20.0;
pub(crate) const HIDE_HEIGHT_MAX: f32 = 1000.0;
/// The default and the lowest opacity of the radar's ground, and of the
/// fills of its blocks: low enough, the world shows a little behind.
pub(crate) const BACKGROUND_OPACITY: f32 = 0.8;
pub(crate) const BACKGROUND_MIN: f32 = 0.1;
pub(crate) const FILL_OPACITY: f32 = 0.75;
pub(crate) const FILL_OPACITY_MIN: f32 = 0.2;
/// The default colour of the grid and of the range rings (Vulpex's copper),
/// their default opacities, and the lowest one: their switches hide them.
pub(crate) const OVERLAY_COLOR: [u8; 4] = [241, 139, 83, 255];
pub(crate) const GRID_OPACITY: f32 = 0.13;
pub(crate) const RINGS_OPACITY: f32 = 0.24;
pub(crate) const OVERLAY_OPACITY_MIN: f32 = 0.05;
/// Blocks smaller than this on every side are left out: props, not cover.
const MIN_SIDE: f32 = 1.0;
/// A build past the band is named by the marker only from this size up.
const BUILD_SIDE: f32 = 4.0;
/// Beyond the band, how much farther blocks are still gathered for the
/// marker of the other level.
const MARKER_REACH: f32 = 400.0;
const CUTAWAY_HEIGHT: f32 = 50.0;
const SUPPORT_TOLERANCE: f32 = 0.35;

const MAX_BLOCKS: usize = 8000;
const REFRESH: Duration = Duration::from_millis(500);
const RECENTER_M: f64 = 8.0;
/// Grid cells, in metres, anchored to the south-west corner of each region.
pub(crate) const CELL: f64 = 32.0;
/// How long the place of a death stays a danger zone, and its radius.
const DANGER_SECONDS: f32 = 45.0;
const DANGER_RADIUS_M: f32 = 12.0;

use crate::build::edits::{FLAGS_PHANTOM, FLAGS_TEMPORARY_ON_REZ};

// theme-guard: content — the tactical map's own colours, over its own dark ground (Vulpex brand: Graphite, Chalk, Copper, Apricot)
const GROUND: Color32 = Color32::from_rgb(15, 17, 20);
const LOW_FILL: Color32 = Color32::from_rgb(54, 59, 66);
const BLOCK_EDGE: Color32 = Color32::from_rgb(201, 195, 188);
pub(crate) const HOSTILE: Color32 = Color32::from_rgb(255, 90, 90);
const COPPER: Color32 = Color32::from_rgb(241, 139, 83);
const APRICOT: Color32 = Color32::from_rgb(255, 209, 168);
const CHALK: Color32 = Color32::from_rgb(250, 245, 239);
const PLATE: Color32 = Color32::from_rgba_premultiplied(20, 22, 25, 220);
const OUTLINE: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 200);
const BEZEL: Color32 = Color32::from_rgba_premultiplied(9, 10, 12, 225);

/// The width of the compass bezel around the radar disc, in points.
const BEZEL_W: f32 = 14.0;

/// The radius of the radar disc in `rect`.
pub(crate) fn radar_radius(rect: Rect) -> f32 {
    (rect.width().min(rect.height()) * 0.5 - BEZEL_W).max(10.0)
}

/// The south-west corner and the size of the sim you are on, in global
/// metres.
pub(crate) fn main_bounds(world: &World) -> Option<[f64; 4]> {
    let h = world.main_region?;
    let (ox, oy) = aurora_net::handle_to_origin(h);
    let (w, d) = world
        .regions
        .get(&h)
        .map_or((256, 256), |r| (r.heightmap.size_x.max(256), r.heightmap.size_y.max(256)));
    Some([ox as f64, oy as f64, w as f64, d as f64])
}

/// Whether `g` (global metres) lies in the sim of `bounds` (`main_bounds`);
/// with no sim known yet, everything does.
pub(crate) fn in_sim(bounds: Option<[f64; 4]>, g: (f64, f64)) -> bool {
    bounds.is_none_or(|[x, y, w, d]| g.0 >= x && g.0 < x + w && g.1 >= y && g.1 < y + d)
}

/// The direction from the disc's `center` towards `at`, when `at` lies past
/// `radius`: where its pin goes on the bezel.
pub(crate) fn ring_direction(center: Pos2, radius: f32, at: Pos2) -> Option<Vec2> {
    let d = at - center;
    (d.length() > radius && d.length() > 1e-3).then(|| d.normalized())
}

/// An avatar of your sim, or a place (a ping, the tracked place), past the
/// edge of the disc.
#[derive(Clone, Debug)]
pub(crate) struct Pin {
    dir: Vec2,
    color: Color32,
    distance: f32,
    /// A place: a diamond on the bezel; an avatar is a triangle.
    place: bool,
}

/// Whether the mini-map takes the tactical look this frame: always in
/// Combat mode with the tactical tools on.
pub(crate) fn active(cfg: &Settings) -> bool {
    cfg.available()
}

/// `Settings::level_band`, within bounds whatever the file said.
pub(crate) fn band(cfg: &Settings) -> f32 {
    super::bounded(cfg.level_band, LEVEL_BAND_MIN, LEVEL_BAND_MAX, LEVEL_BAND)
}

/// How far under you the radar draws prims: no limit unless
/// `Settings::map_limit_below` is on.
pub(crate) fn below_reach(cfg: &Settings) -> f32 {
    if cfg.map_limit_below {
        super::bounded(cfg.map_below_limit, BELOW_LIMIT_MIN, BELOW_LIMIT_MAX, BELOW_LIMIT)
    } else {
        f32::INFINITY
    }
}

/// Whether a contact `dz` metres above (or below) you is hidden by
/// `Settings::hide_far_height`. Unknown height (`None`) is never hidden.
pub(crate) fn hidden_by_height(cfg: &Settings, dz: Option<f32>) -> bool {
    cfg.hide_far_height && dz.is_some_and(|dz| dz.abs() >= super::bounded(cfg.hide_height, HIDE_HEIGHT_MIN, HIDE_HEIGHT_MAX, HIDE_HEIGHT))
}

/// `Settings::map_background`, within bounds whatever the file said.
pub(crate) fn background_opacity(cfg: &Settings) -> f32 {
    super::bounded(cfg.map_background, BACKGROUND_MIN, 1.0, BACKGROUND_OPACITY)
}

/// `Settings::map_fill_opacity`, within bounds whatever the file said.
pub(crate) fn fill_opacity(cfg: &Settings) -> f32 {
    super::bounded(cfg.map_fill_opacity, FILL_OPACITY_MIN, 1.0, FILL_OPACITY)
}

/// The colours of an overlay of the radar: its lines, at the opacity the
/// person picked, and its words, `text` times as opaque so that they read
/// over faint lines.
fn overlay_colors(color: [u8; 4], opacity: f32, default: f32, text: f32) -> (Color32, Color32) {
    let opacity = super::bounded(opacity, OVERLAY_OPACITY_MIN, 1.0, default);
    let solid = Color32::from_rgb(color[0], color[1], color[2]);
    (faded(solid, opacity), faded(solid, opacity * text))
}

/// The grid's lines and its cell names, these nearer to chalk.
fn grid_colors(cfg: &Settings) -> (Color32, Color32) {
    let [r, g, b, _] = cfg.map_grid_color;
    let (lines, _) = overlay_colors(cfg.map_grid_color, cfg.map_grid_opacity, GRID_OPACITY, 1.0);
    let pale = |c: u8, chalk: u8| ((u16::from(c) * 2 + u16::from(chalk) * 3) / 5) as u8;
    let name = [pale(r, CHALK.r()), pale(g, CHALK.g()), pale(b, CHALK.b()), 255];
    let (_, names) = overlay_colors(name, cfg.map_grid_opacity, GRID_OPACITY, 2.5);
    (lines, names)
}

/// The range rings and their distances.
fn ring_colors(cfg: &Settings) -> (Color32, Color32) {
    overlay_colors(cfg.map_rings_color, cfg.map_rings_opacity, RINGS_OPACITY, 3.0)
}

/// `color` with its opacity scaled by `k`.
fn faded(color: Color32, k: f32) -> Color32 {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, (a as f32 * k.clamp(0.0, 1.0)).round() as u8)
}

/// Where a block stands against your height.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum Level {
    Below,
    /// Under your feet by less than `FLOOR_MARGIN`: the floor of your level,
    /// drawn with it.
    Floor,
    Here,
    Above,
    /// Past the band: another level, not drawn.
    Hidden,
}

/// `bottom` and `top` of a block against `z`, the avatar's height.
pub(crate) fn level(bottom: f32, top: f32, z: f32, band: f32, margin: f32) -> Level {
    if bottom > z + band || top < z - band {
        Level::Hidden
    } else if bottom > z + HEAD {
        Level::Above
    } else if top < z - FEET - margin {
        Level::Below
    } else if top < z - FEET {
        Level::Floor
    } else {
        Level::Here
    }
}

/// One block seen from above: the outline of its box, in global metres,
/// and its height span (region metres).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Block {
    pose: PrimBox,
    tree: bool,
    solid: bool,
    pub outline: Vec<[f64; 2]>,
    pub bottom: f32,
    pub top: f32,
    pub side: f32,
    area: f32,
    /// The terrain under the middle of the block, when it is known.
    ground: Option<f32>,
}

/// Keep the last confirmed surface through a jump. Long falls and flight
/// return to avatar height until a nearby support is confirmed again.
fn floor_reference(previous: Option<f32>, contact: Option<f32>, feet: f32, free: bool) -> Option<f32> {
    if free {
        None
    } else {
        contact.or(previous.filter(|h| (feet - h).abs() <= CUTAWAY_HEIGHT))
    }
}

/// Region-space box used for vertical ray hits and horizontal roof cuts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct PrimBox {
    center: Vec3,
    rotation: Quat,
    size: Vec3,
}

impl PrimBox {
    fn vertical_span(self, at: Vec3) -> Option<(f32, f32)> {
        let inv = self.rotation.conjugate();
        let start = inv * (at - self.center);
        let dir = inv * Vec3::Z;
        let half = self.size * 0.5;
        let (mut low, mut high) = (f32::NEG_INFINITY, f32::INFINITY);
        for axis in 0..3 {
            if dir[axis].abs() < 1e-6 {
                if start[axis].abs() > half[axis] {
                    return None;
                }
            } else {
                let a = (-half[axis] - start[axis]) / dir[axis];
                let b = (half[axis] - start[axis]) / dir[axis];
                low = low.max(a.min(b));
                high = high.min(a.max(b));
            }
        }
        (low <= high).then_some((at.z + low, at.z + high))
    }
}

/// The box of a prim (`scale`, turned by `rotation` around `position`) seen
/// from above: its outline (render metres) and its lowest and highest point.
pub(crate) fn footprint(position: Vec3, rotation: Quat, scale: Vec3) -> (Vec<[f64; 2]>, f32, f32) {
    let mut points = Vec::with_capacity(8);
    let (mut bottom, mut top) = (f32::MAX, f32::MIN);
    for corner in 0..8 {
        let unit = Vec3::new(
            if corner & 1 == 0 { -0.5 } else { 0.5 },
            if corner & 2 == 0 { -0.5 } else { 0.5 },
            if corner & 4 == 0 { -0.5 } else { 0.5 },
        );
        let p = position + rotation * (unit * scale);
        bottom = bottom.min(p.z);
        top = top.max(p.z);
        points.push([p.x as f64, p.y as f64]);
    }
    (convex_hull(points), bottom, top)
}

/// The convex outline of `points`, counter-clockwise (Andrew's monotone chain).
pub(crate) fn convex_hull(mut points: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    points.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6);
    if points.len() < 3 {
        return points;
    }
    let cross = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let mut hull: Vec<[f64; 2]> = Vec::with_capacity(points.len() * 2);
    for pass in 0..2 {
        let start = hull.len();
        let iter: Box<dyn Iterator<Item = &[f64; 2]>> = if pass == 0 {
            Box::new(points.iter())
        } else {
            Box::new(points.iter().rev())
        };
        for &p in iter {
            while hull.len() >= start + 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 1e-9 {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    hull
}

fn area(outline: &[[f64; 2]]) -> f32 {
    let n = outline.len();
    let twice: f64 = (0..n)
        .map(|i| {
            let (a, b) = (outline[i], outline[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    (twice.abs() * 0.5) as f32
}

/// The column letters of a grid cell: A to Z, then AA, AB…
pub(crate) fn column_letters(mut column: usize) -> String {
    let mut out = Vec::new();
    loop {
        out.push(b'A' + (column % 26) as u8);
        if column < 26 {
            break;
        }
        column = column / 26 - 1;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// The name of the cell at `local` (region metres) in a region `size_y`
/// metres deep: columns from the west (A), rows from the north (1), so that
/// it reads like a printed map.
pub(crate) fn cell_name(local_x: f32, local_y: f32, size_y: u32) -> String {
    let rows = (size_y as f64 / CELL).ceil().max(1.0) as usize;
    let column = (local_x.max(0.0) as f64 / CELL) as usize;
    let from_south = ((local_y.max(0.0) as f64 / CELL) as usize).min(rows - 1);
    format!("{}{}", column_letters(column), rows - from_south)
}

/// A death seen in Combat: its place stays a danger zone for a while.
#[derive(Clone, Debug)]
pub(crate) struct Danger {
    /// Global metres.
    pub position: [f64; 3],
    pub at: Instant,
}

/// After a Combat death: the place where `target` stood becomes a danger
/// zone, when the viewer sees that avatar.
pub(crate) fn mark_danger(cfg: &mut Settings, world: &World, target: Uuid, now: Instant) {
    let Some((_, pos, _)) = crate::ui::minimap::avatars(world).0.into_iter().find(|(id, _, _)| *id == target) else {
        return;
    };
    let (x, y) = crate::ui::minimap::to_global(world, pos);
    prune_danger(&mut cfg.session.danger, now);
    cfg.session.danger.push(Danger {
        position: [x, y, pos.z as f64],
        at: now,
    });
}

fn prune_danger(danger: &mut Vec<Danger>, now: Instant) {
    danger.retain(|d| now.duration_since(d.at).as_secs_f32() < DANGER_SECONDS);
    // a long fight keeps the newest
    let extra = danger.len().saturating_sub(64);
    danger.drain(..extra);
}

/// The blocks around the map, gathered twice a second (the world's
/// objects move little between two looks).
#[derive(Default)]
pub(crate) struct Cache {
    blocks: Vec<Block>,
    support: Option<f32>,
    region: Option<u64>,
    slice: f32,
    last_position: Option<Vec3>,
    built: Option<Instant>,
    center: (f64, f64),
    half_m: f64,
    z: f32,
    /// This frame's pins, drawn on the bezel by `over`.
    pins: Vec<Pin>,
    /// This frame's places of you and the contacts with their tags, which
    /// the ping names keep clear of.
    taken: Vec<Rect>,
}

impl Cache {
    /// An avatar of your sim past the edge of the disc: a pin on the bezel
    /// at its bearing, `distance` metres away.
    pub(crate) fn pin(&mut self, dir: Vec2, color: Color32, distance: f32, place: bool) {
        self.pins.push(Pin {
            dir,
            color,
            distance,
            place,
        });
    }

    /// A place a ping name must not cover (a contact and its tag, you).
    pub(crate) fn take(&mut self, area: Rect) {
        self.taken.push(area);
    }

    /// The ping names of this frame, kept inside `disc` and off what was
    /// taken.
    pub(crate) fn ping_names(&mut self, disc: (Pos2, f32)) -> PingNames<'_> {
        PingNames {
            disc,
            taken: &mut self.taken,
        }
    }

    fn refresh(&mut self, world: &World, center: (f64, f64), half_m: f64, z: f32, band: f32, now: Instant) {
        let stale = self.built.is_none_or(|t| now.duration_since(t) >= REFRESH)
            || (self.center.0 - center.0).hypot(self.center.1 - center.1) > RECENTER_M
            || half_m > self.half_m
            || (z - self.z).abs() > band * 0.5;
        if !stale {
            return;
        }
        let reach = half_m * 1.25 + 16.0;
        self.blocks = gather(world, center, reach, z, band + MARKER_REACH);
        self.built = Some(now);
        self.center = center;
        self.half_m = reach;
        self.z = z;
    }

    /// The radar's ground, under the prims.
    pub(crate) fn ground(&self, painter: &egui::Painter, view: &View, rect: Rect, world: &World, cfg: &Settings) {
        paint_ground(
            painter,
            view,
            rect,
            main_bounds(world).filter(|_| cfg.map_clear_outside),
            background_opacity(cfg),
        );
    }

    /// Under the avatars: the ground, the grid, the blocks of your level and
    /// the danger zones.
    pub(crate) fn under(&mut self, painter: &egui::Painter, view: &View, rect: Rect, world: &World, cfg: &mut Settings, now: Instant) {
        self.pins.clear();
        self.taken.clear();
        // the disc only: past it the world shows through
        let (c, radius) = (view.center, radar_radius(rect));
        let agent = world.agent.position;
        if self.region != world.main_region || self.last_position.is_some_and(|p| p.distance(agent) > CUTAWAY_HEIGHT) {
            self.support = None;
            self.built = None;
        }
        self.region = world.main_region;
        self.last_position = Some(agent);
        let band = band(cfg);
        let half_m = (rect.width().hypot(rect.height()) * 0.5 / view.ppm.max(1e-3)) as f64;
        self.refresh(world, view.to_global(rect.center()), half_m, agent.z, band, now);

        let avatar = world.objects.index_of_uuid(&world.agent_id).and_then(|i| world.objects.get(i));
        let half_height = avatar.map(|o| o.scale.z * 0.5).filter(|h| h.is_finite() && *h > 0.0).unwrap_or(0.9);
        let reported = world.agent.server_pos;
        let feet = reported.z - half_height;
        let near_feet = |h: &f32| (feet - *h).abs() <= SUPPORT_TOLERANCE;
        let terrain = world.ground_height(reported);
        let contact = avatar
            .and_then(|o| o.foot_plane)
            .filter(|p| p.is_finite() && p.z > 0.1)
            .map(|p| (p.w - p.x * reported.x - p.y * reported.y) / p.z)
            .filter(near_feet);
        let floor = contact.or_else(|| terrain.filter(near_feet)).or_else(|| {
            self.blocks
                .iter()
                .filter(|b| !b.tree && b.bottom <= feet + SUPPORT_TOLERANCE && b.top >= feet - SUPPORT_TOLERANCE)
                .filter_map(|b| b.pose.vertical_span(reported).map(|(_, high)| high))
                .filter(near_feet)
                .max_by(f32::total_cmp)
        });
        self.support = floor_reference(self.support, floor, feet, world.agent.flying || world.agent.is_sitting());
        let z = self.support.map_or(agent.z, |floor| floor + half_height);
        self.slice = z;
        for b in self.blocks.iter().filter(|b| b.tree && b.bottom <= z + band && b.top >= z - band) {
            let (x, y) = crate::ui::minimap::to_global(world, b.pose.center);
            let at = view.to_screen(x, y);
            if at.distance(c) <= radius - 4.0 {
                painter.circle_filled(at, 3.0, LOW_FILL);
                painter.circle_stroke(at, 3.0, Stroke::new(1.0, BLOCK_EDGE));
            }
        }
        if cfg.map_grid {
            grid(painter, view, rect, world, grid_colors(cfg));
        }
        if cfg.map_rings {
            range_rings(painter, view, rect, ring_colors(cfg));
        }
        prune_danger(&mut cfg.session.danger, now);
        for d in &cfg.session.danger {
            let fade = 1.0 - now.duration_since(d.at).as_secs_f32() / DANGER_SECONDS;
            danger_zone(
                painter,
                view.to_screen(d.position[0], d.position[1]),
                DANGER_RADIUS_M * view.ppm,
                fade,
                (c, radius),
            );
        }
    }

    /// Over everything: the bezel round the disc and its pins, then, at the
    /// bottom of the disc, your cell with the radar's range and the markers
    /// of the other levels. Nothing is drawn past the bezel.
    pub(crate) fn over(&self, painter: &egui::Painter, view: &View, rect: Rect, world: &World, cfg: &Settings) {
        bezel(painter, view, rect);
        let (c, radius) = (view.center, radar_radius(rect));
        let font = FontId::proportional(9.0);
        // avatars first: a distance that would cover another one is left out
        let mut labels: Vec<Rect> = Vec::new();
        for pin in self.pins.iter().filter(|p| !p.place).chain(self.pins.iter().filter(|p| p.place)) {
            let n = vec2(-pin.dir.y, pin.dir.x);
            if pin.place {
                // a place: a hollow diamond on the bezel
                let mid = c + pin.dir * (radius + 4.0);
                let diamond = vec![mid + pin.dir * 5.5, mid + n * 4.5, mid - pin.dir * 5.5, mid - n * 4.5];
                painter.add(Shape::convex_polygon(diamond.clone(), OUTLINE, Stroke::NONE));
                painter.add(Shape::closed_line(diamond, Stroke::new(2.0, pin.color)));
            } else {
                // an avatar: a solid triangle pointing out
                let tip = c + pin.dir * (radius + 9.0);
                let base = c + pin.dir * (radius - 1.0);
                let tri = vec![tip, base + n * 5.0, base - n * 5.0];
                painter.add(Shape::convex_polygon(tri, pin.color, Stroke::new(1.0, OUTLINE)));
            }
            let text = tr!("tactical-map-meters", value = format!("{:.0}", pin.distance));
            let at = c + pin.dir * (radius - 11.0);
            let size = painter.layout_no_wrap(text.clone(), font.clone(), pin.color).size();
            let label = Rect::from_center_size(at, size);
            if labels.iter().any(|l| l.intersects(label)) {
                continue;
            }
            labels.push(label);
            painter.text(at + vec2(1.0, 1.0), Align2::CENTER_CENTER, &text, font.clone(), OUTLINE);
            painter.text(at, Align2::CENTER_CENTER, &text, font.clone(), pin.color);
        }

        let mut me = world.agent.position;
        me.z = self.slice;
        let size_y = world
            .main_region
            .and_then(|h| world.regions.get(&h))
            .map_or(256, |r| r.heightmap.size_y.max(256));
        let small = FontId::proportional(10.0);
        let range = tr!("tactical-map-meters", value = format!("{:.0}", radius / view.ppm.max(1e-3)));
        let mut line = format!("{} · {range}", cell_name(me.x, me.y, size_y));
        // the other levels on the same chip: one line, not a stack
        let band = band(cfg);
        let (mut above, mut below) = (None::<f32>, None::<f32>);
        for b in self.blocks.iter().filter(|b| !b.tree && b.side >= BUILD_SIDE) {
            if level(b.bottom, b.top, me.z, band, FLOOR_MARGIN) != Level::Hidden {
                continue;
            }
            if b.bottom > me.z {
                above = Some(above.map_or(b.bottom - me.z, |a| a.min(b.bottom - me.z)));
            } else {
                below = Some(below.map_or(me.z - b.top, |a| a.min(me.z - b.top)));
            }
        }
        if !cfg.map_levels {
            (above, below) = (None, None);
        }
        if let Some(d) = above {
            line.push_str("   ");
            line.push_str(&tr!("tactical-map-build-up", distance = format!("{d:.0}")));
        }
        if let Some(d) = below {
            line.push_str("   ");
            line.push_str(&tr!("tactical-map-build-down", distance = format!("{d:.0}")));
        }
        chip(painter, pos2(c.x, c.y + radius - 4.0), &line, CHALK, &small);
    }
}

/// Whether every face of an object is see-through (alpha under 5%): a
/// hidden trigger or an invisible wall is nothing to hide behind or see.
/// An object whose faces are not known yet counts as visible.
pub(crate) fn invisible(te: Option<&aurora_prim::te::TextureEntry>) -> bool {
    te.is_some_and(|te| te.faces.iter().all(|f| f.color[3] < 0.05))
}

/// The radar's ground at `opacity`: the whole disc, or only the part of it
/// over your sim (`sim`, from `main_bounds`) so the world shows through
/// past its edge.
fn paint_ground(painter: &egui::Painter, view: &View, rect: Rect, sim: Option<[f64; 4]>, opacity: f32) {
    let (c, radius) = (view.center, radar_radius(rect));
    let ground = faded(GROUND, opacity);
    let Some([x, y, w, d]) = sim else {
        painter.circle_filled(c, radius, ground);
        return;
    };
    let corners = [(x, y), (x + w, y), (x + w, y + d), (x, y + d)].map(|(gx, gy)| view.to_screen(gx, gy));
    let part = clip_to_disc(corners.to_vec(), c, radius);
    if part.len() >= 3 {
        painter.add(Shape::convex_polygon(part, ground, Stroke::NONE));
    }
}

/// The blocks within `reach` metres of `center` and `vertical` metres of
/// `z`, the biggest first, as many as the map draws.
fn gather(world: &World, center: (f64, f64), reach: f64, z: f32, vertical: f32) -> Vec<Block> {
    let mut blocks = Vec::new();
    let Some((ox, oy)) = world.main_origin() else {
        return blocks;
    };
    for (_, o) in world.objects.iter() {
        // the sim you are on only
        if Some(o.key.region) != world.main_region {
            continue;
        }
        let tree = world.objects.minimap_tree_names.get(&o.full_id) == Some(&true);
        if o.pcode != aurora_prim::params::LL_PCODE_VOLUME || !tree && o.update_flags & (FLAGS_PHANTOM | FLAGS_TEMPORARY_ON_REZ) != 0 {
            continue;
        }
        if !tree && o.scale.max_element() < MIN_SIDE || !o.scale.is_finite() {
            continue;
        }
        if !tree && invisible(o.te.as_deref()) {
            continue;
        }
        // children follow their root; attachments and seated objects are left out
        let (mut position, mut rotation) = (o.position, o.rotation);
        if o.parent_id != 0 {
            let Some(par) = world.objects.parent_of(o).and_then(|i| world.objects.get(i)) else {
                continue;
            };
            if par.is_avatar() || par.parent_id != 0 {
                continue;
            }
            position = par.position + par.rotation * o.position;
            rotation = par.rotation * o.rotation;
        }
        let Some(off) = world.region_offset(o.key.region) else {
            continue;
        };
        let position = position + off;
        let radius = o.scale.length() * 0.5;
        if (position.z - z).abs() > vertical + radius {
            continue;
        }
        let (gx, gy) = (ox as f64 + position.x as f64, oy as f64 + position.y as f64);
        if (gx - center.0).abs() > reach + radius as f64 || (gy - center.1).abs() > reach + radius as f64 {
            continue;
        }
        let ground = world.ground_height(position);
        let (outline, bottom, top) = footprint(position, rotation, o.scale);
        if outline.len() < 3 {
            continue;
        }
        let outline: Vec<[f64; 2]> = outline.into_iter().map(|p| [p[0] + ox as f64, p[1] + oy as f64]).collect();
        let area = area(&outline);
        blocks.push(Block {
            outline,
            bottom,
            top,
            pose: PrimBox {
                center: position,
                rotation,
                size: o.scale,
            },
            tree,
            solid: o.update_flags & (FLAGS_PHANTOM | FLAGS_TEMPORARY_ON_REZ) == 0 && o.scale.max_element() >= MIN_SIDE,
            side: o.scale.max_element(),
            area,
            ground,
        });
    }
    let keep = |b: &Block| b.tree || b.pose.vertical_span(world.agent.position).is_some();
    blocks.sort_by_cached_key(|b| !keep(b));
    let priority = blocks.partition_point(keep);
    blocks[priority..].sort_by(|a, b| b.area.total_cmp(&a.area));
    blocks.truncate(MAX_BLOCKS.max(priority));
    blocks
}

/// The direction on screen of the bearing `angle` (radians from the east,
/// counter-clockwise), however the map is turned.
fn screen_dir(view: &View, angle: f32) -> Vec2 {
    let (x, y) = view.origin;
    let d = view.to_screen(x + angle.cos() as f64, y + angle.sin() as f64) - view.to_screen(x, y);
    if d.length() > 1e-6 { d.normalized() } else { vec2(0.0, -1.0) }
}

/// The radar's range rings, at a third and two thirds of the disc, with
/// their distance, and its crosshair, in the colours of `ring_colors`.
fn range_rings(painter: &egui::Painter, view: &View, rect: Rect, (lines, words): (Color32, Color32)) {
    let (c, radius) = (view.center, radar_radius(rect));
    let stroke = Stroke::new(1.0, lines);
    painter.line_segment([c - vec2(radius, 0.0), c + vec2(radius, 0.0)], stroke);
    painter.line_segment([c - vec2(0.0, radius), c + vec2(0.0, radius)], stroke);
    let font = FontId::proportional(9.0);
    for k in [1.0, 2.0] {
        let r = radius * k / 3.0;
        painter.circle_stroke(c, r, stroke);
        let metres = r / view.ppm.max(1e-3);
        let text = tr!("tactical-map-meters", value = format!("{metres:.0}"));
        painter.text(c + vec2(3.0, -r - 1.0), Align2::LEFT_BOTTOM, text, font.clone(), words);
    }
}

/// The bezel round the disc, the one band the radar darkens past it, and
/// the compass on it: a tick every 10°, a longer one every 45°, N E S W
/// turned with the map.
fn bezel(painter: &egui::Painter, view: &View, rect: Rect) {
    let (c, radius) = (view.center, radar_radius(rect));
    let outer = radius + BEZEL_W;
    let steps = 96;
    let mut mesh = egui::Mesh::default();
    for i in 0..=steps {
        let a = i as f32 / steps as f32 * std::f32::consts::TAU;
        let u = vec2(a.cos(), a.sin());
        mesh.colored_vertex(c + u * radius, BEZEL);
        mesh.colored_vertex(c + u * outer, BEZEL);
    }
    for i in 0..steps as u32 {
        let k = i * 2;
        mesh.add_triangle(k, k + 1, k + 3);
        mesh.add_triangle(k, k + 3, k + 2);
    }
    painter.add(Shape::mesh(mesh));
    painter.circle_stroke(c, radius, Stroke::new(1.5, COPPER));
    painter.circle_stroke(c, outer, Stroke::new(1.0, COPPER.gamma_multiply(0.5)));
    for deg in (0..360).step_by(10) {
        let u = screen_dir(view, (deg as f32).to_radians());
        let long = deg % 45 == 0;
        let len = if long { 7.0 } else { 3.5 };
        let stroke = Stroke::new(if long { 1.5 } else { 1.0 }, CHALK.gamma_multiply(if long { 0.8 } else { 0.4 }));
        painter.line_segment([c + u * (radius + 1.0), c + u * (radius + 1.0 + len)], stroke);
    }
    let font = FontId::proportional(10.0);
    for (key, deg) in [
        ("map-dir-e", 0.0f32),
        ("map-dir-n", 90.0),
        ("map-dir-w", 180.0),
        ("map-dir-s", 270.0),
    ] {
        let u = screen_dir(view, deg.to_radians());
        let color = if key == "map-dir-n" { APRICOT } else { CHALK };
        let label = match key {
            "map-dir-e" => tr!("map-dir-e"),
            "map-dir-n" => tr!("map-dir-n"),
            "map-dir-w" => tr!("map-dir-w"),
            _ => tr!("map-dir-s"),
        };
        let at = c + u * (radius + BEZEL_W * 0.5);
        painter.circle_filled(at, 6.5, BEZEL);
        painter.text(at, Align2::CENTER_CENTER, label, font.clone(), color);
    }
}

/// The segment `a`–`b` cut to the disc of `c` and `r`, if any of it lies
/// inside.
pub(crate) fn clip_segment(c: Pos2, r: f32, a: Pos2, b: Pos2) -> Option<[Pos2; 2]> {
    let d = b - a;
    let f = a - c;
    let qa = d.dot(d);
    if qa < 1e-9 {
        return (f.length() <= r).then_some([a, b]);
    }
    let qb = 2.0 * f.dot(d);
    let qc = f.dot(f) - r * r;
    let disc = qb * qb - 4.0 * qa * qc;
    if disc <= 0.0 {
        return None;
    }
    let root = disc.sqrt();
    let t0 = ((-qb - root) / (2.0 * qa)).max(0.0);
    let t1 = ((-qb + root) / (2.0 * qa)).min(1.0);
    (t0 < t1).then(|| [a + d * t0, a + d * t1])
}

/// The disc of `c` and `r` as a polygon fine enough for the map (64 sides),
/// counter-clockwise on screen.
fn disc_polygon(c: Pos2, r: f32) -> Vec<Pos2> {
    (0..64)
        .map(|i| {
            let a = -(i as f32) / 64.0 * std::f32::consts::TAU;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect()
}

/// A convex outline cut to the disc of `c` and `r` (Sutherland–Hodgman
/// against `disc_polygon`); empty when it lies outside.
pub(crate) fn clip_to_disc(points: Vec<Pos2>, c: Pos2, r: f32) -> Vec<Pos2> {
    if points.iter().all(|p| p.distance(c) <= r) {
        return points;
    }
    let edges = disc_polygon(c, r);
    // inside: on the same side of each edge as the centre
    let side = |a: Pos2, b: Pos2, p: Pos2| (b - a).x * (p - a).y - (b - a).y * (p - a).x;
    let mut out = points;
    for i in 0..edges.len() {
        let (a, b) = (edges[i], edges[(i + 1) % edges.len()]);
        let centre = side(a, b, c).signum();
        let input = std::mem::take(&mut out);
        let n = input.len();
        for j in 0..n {
            let (p, q) = (input[j], input[(j + 1) % n]);
            let (sp, sq) = (side(a, b, p) * centre, side(a, b, q) * centre);
            if sp >= 0.0 {
                out.push(p);
            }
            if (sp >= 0.0) != (sq >= 0.0) {
                let t = sp / (sp - sq);
                out.push(p + (q - p) * t);
            }
        }
        if out.is_empty() {
            break;
        }
    }
    out
}

/// The lettered grid of the sim you are on, cut to the disc and laid over the
/// blocks, and the cell names in the middle of the cells big enough to
/// hold them (at the default zoom too), in the colours of `grid_colors`.
fn grid(painter: &egui::Painter, view: &View, rect: Rect, world: &World, (lines, names): (Color32, Color32)) {
    let px = (CELL as f32) * view.ppm;
    if px < 10.0 {
        return;
    }
    let (disc_c, disc_r) = (view.center, radar_radius(rect));
    let stroke = Stroke::new(1.0, lines);
    let font = FontId::proportional((px * 0.34).clamp(8.0, 11.0));
    let line = |a: Pos2, b: Pos2| {
        if let Some(seg) = clip_segment(disc_c, disc_r, a, b) {
            painter.line_segment(seg, stroke);
        }
    };
    for r in world.regions.values().filter(|r| Some(r.handle) == world.main_region) {
        let (ox, oy) = aurora_net::handle_to_origin(r.handle);
        let (w, h) = (r.heightmap.size_x.max(256) as f64, r.heightmap.size_y.max(256) as f64);
        let (ox, oy) = (ox as f64, oy as f64);
        let bounds = Rect::from_points(&[
            view.to_screen(ox, oy),
            view.to_screen(ox + w, oy),
            view.to_screen(ox + w, oy + h),
            view.to_screen(ox, oy + h),
        ]);
        if !bounds.intersects(rect) {
            continue;
        }
        let (cols, rows) = ((w / CELL).ceil() as usize, (h / CELL).ceil() as usize);
        for c in 0..=cols {
            let x = ox + (c as f64 * CELL).min(w);
            line(view.to_screen(x, oy), view.to_screen(x, oy + h));
        }
        for row in 0..=rows {
            let y = oy + (row as f64 * CELL).min(h);
            line(view.to_screen(ox, y), view.to_screen(ox + w, y));
        }
        if px < 20.0 {
            continue;
        }
        for c in 0..cols {
            for row in 0..rows {
                let x = ox + (c as f64 + 0.5) * CELL;
                let y = oy + ((row as f64 + 0.5) * CELL).min(h);
                let at = view.to_screen(x, y);
                if at.distance(disc_c) > disc_r - 8.0 {
                    continue;
                }
                let name = format!("{}{}", column_letters(c), rows - row);
                painter.text(at, Align2::CENTER_CENTER, name, font.clone(), names);
            }
        }
    }
}

/// A hatched, fading disk where someone died, cut to the radar's `disc`.
fn danger_zone(painter: &egui::Painter, c: Pos2, r: f32, fade: f32, disc: (Pos2, f32)) {
    let r = r.max(10.0);
    if c.distance(disc.0) > r + disc.1 {
        return;
    }
    let fade = fade.clamp(0.0, 1.0);
    let fill = clip_to_disc(disc_polygon(c, r), disc.0, disc.1);
    if fill.len() >= 3 {
        painter.add(Shape::convex_polygon(fill, HOSTILE.gamma_multiply(0.12 * fade), Stroke::NONE));
    }
    let hatch = Stroke::new(1.5, HOSTILE.gamma_multiply(0.45 * fade));
    let step = 7.0;
    let (dir, normal) = (vec2(1.0, -1.0).normalized(), vec2(1.0, 1.0).normalized());
    let mut d = -r + step * 0.5;
    while d < r {
        let half = (r * r - d * d).max(0.0).sqrt();
        let mid = c + normal * d;
        if let Some(seg) = clip_segment(disc.0, disc.1, mid - dir * half, mid + dir * half) {
            painter.line_segment(seg, hatch);
        }
        d += step;
    }
    // the dashed edge, in the runs that lie inside the disc
    let ring: Vec<Pos2> = (0..=48)
        .map(|i| {
            let a = i as f32 / 48.0 * std::f32::consts::TAU;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    let edge = Stroke::new(1.2, HOSTILE.gamma_multiply(fade));
    let mut run: Vec<Pos2> = Vec::new();
    for p in ring {
        if p.distance(disc.0) <= disc.1 {
            run.push(p);
        } else if run.len() > 1 {
            painter.extend(Shape::dashed_line(&std::mem::take(&mut run), edge, 4.0, 3.0));
        } else {
            run.clear();
        }
    }
    if run.len() > 1 {
        painter.extend(Shape::dashed_line(&run, edge, 4.0, 3.0));
    }
}

/// Whether the pointer at `at` is over the radar (its disc or its bezel)
/// in `rect`: past it, the transparent corners take no click, wheel or
/// tooltip.
pub(crate) fn on_disc(rect: Rect, at: Pos2) -> bool {
    at.distance(rect.center()) <= radar_radius(rect) + BEZEL_W
}

/// Cut to the disc of `c` and `r` every shape painted on `painter`'s layer
/// since `from` (`painter_len`): the contacts, the Combat markers and pings,
/// their labels and the tracking beacon, so that nothing shows past the
/// radar. A shape wholly inside is kept as it is, one wholly outside goes;
/// the others are tessellated and their triangles cut, except text, which
/// goes rather than being sliced.
pub(crate) fn clip_painted(painter: &egui::Painter, from: usize, c: Pos2, r: f32) {
    let ctx = painter.ctx();
    let font_size = ctx.fonts(|f| f.font_image_size());
    let options = ctx.tessellation_options(|o| *o);
    let mut tess = egui::epaint::Tessellator::new(ctx.pixels_per_point(), options, font_size, Vec::new());
    let layer = painter.layer_id();
    ctx.graphics_mut(|g| {
        let list = g.entry(layer);
        for idx in from..list.next_idx().0 {
            list.mutate_shape(egui::layers::ShapeIdx(idx), |clipped| {
                let shape = std::mem::replace(&mut clipped.shape, Shape::Noop);
                clipped.shape = clip_shape(&mut tess, shape, c, r);
            });
        }
    });
}

/// The length of `painter`'s layer: what `clip_painted` starts from.
pub(crate) fn painter_len(painter: &egui::Painter) -> usize {
    painter.ctx().graphics_mut(|g| g.entry(painter.layer_id()).next_idx().0)
}

fn clip_shape(tess: &mut egui::epaint::Tessellator, shape: Shape, c: Pos2, r: f32) -> Shape {
    match shape {
        Shape::Noop | Shape::Callback(_) => shape,
        Shape::Vec(shapes) => Shape::Vec(shapes.into_iter().map(|s| clip_shape(tess, s, c, r)).collect()),
        Shape::Mesh(mesh) => {
            let bounds = mesh.calc_bounds();
            let corners = [bounds.left_top(), bounds.right_top(), bounds.right_bottom(), bounds.left_bottom()];
            if !mesh.is_empty() && corners.iter().all(|p| p.distance(c) <= r) {
                return Shape::Mesh(mesh);
            }
            if mesh.is_empty() || bounds.distance_to_pos(c) > r {
                return Shape::Noop;
            }
            Shape::mesh(clip_mesh(&mesh, c, r))
        }
        shape => {
            let bounds = shape.visual_bounding_rect();
            if !bounds.is_finite() || bounds.is_negative() {
                return shape;
            }
            let corners = [bounds.left_top(), bounds.right_top(), bounds.right_bottom(), bounds.left_bottom()];
            if corners.iter().all(|p| p.distance(c) <= r) {
                return shape;
            }
            if bounds.distance_to_pos(c) > r || matches!(shape, Shape::Text(_)) {
                return Shape::Noop;
            }
            let mut mesh = egui::epaint::Mesh::default();
            tess.tessellate_shape(shape, &mut mesh);
            Shape::mesh(clip_mesh(&mesh, c, r))
        }
    }
}

/// The triangles of `mesh` cut to the disc of `c` and `r`, their texture
/// coordinates and colours carried along the cuts.
pub(crate) fn clip_mesh(mesh: &egui::epaint::Mesh, c: Pos2, r: f32) -> egui::epaint::Mesh {
    use egui::epaint::Vertex;
    let mut out = egui::epaint::Mesh::with_texture(mesh.texture_id);
    let edges = disc_polygon(c, r);
    let side = |a: Pos2, b: Pos2, p: Pos2| (b - a).x * (p - a).y - (b - a).y * (p - a).x;
    let lerp = |p: &Vertex, q: &Vertex, t: f32| {
        let ch = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Vertex {
            pos: p.pos + (q.pos - p.pos) * t,
            uv: p.uv + (q.uv - p.uv) * t,
            color: Color32::from_rgba_premultiplied(
                ch(p.color.r(), q.color.r()),
                ch(p.color.g(), q.color.g()),
                ch(p.color.b(), q.color.b()),
                ch(p.color.a(), q.color.a()),
            ),
        }
    };
    let r2 = r * r;
    let inside = |p: Pos2| (p - c).length_sq() <= r2;
    for tri in mesh.indices.as_chunks::<3>().0 {
        // (the radar's prims are tens of thousands of triangles, cut at
        // every frame it turns: no allocation for the ones that need no cut)
        let (Some(a), Some(b), Some(d)) = (
            mesh.vertices.get(tri[0] as usize),
            mesh.vertices.get(tri[1] as usize),
            mesh.vertices.get(tri[2] as usize),
        ) else {
            continue;
        };
        if inside(a.pos) && inside(b.pos) && inside(d.pos) {
            let base = out.vertices.len() as u32;
            out.vertices.extend([*a, *b, *d]);
            out.indices.extend([base, base + 1, base + 2]);
            continue;
        }
        // wholly past one side of the disc's square: nothing of it shows
        let (lo, hi) = (a.pos.min(b.pos).min(d.pos), a.pos.max(b.pos).max(d.pos));
        if hi.x < c.x - r || lo.x > c.x + r || hi.y < c.y - r || lo.y > c.y + r {
            continue;
        }
        let vs = vec![*a, *b, *d];
        let mut poly = vs;
        for i in 0..edges.len() {
            let (a, b) = (edges[i], edges[(i + 1) % edges.len()]);
            let centre = side(a, b, c).signum();
            let input = std::mem::take(&mut poly);
            let n = input.len();
            for j in 0..n {
                let (p, q) = (&input[j], &input[(j + 1) % n]);
                let (sp, sq) = (side(a, b, p.pos) * centre, side(a, b, q.pos) * centre);
                if sp >= 0.0 {
                    poly.push(*p);
                }
                if (sp >= 0.0) != (sq >= 0.0) {
                    poly.push(lerp(p, q, sp / (sp - sq)));
                }
            }
            if poly.len() < 3 {
                break;
            }
        }
        if poly.len() < 3 {
            continue;
        }
        let base = out.vertices.len() as u32;
        for k in 1..poly.len() as u32 - 1 {
            out.indices.extend([base, base + k, base + k + 1]);
        }
        out.vertices.extend(poly);
    }
    out
}

/// The window behind the radar: nothing past the disc, so that the world
/// shows round it (no fill, no shadow, no border).
pub(crate) fn frame(frame: egui::Frame) -> egui::Frame {
    frame.fill(Color32::TRANSPARENT).shadow(egui::Shadow::NONE).stroke(Stroke::NONE)
}

/// A label on a dark plate, the middle of its bottom edge at `at`.
fn chip(painter: &egui::Painter, at: Pos2, text: &str, color: Color32, font: &FontId) -> Rect {
    let galley = painter.layout_no_wrap(text.to_owned(), font.clone(), color);
    let size = galley.size() + vec2(10.0, 4.0);
    let rect = Rect::from_min_size(at - vec2(size.x * 0.5, size.y), size);
    painter.rect_filled(rect, 0.0, PLATE);
    painter.galley(rect.min + vec2(5.0, 2.0), galley, color);
    rect
}

/// A height difference as the map writes it: "+312 m", "-40 m".
pub(crate) fn height_text(dz: f32) -> String {
    let sign = if dz >= 0.0 { "+" } else { "-" };
    tr!("tactical-map-meters", value = format!("{sign}{:.0}", dz.abs()))
}

/// An avatar on the tactical map: a square in `color` (the colour of its
/// class, `sides::Sides`), a dark edge, a tag beside it. Past the level band it is
/// hollow and its tag ends with its height difference; within the band, a
/// small arrow says when it stands well above or below you.
pub(crate) fn contact(painter: &egui::Painter, at: Pos2, r: f32, color: Color32, dz: Option<f32>, band: f32, tag: &str) -> Rect {
    let s = r.clamp(3.5, 9.0);
    let square = Rect::from_center_size(at, vec2(s * 2.0, s * 2.0));
    let off_level = dz.is_some_and(|dz| dz.abs() > band);
    if off_level {
        painter.rect_stroke(square, 0.0, Stroke::new(2.0, color), egui::StrokeKind::Inside);
    } else {
        painter.rect_filled(square.expand(1.0), 0.0, OUTLINE);
        painter.rect_filled(square, 0.0, color);
        if let Some(dz) = dz.filter(|dz| dz.abs() > 3.0) {
            let (tip, base) = if dz > 0.0 { (-1.0, 1.0) } else { (1.0, -1.0) };
            let x = square.right() + 4.0;
            let tri = vec![
                pos2(x, at.y + tip * 4.0),
                pos2(x + 3.5, at.y + base * 2.0),
                pos2(x - 3.5, at.y + base * 2.0),
            ];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
        }
    }
    let mut label = tag.to_owned();
    if let Some(dz) = dz.filter(|_| off_level) {
        if !label.is_empty() {
            label.push(' ');
        }
        label.push_str(&height_text(dz));
    }
    let mut area = square.expand(1.0);
    if !label.is_empty() {
        area = area.union(crate::ui::minimap::text_shadow(
            painter,
            pos2(square.right() + 9.0, at.y),
            Align2::LEFT_CENTER,
            &label,
            10.0,
            color,
        ));
    }
    area
}

/// The ping names on the radar: small, and moved off your arrow and the
/// contacts' tags (under the ping, a ping at your feet would cover you).
pub(crate) struct PingNames<'a> {
    disc: (Pos2, f32),
    taken: &'a mut Vec<Rect>,
}

impl PingNames<'_> {
    /// The name of a ping whose icon, `icon` pixels in radius, is at `at`.
    pub(crate) fn paint(&mut self, painter: &egui::Painter, at: Pos2, icon: f32, text: &str, color: Color32) {
        let size = painter
            .layout_no_wrap(text.to_owned(), FontId::proportional(PING_NAME), color)
            .size()
            + vec2(1.0, 1.0);
        let spot = ping_name_spot(at, icon + 3.0, size, self.disc, self.taken);
        crate::ui::minimap::text_shadow(painter, spot.min, Align2::LEFT_TOP, text, PING_NAME, color);
        self.taken.push(spot);
    }
}

/// Size of a ping name on the radar, points.
const PING_NAME: f32 = 10.0;

/// Where a ping name of `size` goes: beside the ping, `gap` pixels from its
/// centre, pushed away from the middle of the disc (where you are), or
/// turned around the ping until it sits inside the disc and off every
/// `taken` place. With no free place it takes the first one inside the disc
/// (past the disc the name would be cut away), then the outward one.
pub(crate) fn ping_name_spot(at: Pos2, gap: f32, size: Vec2, disc: (Pos2, f32), taken: &[Rect]) -> Rect {
    let (c, r) = disc;
    let out = at - c;
    let base = if out.length() > 1.0 { out.normalized() } else { vec2(0.0, -1.0) };
    let place = |dir: Vec2| {
        let reach = gap + dir.x.abs() * size.x * 0.5 + dir.y.abs() * size.y * 0.5;
        Rect::from_center_size(at + dir * reach, size)
    };
    let inside = |spot: &Rect| {
        [spot.left_top(), spot.right_top(), spot.left_bottom(), spot.right_bottom()]
            .iter()
            .all(|q| q.distance(c) <= r)
    };
    let spots: Vec<Rect> = [0.0_f32, 45.0, -45.0, 90.0, -90.0, 135.0, -135.0, 180.0]
        .into_iter()
        .map(|deg| place(egui::emath::Rot2::from_angle(deg.to_radians()) * base))
        .collect();
    spots
        .iter()
        .find(|spot| inside(spot) && !taken.iter().any(|t| t.intersects(**spot)))
        .or_else(|| spots.iter().find(|spot| inside(spot)))
        .copied()
        .unwrap_or(spots[0])
}

/// The place of your arrow (`me`), kept clear by the ping names.
pub(crate) fn me_area(view: &View, at: (f64, f64), r: f32) -> Rect {
    let s = r.clamp(5.0, 10.0) * 1.3 * 1.4 + 2.0;
    Rect::from_center_size(view.to_screen(at.0, at.1), vec2(s * 2.0, s * 2.0))
}

/// The tag of a contact: a friendly or hostile resident's name, an unmarked one's distance from you.
pub(crate) fn tag(class: super::sides::Class, name: impl FnOnce() -> String, pos: Vec3, me: Vec3) -> String {
    if class != super::sides::Class::Unmarked {
        name()
    } else {
        tr!("tactical-map-meters", value = format!("{:.0}", (pos - me).length()))
    }
}

/// You: a copper arrow along your heading (`yaw`, from the east, counter-
/// clockwise), wherever the map is turned.
pub(crate) fn me(painter: &egui::Painter, view: &View, at: (f64, f64), yaw: f32, r: f32) {
    let c = view.to_screen(at.0, at.1);
    let ahead = view.to_screen(at.0 + yaw.cos() as f64, at.1 + yaw.sin() as f64) - c;
    let f = if ahead.length() > 1e-4 {
        ahead.normalized()
    } else {
        vec2(0.0, -1.0)
    };
    let n = vec2(-f.y, f.x);
    let s = r.clamp(5.0, 10.0) * 1.3;
    let tip = c + f * s * 1.4;
    let left = c - f * s + n * s;
    let right = c - f * s - n * s;
    let notch = c - f * s * 0.4;
    painter.add(Shape::convex_polygon(vec![tip, left, notch], COPPER, Stroke::NONE));
    painter.add(Shape::convex_polygon(vec![tip, notch, right], COPPER, Stroke::NONE));
    painter.add(Shape::closed_line(vec![tip, left, notch, right], Stroke::new(1.5, CHALK)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jumping_holds_support_and_landing_replaces_it() {
        let floor = Some(2000.0);
        assert_eq!(floor_reference(floor, None, 2002.0, false), floor);
        assert_eq!(floor_reference(floor, Some(2004.0), 2004.1, false), Some(2004.0));
        assert_eq!(floor_reference(floor, None, 1800.0, false), None);
        assert_eq!(floor_reference(floor, None, 2002.0, true), None);
    }

    #[test]
    fn a_bridge_is_found_by_a_ray_from_under_it() {
        let bridge = PrimBox {
            center: Vec3::new(0.0, 0.0, 2006.0),
            rotation: Quat::IDENTITY,
            size: Vec3::new(50.0, 5.0, 1.0),
        };
        let at = Vec3::Z * 2001.0;
        assert_eq!(bridge.vertical_span(at), Some((2005.5, 2006.5)));
        assert_eq!(bridge.vertical_span(at + Vec3::Y * 4.0), None);
    }

    #[test]
    fn level_follows_the_avatar_and_the_band() {
        let z = 100.0;
        // a wall rising from your floor
        assert_eq!(level(99.0, 103.0, z, 100.0, FLOOR_MARGIN), Level::Here);
        // the floor you stand on, and a deck a few steps down: your level
        assert_eq!(level(98.5, 99.1, z, 100.0, FLOOR_MARGIN), Level::Floor);
        assert_eq!(level(95.0, 95.5, z, 100.0, FLOOR_MARGIN), Level::Floor);
        // a floor more than `FLOOR_MARGIN` under your feet: below
        assert_eq!(level(93.0, 94.3, z, 100.0, FLOOR_MARGIN), Level::Below);
        // the ceiling of the room: the margin is not upwards
        assert_eq!(level(102.0, 102.5, z, 100.0, FLOOR_MARGIN), Level::Above);
        // a skybox 300 m up and the ground 150 m down: another level
        assert_eq!(level(400.0, 410.0, z, 100.0, FLOOR_MARGIN), Level::Hidden);
        assert_eq!(level(-60.0, -50.0, z, 100.0, FLOOR_MARGIN), Level::Hidden);
        // a tower that reaches your level from far below is at your level
        assert_eq!(level(-50.0, 120.0, z, 100.0, FLOOR_MARGIN), Level::Here);
        // just inside the band
        assert_eq!(level(199.0, 205.0, z, 100.0, FLOOR_MARGIN), Level::Above);
    }

    #[test]
    fn far_height_contacts_are_hidden_only_when_asked() {
        let mut cfg = Settings::default();
        assert!(!hidden_by_height(&cfg, Some(900.0)));
        cfg.hide_far_height = true;
        assert!(hidden_by_height(&cfg, Some(250.0)));
        assert!(hidden_by_height(&cfg, Some(-400.0)));
        assert!(!hidden_by_height(&cfg, Some(249.0)));
        // a coarse location with no height is kept
        assert!(!hidden_by_height(&cfg, None));
        cfg.hide_height = f32::NAN;
        assert!(hidden_by_height(&cfg, Some(300.0)));
        cfg.hide_height = 0.0;
        assert!(!hidden_by_height(&cfg, Some(10.0)));
    }

    #[test]
    fn the_grid_and_the_rings_take_the_picked_colour_and_opacity() {
        let mut cfg = Settings::default();
        // untouched, both are the faint copper the radar always had
        assert_eq!(grid_colors(&cfg).0.a(), 33);
        assert_eq!(ring_colors(&cfg).0.a(), 61);
        cfg.map_grid_color = [0, 255, 0, 255];
        cfg.map_grid_opacity = 1.0;
        let (lines, names) = grid_colors(&cfg);
        assert_eq!(lines, Color32::from_rgb(0, 255, 0));
        assert!(names.g() > names.r() && names.a() == 255, "the names lean to the colour: {names:?}");
        // the rings are their own
        assert_eq!(ring_colors(&cfg).0.a(), 61);
        cfg.map_rings_color = [0, 0, 255, 255];
        cfg.map_rings_opacity = 0.5;
        assert_eq!(ring_colors(&cfg).0.to_srgba_unmultiplied(), [0, 0, 255, 128]);
        assert_eq!(ring_colors(&cfg).1, Color32::from_rgb(0, 0, 255), "the distances stay readable");
        // whatever the file said
        cfg.map_grid_opacity = f32::NAN;
        assert_eq!(grid_colors(&cfg).0.a(), 33);
        cfg.map_rings_opacity = 0.0;
        assert_eq!(ring_colors(&cfg).0.a(), 13, "faint, never gone: the switch hides them");
    }

    #[test]
    fn a_settings_file_from_before_the_overlay_colours_keeps_the_defaults() {
        let cfg: Settings = serde_json::from_str(r#"{ "map_grid": false }"#).expect("an older file");
        assert!(!cfg.map_grid);
        assert_eq!((cfg.map_grid_color, cfg.map_grid_opacity), (OVERLAY_COLOR, GRID_OPACITY));
        assert_eq!((cfg.map_rings_color, cfg.map_rings_opacity), (OVERLAY_COLOR, RINGS_OPACITY));
    }

    #[test]
    fn band_is_bounded() {
        let mut cfg = Settings::default();
        assert_eq!(band(&cfg), LEVEL_BAND);
        cfg.level_band = f32::NAN;
        assert_eq!(band(&cfg), LEVEL_BAND);
        cfg.level_band = 0.0;
        assert_eq!(band(&cfg), LEVEL_BAND_MIN);
        cfg.level_band = 1e9;
        assert_eq!(band(&cfg), LEVEL_BAND_MAX);
    }

    #[test]
    fn footprint_of_a_box_turned_on_its_vertical_axis() {
        let rot = Quat::from_rotation_z(std::f32::consts::FRAC_PI_4);
        let (outline, bottom, top) = footprint(Vec3::new(10.0, 20.0, 30.0), rot, Vec3::new(2.0, 2.0, 4.0));
        assert_eq!(outline.len(), 4);
        assert!((bottom - 28.0).abs() < 1e-4 && (top - 32.0).abs() < 1e-4);
        // a diamond: its corners on the axes, sqrt(2) from the centre
        let reach = outline.iter().map(|p| (p[0] - 10.0).hypot(p[1] - 20.0)).fold(0.0, f64::max);
        assert!((reach - 2f64.sqrt()).abs() < 1e-4);
        assert!((area(&outline) - 4.0).abs() < 1e-3);
    }

    #[test]
    fn footprint_of_a_tilted_box_is_its_shadow() {
        // a 4 m plank tilted 90° around x stands up: 4 m tall, 0.5 m deep
        let rot = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        let (outline, bottom, top) = footprint(Vec3::ZERO, rot, Vec3::new(2.0, 4.0, 0.5));
        assert!((top - bottom - 4.0).abs() < 1e-4);
        assert!((area(&outline) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn convex_hull_drops_inner_and_repeated_points() {
        let hull = convex_hull(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.5, 0.5], [1.0, 1.0]]);
        assert_eq!(hull.len(), 4);
        assert!(!hull.contains(&[0.5, 0.5]));
        assert_eq!(convex_hull(vec![[1.0, 1.0], [1.0, 1.0]]).len(), 1);
    }

    #[test]
    fn cells_read_like_a_printed_map() {
        assert_eq!(column_letters(0), "A");
        assert_eq!(column_letters(25), "Z");
        assert_eq!(column_letters(26), "AA");
        assert_eq!(column_letters(27), "AB");
        // north-west corner of a 256 m region, then its south-east corner
        assert_eq!(cell_name(1.0, 255.0, 256), "A1");
        assert_eq!(cell_name(255.0, 1.0, 256), "H8");
        assert_eq!(cell_name(70.0, 180.0, 256), "C3");
        // out of the region's edges, the nearest cell
        assert_eq!(cell_name(-3.0, 300.0, 256), "A1");
        // a 512 m region has 16 rows
        assert_eq!(cell_name(0.0, 0.0, 512), "A16");
    }

    #[test]
    fn danger_zones_fade_out_and_stay_few() {
        let now = Instant::now();
        let mut danger: Vec<Danger> = (0..100)
            .map(|i| Danger {
                position: [i as f64, 0.0, 0.0],
                at: now,
            })
            .collect();
        prune_danger(&mut danger, now);
        assert_eq!(danger.len(), 64);
        assert_eq!(danger[0].position[0], 36.0);
        prune_danger(&mut danger, now + Duration::from_secs_f32(DANGER_SECONDS + 1.0));
        assert!(danger.is_empty());
    }

    #[test]
    fn only_the_current_sim_counts() {
        let sim = Some([256_000.0, 512_000.0, 256.0, 256.0]);
        assert!(in_sim(sim, (256_000.0, 512_000.0)));
        assert!(in_sim(sim, (256_255.9, 512_255.9)));
        // the neighbour to the east, and the one to the south
        assert!(!in_sim(sim, (256_256.0, 512_100.0)));
        assert!(!in_sim(sim, (256_100.0, 511_999.0)));
        // no sim known yet: nothing is left out
        assert!(in_sim(None, (0.0, 0.0)));
    }

    #[test]
    fn pins_go_on_the_ring_towards_the_avatar() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 160.0));
        let r = radar_radius(rect);
        assert_eq!(r, 80.0 - BEZEL_W);
        let c = rect.center();
        // inside the disc: drawn as a contact, no pin
        assert!(ring_direction(c, r, c + vec2(r - 1.0, 0.0)).is_none());
        // past it, to the north-east of the screen: a pin that way
        let dir = ring_direction(c, r, c + vec2(300.0, -300.0)).expect("a pin");
        assert!((dir.length() - 1.0).abs() < 1e-5);
        assert!(dir.x > 0.0 && dir.y < 0.0 && (dir.x + dir.y).abs() < 1e-5);
        // a tiny map keeps a disc
        assert_eq!(radar_radius(Rect::from_min_size(Pos2::ZERO, vec2(20.0, 20.0))), 10.0);
    }

    #[test]
    fn grid_lines_stop_at_the_edge_of_the_disc() {
        let c = pos2(100.0, 100.0);
        // a line through the middle keeps its chord
        let [a, b] = clip_segment(c, 50.0, pos2(0.0, 100.0), pos2(200.0, 100.0)).expect("a chord");
        assert!((a.x - 50.0).abs() < 1e-3 && (b.x - 150.0).abs() < 1e-3);
        // inside: unchanged
        let seg = clip_segment(c, 50.0, pos2(90.0, 90.0), pos2(110.0, 110.0)).expect("inside");
        assert_eq!(seg, [pos2(90.0, 90.0), pos2(110.0, 110.0)]);
        // one end out: cut there
        let [_, b] = clip_segment(c, 50.0, pos2(100.0, 100.0), pos2(100.0, 300.0)).expect("half");
        assert!((b.y - 150.0).abs() < 1e-3);
        // passing by, or a tangent: nothing
        assert!(clip_segment(c, 50.0, pos2(0.0, 0.0), pos2(200.0, 0.0)).is_none());
        assert!(clip_segment(c, 50.0, pos2(0.0, 50.0), pos2(200.0, 50.0)).is_none());
    }

    #[test]
    fn blocks_are_cut_to_the_disc() {
        let c = pos2(0.0, 0.0);
        let square = |h: f32, at: Pos2| vec![at + vec2(-h, -h), at + vec2(h, -h), at + vec2(h, h), at + vec2(-h, h)];
        // inside: kept as it is
        assert_eq!(clip_to_disc(square(10.0, c), c, 50.0), square(10.0, c));
        // far outside: gone
        assert!(clip_to_disc(square(10.0, pos2(200.0, 0.0)), c, 50.0).is_empty());
        // across the edge: every point within the disc
        let cut = clip_to_disc(square(20.0, pos2(50.0, 0.0)), c, 50.0);
        assert!(cut.len() >= 3);
        assert!(cut.iter().all(|p| p.distance(c) <= 50.0 + 1e-3), "{cut:?}");
        assert!(cut.iter().any(|p| p.x < 45.0));
        // bigger than the disc: the disc's outline
        let cover = clip_to_disc(square(500.0, c), c, 50.0);
        assert!(cover.len() >= 64);
        assert!(
            cover.iter().all(|p| p.distance(c) <= 50.0 + 1e-3 && p.distance(c) >= 49.9),
            "{cover:?}"
        );
    }

    #[test]
    fn painted_triangles_are_cut_to_the_disc() {
        use egui::epaint::{Mesh, Vertex};
        let c = pos2(0.0, 0.0);
        let v = |x: f32, y: f32, a: u8| Vertex {
            pos: pos2(x, y),
            uv: pos2(x / 100.0, y / 100.0),
            color: Color32::from_rgba_premultiplied(a, a, a, a),
        };
        // one triangle inside, one across the edge, one far outside
        let mesh = Mesh {
            vertices: vec![
                v(0.0, 0.0, 200),
                v(10.0, 0.0, 200),
                v(0.0, 10.0, 200),
                v(0.0, 0.0, 0),
                v(100.0, 0.0, 200),
                v(0.0, 100.0, 200),
                v(300.0, 300.0, 255),
                v(310.0, 300.0, 255),
                v(300.0, 310.0, 255),
            ],
            indices: (0..9).collect(),
            ..Mesh::default()
        };
        let cut = clip_mesh(&mesh, c, 50.0);
        assert!(cut.vertices.iter().all(|v| v.pos.distance(c) <= 50.0 + 1e-3));
        // the inside triangle is kept whole
        assert_eq!(&cut.vertices[..3], &mesh.vertices[..3]);
        // the cut one keeps a part, its colours and uvs carried along
        assert!(cut.indices.len() > 3 && cut.indices.len().is_multiple_of(3));
        let edge = cut
            .vertices
            .iter()
            .find(|v| (v.pos.x - 50.0).abs() < 0.5 && v.pos.y.abs() < 0.5)
            .expect("cut on the x axis");
        assert!((edge.uv.x - 0.5).abs() < 0.01);
        assert!((edge.color.a() as i32 - 100).abs() <= 2, "{:?}", edge.color);
        assert!(cut.indices.iter().all(|&i| (i as usize) < cut.vertices.len()));
    }

    #[test]
    fn the_corners_are_empty_space() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 200.0));
        assert!(on_disc(rect, rect.center()));
        // on the bezel
        assert!(on_disc(rect, pos2(100.0, 2.0)));
        // the corners
        assert!(!on_disc(rect, pos2(5.0, 5.0)));
        assert!(!on_disc(rect, pos2(195.0, 195.0)));
    }

    #[test]
    fn the_radar_turns_with_the_look_direction() {
        // looking north (rot 0): north is up; looking east: north is left
        let north_up = View::new(pos2(100.0, 100.0), (0.0, 0.0), 1.0, 0.0);
        let n = screen_dir(&north_up, std::f32::consts::FRAC_PI_2);
        assert!(n.y < -0.99, "{n:?}");
        let east_up = View::new(pos2(100.0, 100.0), (0.0, 0.0), 1.0, std::f32::consts::FRAC_PI_2);
        let e = screen_dir(&east_up, 0.0);
        assert!(e.y < -0.99, "{e:?}");
        let n = screen_dir(&east_up, std::f32::consts::FRAC_PI_2);
        assert!(n.x < -0.99, "{n:?}");
    }

    #[test]
    fn ping_names_keep_off_you_and_the_contacts() {
        let disc = (pos2(100.0, 100.0), 150.0);
        let size = vec2(60.0, 12.0);
        let me = Rect::from_center_size(disc.0, vec2(30.0, 30.0));
        // a ping right at your feet: its name leaves your arrow alone
        let spot = ping_name_spot(pos2(104.0, 98.0), 10.0, size, disc, &[me]);
        assert!(!spot.intersects(me), "{spot:?}");
        // a ping east of you: its name goes further east, away from you
        let east = ping_name_spot(pos2(130.0, 100.0), 10.0, size, disc, &[me]);
        assert!(east.left() > 130.0 && !east.intersects(me), "{east:?}");
        // a contact's tag where the name would go: it turns aside
        let tag = Rect::from_min_size(pos2(138.0, 90.0), vec2(40.0, 20.0));
        let aside = ping_name_spot(pos2(130.0, 100.0), 10.0, size, disc, &[me, tag]);
        assert!(!aside.intersects(tag) && !aside.intersects(me), "{aside:?}");
        // near the bezel it stays inside the disc, even with nowhere free
        let disc = (pos2(100.0, 100.0), 90.0);
        let edge = ping_name_spot(pos2(180.0, 100.0), 10.0, size, disc, &[me]);
        for q in [edge.left_top(), edge.right_top(), edge.left_bottom(), edge.right_bottom()] {
            assert!(q.distance(disc.0) <= disc.1, "{edge:?}");
        }
    }

    #[test]
    fn tags_name_allies_and_measure_the_others() {
        let me = Vec3::ZERO;
        assert_eq!(
            tag(super::super::sides::Class::Friendly, || "Rook".into(), Vec3::new(3.0, 4.0, 0.0), me),
            "Rook"
        );
        let other = tag(
            super::super::sides::Class::Unmarked,
            || unreachable!(),
            Vec3::new(3.0, 4.0, 0.0),
            me,
        );
        assert!(other.contains('5'), "{other}");
        assert!(height_text(312.4).contains("+312"));
        assert!(height_text(-40.0).contains("-40"));
    }

    #[test]
    fn a_build_at_high_altitude_is_gathered() {
        use aurora_prim::params::LL_PCODE_VOLUME;
        for z in [22.0f32, 1500.0, 2500.0, 3900.0] {
            let mut world = World::new(std::sync::Arc::new(crate::scene::avatar::AvatarLibrary::load()));
            let region = aurora_net::origin_to_handle(256000, 256000);
            world.main_region = Some(region);
            world.agent.position = Vec3::new(128.0, 128.0, z);
            let mut u = crate::demo::hud::object(32, false);
            (u.local_id, u.full_id) = (1, uuid::Uuid::from_u128(1));
            (u.pcode, u.parent_id, u.state) = (LL_PCODE_VOLUME, 0, 0);
            (u.position, u.rotation, u.scale, u.update_flags) =
                (Vec3::new(120.0, 120.0, z - 1.0), Quat::IDENTITY, Vec3::new(10.0, 10.0, 1.0), 0);
            world.objects.upsert(region, u);
            world.objects.refresh_labelled();
            let blocks = gather(&world, (256120.0, 256120.0), 100.0, z, 100.0 + MARKER_REACH);
            assert_eq!(blocks.len(), 1, "at {z} m");
            let b = &blocks[0];
            assert!(level(b.bottom, b.top, z, 100.0, 5.0) != Level::Hidden, "at {z} m");
        }
    }

    #[test]
    fn an_object_with_every_face_clear_is_invisible() {
        use aurora_prim::te::TextureEntry;
        assert!(!invisible(None));
        let mut te = TextureEntry::default();
        assert!(!invisible(Some(&te)));
        for f in &mut te.faces {
            f.color[3] = 0.0;
        }
        assert!(invisible(Some(&te)));
        // glass is still there to see: one face at 30% keeps the object
        te.faces[0].color[3] = 0.3;
        assert!(!invisible(Some(&te)));
    }

    #[test]
    fn the_depth_limit_is_off_until_asked_and_bounded() {
        let mut cfg = Settings::default();
        assert_eq!(below_reach(&cfg), f32::INFINITY);
        cfg.map_limit_below = true;
        assert_eq!(below_reach(&cfg), BELOW_LIMIT);
        cfg.map_below_limit = 3.0;
        assert_eq!(below_reach(&cfg), BELOW_LIMIT_MIN);
        cfg.map_below_limit = f32::NAN;
        assert_eq!(below_reach(&cfg), BELOW_LIMIT);
    }
}
