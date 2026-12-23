//! The medals' names, switches, sounds and images as a notecard's text, so
//! a set of UUIDs moves from one person (or one account) to another.
//! The text is JSON, as Aurora's other notecards are, and readable: one
//! entry per medal, keyed by a name that never changes.
use super::Settings;
use super::awards::Award;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The longest name a medal can be given.
pub(crate) const NAME_LEN: usize = 32;
const FORMAT: &str = "vulpex-awards";
const VERSION: u8 = 1;
/// The ready-made set the guide offers, as an exported notecard.
const DEFAULT: &str = include_str!("default_awards.json");

/// The key of a medal in the notecard.
fn key(award: Award) -> &'static str {
    match award {
        Award::Double => "double",
        Award::Triple => "triple",
        Award::Quad => "quad",
        Award::Penta => "penta",
        Award::Streak10 => "streak10",
        Award::Streak20 => "streak20",
        Award::Streak30 => "streak30",
        Award::Streak50 => "streak50",
        Award::Revenge => "revenge",
        Award::Domination => "domination",
        Award::Shutdown => "shutdown",
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    format: String,
    version: u8,
    awards: BTreeMap<String, Entry>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct Entry {
    /// Empty: the medal's own name.
    name: String,
    enabled: bool,
    /// A sound UUID, or empty.
    sound: String,
    /// A medal image UUID, or empty.
    image: String,
}

/// What a notecard holds for one medal, checked.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Medal {
    pub award: Award,
    pub name: String,
    pub enabled: bool,
    pub sound: String,
    pub image: String,
}

fn invalid() -> String {
    aurora_i18n::tr!("combat-award-notecard-invalid").into()
}

/// The text of the notecard for the settings' medals.
pub(crate) fn write(cfg: &Settings) -> Result<String, String> {
    let awards = Award::ALL
        .into_iter()
        .map(|award| {
            let slot = award.slot();
            let entry = Entry {
                name: cfg.medal_names.get(slot).map(|n| n.trim().to_owned()).unwrap_or_default(),
                enabled: cfg.medal_enabled.get(slot).copied().unwrap_or(true),
                sound: cfg.announcement_assets.get(slot).map(|s| s.trim().to_owned()).unwrap_or_default(),
                image: cfg.medal_textures.get(slot).map(|s| s.trim().to_owned()).unwrap_or_default(),
            };
            (key(award).to_owned(), entry)
        })
        .collect();
    serde_json::to_string_pretty(&Document {
        format: FORMAT.into(),
        version: VERSION,
        awards,
    })
    .map_err(|_| invalid())
}

fn id_ok(value: &str) -> bool {
    super::asset_id(value) != super::AssetId::Wrong
}

/// The medals a notecard's text holds. The whole text is refused when
/// anything in it is wrong: a half-applied set would be worse than none.
pub(crate) fn read(text: &str) -> Result<Vec<Medal>, String> {
    if text.len() > aurora_net::inventory::notecard::MAX_TEXT_BYTES {
        return Err(invalid());
    }
    let note: Document = serde_json::from_str(text).map_err(|_| invalid())?;
    if note.format != FORMAT || note.version != VERSION {
        return Err(invalid());
    }
    let mut medals = Vec::new();
    for award in Award::ALL {
        let Some(entry) = note.awards.get(key(award)) else { continue };
        let name = entry.name.trim();
        if name.chars().count() > NAME_LEN || name.chars().any(char::is_control) || !id_ok(&entry.sound) || !id_ok(&entry.image) {
            return Err(invalid());
        }
        medals.push(Medal {
            award,
            name: name.to_owned(),
            enabled: entry.enabled,
            sound: entry.sound.trim().to_lowercase(),
            image: entry.image.trim().to_lowercase(),
        });
    }
    if medals.is_empty() {
        return Err(invalid());
    }
    Ok(medals)
}

/// The medals put into the settings. The families' switches and volumes
/// stay as they are: they are a taste, not a set of UUIDs.
pub(crate) fn apply(cfg: &mut Settings, medals: &[Medal]) {
    cfg.migrate_rewards();
    for medal in medals {
        let slot = medal.award.slot();
        cfg.medal_names[slot] = medal.name.clone();
        cfg.medal_enabled[slot] = medal.enabled;
        cfg.announcement_assets[slot] = medal.sound.clone();
        cfg.medal_textures[slot] = medal.image.clone();
    }
}

/// The medals of the ready-made set.
pub(crate) fn default_set() -> Result<Vec<Medal>, String> {
    read(DEFAULT)
}

/// The settings already have the sounds and images of `medals`.
pub(crate) fn in_use(cfg: &Settings, medals: &[Medal]) -> bool {
    let has = |list: &[String], slot: usize, id: &str| list.get(slot).is_some_and(|value| value.trim().eq_ignore_ascii_case(id));
    medals
        .iter()
        .all(|m| has(&cfg.announcement_assets, m.award.slot(), &m.sound) && has(&cfg.medal_textures, m.award.slot(), &m.image))
}

/// The person gave a medal a sound, an image or a name of their own, which
/// `medals` would replace.
pub(crate) fn replaces_own(cfg: &Settings, medals: &[Medal]) -> bool {
    let own = |list: &[String], slot: usize, new: &str| {
        list.get(slot)
            .map(|value| value.trim())
            .is_some_and(|value| !value.is_empty() && !value.eq_ignore_ascii_case(new))
    };
    medals.iter().any(|m| {
        let slot = m.award.slot();
        own(&cfg.announcement_assets, slot, &m.sound) || own(&cfg.medal_textures, slot, &m.image) || own(&cfg.medal_names, slot, &m.name)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ready_made_set_fills_every_medal() {
        let medals = default_set().expect("the set is valid");
        assert_eq!(medals.len(), Award::ALL.len());
        assert!(medals.iter().all(|m| m.enabled && !m.sound.is_empty() && !m.image.is_empty()));
        let mut cfg = Settings::default();
        assert!(!in_use(&cfg, &medals) && !replaces_own(&cfg, &medals), "nothing of one's own yet");
        apply(&mut cfg, &medals);
        assert!(in_use(&cfg, &medals) && !replaces_own(&cfg, &medals));
        cfg.announcement_assets[0] = SOUND.into();
        assert!(
            !in_use(&cfg, &medals) && replaces_own(&cfg, &medals),
            "a sound of one's own is asked about"
        );
        let mut named = Settings::default();
        named.medal_names[3] = "Mine".into();
        assert!(replaces_own(&named, &medals), "a name too");
    }

    const SOUND: &str = "11111111-2222-3333-4444-555555555555";
    const IMAGE: &str = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";

    fn set() -> Settings {
        let mut cfg = Settings::default();
        cfg.medal_names[0] = "Two at once".into();
        cfg.medal_enabled[1] = false;
        cfg.announcement_assets[0] = SOUND.into();
        cfg.medal_textures[10] = format!("  {IMAGE}  ");
        cfg
    }

    #[test]
    fn a_set_survives_the_trip_through_a_notecard() {
        let cfg = set();
        let text = write(&cfg).unwrap();
        let mut other = Settings::default();
        apply(&mut other, &read(&text).unwrap());
        assert_eq!(other.medal_names, cfg.medal_names);
        assert_eq!(other.medal_enabled, cfg.medal_enabled);
        assert_eq!(other.announcement_assets, cfg.announcement_assets);
        // the spaces a paste left do not travel
        assert_eq!(other.medal_textures[10], IMAGE);
    }

    #[test]
    fn the_text_names_every_medal_and_reads_like_a_list() {
        let text = write(&Settings::default()).unwrap();
        for award in Award::ALL {
            assert!(text.contains(&format!("\"{}\"", key(award))), "{award:?}");
        }
        assert!(text.contains("vulpex-awards"));
    }

    #[test]
    fn a_wrong_notecard_is_refused_whole() {
        let ok = write(&set()).unwrap();
        assert!(read(&ok).is_ok());
        // someone else's notecard, a future version, nothing, text that is no JSON
        assert!(read(&ok.replace("vulpex-awards", "something-else")).is_err());
        assert!(read(&ok.replace("\"version\": 1", "\"version\": 2")).is_err());
        assert!(read("{\"format\":\"vulpex-awards\",\"version\":1,\"awards\":{}}").is_err());
        assert!(read("hello").is_err());
        // one wrong id spoils the lot, and so does the nil one
        assert!(read(&ok.replace(SOUND, "not-an-id")).is_err());
        assert!(read(&ok.replace(SOUND, "00000000-0000-0000-0000-000000000000")).is_err());
        // a name too long, or with a control character
        assert!(read(&ok.replace("Two at once", &"x".repeat(NAME_LEN + 1))).is_err());
        assert!(read(&ok.replace("Two at once", "a\\u0007b")).is_err());
        // too big
        assert!(read(&" ".repeat(aurora_net::inventory::notecard::MAX_TEXT_BYTES + 1)).is_err());
    }

    #[test]
    fn a_notecard_with_a_few_medals_leaves_the_others_alone() {
        let mut cfg = set();
        let before = cfg.clone();
        let text = format!(
            "{{\"format\":\"vulpex-awards\",\"version\":1,\"awards\":{{\"penta\":{{\"name\":\"Five\",\"enabled\":true,\"sound\":\"{SOUND}\"}}}}}}"
        );
        apply(&mut cfg, &read(&text).unwrap());
        assert_eq!(cfg.medal_names[3], "Five");
        assert_eq!(cfg.announcement_assets[3], SOUND);
        assert_eq!(cfg.medal_textures[3], "");
        assert_eq!(cfg.medal_names[0], before.medal_names[0]);
        assert_eq!(cfg.medal_textures[10], before.medal_textures[10]);
    }
}
