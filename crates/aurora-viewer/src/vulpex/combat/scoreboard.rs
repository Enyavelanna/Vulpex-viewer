//! The session scoreboard: one row per resident seen in combat this
//! session, fed as the events arrive (`State::record`) and read only when
//! the overlay is shown, so a hidden scoreboard costs nothing.
//!
//! The totals are the local player's session only: no cross-session
//! career, no assists, no accuracy (the simulator's Combat Log reports
//! deaths alone). A kill of one's own side takes a kill away from its
//! author. Suicides and environment deaths count as deaths and earn nobody
//! a kill; a creature's death is no row at all, but a
//! creature's kill of a player still counts the player's death.
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Instant,
};
use uuid::Uuid;

use super::{Event, Kind};

/// Rows before the table empties itself, as `awards::Roster` does.
const CAP: usize = 512;
/// Group titles remembered before they are all forgotten.
const TITLES: usize = 2048;

/// One resident's totals for the session.
#[derive(Clone, Debug, Default)]
pub(crate) struct Row {
    pub(crate) id: Uuid,
    /// Every avatar killed, own side included: [`Score`] tells them apart.
    pub(crate) kills: u32,
    /// The kills by victim. The sides are read when the table is shown, so a
    /// resident marked later puts the earlier kills right too.
    victims: BTreeMap<Uuid, u32>,
    pub(crate) deaths: u32,
    /// The weapon of the last event that touched the row, when the region
    /// named one.
    pub(crate) last_weapon: Option<String>,
    pub(crate) last_seen: Option<Instant>,
}

/// A row as the table shows it, once the sides are known.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Score<'a> {
    pub(crate) row: &'a Row,
    /// The kills of the other side less those of one's own.
    pub(crate) kills: i64,
    pub(crate) team_kills: u32,
}

impl Score<'_> {
    /// Kills per death, `None` without a death.
    pub(crate) fn ratio(&self) -> Option<f64> {
        (self.row.deaths > 0).then(|| self.kills as f64 / f64::from(self.row.deaths))
    }
}

/// The name a side goes by: the person's own, or the usual one.
pub(crate) fn team_name(own: &str, usual: &str) -> String {
    if own.trim().is_empty() { usual } else { own.trim() }.to_owned()
}

/// Characters a side's name takes.
pub(crate) const TEAM_NAME: usize = 24;

/// What the person typed as a side's name, as it is kept: empty for the
/// usual one.
pub(crate) fn typed_team_name(text: &str, usual: &str) -> String {
    let text: String = text.chars().filter(|c| !c.is_control()).collect();
    let text: String = text.trim().chars().take(TEAM_NAME).collect();
    if text == usual { String::new() } else { text }
}

/// The session's totals. Sorted at draw time, fed when events arrive.
#[derive(Debug, Default)]
pub(crate) struct Table {
    rows: BTreeMap<Uuid, Row>,
    /// The group title each resident last wore in sight. A death often sends
    /// them away, and their title may be all that makes them friendly.
    titles: BTreeMap<Uuid, String>,
}

impl Table {
    /// Applies one death event: the actor earns a kill (a real actor, not
    /// the target itself, and only against avatars), the target a death.
    /// Both keep the weapon when the region named one.
    pub(crate) fn record(&mut self, event: &Event) {
        if event.kind != Kind::Death {
            return;
        }
        let weapon = event.weapon.as_ref().map(|w| w.trim()).filter(|w| !w.is_empty()).map(str::to_owned);
        // A creature's death is not a row; a player's death always is,
        // suicide and environment included.
        if event.target_is_avatar != Some(false) && !event.target.is_nil() {
            let row = self.row(event.target);
            row.deaths += 1;
            if weapon.is_some() {
                row.last_weapon = weapon.clone();
            }
            row.last_seen = Some(Instant::now());
        }
        if event.target_is_avatar != Some(false) && !event.target.is_nil() && event.actor != event.target && !event.actor.is_nil() {
            let row = self.row(event.actor);
            row.kills += 1;
            *row.victims.entry(event.target).or_default() += 1;
            if weapon.is_some() {
                row.last_weapon = weapon;
            }
            row.last_seen = Some(Instant::now());
        }
    }

    /// The row to touch, inserting it under the cap (a full table empties,
    /// as `awards::Roster` does on its overflow).
    fn row(&mut self, id: Uuid) -> &mut Row {
        if self.rows.len() >= CAP && !self.rows.contains_key(&id) {
            self.rows.clear();
        }
        let row = self.rows.entry(id).or_default();
        row.id = id;
        row
    }

    /// A new session: the table empties.
    pub(crate) fn reset(&mut self) {
        self.rows.clear();
    }

    pub(crate) fn len(&self) -> usize {
        self.rows.len()
    }

    /// Remembers the titles of the residents in sight.
    pub(crate) fn note_titles(&mut self, nearby: impl IntoIterator<Item = (Uuid, Option<String>)>) {
        for (id, title) in nearby {
            match title {
                Some(title) => {
                    if self.titles.len() >= TITLES && !self.titles.contains_key(&id) {
                        self.titles.clear();
                    }
                    self.titles.insert(id, title);
                }
                None => {
                    self.titles.remove(&id);
                }
            }
        }
    }

    /// The rows by side, friendly then hostile, each best first.
    pub(crate) fn by_side(&self, world: &crate::world::World, tactical: &super::tactical::Settings) -> [Vec<Score<'_>>; 2] {
        // Who is in sight comes first: `resolve` keeps the first title it meets.
        let seen = super::sides::nearby(world).into_iter().chain(self.absent());
        let (friendly, hostile) = tactical.sides.resolve(world, &tactical.recipients, seen);
        self.split(world.agent_id, &friendly, &hostile)
    }

    /// The residents of the table with the last title they wore.
    fn absent(&self) -> impl Iterator<Item = (Uuid, Option<String>)> {
        self.rows.keys().filter_map(|id| Some((*id, Some(self.titles.get(id)?.clone()))))
    }

    /// Anyone who is neither me nor friendly is an enemy, marked or not. A
    /// kill inside one side counts against its author. Best first: kills
    /// desc, then deaths asc, then the id, so equal rows keep one order.
    fn split(&self, me: Uuid, friendly: &BTreeSet<Uuid>, hostile: &BTreeSet<Uuid>) -> [Vec<Score<'_>>; 2] {
        let ours = |id: &Uuid| *id == me || (friendly.contains(id) && !hostile.contains(id));
        let mut sides = [Vec::new(), Vec::new()];
        for row in self.rows.values() {
            let side = ours(&row.id);
            let team_kills = row.victims.iter().filter(|(id, _)| ours(id) == side).map(|(_, n)| n).sum();
            sides[usize::from(!side)].push(Score {
                row,
                kills: i64::from(row.kills) - 2 * i64::from(team_kills),
                team_kills,
            });
        }
        for rows in &mut sides {
            rows.sort_by(|a, b| {
                (b.kills.cmp(&a.kills))
                    .then(a.row.deaths.cmp(&b.row.deaths))
                    .then(a.row.id.cmp(&b.row.id))
            });
        }
        sides
    }
}

/// The kills in a row to give for `score`: never more than its kills, since
/// a reset empties the table but leaves the awards their streaks.
pub(crate) fn streak(state: &super::State, me: Uuid, score: &Score) -> u64 {
    let streak = if score.row.id == me {
        state.awards.streak()
    } else {
        state.roster.streak(&score.row.id)
    };
    streak.min(score.kills.max(0).unsigned_abs())
}

/// How long the table takes to appear and to go.
const FADE_IN: f32 = 0.12;
const FADE_OUT: f32 = 0.25;

/// A side's name being typed on the table.
pub(crate) struct Edit {
    /// 0 for the friendly side, 1 for the hostile one.
    pub(crate) side: usize,
    pub(crate) text: String,
    /// The field has yet to take the keyboard.
    pub(crate) fresh: bool,
}

/// What the overlay is doing this frame: the key held down, the fade-out
/// after a release, a name being typed, or the demo forcing it on.
#[derive(Default)]
pub(crate) struct View {
    /// The table stays while a name is typed, the key up or not.
    pub(crate) edit: Option<Edit>,
    /// "Reset" was pressed once: the table asks whether it was meant.
    pub(crate) sure: bool,
    /// What the table's buttons ask of the app.
    pub(crate) request: Option<super::scoreboard_export::Request>,
    since: Option<Instant>,
    released: Option<Instant>,
    /// The `scoreboard` demo scenario shows the table whatever the bind.
    pub(crate) force: bool,
    /// The demo shows the table as with the mouse free.
    pub(crate) demo_cursor: bool,
}

impl View {
    /// The key went down.
    pub(crate) fn press(&mut self, now: Instant) {
        self.since = Some(now);
        self.released = None;
        self.sure = false;
    }

    /// The table can no longer be shown: nothing of it stays.
    pub(crate) fn close(&mut self) {
        self.since = None;
        self.released = None;
        self.edit = None;
        self.sure = false;
    }

    /// The key came up: the table fades out.
    pub(crate) fn release(&mut self, now: Instant) {
        if self.since.take().is_some() {
            self.released = Some(now);
        }
    }

    /// Whether the key is down right now.
    pub(crate) fn held(&self) -> bool {
        self.since.is_some()
    }

    /// Whether the overlay is on screen at all, so a hidden table costs nothing.
    pub(crate) fn active(&self, now: Instant) -> bool {
        self.force
            || self.edit.is_some()
            || self.since.is_some()
            || self
                .released
                .is_some_and(|at| now.saturating_duration_since(at).as_secs_f32() < FADE_OUT)
    }

    /// The opacity of the table this frame, `None` when nothing draws.
    pub(crate) fn alpha(&self, now: Instant) -> Option<f32> {
        if self.force || self.edit.is_some() {
            return Some(1.0);
        }
        if let Some(at) = self.since {
            return Some((now.saturating_duration_since(at).as_secs_f32() / FADE_IN).clamp(0.0, 1.0));
        }
        self.released.and_then(|at| {
            let gone = now.saturating_duration_since(at).as_secs_f32() / FADE_OUT;
            (gone < 1.0).then_some(1.0 - gone)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A synthetic resident.
    fn avatar(id: u128) -> Uuid {
        Uuid::from_u128(id)
    }

    /// A death as the bridge reports it.
    fn death(actor: Uuid, target: Uuid, avatar_target: Option<bool>, weapon: Option<&str>) -> Event {
        Event {
            actor,
            target,
            kind: Kind::Death,
            damage: Some(100.0),
            damage_type: None,
            weapon: weapon.map(String::from),
            source: None,
            rezzer: None,
            target_is_avatar: avatar_target,
        }
    }

    /// The rows in the table's order, all on one side but for kills.
    fn scores(table: &Table) -> Vec<&Row> {
        let [_, theirs] = table.split(Uuid::nil(), &BTreeSet::new(), &BTreeSet::new());
        let mut rows: Vec<&Row> = theirs.into_iter().map(|s| s.row).collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.kills));
        rows
    }

    #[test]
    fn a_kill_of_ones_own_side_counts_against_its_author() {
        let (me, friend, foe, other) = (avatar(1), avatar(2), avatar(3), avatar(4));
        let mut table = Table::default();
        for (actor, target) in [
            (me, foe),
            (me, foe),
            (me, friend),
            (friend, me),
            (foe, other),
            (foe, me),
            (other, other),
        ] {
            table.record(&death(actor, target, Some(true), None));
        }
        let friends = BTreeSet::from([friend]);
        let [ours, theirs] = table.split(me, &friends, &BTreeSet::new());
        let got = |side: &[Score]| side.iter().map(|s| (s.row.id, s.kills, s.team_kills)).collect::<Vec<_>>();
        // two enemies less one ally; an ally's only kill was me
        assert_eq!(got(&ours), [(me, 1, 1), (friend, -1, 1)]);
        // the enemies' side has the same rule, and a suicide is no team kill
        assert_eq!(got(&theirs), [(foe, 0, 1), (other, 0, 0)]);
        assert_eq!(ours[1].ratio(), Some(-1.0));
        // a side changed later puts the earlier kills right
        let [ours, _] = table.split(me, &BTreeSet::new(), &BTreeSet::new());
        assert_eq!(got(&ours), [(me, 3, 0)]);
    }

    #[test]
    fn a_side_keeps_a_clean_name_or_the_usual_one() {
        assert_eq!(typed_team_name("  Red\nFoxes ", "Friendly"), "RedFoxes");
        assert_eq!(typed_team_name("Friendly", "Friendly"), "");
        assert_eq!(typed_team_name("   ", "Friendly"), "");
        assert_eq!(typed_team_name(&"é".repeat(60), "Friendly").chars().count(), TEAM_NAME);
        assert_eq!(team_name("", "Friendly"), "Friendly");
        assert_eq!(team_name("Foxes", "Friendly"), "Foxes");
    }

    #[test]
    fn the_table_stays_while_a_name_is_typed() {
        let (mut view, now) = (View::default(), Instant::now());
        view.press(now);
        view.edit = Some(Edit {
            side: 0,
            text: String::new(),
            fresh: true,
        });
        view.release(now);
        let later = now + std::time::Duration::from_secs(60);
        assert!(view.active(later));
        assert_eq!(view.alpha(later), Some(1.0));
        view.edit = None;
        assert!(!view.active(later));
    }

    #[test]
    fn kills_and_deaths_build_up() {
        let (me, f1, h1) = (avatar(1), avatar(2), avatar(3));
        let mut table = Table::default();
        for _ in 0..6 {
            table.record(&death(f1, h1, Some(true), Some("Rifle")));
        }
        let rows = scores(&table);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id, f1, "the best killer first");
        assert_eq!((rows[0].kills, rows[0].deaths), (6, 0));
        assert_eq!(rows[0].last_weapon.as_deref(), Some("Rifle"));
        assert!(rows[0].last_seen.is_some());
        assert_eq!(rows[1].id, h1);
        assert_eq!((rows[1].kills, rows[1].deaths), (0, 6));
        // My own death lands in my row, and my kills count.
        table.record(&death(h1, me, Some(true), None));
        table.record(&death(me, h1, Some(true), None));
        let mine = table.rows.get(&me).unwrap();
        assert_eq!(mine.kills, 1);
        assert_eq!(mine.deaths, 1);
    }

    #[test]
    fn suicide_environment_and_creatures() {
        let (killer, environment_victim, creature, player) = (avatar(4), avatar(5), avatar(6), avatar(7));
        let mut table = Table::default();
        // A suicide: a death, no kill.
        table.record(&death(killer, killer, Some(true), None));
        let row = table.rows.get(&killer).unwrap();
        assert_eq!((row.kills, row.deaths), (0, 1));
        // An environment death: the region names nobody, the target dies.
        table.record(&death(Uuid::nil(), environment_victim, Some(true), None));
        let row = table.rows.get(&environment_victim).unwrap();
        assert_eq!((row.kills, row.deaths), (0, 1));
        // A creature dying: no row, and its killer earns nothing.
        table.record(&death(creature, avatar(8), Some(false), None));
        assert!(!table.rows.contains_key(&avatar(8)));
        assert!(!table.rows.contains_key(&creature));
        // A creature killing a player: the player's death counts.
        table.record(&death(creature, player, Some(true), None));
        assert_eq!(table.rows.get(&player).unwrap().deaths, 1);
    }

    #[test]
    fn the_cap_empties_the_table() {
        let mut table = Table::default();
        for id in 0..512 {
            table.record(&death(Uuid::nil(), avatar(1000 + id), Some(true), None));
        }
        assert_eq!(table.rows.len(), CAP);
        // One row more than the cap: the table empties and starts again.
        table.record(&death(Uuid::nil(), avatar(2000), Some(true), None));
        assert_eq!(table.rows.len(), 1);
        assert_eq!(scores(&table)[0].id, avatar(2000));
    }

    #[test]
    fn equal_rows_keep_their_order() {
        let mut table = Table::default();
        for id in [avatar(9), avatar(11), avatar(10), avatar(12)] {
            table.record(&death(Uuid::nil(), id, Some(true), None));
        }
        let ids: Vec<_> = scores(&table).into_iter().map(|r| r.id).collect();
        assert_eq!(ids, [avatar(9), avatar(10), avatar(11), avatar(12)]);
    }

    #[test]
    fn a_reset_empties_everything() {
        let mut table = Table::default();
        table.record(&death(avatar(2), avatar(3), Some(true), None));
        table.reset();
        assert!(table.rows.is_empty());
    }

    #[test]
    fn everyone_but_me_and_my_friends_is_hostile() {
        let (me, friend, foe, unmarked) = (avatar(1), avatar(2), avatar(3), avatar(4));
        let mut table = Table::default();
        for id in [me, friend, foe, unmarked] {
            table.record(&death(Uuid::nil(), id, Some(true), None));
        }
        let [ours, theirs] = table.split(me, &BTreeSet::from([friend]), &BTreeSet::from([foe]));
        assert_eq!(ours.iter().map(|s| s.row.id).collect::<Vec<_>>(), [me, friend]);
        assert_eq!(theirs.iter().map(|s| s.row.id).collect::<Vec<_>>(), [foe, unmarked]);
    }

    #[test]
    fn a_title_outlives_its_wearer_and_a_reset() {
        let (gone, stranger) = (avatar(2), avatar(3));
        let mut table = Table::default();
        table.note_titles([(gone, Some("Vulpex".to_owned())), (stranger, Some("Other".to_owned()))]);
        table.reset();
        table.record(&death(Uuid::nil(), gone, Some(true), None));
        // only the residents of the table are looked up
        assert_eq!(table.absent().collect::<Vec<_>>(), [(gone, Some("Vulpex".to_owned()))]);
        // the title taken off in sight is forgotten
        table.note_titles([(gone, None)]);
        assert_eq!(table.absent().count(), 0);
    }
}
