//! Vulpex's Combat model. Simulator fields follow wiki.secondlife.com/wiki/Combat_Log.
//! The medal rules are in `awards`.
//! No legacy viewer hit grammar is accepted.
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, time::Instant};
use uuid::Uuid;

pub(crate) mod award_notecard;
pub(crate) mod awards;
pub(crate) mod export;
pub(crate) mod feed;
pub(crate) mod history;
pub(crate) mod hp_bar;
pub(crate) mod journal;
pub(crate) mod kill_confirm;
pub(crate) mod navigation;
pub(crate) mod ping_ui;
pub(crate) mod pings;
pub(crate) mod rez_backlog;
pub(crate) mod scoreboard;
pub(crate) mod scoreboard_export;
pub(crate) mod sets;
pub(crate) mod sides;
pub(crate) mod tactical;
pub(crate) mod tactical_map;
pub(crate) mod transfer;
pub(crate) mod transport;
pub(crate) mod ui;
pub(crate) mod undo;
pub(crate) mod vehicle;
pub(crate) mod wire;

/// A colour of the settings, `[r, g, b, a]` unmultiplied.
pub(crate) fn color(c: [u8; 4]) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

/// `v` within `lo..=hi`, or `default` when a file held NaN or an infinity.
pub(crate) fn bounded(v: f32, lo: f32, hi: f32, default: f32) -> f32 {
    if v.is_finite() { v.clamp(lo, hi) } else { default }
}

/// A colour light enough to take dark text (perceived luma above 0.6).
pub(crate) fn is_light(c: [u8; 4]) -> bool {
    (0.299 * f32::from(c[0]) + 0.587 * f32::from(c[1]) + 0.114 * f32::from(c[2])) / 255.0 > 0.6
}

/// What a field for an asset id holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AssetId {
    /// Nothing: no sound, no image.
    Empty,
    /// An id that can be asked for.
    Id(Uuid),
    /// Words that are no id, or the null id: nothing would play or show.
    Wrong,
}

impl AssetId {
    /// The id, when there is one to ask for.
    pub fn id(self) -> Option<Uuid> {
        match self {
            Self::Id(id) => Some(id),
            Self::Empty | Self::Wrong => None,
        }
    }
}

/// Reads a field for an asset id, the spaces around it left aside.
pub(crate) fn asset_id(value: &str) -> AssetId {
    let value = value.trim();
    if value.is_empty() {
        return AssetId::Empty;
    }
    match Uuid::parse_str(value) {
        Ok(id) if !id.is_nil() => AssetId::Id(id),
        _ => AssetId::Wrong,
    }
}

/// Room, in points, that the kill feed and the HP bar keep from the screen edges when they snap.
pub(crate) const MARGIN: f32 = 12.0;

/// What an overlay's test mode (kill feed, HP bar) asks of the settings.
#[derive(Default)]
pub(crate) struct Edit {
    pub position: Option<[f32; 2]>,
    /// The "done" button of the test mode was pressed.
    pub done: bool,
}

/// The test mode of an overlay: outlines `used`, lets it be dragged by its anchor
/// `position`, and returns where the anchor was dropped as a fraction of `screen`, not snapped.
pub(crate) fn test_drag(
    ui: &mut egui::Ui,
    p: &crate::theme::Palette,
    id: egui::Id,
    used: egui::Rect,
    position: egui::Pos2,
    screen: egui::Rect,
) -> Option<[f32; 2]> {
    let radius = ui.visuals().widgets.inactive.corner_radius;
    ui.painter().rect_stroke(
        used.expand(5.0),
        radius,
        egui::Stroke::new(1.5, p.violet_light),
        egui::StrokeKind::Outside,
    );
    let drag = ui.interact(used, id.with("drag"), egui::Sense::drag());
    if drag.hovered() || drag.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    let pointer = ui.ctx().pointer_interact_pos();
    let grab_id = id.with("grab");
    if drag.drag_started()
        && let Some(pointer) = pointer
    {
        ui.data_mut(|d| d.insert_temp(grab_id, pointer - position));
    }
    if drag.dragged()
        && let Some(pointer) = pointer
    {
        let grab: egui::Vec2 = ui.data(|d| d.get_temp(grab_id)).unwrap_or_default();
        let anchor = pointer - grab;
        return Some([
            ((anchor.x - screen.left()) / screen.width().max(1.0)).clamp(0.0, 1.0),
            ((anchor.y - screen.top()) / screen.height().max(1.0)).clamp(0.0, 1.0),
        ]);
    }
    None
}

/// The "done" button of an overlay's test mode; true when pressed.
pub(crate) fn test_done(ui: &mut egui::Ui, p: &crate::theme::Palette) -> bool {
    crate::ui::widgets::action_button(
        ui,
        p,
        "check",
        aurora_i18n::tr!("combat-feed-test-done"),
        crate::ui::widgets::ActionKind::Primary,
        egui::vec2(0.0, 28.0),
    )
    .clicked()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    pub enabled: bool,
    /// The setup guide opened by itself once; the Overview opens it again.
    pub guide_seen: bool,
    pub journal: bool,
    #[serde(alias = "hitmarker")]
    pub killmarker: bool,
    /// Warn under the crosshair while the region reports an asset-rez backlog.
    pub rez_backlog: bool,
    /// Name your avatar kills under the crosshair: `You FRAGGED Someone`.
    pub kill_confirm: bool,
    pub kill_sound: bool,
    pub kill_asset: String,
    pub kill_volume: f32,
    pub marker_size: f32,
    pub marker_color: [u8; 4],
    pub marker_opacity: f32,
    pub marker_seconds: f32,
    /// The health bar: the vehicle's armour while seated in one, else our
    /// Combat 2.0 health (`hp_bar`).
    pub hp_bar: hp_bar::Style,
    /// Mouselook turn follows the zoom: 0 (off) to 1 (same on-screen speed as unzoomed).
    pub zoom_sensitivity: f32,
    /// The Alt-camera drags (orbit, zoom, pan) in third person and the
    /// object view: a speed multiplier of the Second Life viewer's rate,
    /// separate from Mouse › Sensitivity, which stays for aiming.
    pub alt_cam_sensitivity: f32,
    /// Holding Shift inverts walk and run while Combat mode is on.
    pub shift_walk: bool,
    /// Name tags stay over the avatars in Combat mouselook (for those who
    /// read them from afar with difficulty).
    pub mouselook_tags: bool,
    /// Name tags of friendly and hostile residents take their side's colour.
    pub side_tags: bool,
    pub feed: bool,
    pub feed_position: [f32; 2],
    pub feed_size: f32,
    pub feed_opacity: f32,
    pub feed_seconds: f32,
    pub feed_entries: usize,
    /// `feed::STYLE_COMPACT` (one line a kill) or `feed::STYLE_CARDS`.
    pub feed_style: u8,
    /// Whose kills are listed: `feed::FILTER_ALL`, `FILTER_MINE` or `FILTER_FRIENDLY`.
    pub feed_filter: u8,
    /// Leave out the deaths of objects and creatures.
    pub feed_avatars_only: bool,
    /// Your own kills and deaths are listed whatever the filter says.
    pub feed_always_mine: bool,
    /// Name the damage type of a kill instead of its number.
    pub feed_damage: bool,
    /// Moving the feed pulls it to the edges.
    pub feed_snap: bool,
    /// The feed shows made-up kills and can be dragged; never saved.
    #[serde(skip)]
    pub feed_test: bool,
    pub voices: bool,
    pub medals: bool,
    pub voice_volume: f32,
    /// One explicit sound UUID per medal, in the order of `Award::ALL`.
    pub announcement_assets: Vec<String>,
    /// One explicit medal-image UUID per medal, in the same order as
    /// `announcement_assets`.  Empty entries are valid.
    pub medal_textures: Vec<String>,
    /// The name the person gave each medal; empty keeps the default name.
    pub medal_names: Vec<String>,
    /// Each medal's own switch, and the switch of each family.
    pub medal_enabled: Vec<bool>,
    pub family_on: [bool; 3],
    /// How loud each family sounds, against `voice_volume`.
    pub family_volume: [f32; 3],
    /// The other medals a kill earned, under the banner.
    pub chips: bool,
    /// Medals earned by anyone on the region, in the killfeed and the journal.
    pub feed_medals: bool,
    pub banner_scale: f32,
    pub banner_seconds: f32,
    pub banner_top: f32,
    /// The banner fades without sliding or growing.
    pub banner_calm: bool,
    /// Which layout the medal lists are in: 1 had thirteen medals, 2 has
    /// the eleven of today. A settings file without it is of the first.
    #[serde(default = "old_reward_layout")]
    pub reward_version: u8,
    /// The session scoreboard (the key held down shows the table).
    pub scoreboard: bool,
    /// The key or mouse button that shows the scoreboard while held down,
    /// stored like `maps.tactical.key` (`tactical::MOUSE_KEY_PREFIX`).
    pub scoreboard_bind: String,
    /// The person's own names for the scoreboard's two sides, on this PC
    /// only; empty for the usual ones.
    pub scoreboard_friendly: String,
    pub scoreboard_hostile: String,
    /// The scoreboard's bind button waits for a key; never saved.
    #[serde(skip)]
    pub capture_scoreboard: bool,
}
/// The medals of the settings files that predate `reward_version`.
const OLD_MEDALS: usize = 13;
const REWARD_VERSION: u8 = 2;
fn old_reward_layout() -> u8 {
    1
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            guide_seen: false,
            journal: false,
            killmarker: false,
            rez_backlog: true,
            kill_confirm: true,
            kill_sound: false,
            kill_asset: String::new(),
            kill_volume: 0.7,
            marker_size: 20.0,
            marker_color: [255, 255, 255, 230],
            marker_opacity: 1.0,
            marker_seconds: 0.25,
            hp_bar: hp_bar::Style::default(),
            zoom_sensitivity: 0.0,
            alt_cam_sensitivity: 1.0,
            shift_walk: false,
            mouselook_tags: false,
            side_tags: false,
            feed: false,
            feed_position: [0.98, 0.35],
            feed_size: 14.0,
            feed_opacity: 0.9,
            feed_seconds: 6.0,
            feed_entries: 5,
            feed_style: feed::STYLE_COMPACT,
            feed_filter: feed::FILTER_ALL,
            feed_avatars_only: false,
            feed_always_mine: true,
            feed_damage: true,
            feed_snap: true,
            feed_test: false,
            voices: false,
            medals: false,
            voice_volume: 0.7,
            announcement_assets: vec![String::new(); awards::Award::ALL.len()],
            // No image until the person gives one: a medal shows its icon. The
            // order is Award::ALL, so every sound row has a matching image row.
            medal_textures: vec![String::new(); awards::Award::ALL.len()],
            medal_names: vec![String::new(); awards::Award::ALL.len()],
            medal_enabled: vec![true; awards::Award::ALL.len()],
            family_on: [true; 3],
            family_volume: [1.0; 3],
            chips: true,
            feed_medals: true,
            banner_scale: 1.0,
            banner_seconds: 2.55,
            banner_top: 62.0,
            banner_calm: false,
            reward_version: REWARD_VERSION,
            scoreboard: true,
            scoreboard_bind: "Tab".to_owned(),
            scoreboard_friendly: String::new(),
            scoreboard_hostile: String::new(),
            capture_scoreboard: false,
        }
    }
}
impl Settings {
    pub fn active(&self) -> bool {
        self.enabled
            && (self.journal
                || self.killmarker
                || self.kill_sound
                || self.feed
                || self.voices
                || self.medals
                || self.kill_confirm
                || self.scoreboard)
    }
    /// The names of the scoreboard's sides, friendly then hostile.
    pub(crate) fn scoreboard_names(&self) -> [String; 2] {
        let [friendly, hostile] = Self::scoreboard_usual_names();
        [
            scoreboard::team_name(&self.scoreboard_friendly, friendly),
            scoreboard::team_name(&self.scoreboard_hostile, hostile),
        ]
    }
    pub(crate) fn scoreboard_usual_names() -> [&'static str; 2] {
        [
            aurora_i18n::tr!("combat-scoreboard-friendly"),
            aurora_i18n::tr!("combat-scoreboard-hostile"),
        ]
    }
    /// The scoreboard's input: a key, or a mouse button with the same
    /// `Mouse:` prefix the ping's key uses.
    pub fn scoreboard_input(&self) -> crate::keybinds::Input {
        tactical::bound_input(&self.scoreboard_bind)
    }
    /// A medal is announced, shown and listed: its family and its own switch are on.
    pub fn medal_on(&self, award: awards::Award) -> bool {
        self.family_on[award.family().index()] && self.medal_enabled.get(award.slot()).copied().unwrap_or(true)
    }
    /// The name the person gave the medal, else its default one.
    pub fn medal_name(&self, award: awards::Award) -> &str {
        self.medal_names
            .get(award.slot())
            .map(|name| name.trim())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| award.label())
    }
    /// The volume of an award's announcement: the voice's, times its family's.
    pub fn voice_gain(&self, award: awards::Award) -> f32 {
        self.voice_volume * self.family_volume[award.family().index()]
    }
    /// Brings the medal lists of an older settings file to today's medals
    /// and every value within its bounds.
    pub fn migrate_rewards(&mut self) {
        let count = awards::Award::ALL.len();
        if self.reward_version < REWARD_VERSION {
            // lists that predate the paired rows
            if self.announcement_assets.len() == 10 {
                let old = std::mem::take(&mut self.announcement_assets);
                let mut migrated = vec![String::new(); OLD_MEDALS];
                for (old_slot, new_slot) in (1..=10).enumerate() {
                    migrated[new_slot] = old[old_slot].clone();
                }
                self.announcement_assets = migrated;
            }
            if self.medal_textures.len() == 9 {
                let old = std::mem::take(&mut self.medal_textures);
                let mut migrated = vec![String::new(); OLD_MEDALS];
                for (old_slot, new_slot) in [0, 1, 2, 4, 6, 9, 10, 12, 11].into_iter().enumerate() {
                    migrated[new_slot] = old[old_slot].clone();
                }
                self.medal_textures = migrated;
            }
            self.announcement_assets.resize(OLD_MEDALS, String::new());
            self.medal_textures.resize(OLD_MEDALS, String::new());
            // thirteen medals to eleven: what was Double, Triple, Multi, Ultra,
            // 10, 20, 30 kills, Revenge and Dominating keeps its sound and image
            let keep: [(usize, usize); 9] = [(1, 0), (2, 1), (3, 2), (4, 3), (6, 4), (8, 5), (9, 6), (10, 8), (11, 9)];
            let mut sounds = vec![String::new(); count];
            let mut images = vec![String::new(); count];
            for (old, new) in keep {
                sounds[new] = std::mem::take(&mut self.announcement_assets[old]);
                images[new] = std::mem::take(&mut self.medal_textures[old]);
            }
            self.announcement_assets = sounds;
            self.medal_textures = images;
            self.reward_version = REWARD_VERSION;
        }
        self.announcement_assets.resize(count, String::new());
        self.medal_textures.resize(count, String::new());
        self.medal_names.resize(count, String::new());
        self.medal_enabled.resize(count, true);
        for name in &mut self.medal_names {
            *name = name
                .chars()
                .filter(|c| !c.is_control())
                .take(award_notecard::NAME_LEN)
                .collect::<String>()
                .trim()
                .to_owned();
        }
        for volume in &mut self.family_volume {
            *volume = bounded(*volume, 0.0, 1.0, 1.0);
        }
        self.banner_scale = bounded(self.banner_scale, 0.5, 2.0, 1.0);
        self.banner_seconds = bounded(self.banner_seconds, 1.0, 8.0, 2.55);
        self.banner_top = bounded(self.banner_top, 0.0, 400.0, 62.0);
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Kind {
    Death,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Event {
    pub actor: Uuid,
    pub target: Uuid,
    pub kind: Kind,
    pub damage: Option<f32>,
    pub damage_type: Option<i32>,
    pub weapon: Option<String>,
    pub source: Option<Uuid>,
    pub rezzer: Option<Uuid>,
    pub target_is_avatar: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Kill,
    Death,
    Suicide,
    Environment,
    Observed,
}
/// A death no one caused: `target` killed itself, or nobody is named (the
/// environment). None when someone else killed it.
pub(crate) fn cause(actor: Uuid, target: Uuid) -> Option<Outcome> {
    if actor == target {
        Some(Outcome::Suicide)
    } else if actor.is_nil() {
        Some(Outcome::Environment)
    } else {
        None
    }
}
impl Event {
    pub fn outcome(&self, agent: Uuid) -> Outcome {
        if self.target == agent {
            cause(self.actor, self.target).unwrap_or(Outcome::Death)
        } else if self.actor == agent {
            Outcome::Kill
        } else {
            Outcome::Observed
        }
    }
    /// The resident whose death this is: a creature's is nobody's.
    pub fn victim(&self) -> Option<Uuid> {
        (self.kind == Kind::Death && self.target_is_avatar != Some(false) && !self.target.is_nil()).then_some(self.target)
    }
    /// Who earns a kill for it: somebody else than the resident who died.
    pub fn killer(&self) -> Option<Uuid> {
        let victim = self.victim()?;
        (self.actor != victim && !self.actor.is_nil()).then_some(self.actor)
    }
    pub fn own_kill(&self, agent: Uuid) -> bool {
        self.kind == Kind::Death && self.outcome(agent) == Outcome::Kill
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct RecordedEvent {
    #[serde(skip, default = "Instant::now")]
    pub at: Instant,
    pub timestamp: String,
    pub event: Event,
    /// The medals this death earned its killer, the biggest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub awards: Vec<awards::Award>,
}
/// A medal on the banner, with the others the same kill earned.
pub(crate) struct Shown {
    pub award: awards::Award,
    pub chips: Vec<awards::Award>,
    pub at: Instant,
}
/// What the banner draws this frame.
pub(crate) struct MedalView {
    pub award: awards::Award,
    pub chips: Vec<awards::Award>,
    pub alpha: f32,
    pub reveal: f32,
}
#[derive(Default)]
pub(crate) struct State {
    /// Residents whose profile picture the kill feed wants (drained by the viewer).
    pub wanted_pics: std::collections::HashSet<Uuid>,
    pub history: Vec<RecordedEvent>,
    pub feed: VecDeque<RecordedEvent>,
    pub last_kill: Option<Instant>,
    pub awards: awards::Tracker,
    /// The streaks and rivalries of everyone else.
    pub roster: awards::Roster,
    /// The session scoreboard's totals, fed as the events arrive.
    pub scoreboard: scoreboard::Table,
    /// What the scoreboard overlay is doing this frame.
    pub scoreboard_view: scoreboard::View,
    pub voices: VecDeque<(awards::Award, Instant)>,
    pub medals: VecDeque<Shown>,
    pub preview_medal: Option<(awards::Award, Instant)>,
    pub medal_started: Option<Instant>,
    pub voice_after: Option<Instant>,
    pub journal: journal::Journal,
    pub rez_backlog: rez_backlog::State,
    /// The line that names your last kill, under the crosshair.
    pub kill_confirm: kill_confirm::State,
    pub received: u64,
    pub lost: u64,
    /// The health bar's last reading, its trail and its sounds.
    pub hp_bar: hp_bar::Tracker,
}
impl State {
    pub fn record(&mut self, event: Event, agent: Uuid, cfg: &Settings, now: Instant) {
        if !cfg.enabled {
            return;
        }
        self.received += 1;
        let outcome = event.outcome(agent);
        if event.own_kill(agent) {
            self.last_kill = Some(now);
        }
        // The confirmation names only what a name exists for: avatars, and a
        // target that is not nothing.
        if event.own_kill(agent) && event.target_is_avatar != Some(false) && !event.target.is_nil() && cfg.kill_confirm {
            self.kill_confirm.record_kill(event.target, now);
        }
        // The scoreboard's totals, with the journal off too.
        self.scoreboard.record(&event);
        let (actor, target) = (event.actor, event.target);
        let shutdown = |streak: u64| streak >= awards::SHUTDOWN_MIN && actor != target && !actor.is_nil();
        let mut earned = match outcome {
            Outcome::Observed => {
                let shut = shutdown(self.roster.streak(&target));
                self.roster.died(target, actor, now);
                let mut got = self.roster.killed(actor, target, now);
                if shut {
                    got.push(awards::Award::Shutdown);
                }
                got
            }
            Outcome::Kill => {
                let shut = shutdown(self.roster.streak(&target));
                self.roster.died(target, actor, now);
                let mut got = self.awards.accept(outcome, actor, target, now);
                if shut {
                    got.push(awards::Award::Shutdown);
                }
                got
            }
            Outcome::Death => {
                let shut = shutdown(self.awards.streak());
                self.awards.accept(outcome, actor, target, now);
                let mut got = self.roster.killed(actor, target, now);
                if shut {
                    got.push(awards::Award::Shutdown);
                }
                got
            }
            Outcome::Suicide | Outcome::Environment => {
                self.awards.accept(outcome, actor, target, now);
                Vec::new()
            }
        };
        earned.retain(|a| cfg.medal_on(*a));
        let picked = awards::pick(&earned);
        if outcome == Outcome::Kill
            && let Some((main, chips)) = &picked
        {
            if cfg.voices {
                if self.voices.len() == 8 {
                    self.voices.pop_front();
                }
                self.voices.push_back((*main, now));
            }
            if cfg.medals {
                if self.medals.len() == 8 {
                    self.medals.pop_back();
                }
                self.medals.push_back(Shown {
                    award: *main,
                    chips: if cfg.chips { chips.clone() } else { Vec::new() },
                    at: now,
                });
            }
        }
        let row = RecordedEvent {
            at: now,
            timestamp: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            event,
            awards: picked.map_or_else(Vec::new, |(main, mut others)| {
                others.insert(0, main);
                others
            }),
        };
        if self.feed.len() == 64 {
            self.feed.pop_front();
        }
        self.feed.push_back(row.clone());
        if cfg.journal {
            self.history.push(row);
        }
    }
    pub fn preview_award(&mut self, award: awards::Award, now: Instant) {
        self.preview_medal = Some((award, now));
    }
    pub fn note_loss(&mut self, count: u64) {
        if count == 0 {
            return;
        }
        self.lost += count;
        self.awards.invalidate();
        self.roster.clear();
    }
    pub fn voice(&mut self, cfg: &Settings, now: Instant) -> Option<(Uuid, f32)> {
        if !cfg.enabled || !cfg.voices {
            self.voices.clear();
            return None;
        }
        if self.voice_after.is_some_and(|t| t > now) {
            return None;
        }
        while let Some((award, at)) = self.voices.pop_front() {
            if now.saturating_duration_since(at).as_secs_f32() > 6.0 {
                continue;
            }
            if let Some(id) = cfg.announcement_assets.get(award.slot()).and_then(|asset| asset_id(asset).id()) {
                self.voice_after = Some(now + std::time::Duration::from_millis(1800));
                return Some((id, cfg.voice_gain(award)));
            }
        }
        None
    }
    pub fn medal(&mut self, cfg: &Settings, now: Instant) -> Option<MedalView> {
        let hold = cfg.banner_seconds.clamp(1.0, 8.0);
        let visual = |age: f32| {
            let intro = if cfg.banner_calm { 1.0 } else { (age / 0.22).clamp(0.0, 1.0) };
            let reveal = 1.0 - (1.0 - intro).powi(3);
            let alpha = (age / 0.1).clamp(0.0, 1.0) * ((hold - age) / 0.35).clamp(0.0, 1.0);
            (alpha, reveal)
        };
        if let Some((award, started)) = self.preview_medal {
            let age = now.saturating_duration_since(started).as_secs_f32();
            if age < hold {
                let (alpha, reveal) = visual(age);
                return Some(MedalView {
                    award,
                    chips: Vec::new(),
                    alpha,
                    reveal,
                });
            }
            self.preview_medal = None;
        }
        if !cfg.medals {
            self.medals.clear();
            self.medal_started = None;
            return None;
        }
        loop {
            let front = self.medals.front()?;
            if self.medal_started.is_none() && now.saturating_duration_since(front.at).as_secs_f32() > 8.0 {
                self.medals.pop_front();
                continue;
            }
            let start = *self.medal_started.get_or_insert(now);
            let age = now.saturating_duration_since(start).as_secs_f32();
            if age >= hold {
                self.medals.pop_front();
                self.medal_started = None;
                continue;
            }
            let (alpha, reveal) = visual(age);
            return Some(MedalView {
                award: front.award,
                chips: front.chips.clone(),
                alpha,
                reveal,
            });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn death(actor: u128, target: u128) -> Event {
        Event {
            kind: Kind::Death,
            actor: Uuid::from_u128(actor),
            target: Uuid::from_u128(target),
            damage: None,
            damage_type: Some(5),
            weapon: None,
            source: None,
            rezzer: None,
            target_is_avatar: Some(true),
        }
    }
    #[test]
    fn the_kill_confirm_names_only_your_own_avatar_kills() {
        let me = Uuid::from_u128(1);
        let now = Instant::now();
        let mut state = State::default();
        let cfg = Settings::default(); // kill_confirm on by default
        state.record(death(1, 2), me, &cfg, now);
        assert_eq!(state.kill_confirm.show.map(|s| s.target), Some(Uuid::from_u128(2)));
        // creatures and objects are not named: nobody to read a name of
        let mut creature = death(1, 3);
        creature.target_is_avatar = Some(false);
        state.record(creature, me, &cfg, now);
        assert_eq!(state.kill_confirm.show.map(|s| s.target), Some(Uuid::from_u128(2)));
        // the switch off records nothing
        let off = Settings {
            kill_confirm: false,
            ..Settings::default()
        };
        state.record(death(1, 4), me, &off, now);
        assert_eq!(state.kill_confirm.show.map(|s| s.target), Some(Uuid::from_u128(2)));
    }
    #[test]
    fn combat_marker_only_accepts_confirmed_own_deaths() {
        let me = Uuid::from_u128(1);
        let cfg = Settings {
            journal: true,
            killmarker: true,
            ..Default::default()
        };
        let mut state = State::default();
        let now = Instant::now();
        for e in [death(2, 1), death(1, 1), death(0, 1)] {
            state.record(e, me, &cfg, now);
            assert!(state.last_kill.is_none());
        }
        state.record(death(1, 2), me, &cfg, now);
        assert_eq!(state.last_kill, Some(now));
        assert_eq!(state.history.len(), 4);
    }
    #[test]
    fn combat_hidden_session_history_is_not_truncated() {
        let cfg = Settings {
            journal: true,
            ..Default::default()
        };
        let mut state = State::default();
        let me = Uuid::from_u128(1);
        for _ in 0..600 {
            state.record(death(1, 2), me, &cfg, Instant::now());
        }
        assert_eq!(state.history.len(), 600);
        assert_eq!(state.feed.len(), 64);
    }
    #[test]
    fn combat_voices_medals_and_marker_switches_are_independent_of_recording() {
        let me = Uuid::from_u128(1);
        let now = Instant::now();
        let mut cfg = Settings {
            journal: true,
            voices: true,
            ..Default::default()
        };
        cfg.announcement_assets[awards::Award::Double.slot()] = Uuid::from_u128(90).to_string();
        let mut state = State::default();
        state.record(death(1, 2), me, &cfg, now);
        state.record(death(1, 3), me, &cfg, now);
        assert_eq!(state.voice(&cfg, now).map(|v| v.0), Some(Uuid::from_u128(90)));
        assert!(state.medal(&cfg, now).is_none());
        cfg.voices = false;
        cfg.medals = true;
        state.record(death(1, 4), me, &cfg, now);
        assert!(state.voice(&cfg, now).is_none());
        assert_eq!(state.medal(&cfg, now).map(|v| v.award), Some(awards::Award::Triple));
        assert_eq!(state.history.len(), 3);
        assert!(!cfg.killmarker && !cfg.kill_sound);
    }

    #[test]
    fn combat_old_settings_migrate_and_discard_hit_sounds() {
        let cfg: Settings =
            serde_json::from_str(r#"{"hitmarker":true,"hit_sound":true,"hit_asset":"old","marker_size":33,"journal":true}"#).expect("old");
        assert!(cfg.killmarker && cfg.journal);
        assert_eq!(cfg.marker_size, 33.0);
        assert!(!cfg.voices && !cfg.medals);
        assert!(!serde_json::to_string(&cfg).expect("serialize").contains("hit_sound"));
    }
    #[test]
    fn combat_master_suspends_recording_and_rewards_without_changing_preferences() {
        let cfg = Settings {
            enabled: false,
            journal: true,
            voices: true,
            medals: true,
            killmarker: true,
            ..Default::default()
        };
        let mut state = State::default();
        state.record(death(1, 2), Uuid::from_u128(1), &cfg, Instant::now());
        assert!(state.history.is_empty() && state.last_kill.is_none() && state.medals.is_empty());
        assert_eq!(state.received, 0);
        assert!(cfg.journal && cfg.voices && cfg.medals && cfg.killmarker);
    }
    #[test]
    fn combat_reward_migration_keeps_the_sound_and_image_of_each_medal_that_stays() {
        // the thirteen medals of a settings file without `reward_version`
        let mut settings = crate::settings::Settings::default();
        settings.combat.reward_version = 1;
        settings.combat.announcement_assets = (0..13).map(|n| format!("sound-{n}")).collect();
        settings.combat.medal_textures = (0..13).map(|n| format!("image-{n}")).collect();
        let cfg = settings.sanitized().combat;
        assert_eq!(cfg.reward_version, 2);
        // Double, Triple, Multi, Ultra, 10, 20, 30, Revenge, Dominating
        for (old, new) in [(1, 0), (2, 1), (3, 2), (4, 3), (6, 4), (8, 5), (9, 6), (10, 8), (11, 9)] {
            assert_eq!(cfg.announcement_assets[new], format!("sound-{old}"));
            assert_eq!(cfg.medal_textures[new], format!("image-{old}"));
        }
        for gone in [7, 10] {
            assert!(cfg.announcement_assets[gone].is_empty() && cfg.medal_textures[gone].is_empty());
        }
        assert_eq!(cfg.medal_names.len(), awards::Award::ALL.len());
        assert!(cfg.medal_enabled.iter().all(|on| *on));
        // the lists before the paired rows (ten sounds, nine images) arrive the same way
        let mut settings = crate::settings::Settings::default();
        settings.combat.reward_version = 1;
        settings.combat.announcement_assets = (0..10).map(|n| format!("sound-{n}")).collect();
        settings.combat.medal_textures = (0..9).map(|n| format!("image-{n}")).collect();
        let cfg = settings.sanitized().combat;
        assert_eq!(cfg.announcement_assets[0], "sound-0");
        assert_eq!(cfg.medal_textures[3], "image-3");
        assert_eq!(cfg.medal_textures[8], "image-6");
        // today's lists are left as they are
        let mut settings = crate::settings::Settings::default();
        settings.combat.announcement_assets[10] = "mine".into();
        assert_eq!(settings.sanitized().combat.announcement_assets[10], "mine");
    }
    #[test]
    fn combat_preview_ignores_the_medal_toggle() {
        let mut state = State::default();
        let now = Instant::now();
        let cfg = Settings::default();
        for award in awards::Award::ALL {
            state.preview_award(award, now);
            assert_eq!(state.medal(&cfg, now).map(|v| v.award), Some(award));
        }
    }

    #[test]
    fn combat_medal_stages_its_intro_hold_and_exit() {
        let mut state = State::default();
        let now = Instant::now();
        let cfg = Settings::default();
        state.preview_award(awards::Award::Penta, now);

        let first = state.medal(&cfg, now).expect("preview");
        assert_eq!((first.alpha, first.reveal), (0.0, 0.0));

        let intro = state.medal(&cfg, now + Duration::from_millis(110)).expect("intro");
        assert!(intro.alpha > 0.99);
        assert!(intro.reveal > 0.5 && intro.reveal < 1.0);

        let hold = state.medal(&cfg, now + Duration::from_millis(500)).expect("hold");
        assert!(hold.alpha > 0.99 && hold.reveal > 0.99);

        let exit = state.medal(&cfg, now + Duration::from_millis(2_400)).expect("exit");
        assert!(exit.alpha > 0.0 && exit.alpha < 1.0);
        assert!(state.medal(&cfg, now + Duration::from_millis(2_600)).is_none());
    }
    #[test]
    fn a_calm_banner_only_fades_and_stays_as_long_as_asked() {
        let mut state = State::default();
        let now = Instant::now();
        let cfg = Settings {
            banner_calm: true,
            banner_seconds: 4.0,
            ..Settings::default()
        };
        state.preview_award(awards::Award::Double, now);
        assert_eq!(state.medal(&cfg, now).expect("start").reveal, 1.0, "nothing slides or grows");
        assert!(state.medal(&cfg, now + Duration::from_millis(3_000)).expect("held").alpha > 0.99);
        assert!(state.medal(&cfg, now + Duration::from_millis(4_100)).is_none());
    }
    #[test]
    fn one_kill_is_announced_once_and_its_other_medals_become_chips() {
        let me = Uuid::from_u128(1);
        let cfg = Settings {
            medals: true,
            ..Default::default()
        };
        let mut state = State::default();
        let now = Instant::now();
        // one person kills me five times (and so is on a streak), then I kill them after
        // another kill: Revenge, a Shutdown and a Double on the same kill
        for _ in 0..5 {
            state.record(death(2, 1), me, &cfg, now);
        }
        state.record(death(1, 3), me, &cfg, now);
        state.record(death(1, 2), me, &cfg, now);
        let shown = state.medals.back().expect("a banner");
        assert_eq!(shown.award, awards::Award::Revenge);
        assert_eq!(shown.chips, vec![awards::Award::Shutdown, awards::Award::Double]);
        assert_eq!(state.medals.len(), 1, "the first kill earned nothing");
        let row = state.feed.back().expect("row");
        assert_eq!(
            row.awards,
            vec![awards::Award::Revenge, awards::Award::Shutdown, awards::Award::Double]
        );
    }
    #[test]
    fn a_medal_that_is_switched_off_is_neither_announced_nor_listed() {
        let me = Uuid::from_u128(1);
        let mut cfg = Settings {
            medals: true,
            voices: true,
            ..Default::default()
        };
        cfg.medal_enabled[awards::Award::Double.slot()] = false;
        let mut state = State::default();
        let now = Instant::now();
        state.record(death(1, 2), me, &cfg, now);
        state.record(death(1, 3), me, &cfg, now);
        assert!(state.medals.is_empty() && state.voices.is_empty());
        assert!(state.feed.back().expect("row").awards.is_empty());
        cfg.medal_enabled[awards::Award::Double.slot()] = true;
        cfg.family_on[awards::Family::Combo.index()] = false;
        assert!(!cfg.medal_on(awards::Award::Double), "a family off silences its medals");
    }
    #[test]
    fn other_people_earn_medals_that_the_feed_lists_and_a_shutdown_ends_a_streak() {
        let me = Uuid::from_u128(1);
        let cfg = Settings::default();
        let mut state = State::default();
        let now = Instant::now();
        // 7 and 8 are not me: 7 kills five people in a row
        for n in 0..5 {
            state.record(death(7, 100 + n), me, &cfg, now + Duration::from_secs(n as u64 * 6));
        }
        // then I kill 7: a Shutdown for me, and a feed row that says so
        state.record(death(1, 7), me, &cfg, now + Duration::from_secs(40));
        assert_eq!(state.feed.back().expect("row").awards, vec![awards::Award::Shutdown]);
        // 8 kills 7's killer's... a stranger ends a streak too
        for n in 0..5 {
            state.record(death(8, 200 + n), me, &cfg, now + Duration::from_secs(50 + n as u64 * 6));
        }
        state.record(death(9, 8), me, &cfg, now + Duration::from_secs(90));
        assert_eq!(state.feed.back().expect("row").awards, vec![awards::Award::Shutdown]);
        // and a stranger's double kill is in the feed
        state.record(death(9, 300), me, &cfg, now + Duration::from_secs(91));
        assert_eq!(state.feed.back().expect("row").awards, vec![awards::Award::Double]);
        // a gap in the events forgets everyone
        state.note_loss(1);
        assert_eq!(state.roster.streak(&Uuid::from_u128(9)), 0);
    }
}
