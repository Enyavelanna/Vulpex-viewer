//! Past combat sessions, read back from the combat logs `journal` wrote:
//! one file a session, one death a line. A worker reads them each time the
//! History page opens, so the frame loop never waits. Nothing leaves this PC.
//!
//! A log keeps no side: a kill of one's own side counts as a kill here,
//! where the scoreboard takes it away.
use super::{RecordedEvent, awards::Award};
use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
    sync::mpsc,
};
use uuid::Uuid;

/// Logs read, the latest first.
const MAX_FILES: usize = 200;
/// Bytes read of one log: hundreds of thousands of deaths.
const MAX_BYTES: u64 = 64 * 1024 * 1024;

/// One resident's totals in a session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Totals {
    pub kills: u32,
    pub deaths: u32,
}

impl Totals {
    /// Kills per death, None without a death.
    pub fn ratio(self) -> Option<f64> {
        (self.deaths > 0).then(|| f64::from(self.kills) / f64::from(self.deaths))
    }
}

/// One log, summed up.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Session {
    pub path: PathBuf,
    /// The first and the last death, as the log dates them (local time).
    pub first: String,
    pub last: String,
    pub mine: Totals,
    /// Everyone but me, the most kills first.
    pub others: Vec<(Uuid, Totals)>,
    /// What I killed with, the most used first.
    pub weapons: Vec<(String, u32)>,
    pub medals: BTreeMap<Award, u32>,
    /// Lines that are no event: a write cut short.
    pub unread: usize,
}

impl Session {
    /// Minutes from the first to the last death.
    pub fn minutes(&self) -> Option<i64> {
        let at = |text| chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S").ok();
        Some((at(&self.last)? - at(&self.first)?).num_minutes().max(0))
    }
}

/// Sums up a log for `me`; None when it holds no death.
fn sum_up(path: PathBuf, log: impl Read, me: Uuid) -> std::io::Result<Option<Session>> {
    let mut session = Session {
        path,
        ..Session::default()
    };
    let mut people: BTreeMap<Uuid, Totals> = BTreeMap::new();
    let mut weapons: BTreeMap<String, u32> = BTreeMap::new();
    for line in BufReader::new(log.take(MAX_BYTES)).split(b'\n') {
        let line = line?;
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let Ok(row) = serde_json::from_slice::<RecordedEvent>(&line) else {
            session.unread += 1;
            continue;
        };
        if session.first.is_empty() {
            session.first.clone_from(&row.timestamp);
        }
        session.last = row.timestamp;
        if let Some(victim) = row.event.victim() {
            people.entry(victim).or_default().deaths += 1;
        }
        if let Some(killer) = row.event.killer() {
            people.entry(killer).or_default().kills += 1;
            if killer == me
                && let Some(weapon) = row.event.weapon.as_deref().map(str::trim).filter(|w| !w.is_empty())
            {
                *weapons.entry(weapon.to_owned()).or_default() += 1;
            }
        }
        if row.event.actor == me {
            for award in row.awards {
                *session.medals.entry(award).or_default() += 1;
            }
        }
    }
    session.mine = people.remove(&me).unwrap_or_default();
    session.others = people.into_iter().collect();
    session
        .others
        .sort_by(|(a, x), (b, y)| (y.kills.cmp(&x.kills)).then(x.deaths.cmp(&y.deaths)).then(a.cmp(b)));
    session.weapons = weapons.into_iter().collect();
    session.weapons.sort_by(|(a, x), (b, y)| y.cmp(x).then_with(|| a.cmp(b)));
    Ok((!session.first.is_empty()).then_some(session))
}

/// The sessions of `folder`, the latest first. A folder not there yet has none.
fn read(folder: &Path, me: Uuid) -> std::io::Result<Vec<Session>> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "jsonl"))
        .collect();
    // their names start with the time they were opened
    paths.sort_unstable_by(|a, b| b.cmp(a));
    paths.truncate(MAX_FILES);
    Ok(paths
        .into_iter()
        .filter_map(|path| {
            std::fs::File::open(&path)
                .and_then(|file| sum_up(path.clone(), file, me))
                .unwrap_or_else(|e| {
                    log::warn!("combat history: {} not read: {e}", path.display());
                    None
                })
        })
        .collect())
}

/// The History page's sessions.
#[derive(Default)]
pub(crate) struct History {
    /// Whose logs were asked for; None: asked again when the page shows.
    asked: Option<(PathBuf, Uuid)>,
    job: Option<mpsc::Receiver<std::io::Result<Vec<Session>>>>,
    pub sessions: Vec<Session>,
    pub failed: bool,
    /// The log whose details show; the latest when it is not there.
    pub selected: Option<PathBuf>,
}

impl History {
    pub fn loading(&self) -> bool {
        self.job.is_some()
    }

    /// The page is not shown, or "Refresh" was pressed: read again next time.
    pub fn forget(&mut self) {
        self.asked = None;
    }

    /// Reads the logs of `folder` for `me` once, and takes what was read.
    pub fn update(&mut self, ctx: &egui::Context, folder: &Path, me: Uuid) {
        if self.asked.as_ref().is_none_or(|(f, id)| f != folder || *id != me) {
            if self.asked.as_ref().is_some_and(|(_, id)| *id != me) {
                self.sessions.clear();
            }
            self.asked = Some((folder.to_owned(), me));
            self.failed = false;
            let (tx, rx) = mpsc::channel();
            let (ctx, folder) = (ctx.clone(), folder.to_owned());
            let spawned = std::thread::Builder::new().name("vulpex-combat-history".into()).spawn(move || {
                let _ = tx.send(read(&folder, me));
                ctx.request_repaint();
            });
            match spawned {
                Ok(_) => self.job = Some(rx),
                Err(e) => {
                    log::warn!("combat history: cannot start the worker: {e}");
                    self.failed = true;
                }
            }
        }
        let Some(job) = &self.job else {
            return;
        };
        match job.try_recv() {
            Ok(Ok(sessions)) => self.sessions = sessions,
            Ok(Err(e)) => {
                log::warn!("combat history: folder not read: {e}");
                self.failed = true;
            }
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => self.failed = true,
        }
        self.job = None;
    }

    /// The session whose details show.
    pub fn shown(&self) -> Option<&Session> {
        self.sessions
            .iter()
            .find(|s| Some(&s.path) == self.selected.as_ref())
            .or(self.sessions.first())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Event, Kind};
    use super::*;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn line(at: &str, actor: u128, target: u128, weapon: Option<&str>, awards: Vec<Award>) -> String {
        let row = RecordedEvent {
            at: std::time::Instant::now(),
            timestamp: format!("2026-12-22 {at}"),
            event: Event {
                actor: id(actor),
                target: id(target),
                kind: Kind::Death,
                damage: None,
                damage_type: None,
                weapon: weapon.map(str::to_owned),
                source: None,
                rezzer: None,
                target_is_avatar: Some(true),
            },
            awards,
        };
        serde_json::to_string(&row).expect("row") + "\n"
    }

    #[test]
    fn a_log_is_summed_up_as_the_scoreboard_counts() {
        let mut text = [
            line("20:00:00", 1, 2, Some("Rifle"), Vec::new()),
            line("20:00:03", 1, 3, Some("Rifle"), vec![Award::Double]),
            line("20:01:00", 1, 2, Some(" Pistol "), Vec::new()),
            line("20:02:00", 2, 1, Some("Knife"), Vec::new()),
            line("20:03:00", 2, 3, None, vec![Award::Double]),
            // a suicide and the environment: deaths, and nobody's kill
            line("20:04:00", 3, 3, None, Vec::new()),
            line("20:12:30", 0, 1, None, Vec::new()),
        ]
        .concat();
        text.push_str("\n{\"timestamp\":\"2026-12-22 20:1");
        let s = sum_up("a.jsonl".into(), text.as_bytes(), id(1)).expect("read").expect("deaths");
        assert_eq!(s.mine, Totals { kills: 3, deaths: 2 });
        assert_eq!(s.mine.ratio(), Some(1.5));
        assert_eq!(
            s.others,
            [(id(2), Totals { kills: 2, deaths: 2 }), (id(3), Totals { kills: 0, deaths: 3 })]
        );
        assert_eq!(s.weapons, [("Rifle".to_owned(), 2), ("Pistol".to_owned(), 1)]);
        assert_eq!(s.medals, BTreeMap::from([(Award::Double, 1)]), "mine only");
        assert_eq!(s.minutes(), Some(12));
        assert_eq!(s.unread, 1, "the line cut short");
    }

    #[test]
    fn a_log_without_a_death_is_no_session() {
        assert_eq!(sum_up("a.jsonl".into(), &b"\n"[..], id(1)).expect("read"), None);
        assert_eq!(Totals::default().ratio(), None);
    }

    #[test]
    fn the_latest_log_comes_first_and_other_files_are_left_alone() {
        let folder = crate::settings::config_dir().join("combat-tests").join(Uuid::new_v4().to_string());
        assert_eq!(read(&folder, id(1)).expect("no folder yet"), Vec::new());
        std::fs::create_dir_all(&folder).expect("folder");
        for (name, text) in [
            ("20261221T190000-a.jsonl", line("19:00:00", 1, 2, None, Vec::new())),
            ("20261222T190000-b.jsonl", line("19:00:00", 2, 1, None, Vec::new())),
            ("20261223T190000-c.jsonl", String::new()),
            ("notes.txt", "mine".into()),
        ] {
            std::fs::write(folder.join(name), text).expect("log");
        }
        let mut history = History {
            sessions: read(&folder, id(1)).expect("read"),
            ..History::default()
        };
        let kills: Vec<u32> = history.sessions.iter().map(|s| s.mine.kills).collect();
        assert_eq!(kills, [0, 1], "the empty log is no session");
        assert_eq!(history.shown(), history.sessions.first());
        history.selected = Some(history.sessions[1].path.clone());
        assert_eq!(history.shown().map(|s| s.mine.kills), Some(1));
    }
}
