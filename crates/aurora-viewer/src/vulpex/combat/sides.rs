//! Sides: who is friendly and who is hostile, set in the Sides tab of the
//! Combat window.
//!
//! Every resident is Friendly, Hostile or Unmarked. A resident's own stance
//! (set by name) always wins over any group rule. Only a
//! resident without a mark follows their groups: the members of the group you wear, and the
//! group titles you marked friendly or hostile. Hostile beats Friendly when
//! two group rules disagree. Pings go to friendly residents, and the radar
//! draws each class in its own colour.
//!
//! The viewer cannot see which group someone else wears, only its title.
//! A group you belong to is known by its member list; any other group is
//! known by the title shown on the residents around you.
use crate::world::World;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

/// `tactical::Settings::ping_audience` for "my friendly residents".
pub(crate) const AUDIENCE: u8 = 3;
const MAX_GROUPS: usize = 42;
const MAX_TITLES: usize = 42;
const MAX_HOSTILE: usize = 256;
pub(crate) const MAX_SWATCHES: usize = 10;
const MAX_TITLE_CHARS: usize = 64;
const OLD_OTHERS: [u8; 4] = [255, 90, 90, 255];

/// A resident's stance, set by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stance {
    /// No name rule: their groups decide.
    Auto,
    Friendly,
    Hostile,
}

/// What a resident is to you right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    Friendly,
    Hostile,
    Unmarked,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(default)]
pub(crate) struct Sides {
    /// Nothing below counts while this is off; the marks are kept.
    pub enabled: bool,
    /// The members of the group you wear are friendly.
    pub active_group: bool,
    /// Other groups of yours whose members are friendly (by member list).
    pub groups: BTreeSet<Uuid>,
    /// Residents marked hostile by name. Friendly by name is the tick in
    /// the Sharing teammates list.
    pub hostile: BTreeSet<Uuid>,
    /// A snapshot, not an index: editing the palette never recolours someone.
    pub custom: BTreeMap<Uuid, [u8; 4]>,
    pub palette: Vec<[u8; 4]>,
    /// Group titles marked friendly, folded (see [`folded`]).
    pub friendly_titles: BTreeSet<String>,
    /// Group titles marked hostile, folded.
    pub hostile_titles: BTreeSet<String>,
    pub friendly_color: [u8; 4],
    pub hostile_color: [u8; 4],
    pub unmarked_color: [u8; 4],
}

impl Default for Sides {
    fn default() -> Self {
        Self {
            enabled: true,
            active_group: true,
            groups: BTreeSet::new(),
            hostile: BTreeSet::new(),
            custom: BTreeMap::new(),
            palette: Vec::new(),
            friendly_titles: BTreeSet::new(),
            hostile_titles: BTreeSet::new(),
            friendly_color: [64, 196, 255, 255],
            hostile_color: [255, 90, 90, 255],
            unmarked_color: [255, 196, 64, 255],
        }
    }
}

/// The saved shape, with the keys of the older Allies settings.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Raw {
    enabled: Option<bool>,
    active_group: Option<bool>,
    groups: BTreeSet<Uuid>,
    #[serde(alias = "enemies")]
    hostile: BTreeSet<Uuid>,
    custom: BTreeMap<Uuid, [u8; 4]>,
    palette: Vec<[u8; 4]>,
    friendly_titles: BTreeSet<String>,
    hostile_titles: BTreeSet<String>,
    #[serde(alias = "color")]
    friendly_color: Option<[u8; 4]>,
    hostile_color: Option<[u8; 4]>,
    #[serde(alias = "others")]
    unmarked_color: Option<[u8; 4]>,
}

impl<'de> Deserialize<'de> for Sides {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = Raw::deserialize(d)?;
        let def = Sides::default();
        // The old "everyone else" colour was red: that is the hostile colour
        // now, so it must not become the unmarked one.
        let unmarked_color = raw.unmarked_color.filter(|c| *c != OLD_OTHERS).unwrap_or(def.unmarked_color);
        Ok(Self {
            enabled: raw.enabled.unwrap_or(def.enabled),
            active_group: raw.active_group.unwrap_or(def.active_group),
            groups: raw.groups,
            hostile: raw.hostile,
            custom: raw.custom,
            palette: raw.palette.into_iter().take(MAX_SWATCHES).collect(),
            friendly_titles: raw.friendly_titles,
            hostile_titles: raw.hostile_titles,
            friendly_color: raw.friendly_color.unwrap_or(def.friendly_color),
            hostile_color: raw.hostile_color.unwrap_or(def.hostile_color),
            unmarked_color,
        })
    }
}

/// A group title as stored and compared: trimmed, capped, lower case.
pub(crate) fn folded(title: &str) -> String {
    title.trim().chars().take(MAX_TITLE_CHARS).collect::<String>().to_lowercase()
}

/// Every avatar in the region with the group title it shows.
pub(crate) fn nearby(world: &World) -> Vec<(Uuid, Option<String>)> {
    world.objects.avatars().map(|(_, o)| (o.full_id, o.group_title())).collect()
}

/// Everyone in our region, ourselves included: those the simulator placed
/// on its map, then those in sight that map does not have yet.
pub(crate) fn in_region(world: &World) -> BTreeSet<Uuid> {
    let Some(region) = world.main_region else {
        return BTreeSet::new();
    };
    let placed = world.coarse.get(&region).into_iter().flatten().map(|(id, _)| *id);
    let seen = world
        .objects
        .avatars()
        .filter(|(_, o)| o.key.region == region)
        .map(|(_, o)| o.full_id);
    placed.chain(seen).filter(|id| !id.is_nil()).collect()
}

impl Sides {
    /// Brings a settings file within its bounds.
    pub fn sanitize(&mut self) {
        self.groups.remove(&Uuid::nil());
        self.hostile.remove(&Uuid::nil());
        self.custom.remove(&Uuid::nil());
        for set in [&mut self.friendly_titles, &mut self.hostile_titles] {
            *set = set.iter().map(|t| folded(t)).filter(|t| !t.is_empty()).collect();
        }
        while self.groups.len() > MAX_GROUPS {
            self.groups.pop_last();
        }
        while self.hostile.len() > MAX_HOSTILE {
            self.hostile.pop_last();
        }
        for set in [&mut self.friendly_titles, &mut self.hostile_titles] {
            while set.len() > MAX_TITLES {
                set.pop_last();
            }
        }
    }

    /// The groups whose members are friendly: the worn one when it is on,
    /// and the other friendly groups.
    pub fn friendly_groups(&self, worn: Uuid) -> BTreeSet<Uuid> {
        let mut out = self.groups.clone();
        if self.active_group {
            out.insert(worn);
        }
        out.remove(&Uuid::nil());
        out
    }

    /// What a resident is. Precedence, strictly:
    /// 1. their own stance by name (`ticked` = friendly by name, or listed
    ///    hostile) always wins over any group rule;
    /// 2. otherwise (Auto), a hostile group title makes them Hostile, even
    ///    when they are also in a friendly group;
    /// 3. otherwise a friendly group (`in_friendly_set`: member of a
    ///    friendly group of yours) or friendly title makes them Friendly;
    /// 4. otherwise Unmarked.
    pub fn classify(&self, id: &Uuid, ticked: bool, title: Option<&str>, in_friendly_set: bool) -> Class {
        if !self.enabled {
            return Class::Unmarked;
        }
        if self.hostile.contains(id) {
            return Class::Hostile;
        }
        if ticked {
            return Class::Friendly;
        }
        let title = title.map(folded).filter(|t| !t.is_empty());
        if title.as_ref().is_some_and(|t| self.hostile_titles.contains(t)) {
            return Class::Hostile;
        }
        if in_friendly_set || title.as_ref().is_some_and(|t| self.friendly_titles.contains(t)) {
            return Class::Friendly;
        }
        Class::Unmarked
    }

    /// A resident's stance by name: `ticked` is their tick in the teammates list.
    pub fn stance(&self, id: &Uuid, ticked: bool) -> Stance {
        if self.hostile.contains(id) {
            Stance::Hostile
        } else if ticked {
            Stance::Friendly
        } else {
            Stance::Auto
        }
    }

    pub fn set_custom(&mut self, id: Uuid, mut color: [u8; 4]) {
        if id.is_nil() {
            return;
        }
        color[3] = 255;
        self.custom.insert(id, color);
    }

    pub fn custom_color(&self, id: &Uuid) -> Option<[u8; 4]> {
        if !self.enabled {
            return None;
        }
        self.custom.get(id).copied()
    }

    /// Refuse the entire selection rather than partially changing a stack at capacity.
    pub fn can_mark_hostile(&self, ids: &[Uuid]) -> bool {
        self.hostile.len() + ids.iter().filter(|id| !self.hostile.contains(id)).count() <= MAX_HOSTILE
    }

    /// Sets a resident's stance by name; the friendly tick lives in `recipients`.
    pub fn set_stance(&mut self, recipients: &mut BTreeMap<Uuid, bool>, id: Uuid, stance: Stance) {
        if id.is_nil() {
            return;
        }
        match stance {
            Stance::Auto => {
                self.hostile.remove(&id);
                recipients.remove(&id);
            }
            Stance::Friendly => {
                self.hostile.remove(&id);
                recipients.insert(id, true);
            }
            Stance::Hostile => {
                recipients.remove(&id);
                if self.hostile.len() < MAX_HOSTILE {
                    self.hostile.insert(id);
                }
            }
        }
    }

    pub fn title_stance(&self, title: &str) -> Stance {
        let t = folded(title);
        if self.hostile_titles.contains(&t) {
            Stance::Hostile
        } else if self.friendly_titles.contains(&t) {
            Stance::Friendly
        } else {
            Stance::Auto
        }
    }

    pub fn set_title_stance(&mut self, title: &str, stance: Stance) {
        let t = folded(title);
        if t.is_empty() {
            return;
        }
        self.friendly_titles.remove(&t);
        self.hostile_titles.remove(&t);
        match stance {
            Stance::Auto => {}
            Stance::Friendly if self.friendly_titles.len() < MAX_TITLES => {
                self.friendly_titles.insert(t);
            }
            Stance::Hostile if self.hostile_titles.len() < MAX_TITLES => {
                self.hostile_titles.insert(t);
            }
            _ => {}
        }
    }

    /// Friendly and hostile residents right now, never yourself. `recipients`
    /// is the Sharing teammates list; `nearby` the avatars with their titles.
    /// Residents marked by name stay in even when they are away.
    pub fn resolve(
        &self,
        world: &World,
        recipients: &BTreeMap<Uuid, bool>,
        nearby: impl IntoIterator<Item = (Uuid, Option<String>)>,
    ) -> (BTreeSet<Uuid>, BTreeSet<Uuid>) {
        if !self.enabled {
            return (BTreeSet::new(), BTreeSet::new());
        }
        let members: BTreeSet<Uuid> = self
            .friendly_groups(world.groups.active)
            .iter()
            .filter_map(|g| world.group_data.get(g).filter(|d| d.members_complete))
            .flat_map(|d| d.members.keys().copied())
            .collect();
        let ticked = |id: &Uuid| recipients.get(id).copied().unwrap_or(false);
        let mut friendly = BTreeSet::new();
        let mut hostile = BTreeSet::new();
        let mut seen = BTreeSet::new();
        let named = self
            .hostile
            .iter()
            .chain(recipients.iter().filter(|(_, on)| **on).map(|(id, _)| id));
        let all = nearby
            .into_iter()
            .chain(members.iter().map(|id| (*id, None)))
            .chain(named.map(|id| (*id, None)));
        for (id, title) in all {
            if id == world.agent_id || id.is_nil() {
                continue;
            }
            // A member's title is unknown when only the member list names
            // them; the first sighting (with a title, if nearby) wins.
            if !seen.insert(id) {
                continue;
            }
            match self.classify(&id, ticked(&id), title.as_deref(), members.contains(&id)) {
                Class::Friendly => friendly.insert(id),
                Class::Hostile => hostile.insert(id),
                Class::Unmarked => false,
            };
        }
        (friendly, hostile)
    }

    /// A friendly group's member list has not arrived yet.
    pub fn group_loading(&self, world: &World) -> bool {
        self.enabled
            && self
                .friendly_groups(world.groups.active)
                .iter()
                .any(|g| !world.group_data.get(g).is_some_and(|d| d.members_complete))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn with_titles() -> Sides {
        let mut s = Sides::default();
        s.set_title_stance("Wolves", Stance::Hostile);
        s.set_title_stance("Allies Inc", Stance::Friendly);
        s
    }

    #[test]
    fn a_resident_friendly_by_name_beats_a_hostile_title() {
        let s = with_titles();
        assert_eq!(s.classify(&id(1), true, Some("WOLVES "), false), Class::Friendly);
    }

    #[test]
    fn a_resident_hostile_by_name_beats_the_friendly_worn_group() {
        let mut s = Sides::default();
        let mut rec = BTreeMap::new();
        s.set_stance(&mut rec, id(1), Stance::Hostile);
        assert_eq!(s.classify(&id(1), false, None, true), Class::Hostile);
    }

    #[test]
    fn auto_with_both_group_rules_is_hostile() {
        let s = with_titles();
        assert_eq!(s.classify(&id(1), false, Some("wolves"), true), Class::Hostile);
    }

    #[test]
    fn auto_follows_a_title_alone() {
        let s = with_titles();
        assert_eq!(s.classify(&id(1), false, Some("Wolves"), false), Class::Hostile);
        assert_eq!(s.classify(&id(1), false, Some("allies inc"), false), Class::Friendly);
        assert_eq!(s.classify(&id(1), false, None, true), Class::Friendly);
    }

    #[test]
    fn no_rule_is_unmarked_and_off_is_unmarked() {
        let mut s = with_titles();
        assert_eq!(s.classify(&id(1), false, Some("Other"), false), Class::Unmarked);
        s.enabled = false;
        assert_eq!(s.classify(&id(1), true, None, true), Class::Unmarked);
    }

    #[test]
    fn custom_side_survives_reload_without_becoming_a_teammate() {
        let mut data = serde_json::to_value(Sides::default()).unwrap();
        data["custom"] = serde_json::json!({(id(2).to_string()): [11,22,33,255]});
        data["palette"] = serde_json::json!(vec![[1, 2, 3, 255]; 11]);
        let s: Sides = serde_json::from_value(data).unwrap();
        assert_eq!(s.classify(&id(2), false, None, false), Class::Unmarked);
        assert_eq!(s.classify(&id(2), false, None, true), Class::Friendly);
        let saved = serde_json::to_value(&s).unwrap();
        assert_eq!(saved["custom"][id(2).to_string()], serde_json::json!([11, 22, 33, 255]));
        assert_eq!(saved["palette"].as_array().unwrap().len(), MAX_SWATCHES);
        let mut s = s;
        let mut recipients = BTreeMap::new();
        for stance in [Stance::Friendly, Stance::Hostile, Stance::Auto] {
            s.set_stance(&mut recipients, id(2), stance);
            let before = recipients.clone();
            s.set_custom(id(2), [4, 5, 6, 255]);
            assert_eq!(recipients, before);
            assert_eq!(s.stance(&id(2), recipients.contains_key(&id(2))), stance);
            assert_eq!(s.custom_color(&id(2)), Some([4, 5, 6, 255]));
        }
    }

    #[test]
    fn stances_round_trip() {
        let mut s = Sides::default();
        let mut rec = BTreeMap::new();
        s.set_stance(&mut rec, id(2), Stance::Hostile);
        assert_eq!(s.stance(&id(2), false), Stance::Hostile);
        s.set_stance(&mut rec, id(2), Stance::Friendly);
        assert_eq!(rec.get(&id(2)), Some(&true));
        assert!(s.hostile.is_empty());
        assert_eq!(s.stance(&id(2), true), Stance::Friendly);
        s.set_stance(&mut rec, id(2), Stance::Auto);
        assert!(rec.is_empty() && s.hostile.is_empty());
        s.set_title_stance("Wolves", Stance::Hostile);
        s.set_title_stance("wolves", Stance::Friendly);
        assert_eq!(s.title_stance("WOLVES"), Stance::Friendly);
        assert!(s.hostile_titles.is_empty());
    }

    #[test]
    fn the_worn_group_and_the_picked_groups_are_friendly() {
        let mut s = Sides::default();
        s.groups.insert(id(7));
        assert_eq!(s.friendly_groups(id(5)), BTreeSet::from([id(5), id(7)]));
        s.active_group = false;
        assert_eq!(s.friendly_groups(Uuid::nil()), BTreeSet::from([id(7)]));
    }

    #[test]
    fn old_allies_settings_load() {
        let s: Sides = serde_json::from_str("{}").expect("empty");
        assert_eq!(s, Sides::default());
        let s: Sides = serde_json::from_str(&format!(
            r#"{{"enemies":["{}"],"color":[1,2,3,4],"others":[255,90,90,255],"active_group":false}}"#,
            id(9)
        ))
        .expect("old");
        assert!(s.hostile.contains(&id(9)));
        assert_eq!(s.friendly_color, [1, 2, 3, 4]);
        assert_eq!(s.unmarked_color, Sides::default().unmarked_color, "the old red is hostile now");
        assert!(!s.active_group);
        let s: Sides = serde_json::from_str(r#"{"others":[9,9,9,255]}"#).expect("custom");
        assert_eq!(s.unmarked_color, [9, 9, 9, 255]);
    }

    #[test]
    fn sanitize_bounds_and_folds() {
        let mut s = Sides::default();
        for n in 0..100 {
            s.friendly_titles.insert(format!("T{n}"));
            s.hostile.insert(id(n + 1));
        }
        s.friendly_titles.insert("  ".into());
        s.hostile.insert(Uuid::nil());
        s.sanitize();
        assert_eq!(s.friendly_titles.len(), MAX_TITLES);
        assert!(s.friendly_titles.iter().all(|t| *t == t.to_lowercase()));
        assert!(!s.hostile.contains(&Uuid::nil()));
        assert!(s.hostile.len() <= MAX_HOSTILE);
    }
}
