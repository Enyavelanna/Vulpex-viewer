// Original copyright notices of the code this file ports or follows, from the
// Firestorm sources (indra/):
//   [Firestorm] llmessage/llavatarnamecache.cpp,
//   llmessage/llavatarnamecache.h, newview/lldrawpoolavatar.cpp,
//   newview/lldrawpoolavatar.h, newview/llfloatermap.cpp,
//   newview/llfloatermap.h, newview/llnetmap.cpp, newview/llnetmap.h,
//   newview/llpanelpeople.cpp, newview/llpanelpeople.h,
//   newview/lltracker.cpp, newview/lltracker.h, newview/llviewerregion.cpp,
//   newview/llworld.cpp, newview/llworld.h, newview/llworldmapview.cpp,
//   newview/llworldmapview.h
//     Copyright (C) 2001-2013, Linden Research, Inc.
//     originally LGPL 2.1 only
//     with changes by Liny Odell (FS:LO, minimap chat range rings), Ansariel
//     Hiller (FS:Ansariel, mini-map dragging, avatar markers, mini-map opacity,
//     pick radius and double-click action), Kitty Barnett (SL:KB, mini-map
//     avatar menus), Cinder Roxley (FS:CR, contact set dot colours) and
//     Hecklezz (FIRE-35147, map tiles of regions over 256 m)
//   [Firestorm] newview/fspanelradar.cpp, newview/fspanelradar.h
//     Copyright (c) 2013 Ansariel Hiller @ Second Life
//     originally LGPL 2.1 only
//   [Firestorm] newview/rlvactions.cpp, newview/rlvactions.h
//     Copyright (c) 2009-2020, Kitty Barnett
//     originally LGPL 2.1
//   [Firestorm] newview/llnetmap.cpp, newview/llviewerregion.cpp
//     [SL:KB] World-MinimapOverlay patch by Kitty Barnett (Catznip)
//     originally LGPL 2.1 only
// Firestorm's changes to these sources: Copyright (C) The Phoenix Firestorm
// Project, Inc. Translated to Rust and modified by the Aurora Viewer
// contributors from October 2026 on (dates in the Git history). LGPL 2.1 code
// is distributed here under GPL-3.0-or-later.
// See NOTICE.md.

//! Mini-map (LLNetMap): the map server tile under each connected region,
//! the prims as the ground they cover (`prims`), parcel lines rasterized
//! when they change, avatars with above / below chevrons, the camera cone,
//! chat rings, tracking beacon and cardinal letters; wheel zoom, drag pan with
//! auto-centering, north-up or camera-up rotation, double-click teleport
//! and the Legacy Viewer's context menu. Of our own: a position lock, the
//! map centred on our avatar while the camera stays with it (on the camera,
//! marked by its icon, once it has left), our heading on our mark, a scale
//! bar and four buttons under the pointer.
//!
//! Ported from Firestorm's llnetmap.cpp and llfloatermap.cpp (originally
//! LGPL 2.1, Linden Research, Inc.).

use super::context::{self, AvatarList, CtxAction};
use super::map_tiles::MapTiles;
use super::menu;
use crate::scene::Scene;
use crate::settings::{MapSettings, MiniAvatarNameFormat};
use crate::theme::Palette;
use crate::world::World;
use crate::world::worldmap::{Refusal, WorldMap};
use aurora_net::RegionHandle;
use egui::{Color32, Pos2, Rect, Sense, Stroke, Vec2, pos2, vec2};
use glam::Vec3;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
use std::time::{Duration, Instant};
use uuid::Uuid;

mod prims;
pub use prims::alternate as alternate_prims;

/// The window before the user moves or resizes it: the 200 x 200 map of
/// floater_map.xml in the top right corner of the work area
/// (`layout::work_area`). A first launch opens it there, the radar in the
/// opposite corner (`people::default_pos`).
pub(crate) fn default_rect(work: Rect) -> Rect {
    let gap = super::layout::GAP;
    Rect::from_min_size(pos2(work.right() - gap - 200.0, work.top() + gap), Vec2::splat(200.0))
}

pub const MAP_SCALE_MIN: f32 = 32.0;
pub const MAP_SCALE_MAX: f32 = 4096.0;
const MAP_SCALE_FAR: f32 = 32.0;
const MAP_SCALE_MEDIUM: f32 = 128.0;
const MAP_SCALE_CLOSE: f32 = 256.0;
const MAP_SCALE_VERY_CLOSE: f32 = 1024.0;
/// Zoom per wheel click (4 %).
const MAP_SCALE_ZOOM_FACTOR: f32 = 1.04;
const MIN_DOT_RADIUS: f32 = 3.5;
const DOT_SCALE: f32 = 0.75;
/// FSMinimapPickScale.
const PICK_SCALE: f32 = 3.0;
/// Above / below markers past this height difference (LLWorldMapView::drawAvatar).
const HEIGHT_THRESHOLD: f32 = 7.0;
/// The parcel image is re-centered past 3 m.
const PARCEL_RECENTER_M: f64 = 3.0;
/// Coarse locations at this height or above are unknown (COARSEUPDATE_MAX_Z).
const COARSE_MAX_Z: f32 = 1020.0;
/// The dot of an avatar known by its coarse location glides to each new
/// place in about this many seconds (`Glide`), and is put there at once
/// past this many metres: a teleport, not a walk.
const GLIDE_TIME: f32 = 0.4;
const GLIDE_MAX: f32 = 24.0;
/// The ring of an avatar that speaks in voice: its gap from the dot and
/// its width, when silent and what the loudest voice adds.
const VOICE_GAP: (f32, f32) = (1.5, 3.0);
const VOICE_WIDTH: (f32, f32) = (1.0, 1.0);

/// MapTrackColor (Red).
pub const TRACK_COLOR: Color32 = Color32::from_rgb(186, 0, 31);
/// MapFrustumColor (White_10): the pick disk under the pointer. The camera
/// cone has its own colours (`draw_cone`).
const FRUSTUM: Color32 = Color32::from_rgba_premultiplied(26, 26, 26, 26);
/// Cardinal letters (1, 1, 1, 0.7).
const LETTERS: Color32 = Color32::from_rgba_premultiplied(179, 179, 179, 179);
/// MapParcelOutlineColor is opaque white in the reference viewers. Aurora
/// draws the lines at 40 %: they still show the parcels and no longer cut
/// through the marks.
const PARCEL_LINE: [u8; 4] = [255, 255, 255, 102];
/// The ring and the rim of a mark (an avatar, ourselves), ours: a mark of
/// any colour stays readable on sand, grass and water, where the reference
/// viewers' flat dot sinks into a tile of its own hue.
const MARK_RING: Color32 = Color32::WHITE;
const MARK_RIM: Color32 = Color32::from_black_alpha(120);
const RING_WIDTH: f32 = 1.4;
const RIM_WIDTH: f32 = 1.0;
/// The tint of the map tiles, ours: the reference viewers draw the agent's
/// region as it is and its neighbours at 80 %. Both are a little darker
/// here, so that the map stays the background of its marks.
const TILE_TINT: Color32 = Color32::from_gray(204);
const NEIGHBOUR_TINT: Color32 = Color32::from_gray(163);
/// The minor directions (NE, SE…) show on a map at least this wide and
/// high. Deliberate difference: LLFloaterMap::updateMinorDirections shows
/// them from about 171 px, where they crowd the corners of the default
/// 200 px map, which hold the scale and the buttons here.
const MINOR_DIRECTIONS_MIN_SIDE: f32 = 300.0;
/// The scale bar is at most this long, in points.
const SCALE_BAR_MAX: f32 = 36.0;
/// One click of a zoom button.
const BUTTON_ZOOM_FACTOR: f32 = 1.5;
const PARCEL_FOR_SALE: [u8; 4] = [255, 255, 128, 192];
const PARCEL_AUCTION: [u8; 4] = [128, 0, 255, 102];
/// The cells of the collision parcel (ban lines, MiniMapCollisionParcels)
/// take the color of its refusal (`Refusal::color`, the ban walls' too) at
/// the opacity Firestorm gives them. Deliberate difference:
/// LLNetMap::renderPropertyLinesForRegion fills them with one light red,
/// (255, 128, 128, 192), whatever the reason.
const COLLISION_ALPHA: u8 = 192;
/// The radius of the collision parcel's mark and the side of its icon.
const REFUSAL_RADIUS: f32 = 9.0;
const REFUSAL_ICON_SIDE: f32 = 13.0;

// Vulpex: the rasters of the region editor and the exported map still draw
// objects as Firestorm's renderObjectsForMap does; the live map uses `prims`.
const PRIM_MAX_RADIUS: f32 = 16.0;
const PRIM_MAX_VERT_DISTANCE: f32 = 256.0;
/// Objects image refresh period.
const OBJECTS_REFRESH: Duration = Duration::from_millis(500);

// object colors (colors.xml, Firestorm Aurora theme; unset ones use the
// code defaults of renderObjectsForMap)
const OTHER_ABOVE: Color32 = Color32::from_rgb(61, 61, 61);
const OTHER_BELOW: Color32 = Color32::from_rgb(31, 31, 31);
const YOU_ABOVE: Color32 = Color32::from_rgb(0, 255, 255);
const YOU_BELOW: Color32 = Color32::from_rgb(0, 199, 199);
const GROUP_ABOVE: Color32 = Color32::from_rgb(255, 0, 255);
const GROUP_BELOW: Color32 = Color32::from_rgb(199, 0, 199);
const SCRIPTED: Color32 = Color32::from_rgb(255, 128, 0);
const TEMP_ON_REZ: Color32 = Color32::from_rgb(255, 128, 0);
const YOU_PHYSICAL: Color32 = Color32::from_rgb(255, 0, 0);
const OTHER_PHYSICAL: Color32 = Color32::from_rgb(0, 255, 0);
/// FSNetMapPhantomOpacity (used as a raw alpha byte).
const PHANTOM_ALPHA: u8 = 90;

// object flags (object_flags.h)
const FLAGS_USE_PHYSICS: u32 = 1 << 0;
const FLAGS_OBJECT_YOU_OWNER: u32 = 1 << 5;
const FLAGS_SCRIPTED: u32 = 1 << 6;
const FLAGS_PHANTOM: u32 = 1 << 10;
const FLAGS_OBJECT_GROUP_OWNED: u32 = 1 << 18;
const FLAGS_TEMPORARY_ON_REZ: u32 = 1 << 29;

/// Camera seen by the maps (render space).
pub struct MapCamera {
    pub pos: Vec3,
    pub dir: Vec3,
    /// Horizontal field of view (radians) and draw distance.
    pub hfov: f32,
    pub far: f32,
    /// The camera has left our avatar (`Camera::away_from_avatar`): the map
    /// follows it then, and our avatar otherwise.
    pub detached: bool,
}

pub enum MiniMapAction {
    /// Teleport to a global position (tracking it first).
    Teleport {
        x: f64,
        y: f64,
        z: f32,
    },
    /// Track a global position.
    Track {
        x: f64,
        y: f64,
        z: f32,
    },
    StopTracking,
    OpenWorldMap,
    /// "View profile" (LLNetMap::handleShowProfile).
    Profile(Uuid),
    /// Open the region marker editor (a double click on a marker, or the menu).
    OpenMarkerEditor,
    /// "About Land" on the parcel under the click (popupShowAboutLand).
    AboutLand(f64, f64),
    /// Chat ring options changed (saved with the color settings).
    Colors(crate::settings::ColorSettings),
    /// "Close mini-map" (the floater has no close button).
    Close,
}

/// Marker shapes and labels offered by both mini-map context menus, in display order.
fn marker_creation_items() -> [(crate::combat::tactical::Shape, &'static str); 2] {
    [
        (crate::combat::tactical::Shape::Pin, aurora_i18n::tr!("combat-minimap-add-pin")),
        (crate::combat::tactical::Shape::Point, aurora_i18n::tr!("combat-minimap-add-point")),
    ]
}

/// Render the shared Pin and Point choices and return the selected shape.
fn marker_creation_menu(ui: &mut egui::Ui, p: &Palette) -> Option<crate::combat::tactical::Shape> {
    for (shape, label) in marker_creation_items() {
        let icon = crate::ui::combat_editor::shape_icon(shape);
        if menu::item(ui, p, icon, label) {
            return Some(shape);
        }
    }
    None
}

/// A CPU raster drawn as a rotated quad (objects, parcel lines).
struct Raster {
    tex: egui::TextureHandle,
    built: Instant,
    /// Global position of the image center.
    center: (f64, f64),
    /// Texels per meter and image side.
    tpm: f32,
    size: usize,
    scale: f32,
    generation: u64,
}

/// Height-shaded terrain shown under a region until (or instead of) its
/// map server tile (offline demo, grids without a map server).
struct LocalTerrain {
    tex: egui::TextureHandle,
    received: u32,
    built: Instant,
}

#[derive(Default)]
pub struct MiniMap {
    side_color: Option<crate::ui::combat_sides::ColorDraft>,
    /// Pan in screen points (y down).
    pan: Vec2,
    recenter: bool,
    editor_objects: Option<Raster>,
    editor_parcels: Option<Raster>,
    /// What the map is centred on: 0 our avatar, 1 the camera once it has
    /// left the avatar, gliding between the two.
    follow: f32,
    prims: prims::Prims,
    parcels: Option<Raster>,
    /// What `parcels` was drawn with: Show › Land for sale, Banned parcels.
    parcels_filled: (bool, bool),
    terrain: HashMap<RegionHandle, LocalTerrain>,
    /// Right click: global position and avatars under the pointer.
    popup: Option<((f64, f64), Vec<Uuid>)>,
    /// Shift + drag pan in progress.
    dragging: bool,
    /// Avatars ringed as selected: the People window's map only
    /// (LLNetMap::setSelected), the floater never sets them.
    selected: Vec<Uuid>,
    /// Vulpex: the blocks of the tactical look (Combat mode).
    tactical: crate::combat::tactical_map::Cache,
    /// The collision parcel's mark (`refusal_mark`), found for the parcels
    /// of this generation (`WorldMap::overlay_generation`).
    refused: Option<(u64, Option<RefusalMark>)>,
    /// The icon of that mark, drawn for this refusal at this many pixels
    /// (`refusal_icon`).
    refusal_icon: Option<(Refusal, u32, egui::TextureHandle)>,
    /// Where the dots of the avatars that are not loaded are drawn.
    glide: Glide,
    /// The avatars that speak in voice, for the ring of their dot, and the
    /// time of the levels they were last given (`hear`).
    voices: HashMap<Uuid, super::nameplate::VoiceEnvelope>,
    heard: Option<f64>,
    /// AURORA_DEMO_MAP's `zoom:<px>`: the zoom of this launch, in pixels
    /// per region. The wheel and the buttons change it; the saved zoom,
    /// which every viewer of the PC shares, is left alone.
    pub demo_zoom: Option<f32>,
}

/// Where the mark of the collision parcel goes (global metres), and its
/// refusal.
type RefusalMark = ((f64, f64), Refusal);

/// Map frame: global meters <-> screen points around `origin`, the place of
/// the world drawn at `center`.
pub struct View {
    pub center: Pos2,
    pub origin: (f64, f64),
    pub ppm: f32,
    cos: f32,
    sin: f32,
}

impl crate::ui::combat_annotate::Project for View {
    fn at(&self, x: f64, y: f64) -> Pos2 {
        self.to_screen(x, y)
    }
    fn ppm(&self) -> f32 {
        self.ppm
    }
}

impl View {
    /// `rot`: map rotation (radians, counter-clockwise).
    pub fn new(center: Pos2, origin: (f64, f64), ppm: f32, rot: f32) -> View {
        View {
            center,
            origin,
            ppm,
            cos: rot.cos(),
            sin: rot.sin(),
        }
    }

    pub fn to_screen(&self, gx: f64, gy: f64) -> Pos2 {
        let dx = (gx - self.origin.0) as f32 * self.ppm;
        let dy = (gy - self.origin.1) as f32 * self.ppm;
        let rx = dx * self.cos - dy * self.sin;
        let ry = dx * self.sin + dy * self.cos;
        pos2(self.center.x + rx, self.center.y - ry)
    }

    /// A direction of the world (x east, y north) as drawn on the map (y
    /// down), with the map's rotation.
    fn dir_to_screen(&self, dx: f32, dy: f32) -> Vec2 {
        vec2(dx * self.cos - dy * self.sin, -(dx * self.sin + dy * self.cos))
    }

    pub fn to_global(&self, p: Pos2) -> (f64, f64) {
        let rx = p.x - self.center.x;
        let ry = self.center.y - p.y;
        let dx = rx * self.cos + ry * self.sin;
        let dy = -rx * self.sin + ry * self.cos;
        (self.origin.0 + (dx / self.ppm) as f64, self.origin.1 + (dy / self.ppm) as f64)
    }
}

/// Render-space position -> global meters.
pub fn to_global(world: &World, p: Vec3) -> (f64, f64) {
    let (ox, oy) = world.main_origin().unwrap_or((0, 0));
    (ox as f64 + p.x as f64, oy as f64 + p.y as f64)
}

/// Draw a texture on a quad given by its NW, NE, SE, SW corners.
pub fn textured_quad(painter: &egui::Painter, tex: egui::TextureId, corners: [Pos2; 4], tint: Color32) {
    let mut m = egui::Mesh::with_texture(tex);
    for (p, uv) in corners.iter().zip([pos2(0.0, 0.0), pos2(1.0, 0.0), pos2(1.0, 1.0), pos2(0.0, 1.0)]) {
        m.vertices.push(egui::epaint::Vertex { pos: *p, uv, color: tint });
    }
    m.indices.extend([0, 1, 2, 0, 2, 3]);
    painter.add(egui::Shape::mesh(m));
}

/// Avatars to show: loaded ones at their exact place, then the others from
/// the coarse locations (id, render position, height known), and how many
/// are loaded.
pub(crate) fn avatars(world: &World) -> (Vec<(Uuid, Vec3, bool)>, usize) {
    let now = Instant::now();
    let mut out: Vec<(Uuid, Vec3, bool)> = Vec::new();
    for (idx, o) in world.objects.avatars() {
        if o.full_id != world.agent_id
            && !world.is_local_copy(&o.full_id)
            && let Some((p, _, _)) = Scene::object_transform(world, idx, now, 0)
        {
            out.push((o.full_id, p, true));
        }
    }
    let loaded = out.len();
    // AURORA_UI_STEADY=0|alt: the list walked for each coarse place, to compare
    let old = crate::ui_steady::old();
    let mut listed: std::collections::HashSet<Uuid> = if old {
        Default::default()
    } else {
        out.iter().map(|e| e.0).collect()
    };
    for (h, list) in &world.coarse {
        let Some(off) = world.region_offset(*h) else {
            continue;
        };
        for (id, p) in list {
            let twice = if old { out.iter().any(|e| e.0 == *id) } else { !listed.insert(*id) };
            if *id == world.agent_id || twice {
                continue;
            }
            let known = p.z > 0.0 && p.z < COARSE_MAX_Z;
            out.push((*id, off + *p, known));
        }
    }
    (out, loaded)
}

/// The avatars of this pass (`avatars`) as the mini-map and People's map
/// both draw them: the second map drawn takes those of the first. The pass
/// is the main window's; a map in a window drawn outside gathers its own.
type PassAvatars = (egui::ViewportId, u64, std::sync::Arc<Vec<(Uuid, Vec3, bool)>>, usize);

/// `avatars`, gathered once a pass for every map that draws them.
fn avatars_of_pass(ctx: &egui::Context, world: &World) -> (Vec<(Uuid, Vec3, bool)>, usize) {
    // AURORA_UI_STEADY=0|alt: each map gathers them for itself, to compare
    if crate::ui_steady::old() {
        return avatars(world);
    }
    let id = egui::Id::unique("minimap_avatars_of_pass");
    let (viewport, pass) = (ctx.viewport_id(), ctx.cumulative_pass_nr_for(egui::ViewportId::ROOT));
    if let Some((v, p, dots, loaded)) = ctx.data(|d| d.get_temp::<PassAvatars>(id))
        && (v, p) == (viewport, pass)
    {
        return (dots.to_vec(), loaded);
    }
    let (dots, loaded) = avatars(world);
    let shared: PassAvatars = (viewport, pass, std::sync::Arc::new(dots.clone()), loaded);
    ctx.data_mut(|d| d.insert_temp(id, shared));
    (dots, loaded)
}

/// Where the dots of the avatars known only by their coarse location are
/// drawn. The simulator sends those places in whole metres, a few seconds
/// apart: drawn as they come, as the reference viewers do, a dot jumps
/// from one to the next. Here it glides there (ours).
#[derive(Default)]
struct Glide {
    shown: HashMap<Uuid, Vec3>,
    at: Option<Instant>,
}

impl Glide {
    /// One frame later: move the dot of each of `dots` towards its place,
    /// and put where it is drawn in its stead. A dot seen for the first
    /// time is at its place, and so is one sent further than `GLIDE_MAX`.
    fn step(&mut self, dots: &mut [(Uuid, Vec3, bool)], now: Instant) {
        let dt = self.at.replace(now).map_or(0.0, |t| now.duration_since(t).as_secs_f32());
        if dots.is_empty() {
            self.shown.clear();
            return;
        }
        let share = 1.0 - (-dt.min(0.25) / GLIDE_TIME).exp();
        for (id, place, _) in dots.iter_mut() {
            let shown = self.shown.entry(*id).or_insert(*place);
            let gap = *place - *shown;
            // the last centimetre is not worth a frame
            if gap.length_squared() > GLIDE_MAX * GLIDE_MAX || gap.length_squared() < 1e-4 {
                *shown = *place;
            } else {
                *shown += gap * share;
            }
            *place = *shown;
        }
        if self.shown.len() > dots.len() {
            self.shown.retain(|id, _| dots.iter().any(|dot| dot.0 == *id));
        }
    }
}

fn formatted_avatar_name(
    name: &crate::world::names::AvatarName,
    options: &crate::world::names::NameOptions,
    format: MiniAvatarNameFormat,
) -> String {
    if !options.use_display_names {
        return name.display(options);
    }
    let account = if options.legacy_format || name.username.is_empty() {
        name.user_name_for_display(options)
    } else {
        name.username.clone()
    };
    match format {
        MiniAvatarNameFormat::Display => name.display(options),
        MiniAvatarNameFormat::Legacy => account,
        _ if name.display_name == account => account,
        // LLNetMap::handleToolTipAgent uses getCompleteName in the Legacy Viewer.
        MiniAvatarNameFormat::DisplayAndLegacy => name.complete(options),
        MiniAvatarNameFormat::LegacyAndDisplay if name.is_default => account,
        MiniAvatarNameFormat::LegacyAndDisplay if options.legacy_format || options.show_usernames => {
            format!("{account} ({})", name.display_name)
        }
        MiniAvatarNameFormat::LegacyAndDisplay => name.display(options),
    }
}

/// The name of a dot while the display-name cache has none: the avatar's
/// name values when it is loaded, else its legacy name (UUIDNameReply).
/// Every dot counts, loaded or only known by its coarse location: the Legacy
/// Viewer names, colours and offers actions for every avatar
/// LLWorld::getAvatars returns (LLNetMap::draw, handleToolTipAgent and
/// handleRightMouseDown, indra/newview/llnetmap.cpp), a private parcel's or
/// one beyond the draw distance included. Parcel privacy hides the avatar
/// in the world, not on the map (the simulator still sends its location).
fn fallback_name(world: &World, id: &Uuid) -> Option<String> {
    world
        .objects
        .index_of_uuid(id)
        .and_then(|index| world.objects.get(index))
        .filter(|object| object.is_avatar())
        .and_then(|object| object.display_name())
        .filter(|name| !name.is_empty())
        .or_else(|| world.social.names.get(id).filter(|name| !name.is_empty()).cloned())
}

/// The colour of an avatar's dot: LLNetMap::getAvatarColor (its mark, its
/// contact set, its relation), or the others' colour while RLVa or the name
/// settings hide its name (LLNetMap::draw, indra/newview/llnetmap.cpp).
/// The Dev Toolbox's hitboxes take it too, as LLDrawPoolAvatar::renderAvatars
/// does (stricter there: the Legacy Viewer's hitbox does not ask RLVa).
pub(crate) fn avatar_color(world: &World, id: &Uuid) -> Color32 {
    if names_allowed(world, id) {
        // AURORA_UI_STEADY=0|alt: the name made for every dot, to compare
        if crate::ui_steady::old() {
            return super::colors::map_color(world, id, &fallback_name(world, id).unwrap_or_default());
        }
        super::colors::map_color_by(world, id, || fallback_name(world, id).unwrap_or_default())
    } else {
        super::colors::c(super::colors::get().map_other)
    }
}

fn names_allowed(world: &World, id: &Uuid) -> bool {
    world.rlva_can_name(*id) && world.social.avatar_names.shows(crate::world::names::NameScope::World, id)
}

/// The mini-map's "Markers" menu of a dot: for any avatar on the map, their
/// name hidden by RLVa or not. LLNetMap::handleRightMouseDown
/// (indra/newview/llnetmap.cpp) shows "MarkAvatar" for any agent under the
/// pointer and leaves it out of the entries `@shownames` greys.
pub(super) fn can_mark(world: &World, id: &Uuid) -> bool {
    on_map(world, id)
}

/// `id` has a dot: a loaded avatar or a coarse location (LLWorld::getAvatars).
fn on_map(world: &World, id: &Uuid) -> bool {
    *id != world.agent_id
        && (world
            .objects
            .index_of_uuid(id)
            .and_then(|index| world.objects.get(index))
            .is_some_and(|object| object.is_avatar())
            || world.coarse.values().any(|list| list.iter().any(|(coarse, _)| coarse == id)))
}

/// LLNetMap::handleToolTipAgent: the name cache's name of any dot, asked
/// for when missing; only RLVa and the name settings hide it.
fn avatar_name(world: &World, id: &Uuid, format: MiniAvatarNameFormat) -> String {
    let names = &world.social.avatar_names;
    if !names_allowed(world, id) {
        return names.anonymous(id).display_name.clone();
    }
    names
        .get(id)
        .map(|name| formatted_avatar_name(name, &names.options, format))
        .or_else(|| fallback_name(world, id))
        .unwrap_or_else(|| "…".into())
}

#[cfg(test)]
mod name_format_tests {
    use super::*;
    use crate::world::names::{AvatarName, NameOptions};

    const FORMATS: [MiniAvatarNameFormat; 4] = [
        MiniAvatarNameFormat::Display,
        MiniAvatarNameFormat::Legacy,
        MiniAvatarNameFormat::DisplayAndLegacy,
        MiniAvatarNameFormat::LegacyAndDisplay,
    ];

    #[test]
    fn marker_creation_menu_offers_pin_then_point() {
        assert_eq!(
            marker_creation_items().map(|(shape, _)| shape),
            [crate::combat::tactical::Shape::Pin, crate::combat::tactical::Shape::Point]
        );
    }

    #[test]
    fn existing_map_preferences_default_to_the_complete_name_and_all_formats_round_trip() {
        let mut options: MapSettings = serde_json::from_str(r#"{"mini_scale":256.0}"#).unwrap();
        assert_eq!(options.mini_scale, 256.0);
        assert_eq!(options.mini_avatar_name_format, MiniAvatarNameFormat::DisplayAndLegacy);
        for format in FORMATS {
            options.mini_avatar_name_format = format;
            let saved = serde_json::to_string(&options).unwrap();
            assert_eq!(serde_json::from_str::<MapSettings>(&saved).unwrap(), options);
        }
    }

    fn example_name() -> AvatarName {
        AvatarName {
            username: "john.smith".into(),
            display_name: "Captain Jack".into(),
            legacy_first: "John".into(),
            legacy_last: "Smith".into(),
            ..AvatarName::default()
        }
    }

    #[test]
    fn each_minimap_name_format() {
        let name = example_name();
        let options = NameOptions::default();
        assert_eq!(
            formatted_avatar_name(&name, &options, MiniAvatarNameFormat::Display),
            "Captain Jack"
        );
        assert_eq!(formatted_avatar_name(&name, &options, MiniAvatarNameFormat::Legacy), "John Smith");
        assert_eq!(
            formatted_avatar_name(&name, &options, MiniAvatarNameFormat::DisplayAndLegacy),
            "Captain Jack (John Smith)"
        );
        assert_eq!(
            formatted_avatar_name(&name, &options, MiniAvatarNameFormat::LegacyAndDisplay),
            "John Smith (Captain Jack)"
        );
    }

    #[test]
    fn default_or_identical_names_are_not_repeated() {
        let mut name = example_name();
        let options = NameOptions::default();
        name.is_default = true;
        assert_eq!(
            formatted_avatar_name(&name, &options, MiniAvatarNameFormat::DisplayAndLegacy),
            "Captain Jack"
        );
        assert_eq!(
            formatted_avatar_name(&name, &options, MiniAvatarNameFormat::LegacyAndDisplay),
            "John Smith"
        );
        name.is_default = false;
        name.display_name = "John Smith".into();
        assert_eq!(
            formatted_avatar_name(&name, &options, MiniAvatarNameFormat::DisplayAndLegacy),
            "John Smith"
        );
        assert_eq!(
            formatted_avatar_name(&name, &options, MiniAvatarNameFormat::LegacyAndDisplay),
            "John Smith"
        );
    }

    #[test]
    fn minimap_formats_follow_the_global_display_name_preferences() {
        let name = example_name();
        let mut options = NameOptions {
            legacy_format: false,
            ..Default::default()
        };
        assert_eq!(
            formatted_avatar_name(&name, &options, MiniAvatarNameFormat::DisplayAndLegacy),
            "Captain Jack (john.smith)"
        );
        assert_eq!(
            formatted_avatar_name(&name, &options, MiniAvatarNameFormat::LegacyAndDisplay),
            "john.smith (Captain Jack)"
        );
        options.show_usernames = false;
        assert_eq!(
            formatted_avatar_name(&name, &options, MiniAvatarNameFormat::DisplayAndLegacy),
            "Captain Jack"
        );
        assert_eq!(
            formatted_avatar_name(&name, &options, MiniAvatarNameFormat::LegacyAndDisplay),
            "Captain Jack"
        );
        options.use_display_names = false;
        for format in FORMATS {
            assert_eq!(formatted_avatar_name(&name, &options, format), "John Smith");
        }
    }

    fn visible_resident(world: &mut World, id: Uuid, local: u32, first: &str, last: &str) -> usize {
        let mut object = crate::demo::hud::object(32, false);
        object.pcode = aurora_prim::params::LL_PCODE_LEGACY_AVATAR;
        object.parent_id = 0;
        object.full_id = id;
        object.local_id = local;
        object.name_values = if first.is_empty() {
            String::new()
        } else {
            format!("FirstName STRING RW SV {first}\nLastName STRING RW SV {last}")
        };
        world.objects.upsert(1, object)
    }

    #[test]
    fn a_visible_avatar_can_receive_its_cached_display_name_before_the_object_name_values() {
        let mut world = World::new(std::sync::Arc::new(crate::scene::avatar::AvatarLibrary::load()));
        let (first, second) = (Uuid::from_u128(41), Uuid::from_u128(42));
        let name = |id| aurora_net::AvatarNameData {
            id,
            username: "john.smith".into(),
            display_name: "Captain Jack".into(),
            legacy_first: "John".into(),
            legacy_last: "Smith".into(),
            ..Default::default()
        };
        let format = MiniAvatarNameFormat::DisplayAndLegacy;
        world.social.avatar_names.on_display_names(&[name(first)], &[], Some(3600));
        // not on the map yet: nothing to mark
        assert!(!can_mark(&world, &first));
        visible_resident(&mut world, first, 1, "", "");
        visible_resident(&mut world, second, 2, "", "");
        assert_eq!(avatar_name(&world, &second, format), "…");
        assert_eq!(world.social.avatar_names.take_asks(), vec![second]);
        world.social.avatar_names.on_display_names(&[name(second)], &[], Some(3600));
        for id in [first, second] {
            assert!(can_mark(&world, &id));
            assert_eq!(avatar_name(&world, &id, format), "Captain Jack (John Smith)");
        }
        world.social.avatar_names.set_rlva_privacy(true, Default::default());
        for id in [first, second] {
            // a hidden name keeps its "Markers" menu, as in the Legacy Viewer
            assert!(can_mark(&world, &id));
            assert_eq!(
                avatar_name(&world, &id, format),
                world.social.avatar_names.anonymous(&id).display_name
            );
        }
    }

    #[test]
    fn minimap_names_honor_rlva_privacy_in_all_formats() {
        let mut world = World::new(std::sync::Arc::new(crate::scene::avatar::AvatarLibrary::load()));
        world.agent_id = Uuid::from_u128(1);
        let known = Uuid::from_u128(42);
        let not_cached = Uuid::from_u128(43);
        let known_index = visible_resident(&mut world, known, 1, "John", "Smith");
        visible_resident(&mut world, not_cached, 2, "", "");
        world.social.avatar_names.on_display_names(
            &[aurora_net::AvatarNameData {
                id: known,
                username: "john.smith".into(),
                display_name: "Captain Jack".into(),
                legacy_first: "John".into(),
                legacy_last: "Smith".into(),
                ..Default::default()
            }],
            &[],
            Some(3600),
        );
        // The legacy fallback has a real name even though the display cache does not.
        world.social.names.insert(not_cached, "Other Resident".into());

        let expected = [
            "Captain Jack",
            "John Smith",
            "Captain Jack (John Smith)",
            "John Smith (Captain Jack)",
        ];
        for (format, name) in FORMATS.into_iter().zip(expected) {
            assert_eq!(avatar_name(&world, &known, format), name);
        }

        // RLVa must win over both a cached real name and the legacy fallback.
        world.social.avatar_names.set_rlva_privacy(true, Default::default());
        for id in [known, not_cached] {
            let anonymous = world.social.avatar_names.anonymous(&id).display_name.as_str();
            for format in FORMATS {
                assert_eq!(avatar_name(&world, &id, format), anonymous, "privacy leak for {id} in {format:?}");
            }
        }

        // An explicit RLVa exception can reveal only that resident's name.
        world
            .social
            .avatar_names
            .set_rlva_privacy(true, std::collections::HashSet::from([known]));
        for (format, name) in FORMATS.into_iter().zip(expected) {
            assert_eq!(avatar_name(&world, &known, format), name);
            assert_eq!(
                avatar_name(&world, &not_cached, format),
                crate::world::rlva::privacy::anonymous(not_cached).display_name
            );
        }

        // Removing the restriction restores the normal formatting and fallback.
        world.social.avatar_names.set_rlva_privacy(false, Default::default());
        for (format, name) in FORMATS.into_iter().zip(expected) {
            assert_eq!(avatar_name(&world, &known, format), name);
            assert_eq!(avatar_name(&world, &not_cached, format), "Other Resident");
        }

        // The live restriction takes effect even before the cache updates its scope.
        world.rlva_configure(true);
        assert!(world.rlva.receive(&aurora_net::ChatMessage {
            from_name: "Name fixture".into(),
            source_id: Uuid::from_u128(4),
            owner_id: world.agent_id,
            source_type: aurora_net::ChatSourceType::Object,
            chat_type: aurora_net::ChatType::OwnerSay,
            region: None,
            position: Vec3::ZERO,
            message: "@shownames=n".into(),
        }));
        for format in FORMATS {
            assert_eq!(
                avatar_name(&world, &known, format),
                world.social.avatar_names.anonymous(&known).display_name
            );
        }

        // RLVa still hides a dot known only by its coarse location.
        world.objects.remove_idx(known_index);
        world.coarse.insert(1, vec![(known, Vec3::new(1.0, 2.0, 3.0))]);
        for format in FORMATS {
            assert_eq!(
                avatar_name(&world, &known, format),
                world.social.avatar_names.anonymous(&known).display_name
            );
        }
    }

    /// LLNetMap::handleToolTipAgent and handleRightMouseDown name and offer
    /// the actions of every dot, a private parcel's or one beyond the draw
    /// distance included (issues #4271 and #4425).
    #[test]
    fn a_coarse_only_dot_is_named_and_offers_its_actions_like_the_legacy_viewer() {
        let mut world = World::new(std::sync::Arc::new(crate::scene::avatar::AvatarLibrary::load()));
        world.agent_id = Uuid::from_u128(1);
        let (cached, legacy_only, unknown) = (Uuid::from_u128(42), Uuid::from_u128(43), Uuid::from_u128(44));
        world.coarse.insert(
            1,
            vec![
                (cached, Vec3::new(1.0, 2.0, 3.0)),
                (legacy_only, Vec3::new(4.0, 5.0, 6.0)),
                (unknown, Vec3::new(7.0, 8.0, 9.0)),
            ],
        );
        world.social.avatar_names.on_display_names(
            &[aurora_net::AvatarNameData {
                id: cached,
                username: "john.smith".into(),
                display_name: "Captain Jack".into(),
                legacy_first: "John".into(),
                legacy_last: "Smith".into(),
                ..Default::default()
            }],
            &[],
            Some(3600),
        );
        world.social.names.insert(legacy_only, "Other Resident".into());
        let _ = world.social.avatar_names.take_asks();

        let expected = [
            "Captain Jack",
            "John Smith",
            "Captain Jack (John Smith)",
            "John Smith (Captain Jack)",
        ];
        for (format, name) in FORMATS.into_iter().zip(expected) {
            assert_eq!(avatar_name(&world, &cached, format), name);
            assert_eq!(avatar_name(&world, &legacy_only, format), "Other Resident");
            assert_eq!(avatar_name(&world, &unknown, format), "…");
        }
        // a missing name is asked for, as LLAvatarNameCache::get does
        let mut asked = world.social.avatar_names.take_asks();
        asked.sort();
        assert_eq!(asked, vec![legacy_only, unknown]);

        for id in [cached, legacy_only, unknown] {
            assert!(on_map(&world, &id));
            assert!(can_mark(&world, &id));
        }
        // the agent and someone who left the map have no dot
        assert!(!on_map(&world, &world.agent_id.clone()));
        world.coarse.clear();
        assert!(!on_map(&world, &cached));
        assert!(!can_mark(&world, &cached));
    }
}

/// LLWorldMapView::drawAvatar: a dot, or a chevron pointing up / down when
/// the avatar is more than 7 m higher / lower than the camera (the Second
/// Life viewer's map_avatar_above_32 / map_avatar_below_32 images, the same
/// in Firestorm and Alchemy), drawn in the dot's own square. Aurora draws
/// the chevron as the V of drawDot, without a dot under it: at the smallest
/// dot size the former dot with a cap read as a blob. It spans a little more
/// than the dot's width (`CHEVRON_SCALE`). Every mark has a light ring and a
/// dark rim (`MARK_RING`).
pub fn draw_avatar(painter: &egui::Painter, c: Pos2, r: f32, color: Color32, dz: Option<f32>) {
    match dz {
        Some(d) if d > HEIGHT_THRESHOLD => draw_chevron(painter, c, r, color, true),
        Some(d) if d < -HEIGHT_THRESHOLD => draw_chevron(painter, c, r, color, false),
        Some(_) => draw_dot(painter, c, r, color, MARK_RING),
        // unknown height: a dimmed dot, ringed in its own colour
        None => draw_dot(painter, c, r, color.gamma_multiply(0.55), color),
    }
}

/// A dot of radius `r` inside its ring and its rim. The rim runs under the
/// ring, so that no tile shows between the two.
fn draw_dot(painter: &egui::Painter, c: Pos2, r: f32, fill: Color32, ring: Color32) {
    painter.circle_stroke(c, r + RING_WIDTH, Stroke::new(RIM_WIDTH * 2.0, MARK_RIM));
    painter.circle(c, r + RING_WIDTH * 0.5, fill, Stroke::new(RING_WIDTH, ring));
}

/// The ring and the rim of a chevron, thinner than a dot's: the V is a thin
/// stroke, and inside the dot's outlines too little of its colour would
/// show. The human chose it between two mock-ups on 2026-12-15.
const CHEVRON_RING: f32 = 1.0;
const CHEVRON_RIM: f32 = 0.7;

/// How much wider than a dot a chevron is, outlines included. Deliberate
/// difference: the reference viewers' above / below images fill the dot's
/// square with a thick arrowhead. A thin V of the dot's own width read
/// smaller than the dot beside it, a thick one as a diamond, and the former
/// 1.7 times as too large: the human chose this size with a real-size
/// mock-up on 2026-12-15.
const CHEVRON_SCALE: f32 = 1.3;

/// The V of an avatar above (`up`) or below the camera, in three strokes:
/// the rim, the ring and the colour. The two under it run past its ends, so
/// that they outline them too.
fn draw_chevron(painter: &egui::Painter, c: Pos2, r: f32, color: Color32, up: bool) {
    let width = chevron_width(r);
    for (extra, col) in [(CHEVRON_RING + CHEVRON_RIM, MARK_RIM), (CHEVRON_RING, MARK_RING), (0.0, color)] {
        painter.add(egui::Shape::line(
            chevron(c, r, up, extra).to_vec(),
            Stroke::new(width + extra * 2.0, col),
        ));
    }
}

/// The width of a chevron's coloured stroke for a dot of radius `r`.
fn chevron_width(r: f32) -> f32 {
    (r * 0.6).max(2.2)
}

/// How far a chevron's outlines reach on either side of its centre, for a
/// dot of radius `r`.
fn chevron_reach(r: f32) -> f32 {
    (r + RING_WIDTH + RIM_WIDTH) * CHEVRON_SCALE
}

/// The points of the V around `c` for a dot of radius `r`: a right angle
/// whose outlines reach `chevron_reach` to either side, centred on `c` from
/// the tip of its rim to the end of its arms; its tip towards the top of the
/// map when `up`, its arms `extend` longer.
fn chevron(c: Pos2, r: f32, up: bool, extend: f32) -> [Pos2; 3] {
    let reach = chevron_reach(r);
    let outline = CHEVRON_RING + CHEVRON_RIM;
    // half the width of the rim's stroke, and how far the arms spread
    let half = chevron_width(r) * 0.5 + outline;
    let spread = reach - (outline + half) / std::f32::consts::SQRT_2;
    // the rim's miter rises half · √2 over the tip
    let rise = (reach - half * std::f32::consts::SQRT_2) * 0.5;
    let s = if up { -1.0 } else { 1.0 };
    let tip = pos2(c.x, c.y + s * rise);
    let arm = |side: f32| {
        let end = pos2(c.x + side * spread, tip.y - s * spread);
        end + (end - tip).normalized() * extend
    };
    [arm(-1.0), tip, arm(1.0)]
}

/// Our own marker on the world map (map_avatar_you_32): a ringed dot.
pub fn draw_self(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    draw_dot(painter, c, r + 1.0, color, MARK_RING);
}

/// Our own marker on the mini-map: the dot of the other marks with a nose
/// pointing where the avatar faces (`dir`, a unit vector on screen); the
/// human chose it among four shapes on 2026-12-11. Deliberate difference:
/// the reference viewers draw a plain dot (map_avatar_you_32) and only the
/// camera has a direction, its cone. Three layers, each made of the dot and
/// the nose, so that the rim and the ring outline the two as one shape.
fn draw_self_heading(painter: &egui::Painter, c: Pos2, r: f32, color: Color32, dir: Vec2) {
    let nose = self_nose(c, r, dir);
    for (grow, col) in [(RING_WIDTH + RIM_WIDTH, MARK_RIM), (RING_WIDTH, MARK_RING), (0.0, color)] {
        if grow > 0.0 {
            painter.add(egui::Shape::closed_line(nose.to_vec(), Stroke::new(grow * 2.0, col)));
        }
        painter.add(egui::Shape::convex_polygon(nose.to_vec(), col, Stroke::NONE));
        painter.circle_filled(c, r + grow, col);
    }
}

/// The nose of `draw_self_heading`: its tip ahead of a dot of radius `r`,
/// then the two ends of its base, inside the dot.
fn self_nose(c: Pos2, r: f32, dir: Vec2) -> [Pos2; 3] {
    let side = vec2(-dir.y, dir.x);
    let base = |s: f32| c + dir * (r * 0.55) + side * (s * r * 0.78);
    [c + dir * (r * 2.1), base(-1.0), base(1.0)]
}

/// LLWorldMapView::drawTrackingDot / drawTracking: the beacon in the frame,
/// or an arrow on the border pointing at it.
pub fn draw_tracking(painter: &egui::Painter, frame: Rect, at: Pos2, color: Color32, dz: f32, label: Option<&str>) {
    if frame.shrink(2.0).contains(at) {
        if dz.abs() <= HEIGHT_THRESHOLD {
            painter.circle_stroke(at, 6.0, Stroke::new(2.0, color));
            painter.circle_filled(at, 2.5, color);
        } else {
            // chevron pointing up (target above) or down
            let s = if dz > 0.0 { -1.0 } else { 1.0 };
            let pts = vec![
                pos2(at.x - 5.0, at.y - 2.5 * s),
                pos2(at.x, at.y + 2.5 * s),
                pos2(at.x + 5.0, at.y - 2.5 * s),
            ];
            painter.add(egui::Shape::line(pts, Stroke::new(3.0, color)));
        }
        if let Some(l) = label {
            text_shadow(painter, pos2(at.x, at.y + 9.0), egui::Align2::CENTER_TOP, l, 11.0, Color32::WHITE);
        }
        return;
    }
    // off frame: arrow on the border towards the target
    let c = frame.center();
    let d = at - c;
    if d.length() < 1.0 {
        return;
    }
    let inner = frame.shrink(9.0);
    let t = ((inner.width() * 0.5) / d.x.abs().max(1e-3)).min((inner.height() * 0.5) / d.y.abs().max(1e-3));
    let tip = c + d * t;
    let dir = d.normalized();
    let side = vec2(-dir.y, dir.x);
    let pts = [
        tip + dir * 7.0,
        tip - dir * 5.0 + side * 6.0,
        tip - dir * 2.0,
        tip - dir * 5.0 - side * 6.0,
    ];
    painter.add(egui::Shape::convex_polygon(pts[..3].to_vec(), color, Stroke::NONE));
    painter.add(egui::Shape::convex_polygon(vec![pts[0], pts[2], pts[3]], color, Stroke::NONE));
    if let Some(l) = label {
        let pos = (tip - dir * 14.0).clamp(frame.min + vec2(30.0, 8.0), frame.max - vec2(30.0, 18.0));
        text_shadow(painter, pos, egui::Align2::CENTER_CENTER, l, 11.0, Color32::WHITE);
    }
}

/// How an avatar shows on the map.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Mark {
    /// Its dot; `ring` when it is selected.
    Dot { ring: bool },
    /// Selected and out of view: an arrow on the border.
    Border,
    /// Vulpex: past the edge of the tactical radar's disc, a pin on its
    /// bezel in that direction.
    Ring(Vec2),
}

/// The mark of an avatar at `at` on a map of `frame` (dot radius `r`):
/// none out of view unless it is selected.
fn avatar_mark(frame: Rect, at: Pos2, r: f32, selected: bool) -> Option<Mark> {
    if frame.expand(r).contains(at) {
        Some(Mark::Dot { ring: selected })
    } else {
        selected.then_some(Mark::Border)
    }
}

/// The halo of a selected avatar (LLWorldMapView::drawTrackingDot at
/// relative z 0), in its own colour, drawn under its dot or its above /
/// below chevron (`draw_avatar`). It grows with the dot: the Legacy
/// Viewer's fixed-size ring vanishes into a dot of the same colour when the
/// map is zoomed in.
fn draw_selected(painter: &egui::Painter, c: Pos2, r: f32, color: Color32, dz: Option<f32>) {
    let radius = selection_radius(r, dz);
    painter.circle_stroke(c, radius, Stroke::new(3.5, MARK_RIM));
    painter.circle(c, radius, color.gamma_multiply(0.22), Stroke::new(1.5, color));
}

/// The radius of the selection halo around the mark of a dot of radius `r`,
/// `dz` metres over the camera: clear of the chevron, which is wider.
fn selection_radius(r: f32, dz: Option<f32>) -> f32 {
    let chevron = dz.is_some_and(|d| d.abs() > HEIGHT_THRESHOLD);
    let reach = if chevron { chevron_reach(r) } else { r + RING_WIDTH + RIM_WIDTH };
    reach + 3.5
}

/// The ring of an avatar that speaks in voice, around its mark of radius
/// `r` and under it: the colours of its name tag's ring (green, then amber
/// and red past the overdriven level), wider and further out as the voice
/// rises, over a dark rim so that it reads on any tile.
fn draw_voice(painter: &egui::Painter, p: &Palette, c: Pos2, r: f32, halo: super::nameplate::Halo) {
    let level = halo.level.clamp(0.0, 1.0);
    let radius = r + RING_WIDTH + RIM_WIDTH + VOICE_GAP.0 + VOICE_GAP.1 * level;
    let width = VOICE_WIDTH.0 + VOICE_WIDTH.1 * level;
    let color = halo.ring_color(p);
    painter.circle_stroke(
        c,
        radius,
        Stroke::new(width + RIM_WIDTH * 2.0, MARK_RIM.gamma_multiply(color.a() as f32 / 255.0)),
    );
    painter.circle_stroke(c, radius, Stroke::new(width, color));
}

/// White label with a drop shadow (map labels).
pub fn text_shadow(painter: &egui::Painter, pos: Pos2, align: egui::Align2, text: &str, size: f32, color: Color32) -> Rect {
    let font = egui::FontId::proportional(size);
    painter.text(pos + vec2(1.0, 1.0), align, text, font.clone(), Color32::from_black_alpha(200));
    painter.text(pos, align, text, font, color)
}

/// Cardinal letters on the map border (LLFloaterMap::draw, translated like
/// the floater_map_north… labels of floater_map.xml), `rot` = angle of east
/// (radians, counter-clockwise).
pub fn draw_directions(painter: &egui::Painter, rect: Rect, rot: f32) {
    draw_directions_avoiding(painter, rect, rot, 12.0, |_| false);
}

/// Move labels inwards along their bearing until they clear a map overlay.
pub(super) fn draw_directions_avoiding(painter: &egui::Painter, rect: Rect, rot: f32, font_size: f32, blocked: impl Fn(Rect) -> bool) {
    draw_directions_styled(painter, rect, rot, font_size, &Directions::PLAIN, blocked);
}

/// The four major letters alone, north up, clear of the map's overlays: the
/// world map's full-frame layout. Its panels hold the corners, where the
/// Second Life viewer puts the minor ones (LLWorldMapView::updateDirections);
/// pushed inwards off them, NE or SW floated over the middle of the map.
pub(super) fn draw_major_directions_avoiding(painter: &egui::Painter, rect: Rect, font_size: f32, blocked: impl Fn(Rect) -> bool) {
    draw_directions_styled(painter, rect, 0.0, font_size, &Directions::MAJOR, blocked);
}

/// The look of the cardinal letters.
struct Directions {
    /// North set apart: its colour, and the fill and radius of the chip
    /// under it.
    north: Option<(Color32, Color32, egui::CornerRadius)>,
    major: Color32,
    minor: Color32,
    /// A dark shadow under the letters drawn straight on the tiles.
    shadow: bool,
    /// The shorter side of the map from which the minor directions show;
    /// none for LLFloaterMap::updateMinorDirections' rule (a 12 px letter
    /// under 7 % of that side).
    minor_from: Option<f32>,
}

impl Directions {
    /// The letters of the reference viewers: the world map's.
    const PLAIN: Directions = Directions {
        north: None,
        major: LETTERS,
        minor: LETTERS,
        shadow: false,
        minor_from: None,
    };

    /// The world map's letters without the minor directions.
    const MAJOR: Directions = Directions {
        minor_from: Some(f32::INFINITY),
        ..Directions::PLAIN
    };
}

/// The fill of the small panels laid on the mini-map (north, the scale, the
/// buttons): the bars' colour, a little see-through.
fn chip_fill(p: &Palette) -> Color32 {
    p.bar.gamma_multiply(0.88)
}

fn draw_directions_styled(
    painter: &egui::Painter,
    rect: Rect,
    rot: f32,
    font_size: f32,
    look: &Directions,
    blocked: impl Fn(Rect) -> bool,
) {
    use aurora_i18n::tr;
    let font = egui::FontId::proportional(font_size);
    let pad = painter.layout_no_wrap(tr!("map-dir-n").into(), font.clone(), LETTERS).size().x * 0.5;
    let side = rect.width().min(rect.height());
    let minor = match look.minor_from {
        Some(from) => side >= from,
        None => 12.0 < 0.07 * side,
    };
    let dirs: [(&str, f32, bool); 8] = [
        (tr!("map-dir-e"), 0.0, true),
        (tr!("map-dir-ne"), FRAC_PI_4, false),
        (tr!("map-dir-n"), FRAC_PI_2, true),
        (tr!("map-dir-nw"), 3.0 * FRAC_PI_4, false),
        (tr!("map-dir-w"), PI, true),
        (tr!("map-dir-sw"), 5.0 * FRAC_PI_4, false),
        (tr!("map-dir-s"), 3.0 * FRAC_PI_2, true),
        (tr!("map-dir-se"), 7.0 * FRAC_PI_4, false),
    ];
    let c = rect.center();
    for (label, a, major) in dirs {
        if !major && !minor {
            continue;
        }
        let north = look.north.filter(|_| a == FRAC_PI_2);
        let color = match north {
            Some((letter, _, _)) => letter,
            None if major => look.major,
            None => look.minor,
        };
        let g = painter.layout_no_wrap(label.into(), font.clone(), color);
        let half_w = rect.width() * 0.5 - g.size().x * 0.5 - pad;
        let half_h = rect.height() * 0.5 - g.size().y * 0.5 - pad;
        let ang = (a + rot).rem_euclid(TAU);
        let (s, co) = ang.sin_cos();
        // ray from the center to the shrunk border
        let tx = if co.abs() > 1e-4 { half_w / co.abs() } else { f32::MAX };
        let ty = if s.abs() > 1e-4 { half_h / s.abs() } else { f32::MAX };
        let t = tx.min(ty);
        let p = pos2(c.x + co * t, c.y - s * t);
        let fits = |p| !blocked(Rect::from_center_size(p, g.size()));
        let room = rect.shrink2(g.size() * 0.5);
        let position = if fits(p) {
            Some(p)
        } else {
            // A card can fill the ray towards the middle. First try the
            // narrow strips beside it, keeping the label near its bearing.
            [6.0, 12.0, 18.0]
                .into_iter()
                .find_map(|step| {
                    [vec2(0.0, step), vec2(0.0, -step), vec2(step, 0.0), vec2(-step, 0.0)]
                        .into_iter()
                        .map(|offset| (p + offset).clamp(room.min, room.max))
                        .find(|&at| fits(at))
                })
                .or_else(|| {
                    (1..=(t / 6.0) as usize)
                        .map(|step| p - vec2(co, -s) * (step as f32 * 6.0))
                        .find(|&at| fits(at))
                })
        };
        if let Some(position) = position {
            if let Some((_, fill, radius)) = north {
                painter.rect_filled(Rect::from_center_size(position, g.size() + vec2(8.0, 2.0)), radius, fill);
            } else if look.shadow {
                painter.text(
                    position + vec2(1.0, 1.0),
                    egui::Align2::CENTER_CENTER,
                    label,
                    font.clone(),
                    Color32::from_black_alpha(200),
                );
            }
            painter.galley(position - g.size() * 0.5, g, color);
        }
    }
}

/// The camera cone (the frustum of LLNetMap::draw): the sector the camera
/// sees, out to the draw distance. The reference viewers fill it flat with
/// MapFrustumColor (white at 10 %) over the marks; here it lies under them,
/// in our own colour lightened, fading towards the draw distance between its
/// two edges.
fn draw_cone(painter: &egui::Painter, apex: Pos2, heading: f32, hfov: f32, radius: f32, own: Color32) {
    let tint = own.lerp_to_gamma(Color32::WHITE, 0.6);
    let (near, far) = (tint.gamma_multiply(0.26), tint.gamma_multiply(0.05));
    let steps = ((hfov * 40.0 / TAU).round() as usize).max(1);
    // a fan of triangles (the sector is convex only up to 180°)
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(apex, near);
    for i in 0..=steps {
        let a = heading - hfov * 0.5 + hfov * i as f32 / steps as f32;
        mesh.colored_vertex(pos2(apex.x + a.cos() * radius, apex.y - a.sin() * radius), far);
    }
    for i in 1..=steps as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    let (first, last) = (mesh.vertices[1].pos, mesh.vertices[steps + 1].pos);
    painter.add(egui::Shape::mesh(mesh));
    let edge = Stroke::new(1.0, tint.gamma_multiply(0.4));
    painter.line_segment([apex, first], edge);
    painter.line_segment([apex, last], edge);
}

/// How far the map has glided from our avatar (0) to the camera (1) after
/// `dt` seconds: towards the camera while it is `detached`, back otherwise,
/// at the pace of the pan's re-centring (LLNetMap::draw).
fn eased_follow(follow: f32, detached: bool, dt: f32) -> f32 {
    let target = if detached { 1.0 } else { 0.0 };
    let next = follow + (target - follow) * (1.0 - (-dt / 0.1f32).exp2());
    if (target - next).abs() < 0.002 { target } else { next }
}

/// The place of the world at the centre of the map: our avatar's (`me`),
/// the camera's (`eye`), or between the two while the map glides.
fn map_origin(me: (f64, f64), eye: (f64, f64), follow: f32) -> (f64, f64) {
    let f = f64::from(follow.clamp(0.0, 1.0));
    (me.0 + (eye.0 - me.0) * f, me.1 + (eye.1 - me.1) * f)
}

/// The radius of the camera's chip and the side of its icon.
const CAMERA_CHIP_RADIUS: f32 = 8.5;
const CAMERA_ICON_SIDE: f32 = 11.0;

/// The camera once it has left our avatar: its icon on a chip at the apex
/// of its cone, coming in as the map glides to it (`opacity`). Ours: the
/// reference viewers only draw the cone.
fn draw_camera(painter: &egui::Painter, p: &Palette, c: Pos2, opacity: f32) {
    painter.circle_filled(c, CAMERA_CHIP_RADIUS, chip_fill(p).gamma_multiply(opacity));
    if let Some(texture) = super::icons::global("camera-filled") {
        let mut mesh = egui::Mesh::with_texture(texture.id());
        mesh.add_rect_with_uv(
            Rect::from_center_size(c, Vec2::splat(CAMERA_ICON_SIDE)),
            Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
            p.ink.gamma_multiply(opacity),
        );
        painter.add(egui::Shape::mesh(mesh));
    }
}

/// Where the mark of the collision parcel goes, with its refusal: on the
/// parcel (`Collision::anchor`), in a region whose parcel cells are known,
/// as its fill (`rasterize_parcels`).
fn refusal_mark(map: &WorldMap) -> Option<RefusalMark> {
    let c = map.collision.as_ref()?;
    let (per_edge, ..) = map.overlays.get(&c.handle)?;
    let (x, y) = c.anchor(*per_edge)?;
    let (ox, oy) = aurora_net::handle_to_origin(c.handle);
    Some(((f64::from(ox) + f64::from(x), f64::from(oy) + f64::from(y)), c.refusal()))
}

/// The mark of the collision parcel: the icon of its refusal in the dark
/// ink of the ban walls' ribbon, on a disc of its color ringed like the
/// other marks. Ours: Firestorm only fills the parcel's cells. `icon` is
/// drawn at its own pixels (`MiniMap::refusal_icon`), so the mark stands on
/// whole pixels.
fn draw_refusal(painter: &egui::Painter, c: Pos2, refusal: Refusal, icon: Option<&egui::TextureHandle>) {
    let scale = painter.pixels_per_point();
    let side = icon.map_or(REFUSAL_ICON_SIDE, |icon| icon.size()[0] as f32 / scale);
    let corner = egui::emath::GuiRounding::round_to_pixels(c - Vec2::splat(side * 0.5), scale);
    let place = Rect::from_min_size(corner, Vec2::splat(side));
    let [r, g, b] = refusal.color();
    draw_dot(painter, place.center(), REFUSAL_RADIUS, Color32::from_rgb(r, g, b), MARK_RING);
    if let Some(icon) = icon {
        let [r, g, b] = Refusal::INK;
        let mut mesh = egui::Mesh::with_texture(icon.id());
        mesh.add_rect_with_uv(place, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::from_rgb(r, g, b));
        painter.add(egui::Shape::mesh(mesh));
    }
}

/// The margin of the scale and of the buttons in their corner of the map.
const CHIP_MARGIN: f32 = 6.0;
const BUTTON_SIDE: f32 = 18.0;
const BUTTON_GAP: f32 = 2.0;
const BUTTON_PAD: f32 = 3.0;

/// Where the four buttons go: the bottom right corner. On the default
/// 200 px map they end before the S of the border.
fn buttons_rect(map: Rect) -> Rect {
    let size = vec2(
        4.0 * BUTTON_SIDE + 3.0 * BUTTON_GAP + 2.0 * BUTTON_PAD,
        BUTTON_SIDE + 2.0 * BUTTON_PAD,
    );
    Rect::from_min_size(map.right_bottom() - Vec2::splat(CHIP_MARGIN) - size, size)
}

/// The length the scale bar stands for: the longest of 1, 2, 5, 10… metres
/// that fits `max` points at `ppm` points per metre.
fn scale_bar_metres(ppm: f32, max: f32) -> Option<u32> {
    [1000, 500, 200, 100, 50, 20, 10, 5, 2, 1]
        .into_iter()
        .find(|metres| *metres as f32 * ppm <= max)
}

/// The scale of the map in its bottom left corner: a bar and the round
/// number of metres it stands for (ours: the reference viewers show none).
/// Left out when it would run into the buttons. Returns where it was drawn.
fn draw_scale(
    painter: &egui::Painter,
    p: &Palette,
    map: Rect,
    ppm: f32,
    radius: egui::CornerRadius,
    buttons: Option<Rect>,
) -> Option<Rect> {
    let metres = scale_bar_metres(ppm, SCALE_BAR_MAX)?;
    let bar = metres as f32 * ppm;
    let label = painter.layout_no_wrap(
        aurora_i18n::tr!("ui-minimap-scale-m", d = aurora_i18n::integer(metres as i64)),
        egui::FontId::proportional(11.0),
        p.ink,
    );
    let size = vec2(6.0 + bar + 5.0 + label.size().x + 6.0, 18.0);
    let chip = Rect::from_min_size(pos2(map.left() + CHIP_MARGIN, map.bottom() - CHIP_MARGIN - size.y), size);
    if buttons.is_some_and(|taken| taken.expand(4.0).intersects(chip)) {
        return None;
    }
    painter.rect_filled(chip, radius, chip_fill(p));
    let (x, y) = (chip.left() + 6.0, chip.center().y + 3.0);
    painter.add(egui::Shape::line(
        vec![pos2(x, y - 4.0), pos2(x, y), pos2(x + bar, y), pos2(x + bar, y - 4.0)],
        Stroke::new(1.2, p.ink),
    ));
    painter.galley(pos2(x + bar + 5.0, chip.center().y - label.size().y * 0.5), label, p.ink);
    Some(chip)
}

/// The tooltip's line for an avatar `dz` metres above (positive) or below
/// the camera: what its chevron stands for, none within `HEIGHT_THRESHOLD`.
fn height_line(dz: f32) -> Option<String> {
    if dz.abs() <= HEIGHT_THRESHOLD {
        return None;
    }
    let d = aurora_i18n::integer(dz.abs().round() as i64);
    Some(if dz > 0.0 {
        aurora_i18n::tr!("ui-minimap-height-above", d = d)
    } else {
        aurora_i18n::tr!("ui-minimap-height-below", d = d)
    })
}

impl MiniMap {
    /// The avatars to ring (LLNetMap::setSelected): the selection of the
    /// People window's list, given before each frame of its map; an empty
    /// one clears the rings.
    pub fn set_selected(&mut self, ids: impl IntoIterator<Item = Uuid>) {
        self.selected.clear();
        self.selected.extend(ids);
    }

    /// The voice levels of this frame (`Voice::levels`: the raw level and
    /// whether the avatar speaks) at `time` seconds, given before each
    /// frame of the map: the dot of an avatar that speaks gets the ring of
    /// its name tag (ours; the reference viewers' maps show no voice).
    pub fn hear(&mut self, levels: &HashMap<Uuid, (f32, bool)>, time: f64) {
        let dt = self
            .heard
            .replace(time)
            .map_or(0.0, |before| (time - before).clamp(0.0, 0.1) as f32);
        if levels.is_empty() && self.voices.is_empty() {
            return;
        }
        for (id, (raw, speaking)) in levels {
            if *speaking || self.voices.contains_key(id) {
                self.voices.entry(*id).or_default().update_raw(*raw, *speaking, dt);
            }
        }
        // one that left the channel fades like one that fell silent
        self.voices.retain(|id, voice| {
            if !levels.contains_key(id) {
                voice.update_raw(0.0, false, dt);
            }
            voice.halo().is_some()
        });
    }

    /// The floater (Ctrl+Shift+M).
    #[allow(clippy::too_many_arguments)]
    pub fn window(
        &mut self,
        ctx: &egui::Context,
        p: &Palette,
        world: &World,
        tiles: &mut MapTiles,
        cam: &MapCamera,
        opts: &mut MapSettings,
        open: &mut bool,
    ) -> Vec<MiniMapAction> {
        let mut actions = Vec::new();
        if !*open {
            return actions;
        }
        let id = egui::Id::unique("minimap");
        super::sound_cues::floater_shown(ctx, id);
        // floater_map.xml: no header nor border, DkGray background at
        // FSMiniMapOpacity (0.66); dragged anywhere, resized by its corner
        let default = default_rect(super::layout::work_area(ctx));
        // its shadow lies under the whole map: it fades with the background
        let opacity = super::surface_opacity::minimap();
        let mut frame = super::widgets::overlay_frame(ctx, p);
        frame.shadow.color = frame.shadow.color.gamma_multiply(opacity / super::surface_opacity::MINIMAP);
        let frame = frame
            .fill(Color32::from_rgba_unmultiplied(
                p.panel.r(),
                p.panel.g(),
                p.panel.b(),
                (opacity * 255.0).round() as u8,
            ))
            .inner_margin(egui::Margin::same(2));
        // Vulpex: the tactical radar is a disc over the world, nothing behind it
        let frame = if crate::combat::tactical_map::active(&opts.tactical) {
            crate::combat::tactical_map::frame(frame)
        } else {
            frame
        };
        // like the floaters, it keeps its corner when the viewer window
        // changes size and snaps to the other windows
        super::widgets::bare_window(
            ctx,
            p,
            "minimap",
            aurora_i18n::tr!("common-mini-map"),
            frame,
            default,
            vec2(64.0, 64.0),
            opts.mini_locked,
            true,
            |ui| {
                // The Legacy Viewer closes the frontmost visible floater, including
                // LLFloaterMap in mouselook. A map hidden with the UI is kept open.
                if super::close_key::take(ctx, id) {
                    *open = false;
                    return;
                }
                super::close_key::shown(ctx, id);
                let size = ui.available_size().max(vec2(60.0, 60.0));
                actions = self.draw(ui, p, world, tiles, cam, opts, size, true);
            },
        );
        if actions.iter().any(|a| matches!(a, MiniMapAction::Close)) {
            *open = false;
        }
        actions
    }

    /// Draw the map in `size` (`interactive`: wheel, drag, menus).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        world: &World,
        tiles: &mut MapTiles,
        cam: &MapCamera,
        opts: &mut MapSettings,
        size: Vec2,
        interactive: bool,
    ) -> Vec<MiniMapAction> {
        let Some(zoom) = self.demo_zoom else {
            return self.paint(ui, p, world, tiles, cam, opts, size, interactive);
        };
        // the demo's own zoom for the time of the frame: what the wheel
        // makes of it stays here, the saved one comes back as it was
        let saved = std::mem::replace(&mut opts.mini_scale, zoom);
        let actions = self.paint(ui, p, world, tiles, cam, opts, size, interactive);
        self.demo_zoom = Some(std::mem::replace(&mut opts.mini_scale, saved));
        actions
    }

    #[allow(clippy::too_many_arguments)]
    fn paint(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        world: &World,
        tiles: &mut MapTiles,
        cam: &MapCamera,
        opts: &mut MapSettings,
        size: Vec2,
        interactive: bool,
    ) -> Vec<MiniMapAction> {
        let mut actions = Vec::new();
        // FIRE-32339: a plain drag moves the floater, Shift + drag pans the
        // map; a locked floater does not move, so any drag pans it
        if !opts.tactical.enabled || !opts.tactical.available() {
            opts.tactical.stop_editing();
        }
        let drawing = interactive && opts.tactical.session.draw.is_some();
        let editing = interactive && opts.tactical.session.editing && !drawing && !ui.input(|i| i.modifiers.shift);
        let pan_drag = !drawing && !editing && (ui.input(|i| i.modifiers.shift) || opts.mini_locked);
        let sense = if !interactive {
            Sense::hover()
        } else if editing || drawing || pan_drag || self.dragging {
            Sense::click_and_drag()
        } else {
            Sense::click()
        };
        let (rect, resp) = ui.allocate_exact_size(size, sense);
        let painter = ui.painter_at(rect);
        let now = Instant::now();
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        opts.mini_scale = opts.mini_scale.clamp(MAP_SCALE_MIN, MAP_SCALE_MAX);
        // Vulpex: past the tactical radar's bezel the map is empty space: no
        // wheel, tooltip, pick, click or menu there (a drag started on the
        // disc goes on)
        let off_disc = crate::combat::tactical_map::active(&opts.tactical)
            && !resp.dragged()
            && resp.hover_pos().is_some_and(|m| !crate::combat::tactical_map::on_disc(rect, m));

        // --- input: wheel zoom, drag pan, auto-center ---
        if interactive && resp.hovered() && !off_disc {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                let old = opts.mini_scale;
                let clicks = -scroll / 50.0;
                opts.mini_scale = (old * MAP_SCALE_ZOOM_FACTOR.powf(-clicks)).clamp(MAP_SCALE_MIN, MAP_SCALE_MAX);
                // keep the pan on the same spot; zoom around the pointer
                // when the map does not re-center itself
                self.pan *= opts.mini_scale / old;
                if !opts.mini_auto_center
                    && let Some(m) = resp.hover_pos()
                {
                    let off = m - rect.center();
                    self.pan -= off * (opts.mini_scale / old) - off;
                }
            }
        }
        self.dragging = interactive && !drawing && !editing && resp.dragged();
        if interactive && resp.hovered() && pan_drag {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        if self.dragging {
            self.pan += resp.drag_delta();
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if opts.mini_auto_center || self.recenter {
            // LLNetMap::draw: pan = lerp(pan, 0, 1 - 2^(-dt / 0.1))
            let k = 1.0 - (-dt / 0.1f32).exp2();
            self.pan *= 1.0 - k;
            if self.pan.x.abs() < 0.5 && self.pan.y.abs() < 0.5 {
                self.pan = Vec2::ZERO;
                self.recenter = false;
            }
        }

        let scale = opts.mini_scale;
        let ppm = scale / 256.0;
        // Vulpex: Combat mode's tactical look is a radar, centred on you with
        // your look direction up; it draws its own ground, blocks and contacts
        let tac = crate::combat::tactical_map::active(&opts.tactical);
        // MiniMapRotate: atan2(at.x, at.y) turns the camera direction up
        let rot = if tac || opts.mini_rotate { cam.dir.x.atan2(cam.dir.y) } else { 0.0 };
        // Centred on our avatar while the camera stays with it, and on the
        // camera once it has left (`MapCamera::detached`), gliding from one
        // to the other. Deliberate difference: LLNetMap::draw always centres
        // the map on the camera (gAgentCamera.getCameraPositionAgent) and
        // draws us off its centre, so the whole map slides under its frame
        // when the camera orbits the avatar
        self.follow = eased_follow(self.follow, cam.detached, dt);
        let me_g = to_global(world, world.agent.position);
        let eye = to_global(world, cam.pos);
        // the radar always follows you
        let camera = if tac {
            self.pan = Vec2::ZERO;
            me_g
        } else {
            map_origin(me_g, eye, self.follow)
        };
        let view = View::new(rect.center() + self.pan, camera, ppm, rot);

        // --- region tiles (the floater's background shows elsewhere) ---
        let main = world.main_region;
        let mut regions: Vec<_> = world.regions.values().collect();
        regions.sort_by_key(|r| Some(r.handle) == main);
        if tac {
            regions.clear();
            // the prims are the map's own layer, cut to the disc, between
            // the ground and the grid
            self.tactical.ground(&painter, &view, rect, world, &opts.tactical);
            let from = crate::combat::tactical_map::painter_len(&painter);
            self.prims.draw(ui, rect, &view, world, opts, now);
            crate::combat::tactical_map::clip_painted(&painter, from, view.center, crate::combat::tactical_map::radar_radius(rect));
            self.tactical.under(&painter, &view, rect, world, &mut opts.tactical, now);
        }
        for r in regions {
            let (ox, oy) = aurora_net::handle_to_origin(r.handle);
            let (w, h) = (r.heightmap.size_x.max(256), r.heightmap.size_y.max(256));
            let tint = if Some(r.handle) == main { TILE_TINT } else { NEIGHBOUR_TINT };
            let corners = |x0: f64, y0: f64, sx: f64, sy: f64| {
                [
                    view.to_screen(x0, y0 + sy),
                    view.to_screen(x0 + sx, y0 + sy),
                    view.to_screen(x0 + sx, y0),
                    view.to_screen(x0, y0),
                ]
            };
            let bounds = Rect::from_points(&corners(ox as f64, oy as f64, w as f64, h as f64));
            if !bounds.intersects(rect) {
                continue;
            }
            let mut all = true;
            let mut ready = Vec::new();
            for ty in 0..h / 256 {
                for tx in 0..w / 256 {
                    let (gx, gy) = (ox / 256 + tx, oy / 256 + ty);
                    match tiles.get(1, gx, gy, true) {
                        Ok(t) => ready.push((t, gx, gy)),
                        Err(_) => all = false,
                    }
                }
            }
            if !all && let Some(t) = self.local_terrain(ui.ctx(), world, r, now) {
                textured_quad(&painter, t, corners(ox as f64, oy as f64, w as f64, h as f64), tint);
            }
            for (t, gx, gy) in ready {
                textured_quad(&painter, t.id(), corners(gx as f64 * 256.0, gy as f64 * 256.0, 256.0, 256.0), tint);
            }
        }

        // --- the prims, as the ground they cover ---
        if opts.mini_objects && !tac {
            self.prims.draw(ui, rect, &view, world, opts, now);
        } else if !tac {
            self.prims = prims::Prims::default();
        }

        // --- parcel lines (a CPU raster, drawn rotated) ---
        let diag = rect.width().hypot(rect.height());
        let img = ((diag * 0.5).max(1.0).log2().ceil().exp2() as usize).clamp(64, 512);
        let cam_g = view.to_global(rect.center());
        if opts.mini_property_lines && !tac {
            let overlay_gen = world.map.overlay_generation;
            // (drawn again at once when Show changes what fills the cells,
            // as the collision parcel's mark comes and goes)
            let filled = (opts.mini_for_sale, opts.mini_collision);
            let stale = self.parcels_filled != filled
                || self.parcels.as_ref().is_none_or(|r| {
                    r.scale != scale
                        || r.size != img
                        || r.generation != overlay_gen
                        || (r.center.0 - cam_g.0).hypot(r.center.1 - cam_g.1) > PARCEL_RECENTER_M
                });
            if stale {
                self.parcels_filled = filled;
                let tpm = img as f32 / (diag / ppm);
                let ci = rasterize_parcels(world, cam_g, img, tpm, opts.mini_for_sale, opts.mini_collision);
                self.parcels = Some(store_raster(
                    ui.ctx(),
                    self.parcels.take(),
                    "minimap-parcels",
                    ci,
                    cam_g,
                    tpm,
                    img,
                    scale,
                    overlay_gen,
                ));
            }
            if let Some(r) = &self.parcels {
                draw_raster(&painter, &view, r);
            }
        } else {
            self.parcels = None;
        }
        // (the collision parcel's mark goes with its filled cells)
        let refused = (opts.mini_property_lines && opts.mini_collision)
            .then(|| self.refusal_mark(world))
            .flatten();

        let k = super::colors::get();
        let own = super::colors::c(k.map_me);

        // --- camera cone: points up when rotating, else along the camera;
        // under the marks, where the reference viewers draw it over them ---
        // (Vulpex: the radar's cone starts at you and stops at the edge of its disc)
        let heading = if tac || opts.mini_rotate { FRAC_PI_2 } else { cam.dir.y.atan2(cam.dir.x) };
        let apex = if tac { view.to_screen(camera.0, camera.1) } else { view.to_screen(eye.0, eye.1) };
        let cone = if tac {
            (cam.far * ppm).min(crate::combat::tactical_map::radar_radius(rect))
        } else {
            cam.far * ppm
        };
        draw_cone(&painter, apex, heading, cam.hfov.clamp(0.1, PI * 0.95), cone, own);
        // the camera itself once it has left the avatar, under the marks
        if self.follow > 0.0 && !tac {
            draw_camera(&painter, p, apex, self.follow);
        }

        // --- the collision parcel's mark, under the avatars ---
        if let Some(((gx, gy), refusal)) = refused {
            let at = view.to_screen(gx, gy);
            if rect.expand(REFUSAL_RADIUS).contains(at) {
                let icon = self.refusal_icon(ui.ctx(), refusal);
                draw_refusal(&painter, at, refusal, icon.as_ref());
            }
        }

        // --- avatars ---
        let dot_r = (DOT_SCALE * ppm).max(MIN_DOT_RADIUS);
        let pointer = resp.hover_pos().filter(|_| !off_disc);
        // Vulpex: what is painted from here to the tracking beacon is cut to
        // the radar's disc (contacts, markers, pings and their labels)
        let clip_from = tac.then(|| crate::combat::tactical_map::painter_len(&painter));
        let mut closest: Option<(f32, Uuid, Vec3, bool)> = None;
        let mut under: Vec<Uuid> = Vec::new();
        // Vulpex: the radar draws each side (Combat > Sides) in its colour
        let sides = &opts.tactical.sides;
        let (friendly_ids, hostile_ids) = if tac {
            sides.resolve(world, &opts.tactical.recipients, crate::combat::sides::nearby(world))
        } else {
            Default::default()
        };
        let class_of = |id: &Uuid| {
            if hostile_ids.contains(id) {
                crate::combat::sides::Class::Hostile
            } else if friendly_ids.contains(id) {
                crate::combat::sides::Class::Friendly
            } else {
                crate::combat::sides::Class::Unmarked
            }
        };
        let contact_color = |id: &Uuid, class| {
            crate::combat::tactical::color(sides.custom_color(id).unwrap_or(match class {
                crate::combat::sides::Class::Friendly => sides.friendly_color,
                crate::combat::sides::Class::Hostile => sides.hostile_color,
                crate::combat::sides::Class::Unmarked => sides.unmarked_color,
            }))
        };
        let me_pos = world.agent.position;
        let sim = crate::combat::tactical_map::main_bounds(world);
        let radar_r = crate::combat::tactical_map::radar_radius(rect);
        let (mut dots, loaded) = avatars_of_pass(ui.ctx(), world);
        self.glide.step(&mut dots[loaded..], now);
        for (id, pos, known) in dots {
            let g = to_global(world, pos);
            let sp = view.to_screen(g.0, g.1);
            // Vulpex: the radar shows the sim you are on only, and pins those
            // past its disc on the bezel
            let pin_dir = if tac {
                if !crate::combat::tactical_map::in_sim(sim, g) {
                    continue;
                }
                if crate::combat::tactical_map::hidden_by_height(&opts.tactical, known.then_some(pos.z - me_pos.z)) {
                    continue;
                }
                crate::combat::tactical_map::ring_direction(view.center, radar_r, sp)
            } else {
                None
            };
            // the avatars selected in People › Near you (LLNetMap::draw,
            // indra/newview/llnetmap.cpp, fed by FSPanelRadar::onRadarListCommitted,
            // fspanelradar.cpp): a ring in view, an arrow on the border out of
            // it. Deliberate differences: every selected avatar is ringed, as
            // LLPanelPeople::onAvatarListCommitted (llpanelpeople.cpp) did,
            // where the Legacy Viewer rings only the first selected row
            // (getSelectedValue); the rings go when the selection is cleared
            // (the Legacy Viewer keeps the last one); out of view, the
            // beacon's arrow instead of drawTrackingCircle's arc
            let Some(mark) = pin_dir
                .map(Mark::Ring)
                .or_else(|| avatar_mark(rect, sp, dot_r, self.selected.contains(&id)))
            else {
                continue;
            };
            match mark {
                Mark::Border => {
                    draw_tracking(&painter, rect, sp, avatar_color(world, &id), 0.0, None);
                    continue;
                }
                Mark::Ring(dir) => {
                    let radar = contact_color(&id, class_of(&id));
                    let distance = if known {
                        (pos - me_pos).length()
                    } else {
                        (pos - me_pos).truncate().length()
                    };
                    self.tactical.pin(dir, radar, distance, false);
                    continue;
                }
                Mark::Dot { .. } if tac => {
                    let class = class_of(&id);
                    let radar = contact_color(&id, class);
                    let tag = if opts.tactical.map_names {
                        crate::combat::tactical_map::tag(class, || avatar_name(world, &id, MiniAvatarNameFormat::Display), pos, me_pos)
                    } else {
                        String::new()
                    };
                    let dz = known.then_some(pos.z - me_pos.z);
                    let area = crate::combat::tactical_map::contact(
                        &painter,
                        sp,
                        dot_r,
                        radar,
                        dz,
                        crate::combat::tactical_map::band(&opts.tactical),
                        &tag,
                    );
                    self.tactical.take(area);
                }
                Mark::Dot { ring } => {
                    let col = avatar_color(world, &id);
                    // unknown height: shown above while the camera is under 1020 m
                    let dz = if known {
                        Some(pos.z - cam.pos.z)
                    } else if cam.pos.z < COARSE_MAX_Z {
                        Some(f32::MAX)
                    } else {
                        None
                    };
                    if ring {
                        draw_selected(&painter, sp, dot_r, col, dz);
                    }
                    if let Some(halo) = self.voices.get(&id).and_then(|voice| voice.halo()) {
                        draw_voice(&painter, p, sp, dot_r, halo);
                    }
                    draw_avatar(&painter, sp, dot_r, col, dz);
                }
            }
            if let Some(m) = pointer {
                let d = sp.distance(m);
                if d < dot_r * PICK_SCALE {
                    under.push(id);
                    if closest.as_ref().is_none_or(|c| d < c.0) {
                        closest = Some((d, id, pos, known));
                    }
                }
            }
        }

        // --- tracking ---
        opts.tactical.prune();
        // the radar keeps the ping names off you and the contacts' tags
        if tac {
            let me = to_global(world, world.agent.position);
            self.tactical.take(crate::combat::tactical_map::me_area(&view, me, dot_r));
            opts.tactical
                .map(&painter, &view, world, self.tactical.ping_names((view.center, radar_r)));
        }
        if let Some(t) = &world.map.track {
            let sp = view.to_screen(t.x, t.y);
            draw_tracking(&painter, rect, sp, TRACK_COLOR, t.z - cam.pos.z, None);
        }
        if let Some(from) = clip_from {
            crate::combat::tactical_map::clip_painted(&painter, from, view.center, radar_r);
            // the pings and the tracked place past the disc: pins on its bezel
            let me_g = to_global(world, me_pos);
            let pings = opts.tactical.session.pings.iter().filter(|_| opts.tactical.pings_enabled);
            let places = pings
                .map(|p| (p.marker.position, crate::combat::tactical::color(p.marker.color)))
                .chain(world.map.track.iter().map(|t| ([t.x, t.y, t.z as f64], TRACK_COLOR)));
            for (at, color) in places {
                let sp = view.to_screen(at[0], at[1]);
                if let Some(dir) = crate::combat::tactical_map::ring_direction(view.center, radar_r, sp) {
                    let distance = ((at[0] - me_g.0).hypot(at[1] - me_g.1) as f32).hypot(at[2] as f32 - me_pos.z);
                    self.tactical.pin(dir, color, distance, true);
                }
            }
        }

        // --- chat rings: the region's whisper, say and shout ranges (10,
        // 20 and 100 m unless an OpenSim region says otherwise) ---
        // (the radar has its own range rings)
        let me = world.agent.position;
        let gme = to_global(world, me);
        let me_at = view.to_screen(gme.0, gme.1);
        if k.map_ranges && !tac {
            let ranges = crate::world::radar::chat_ranges();
            for (on, r, col) in [
                (k.map_whisper_on, ranges.whisper, k.map_whisper),
                (k.map_say_on, ranges.say, k.map_say),
                (k.map_shout_on, ranges.shout, k.map_shout),
            ] {
                if on {
                    painter.circle_stroke(me_at, r * ppm - 1.0, Stroke::new(1.5, super::colors::c(col)));
                }
            }
        }

        // --- self, over its rings; out of the frame of a map that follows
        // the camera, an arrow on the border points back at us (ours) ---
        if tac {
            crate::combat::tactical_map::me(&painter, &view, gme, world.agent.yaw, dot_r);
        } else if self.follow > 0.0 && !rect.expand(dot_r).contains(me_at) {
            draw_tracking(&painter, rect, me_at, own, 0.0, None);
        } else {
            if let Some(halo) = self.voices.get(&world.agent_id).and_then(|voice| voice.halo()) {
                draw_voice(&painter, p, me_at, dot_r + 1.0, halo);
            }
            let facing = world.agent.forward();
            draw_self_heading(&painter, me_at, dot_r + 1.0, own, view.dir_to_screen(facing.x, facing.y));
        }

        // --- pick disk ---
        if interactive && let Some(m) = pointer {
            painter.circle_filled(m, dot_r * PICK_SCALE, FRUSTUM);
        }

        // --- scale, buttons and compass: the letters move off the other two ---
        // (the radar's disc has neither buttons nor scale chip)
        let radius = ui.visuals().widgets.inactive.corner_radius;
        let room = rect.width() >= 150.0 && rect.height() >= 110.0 && !tac;
        let buttons = (interactive && room && ui.rect_contains_pointer(rect)).then(|| buttons_rect(rect));
        let scale_chip = if room {
            draw_scale(&painter, p, rect, ppm, radius, buttons)
        } else {
            None
        };
        if tac {
            // the radar's bezel carries the compass
            self.tactical.over(&painter, &view, rect, world, &opts.tactical);
        } else {
            let look = Directions {
                north: Some((p.ink, chip_fill(p), radius)),
                major: LETTERS,
                minor: LETTERS.gamma_multiply(0.75),
                shadow: true,
                minor_from: Some(MINOR_DIRECTIONS_MIN_SIDE),
            };
            draw_directions_styled(&painter, rect, rot, 12.0, &look, |label| {
                [buttons, scale_chip].into_iter().flatten().any(|taken| taken.intersects(label))
            });
        }

        if interactive && let Some(draft) = &self.side_color {
            if !tac
                || !opts.tactical.sides.enabled
                || world.rlva.has("shownames")
                || draft.ids.iter().any(|id| !on_map(world, id) || !names_allowed(world, id))
            {
                self.side_color = None;
            }
            crate::ui::combat_sides::ColorDraft::show(&mut self.side_color, ui.ctx(), p, &mut opts.tactical);
        }
        if !interactive || off_disc {
            return actions;
        }

        // Drawing claims its primary clicks and drags before teleport/window gestures.
        if drawing {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
            text_shadow(
                &painter,
                rect.left_top() + vec2(8.0, 8.0),
                egui::Align2::LEFT_TOP,
                aurora_i18n::tr!("tactical-draw-help"),
                12.0,
                p.ink,
            );
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                opts.tactical.session.clear_stroke();
            } else if let Some(pointer) = resp.hover_pos() {
                let (x, y) = view.to_global(pointer);
                let point = [x, y, world.agent.position.z as f64];
                if let (Some(start), Some(shape)) = (opts.tactical.session.drawing_start, opts.tactical.session.draw)
                    && let Some(preview) = crate::combat::tactical::Marker::drawn(shape, start, point, opts.tactical.colors[2])
                {
                    opts.tactical.paint_map(&painter, &view, &preview);
                }
                if resp.clicked_by(egui::PointerButton::Primary) {
                    if let Some(start) = opts.tactical.session.drawing_start {
                        if let Some(shape) = opts.tactical.session.draw
                            && let Some(marker) = crate::combat::tactical::Marker::drawn(shape, start, point, opts.tactical.colors[2])
                            && opts.tactical.markers.len() < 256
                        {
                            opts.tactical.sync_history();
                            let before = opts.tactical.snapshot();
                            opts.tactical.markers.push(marker);
                            opts.tactical.push_undo(before);
                            opts.tactical.session.clear_stroke();
                        }
                    } else {
                        opts.tactical.session.drawing_start = Some(point);
                    }
                }
            }
            return actions;
        }

        if editing {
            let cfg = &mut opts.tactical;
            cfg.sync_history();
            let (shift, command) = ui.input(|i| (i.modifiers.shift, i.modifiers.command));
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                cfg.cancel_gesture();
                cfg.session.editing = false;
                return actions;
            }
            let can_edit = |cfg: &crate::combat::tactical::Settings, m: &crate::combat::tactical::Marker| cfg.shown(m) && !cfg.frozen(m);
            if resp.hovered() && cfg.session.edit_drag.is_none() {
                let pressed = |key| ui.input(|i| i.key_pressed(key));
                if command && pressed(egui::Key::Z) && !shift {
                    cfg.undo();
                } else if command && (pressed(egui::Key::Y) || (shift && pressed(egui::Key::Z))) {
                    cfg.redo();
                } else if pressed(egui::Key::Delete) && cfg.markers.iter().any(|m| m.selected && can_edit(cfg, m)) {
                    let before = cfg.snapshot();
                    let keep: Vec<_> = cfg.markers.iter().filter(|m| !(m.selected && can_edit(cfg, m))).cloned().collect();
                    cfg.markers = keep;
                    cfg.push_undo(before);
                }
            }
            let press = (resp.drag_started_by(egui::PointerButton::Primary)
                || resp.clicked_by(egui::PointerButton::Primary)
                || resp.secondary_clicked())
            .then(|| ui.input(|i| i.pointer.press_origin()).or(resp.interact_pointer_pos()))
            .flatten();
            if let Some(at) = press {
                let primary = !resp.secondary_clicked();
                // a handle of the only selected marker, else a marker, else a miss
                let single = cfg.markers.iter().filter(|m| m.selected).count() == 1;
                let handle = cfg.markers.iter().find(|m| m.selected && single && can_edit(cfg, m)).and_then(|m| {
                    crate::ui::combat_annotate::handle_at(&view, m, at)
                        .filter(|h| !matches!(h, crate::ui::combat_annotate::Handle::Edge(_)))
                        .map(|h| (h, m.clone()))
                });
                if let Some((handle, original)) = handle.filter(|_| primary) {
                    cfg.session.edit_drag = Some(crate::combat::tactical::EditGesture::Handle {
                        handle,
                        original,
                        before: cfg.snapshot(),
                    });
                } else {
                    let hit = crate::ui::combat_annotate::pick(&view, cfg.markers.iter().filter(|m| can_edit(cfg, m)), at);
                    match hit {
                        Some(id) => {
                            let was = cfg.markers.iter().any(|m| m.id == id && m.selected);
                            if shift && primary {
                                if let Some(m) = cfg.markers.iter_mut().find(|m| m.id == id) {
                                    m.selected = !was;
                                }
                            } else if !was {
                                for m in &mut cfg.markers {
                                    m.selected = m.id == id;
                                }
                            }
                            let (x, y) = view.to_global(at);
                            let originals: Vec<_> = cfg.markers.iter().filter(|m| m.selected && can_edit(cfg, m)).cloned().collect();
                            if primary && !originals.is_empty() {
                                cfg.session.edit_drag = Some(crate::combat::tactical::EditGesture::Move {
                                    start: [x, y],
                                    originals,
                                    before: cfg.snapshot(),
                                });
                            }
                        }
                        None if primary && !shift => {
                            for m in &mut cfg.markers {
                                m.selected = false;
                            }
                        }
                        None => {}
                    }
                }
                if resp.double_clicked_by(egui::PointerButton::Primary)
                    && crate::ui::combat_annotate::pick(&view, cfg.markers.iter().filter(|m| can_edit(cfg, m)), at).is_some()
                {
                    cfg.session.edit_drag = None;
                    actions.push(MiniMapAction::OpenMarkerEditor);
                }
            }
            if resp.dragged_by(egui::PointerButton::Primary)
                && let Some(pointer) = resp.interact_pointer_pos()
            {
                let (x, y) = view.to_global(pointer);
                match cfg.session.edit_drag.clone() {
                    Some(crate::combat::tactical::EditGesture::Move { start, originals, .. }) => {
                        for original in &originals {
                            if let Some(m) = cfg.markers.iter_mut().find(|m| m.id == original.id) {
                                *m = original.clone();
                                crate::ui::combat_annotate::translate(m, x - start[0], y - start[1]);
                            }
                        }
                    }
                    Some(crate::combat::tactical::EditGesture::Handle { handle, original, .. }) => {
                        if let Some(m) = cfg.markers.iter_mut().find(|m| m.id == original.id) {
                            crate::ui::combat_annotate::drag_handle(m, &original, handle, [x, y], shift, shift);
                        }
                    }
                    None => {}
                }
            }
            if resp.drag_stopped_by(egui::PointerButton::Primary)
                || (cfg.session.edit_drag.is_some() && resp.clicked_by(egui::PointerButton::Primary))
            {
                if let Some(gesture) = cfg.session.edit_drag.take() {
                    let before = gesture.before().clone();
                    if before.markers != cfg.markers {
                        cfg.push_undo(before);
                    }
                }
                cfg.save_set();
            }
            // the selection: a frame around each, handles on the only one
            for marker in cfg.markers.iter().filter(|m| m.selected) {
                if let Some((lo, hi)) = crate::ui::combat_annotate::bounds(marker) {
                    let r = Rect::from_two_pos(view.to_screen(lo[0], lo[1]), view.to_screen(hi[0], hi[1])).expand(8.0);
                    painter.rect_stroke(r, 0.0, Stroke::new(1.0, p.violet_light), egui::StrokeKind::Outside);
                }
            }
            if let [marker] = cfg.markers.iter().filter(|m| m.selected).collect::<Vec<_>>().as_slice() {
                for (handle, at) in crate::ui::combat_annotate::handles(&view, marker) {
                    if matches!(handle, crate::ui::combat_annotate::Handle::Edge(_)) {
                        continue;
                    }
                    let r = Rect::from_center_size(at, vec2(8.0, 8.0));
                    painter.rect_filled(r, 0.0, p.ink);
                    painter.rect_stroke(r, 0.0, Stroke::new(1.5, p.violet), egui::StrokeKind::Outside);
                }
            }
            let z = world.agent.position.z as f64;
            let (hx, hy) = resp.hover_pos().map_or((0.0, 0.0), |at| view.to_global(at));
            menu::context_menu(&resp, p, |ui| {
                let mut open_editor = false;
                let mut duplicate = false;
                let mut delete = false;
                if let Some(marker) = cfg.markers.iter_mut().find(|m| m.selected) {
                    ui.add(
                        egui::TextEdit::singleline(&mut marker.name)
                            .char_limit(128)
                            .hint_text(aurora_i18n::tr!("combat-editor-name-hint")),
                    );
                    crate::ui::widgets::color_button(ui, p, "marker-edit-color", &mut marker.color, true);
                    duplicate = menu::item(ui, p, "copy-filled", aurora_i18n::tr!("combat-editor-duplicate"));
                    delete = menu::item(ui, p, "trash-filled", aurora_i18n::tr!("tactical-remove"));
                } else {
                    if let Some(shape) = marker_creation_menu(ui, p) {
                        cfg.place_marker(shape, [hx, hy, z]);
                    }
                }
                open_editor |= menu::item(ui, p, "pencil-filled", aurora_i18n::tr!("combat-editor-open"));
                menu::toggle(ui, p, "edit", aurora_i18n::tr!("tactical-edit"), &mut cfg.session.editing);
                if duplicate {
                    let before = cfg.snapshot();
                    let copies: Vec<_> = cfg.markers.iter().filter(|m| m.selected).cloned().collect();
                    for m in &mut cfg.markers {
                        m.selected = false;
                    }
                    for mut m in copies {
                        if cfg.markers.len() >= 256 {
                            break;
                        }
                        m.id = Uuid::new_v4();
                        m.selected = true;
                        crate::ui::combat_annotate::translate(&mut m, 4.0, -4.0);
                        cfg.markers.push(m);
                    }
                    cfg.push_undo(before);
                }
                if delete {
                    let before = cfg.snapshot();
                    cfg.markers.retain(|m| !m.selected);
                    cfg.push_undo(before);
                }
                if open_editor {
                    actions.push(MiniMapAction::OpenMarkerEditor);
                }
            });
            return actions;
        }

        // --- buttons, while the pointer is on the map: the zoom of the
        // wheel and two entries of the menu, one click away (ours) ---
        if let Some(bar) = buttons {
            painter.rect_filled(bar, radius, chip_fill(p));
            let mut row = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(bar.shrink(BUTTON_PAD))
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            row.spacing_mut().item_spacing = vec2(BUTTON_GAP, 0.0);
            let mut zoom = None;
            if super::widgets::icon_button_sized(
                &mut row,
                p,
                "minus",
                aurora_i18n::tr!("ui-worldmap-zoom-out"),
                opts.mini_scale > MAP_SCALE_MIN,
                BUTTON_SIDE,
            ) {
                zoom = Some(1.0 / BUTTON_ZOOM_FACTOR);
            }
            if super::widgets::icon_button_sized(
                &mut row,
                p,
                "plus",
                aurora_i18n::tr!("ui-worldmap-zoom-in"),
                opts.mini_scale < MAP_SCALE_MAX,
                BUTTON_SIDE,
            ) {
                zoom = Some(BUTTON_ZOOM_FACTOR);
            }
            if let Some(factor) = zoom {
                let zoomed = (opts.mini_scale * factor).clamp(MAP_SCALE_MIN, MAP_SCALE_MAX);
                self.pan *= zoomed / opts.mini_scale;
                opts.mini_scale = zoomed;
            }
            if super::widgets::icon_toggle_sized(
                &mut row,
                p,
                "compass-filled",
                aurora_i18n::tr!("ui-minimap-north-up"),
                !opts.mini_rotate,
                BUTTON_SIDE,
            ) {
                opts.mini_rotate = !opts.mini_rotate;
            }
            // greyed with the world map itself (RLVa @showworldmap)
            if super::widgets::icon_button_sized(
                &mut row,
                p,
                "map",
                aurora_i18n::tr!("common-world-map"),
                !world.rlva.has("showworldmap"),
                BUTTON_SIDE,
            ) {
                actions.push(MiniMapAction::OpenWorldMap);
            }
        }

        // --- tooltip ---
        if let Some((_, id, pos, known)) = closest.filter(|_| resp.hovered() && !resp.dragged()) {
            let d = if known {
                pos.distance(me)
            } else {
                pos.truncate().distance(me.truncate())
            };
            let name = avatar_name(world, &id, opts.mini_avatar_name_format);
            let mut tip = aurora_i18n::tr!(
                "status-name-distance-d-m",
                name = name.to_string(),
                d = aurora_i18n::number_text(&format!("{:.2}", d))
            );
            // what its chevron says: how far above or below the camera
            if let Some(height) = known.then(|| height_line(pos.z - cam.pos.z)).flatten() {
                tip.push('\n');
                tip.push_str(&height);
            }
            resp.clone().on_hover_text_at_pointer(tip);
        } else if let Some(m) = pointer.filter(|_| resp.hovered() && !resp.dragged()) {
            let g = view.to_global(m);
            let mut lines = Vec::new();
            let name = world
                .regions
                .values()
                .find(|r| {
                    let (ox, oy) = aurora_net::handle_to_origin(r.handle);
                    g.0 >= ox as f64 && g.1 >= oy as f64 && g.0 < (ox + r.heightmap.size_x) as f64 && g.1 < (oy + r.heightmap.size_y) as f64
                })
                .map(|r| r.name.clone())
                .or_else(|| world.map.sim_at_global(g.0, g.1).map(|(_, s)| s.name.clone()));
            if let Some(n) = name.filter(|n| !n.is_empty()) {
                let n = if world.rlva.has("showloc") {
                    aurora_i18n::tr!("rlva-hidden-region").to_owned()
                } else {
                    n
                };
                lines.push(aurora_i18n::tr!("ui-minimap-region", n = n.to_string()));
            }
            match opts.mini_double_click {
                1 => lines.push(aurora_i18n::tr!("ui-minimap-double-click-to-open-the-map").into()),
                2 => lines.push(aurora_i18n::tr!("ui-minimap-double-click-to-teleport").into()),
                _ => {}
            }
            if !lines.is_empty() {
                resp.clone().on_hover_text_at_pointer(lines.join("\n"));
            }
        }

        // --- double click (FSNetMapDoubleClickAction) ---
        if resp.double_clicked()
            && let Some(m) = resp.interact_pointer_pos()
        {
            let (x, y) = view.to_global(m);
            let z = to_global_z(world, x, y);
            match opts.mini_double_click {
                1 => {
                    if world.map.track.is_none() {
                        actions.push(MiniMapAction::Track { x, y, z });
                    }
                    actions.push(MiniMapAction::OpenWorldMap);
                }
                2 => actions.push(MiniMapAction::Teleport { x, y, z }),
                _ => {}
            }
        }

        // --- context menu (menu_mini_map.xml) ---
        if resp.secondary_clicked()
            && let Some(m) = resp.interact_pointer_pos()
        {
            self.popup = Some((view.to_global(m), under.clone()));
        }
        menu::context_menu(&resp, p, |ui| {
            let Some(((px, py), mut avs)) = self.popup.clone() else {
                ui.close();
                return;
            };
            // Recheck the picked avatars while their menu is open: they can leave.
            avs.retain(|id| on_map(world, id));
            // LLNetMap::handleRightMouseDown greys identity actions for everyone
            // under @shownames, including its exceptions.
            let can_show_names = !world.rlva.has("shownames") && avs.iter().all(|id| names_allowed(world, id));
            if tac && opts.tactical.sides.enabled && can_show_names && !avs.is_empty() {
                if avs.len() > 1 {
                    let label = aurora_i18n::tr!("sides-stack", count = avs.len());
                    menu::submenu(ui, p, "users", &label, true, |ui| {
                        crate::ui::combat_sides::contact_menu(ui, p, &mut opts.tactical, &mut self.side_color, &avs, &label);
                    });
                }
                for &id in &avs {
                    let name = avatar_name(world, &id, opts.mini_avatar_name_format);
                    if avs.len() == 1 {
                        crate::ui::combat_sides::contact_menu(ui, p, &mut opts.tactical, &mut self.side_color, &[id], &name);
                    } else {
                        ui.push_id(id, |ui| {
                            menu::submenu(ui, p, "user-filled", &name, true, |ui| {
                                crate::ui::combat_sides::contact_menu(ui, p, &mut opts.tactical, &mut self.side_color, &[id], &name);
                            });
                        });
                    }
                }
                menu::separator(ui, p);
            }
            if opts.tactical.available() {
                let at = [px, py, world.agent.position.z as f64];
                if opts.tactical.pings_enabled {
                    menu::submenu(ui, p, "flag-filled", aurora_i18n::tr!("combat-menu-ping"), true, |ui| {
                        for kind in 0..4 {
                            let icon = opts.tactical.icons[kind].clone();
                            if menu::item(ui, p, &icon, crate::combat::tactical::kind_name(kind)) {
                                opts.tactical.ping(at, kind);
                            }
                        }
                    });
                }
                menu::submenu(ui, p, "map-pin-filled", aurora_i18n::tr!("combat-menu-markers"), true, |ui| {
                    if opts.tactical.enabled {
                        if let Some(shape) = marker_creation_menu(ui, p) {
                            opts.tactical.place_marker(shape, at);
                        }
                        menu::submenu(ui, p, "pencil-filled", aurora_i18n::tr!("combat-menu-draw"), true, |ui| {
                            for shape in [crate::combat::tactical::Shape::Rectangle, crate::combat::tactical::Shape::Line] {
                                if menu::item(ui, p, crate::ui::combat_editor::shape_icon(shape), shape.label()) {
                                    opts.tactical.session.draw = Some(shape);
                                    opts.tactical.session.drawing_start = None;
                                }
                            }
                        });
                        menu::toggle(
                            ui,
                            p,
                            "pointer-filled",
                            aurora_i18n::tr!("tactical-edit"),
                            &mut opts.tactical.session.editing,
                        );
                        if menu::item(ui, p, "pencil-filled", aurora_i18n::tr!("combat-editor-open")) {
                            actions.push(MiniMapAction::OpenMarkerEditor);
                        }
                    }
                });
                menu::separator(ui, p);
            }
            if let Some(&first) = avs.first() {
                if avs.len() == 1 {
                    if menu::item_if(ui, p, "user-filled", aurora_i18n::tr!("common-view-profile"), can_show_names) {
                        actions.push(MiniMapAction::Profile(first));
                    }
                } else {
                    // "View profile ▸" lists the avatars under the pointer
                    menu::submenu(
                        ui,
                        p,
                        "user-filled",
                        aurora_i18n::tr!("common-view-profile"),
                        can_show_names,
                        |ui| {
                            for id in &avs {
                                if menu::item(ui, p, "user-filled", &avatar_name(world, id, opts.mini_avatar_name_format)) {
                                    actions.push(MiniMapAction::Profile(*id));
                                }
                            }
                        },
                    );
                }
                menu::todo(ui, p, "users-group", aurora_i18n::tr!("common-add-to-contact-set"));
                if menu::item(ui, p, "zoom-in-filled", aurora_i18n::tr!("common-zoom-2")) {
                    context::request(ui.ctx(), CtxAction::ZoomAvatar(first));
                }
                menu::todo(ui, p, "eye-filled", aurora_i18n::tr!("common-look-toward-avatar"));
                // Mark ▸ (Minimap.Mark): the avatars under the pointer
                if tac && opts.tactical.sides.enabled {
                    use super::avatar_marks::{Choice, choices};
                    let cfg = &mut opts.tactical;
                    let marked = avs.iter().any(|id| cfg.sides.custom.contains_key(id));
                    if let Some(action) = choices(ui, p, can_show_names, marked, !cfg.sides.custom.is_empty(), &cfg.sides.palette) {
                        match action {
                            Choice::Custom => {
                                let label = if avs.len() == 1 {
                                    avatar_name(world, &first, opts.mini_avatar_name_format)
                                } else {
                                    aurora_i18n::tr!("sides-stack", count = avs.len()).to_string()
                                };
                                self.side_color = Some(crate::ui::combat_sides::ColorDraft::new(cfg, &avs, label));
                            }
                            Choice::Set([r, g, b]) => {
                                for &id in &avs {
                                    cfg.sides.set_custom(id, [r, g, b, 255]);
                                }
                                cfg.mark_unsaved();
                            }
                            Choice::Clear => {
                                for id in &avs {
                                    cfg.sides.custom.remove(id);
                                }
                                cfg.mark_unsaved();
                            }
                            Choice::ClearAll => {
                                cfg.sides.custom.clear();
                                cfg.mark_unsaved();
                            }
                        }
                    }
                } else {
                    super::avatar_marks::submenu(ui, p, world, &avs, AvatarList::MiniMap);
                }
                // "More…": the radar menu of the nearest avatar
                menu::submenu(ui, p, "dots-filled", aurora_i18n::tr!("ui-minimap-more"), can_show_names, |ui| {
                    context::avatar_list_menu(ui, p, world, first, AvatarList::MiniMap)
                });
                menu::separator(ui, p);
            }
            if menu::item(ui, p, "current-location-filled", aurora_i18n::tr!("common-follow")) {
                actions.push(MiniMapAction::Track {
                    x: px,
                    y: py,
                    z: to_global_z(world, px, py),
                });
            }
            if menu::item_if(
                ui,
                p,
                "circle-x-filled",
                aurora_i18n::tr!("ui-minimap-stop-following"),
                world.map.track.is_some(),
            ) {
                actions.push(MiniMapAction::StopTracking);
            }
            menu::separator(ui, p);
            menu::submenu(ui, p, "zoom-filled", aurora_i18n::tr!("common-zoom"), true, |ui| {
                for (label, s) in [
                    (aurora_i18n::tr!("ui-minimap-very-close"), MAP_SCALE_VERY_CLOSE),
                    (aurora_i18n::tr!("ui-minimap-near"), MAP_SCALE_CLOSE),
                    (aurora_i18n::tr!("ui-minimap-medium"), MAP_SCALE_MEDIUM),
                    (aurora_i18n::tr!("ui-minimap-far"), MAP_SCALE_FAR),
                ] {
                    if menu::check(ui, p, "zoom-filled", label, opts.mini_scale == s, true) {
                        self.pan *= s / opts.mini_scale;
                        opts.mini_scale = s;
                    }
                }
            });
            menu::submenu(ui, p, "eye-filled", aurora_i18n::tr!("common-show"), true, |ui| {
                menu::toggle(ui, p, "box", aurora_i18n::tr!("common-objects"), &mut opts.mini_objects);
                menu::toggle(
                    ui,
                    p,
                    "box",
                    aurora_i18n::tr!("ui-minimap-physical-objects"),
                    &mut opts.mini_physical,
                );
                menu::toggle(
                    ui,
                    p,
                    "code",
                    aurora_i18n::tr!("ui-minimap-scripted-objects"),
                    &mut opts.mini_scripted,
                );
                menu::toggle(
                    ui,
                    p,
                    "hourglass-filled",
                    aurora_i18n::tr!("ui-minimap-temporary-objects"),
                    &mut opts.mini_temp_on_rez,
                );
                menu::separator(ui, p);
                menu::toggle(
                    ui,
                    p,
                    "layout-grid-filled",
                    aurora_i18n::tr!("ui-minimap-land-boundaries"),
                    &mut opts.mini_property_lines,
                );
                menu::toggle(
                    ui,
                    p,
                    "tag-filled",
                    aurora_i18n::tr!("common-land-for-sale"),
                    &mut opts.mini_for_sale,
                );
                menu::toggle(
                    ui,
                    p,
                    "forbid-filled",
                    aurora_i18n::tr!("ui-minimap-banned-parcels"),
                    &mut opts.mini_collision,
                );
            });
            menu::submenu(ui, p, "id-filled", aurora_i18n::tr!("radar-opt-name-format"), true, |ui| {
                for (label, icon, choice) in [
                    (aurora_i18n::tr!("radar-name-display"), "user-filled", MiniAvatarNameFormat::Display),
                    (aurora_i18n::tr!("radar-name-user"), "at", MiniAvatarNameFormat::Legacy),
                    (
                        aurora_i18n::tr!("radar-name-display-user"),
                        "id-filled",
                        MiniAvatarNameFormat::DisplayAndLegacy,
                    ),
                    (
                        aurora_i18n::tr!("radar-name-user-display"),
                        "user-square",
                        MiniAvatarNameFormat::LegacyAndDisplay,
                    ),
                ] {
                    if menu::check(ui, p, icon, label, opts.mini_avatar_name_format == choice, true) {
                        opts.mini_avatar_name_format = choice;
                    }
                }
            });
            // Vulpex: the radar always turns with the look direction and
            // follows you, and draws no chat ranges: in Combat mode the
            // entries for those are left out
            let radar = opts.tactical.available();
            if !radar {
                if menu::check(
                    ui,
                    p,
                    "compass-filled",
                    aurora_i18n::tr!("ui-minimap-north-up"),
                    !opts.mini_rotate,
                    true,
                ) {
                    opts.mini_rotate = false;
                }
                if menu::check(
                    ui,
                    p,
                    "camera-filled",
                    aurora_i18n::tr!("ui-minimap-camera-up"),
                    opts.mini_rotate,
                    true,
                ) {
                    opts.mini_rotate = true;
                }
                if menu::check(
                    ui,
                    p,
                    "focus-centered",
                    aurora_i18n::tr!("ui-minimap-auto-centering"),
                    opts.mini_auto_center,
                    true,
                ) {
                    opts.mini_auto_center = !opts.mini_auto_center;
                }
            }
            if menu::item_if(
                ui,
                p,
                "arrows-minimize",
                aurora_i18n::tr!("ui-minimap-center-map"),
                !opts.mini_auto_center && self.pan != Vec2::ZERO,
            ) {
                self.recenter = true;
            }
            if menu::check(
                ui,
                p,
                "lock-filled",
                aurora_i18n::tr!("ui-minimap-lock-position"),
                opts.mini_locked,
                true,
            ) {
                opts.mini_locked = !opts.mini_locked;
            }
            if !radar {
                menu::submenu(ui, p, "messages-filled", aurora_i18n::tr!("ui-minimap-chat-range"), true, |ui| {
                    let mut k = super::colors::get();
                    let before = k;
                    menu::toggle(
                        ui,
                        p,
                        "messages-filled",
                        aurora_i18n::tr!("ui-minimap-show-chat-ranges"),
                        &mut k.map_ranges,
                    );
                    menu::separator(ui, p);
                    let ranges = k.map_ranges;
                    let rings = [
                        (aurora_i18n::tr!("ui-minimap-show-whisper-range-10-m"), &mut k.map_whisper_on),
                        (aurora_i18n::tr!("ui-minimap-show-normal-chat-range-20-m"), &mut k.map_say_on),
                        (aurora_i18n::tr!("ui-minimap-show-shout-range-100-m"), &mut k.map_shout_on),
                    ];
                    for (label, on) in rings {
                        if ranges {
                            menu::toggle(ui, p, "message-filled", label, on);
                        } else {
                            menu::item_if(ui, p, "message-filled", label, false);
                        }
                    }
                    if k != before {
                        super::colors::set(&k);
                        actions.push(MiniMapAction::Colors(k));
                    }
                });
            }
            // Aurora: what a double click does
            menu::submenu(ui, p, "mouse-filled", aurora_i18n::tr!("ui-minimap-double-click"), true, |ui| {
                for (v, icon, label) in [
                    (0u8, "circle-x-filled", aurora_i18n::tr!("ui-minimap-do-nothing")),
                    (1, "map", aurora_i18n::tr!("ui-minimap-open-world-map")),
                    (2, "location-filled", aurora_i18n::tr!("common-teleport")),
                ] {
                    if menu::check(ui, p, icon, label, opts.mini_double_click == v, true) {
                        opts.mini_double_click = v;
                    }
                }
            });
            menu::separator(ui, p);
            if menu::item(ui, p, "info-circle-filled", aurora_i18n::tr!("common-about-land")) {
                actions.push(MiniMapAction::AboutLand(px, py));
            }
            menu::todo(ui, p, "map-pin-filled", aurora_i18n::tr!("common-place-profile"));
            // greyed with the world map itself (RLVa @showworldmap)
            if menu::item_if(ui, p, "map", aurora_i18n::tr!("common-world-map"), !world.rlva.has("showworldmap")) {
                actions.push(MiniMapAction::OpenWorldMap);
            }
            menu::separator(ui, p);
            if menu::item(ui, p, "x", aurora_i18n::tr!("ui-minimap-close-mini-map")) {
                actions.push(MiniMapAction::Close);
            }
        });
        actions
    }

    /// Height-shaded terrain of a region, rebuilt while patches arrive.
    fn local_terrain(&mut self, ctx: &egui::Context, world: &World, r: &crate::world::Region, now: Instant) -> Option<egui::TextureId> {
        let received = (r.heightmap.received_fraction() * 1000.0) as u32;
        if received == 0 {
            return None;
        }
        if let Some(t) = self.terrain.get(&r.handle)
            && (t.received == received || now.duration_since(t.built) < Duration::from_secs(1))
        {
            return Some(t.tex.id());
        }
        let water = r.info.as_ref().map(|i| i.water_height).unwrap_or(20.0);
        let (w, h) = (r.heightmap.size_x / 2, r.heightmap.size_y / 2);
        let mut px = Vec::with_capacity((w * h) as usize);
        for j in 0..h {
            for i in 0..w {
                // image row 0 = north
                let z = r.heightmap.sample(i as f32 * 2.0 + 1.0, (h - 1 - j) as f32 * 2.0 + 1.0);
                px.push(terrain_color(z, water));
            }
        }
        let ci = egui::ColorImage::new([w as usize, h as usize], px);
        let _ = world;
        let tex = match self.terrain.remove(&r.handle) {
            Some(mut t) => {
                t.tex.set(ci, egui::TextureOptions::LINEAR);
                t.tex
            }
            None => ctx.load_texture(format!("minimap-terrain-{}", r.handle), ci, egui::TextureOptions::LINEAR),
        };
        let id = tex.id();
        self.terrain.insert(r.handle, LocalTerrain { tex, received, built: now });
        Some(id)
    }

    /// The mini-map's image of a region for another window (the headers of
    /// About Land and Region/Estate): its map picture, every 256 m cell
    /// stitched (`MapTiles::region_picture`), else the terrain drawn from
    /// the heights received (no map server, or the tile is not there yet).
    /// None under RLVa `@showworldmap` or `@showminimap` (`header_image_shown`).
    pub fn region_image(
        &mut self,
        ctx: &egui::Context,
        world: &World,
        tiles: &mut MapTiles,
        handle: RegionHandle,
    ) -> Option<egui::TextureHandle> {
        if !header_image_shown(world) {
            return None;
        }
        let (ox, oy) = aurora_net::handle_to_origin(handle);
        let (size_x, size_y) = world
            .regions
            .get(&handle)
            .map(|region| (region.heightmap.size_x, region.heightmap.size_y))
            .unwrap_or((256, 256));
        let (cells_x, cells_y) = super::map_tiles::region_cells(size_x, size_y);
        if let Ok(tile) = tiles.region_picture(ox / 256, oy / 256, cells_x, cells_y) {
            return Some(tile);
        }
        let region = world.regions.get(&handle)?;
        self.local_terrain(ctx, world, region, Instant::now())?;
        self.terrain.get(&handle).map(|t| t.tex.clone())
    }

    /// The region editor uses the exact tile, terrain and object/parcel raster
    /// functions of the minimap, with separate raster caches for its wider view.
    pub(crate) fn editor_images(
        &mut self,
        ctx: &egui::Context,
        world: &World,
        tiles: &mut MapTiles,
        opts: &MapSettings,
        view: crate::combat::tactical::MapView,
    ) -> Vec<RegionImage> {
        let Some(region) = world.main() else {
            return Vec::new();
        };
        let (ox, oy) = aurora_net::handle_to_origin(region.handle);
        let (width, height) = (region.heightmap.size_x as f64, region.heightmap.size_y as f64);
        let now = Instant::now();
        let mut images = Vec::new();
        self.local_terrain(ctx, world, region, now);
        if let Some(terrain) = self.terrain.get(&region.handle) {
            images.push(RegionImage {
                origin: (ox as f64, oy as f64),
                size: (width, height),
                texture: terrain.tex.clone(),
                ground: true,
            });
        }
        for y in 0..region.heightmap.size_y.div_ceil(256).min(16) {
            for x in 0..region.heightmap.size_x.div_ceil(256).min(16) {
                if let Ok(texture) = tiles.get(1, ox / 256 + x, oy / 256 + y, true) {
                    images.push(RegionImage {
                        origin: (ox as f64 + x as f64 * 256.0, oy as f64 + y as f64 * 256.0),
                        size: (256.0, 256.0),
                        texture,
                        ground: true,
                    });
                }
            }
        }
        let side = width.max(height) as f32;
        let center = (ox as f64 + width / 2.0, oy as f64 + height / 2.0);
        let tpm = 512.0 / side;
        for (objects, enabled) in [(true, view.objects), (false, view.parcels)] {
            let cache = if objects {
                &mut self.editor_objects
            } else {
                &mut self.editor_parcels
            };
            if !enabled {
                *cache = None;
                continue;
            }
            if cache
                .as_ref()
                .is_none_or(|r| r.center != center || r.scale != side || now.duration_since(r.built) >= OBJECTS_REFRESH)
            {
                let pixels = if objects {
                    rasterize_objects(world, center, 512, tpm, opts)
                } else {
                    rasterize_parcels(world, center, 512, tpm, opts.mini_for_sale, opts.mini_collision)
                };
                *cache = Some(store_raster(
                    ctx,
                    cache.take(),
                    if objects {
                        "combat-editor-objects"
                    } else {
                        "combat-editor-parcels"
                    },
                    pixels,
                    center,
                    tpm,
                    512,
                    side,
                    0,
                ));
            }
            if let Some(raster) = cache {
                images.push(RegionImage {
                    origin: (center.0 - side as f64 / 2.0, center.1 - side as f64 / 2.0),
                    size: (side as f64, side as f64),
                    texture: raster.tex.clone(),
                    ground: false,
                });
            }
        }
        images
    }

    /// Forget per-region data of regions that are gone.
    pub fn prune(&mut self, world: &World) {
        self.terrain.retain(|h, _| world.regions.contains_key(h));
    }

    /// The icon of the collision parcel's mark, drawn at the pixels it
    /// shows at: the interface's own raster is 64 pixels wide, and the UI
    /// renderer, which has no mipmaps, shrinks it to a blur at this size.
    fn refusal_icon(&mut self, ctx: &egui::Context, refusal: Refusal) -> Option<egui::TextureHandle> {
        let pixels = (REFUSAL_ICON_SIDE * ctx.pixels_per_point()).round().max(1.0) as u32;
        if self.refusal_icon.as_ref().is_none_or(|(of, at, _)| (*of, *at) != (refusal, pixels)) {
            let image = super::icons::raster(refusal.icon(), pixels)?;
            let texture = ctx.load_texture("minimap-refusal", image, egui::TextureOptions::LINEAR);
            self.refusal_icon = Some((refusal, pixels, texture));
        }
        self.refusal_icon.as_ref().map(|(.., texture)| texture.clone())
    }

    /// The mark of the collision parcel, while its region is there. Found
    /// again when the parcels change, not at every frame.
    fn refusal_mark(&mut self, world: &World) -> Option<RefusalMark> {
        let generation = world.map.overlay_generation;
        if self.refused.is_none_or(|(of, _)| of != generation) {
            self.refused = Some((generation, refusal_mark(&world.map)));
        }
        let (_, mark) = self.refused?;
        mark.filter(|_| world.map.collision.as_ref().is_some_and(|c| world.regions.contains_key(&c.handle)))
    }
}

/// What the exported map is drawn from, copied out of the world on the main
/// thread so that the picture itself can be made on a worker: the terrain,
/// the objects already picked and coloured, the parcel overlays in reach.
pub(crate) struct ExportInputs {
    heightmap: crate::world::terrain::Heightmap,
    water: f32,
    /// South-west corner of the region, global metres, and its sides.
    origin: (f64, f64),
    size_m: (f32, f32),
    view: crate::combat::tactical::MapView,
    markers_only: bool,
    objects: Option<Vec<ObjectDot>>,
    parcels: Option<ParcelInputs>,
    for_sale: bool,
}

/// Copies what `export_rasters` needs; None without a region.
pub(crate) fn export_inputs(
    world: &World,
    view: crate::combat::tactical::MapView,
    markers_only: bool,
    opts: &MapSettings,
) -> Option<ExportInputs> {
    let region = world.main()?;
    let (ox, oy) = aurora_net::handle_to_origin(region.handle);
    let (w, h) = (region.heightmap.size_x as f32, region.heightmap.size_y as f32);
    let center = (ox as f64 + f64::from(w) / 2.0, oy as f64 + f64::from(h) / 2.0);
    let half_m = f64::from(w.max(h)) * 0.5;
    Some(ExportInputs {
        heightmap: region.heightmap.clone(),
        water: region.info.as_ref().map(|i| i.water_height).unwrap_or(20.0),
        origin: (ox as f64, oy as f64),
        size_m: (w, h),
        view,
        markers_only,
        objects: view.objects.then(|| object_dots(world, center, half_m, opts)),
        parcels: view.parcels.then(|| parcel_inputs(world, center, half_m, opts.mini_collision)),
        for_sale: opts.mini_for_sale,
    })
}

/// The region as pictures `side` pixels wide for the exported map: the ground
/// first (height shaded, or one plain colour, as bright as the view says; left
/// out when the picture is of the markers alone), then the objects and the
/// parcel lines when asked. Pure: it runs on the export's worker.
pub(crate) fn export_rasters(inputs: &ExportInputs, side: usize) -> Vec<egui::ColorImage> {
    use crate::combat::tactical::Ground;
    let dim = inputs.view.dim.clamp(0.2, 1.0);
    let (w, h) = inputs.size_m;
    let side_m = w.max(h);
    let water = inputs.water;
    let heightmap = &inputs.heightmap;
    let metres = |i: usize| i as f32 * side_m / side as f32;
    let mut out = Vec::new();
    if !inputs.markers_only {
        out.push(match inputs.view.ground {
            Ground::Shaded => {
                let mut terrain = Vec::with_capacity(side * side);
                for j in 0..side {
                    for i in 0..side {
                        // image row 0 is north
                        let (x, y) = (metres(i), metres(side - 1 - j));
                        let z = heightmap.sample(x, y);
                        let base = terrain_color(z, water);
                        // light from the north-west: slopes facing it brighten
                        let slope = (heightmap.sample(x - 1.0, y) - heightmap.sample(x + 1.0, y) + heightmap.sample(x, y + 1.0)
                            - heightmap.sample(x, y - 1.0))
                            * 0.12;
                        let shade = if z < water { 1.0 } else { (1.0 + slope).clamp(0.72, 1.28) };
                        let lit = |c: u8| (f32::from(c) * shade * dim).clamp(0.0, 255.0) as u8;
                        terrain.push(Color32::from_rgb(lit(base.r()), lit(base.g()), lit(base.b())));
                    }
                }
                egui::ColorImage::new([side, side], terrain)
            }
            Ground::Flat => egui::ColorImage::filled([side, side], Color32::from_rgb(52, 58, 72)),
        });
    }
    let center = (inputs.origin.0 + f64::from(w) / 2.0, inputs.origin.1 + f64::from(h) / 2.0);
    let tpm = side as f32 / side_m;
    if let Some(dots) = &inputs.objects {
        out.push(draw_object_dots(dots, center, side, tpm));
    }
    if let Some(parcels) = &inputs.parcels {
        out.push(draw_parcels(parcels, center, side, tpm, inputs.for_sale));
    }
    out
}

pub(crate) struct RegionImage {
    pub origin: (f64, f64),
    pub size: (f64, f64),
    pub texture: egui::TextureHandle,
    /// Terrain or a map tile (the ground), not objects or parcel lines.
    pub ground: bool,
}

/// The map image of the About Land and Region headers, an Aurora-only
/// picture: the Legacy Viewer's floaters have none, so the rules of the
/// nearest pictures of the region apply, the world map's tiles
/// (`@showworldmap`, RlvActions::canShowWorldMap) and the mini-map's
/// (`@showminimap`, RlvActions::canShowMinimap; rlvactions.cpp).
pub(crate) fn header_image_shown(world: &World) -> bool {
    !world.rlva.has("showworldmap") && !world.rlva.has("showminimap")
}

/// Ground under a global position, else our own height (teleport target).
fn to_global_z(world: &World, x: f64, y: f64) -> f32 {
    let (ox, oy) = world.main_origin().unwrap_or((0, 0));
    let p = Vec3::new((x - ox as f64) as f32, (y - oy as f64) as f32, 0.0);
    world
        .ground_height(p)
        .map(|h| h.max(world.main_water_height()) + 1.0)
        .unwrap_or(world.agent.position.z)
}

fn terrain_color(h: f32, water: f32) -> Color32 {
    if h < water {
        let d = ((water - h) / 12.0).clamp(0.0, 1.0);
        Color32::from_rgb((58.0 - 30.0 * d) as u8, (98.0 - 40.0 * d) as u8, (128.0 - 30.0 * d) as u8)
    } else {
        let t = ((h - water) / 30.0).clamp(0.0, 1.0);
        Color32::from_rgb((96.0 + 40.0 * t) as u8, (118.0 + 20.0 * t) as u8, (78.0 + 30.0 * t) as u8)
    }
}

#[allow(clippy::too_many_arguments)]
fn store_raster(
    ctx: &egui::Context,
    old: Option<Raster>,
    name: &str,
    ci: egui::ColorImage,
    center: (f64, f64),
    tpm: f32,
    size: usize,
    scale: f32,
    generation: u64,
) -> Raster {
    let tex = match old {
        Some(mut r) => {
            r.tex.set(ci, egui::TextureOptions::NEAREST);
            r.tex
        }
        None => ctx.load_texture(name, ci, egui::TextureOptions::NEAREST),
    };
    Raster {
        tex,
        built: Instant::now(),
        center,
        tpm,
        size,
        scale,
        generation,
    }
}

fn draw_raster(painter: &egui::Painter, view: &View, r: &Raster) {
    let half = (r.size as f32 / r.tpm * 0.5) as f64;
    let (cx, cy) = r.center;
    let corners = [
        view.to_screen(cx - half, cy + half),
        view.to_screen(cx + half, cy + half),
        view.to_screen(cx + half, cy - half),
        view.to_screen(cx - half, cy - half),
    ];
    textured_quad(painter, r.tex.id(), corners, Color32::WHITE);
}

/// LLViewerObjectList::renderObjectsForMap into a `size`² image centered on
/// `center` (global), `tpm` texels per meter.
fn rasterize_objects(world: &World, center: (f64, f64), size: usize, tpm: f32, opts: &MapSettings) -> egui::ColorImage {
    let half_m = size as f64 / tpm as f64 * 0.5;
    draw_object_dots(&object_dots(world, center, half_m, opts), center, size, tpm)
}

/// One object on the map: where (global metres), how big (metres) and which
/// colour, in the order they are drawn.
pub(crate) struct ObjectDot {
    gx: f64,
    gy: f64,
    r: f32,
    color: Color32,
}

/// The objects the map shows within `half_m` of `center`, as
/// renderObjectsForMap picks and colours them (own objects, big ones, the
/// highlighted kinds), ready to draw without the world.
fn object_dots(world: &World, center: (f64, f64), half_m: f64, opts: &MapSettings) -> Vec<ObjectDot> {
    let mut dots = Vec::new();
    let Some((ox, oy)) = world.main_origin() else {
        return dots;
    };
    let agent_z = world.agent.position.z;
    let water: HashMap<RegionHandle, f32> = world
        .regions
        .iter()
        .map(|(h, r)| (*h, r.info.as_ref().map(|i| i.water_height).unwrap_or(20.0)))
        .collect();
    for (_, o) in world.objects.iter() {
        if o.pcode != aurora_prim::params::LL_PCODE_VOLUME {
            continue;
        }
        let f = o.update_flags;
        let you = f & FLAGS_OBJECT_YOU_OWNER != 0;
        let physical = f & FLAGS_USE_PHYSICS != 0;
        let scripted = f & FLAGS_SCRIPTED != 0;
        let temp = f & FLAGS_TEMPORARY_ON_REZ != 0;
        let accent = (opts.mini_physical && physical) || (opts.mini_scripted && scripted) || (opts.mini_temp_on_rez && temp);
        // mMapObjects: own objects, big ones, highlighted kinds
        if !(you || o.scale.length() > 7.5 || accent) {
            continue;
        }
        // children follow their root; attachments are left out
        let mut local = o.position;
        if o.parent_id != 0 {
            let Some(par) = world.objects.parent_of(o).and_then(|i| world.objects.get(i)) else {
                continue;
            };
            if par.is_avatar() || par.parent_id != 0 {
                continue;
            }
            local = par.position + par.rotation * o.position;
        }
        if (local.z - agent_z).abs() > PRIM_MAX_VERT_DISTANCE {
            continue;
        }
        let Some(off) = world.region_offset(o.key.region) else {
            continue;
        };
        let gx = ox as f64 + (off.x + local.x) as f64;
        let gy = oy as f64 + (off.y + local.y) as f64;
        if (gx - center.0).abs() > half_m + 16.0 || (gy - center.1).abs() > half_m + 16.0 {
            continue;
        }
        let mut r = ((o.scale.x + o.scale.y) * 0.5 * 0.5 * 1.3).min(PRIM_MAX_RADIUS);
        if you || accent {
            r = r.max(2.0);
        }
        let below = local.z < water.get(&o.key.region).copied().unwrap_or(20.0);
        let mut col = if you {
            if f & FLAGS_OBJECT_GROUP_OWNED != 0 {
                if below { GROUP_BELOW } else { GROUP_ABOVE }
            } else if below {
                YOU_BELOW
            } else {
                YOU_ABOVE
            }
        } else if below {
            OTHER_BELOW
        } else {
            OTHER_ABOVE
        };
        if opts.mini_scripted && scripted {
            col = SCRIPTED;
        }
        if opts.mini_physical && physical {
            col = if you { YOU_PHYSICAL } else { OTHER_PHYSICAL };
        }
        if opts.mini_temp_on_rez && temp {
            col = TEMP_ON_REZ;
        }
        if f & FLAGS_PHANTOM != 0 {
            col = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), PHANTOM_ALPHA);
        }
        dots.push(ObjectDot { gx, gy, r, color: col });
    }
    dots
}

/// `dots` into a `size`² image centered on `center` (global), `tpm` texels
/// per meter: renderPoint, a filled square of round(2 r tpm) texels each.
fn draw_object_dots(dots: &[ObjectDot], center: (f64, f64), size: usize, tpm: f32) -> egui::ColorImage {
    let mut img = egui::ColorImage::filled([size, size], Color32::TRANSPARENT);
    let n = size as i64;
    for dot in dots {
        let d = ((2.0 * dot.r * tpm).round() as i64).max(1);
        let tx = ((dot.gx - center.0) * tpm as f64 + size as f64 * 0.5) as i64;
        let ty = (size as f64 * 0.5 - (dot.gy - center.1) * tpm as f64) as i64;
        let (neg, pos) = (d / 2, d - d / 2);
        for y in (ty - neg).max(0)..(ty + pos).min(n) {
            for x in (tx - neg).max(0)..(tx + pos).min(n) {
                img.pixels[(y * n + x) as usize] = dot.color;
            }
        }
    }
    img
}

/// LLNetMap::renderPropertyLinesForRegion: south / west parcel lines of
/// every 4 m cell, north and east region borders, for sale cells filled.
fn rasterize_parcels(world: &World, center: (f64, f64), size: usize, tpm: f32, for_sale: bool, collision: bool) -> egui::ColorImage {
    let half_m = size as f64 / tpm as f64 * 0.5;
    draw_parcels(&parcel_inputs(world, center, half_m, collision), center, size, tpm, for_sale)
}

/// One region's parcel data for the map: its place, its overlay of 4 m
/// cells and the parcel we may not enter, when it is in that region.
pub(crate) struct ParcelRegion {
    origin: (f64, f64),
    size: (f64, f64),
    overlay: Option<(u32, u32, Vec<u8>)>,
    banned: Option<crate::world::worldmap::Collision>,
}

/// The regions within `half_m` of `center`, ready to draw without the world.
pub(crate) struct ParcelInputs {
    regions: Vec<ParcelRegion>,
}

fn parcel_inputs(world: &World, center: (f64, f64), half_m: f64, collision: bool) -> ParcelInputs {
    let mut regions = Vec::new();
    for (h, r) in &world.regions {
        let (ox, oy) = aurora_net::handle_to_origin(*h);
        let (w, hh) = (r.heightmap.size_x as f64, r.heightmap.size_y as f64);
        let (x0, y0) = (ox as f64, oy as f64);
        if x0 > center.0 + half_m || y0 > center.1 + half_m || x0 + w < center.0 - half_m || y0 + hh < center.1 - half_m {
            continue;
        }
        regions.push(ParcelRegion {
            origin: (x0, y0),
            size: (w, hh),
            overlay: world.map.overlays.get(h).cloned(),
            banned: world.map.collision.as_ref().filter(|c| collision && c.handle == *h).cloned(),
        });
    }
    ParcelInputs { regions }
}

fn draw_parcels(inputs: &ParcelInputs, center: (f64, f64), size: usize, tpm: f32, for_sale: bool) -> egui::ColorImage {
    let mut img = egui::ColorImage::filled([size, size], Color32::TRANSPARENT);
    let n = size as i64;
    let to_tex = |gx: f64, gy: f64| -> (i64, i64) {
        (
            ((gx - center.0) * tpm as f64 + size as f64 * 0.5).floor() as i64,
            (size as f64 * 0.5 - (gy - center.1) * tpm as f64).floor() as i64,
        )
    };
    let mut put = |x: i64, y: i64, c: [u8; 4]| {
        if x >= 0 && y >= 0 && x < n && y < n {
            img.pixels[(y * n + x) as usize] = Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]);
        }
    };
    let half_m = size as f64 / tpm as f64 * 0.5;
    for region in &inputs.regions {
        let (x0, y0) = region.origin;
        let (w, hh) = region.size;
        let banned = region.banned.as_ref();
        let refused = banned.map(|c| {
            let [r, g, b] = c.refusal().color();
            [r, g, b, COLLISION_ALPHA]
        });
        if let Some((cx, cy, data)) = &region.overlay {
            for j in 0..*cy {
                for i in 0..*cx {
                    let b = data[(j * cx + i) as usize];
                    let gx = x0 + i as f64 * 4.0;
                    let gy = y0 + j as f64 * 4.0;
                    if gx > center.0 + half_m || gy > center.1 + half_m || gx + 4.0 < center.0 - half_m || gy + 4.0 < center.1 - half_m {
                        continue;
                    }
                    let (ax, ay) = to_tex(gx, gy + 4.0);
                    let (bx, by) = to_tex(gx + 4.0, gy);
                    let kind = b & 0x07;
                    let sale = for_sale && (kind == 4 || kind == 5);
                    let fill = match kind {
                        4 if sale => Some(PARCEL_FOR_SALE),
                        5 if sale => Some(PARCEL_AUCTION),
                        _ => refused.filter(|_| banned.is_some_and(|c| c.cell(i, j, *cx))),
                    };
                    if let Some(c) = fill {
                        for y in ay..by {
                            for x in ax..bx {
                                put(x, y, c);
                            }
                        }
                    }
                    if b & 0x80 != 0 {
                        // south line
                        for x in ax..=bx {
                            put(x, by, PARCEL_LINE);
                        }
                    }
                    if b & 0x40 != 0 {
                        // west line
                        for y in ay..=by {
                            put(ax, y, PARCEL_LINE);
                        }
                    }
                }
            }
        }
        // north and east region borders
        let (ax, ay) = to_tex(x0, y0 + hh);
        let (bx, by) = to_tex(x0 + w, y0);
        for x in ax..=bx {
            put(x, ay, PARCEL_LINE);
        }
        for y in ay..=by {
            put(bx, y, PARCEL_LINE);
        }
    }
    img
}

/// Clickable part of the beacon last drawn, tied to that destination so a
/// new map selection cannot be dismissed through the previous one's hit box.
pub struct BeaconHit {
    pub rect: Rect,
    label_rect: Rect,
    target: (f64, f64, f32),
}

impl BeaconHit {
    pub fn contains(&self, at: Pos2, track: &crate::world::worldmap::Track) -> bool {
        !track.pending
            && !track.invalid
            && self.target == (track.x, track.y, track.z)
            && (self.rect.contains(at) || self.label_rect.contains(at))
    }
}

/// LLTracker::renderBeacon / drawMarker (indra/newview/lltracker.cpp): a
/// column and a clickable marker, including a direction arrow off screen.
/// Aurora adds a contrasted pin and a glass label with a dismissal hint.
pub fn draw_beacon(ctx: &egui::Context, p: &Palette, world: &World, proj: &super::hud::Projector, hovered: bool) -> Option<BeaconHit> {
    let t = world.map.track.as_ref().filter(|t| !t.pending && !t.invalid)?;
    let (ox, oy) = world.main_origin()?;
    let base = Vec3::new((t.x - ox as f64) as f32, (t.y - oy as f64) as f32, t.z);
    let painter = super::hud::world_painter(ctx);
    let screen = ctx.content_rect();
    let inner = screen.shrink2(vec2(40.0, 60.0));
    let clip = proj.view_proj * base.extend(1.0);
    let (at, on_screen, direction) = beacon_marker(clip, inner, proj)?;
    // LLTracker::renderBeacon draws two colours: above the destination and
    // below it down to altitude zero. Clip each column before perspective
    // division so a summit or a foot outside the viewport keeps its beam.
    // The lower beam keeps the skin's violet (`Palette::marks`): with the
    // interface accent, a red accent drew both beams red (#6124).
    for (end, color) in [
        (base + Vec3::Z * 200.0, p.danger),
        (Vec3::new(base.x, base.y, 0.0), p.marks.violet_light),
    ] {
        if end != base
            && let Some([a, b]) = beacon_segment(clip, proj.view_proj * end.extend(1.0), proj)
        {
            painter.line_segment([a, b], Stroke::new(16.0, color.gamma_multiply(0.12)));
            painter.line_segment([a, b], Stroke::new(8.0, color.gamma_multiply(0.25)));
            painter.line_segment([a, b], Stroke::new(3.0, color));
            painter.line_segment([a, b], Stroke::new(1.0, p.on_accent.gamma_multiply(0.85)));
        }
    }
    let icon_center = if on_screen { at - vec2(0.0, 19.0) } else { at };
    let icon_rect = Rect::from_center_size(icon_center, vec2(32.0, 32.0));
    let icon = if on_screen { "map-pin-filled" } else { "arrow-right" };
    if let Some(texture) = super::icons::global(icon) {
        for (size, offset, color) in [
            (36.0, vec2(0.0, 1.0), p.bar),
            (32.0, Vec2::ZERO, if hovered { p.on_accent } else { p.danger }),
        ] {
            let mut mesh = egui::Mesh::with_texture(texture.id());
            mesh.add_rect_with_uv(
                Rect::from_center_size(icon_center + offset, vec2(size, size)),
                Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                color,
            );
            if !on_screen {
                mesh.rotate(egui::emath::Rot2::from_angle(direction.angle()), icon_center);
            }
            painter.add(mesh);
        }
    }
    let name = if t.label.is_empty() {
        aurora_i18n::tr!("ui-minimap-destination")
    } else {
        &t.label
    };
    let distance = aurora_i18n::tr!(
        "ui-waypoint-distance",
        distance = aurora_i18n::integer(base.distance(world.agent.position).round() as i64)
    );
    let text = if hovered {
        format!("{name}\n{distance} · {}", aurora_i18n::tr!("ui-waypoint-click-to-remove"))
    } else {
        format!("{name}\n{distance}")
    };
    let galley = painter.layout(
        text,
        egui::FontId::proportional(13.0),
        p.ink,
        (screen.width() - 32.0).clamp(80.0, 320.0),
    );
    let size = galley.size() + vec2(20.0, 12.0);
    let center = if on_screen {
        at - vec2(0.0, 45.0 + size.y * 0.5)
    } else {
        at - direction * (32.0 + (size.x * direction.x.abs() + size.y * direction.y.abs()) * 0.5)
    };
    let label_rect = Rect::from_center_size(center, size);
    let label_rect = label_rect.translate(
        label_rect
            .min
            .clamp(screen.min + vec2(8.0, 36.0), screen.max - size - vec2(8.0, 48.0))
            - label_rect.min,
    );
    super::widgets::paint_world_label(&painter, p, label_rect);
    painter.galley(label_rect.min + vec2(10.0, 6.0), galley, p.ink);
    Some(BeaconHit {
        rect: icon_rect.expand(5.0),
        label_rect,
        target: (t.x, t.y, t.z),
    })
}

fn beacon_screen(c: glam::Vec4, proj: &super::hud::Projector) -> Pos2 {
    pos2(
        (c.x / c.w * 0.5 + 0.5) * proj.width / proj.ppp,
        (0.5 - c.y / c.w * 0.5) * proj.height / proj.ppp,
    )
}

/// Homogeneous clipping keeps a partially visible column, including one
/// that crosses the camera plane, finite and inside the viewport.
pub(super) fn beacon_segment(a: glam::Vec4, b: glam::Vec4, proj: &super::hud::Projector) -> Option<[Pos2; 2]> {
    if !a.is_finite() || !b.is_finite() {
        return None;
    }
    let planes = |c: glam::Vec4| [c.w - 0.05, c.w + c.x, c.w - c.x, c.w + c.y, c.w - c.y];
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for (x, y) in planes(a).into_iter().zip(planes(b)) {
        if x < 0.0 && y < 0.0 {
            return None;
        }
        if x < 0.0 {
            lo = lo.max(x / (x - y));
        } else if y < 0.0 {
            hi = hi.min(x / (x - y));
        }
    }
    (lo <= hi).then(|| [beacon_screen(a.lerp(b, lo), proj), beacon_screen(a.lerp(b, hi), proj)])
}

pub(super) fn beacon_marker(clip: glam::Vec4, inner: Rect, proj: &super::hud::Projector) -> Option<(Pos2, bool, Vec2)> {
    if !clip.is_finite() || !inner.is_positive() {
        return None;
    }
    if clip.w > 0.05 {
        let at = beacon_screen(clip, proj);
        if inner.contains(at) {
            return Some((at, true, Vec2::ZERO));
        }
    }
    let dir = edge_direction(clip, proj);
    Some((edge_point(inner.center(), inner, dir), false, dir))
}

/// On the screen, the way toward a clip-space point, from the screen centre.
/// Camera-space x keeps its sign behind the camera too: the arrow indicates
/// which way to turn. Straight behind defaults to the bottom.
pub(super) fn edge_direction(clip: glam::Vec4, proj: &super::hud::Projector) -> Vec2 {
    let v = vec2(clip.x * proj.width, -clip.y * proj.height);
    if v.length_sq() > 1e-8 { v.normalized() } else { vec2(0.0, 1.0) }
}

/// Where the ray from `from` along `dir` leaves `inner`. `inner` need not
/// be centred on `from`: the bars keep more of one side than of the other.
pub(super) fn edge_point(from: Pos2, inner: Rect, dir: Vec2) -> Pos2 {
    let from = from.clamp(inner.min, inner.max);
    let reach = |d: f32, low: f32, high: f32, at: f32| {
        if d > 0.0 {
            (high - at) / d.max(1e-4)
        } else {
            (at - low) / (-d).max(1e-4)
        }
    };
    let t = reach(dir.x, inner.left(), inner.right(), from.x).min(reach(dir.y, inner.top(), inner.bottom(), from.y));
    from + dir * t
}

#[cfg(test)]
mod dot_tests {
    use super::*;

    #[test]
    fn rlva_hidden_names_keep_the_others_dot_whatever_their_mark() {
        let mut world = World::new(std::sync::Arc::new(crate::scene::avatar::AvatarLibrary::load()));
        world.agent_id = Uuid::from_u128(1);
        let (marked, stranger) = (Uuid::from_u128(7), Uuid::from_u128(8));
        world.avatar_marks.set(&[marked], [186, 0, 31]);
        world.rlva_configure(true);
        let dot = |world: &World, id: &Uuid| crate::ui::colors::map_color(world, id, "Somebody Else");
        let red = dot(&world, &marked);
        let plain = dot(&world, &stranger);
        assert_ne!(plain, red);
        let mut restrict = |command: String| {
            assert!(world.rlva.receive(&aurora_net::ChatMessage {
                from_name: "Dot fixture".into(),
                source_id: Uuid::from_u128(4),
                owner_id: world.agent_id,
                source_type: aurora_net::ChatSourceType::Object,
                chat_type: aurora_net::ChatType::OwnerSay,
                region: None,
                position: Vec3::ZERO,
                message: command,
            }));
            (
                dot(&world, &marked),
                dot(&world, &stranger),
                world.rlva_shown_mark(&marked).is_some(),
            )
        };
        assert_eq!(restrict("@shownames=n".into()), (plain, plain, false));
        assert_eq!(
            restrict(format!("@shownames:{marked}=add")),
            (red, plain, true),
            "an exception keeps its mark"
        );
    }

    #[test]
    fn a_far_dot_glides_to_its_new_place_and_a_teleport_does_not() {
        let (walker, hopper) = (Uuid::from_u128(7), Uuid::from_u128(8));
        let start = Instant::now();
        let at = |ms: u64| start + std::time::Duration::from_millis(ms);
        let mut glide = Glide::default();
        let step = |glide: &mut Glide, walker_x: f32, hopper_x: f32, ms: u64| {
            let mut dots = [
                (walker, Vec3::new(walker_x, 50.0, 22.0), true),
                (hopper, Vec3::new(hopper_x, 80.0, 22.0), true),
            ];
            glide.step(&mut dots, at(ms));
            (dots[0].1.x, dots[1].1.x)
        };
        // seen for the first time: where the simulator says
        assert_eq!(step(&mut glide, 10.0, 10.0, 0), (10.0, 10.0));
        // one walks two metres, the other is sent across the region
        let (walked, hopped) = step(&mut glide, 12.0, 200.0, 16);
        assert!(walked > 10.0 && walked < 10.2, "{walked}");
        assert_eq!(hopped, 200.0);
        // nearly there after a second, and there for good soon after
        let mut walked = walked;
        for frame in 2..=60 {
            let before = walked;
            walked = step(&mut glide, 12.0, 200.0, frame * 16).0;
            assert!(walked >= before && walked <= 12.0);
        }
        assert!(walked > 11.7, "{walked}");
        for frame in 61..=200 {
            walked = step(&mut glide, 12.0, 200.0, frame * 16).0;
        }
        assert_eq!(walked, 12.0);
        // one that left is forgotten: back, it is where it is said to be
        let mut alone = [(walker, Vec3::new(12.0, 50.0, 22.0), true)];
        glide.step(&mut alone, at(3_216));
        assert_eq!(glide.shown.len(), 1);
        assert_eq!(step(&mut glide, 12.0, 90.0, 3_232).1, 90.0);
        glide.step(&mut [], at(3_248));
        assert!(glide.shown.is_empty());
    }

    #[test]
    fn the_ring_of_a_voice_rises_with_it_and_fades_when_it_stops() {
        let (speaker, listener) = (Uuid::from_u128(7), Uuid::from_u128(8));
        let mut map = MiniMap::default();
        let loud = super::super::voice_tag::LEVEL_MAX;
        let levels = |speaking: bool| HashMap::from([(speaker, (loud, speaking)), (listener, (0.0, false))]);
        // someone in the channel who says nothing has no ring
        map.hear(&levels(false), 0.0);
        assert!(map.voices.is_empty());
        // the speaker's ring opens in a few frames
        for frame in 1..=12 {
            map.hear(&levels(true), frame as f64 / 60.0);
        }
        let halo = map.voices[&speaker].halo().unwrap();
        assert!(halo.gate > 0.9 && halo.level > 0.9, "{halo:?}");
        assert!(!map.voices.contains_key(&listener));
        // it closes once they stop, and so does the ring of one who left
        for frame in 13..=120 {
            map.hear(&levels(false), frame as f64 / 60.0);
        }
        assert!(map.voices.is_empty());
        for frame in 121..=132 {
            map.hear(&levels(true), frame as f64 / 60.0);
        }
        for frame in 133..=240 {
            map.hear(&HashMap::new(), frame as f64 / 60.0);
        }
        assert!(map.voices.is_empty());
    }
}

#[cfg(test)]
mod refusal_tests {
    use super::*;

    const REASONS: [(&str, Refusal); 4] = [
        ("1", Refusal::Banned),
        ("group", Refusal::Group),
        ("list", Refusal::List),
        ("pass", Refusal::Pass),
    ];

    /// The demo's world with the parcel that refuses our avatar
    /// (AURORA_DEMO_BAN: the 64 m at the south-east corner of the region),
    /// its region's parcel cells known and plain.
    fn refused(mode: &str) -> (World, RegionHandle) {
        let mut world = World::new(std::sync::Arc::new(crate::scene::avatar::AvatarLibrary::load()));
        for event in crate::demo::events() {
            world.apply(event);
        }
        world.apply(crate::demo::ban_collision(mode));
        let handle = world.map.collision.as_ref().expect("a collision parcel").handle;
        for sequence in 0..4 {
            world.map.apply_overlay(handle, (256, 256), sequence, &[0; 1024]);
        }
        (world, handle)
    }

    #[test]
    fn the_cells_of_the_collision_parcel_take_the_color_of_its_refusal() {
        for (mode, refusal) in REASONS {
            let (world, handle) = refused(mode);
            let (ox, oy) = aurora_net::handle_to_origin(handle);
            // 128 texels of one metre around the middle of the parcel
            let middle = (f64::from(ox) + 224.0, f64::from(oy) + 32.0);
            let at = |image: &egui::ColorImage, east: i32, north: i32| image.pixels[((64 - north) * 128 + 64 + east) as usize];
            let shown = rasterize_parcels(&world, middle, 128, 1.0, false, true);
            let [r, g, b] = refusal.color();
            let color = Color32::from_rgba_unmultiplied(r, g, b, COLLISION_ALPHA);
            assert_eq!(at(&shown, 0, 0), color, "{mode}");
            assert_eq!(at(&shown, 20, -20), color, "{mode}");
            // the cells west and north of the parcel are left alone
            assert_eq!(at(&shown, -40, 0), Color32::TRANSPARENT, "{mode}");
            assert_eq!(at(&shown, 0, 40), Color32::TRANSPARENT, "{mode}");
            // Show › Banned parcels off: no fill
            let hidden = rasterize_parcels(&world, middle, 128, 1.0, false, false);
            assert_eq!(at(&hidden, 0, 0), Color32::TRANSPARENT, "{mode}");
        }
    }

    #[test]
    fn the_collision_parcel_is_marked_at_its_middle_with_its_refusal() {
        for (mode, refusal) in REASONS {
            let (world, handle) = refused(mode);
            let (ox, oy) = aurora_net::handle_to_origin(handle);
            let middle = (f64::from(ox) + 224.0, f64::from(oy) + 32.0);
            assert_eq!(refusal_mark(&world.map), Some((middle, refusal)));
            // the map keeps it for these parcels
            let mut map = MiniMap::default();
            assert_eq!(map.refusal_mark(&world), Some((middle, refusal)));
            assert_eq!(map.refused, Some((world.map.overlay_generation, Some((middle, refusal)))));
        }
        // no parcel cells known for its region: no fill, so no mark
        let mut bare = WorldMap::default();
        bare.apply_collision(1, 1, false, vec![0xFF; 512]);
        assert_eq!(refusal_mark(&bare), None);
        assert_eq!(refusal_mark(&WorldMap::default()), None);
    }

    #[test]
    fn the_icon_of_every_refusal_is_drawn_at_the_pixels_of_its_mark() {
        for (_, refusal) in REASONS {
            // (the mark's icon at 100 %, 150 % and 200 %)
            for pixels in [13, 20, 26] {
                let image = crate::ui::icons::raster(refusal.icon(), pixels).expect("an icon");
                assert_eq!(image.size, [pixels as usize; 2]);
                // a mask that shows something, clear in its corner
                assert!(image.pixels.iter().any(|p| p.a() > 200), "{refusal:?}");
                assert_eq!(image.pixels[0].a(), 0, "{refusal:?}");
            }
        }
        assert!(crate::ui::icons::raster("no-such-icon", 13).is_none());
    }

    #[test]
    fn the_mark_goes_with_the_region_of_its_parcel() {
        let (mut world, handle) = refused("group");
        let mut map = MiniMap::default();
        assert!(map.refusal_mark(&world).is_some());
        world.regions.remove(&handle);
        assert_eq!(map.refusal_mark(&world), None);
    }
}

#[cfg(test)]
#[path = "../vulpex/minimap_tests.rs"]
mod combat_tests;

#[cfg(test)]
mod beacon_tests {
    use super::*;
    use glam::{Mat4, Vec4};

    fn projector(ppp: f32) -> super::super::hud::Projector {
        super::super::hud::Projector {
            view_proj: Mat4::IDENTITY,
            width: 1600.0,
            height: 900.0,
            ppp,
        }
    }

    #[test]
    fn column_keeps_its_visible_part_above_and_below_the_screen() {
        for ppp in [1.0, 1.5, 2.0] {
            for (end, edge_y) in [(Vec4::new(0.2, 4.0, 0.0, 1.0), 0.0), (Vec4::new(0.2, -4.0, 0.0, 1.0), 900.0)] {
                let [base, edge] = beacon_segment(Vec4::new(0.2, -0.4, 0.0, 1.0), end, &projector(ppp)).expect("visible column");
                assert!((base.x - 960.0 / ppp).abs() < 0.01);
                assert!((base.y - 630.0 / ppp).abs() < 0.01);
                assert!((edge.x - base.x).abs() < 0.01);
                assert!((edge.y - edge_y / ppp).abs() < 0.01);
            }
        }
    }

    #[test]
    fn column_clips_the_camera_plane_and_rejects_fully_hidden_segments() {
        let p = projector(1.0);
        let a = Vec4::new(0.0, 0.0, 0.0, 1.0);
        let behind = Vec4::new(0.0, 0.5, 0.0, -1.0);
        let screen = Rect::from_min_max(Pos2::ZERO, pos2(p.width, p.height)).expand(0.01);
        for point in beacon_segment(a, behind, &p).expect("crossing column") {
            assert!(point.x.is_finite() && point.y.is_finite() && screen.contains(point));
        }
        assert!(beacon_segment(behind, behind * 2.0, &p).is_none());
        assert!(beacon_segment(Vec4::new(2.0, 0.0, 0.0, 1.0), Vec4::new(3.0, 0.0, 0.0, 1.0), &p).is_none());
        assert!(beacon_segment(a, Vec4::splat(f32::NAN), &p).is_none());
    }

    #[test]
    fn marker_stays_on_the_border_even_behind_the_camera() {
        let p = projector(1.0);
        let screen = Rect::from_min_max(Pos2::ZERO, pos2(p.width, p.height));
        let inner = screen.shrink2(vec2(40.0, 60.0));
        for clip in [Vec4::new(3.0, 0.0, 0.0, 1.0), Vec4::new(3.0, 0.0, 0.0, -1.0)] {
            let (at, visible, dir) = beacon_marker(clip, inner, &p).expect("border marker");
            assert!(!visible && at == inner.right_center() && dir.x > 0.0);
        }
        let (at, visible, _) = beacon_marker(Vec4::new(0.0, 0.0, 0.0, -1.0), inner, &p).expect("straight behind");
        assert!(!visible && at == inner.center_bottom());
        let (at, visible, _) = beacon_marker(Vec4::W, inner, &p).expect("visible marker");
        assert!(visible && at == inner.center());
    }

    #[test]
    fn the_edge_point_leaves_a_rectangle_off_centre_along_its_ray() {
        // a screen centred on 800,450 with bars taking more from the bottom
        let inner = Rect::from_min_max(pos2(40.0, 60.0), pos2(1560.0, 700.0));
        let from = pos2(800.0, 450.0);
        assert_eq!(edge_point(from, inner, vec2(1.0, 0.0)), pos2(1560.0, 450.0));
        assert_eq!(edge_point(from, inner, vec2(-1.0, 0.0)), pos2(40.0, 450.0));
        assert_eq!(edge_point(from, inner, vec2(0.0, 1.0)), pos2(800.0, 700.0));
        assert_eq!(edge_point(from, inner, vec2(0.0, -1.0)), pos2(800.0, 60.0));
        let dir = vec2(1.0, 1.0).normalized();
        let at = edge_point(from, inner, dir);
        assert!((at.y - 700.0).abs() < 0.01 && (at.x - 1050.0).abs() < 0.01);
        // the ray from the screen centre stays that ray
        let on_ray = (at - from).normalized();
        assert!((on_ray - dir).length() < 1e-4);
    }

    #[test]
    fn beacon_hit_rejects_a_new_selection_and_the_gap_between_arrow_and_label() {
        let mut track = crate::world::worldmap::Track {
            x: 256010.0,
            y: 256020.0,
            z: 30.0,
            label: String::new(),
            tooltip: String::new(),
            pending: false,
            teleport: false,
            invalid: false,
        };
        let hit = BeaconHit {
            rect: Rect::from_min_max(pos2(10.0, 10.0), pos2(40.0, 40.0)),
            label_rect: Rect::from_min_max(pos2(80.0, 10.0), pos2(180.0, 40.0)),
            target: (track.x, track.y, track.z),
        };
        assert!(hit.contains(hit.rect.center(), &track));
        assert!(hit.contains(hit.label_rect.center(), &track));
        assert!(!hit.contains(pos2(60.0, 25.0), &track));
        track.x += 1.0;
        assert!(!hit.contains(hit.rect.center(), &track));
        track.x -= 1.0;
        track.pending = true;
        assert!(!hit.contains(hit.rect.center(), &track));
        track.pending = false;
        track.invalid = true;
        assert!(!hit.contains(hit.rect.center(), &track));
    }
}

#[cfg(test)]
mod rlva_header_tests {
    use super::*;

    /// The About Land and Region headers' map image follows RLVa's map
    /// pictures: none under `@showworldmap` or `@showminimap`.
    #[test]
    fn map_restrictions_hide_the_header_image() {
        let mut w = crate::world::rlva_location_tests::showloc_world();
        assert!(header_image_shown(&w), "@showloc alone keeps it");
        for rule in ["showworldmap", "showminimap"] {
            w.rlva_console_input(&format!("@{rule}=n"));
            assert!(!header_image_shown(&w), "{rule}");
            w.rlva_console_input(&format!("@{rule}=y"));
            assert!(header_image_shown(&w), "{rule} lifted");
        }
    }
}

#[cfg(test)]
mod selection_tests {
    use super::*;

    #[test]
    fn a_selected_avatar_is_ringed_in_view_and_pointed_at_out_of_it() {
        let frame = Rect::from_min_max(Pos2::ZERO, pos2(200.0, 150.0));
        let r = 3.5;
        assert_eq!(avatar_mark(frame, pos2(100.0, 75.0), r, false), Some(Mark::Dot { ring: false }));
        assert_eq!(avatar_mark(frame, pos2(100.0, 75.0), r, true), Some(Mark::Dot { ring: true }));
        // a dot cut by the border is still drawn, with its ring
        assert_eq!(avatar_mark(frame, pos2(202.0, 75.0), r, true), Some(Mark::Dot { ring: true }));
        // out of view: an arrow for the selected one only
        assert_eq!(avatar_mark(frame, pos2(400.0, -50.0), r, true), Some(Mark::Border));
        assert_eq!(avatar_mark(frame, pos2(400.0, -50.0), r, false), None);
    }

    #[test]
    fn clearing_the_selection_clears_the_rings() {
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let mut map = MiniMap::default();
        assert!(map.selected.is_empty(), "the floater rings nobody");
        map.set_selected([a, b]);
        assert_eq!(map.selected, [a, b]);
        map.set_selected([b]);
        assert_eq!(map.selected, [b]);
        // unlike the Legacy Viewer, an emptied list leaves no ring behind
        map.set_selected([]);
        assert!(map.selected.is_empty());
    }
}

#[cfg(test)]
mod mark_tests {
    use super::*;

    /// An avatar above the camera points up, one below points down; the
    /// strokes under the colour keep the tip and run past the ends.
    #[test]
    fn the_chevron_points_to_the_avatar_s_side_of_the_camera() {
        let c = pos2(50.0, 50.0);
        let [left, tip, right] = chevron(c, 3.5, true, 0.0);
        assert!(tip.y < c.y && left.y > c.y && right.y > c.y, "above: the tip is up");
        assert!((left.y - right.y).abs() < 1e-5 && (left.x + right.x - 2.0 * c.x).abs() < 1e-5);
        let [low_left, low_tip, _] = chevron(c, 3.5, false, 0.0);
        assert!(low_tip.y > c.y && low_left.y < c.y, "below: the tip is down");
        let [long_left, long_tip, _] = chevron(c, 3.5, true, 2.0);
        assert_eq!(long_tip, tip);
        assert!((long_left.distance(tip) - left.distance(tip) - 2.0).abs() < 1e-3);
    }

    /// A chevron, outlines included, is `CHEVRON_SCALE` times as wide as a
    /// dot and no taller, centred, at any zoom; the selection halo clears it.
    #[test]
    fn a_chevron_is_a_little_wider_than_a_dot() {
        let c = pos2(50.0, 50.0);
        let outline = CHEVRON_RING + CHEVRON_RIM;
        for r in [MIN_DOT_RADIUS, 6.0, 12.0] {
            let reach = (r + RING_WIDTH + RIM_WIDTH) * CHEVRON_SCALE;
            for up in [true, false] {
                // the rim, the widest stroke: its four corners on each arm
                // and its miter over the tip
                let [left, tip, right] = chevron(c, r, up, outline);
                let half = chevron_width(r) * 0.5 + outline;
                let mut corners = vec![tip + (tip - pos2(c.x, left.y)).normalized() * half * std::f32::consts::SQRT_2];
                for end in [left, right] {
                    let along = (end - tip).normalized();
                    let across = vec2(-along.y, along.x) * half;
                    corners.extend([tip + across, tip - across, end + across, end - across]);
                }
                let (lo, hi) = corners.iter().fold((c, c), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
                assert!((hi.x - lo.x - 2.0 * reach).abs() < 0.05, "r {r}: {lo:?} {hi:?}");
                assert!(hi.y - lo.y <= 2.0 * reach, "r {r}: {lo:?} {hi:?}");
                assert!(((hi.y + lo.y) * 0.5 - c.y).abs() < 0.05, "r {r}: centred");
                // the halo's dark stroke (3.5 wide) passes outside every corner
                let dz = Some(if up { 10.0 } else { -10.0 });
                let far = corners.iter().map(|p| p.distance(c)).fold(0.0, f32::max);
                assert!(far < selection_radius(r, dz) - 1.75, "r {r}: the halo crosses the chevron");
                // the colour stays a V: the inner corner of its left arm's
                // end stops short of the middle
                let [end, tip, _] = chevron(c, r, up, 0.0);
                let along = (end - tip).normalized();
                let across = vec2(-along.y, along.x) * chevron_width(r) * 0.5;
                let inner = (end + across).x.max((end - across).x);
                assert!(inner < c.x - 0.5, "r {r}: the notch closed at {inner}");
            }
        }
    }

    /// The nose of our mark turns with the map like the points drawn on it.
    #[test]
    fn the_nose_of_our_mark_points_where_the_avatar_faces() {
        let c = pos2(100.0, 100.0);
        // north up: east to the right, north to the top
        let view = View::new(c, (0.0, 0.0), 1.0, 0.0);
        assert!((view.dir_to_screen(1.0, 0.0) - vec2(1.0, 0.0)).length() < 1e-5);
        assert!((view.dir_to_screen(0.0, 1.0) - vec2(0.0, -1.0)).length() < 1e-5);
        let turned = View::new(c, (0.0, 0.0), 1.0, 0.7);
        let along = turned.to_screen(3.0, 4.0) - turned.to_screen(0.0, 0.0);
        assert!((turned.dir_to_screen(3.0, 4.0) - along).length() < 1e-4);
        let r = 4.5;
        let [tip, left, right] = self_nose(c, r, vec2(0.0, -1.0));
        // the tip clear of the dot's ring and rim, the base inside the dot:
        // the two draw as one shape
        assert!(c.y - tip.y > r + RING_WIDTH + RIM_WIDTH + 1.0);
        assert!(left.distance(c) < r && right.distance(c) < r);
        assert!((left.y - right.y).abs() < 1e-5 && (left.x + right.x - 2.0 * c.x).abs() < 1e-5);
        // along another heading, the same nose turned
        let [east, ..] = self_nose(c, r, vec2(1.0, 0.0));
        assert!((east - pos2(c.x + (c.y - tip.y), c.y)).length() < 1e-4);
    }

    /// The map stays on our avatar while the camera does, glides to the
    /// camera once it has left, and comes back the same way.
    #[test]
    fn the_map_glides_between_our_avatar_and_a_camera_that_left() {
        let (me, eye) = ((1000.0, 2000.0), (1040.0, 1970.0));
        assert_eq!(map_origin(me, eye, 0.0), me);
        assert_eq!(map_origin(me, eye, 1.0), eye);
        assert_eq!(map_origin(me, eye, 0.5), (1020.0, 1985.0));
        assert_eq!(eased_follow(0.0, false, 0.016), 0.0, "nothing moves while the camera stays");
        let mut follow = 0.0;
        let mut frames = 0;
        while follow < 1.0 {
            let next = eased_follow(follow, true, 1.0 / 60.0);
            assert!(next > follow && next <= 1.0);
            follow = next;
            frames += 1;
        }
        assert!((20..120).contains(&frames), "{frames} frames: neither a jump nor a crawl");
        while follow > 0.0 {
            let next = eased_follow(follow, false, 1.0 / 60.0);
            assert!(next < follow && next >= 0.0);
            follow = next;
        }
    }

    /// The scale bar at the menu's four zooms and at the closest one.
    #[test]
    fn the_scale_bar_stands_for_a_round_length_that_fits() {
        for (scale, metres) in [
            (MAP_SCALE_FAR, 200),
            (MAP_SCALE_MEDIUM, 50),
            (MAP_SCALE_CLOSE, 20),
            (MAP_SCALE_VERY_CLOSE, 5),
            (MAP_SCALE_MAX, 2),
        ] {
            let ppm = scale / 256.0;
            assert_eq!(scale_bar_metres(ppm, SCALE_BAR_MAX), Some(metres), "scale {scale}");
            assert!(metres as f32 * ppm <= SCALE_BAR_MAX);
        }
        assert_eq!(scale_bar_metres(64.0, SCALE_BAR_MAX), None, "not even a metre fits");
    }

    /// The tooltip names a height exactly when the dot is a chevron.
    #[test]
    fn the_tooltip_tells_the_height_past_the_chevron_s_threshold() {
        for level in [0.0, HEIGHT_THRESHOLD, -HEIGHT_THRESHOLD] {
            assert_eq!(height_line(level), None, "{level} m");
        }
        let (above, below) = (height_line(12.4), height_line(-12.4));
        assert!(above.as_deref().is_some_and(|line| line.contains("12")));
        assert!(below.as_deref().is_some_and(|line| line.contains("12")));
        assert_ne!(above, below);
    }

    /// On the default 200 px map (196 inside its margin) the buttons end
    /// right of the S in the middle of the bottom border.
    #[test]
    fn the_buttons_leave_the_south_letter_alone_on_the_default_map() {
        let map = Rect::from_min_size(Pos2::ZERO, Vec2::splat(196.0));
        let buttons = buttons_rect(map);
        assert!(buttons.left() > map.center().x + 6.0, "{buttons:?}");
        assert!(map.contains_rect(buttons));
    }

    /// AURORA_DEMO_MAP's `zoom:<px>` is the zoom the map is drawn at (the
    /// frame brings it within the map's limits) and the saved one, which
    /// every viewer of the PC shares, stays as it was.
    #[test]
    fn the_demo_zoom_is_drawn_and_the_saved_one_is_left_alone() {
        let world = World::new(std::sync::Arc::new(crate::scene::avatar::AvatarLibrary::load()));
        let p = crate::theme::Theme::default().palette();
        let cam = MapCamera {
            pos: Vec3::ZERO,
            dir: Vec3::Y,
            hfov: 1.0,
            far: 128.0,
            detached: false,
        };
        let mut tiles = MapTiles::new();
        let mut options = MapSettings::default();
        let saved = options.mini_scale;
        let mut map = MiniMap {
            demo_zoom: Some(1e6),
            ..Default::default()
        };
        let mut frames = crate::ui::widgets::elide_tests::Frames::new();
        frames.run(Vec::new(), |ui| {
            map.draw(ui, &p, &world, &mut tiles, &cam, &mut options, vec2(200.0, 200.0), true);
        });
        assert_eq!(options.mini_scale, saved);
        assert_eq!(map.demo_zoom, Some(MAP_SCALE_MAX));
        // without it, the saved zoom is the one drawn and limited
        map.demo_zoom = None;
        options.mini_scale = 1e6;
        frames.run(Vec::new(), |ui| {
            map.draw(ui, &p, &world, &mut tiles, &cam, &mut options, vec2(200.0, 200.0), true);
        });
        assert_eq!((options.mini_scale, map.demo_zoom), (MAP_SCALE_MAX, None));
    }
}
