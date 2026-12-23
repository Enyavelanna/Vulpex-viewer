//! Persistent global map annotations and short-lived, explicitly shared pings.
use crate::{
    theme::Palette,
    ui::{minimap::View, widgets},
    world::World,
};
use aurora_i18n::tr;
use egui::{Color32, Stroke};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, time::Instant};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) enum Shape {
    #[default]
    Point,
    Circle,
    Square,
    Line,
    Rectangle,
    Freehand,
    /// A closed area of three or more corners (`path`).
    Polygon,
    /// A line from `position` to `end` with an arrowhead.
    Arrow,
    /// A path with an arrowhead at its last point.
    Route,
    /// Free text: the marker's name, at `position`.
    Text,
    /// A numbered or lettered pin with an icon.
    Pin,
}
impl Shape {
    pub fn label(self) -> &'static str {
        match self {
            Self::Point | Self::Circle => tr!("combat-editor-round"),
            Self::Square => tr!("combat-editor-rectangle"),
            Self::Line => tr!("tactical-line"),
            Self::Rectangle => tr!("combat-editor-rectangle"),
            Self::Freehand => tr!("combat-editor-freehand"),
            Self::Polygon => tr!("combat-editor-polygon"),
            Self::Arrow => tr!("combat-editor-arrow"),
            Self::Route => tr!("combat-editor-route"),
            Self::Text => tr!("combat-editor-text"),
            Self::Pin => tr!("combat-editor-pin"),
        }
    }
    /// Closed areas: filled, hatched, picked by their inside.
    pub fn is_area(self) -> bool {
        matches!(self, Self::Circle | Self::Point | Self::Square | Self::Rectangle | Self::Polygon)
    }
}

/// How a line is drawn.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) enum Dash {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

/// The look of a marker, beyond its colour. Every field has a default that
/// reads as the markers of the first version, and a default style is not
/// written, so an old file loads unchanged and a set stays small to send.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Style {
    /// Opacity of the fill, percent of the colour's own opacity.
    pub fill: u8,
    /// Stroke width, pixels.
    pub width: f32,
    pub dash: Dash,
    /// Text size, pixels.
    pub text_size: f32,
    /// The name is drawn on the map.
    pub label: bool,
    /// Tabler icon of a pin.
    pub icon: String,
    /// One to three characters on a pin (A, B, 1, 2...).
    pub badge: String,
    /// Rotation of a rectangle about its centre, degrees.
    pub angle: f32,
    /// Index in the set's layers.
    pub layer: u8,
    /// Hidden from the map (its own eye, besides the layer's).
    pub hidden: bool,
    /// Cannot be picked or moved (its own lock, besides the layer's).
    pub locked: bool,
    /// Where the name sits, metres from where it would by default.
    pub label_dx: f32,
    pub label_dy: f32,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            fill: 15,
            width: 2.0,
            dash: Dash::Solid,
            text_size: 12.0,
            label: true,
            icon: String::new(),
            badge: String::new(),
            angle: 0.0,
            layer: 0,
            hidden: false,
            locked: false,
            label_dx: 0.0,
            label_dy: 0.0,
        }
    }
}
impl Style {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
    pub fn valid(&self) -> bool {
        self.fill <= 100
            && self.width.is_finite()
            && (0.5..=12.0).contains(&self.width)
            && self.text_size.is_finite()
            && (6.0..=64.0).contains(&self.text_size)
            && self.angle.is_finite()
            && self.angle.abs() <= 360.0
            && usize::from(self.layer) < MAX_LAYERS
            && self.label_dx.is_finite()
            && self.label_dy.is_finite()
            && self.label_dx.abs() <= 512.0
            && self.label_dy.abs() <= 512.0
            && self.badge.chars().count() <= 3
            && !self.badge.chars().any(char::is_control)
            && self.icon.len() <= 40
            && self.icon.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    }
}

/// What undo brings back: the markers and the layers of the active set.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Snapshot {
    pub markers: Vec<Marker>,
    pub layers: Vec<Layer>,
}

/// Undo and redo, for the set under edit (part of the `Session`).
#[derive(Debug, Default)]
pub(crate) struct History {
    pub undo: Vec<Snapshot>,
    pub redo: Vec<Snapshot>,
    /// The region and set the history belongs to.
    pub of: Option<(super::sets::RegionKey, Option<Uuid>)>,
}
/// How many steps undo keeps.
const UNDO_STEPS: usize = 200;

/// What a session holds and the settings file does not: the pings in flight
/// and their queues, the replay guards and the cooldowns, the marker set
/// transfers both ways, the undo history, the drawing and editing gestures
/// and the key capture. It ends with `reset` at logout; the tools going off
/// `stop` it, the bridge `stop_pings` / `stop_sharing` what it cannot send,
/// and a region change takes what `leave_region` names. The working copy of
/// the set (`Settings::markers`, `layers`), the current region and its
/// name describe the set under edit and stay with the settings.
///
/// It is not part of the settings' identity: a copy of the settings starts
/// with an empty session, and two settings compare equal whatever their
/// sessions (`settings.save` clones the settings on the main thread).
#[derive(Debug, Default)]
pub(crate) struct Session {
    pub pings: Vec<Ping>,
    /// Own placements waiting for the bridge, with their kind.
    pub outgoing: Vec<(Marker, usize)>,
    pub ping_controls: std::collections::VecDeque<super::pings::Outbound>,
    pub cancelled_pings: BTreeMap<(Uuid, Uuid), Instant>,
    pub pending_contacts: BTreeMap<(Uuid, Uuid), Instant>,
    pub seen_messages: BTreeMap<Uuid, Instant>,
    pub sender_pings: BTreeMap<Uuid, Instant>,
    pub last_ping: Option<Instant>,
    pub last_tap: Option<(Uuid, Instant)>,
    pub aimed_ping: Option<Uuid>,
    pub sound_pending: bool,
    pub set_outgoing: std::collections::VecDeque<String>,
    /// Parts queued since the queue was last empty (Sharing's progress).
    pub set_total: usize,
    pub last_set_send: Option<Instant>,
    pub inbox: super::transfer::Inbox,
    pub share_error: bool,
    /// Undo and redo of the active set, shared by the editor and the minimap.
    pub history: History,
    pub editing: bool,
    pub edit_drag: Option<EditGesture>,
    pub draw: Option<Shape>,
    pub drawing_start: Option<[f64; 3]>,
    pub capture_key: bool,
    /// The last removal of the Combat window, while it can be undone.
    pub undo: Option<super::undo::Undo>,
    /// "Remove" was pressed on a set with markers: its confirmation is open.
    pub confirm_remove_set: bool,
    /// A saved Combat setting changed since the settings file was last
    /// written: the once-a-second tick of the frame saves and clears it. Set
    /// by the Combat window's tabs, the library (`store_set`, `import_set`,
    /// `sets_panel`), the editor's map view and the mini-map's menu.
    pub unsaved: bool,
    /// Where Combat deaths happened lately: the danger zones of the
    /// tactical mini-map (`tactical_map`).
    pub danger: Vec<super::tactical_map::Danger>,
}
impl Clone for Session {
    fn clone(&self) -> Self {
        Self::default()
    }
}
impl PartialEq for Session {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Session {
    /// Everything back to the start: the logout. A drag under way is put
    /// back by `Settings::reset_session`, which calls this. What is still
    /// to be saved stays so.
    pub fn reset(&mut self) {
        *self = Self {
            unsaved: self.unsaved,
            ..Self::default()
        };
    }
    /// The placements and controls waiting to go out, when pings stop being
    /// shared: a ping queued for the others stays as a local one.
    pub fn stop_pings(&mut self) {
        self.outgoing.clear();
        self.ping_controls.clear();
        for ping in &mut self.pings {
            if ping.sharing == super::pings::ShareState::Queued {
                ping.sharing = super::pings::ShareState::Local;
            }
        }
    }
    /// Nothing more goes out: the pings above and the marker set on its way.
    pub fn stop_sharing(&mut self) {
        self.stop_pings();
        self.set_outgoing.clear();
    }
    /// The drawing and the editing end (the markers are off, or the tools).
    /// A drag under way is put back by `Settings::stop_editing`.
    pub fn stop_drawing(&mut self) {
        self.editing = false;
        self.clear_stroke();
    }
    /// The shape tool is put down with its first point (the shape is placed,
    /// cancelled, or the set changed); the editing goes on.
    pub fn clear_stroke(&mut self) {
        self.draw = None;
        self.drawing_start = None;
    }
    /// What the tools going off ends: the pings and their queues, the
    /// transfers both ways, the drawing, the editing and the key capture.
    /// The cooldowns and the replay guards stay, so that switching the tools
    /// off and on cannot replay a message, and the history waits for its set.
    pub fn stop(&mut self) {
        self.stop_drawing();
        self.capture_key = false;
        self.pings.clear();
        self.ping_controls.clear();
        self.aimed_ping = None;
        self.outgoing.clear();
        self.set_outgoing.clear();
        self.inbox = Default::default();
        self.sound_pending = false;
    }
    /// What stays behind in the region left: its pings and their queues,
    /// the transfers both ways, the drawing and the editing. The placement
    /// cooldown, the replay guards and the history (it follows the set,
    /// `Settings::sync_history`) are kept.
    pub fn leave_region(&mut self) {
        self.stop_drawing();
        self.pings.clear();
        self.ping_controls.clear();
        self.cancelled_pings.clear();
        self.aimed_ping = None;
        self.last_tap = None;
        self.pending_contacts.clear();
        self.outgoing.clear();
        self.set_outgoing.clear();
        self.inbox = Default::default();
    }
}

/// A drag on the minimap while editing: what moves, and the state to go
/// back to (undo, or Escape).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum EditGesture {
    Move {
        start: [f64; 2],
        originals: Vec<Marker>,
        before: Snapshot,
    },
    Handle {
        handle: crate::ui::combat_annotate::Handle,
        original: Marker,
        before: Snapshot,
    },
}
impl EditGesture {
    pub fn before(&self) -> &Snapshot {
        match self {
            Self::Move { before, .. } | Self::Handle { before, .. } => before,
        }
    }
}

/// The longest name of a marker or a set, in bytes: what goes into a file or
/// to residents is bounded that way (`Marker::valid`, `SetFile::valid`).
pub(crate) const MAX_NAME: usize = 128;
/// Brings a typed `name` within what a file and the residents' viewers take.
/// The field's own limit counts characters, and one may be four bytes long.
pub(crate) fn fit_name(name: &mut String) {
    name.retain(|c| !c.is_control());
    name.truncate(name.floor_char_boundary(MAX_NAME));
}
/// How many markers a set may hold.
pub(crate) const MAX_MARKERS: usize = 256;
/// How many layers a set may hold.
pub(crate) const MAX_LAYERS: usize = 8;

/// A named group of markers that can be hidden or locked together.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Layer {
    pub name: String,
    pub visible: bool,
    pub locked: bool,
}
impl Default for Layer {
    fn default() -> Self {
        Self {
            name: String::new(),
            visible: true,
            locked: false,
        }
    }
}
impl Layer {
    /// The layers a new set starts with.
    pub fn defaults() -> Vec<Layer> {
        [tr!("combat-layer-zones"), tr!("combat-layer-routes"), tr!("combat-layer-callouts")]
            .into_iter()
            .map(|name| Layer {
                name: name.into(),
                ..Layer::default()
            })
            .collect()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Marker {
    pub id: Uuid,
    pub name: String,
    pub position: [f64; 3],
    pub radius: f32,
    pub color: [u8; 4],
    pub selected: bool,
    #[serde(default)]
    pub shape: Shape,
    #[serde(default)]
    pub end: Option<[f64; 3]>,
    #[serde(default)]
    pub path: Vec<[f64; 3]>,
    #[serde(default)]
    pub hatched: bool,
    #[serde(default, skip_serializing_if = "Style::is_default")]
    pub style: Style,
}

impl Marker {
    pub fn shape(&self) -> Shape {
        if self.shape == Shape::Point && self.radius > 0.0 {
            Shape::Circle
        } else {
            self.shape
        }
    }
    pub fn valid(&self) -> bool {
        let coordinate = |p: &[f64; 3]| p.iter().all(|n| n.is_finite() && n.abs() < 1e10);
        !self.id.is_nil()
            && coordinate(&self.position)
            && self.end.as_ref().is_none_or(coordinate)
            && self.radius.is_finite()
            && (0.0..=1024.0).contains(&self.radius)
            && self.name.len() <= MAX_NAME
            && !self.name.chars().any(char::is_control)
            && self.path.len() <= 128
            && self.path.iter().all(coordinate)
            && (self.shape != Shape::Freehand || self.path.len() >= 2)
            && (self.shape != Shape::Route || (2..=128).contains(&self.path.len()))
            && (self.shape != Shape::Polygon || (3..=64).contains(&self.path.len()))
            && (!matches!(self.shape(), Shape::Square | Shape::Line | Shape::Rectangle | Shape::Arrow)
                || self
                    .end
                    .is_some_and(|end| (end[0] - self.position[0]).abs() <= 1024.0 && (end[1] - self.position[1]).abs() <= 1024.0))
            && (!matches!(self.shape, Shape::Polygon | Shape::Route | Shape::Freehand)
                || crate::ui::combat_annotate::extent(&self.path) <= 1024.0)
            && self.style.valid()
    }
    /// A marker of `shape` from a drag: `Rectangle`, `Square`, `Line`, `Arrow`.
    pub fn drawn(shape: Shape, position: [f64; 3], mut end: [f64; 3], color: [u8; 4]) -> Option<Self> {
        let dx = end[0] - position[0];
        let dy = end[1] - position[1];
        let size = dx.abs().max(dy.abs());
        if !size.is_finite() || size < 0.1 || size > 1024.0 {
            return None;
        }
        if shape == Shape::Square {
            end[0] = position[0] + if dx < 0.0 { -size } else { size };
            end[1] = position[1] + if dy < 0.0 { -size } else { size };
        }
        let m = Self {
            id: Uuid::new_v4(),
            position,
            color,
            shape,
            end: Some(end),
            ..Self::default()
        };
        m.valid().then_some(m)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Ping {
    pub marker: Marker,
    pub kind: usize,
    pub at: Instant,
    pub sender: Uuid,
    pub responders: std::collections::BTreeSet<Uuid>,
    pub recipients: std::collections::BTreeSet<Uuid>,
    pub acknowledged: bool,
    pub sharing: super::pings::ShareState,
}
impl Ping {
    /// Still shown: younger than `life` seconds (`Settings::ping_life`).
    pub fn alive(&self, now: Instant, life: f32) -> bool {
        now.saturating_duration_since(self.at).as_secs_f32() < life
    }
}

/// A resident whose position is known to the viewer.
pub(crate) struct Nearby {
    pub id: Uuid,
    pub name: String,
    /// Metres from us; None outside a region.
    pub distance: Option<f32>,
    /// Only the coarse location is known (no height).
    pub approximate: bool,
    /// The group title on their name tag; unknown beyond the draw distance.
    pub title: Option<String>,
}

/// The active group, and its members once their list has arrived.
pub(crate) struct ActiveGroup {
    pub name: String,
    pub members: Option<std::collections::BTreeSet<Uuid>>,
    /// The role titles of the group, folded like `sides::folded`, once the
    /// roles have arrived. A resident wearing one of them wears this group.
    pub titles: std::collections::BTreeSet<String>,
}

/// Read-only world data for Preferences; no live world borrow crosses a row.
#[derive(Default)]
pub(crate) struct Context {
    pub me: Uuid,
    pub position: Option<[f64; 3]>,
    pub identities: BTreeMap<Uuid, String>,
    /// The residents around us, nearest first.
    pub nearby: Vec<Nearby>,
    pub active_group: Option<ActiveGroup>,
    /// Names of the teammates, coloured residents and senders not around.
    pub names: BTreeMap<Uuid, String>,
    /// Everyone who counts as friendly now (Sides tab).
    pub friendly: std::collections::BTreeSet<Uuid>,
    /// The worn group is allied but its member list has not arrived.
    pub friendly_loading: bool,
    /// Everyone in our region: only they can receive anything.
    pub here: std::collections::BTreeSet<Uuid>,
}
impl Context {
    pub fn from_world(world: &World, cfg: &Settings) -> Self {
        let (x, y) = crate::ui::minimap::to_global(world, world.agent.position);
        let me = [x, y, world.agent.position.z as f64];
        let avatars = crate::ui::minimap::avatars(world).0;
        let titles: BTreeMap<Uuid, String> = world
            .objects
            .avatars()
            .filter_map(|(_, o)| o.group_title().map(|t| (o.full_id, t)))
            .collect();
        let mut nearby: Vec<Nearby> = avatars
            .iter()
            .map(|(id, pos, known)| {
                let (gx, gy) = crate::ui::minimap::to_global(world, *pos);
                let flat = (gx - me[0]).hypot(gy - me[1]);
                let distance = if *known { flat.hypot(pos.z as f64 - me[2]) } else { flat };
                Nearby {
                    id: *id,
                    name: world.social.display_name_of(id),
                    distance: world.main_region.map(|_| distance as f32),
                    approximate: !known,
                    title: titles.get(id).cloned(),
                }
            })
            .collect();
        nearby.sort_by(|a, b| a.distance.unwrap_or(f32::MAX).total_cmp(&b.distance.unwrap_or(f32::MAX)));
        let active = world.groups.active;
        let active_group = world
            .groups
            .groups
            .iter()
            .find(|g| g.id == active && !active.is_nil())
            .map(|g| ActiveGroup {
                name: g.name.clone(),
                members: world
                    .group_data
                    .get(&g.id)
                    .filter(|d| d.members_complete)
                    .map(|d| d.members.keys().copied().collect()),
                titles: world
                    .group_data
                    .get(&g.id)
                    .filter(|d| d.roles_complete)
                    .map(|d| {
                        d.roles
                            .values()
                            .map(|r| super::sides::folded(&r.title))
                            .chain(std::iter::once(super::sides::folded(&g.name)))
                            .filter(|t| !t.is_empty())
                            .collect()
                    })
                    .unwrap_or_default(),
            });
        let names = cfg
            .recipients
            .keys()
            .chain(cfg.session.inbox.senders.values())
            .map(|id| (*id, world.social.display_name_of(id)))
            .collect();
        let (friendly, _) = cfg
            .sides
            .resolve(world, &cfg.recipients, nearby.iter().map(|n| (n.id, n.title.clone())));
        Self {
            me: world.agent_id,
            position: world.main_region.map(|_| me),
            identities: cfg
                .session
                .pings
                .iter()
                .flat_map(|p| std::iter::once(p.sender).chain(p.responders.iter().copied()))
                .map(|id| (id, world.social.name_of(&id)))
                .collect(),
            nearby,
            active_group,
            names,
            friendly,
            friendly_loading: cfg.sides.group_loading(world),
            here: super::sides::in_region(world),
        }
    }
    /// A resident's name, around us or not.
    pub fn name_of(&self, id: &Uuid) -> String {
        self.nearby
            .iter()
            .find(|n| n.id == *id)
            .map(|n| n.name.clone())
            .or_else(|| self.names.get(id).cloned())
            .unwrap_or_else(|| "…".into())
    }
}

/// The ground under the markers on the editor's map and in the picture.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) enum Ground {
    /// Height-shaded terrain (and the map tiles in the editor).
    #[default]
    Shaded,
    /// One plain colour.
    Flat,
}

/// What the editor's map shows under the drawing, and what the picture of
/// the map is made of. It is kept with the combat settings.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct MapView {
    pub ground: Ground,
    pub objects: bool,
    pub parcels: bool,
    pub grid: bool,
    /// How bright the ground is, 0.2 to 1.
    pub dim: f32,
}

impl Default for MapView {
    fn default() -> Self {
        Self {
            ground: Ground::Shaded,
            objects: true,
            parcels: true,
            grid: false,
            dim: 1.0,
        }
    }
}

impl MapView {
    pub const PRESETS: usize = 3;

    /// 0 tactical (soft terrain, parcel lines), 1 detailed (everything),
    /// 2 clean (a plain ground, nothing else).
    pub fn preset(n: usize, grid: bool) -> Self {
        match n {
            0 => Self {
                ground: Ground::Shaded,
                objects: false,
                parcels: true,
                grid,
                dim: 0.6,
            },
            1 => Self { grid, ..Self::default() },
            _ => Self {
                ground: Ground::Flat,
                objects: false,
                parcels: false,
                grid,
                dim: 1.0,
            },
        }
    }

    /// The preset this view is, grid apart.
    pub fn preset_of(&self) -> Option<usize> {
        (0..Self::PRESETS).find(|n| {
            let v = Self::preset(*n, self.grid);
            v.ground == self.ground && v.objects == self.objects && v.parcels == self.parcels && (v.dim - self.dim).abs() < 0.005
        })
    }

    /// Within bounds, whatever a file said.
    pub fn sane(mut self) -> Self {
        self.dim = super::bounded(self.dim, 0.2, 1.0, 1.0);
        self
    }
}

/// What the user shares with their friendly residents (Sharing page).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharingMode {
    Off,
    Receive,
    Send,
    Both,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    pub library: super::sets::Library,
    pub current_region: Option<super::sets::RegionKey>,
    /// The name of `current_region`, for the library entry the region gets
    /// on first use: a region visited without placing anything has none.
    #[serde(skip)]
    pub current_region_name: String,
    pub enabled: bool,
    pub tools_enabled: bool,
    #[serde(skip)]
    pub combat_enabled: bool,
    pub pings_enabled: bool,
    pub offscreen_pings: bool,
    /// How opaque the plate behind a ping's label is, 0 to 1. At 0 there is
    /// none: the label is in the ping's colour, straight over the world.
    pub label_plate: f32,
    pub labels: bool,
    pub distances: bool,
    pub size: f32,
    /// The working copy of the active set; its layers are read from the set.
    pub markers: Vec<Marker>,
    /// The active set's layers (kept with the set, like `markers`).
    #[serde(skip)]
    pub layers: Vec<Layer>,
    pub colors: [[u8; 4]; 4],
    pub icons: [String; 4],
    pub seconds: f32,
    pub key: String,
    pub hold_ms: f32,
    pub auto_contact: bool,
    pub double_tap: bool,
    pub aim_fade: bool,
    pub share: bool,
    pub send_enabled: bool,
    pub receive_enabled: bool,
    /// Who receives your pings: 0 nobody, `sides::AUDIENCE` your friendly residents. Older
    /// files held 1 (selected people) and 2 (active group): `migrate_audience`.
    pub ping_audience: u8,
    /// Saved for older builds only; always equal to `sides.active_group`, which
    /// is the one read.
    pub share_group: bool,
    /// The teammates: also the friendly residents by name (Sides tab).
    pub recipients: BTreeMap<Uuid, bool>,
    /// The Sides tab: stances, group rules and the radar colours.
    #[serde(alias = "allies")]
    pub sides: super::sides::Sides,
    pub ping_sound: bool,
    pub sound_asset: String,
    pub sound_volume: f32,
    pub map_view: MapView,
    /// Metres above and below you that the tactical mini-map counts as your
    /// level; what is past them is another level, not drawn.
    pub level_band: f32,
    /// The lettered grid and its cell names on the tactical mini-map.
    pub map_grid: bool,
    /// The colour of the grid's lines, and how opaque they are, 0.05 to 1.
    pub map_grid_color: [u8; 4],
    pub map_grid_opacity: f32,
    /// The names and distances beside the contacts on the tactical mini-map.
    pub map_names: bool,
    /// The range rings of the tactical mini-map.
    pub map_rings: bool,
    /// The colour of the rings, and how opaque they are, 0.05 to 1.
    pub map_rings_color: [u8; 4],
    pub map_rings_opacity: f32,
    /// The ↑ ↓ distances to the builds of the other levels.
    pub map_levels: bool,
    /// Hide the contacts that are `hide_height` metres or more above or below
    /// you: other maps stacked over the same sim show up as dots otherwise.
    pub hide_far_height: bool,
    /// The height difference, in metres, from which `hide_far_height` hides.
    pub hide_height: f32,
    /// Show the objects whose every face is see-through on the radar. They
    /// are left out by default: they only clutter it.
    pub map_show_invisible: bool,
    /// Colour the radar's prims by owner and kind, as the mini-map does.
    /// Off, they are all the same neutral grey.
    pub map_color_prims: bool,
    /// Stop drawing the prims more than `map_below_limit` metres under you.
    /// Off, the radar draws everything below, faded.
    pub map_limit_below: bool,
    /// The depth, in metres, from which `map_limit_below` stops drawing.
    pub map_below_limit: f32,
    /// Nothing is painted on the radar past the edge of your sim: the world
    /// shows through there.
    pub map_clear_outside: bool,
    /// How opaque the radar's ground is inside your sim, 0.1 to 1.
    pub map_background: f32,
    /// How opaque the blocks' fills are, 0.2 to 1 (their edges stay solid).
    pub map_fill_opacity: f32,
    /// The live session: never written to the settings file.
    #[serde(skip)]
    pub session: Session,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            library: Default::default(),
            current_region: None,
            current_region_name: String::new(),
            enabled: false,
            tools_enabled: true,
            combat_enabled: true,
            pings_enabled: false,
            offscreen_pings: true,
            label_plate: 0.0,
            labels: true,
            distances: true,
            size: 8.0,
            markers: Vec::new(),
            layers: Layer::defaults(),
            colors: [[90, 180, 255, 255], [255, 70, 70, 255], [255, 200, 60, 255], [80, 240, 160, 255]],
            // a flag for the objective: with the pin of a plain ping, only the colour told them apart
            icons: ["map-pin-filled", "user-filled", "flag-filled", "users-group"].map(str::to_owned),
            seconds: 8.0,
            key: "KeyB".into(),
            hold_ms: 250.0,
            auto_contact: true,
            double_tap: true,
            aim_fade: true,
            share: false,
            send_enabled: true,
            receive_enabled: true,
            ping_audience: 0,
            share_group: false,
            recipients: BTreeMap::new(),
            sides: Default::default(),
            ping_sound: false,
            sound_asset: String::new(),
            sound_volume: 0.7,
            map_view: MapView::default(),
            level_band: super::tactical_map::LEVEL_BAND,
            map_grid: true,
            map_grid_color: super::tactical_map::OVERLAY_COLOR,
            map_grid_opacity: super::tactical_map::GRID_OPACITY,
            map_names: true,
            map_rings: true,
            map_rings_color: super::tactical_map::OVERLAY_COLOR,
            map_rings_opacity: super::tactical_map::RINGS_OPACITY,
            map_levels: true,
            hide_far_height: false,
            hide_height: super::tactical_map::HIDE_HEIGHT,
            map_show_invisible: false,
            map_color_prims: true,
            map_limit_below: false,
            map_below_limit: super::tactical_map::BELOW_LIMIT,
            map_clear_outside: true,
            map_background: super::tactical_map::BACKGROUND_OPACITY,
            map_fill_opacity: super::tactical_map::FILL_OPACITY,
            session: Session::default(),
        }
    }
}
pub(crate) fn kind_name(kind: usize) -> &'static str {
    match kind {
        1 => tr!("tactical-enemy"),
        2 => tr!("tactical-objective"),
        3 => tr!("tactical-help"),
        _ => tr!("tactical-ping"),
    }
}
pub(crate) use super::color;
/// Seconds between two pings of one person, ours and a peer's.
pub(crate) const PING_COOLDOWN: f32 = 3.0;

/// A global point in the main region's own metres, as the camera and the
/// avatars use them: the reverse of `ui::minimap::to_global` (no region yet:
/// the origin is 0, 0).
pub(crate) fn to_local(world: &World, p: [f64; 3]) -> glam::Vec3 {
    let (ox, oy) = world.main_origin().unwrap_or_default();
    glam::Vec3::new((p[0] - ox as f64) as f32, (p[1] - oy as f64) as f32, p[2] as f32)
}

fn icon_name(icon: &str) -> &'static str {
    match icon {
        "user-filled" => tr!("tactical-icon-person"),
        "users-group" => tr!("tactical-icon-team"),
        "alert-triangle-filled" => tr!("tactical-icon-danger"),
        "flag-filled" => tr!("tactical-icon-objective"),
        _ => tr!("tactical-icon-pin"),
    }
}

pub(crate) fn wheel_selection(ctx: &egui::Context, center: egui::Pos2) -> Option<usize> {
    wheel_choice(ctx.input(|i| i.pointer.hover_pos()).unwrap_or(center) - center)
}
fn wheel_choice(delta: egui::Vec2) -> Option<usize> {
    if !delta.is_finite() || delta.length() < 52.0 {
        return None;
    }
    Some(
        // f32 rem_euclid can round a tiny negative angle up to TAU at the
        // seam. Wrap the resulting index too, so it never escapes 0..4.
        (((delta.y.atan2(delta.x) + std::f32::consts::FRAC_PI_4).rem_euclid(std::f32::consts::TAU)) / std::f32::consts::FRAC_PI_2) as usize
            % 4,
    )
}
pub(crate) fn world_overlay(
    ctx: &egui::Context,
    p: &Palette,
    projector: &crate::ui::hud::Projector,
    world: &World,
    cfg: &mut Settings,
    mouselook: bool,
) {
    cfg.session.aimed_ping = None;
    if !cfg.available() || !cfg.pings_enabled {
        return;
    }
    super::navigation::show(ctx, p, projector, world, cfg, mouselook);
    cfg.session.aimed_ping = super::navigation::aimed(ctx, projector, world, cfg, mouselook);
}
/// A `key` that names a mouse button (`Mouse:Middle`, `Mouse:Back`...)
/// instead of a keyboard key.
pub const MOUSE_KEY_PREFIX: &str = "Mouse:";

/// The input a saved bind names: a keyboard key, or a mouse button.
pub(crate) fn bound_input(bind: &str) -> crate::keybinds::Input {
    match bind.strip_prefix(MOUSE_KEY_PREFIX) {
        Some(button) => crate::keybinds::Input::Mouse(button.to_owned()),
        None => crate::keybinds::Input::Key(bind.to_owned()),
    }
}

impl Settings {
    /// The bound ping input: a keyboard key or a mouse button.
    pub fn input(&self) -> crate::keybinds::Input {
        bound_input(&self.key)
    }

    /// The marker of a ping of `kind`: its name and colour.
    pub fn ping_marker(&self, id: Uuid, kind: usize, position: [f64; 3]) -> Marker {
        Marker {
            id,
            name: kind_name(kind).into(),
            position,
            color: self.colors[kind],
            ..Marker::default()
        }
    }
    /// How long a ping is shown, in seconds.
    pub fn ping_life(&self) -> f32 {
        self.seconds.clamp(1.0, 60.0)
    }
    pub fn available(&self) -> bool {
        self.tools_enabled && self.combat_enabled
    }
    /// A saved setting changed: the next tick writes the settings file.
    pub fn mark_unsaved(&mut self) {
        self.session.unsaved = true;
    }
    pub fn layer_visible(&self, m: &Marker) -> bool {
        self.layers.get(usize::from(m.style.layer)).is_none_or(|l| l.visible)
    }
    pub fn layer_locked(&self, m: &Marker) -> bool {
        self.layers.get(usize::from(m.style.layer)).is_some_and(|l| l.locked)
    }
    /// Drops a drag under way, putting the markers back as they were.
    pub fn cancel_gesture(&mut self) {
        if let Some(gesture) = self.session.edit_drag.take() {
            let before = gesture.before().clone();
            (self.markers, self.layers) = (before.markers, before.layers);
        }
    }
    /// The next unused letter, then number, for a pin's badge.
    pub fn next_badge(&self) -> String {
        let used: std::collections::BTreeSet<&str> = self
            .markers
            .iter()
            .filter(|m| m.shape == Shape::Pin)
            .map(|m| m.style.badge.as_str())
            .collect();
        ('A'..='Z')
            .map(|c| c.to_string())
            .chain((1..=99).map(|n| n.to_string()))
            .find(|b| !used.contains(b.as_str()))
            .unwrap_or_default()
    }
    /// Puts a nameless marker (`Point` or `Pin`) on the map, selected, as one
    /// undo step: the minimap's quick placement.
    pub fn place_marker(&mut self, shape: Shape, position: [f64; 3]) {
        if self.markers.len() >= MAX_MARKERS {
            return;
        }
        self.sync_history();
        let before = self.snapshot();
        let mut m = Marker {
            id: Uuid::new_v4(),
            position,
            color: self.colors[2],
            shape,
            selected: true,
            ..Marker::default()
        };
        if shape == Shape::Pin {
            m.style.badge = self.next_badge();
            m.style.icon = "map-pin-filled".into();
        }
        for other in &mut self.markers {
            other.selected = false;
        }
        self.markers.push(m);
        self.push_undo(before);
    }
    /// On the map: its layer and itself are not hidden.
    pub fn shown(&self, m: &Marker) -> bool {
        self.layer_visible(m) && !m.style.hidden
    }
    /// Fixed in place: its layer or itself is locked.
    pub fn frozen(&self, m: &Marker) -> bool {
        self.layer_locked(m) || m.style.locked
    }
    /// The markers to draw, back to front: by layer, then in the set's order.
    pub fn draw_order(&self) -> Vec<&Marker> {
        let top = self.layers.len().saturating_sub(1);
        let mut shown: Vec<&Marker> = self.markers.iter().filter(|m| self.shown(m)).collect();
        shown.sort_by_key(|m| usize::from(m.style.layer).min(top));
        shown
    }
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            markers: self.markers.clone(),
            layers: self.layers.clone(),
        }
    }
    /// Starts a history for the set now active; an older one is dropped.
    pub fn sync_history(&mut self) {
        let of = self.current_region.clone().map(|key| {
            let active = self.library.region(&key).and_then(|r| r.active);
            (key, active)
        });
        if self.session.history.of != of {
            self.session.history = History { of, ..History::default() };
        }
    }
    /// Remembers `before`, the state a change started from.
    pub fn push_undo(&mut self, before: Snapshot) {
        if self.session.history.undo.len() == UNDO_STEPS {
            self.session.history.undo.remove(0);
        }
        self.session.history.undo.push(before);
        self.session.history.redo.clear();
    }
    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.session.history.undo.pop() else {
            return false;
        };
        let now = self.snapshot();
        self.session.history.redo.push(now);
        (self.markers, self.layers) = (previous.markers, previous.layers);
        true
    }
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.session.history.redo.pop() else {
            return false;
        };
        let now = self.snapshot();
        self.session.history.undo.push(now);
        (self.markers, self.layers) = (next.markers, next.layers);
        true
    }
    /// Reads the selected set of `key` into the working copy (none when the
    /// region has no entry or no set).
    pub(crate) fn adopt_selected(&mut self, key: &super::sets::RegionKey) {
        let set = self.library.region(key).and_then(|r| r.selected()).cloned();
        self.adopt(set.as_ref());
    }
    /// Reads `set` into the working copy; no set leaves it empty, with the default layers.
    pub(crate) fn adopt(&mut self, set: Option<&super::sets::MarkerSet>) {
        self.markers = set.map(|s| s.markers.clone()).unwrap_or_default();
        self.layers = set
            .map(|s| s.layers.clone())
            .filter(|l| !l.is_empty())
            .unwrap_or_else(Layer::defaults);
    }
    /// Adds a set read from a file as a new set of this region, which becomes
    /// the active one; false when there is no region to hold it.
    pub fn import_set(&mut self, file: super::sets::SetFile) -> bool {
        let Some(key) = self.current_region.clone() else {
            return false;
        };
        self.save_set();
        if let Some(view) = file.view {
            self.map_view = view.sane();
        }
        let region = self.library.region_mut(&key, &self.current_region_name);
        let name = if file.name.is_empty() {
            tr!("tactical-set-default").to_owned()
        } else {
            file.name
        };
        region.add_layered(name, &file.markers, &file.layers);
        self.adopt_selected(&key);
        self.sync_history();
        self.session.unsaved = true;
        true
    }
    /// The active set's name in this region.
    pub fn active_set_name(&self) -> String {
        self.current_region
            .as_ref()
            .and_then(|key| self.library.region(key))
            .and_then(|r| r.selected())
            .map(|s| s.name.clone())
            .unwrap_or_default()
    }
    /// Queues the active set's markers (`selected_only`: the selected ones)
    /// for the recipients; `share_error` when it cannot.
    pub fn send_markers(&mut self, selected_only: bool) {
        if !self.available() || !self.may_send() {
            return;
        }
        let markers = self.markers.iter().filter(|m| !selected_only || m.selected).cloned().collect();
        let file = super::sets::SetFile::new(self.active_set_name(), self.layers.clone(), markers);
        match super::transfer::encode(&file) {
            Ok(chunks) if self.session.set_outgoing.len() + chunks.len() <= 512 => {
                if self.session.set_outgoing.is_empty() {
                    self.session.set_total = 0;
                }
                self.session.set_total += chunks.len();
                self.session.set_outgoing.extend(chunks);
                self.session.share_error = false;
            }
            _ => self.session.share_error = true,
        }
    }
    /// Makes `key` the current region and reads its active set into the
    /// working copy. The library gets no entry for it: the first marker,
    /// layer change, import or visit of the sets panel creates the region
    /// and its default set, so a region only travelled through leaves
    /// nothing in the settings.
    pub fn enter_region(&mut self, key: super::sets::RegionKey, name: &str) {
        if self.current_region.as_ref() == Some(&key) {
            return;
        }
        self.cancel_gesture();
        self.session.leave_region();
        if self.current_region.is_some() {
            self.store_set();
            self.current_region = None;
        } else if !self.markers.is_empty() {
            self.library.unassigned.append(&mut self.markers);
        }
        self.adopt_selected(&key);
        self.current_region = Some(key);
        self.current_region_name = name.to_owned();
    }

    /// Ends the session (logout): a drag under way is put back first.
    pub fn reset_session(&mut self) {
        self.cancel_gesture();
        self.session.reset();
    }

    /// The tools are off (Combat mode or their own switch): what they were
    /// doing stops, a drag under way is put back first.
    pub fn stop_tools(&mut self) {
        self.cancel_gesture();
        self.session.stop();
    }

    /// The markers are off, or the tools: the drawing and the editing end,
    /// a drag under way is put back first.
    pub fn stop_editing(&mut self) {
        self.cancel_gesture();
        self.session.stop_drawing();
    }

    pub fn save_set(&mut self) {
        if self.session.edit_drag.is_some() {
            return;
        }
        self.store_set();
    }

    /// Writes the working copy into the current region's active set. A
    /// region without an entry gets one, with a default set, as soon as
    /// the working copy holds something (a marker, or layers that are not
    /// the default ones); untouched, it stays out of the library. The
    /// library is marked unsaved only when the set really changed: the
    /// save tick calls this every second.
    fn store_set(&mut self) {
        let Some(key) = self.current_region.clone() else {
            return;
        };
        let used = !self.markers.is_empty() || self.layers != Layer::defaults();
        let known = self.library.regions.iter().any(|r| r.key == key);
        if !used && !known {
            return;
        }
        let region = self.library.region_mut(&key, &self.current_region_name);
        let mut changed = !known;
        if region.active.is_none() && used {
            region.add(tr!("tactical-set-default").into(), &self.markers);
            changed = true;
        }
        changed |= region.save(&self.markers);
        changed |= region.save_layers(&self.layers);
        if changed {
            self.session.unsaved = true;
        }
    }

    pub fn add_marker(&mut self, position: [f64; 3]) {
        if self.markers.len() < MAX_MARKERS {
            self.markers.push(Marker {
                id: Uuid::new_v4(),
                position,
                color: self.colors[2],
                ..Marker::default()
            });
        }
    }
    pub fn ping(&mut self, position: [f64; 3], kind: usize) {
        self.ping_at(position, kind, Instant::now());
    }
    pub fn ping_at(&mut self, position: [f64; 3], kind: usize, now: Instant) -> bool {
        if !self.available()
            || !self.pings_enabled
            || kind >= 4
            || !position.iter().all(|v| v.is_finite() && v.abs() < 1e10)
            || self
                .session
                .last_ping
                .is_some_and(|at| now.saturating_duration_since(at).as_secs_f32() < PING_COOLDOWN)
        {
            return false;
        }
        self.session.last_ping = Some(now);
        self.session.sound_pending = true;
        let marker = self.ping_marker(Uuid::new_v4(), kind, position);
        if self.sending() && self.session.outgoing.len() < 256 {
            self.session.outgoing.push((marker.clone(), kind));
        }
        if self.session.pings.len() >= 64 {
            self.session.pings.remove(0);
        }
        let mut ping = Ping::new(marker, kind, now);
        if self.session.outgoing.iter().any(|(m, _)| m.id == ping.marker.id) {
            ping.sharing = super::pings::ShareState::Queued;
        }
        self.session.pings.push(ping);
        true
    }
    /// A ping a peer placed: kept for its few seconds, at most one per peer
    /// every three seconds.
    pub fn accept_place(&mut self, sender: Uuid, marker: Marker, kind: usize, now: Instant) -> bool {
        if sender.is_nil() || kind >= 4 || !marker.valid() || self.session.seen_messages.contains_key(&marker.id) || !self.pings_enabled {
            return false;
        }
        if self
            .session
            .sender_pings
            .get(&sender)
            .is_some_and(|at| now.saturating_duration_since(*at).as_secs_f32() < PING_COOLDOWN)
        {
            return false;
        }
        if self.session.sender_pings.len() >= 512 && !self.session.sender_pings.contains_key(&sender) {
            return false;
        }
        self.session.sender_pings.insert(sender, now);
        if self.session.pings.len() >= 64 {
            self.session.pings.remove(0);
        }
        let mut ping = Ping::new(marker.clone(), kind, now);
        ping.sender = sender;
        self.session.pings.push(ping);
        self.session.sound_pending = true;
        self.session.seen_messages.insert(marker.id, now);
        true
    }
    /// The one sharing choice the Sharing page shows, derived from the saved switches.
    /// `share` off, or send and receive both off, reads as Off.
    pub fn sharing_mode(&self) -> SharingMode {
        match (self.share, self.send_enabled, self.receive_enabled) {
            (true, true, true) => SharingMode::Both,
            (true, true, false) => SharingMode::Send,
            (true, false, true) => SharingMode::Receive,
            _ => SharingMode::Off,
        }
    }
    /// Off clears `share` only, so turning sharing back on restores the old send and
    /// receive choices; any other mode sets them and, when sending, the friendly audience.
    pub fn set_sharing_mode(&mut self, mode: SharingMode) {
        match mode {
            SharingMode::Off => self.share = false,
            _ => {
                self.share = true;
                self.send_enabled = matches!(mode, SharingMode::Send | SharingMode::Both);
                self.receive_enabled = matches!(mode, SharingMode::Receive | SharingMode::Both);
                if self.send_enabled {
                    self.ping_audience = super::sides::AUDIENCE;
                }
            }
        }
    }
    /// Pings and sets go to someone: sharing on, sending on and an audience chosen.
    pub fn sending(&self) -> bool {
        self.share && self.send_enabled && self.ping_audience != 0
    }
    pub fn receiving(&self) -> bool {
        self.share && self.receive_enabled
    }
    /// Sharing is on and sending is allowed, whatever the audience: answering or
    /// cancelling a ping goes to the people who already hold it.
    pub fn may_send(&self) -> bool {
        self.share && self.send_enabled
    }
    /// The Sharing tab keeps one choice of who receives, "friendly": the older teammates
    /// and active group audiences become friendly, and the group switch follows the friendly group.
    pub fn migrate_audience(&mut self) {
        if self.share_group || self.ping_audience == 2 {
            self.sides.active_group = true;
        }
        if self.ping_audience == 1 || self.ping_audience == 2 {
            self.ping_audience = super::sides::AUDIENCE;
        }
        self.share_group = self.sides.active_group;
    }
    pub fn prune(&mut self) {
        self.session.share_error |= self.session.inbox.expire(Instant::now());
        let (now, life) = (Instant::now(), self.ping_life());
        self.session.pings.retain(|p| p.alive(now, life));
        self.session.sender_pings.retain(|_, at| at.elapsed().as_secs() < 60);
        self.session.seen_messages.retain(|_, at| at.elapsed().as_secs() < 120);
        self.session.cancelled_pings.retain(|_, at| at.elapsed().as_secs() < 120);
        self.session.pending_contacts.retain(|_, at| at.elapsed().as_secs() < 120);
        self.session.ping_controls.retain(|p| p.at.elapsed().as_secs() < 60);
    }
    /// The markers and the pings on the radar; `names` places the ping names
    /// off you and the contacts.
    pub fn map(&self, painter: &egui::Painter, view: &View, world: &World, mut names: super::tactical_map::PingNames<'_>) {
        if !self.available() {
            return;
        }
        if self.enabled {
            // the mini-map is small: a name that would land on another is
            // left out, the first drawn keeps its place
            let order = self.draw_order();
            let shown = crate::ui::combat_annotate::names_shown(view, order.iter().copied(), self.size);
            for (marker, named) in order.into_iter().zip(shown) {
                self.paint_named(painter, view, marker, named);
            }
        }
        if self.pings_enabled {
            for ping in &self.session.pings {
                let mut marker = ping.marker.clone();
                marker.name = format!("{} · {}", super::ping_ui::short_name(ping, world), kind_name(ping.kind));
                if ping.acknowledged || !ping.responders.is_empty() {
                    marker.name.push_str("  ✓");
                }
                self.paint_named(painter, view, &marker, false);
                if self.labels {
                    let at = view.to_screen(ping.marker.position[0], ping.marker.position[1]);
                    names.paint(painter, at, self.size, &marker.name, color(ping.marker.color));
                }
                paint_icon(
                    painter,
                    view.to_screen(ping.marker.position[0], ping.marker.position[1]),
                    self.size,
                    &self.icons[ping.kind.min(3)],
                    color(ping.marker.color),
                );
            }
        }
    }
    pub fn paint_map(&self, painter: &egui::Painter, view: &View, m: &Marker) {
        self.paint_named(painter, view, m, true);
    }
    /// A marker on the mini-map; `named` false leaves its name out.
    fn paint_named(&self, painter: &egui::Painter, view: &View, m: &Marker, named: bool) {
        crate::ui::combat_annotate::paint(
            painter,
            view,
            m,
            &crate::ui::combat_annotate::Look {
                labels: self.labels && named,
                point_size: self.size,
                ..Default::default()
            },
        );
    }
}
/// A map of callouts for the offline demo, around `at` (global metres): a
/// zone, a turned cover, a route, an arrow, two pins, a text and a hatched
/// circle, on the three default layers.
pub(crate) fn demo_callouts(at: [f64; 2], z: f64) -> Vec<Marker> {
    let pt = |dx: f64, dy: f64| [at[0] + dx, at[1] + dy, z];
    let base = |shape: Shape, name: &str, color: [u8; 4], layer: u8| Marker {
        id: Uuid::new_v4(),
        name: name.into(),
        shape,
        color,
        position: pt(0.0, 0.0),
        style: Style { layer, ..Style::default() },
        ..Marker::default()
    };
    let mut out = Vec::new();
    let mut bridge = base(Shape::Polygon, "Bridge", [239, 68, 68, 255], 0);
    bridge.path = vec![
        pt(-60.0, 30.0),
        pt(-30.0, 50.0),
        pt(10.0, 44.0),
        pt(22.0, 20.0),
        pt(-8.0, 12.0),
        pt(-40.0, 8.0),
    ];
    // under the "MID" callout, not on it
    bridge.style.label_dy = -12.0;
    bridge.position = bridge.path[0];
    bridge.style.fill = 28;
    bridge.style.dash = Dash::Dashed;
    bridge.style.width = 2.5;
    bridge.selected = true;
    out.push(bridge);
    let mut cover = base(Shape::Rectangle, "Cover", [96, 165, 250, 255], 0);
    cover.position = pt(30.0, -30.0);
    cover.end = Some(pt(62.0, -14.0));
    cover.style.fill = 22;
    cover.style.angle = 28.0;
    out.push(cover);
    let mut yard = base(Shape::Circle, "Yard", [74, 222, 128, 255], 0);
    yard.position = pt(-50.0, -40.0);
    yard.radius = 18.0;
    yard.hatched = true;
    out.push(yard);
    let mut attack = base(Shape::Route, "Attack path", [249, 115, 22, 255], 1);
    attack.path = vec![pt(-80.0, -70.0), pt(-40.0, -62.0), pt(-5.0, -30.0), pt(20.0, 0.0), pt(34.0, 28.0)];
    attack.position = attack.path[0];
    attack.style.dash = Dash::Dashed;
    attack.style.width = 3.0;
    out.push(attack);
    let mut flank = base(Shape::Arrow, "Flank", [74, 222, 128, 255], 1);
    flank.position = pt(70.0, 50.0);
    flank.end = Some(pt(44.0, 12.0));
    flank.style.width = 3.0;
    out.push(flank);
    for (name, badge, icon, dx, dy, color) in [
        ("Spawn", "A", "flag-filled", -78.0, -78.0, [74, 222, 128, 255]),
        ("Objective", "B", "star-filled", 40.0, 36.0, [250, 204, 21, 255]),
    ] {
        let mut pin = base(Shape::Pin, name, color, 2);
        pin.position = pt(dx, dy);
        pin.style.badge = badge.into();
        pin.style.icon = icon.into();
        out.push(pin);
    }
    let mut text = base(Shape::Text, "MID", [232, 237, 251, 255], 2);
    text.position = pt(-10.0, 28.0);
    text.style.text_size = 18.0;
    out.push(text);
    out
}

/// The colour and icon of one ping kind (Pings tab).
pub(crate) fn kind_style(ui: &mut egui::Ui, p: &Palette, cfg: &mut Settings, kind: usize) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        changed |= widgets::color_button(ui, p, ("ping-kind", kind), &mut cfg.colors[kind], false).changed();
        egui::ComboBox::from_id_salt(("ping-icon", kind))
            .selected_text(icon_name(&cfg.icons[kind]))
            .show_ui(ui, |ui| {
                for icon in [
                    "map-pin-filled",
                    "user-filled",
                    "users-group",
                    "alert-triangle-filled",
                    "flag-filled",
                ] {
                    if crate::ui::icons::embedded(icon) {
                        ui.horizontal(|ui| {
                            if let Some(picture) = crate::ui::icons::global(icon) {
                                ui.image((picture.id(), egui::Vec2::splat(16.0)));
                            }
                            changed |= ui
                                .selectable_value(&mut cfg.icons[kind], icon.to_owned(), icon_name(icon))
                                .changed();
                        });
                    }
                }
            });
    });
    changed
}

/// "24 m", or "~120 m" from a coarse location.
pub(crate) fn distance_text(n: &Nearby) -> String {
    match n.distance {
        Some(d) if n.approximate => format!("~{d:.0} m"),
        Some(d) => format!("{d:.0} m"),
        None => String::new(),
    }
}

/// The markers' look on the map and the drawing tools (Marker sets tab).
pub(crate) fn marker_display(ui: &mut egui::Ui, p: &Palette, cfg: &mut Settings) -> bool {
    let before = (cfg.session.editing, cfg.enabled, cfg.labels, cfg.size);
    crate::ui::combat_cards::switch_row(ui, p, &mut cfg.enabled, tr!("tactical-markers"), "");
    crate::ui::combat_cards::switch_row(ui, p, &mut cfg.labels, tr!("tactical-labels"), "");
    crate::ui::combat_cards::switch_row(ui, p, &mut cfg.session.editing, tr!("tactical-edit"), tr!("tactical-edit-help"));
    crate::ui::combat_cards::slider_row(ui, tr!("combat-size"), "", &mut cfg.size, 3.0..=32.0, "");
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for shape in [Shape::Rectangle, Shape::Line] {
            let icon = crate::ui::combat_editor::shape_icon(shape);
            if widgets::action_button(ui, p, icon, shape.label(), widgets::ActionKind::Flat, egui::vec2(0.0, 26.0)).clicked() {
                cfg.enabled = true;
                cfg.session.draw = Some(shape);
                cfg.session.drawing_start = None;
            }
        }
    });
    before != (cfg.session.editing, cfg.enabled, cfg.labels, cfg.size)
}

/// The markers of the active set, one line each: an eye to show or hide it
/// on the map, a send tick, its colour, its shape, its name, and a button to
/// remove it. Shaping them is the region editor's job (Marker sets tab).
/// True when a marker was added, shown or hidden, ticked, recoloured, renamed
/// or removed.
pub(crate) fn marker_list(ui: &mut egui::Ui, p: &Palette, context: &Context, cfg: &mut Settings) -> bool {
    let mut changed = false;
    if widgets::action_button_if(
        ui,
        p,
        "map-pin-filled",
        tr!("tactical-add"),
        widgets::ActionKind::Flat,
        egui::vec2(0.0, 26.0),
        context.position.is_some(),
    )
    .clicked()
        && let Some(position) = context.position
    {
        // a full set (`MAX_MARKERS`) adds nothing
        let count = cfg.markers.len();
        cfg.place_marker(Shape::Pin, position);
        changed = cfg.markers.len() != count;
    }
    ui.add_space(4.0);
    let mut remove = None;
    for (i, m) in cfg.markers.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            // two icons, so hiding and sending no longer read as one tick
            if widgets::icon_toggle(
                ui,
                p,
                if m.style.hidden { "eye-off" } else { "eye-filled" },
                if m.style.hidden {
                    tr!("tactical-marker-show")
                } else {
                    tr!("tactical-marker-hide")
                },
                !m.style.hidden,
            ) {
                m.style.hidden = !m.style.hidden;
                changed = true;
            }
            if widgets::icon_toggle(ui, p, "send-filled", tr!("tactical-send-tick"), m.selected) {
                m.selected = !m.selected;
                changed = true;
            }
            changed |= widgets::color_button(ui, p, ("marker-list-color", m.id), &mut m.color, true).changed();
            if let Some(icon) = crate::ui::icons::global(crate::ui::combat_editor::shape_icon(m.shape())) {
                ui.add(egui::Image::new((icon.id(), egui::Vec2::splat(14.0))).tint(p.muted));
            }
            let room = (ui.available_width() - 34.0).max(60.0);
            let hint = m.shape().label();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut m.name)
                        .char_limit(MAX_NAME)
                        .hint_text(hint)
                        .desired_width(room),
                )
                .changed()
            {
                fit_name(&mut m.name);
                changed = true;
            }
            if widgets::icon_button(ui, p, "trash-filled", tr!("tactical-remove"), true) {
                remove = Some(i);
            }
        });
    }
    if let Some(i) = remove {
        cfg.sync_history();
        let before = cfg.snapshot();
        cfg.markers.remove(i);
        cfg.push_undo(before);
        changed = true;
    }
    cfg.save_set();
    changed
}

pub(crate) fn sets_panel(ui: &mut egui::Ui, p: &Palette, cfg: &mut Settings) {
    let Some(key) = cfg.current_region.clone() else {
        ui.label(tr!("tactical-set-region-required"));
        return;
    };
    cfg.save_set();
    let mut changed = false;
    let region = cfg.library.region_mut(&key, &cfg.current_region_name);
    // a fresh region shows its default set, created here on first use
    if region.sets.is_empty() {
        region.add_layered(tr!("tactical-set-default").into(), &cfg.markers, &cfg.layers);
        changed = true;
    }
    let previous = region.active;
    egui::ComboBox::from_id_salt("combat-set")
        .selected_text(region.selected().map(|s| s.name.as_str()).unwrap_or_default())
        .show_ui(ui, |ui| {
            for set in &region.sets {
                ui.selectable_value(&mut region.active, Some(set.id), &set.name);
            }
        });
    if let Some(set) = region.sets.iter_mut().find(|s| Some(s.id) == region.active) {
        // its label beside it: under the list, a bare field read as a second list
        ui.horizontal(|ui| {
            ui.label(tr!("tactical-set-name"));
            if ui.add(egui::TextEdit::singleline(&mut set.name).char_limit(MAX_NAME)).changed() {
                fit_name(&mut set.name);
                changed = true;
            }
        });
    }
    let mut remove = false;
    ui.horizontal_wrapped(|ui| {
        let size = egui::vec2(0.0, 26.0);
        let flat = widgets::ActionKind::Flat;
        if widgets::action_button(ui, p, "plus", tr!("tactical-set-new"), flat, size).clicked() {
            // numbered, so that the list does not fill with sets of one name
            region.add(tr!("tactical-set-numbered", number = region.sets.len() + 1), &[]);
            changed = true;
        }
        if widgets::action_button(ui, p, "copy-filled", tr!("tactical-set-duplicate"), flat, size).clicked() {
            let name = region.selected().map(|s| s.name.clone()).unwrap_or_default();
            region.add_layered(name, &cfg.markers, &cfg.layers);
            changed = true;
        }
        if widgets::action_button(ui, p, "trash-filled", tr!("tactical-remove"), widgets::ActionKind::Danger, size).clicked() {
            remove = true;
        }
    });
    // "Remove" asks first when the set holds markers (an empty one goes at
    // once); the removal can be undone either way
    let (name, count) = region
        .selected()
        .map(|set| (set.name.clone(), set.markers.len()))
        .unwrap_or_default();
    if remove {
        if count > 0 {
            cfg.session.confirm_remove_set = true;
            remove = false;
        }
    } else if cfg.session.confirm_remove_set {
        let title = tr!("tactical-remove-set-title", name = name.as_str());
        let body = tr!("tactical-remove-set-body", count = count);
        let answer = crate::ui::combat_cards::confirm(
            ui.ctx(),
            p,
            "tactical-remove-set",
            &title,
            &body,
            "trash-filled",
            tr!("tactical-remove-set"),
        );
        if let Some(yes) = answer {
            cfg.session.confirm_remove_set = false;
            remove = yes;
        }
    }
    if remove {
        let text = tr!("combat-undo-set", name = name.as_str());
        let step = super::undo::Undo::tactical(cfg, text, std::time::Instant::now());
        super::undo::record(cfg, step);
        cfg.library.region_mut(&key, &cfg.current_region_name).remove_active();
        changed = true;
    }
    let region = cfg.library.region_mut(&key, &cfg.current_region_name);
    if region.active != previous {
        cfg.adopt_selected(&key);
        cfg.session.clear_stroke();
        changed = true;
    }
    if changed {
        cfg.session.unsaved = true;
    }
    if !cfg.library.unassigned.is_empty() {
        widgets::surface(ui, p, |ui| {
            ui.label(tr!("tactical-set-unassigned"));
            if widgets::action_button(
                ui,
                p,
                "check",
                tr!("tactical-set-assign"),
                widgets::ActionKind::Flat,
                egui::vec2(0.0, 26.0),
            )
            .clicked()
            {
                let markers = std::mem::take(&mut cfg.library.unassigned);
                let region = cfg.library.region_mut(&key, &cfg.current_region_name);
                region.add(tr!("tactical-set-unassigned").into(), &markers);
                cfg.adopt_selected(&key);
                cfg.session.unsaved = true;
            }
        });
    }
}

pub(super) fn paint_icon(painter: &egui::Painter, at: egui::Pos2, size: f32, name: &str, c: Color32) {
    if let Some(icon) = crate::ui::icons::global(name) {
        painter.image(
            icon.id(),
            egui::Rect::from_center_size(at, egui::Vec2::splat(size * 2.0)),
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            c,
        );
    } else {
        painter.circle_stroke(at, size, Stroke::new(2.0, c));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_name_in_another_script_still_fits_a_file() {
        // 128 characters pass the field's limit, and take three bytes each
        let mut m = Marker {
            id: Uuid::new_v4(),
            name: "橋".repeat(MAX_NAME),
            ..Marker::default()
        };
        assert!(!m.valid());
        let file = super::super::sets::SetFile::new(m.name.clone(), Vec::new(), vec![m.clone()]);
        assert!(file.valid(), "an older name is cut rather than the set refused");
        fit_name(&mut m.name);
        assert!(m.valid());
        assert_eq!(m.name, "橋".repeat(MAX_NAME / 3), "whole characters only");
        let mut short = "Spawn\t".to_owned();
        fit_name(&mut short);
        assert_eq!(short, "Spawn");
    }

    #[test]
    fn a_bind_names_a_key_or_a_mouse_button() {
        use crate::keybinds::Input;
        assert_eq!(bound_input("KeyB"), Input::Key("KeyB".into()));
        assert_eq!(bound_input("Mouse:Middle"), Input::Mouse("Middle".into()));
    }

    #[test]
    fn a_file_saved_with_allies_loads_as_sides() {
        let enemy = "11111111-1111-1111-1111-111111111111";
        let group = "22222222-2222-2222-2222-222222222222";
        let old = format!(
            r#"{{"share":true,"send_enabled":true,"receive_enabled":true,"ping_audience":3,
            "allies":{{"enabled":true,"active_group":false,"groups":["{group}"],"enemies":["{enemy}"],
            "color":[1,2,3,4],"others":[255,90,90,255]}}}}"#
        );
        let mut cfg: Settings = serde_json::from_str(&old).expect("old file");
        cfg.migrate_audience();
        let sides = &cfg.sides;
        assert!(sides.enabled && !sides.active_group);
        assert!(sides.groups.contains(&Uuid::parse_str(group).expect("uuid")));
        assert!(sides.hostile.contains(&Uuid::parse_str(enemy).expect("uuid")));
        assert_eq!(sides.friendly_color, [1, 2, 3, 4]);
        assert_eq!(sides.unmarked_color, super::super::sides::Sides::default().unmarked_color);
        // The allies audience (3) is the friendly audience: the file keeps sending to them.
        assert_eq!(cfg.ping_audience, super::super::sides::AUDIENCE);
        assert!(cfg.sending() && cfg.receiving());
        assert!(!cfg.share_group, "the old group switch follows sides.active_group");
        // Saved again, it carries the new key only.
        let saved = serde_json::to_string(&cfg).expect("save");
        assert!(saved.contains("\"sides\"") && !saved.contains("\"allies\""));
    }

    #[test]
    fn the_older_audiences_become_friendly_and_the_group_switch_follows_the_friendly_group() {
        // the worn group is allied by default: these files had it off
        let off = super::super::sides::Sides {
            active_group: false,
            ..Default::default()
        };
        let mut cfg = Settings {
            ping_audience: 2,
            sides: off.clone(),
            ..Settings::default()
        };
        cfg.migrate_audience();
        assert_eq!(cfg.ping_audience, super::super::sides::AUDIENCE);
        assert!(cfg.sides.active_group && cfg.share_group);
        let mut cfg = Settings {
            ping_audience: 1,
            sides: off,
            ..Settings::default()
        };
        cfg.migrate_audience();
        assert_eq!(cfg.ping_audience, super::super::sides::AUDIENCE);
        assert!(!cfg.sides.active_group && !cfg.share_group);
        cfg.sides.active_group = true;
        cfg.migrate_audience();
        assert!(cfg.share_group);
    }

    #[test]
    fn combat_tactical_cooldown_is_shared_and_invalid_positions_do_not_consume_it() {
        let mut cfg = Settings {
            pings_enabled: true,
            offscreen_pings: true,
            ..Default::default()
        };
        let now = Instant::now();
        assert!(!cfg.ping_at([f64::NAN, 0.0, 0.0], 0, now));
        assert!(cfg.ping_at([1.0, 2.0, 3.0], 0, now));
        for kind in 0..4 {
            assert!(!cfg.ping_at([1.0, 2.0, 3.0], kind, now + std::time::Duration::from_millis(2999)));
        }
        assert!(cfg.ping_at([1.0, 2.0, 3.0], 3, now + std::time::Duration::from_secs(3)));
        assert_eq!(cfg.session.pings.len(), 2);
    }
    #[test]
    fn combat_tactical_peer_cooldowns_do_not_block_other_peers_or_markers() {
        let mut cfg = Settings {
            pings_enabled: true,
            enabled: true,
            ..Default::default()
        };
        let now = Instant::now();
        let make = || Marker {
            id: Uuid::new_v4(),
            name: "objective".into(),
            position: [100.0, 200.0, 30.0],
            radius: 0.0,
            color: [255; 4],
            selected: false,
            shape: Shape::Point,
            end: None,
            ..Marker::default()
        };
        assert!(cfg.accept_place(Uuid::from_u128(1), make(), 0, now));
        assert!(
            !cfg.accept_place(Uuid::from_u128(1), make(), 1, now),
            "one ping per peer every three seconds"
        );
        assert!(cfg.accept_place(Uuid::from_u128(2), make(), 1, now), "another peer is not held");
        assert!(!cfg.accept_place(Uuid::from_u128(3), make(), 4, now), "a kind is one of four");
        assert_eq!(
            (cfg.session.pings.len(), cfg.markers.len()),
            (2, 0),
            "a peer cannot add markers to the set"
        );
    }
    #[test]
    fn combat_tactical_old_circles_and_new_shapes_round_trip_without_session_state() {
        let old = serde_json::json!({"id":Uuid::from_u128(1),"name":"old zone","position":[100.0,200.0,30.0],"radius":5.0,"color":[255,0,0,255],"selected":true});
        let marker: Marker = serde_json::from_value(old).expect("old marker");
        assert_eq!(marker.shape(), Shape::Circle);
        let mut cfg = Settings {
            pings_enabled: true,
            ..Default::default()
        };
        cfg.markers.push(marker);
        for shape in [Shape::Square, Shape::Line] {
            let m = Marker::drawn(shape, [100.0, 200.0, 30.0], [110.0, 204.0, 30.0], [255; 4]).expect("geometry");
            assert!(m.valid());
            let bytes = serde_json::to_vec(&m).expect("wire");
            assert!(bytes.len() <= 480);
            cfg.markers.push(m);
        }
        cfg.ping([1.0, 2.0, 3.0], 0);
        cfg.session.draw = Some(Shape::Line);
        let reloaded: Settings = serde_json::from_str(&serde_json::to_string(&cfg).expect("settings")).expect("reload");
        assert_eq!(reloaded.markers, cfg.markers);
        assert!(reloaded.session.pings.is_empty() && reloaded.session.draw.is_none() && reloaded.session.last_ping.is_none());
        assert!(Marker::drawn(Shape::Square, [0.0; 3], [0.0; 3], [255; 4]).is_none());
    }

    #[test]
    fn wheel_cancels_at_its_origin_and_selects_the_four_directions() {
        assert_eq!(wheel_choice(egui::Vec2::ZERO), None);
        assert_eq!(wheel_choice(egui::vec2(23.0, 0.0)), None);
        // This exact near-diagonal can round rem_euclid to TAU, formerly
        // producing sector 4 and indexing past the four configured colours.
        assert!(wheel_choice(egui::vec2(100.0, -100.00001)).is_some_and(|kind| kind < 4));
        for step in 0..3600 {
            let angle = step as f32 * std::f32::consts::TAU / 3600.0;
            assert!(wheel_choice(egui::vec2(angle.cos(), angle.sin()) * 100.0).is_some_and(|kind| kind < 4));
        }
        for (direction, kind) in [((100.0, 0.0), 0), ((0.0, 100.0), 1), ((-100.0, 0.0), 2), ((0.0, -100.0), 3)] {
            assert_eq!(wheel_choice(egui::vec2(direction.0, direction.1)), Some(kind));
        }
        let ctx = egui::Context::default();
        let origin = egui::pos2(120.0, 260.0);
        crate::ui::login::test_output(ctx.run_ui(
            egui::RawInput {
                events: vec![egui::Event::PointerMoved(origin)],
                ..Default::default()
            },
            |ui| assert_eq!(wheel_selection(ui.ctx(), origin), None),
        ));
    }

    /// One frame of the Sets page marker list: whether it reported a change,
    /// and the clickable widgets of the first marker's row, left to right
    /// (eye, send, colour, name, remove).
    fn marker_list_frame(
        frames: &mut crate::ui::widgets::elide_tests::Frames,
        p: &Palette,
        context: &Context,
        cfg: &mut Settings,
        events: Vec<egui::Event>,
    ) -> (bool, Vec<crate::ui::widgets::elide_tests::Text>, Vec<egui::Rect>) {
        let mut changed = false;
        let texts = frames.run(events, |ui| changed |= marker_list(ui, p, context, cfg));
        let widgets: Vec<_> = frames
            .ctx
            .viewport(|v| v.prev_pass.widgets.layers().flat_map(|(_, w)| w.to_vec()).collect());
        // the rows sit under "Add marker here"; the test keeps one marker
        let below = texts
            .iter()
            .find(|t| t.source == tr!("tactical-add"))
            .map_or(f32::INFINITY, |t| t.rect.bottom() + 8.0);
        let mut row: Vec<egui::Rect> = widgets
            .iter()
            .filter(|w| w.sense.senses_click() || w.sense.is_focusable())
            .filter(|w| w.rect.height() < 40.0 && w.rect.center().y > below)
            .map(|w| w.rect)
            .collect();
        row.sort_by(|a, b| a.left().total_cmp(&b.left()));
        row.dedup();
        (changed, texts, row)
    }

    #[test]
    fn the_marker_list_reports_each_edit_and_nothing_on_an_idle_frame() {
        use crate::ui::widgets::elide_tests::Frames;
        let mut frames = Frames::new();
        let theme = crate::theme::Theme::default();
        theme.apply(&frames.ctx, 1.0);
        let p = theme.palette();
        let context = Context {
            position: Some([128.0, 128.0, 22.0]),
            ..Context::default()
        };
        let mut cfg = Settings::default();
        let idle = |frames: &mut Frames, cfg: &mut Settings| {
            for _ in 0..3 {
                let before = cfg.markers.clone();
                let (changed, ..) = marker_list_frame(frames, &p, &context, cfg, Vec::new());
                assert!(!changed, "an idle frame reported a change");
                assert_eq!(cfg.markers, before);
            }
        };
        let click = |frames: &mut Frames, cfg: &mut Settings, at: egui::Pos2| {
            let mut changed = false;
            for pressed in [true, false] {
                let events = vec![
                    egui::Event::PointerMoved(at),
                    egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ];
                changed |= marker_list_frame(frames, &p, &context, cfg, events).0;
            }
            changed
        };
        idle(&mut frames, &mut cfg);

        // "Add marker here"
        let (_, texts, _) = marker_list_frame(&mut frames, &p, &context, &mut cfg, Vec::new());
        let add = texts
            .iter()
            .find(|t| t.source == tr!("tactical-add"))
            .expect("add button")
            .rect
            .center();
        assert!(click(&mut frames, &mut cfg, add), "adding a marker is a change");
        assert_eq!(cfg.markers.len(), 1);
        idle(&mut frames, &mut cfg);

        // the eye, then the send icon
        let (_, _, row) = marker_list_frame(&mut frames, &p, &context, &mut cfg, Vec::new());
        assert_eq!(row.len(), 5, "eye, send, colour, name, remove: {row:?}");
        assert!(!cfg.markers[0].style.hidden);
        assert!(click(&mut frames, &mut cfg, row[0].center()), "hiding is a change");
        assert!(cfg.markers[0].style.hidden);
        idle(&mut frames, &mut cfg);
        assert!(click(&mut frames, &mut cfg, row[0].center()), "showing again is a change");
        assert!(!cfg.markers[0].style.hidden);
        idle(&mut frames, &mut cfg);
        let selected = cfg.markers[0].selected;
        assert!(click(&mut frames, &mut cfg, row[1].center()), "the send icon is a change");
        assert_ne!(cfg.markers[0].selected, selected);
        idle(&mut frames, &mut cfg);

        // the name
        click(&mut frames, &mut cfg, row[3].center());
        let before = cfg.markers[0].name.clone();
        let (changed, ..) = marker_list_frame(&mut frames, &p, &context, &mut cfg, vec![egui::Event::Text("A".into())]);
        assert!(changed, "typing a name is a change");
        assert_eq!(cfg.markers[0].name, format!("{before}A"));
        frames.ctx.memory_mut(|m| m.request_focus(egui::Id::NULL));
        idle(&mut frames, &mut cfg);

        // the colour: opening the picker changes nothing, a click in its
        // field does, and a click away closes it
        cfg.markers[0].color = [255, 0, 0, 255];
        assert!(!click(&mut frames, &mut cfg, row[2].center()), "opening the picker is not a change");
        idle(&mut frames, &mut cfg);
        // the picker's colour field is its only 140 x 140 widget
        let field = |frames: &Frames| {
            frames.ctx.viewport(|v| {
                v.prev_pass
                    .widgets
                    .layers()
                    .flat_map(|(_, w)| w.iter().map(|w| w.rect).collect::<Vec<_>>())
                    .find(|r| (r.width() - 140.0).abs() < 1.0 && (r.height() - 140.0).abs() < 1.0)
            })
        };
        let field_rect = field(&frames).expect("the colour field of the open picker");
        assert!(click(&mut frames, &mut cfg, field_rect.center()), "picking a colour is a change");
        assert_ne!(cfg.markers[0].color, [255, 0, 0, 255]);
        let picked = cfg.markers[0].color;
        assert!(
            !click(&mut frames, &mut cfg, egui::pos2(1270.0, 890.0)),
            "closing the picker is not a change"
        );
        assert_eq!(cfg.markers[0].color, picked);
        idle(&mut frames, &mut cfg);
        assert!(field(&frames).is_none(), "the click away closed the picker");

        // remove
        assert!(click(&mut frames, &mut cfg, row[4].center()), "removing a marker is a change");
        assert!(cfg.markers.is_empty());
        idle(&mut frames, &mut cfg);

        // a full set adds nothing, and says so
        cfg.markers = (0..256)
            .map(|i| Marker {
                id: Uuid::from_u128(i + 1),
                position: [i as f64, 0.0, 0.0],
                ..Marker::default()
            })
            .collect();
        let (_, texts, _) = marker_list_frame(&mut frames, &p, &context, &mut cfg, Vec::new());
        let add = texts
            .iter()
            .find(|t| t.source == tr!("tactical-add"))
            .expect("add button")
            .rect
            .center();
        assert!(!click(&mut frames, &mut cfg, add), "a full set did not change");
        assert_eq!(cfg.markers.len(), 256);
    }

    #[test]
    fn an_old_marker_loads_with_the_default_style_and_a_default_style_is_not_written() {
        let old = r#"{"id":"2b0f2a4e-0000-4000-8000-000000000001","name":"A","position":[1.0,2.0,3.0],"radius":5.0,"color":[1,2,3,255],"selected":false}"#;
        let m: Marker = serde_json::from_str(old).expect("old marker");
        assert_eq!(m.style, Style::default());
        assert!(m.valid());
        let written = serde_json::to_string(&m).expect("encode");
        assert!(!written.contains("style"), "{written}");
        let mut styled = m.clone();
        styled.style.dash = Dash::Dashed;
        styled.style.layer = 2;
        let back: Marker = serde_json::from_str(&serde_json::to_string(&styled).expect("encode")).expect("decode");
        assert_eq!(back, styled);
    }

    #[test]
    fn the_new_shapes_are_valid_only_with_what_they_need_and_in_bounds() {
        let at = [10.0, 10.0, 0.0];
        let base = |shape: Shape| Marker {
            id: Uuid::new_v4(),
            name: "m".into(),
            position: at,
            shape,
            ..Marker::default()
        };
        let mut polygon = base(Shape::Polygon);
        assert!(!polygon.valid(), "a polygon needs corners");
        polygon.path = vec![at, [20.0, 10.0, 0.0], [20.0, 20.0, 0.0]];
        assert!(polygon.valid());
        polygon.path = vec![at; 65];
        assert!(!polygon.valid(), "at most 64 corners");
        let mut route = base(Shape::Route);
        route.path = vec![at, [30.0, 30.0, 0.0]];
        assert!(route.valid());
        route.path = vec![at, [2000.0, 30.0, 0.0]];
        assert!(!route.valid(), "a route stays within 1024 m");
        let mut arrow = base(Shape::Arrow);
        assert!(!arrow.valid());
        arrow.end = Some([40.0, 40.0, 0.0]);
        assert!(arrow.valid());
        let mut text = base(Shape::Text);
        text.name.clear();
        assert!(text.valid(), "a text may still be empty: it waits for its words");
        let mut pin = base(Shape::Pin);
        pin.style.badge = "ABCD".into();
        assert!(!pin.valid(), "a badge has at most three characters");
        pin.style.badge = "A1".into();
        pin.style.icon = "flag-filled".into();
        assert!(pin.valid());
        pin.style.icon = "../../x".into();
        assert!(!pin.valid(), "an icon is a plain name");
        pin.style.icon.clear();
        pin.style.width = 40.0;
        assert!(!pin.valid(), "a width is bounded");
    }

    #[test]
    fn the_markers_of_a_set_keep_their_layers_with_the_set() {
        let mut cfg = Settings::default();
        let key = super::super::sets::RegionKey {
            grid: "g".into(),
            region: 7,
        };
        cfg.enter_region(key.clone(), "R");
        cfg.layers.push(Layer {
            name: "Mine".into(),
            visible: false,
            locked: true,
        });
        cfg.add_marker([5.0, 5.0, 5.0]);
        cfg.markers[0].style.layer = 3;
        cfg.save_set();
        let other = super::super::sets::RegionKey {
            grid: "g".into(),
            region: 8,
        };
        cfg.enter_region(other, "S");
        assert_eq!(cfg.layers, Layer::defaults(), "another region starts on the default layers");
        cfg.enter_region(key, "R");
        assert_eq!(cfg.layers.len(), 4);
        assert!(!cfg.layers[3].visible && cfg.layers[3].locked);
        assert_eq!(cfg.markers[0].style.layer, 3);
        assert!(!cfg.layer_visible(&cfg.markers[0]) && cfg.layer_locked(&cfg.markers[0]));
    }

    #[test]
    fn the_first_marker_of_a_fresh_region_creates_its_default_set() {
        let mut cfg = Settings::default();
        let key = super::super::sets::RegionKey {
            grid: "g".into(),
            region: 9,
        };
        cfg.enter_region(key.clone(), "Fresh");
        cfg.save_set();
        assert!(cfg.library.regions.is_empty(), "entering a region adds nothing");
        assert_eq!(cfg.active_set_name(), "");
        cfg.place_marker(Shape::Pin, [1.0, 2.0, 3.0]);
        cfg.save_set();
        let region = cfg
            .library
            .regions
            .iter()
            .find(|r| r.key == key)
            .expect("the region now has an entry");
        assert_eq!(region.name, "Fresh");
        assert_eq!(region.sets.len(), 1);
        let set = region.selected().expect("the default set is active");
        assert_eq!(set.name, tr!("tactical-set-default"));
        assert_eq!(set.markers, cfg.markers);
        assert_eq!(cfg.active_set_name(), tr!("tactical-set-default"));
        // leaving and coming back finds the marker in the set
        cfg.enter_region(
            super::super::sets::RegionKey {
                grid: "g".into(),
                region: 10,
            },
            "Next",
        );
        assert!(cfg.markers.is_empty());
        cfg.enter_region(key, "Fresh");
        assert_eq!(cfg.markers.len(), 1);
        assert_eq!(cfg.library.regions.len(), 1, "the region passed through has no entry");
        // layers changed before any marker count as a use too
        let mut layered = Settings::default();
        layered.enter_region(
            super::super::sets::RegionKey {
                grid: "g".into(),
                region: 11,
            },
            "Layered",
        );
        layered.layers[0].locked = true;
        layered.save_set();
        assert_eq!(layered.library.regions.len(), 1);
        assert!(layered.library.regions[0].selected().expect("set").layers[0].locked);
    }

    #[test]
    fn the_history_follows_the_set_and_is_not_part_of_the_settings() {
        let mut cfg = Settings::default();
        let key = super::super::sets::RegionKey {
            grid: "g".into(),
            region: 1,
        };
        cfg.enter_region(key, "R");
        cfg.sync_history();
        cfg.push_undo(cfg.snapshot());
        assert_eq!(cfg.session.history.undo.len(), 1);
        assert_eq!(cfg.clone(), cfg, "a copy compares equal whatever the session");
        assert!(cfg.clone().session.history.undo.is_empty(), "a copy starts with an empty session");
        cfg.library
            .region_mut(&cfg.current_region.clone().expect("region"), "")
            .add("other".into(), &[]);
        cfg.sync_history();
        assert!(cfg.session.history.undo.is_empty(), "another active set starts a new history");
    }

    #[test]
    fn markers_come_without_a_name_and_the_marker_flags_hide_and_fix_them() {
        let mut cfg = Settings::default();
        cfg.add_marker([1.0, 2.0, 3.0]);
        assert!(cfg.markers[0].name.is_empty(), "no default name");
        let drawn = Marker::drawn(Shape::Line, [0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [1, 2, 3, 255]).expect("line");
        assert!(drawn.name.is_empty());
        let mut hidden = cfg.markers[0].clone();
        hidden.id = Uuid::new_v4();
        hidden.style.hidden = true;
        let mut fixed = cfg.markers[0].clone();
        fixed.id = Uuid::new_v4();
        fixed.style.locked = true;
        cfg.markers.extend([hidden.clone(), fixed.clone()]);
        assert!(cfg.shown(&cfg.markers[0]) && !cfg.shown(&hidden) && cfg.shown(&fixed));
        assert!(!cfg.frozen(&cfg.markers[0]) && cfg.frozen(&fixed));
        assert_eq!(cfg.draw_order().len(), 2, "a hidden marker is not drawn");
        let mut offset = fixed.clone();
        offset.style.label_dx = 900.0;
        assert!(!offset.valid(), "a name stays within 512 m of its marker");
    }

    #[test]
    fn the_draw_order_runs_layer_by_layer_and_keeps_the_sets_order_inside_one() {
        let mut cfg = Settings::default();
        let make = |name: &str, layer: u8| Marker {
            id: Uuid::new_v4(),
            name: name.into(),
            style: Style { layer, ..Style::default() },
            ..Marker::default()
        };
        cfg.markers = vec![
            make("top-a", 2),
            make("bottom-a", 0),
            make("top-b", 2),
            make("bottom-b", 0),
            make("mid", 1),
        ];
        let order: Vec<&str> = cfg.draw_order().iter().map(|m| m.name.as_str()).collect();
        assert_eq!(order, vec!["bottom-a", "bottom-b", "mid", "top-a", "top-b"]);
    }

    #[test]
    fn quick_placement_adds_a_nameless_pin_with_the_next_letter_as_one_undo_step() {
        let mut cfg = Settings::default();
        cfg.place_marker(Shape::Pin, [10.0, 20.0, 30.0]);
        cfg.place_marker(Shape::Pin, [11.0, 21.0, 30.0]);
        cfg.place_marker(Shape::Point, [12.0, 22.0, 30.0]);
        let badges: Vec<&str> = cfg.markers.iter().map(|m| m.style.badge.as_str()).collect();
        assert_eq!(badges, vec!["A", "B", ""]);
        assert!(cfg.markers.iter().all(|m| m.name.is_empty()));
        assert_eq!(cfg.markers.iter().filter(|m| m.selected).count(), 1, "the new one is the selection");
        assert_eq!(cfg.session.history.undo.len(), 3);
        assert!(cfg.undo());
        assert_eq!(cfg.markers.len(), 2);
        assert!(cfg.redo());
        assert_eq!(cfg.markers.len(), 3);
    }

    #[test]
    fn the_tools_going_off_keep_the_guards_a_region_change_keeps_the_history_and_logout_ends_it_all() {
        let mut cfg = Settings {
            pings_enabled: true,
            share: true,
            ping_audience: super::super::sides::AUDIENCE,
            ..Settings::default()
        };
        let now = Instant::now();
        let peer = Uuid::from_u128(1);
        let key = super::super::sets::RegionKey {
            grid: "g".into(),
            region: 1,
        };
        cfg.enter_region(key, "R");
        let fill = |cfg: &mut Settings, now: Instant| {
            assert!(cfg.ping_at([1.0; 3], 0, now));
            let theirs = Marker {
                id: Uuid::new_v4(),
                position: [2.0; 3],
                ..Marker::default()
            };
            assert!(cfg.accept_place(peer, theirs, 0, now));
            cfg.session.cancelled_pings.insert((peer, Uuid::new_v4()), now);
            cfg.session.set_outgoing.push_back("part".into());
            cfg.session.editing = true;
            cfg.session.capture_key = true;
        };
        fill(&mut cfg, now);
        cfg.place_marker(Shape::Pin, [3.0; 3]);
        let before = cfg.snapshot();
        cfg.session.edit_drag = Some(EditGesture::Move {
            start: [0.0; 2],
            originals: cfg.markers.clone(),
            before: before.clone(),
        });
        cfg.markers[0].position = [9.0; 3];
        // the tools go off: the pings, the queues and the gestures end, the
        // cooldown, the replay guards and the history stay
        cfg.stop_tools();
        assert!(cfg.session.pings.is_empty() && cfg.session.outgoing.is_empty() && cfg.session.set_outgoing.is_empty());
        assert!(!cfg.session.editing && !cfg.session.capture_key && cfg.session.edit_drag.is_none());
        assert_eq!(cfg.markers, before.markers, "a drag under way is put back");
        assert_eq!(cfg.session.last_ping, Some(now), "the placement cooldown stays");
        assert!(cfg.session.sender_pings.contains_key(&peer), "a peer's cooldown stays");
        assert!(
            !cfg.session.seen_messages.is_empty() && !cfg.session.cancelled_pings.is_empty(),
            "the replay guards stay"
        );
        assert_eq!(cfg.session.history.undo.len(), 1, "the history waits for its set");
        // another region: the cancels of the region left go, the cooldowns and the history stay
        let later = now + std::time::Duration::from_secs(4);
        fill(&mut cfg, later);
        cfg.enter_region(
            super::super::sets::RegionKey {
                grid: "g".into(),
                region: 2,
            },
            "S",
        );
        assert!(cfg.session.pings.is_empty() && cfg.session.set_outgoing.is_empty() && !cfg.session.editing);
        assert!(cfg.session.cancelled_pings.is_empty() && cfg.session.last_tap.is_none());
        assert_eq!(cfg.session.last_ping, Some(later));
        assert!(cfg.session.sender_pings.contains_key(&peer) && !cfg.session.seen_messages.is_empty());
        assert_eq!(cfg.session.history.undo.len(), 1);
        // logout: everything, the working copy apart
        cfg.enter_region(
            super::super::sets::RegionKey {
                grid: "g".into(),
                region: 1,
            },
            "R",
        );
        fill(&mut cfg, later + std::time::Duration::from_secs(4));
        cfg.reset_session();
        assert!(cfg.session.last_ping.is_none() && cfg.session.sender_pings.is_empty() && cfg.session.seen_messages.is_empty());
        assert!(cfg.session.history.undo.is_empty() && !cfg.session.editing);
        assert_eq!(cfg.markers.len(), 1, "the working copy is not session state");
    }

    #[test]
    fn the_library_is_marked_unsaved_only_when_a_set_really_changes() {
        let mut cfg = Settings::default();
        let key = super::super::sets::RegionKey {
            grid: "g".into(),
            region: 1,
        };
        cfg.enter_region(key.clone(), "R");
        cfg.save_set();
        assert!(!cfg.session.unsaved, "a region passed through changes nothing");
        cfg.place_marker(Shape::Pin, [1.0, 2.0, 3.0]);
        cfg.save_set();
        assert!(
            std::mem::take(&mut cfg.session.unsaved),
            "the first marker creates the region's set"
        );
        cfg.save_set();
        cfg.save_set();
        assert!(!cfg.session.unsaved, "the save tick at rest marks nothing");
        cfg.markers[0].position = [4.0, 5.0, 6.0];
        cfg.save_set();
        assert!(std::mem::take(&mut cfg.session.unsaved), "a moved marker is stored");
        assert!(cfg.undo());
        cfg.save_set();
        assert!(std::mem::take(&mut cfg.session.unsaved), "an undo is stored");
        assert!(cfg.redo());
        cfg.save_set();
        assert!(std::mem::take(&mut cfg.session.unsaved), "a redo is stored");
        cfg.layers[0].locked = true;
        cfg.save_set();
        assert!(std::mem::take(&mut cfg.session.unsaved), "a layer change is stored");
        cfg.markers[0].name = "Spawn".into();
        cfg.enter_region(
            super::super::sets::RegionKey {
                grid: "g".into(),
                region: 2,
            },
            "S",
        );
        assert!(std::mem::take(&mut cfg.session.unsaved), "leaving a region stores its set");
        cfg.save_set();
        assert!(!cfg.session.unsaved);
        let file = super::super::sets::SetFile::new("Imported".into(), Vec::new(), cfg.markers.clone());
        assert!(cfg.import_set(file));
        assert!(std::mem::take(&mut cfg.session.unsaved), "an import is a new set");
        cfg.session.reset();
        assert!(!cfg.session.unsaved);
        cfg.mark_unsaved();
        cfg.session.reset();
        assert!(cfg.session.unsaved, "what was to be saved before a logout still is");
    }

    #[test]
    fn pings_that_stop_being_shared_become_local_and_a_set_on_its_way_waits_for_the_sharing_to_stop() {
        let mut cfg = Settings {
            pings_enabled: true,
            share: true,
            ping_audience: super::super::sides::AUDIENCE,
            ..Settings::default()
        };
        assert!(cfg.ping_at([1.0; 3], 0, Instant::now()));
        assert_eq!(cfg.session.pings[0].sharing, super::super::pings::ShareState::Queued);
        cfg.session.set_outgoing.push_back("part".into());
        cfg.session.stop_pings();
        assert!(cfg.session.outgoing.is_empty());
        assert_eq!(cfg.session.pings[0].sharing, super::super::pings::ShareState::Local);
        assert_eq!(cfg.session.set_outgoing.len(), 1, "pings off does not stop a set transfer");
        cfg.session.stop_sharing();
        assert!(cfg.session.set_outgoing.is_empty());
    }

    #[test]
    fn a_dragged_gesture_put_back_restores_the_markers_as_they_were() {
        let mut cfg = Settings::default();
        cfg.place_marker(Shape::Pin, [10.0, 20.0, 30.0]);
        let before = cfg.snapshot();
        cfg.session.edit_drag = Some(EditGesture::Move {
            start: [0.0, 0.0],
            originals: cfg.markers.clone(),
            before: before.clone(),
        });
        cfg.markers[0].position = [99.0, 99.0, 30.0];
        cfg.cancel_gesture();
        assert_eq!(cfg.markers, before.markers);
        assert!(cfg.session.edit_drag.is_none());
    }

    #[test]
    fn map_view_presets_are_recognised_and_keep_the_grid() {
        for n in 0..MapView::PRESETS {
            assert_eq!(MapView::preset(n, true).preset_of(), Some(n));
            assert!(MapView::preset(n, true).grid);
        }
        let mut view = MapView::preset(1, false);
        view.dim = 0.5;
        assert_eq!(view.preset_of(), None, "a changed piece is no preset any more");
        let wild = MapView {
            dim: f32::NAN,
            ..MapView::default()
        }
        .sane();
        assert_eq!(wild.dim, 1.0);
        assert_eq!(
            MapView {
                dim: 0.0,
                ..MapView::default()
            }
            .sane()
            .dim,
            0.2
        );
    }

    #[test]
    fn the_map_view_is_kept_with_the_settings_and_old_settings_still_load() {
        let cfg = Settings {
            map_view: MapView::preset(2, true),
            ..Settings::default()
        };
        let text = serde_json::to_string(&cfg).expect("json");
        let back: Settings = serde_json::from_str(&text).expect("settings");
        assert_eq!(back.map_view, cfg.map_view);
        let old: Settings = serde_json::from_str("{}").expect("old settings");
        assert_eq!(old.map_view, MapView::default());
    }
    #[test]
    fn sharing_mode_round_trips_over_every_switch_combination() {
        for bits in 0..8u8 {
            let mut cfg = Settings {
                share: bits & 1 != 0,
                send_enabled: bits & 2 != 0,
                receive_enabled: bits & 4 != 0,
                ..Settings::default()
            };
            let mode = cfg.sharing_mode();
            let expect = match (cfg.share, cfg.send_enabled, cfg.receive_enabled) {
                (true, true, true) => SharingMode::Both,
                (true, true, false) => SharingMode::Send,
                (true, false, true) => SharingMode::Receive,
                _ => SharingMode::Off,
            };
            assert_eq!(mode, expect, "bits {bits:03b}");
            cfg.set_sharing_mode(mode);
            assert_eq!(cfg.sharing_mode(), mode, "bits {bits:03b} survives a write");
        }
    }

    #[test]
    fn off_keeps_the_send_and_receive_choices_for_resume() {
        let mut cfg = Settings::default();
        cfg.set_sharing_mode(SharingMode::Send);
        cfg.set_sharing_mode(SharingMode::Off);
        assert!(!cfg.share && cfg.send_enabled && !cfg.receive_enabled);
        cfg.share = true;
        assert_eq!(cfg.sharing_mode(), SharingMode::Send);
    }

    #[test]
    fn sending_needs_an_audience_and_receiving_does_not() {
        let mut cfg = Settings {
            share: true,
            send_enabled: true,
            receive_enabled: true,
            ping_audience: 0,
            ..Settings::default()
        };
        assert!(!cfg.sending() && cfg.may_send() && cfg.receiving());
        cfg.set_sharing_mode(SharingMode::Send);
        assert_eq!(cfg.ping_audience, super::super::sides::AUDIENCE);
        assert!(cfg.sending() && !cfg.receiving());
    }
}
