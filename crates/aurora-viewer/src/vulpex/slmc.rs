//! SLMC activity: the combat regions of the SLMC armies, the busiest first,
//! like the in-world SLMC boards.
//!
//! A board keeps two lists in its experience's key-value store:
//! `SLMC-Regions` (army, region, colour index, three by three) and
//! `SLMC-board` (traffic, army, region, colour index, landing point, Unix
//! time, six by six), which each board updates for its own region. A viewer
//! cannot read that store, and nobody but one operator should need a board:
//! one board on the grid carries a reader script beside the
//! board script (every script of a prim hears its key-value replies) and
//! posts both lists to the SLMC relay, a Cloudflare Worker kept outside
//! this repository. While the window is open, the viewer asks the relay
//! every two minutes on a worker thread ([`Relay`]) and keeps what it read
//! (`Settings`).
//!
//! The people on each region are read from the world map wherever the
//! person is, as the Region Tracker reads them
//! (`world::region_tracker::status`, the map's agent locations asked at most
//! once a minute a region); the board's own count stands in until the map
//! answers. The colours are the board's: the region's colour (normal,
//! neutral, continent), its dark shade once nobody is there, and the safe
//! land and restricted colours the region's board wrote, which only a
//! script on the region can tell.

use crate::world::World;
use crate::world::region_tracker::{RegionState, status};
use serde::{Deserialize, Serialize};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How often the open window asks the relay: the reader posts at most this
/// often too, which keeps the Worker within the free plan's daily KV writes.
pub(crate) const RELAY_PERIOD: Duration = Duration::from_secs(120);

/// The largest answer read from the relay.
const RELAY_MAX_BYTES: usize = 64 * 1024;

/// The board's landing point when its list gives none.
pub(crate) const LANDING: [f32; 3] = [128.0, 128.0, 10.0];

/// A region's own colour in `SLMC-Regions`: the board's index 0, 4 or 6.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Kind {
    #[default]
    Normal,
    Neutral,
    Continent,
}

impl Kind {
    /// The board's colour table: 4 and 5 are neutral, 6 and 7 continent.
    fn from_index(index: i64) -> Self {
        match index {
            4 | 5 => Kind::Neutral,
            6 | 7 => Kind::Continent,
            _ => Kind::Normal,
        }
    }
}

/// What the region's board read from its landing parcel: its colour 1
/// (no damage) or 2 (access list).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Parcel {
    #[default]
    Combat,
    Safe,
    Restricted,
}

fn default_landing() -> [f32; 3] {
    LANDING
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Region {
    pub army: String,
    pub region: String,
    #[serde(default)]
    pub kind: Kind,
    #[serde(default = "default_landing")]
    pub landing: [f32; 3],
    #[serde(default)]
    pub parcel: Parcel,
    /// The people the region's board counted, and when (Unix time); None
    /// before its board wrote.
    #[serde(default)]
    pub board_count: Option<(u32, i64)>,
}

impl Region {
    fn new(army: &str, region: &str, kind: Kind) -> Self {
        Self {
            army: army.to_owned(),
            region: region.to_owned(),
            kind,
            landing: LANDING,
            parcel: Parcel::Combat,
            board_count: None,
        }
    }
}

/// One line of `SLMC-board`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BoardEntry {
    pub traffic: u32,
    pub army: String,
    pub region: String,
    pub color: u8,
    pub landing: [f32; 3],
    pub unix: i64,
}

/// Vulpex's share of `settings.json` for this window.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    /// The regions as the reader last sent them.
    pub regions: Vec<Region>,
    /// When the reader last sent a list (Unix time); 0: never.
    pub updated: i64,
}

impl Settings {
    /// The regions in use: the demo's (`AURORA_DEMO_SLMC`) or the reader's.
    pub(crate) fn current(&self) -> std::borrow::Cow<'_, [Region]> {
        match demo_regions() {
            Some(demo) => std::borrow::Cow::Owned(demo),
            None => std::borrow::Cow::Borrowed(&self.regions),
        }
    }

    /// A list the reader sent. True when the settings changed.
    pub(crate) fn receive(&mut self, value: &str, now: i64) -> bool {
        let before = self.clone();
        match parse(value) {
            Some(List::Regions(list)) => self.set_regions(list),
            Some(List::Board(entries)) => self.set_board(&entries),
            None => {
                log::warn!("SLMC: a list from the reader could not be read ({} characters)", value.len());
                return false;
            }
        }
        self.updated = now;
        *self != before
    }

    /// The relay's answer: its regions list (the master list), then its
    /// board lines merged in. True when the settings changed; an empty or
    /// unreadable answer, or one not newer than what is kept, changes
    /// nothing.
    pub(crate) fn apply_relay(&mut self, relayed: &Relayed) -> bool {
        if relayed.updated <= self.updated {
            return false;
        }
        let before = self.clone();
        for value in [&relayed.regions, &relayed.board] {
            if !value.trim().is_empty() {
                // a list read sets `updated` to the relay's time
                self.receive(value, relayed.updated);
            }
        }
        *self != before
    }

    /// `SLMC-Regions`: the regions now listed, each keeping what the board
    /// told of it.
    fn set_regions(&mut self, list: Vec<Region>) {
        let old = std::mem::take(&mut self.regions);
        self.regions = list
            .into_iter()
            .map(|mut r| {
                if let Some(o) = old.iter().find(|o| o.region.eq_ignore_ascii_case(&r.region)) {
                    r.landing = o.landing;
                    r.parcel = o.parcel;
                    r.board_count = o.board_count;
                }
                r
            })
            .collect();
    }

    /// `SLMC-board`: each region's landing point, parcel and count. A
    /// region the regions' list has not named yet is added with it.
    fn set_board(&mut self, entries: &[BoardEntry]) {
        for e in entries {
            let index = match self.regions.iter().position(|r| r.region.eq_ignore_ascii_case(&e.region)) {
                Some(i) => i,
                None => {
                    self.regions
                        .push(Region::new(&e.army, &e.region, Kind::from_index(i64::from(e.color))));
                    self.regions.len() - 1
                }
            };
            let r = &mut self.regions[index];
            r.landing = e.landing;
            r.parcel = match e.color {
                1 => Parcel::Safe,
                2 => Parcel::Restricted,
                _ => Parcel::Combat,
            };
            r.board_count = Some((e.traffic, e.unix));
        }
    }
}

/// `AURORA_DEMO_SLMC` opens the window at start; any value but `relay`
/// also replaces the list with the demo's (`relay`: the relay's, live).
pub(crate) fn demo_open() -> bool {
    std::env::var_os("AURORA_DEMO_SLMC").is_some()
}

/// The demo's list is in use (`AURORA_DEMO_SLMC`, not `relay`).
pub(crate) fn demo_list() -> bool {
    std::env::var_os("AURORA_DEMO_SLMC").is_some_and(|v| v != "relay")
}

/// `AURORA_DEMO_SLMC`: armies on the demo's regions and one region that
/// does not exist; never saved.
fn demo_regions() -> Option<Vec<Region>> {
    if !demo_list() {
        return None;
    }
    let mut list = vec![
        Region::new("Copper Legion", aurora_i18n::tr!("common-aurora-demo"), Kind::Normal),
        Region::new("Lagoon Watch", aurora_i18n::tr!("common-boreal-lagoon"), Kind::Continent),
        Region::new("Northern Guard", "Nordheim", Kind::Neutral),
        Region::new("Pine Rangers", aurora_i18n::tr!("common-pine-grove"), Kind::Normal),
        Region::new("Sandbox Raiders", aurora_i18n::tr!("common-sandbox"), Kind::Continent),
        Region::new("Lost Company", "Nowhere Fields", Kind::Normal),
    ];
    list[3].parcel = Parcel::Safe;
    list[5].board_count = Some((2, 0));
    Some(list)
}

/// The fields of a list as `llCSV2List` reads them: split on commas
/// outside `<…>`, each trimmed.
fn fields(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0u32;
    let mut start = 0;
    for (i, c) in text.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                out.push(text[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(text[start..].trim());
    out
}

fn vector(text: &str) -> Option<[f32; 3]> {
    let inner = text.strip_prefix('<')?.strip_suffix('>')?;
    let v: Vec<f32> = inner.split(',').map(|s| s.trim().parse::<f32>()).collect::<Result<_, _>>().ok()?;
    let [x, y, z] = v[..] else {
        return None;
    };
    (x.is_finite() && y.is_finite() && z.is_finite()).then_some([x, y, z])
}

fn color(text: &str) -> Option<u8> {
    text.parse::<u8>().ok().filter(|c| *c < 8)
}

#[derive(Debug, PartialEq)]
pub(crate) enum List {
    Regions(Vec<Region>),
    Board(Vec<BoardEntry>),
}

/// A list the reader sent: the board's (it carries landing points) or the
/// regions'. The board's list is read by its shape, six fields at a time
/// wherever they line up, so a line written out of step is skipped and not
/// the rest.
pub(crate) fn parse(text: &str) -> Option<List> {
    let f = fields(text);
    if f.iter().any(|s| s.starts_with('<')) {
        let mut entries = Vec::new();
        let mut i = 0;
        while i + 6 <= f.len() {
            let w = &f[i..i + 6];
            let entry = (|| {
                Some(BoardEntry {
                    traffic: w[0].parse().ok()?,
                    army: Some(w[1]).filter(|s| !s.is_empty())?.to_owned(),
                    region: Some(w[2]).filter(|s| !s.is_empty())?.to_owned(),
                    color: color(w[3])?,
                    landing: vector(w[4])?,
                    unix: w[5].parse().ok()?,
                })
            })();
            match entry {
                Some(e) => {
                    entries.push(e);
                    i += 6;
                }
                None => i += 1,
            }
        }
        return (!entries.is_empty()).then_some(List::Board(entries));
    }
    let f: Vec<&str> = f.into_iter().skip_while(|s| s.is_empty()).collect();
    let mut regions: Vec<Region> = Vec::new();
    let mut i = 0;
    while i + 3 <= f.len() {
        let (army, region, index) = (f[i], f[i + 1], f[i + 2]);
        match color(index) {
            Some(c) if !army.is_empty() && !region.is_empty() => {
                if !regions.iter().any(|r| r.region.eq_ignore_ascii_case(region)) {
                    regions.push(Region::new(army, region, Kind::from_index(i64::from(c))));
                }
                i += 3;
            }
            _ => i += 1,
        }
    }
    (!regions.is_empty()).then_some(List::Regions(regions))
}

/// The relay's answer (`GET /slmc`): the raw values of the two lists, and
/// when the relay last took a post (Unix time; 0: never).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub(crate) struct Relayed {
    pub regions: String,
    pub board: String,
    pub updated: i64,
}

/// The relay's address: `AURORA_SLMC_RELAY` for a test, else the build's
/// (`vulpex_brand::links::SLMC_RELAY`); None when there is none or it is
/// not one Vulpex asks (https, or plain http to this PC for a local test).
pub(crate) fn relay_url() -> Option<String> {
    let value = std::env::var("AURORA_SLMC_RELAY")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| vulpex_brand::links::SLMC_RELAY.to_owned());
    usable_relay(value.trim()).then(|| value.trim().to_owned())
}

fn usable_relay(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return false;
    };
    match parsed.scheme() {
        "https" => parsed.host_str().is_some(),
        "http" => matches!(parsed.host_str(), Some("127.0.0.1" | "localhost" | "[::1]")),
        _ => false,
    }
}

/// The relay's answer, read; None when it is not one.
pub(crate) fn read_relay(bytes: &[u8]) -> Option<Relayed> {
    if bytes.len() > RELAY_MAX_BYTES {
        return None;
    }
    serde_json::from_slice::<Relayed>(bytes).ok()
}

/// The window's requests to the relay: one at a time, on a worker thread,
/// every [`RELAY_PERIOD`] while the window is open.
#[derive(Default)]
pub(crate) struct Relay {
    pending: Option<mpsc::Receiver<Option<Relayed>>>,
    /// When the last request was sent; None: ask at once.
    asked: Option<Instant>,
    /// The last request failed (network, answer not readable).
    pub failed: bool,
}

impl Relay {
    /// Called each frame while the window is open: an answer that arrived,
    /// and a new request once the period is over.
    pub(crate) fn poll(&mut self, url: &str) -> Option<Relayed> {
        let mut answer = None;
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(result) => {
                    self.failed = result.is_none();
                    answer = result;
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Empty) => return None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.failed = true;
                    self.pending = None;
                }
            }
        }
        if self.asked.is_none_or(|at| at.elapsed() >= RELAY_PERIOD) {
            self.asked = Some(Instant::now());
            let (tx, rx) = mpsc::channel();
            let url = url.to_owned();
            let spawned = std::thread::Builder::new().name("slmc-relay".into()).spawn(move || {
                let _ = tx.send(fetch(&url));
            });
            match spawned {
                Ok(_) => self.pending = Some(rx),
                Err(e) => {
                    log::warn!("SLMC relay: no worker thread: {e}");
                    self.failed = true;
                }
            }
        }
        answer
    }

    /// The window closed: the next opening asks at once.
    pub(crate) fn closed(&mut self) {
        self.asked = None;
    }
}

/// One request to the relay, on the worker thread.
fn fetch(url: &str) -> Option<Relayed> {
    let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            log::warn!("SLMC relay: no runtime: {e}");
            return None;
        }
    };
    let https = url.starts_with("https://");
    runtime.block_on(async {
        let client = aurora_proxy::http_client(|b| {
            b.user_agent(aurora_version::user_agent())
                .https_only(https)
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(20))
        })
        .map_err(|e| log::warn!("SLMC relay: no HTTP client: {e}"))
        .ok()?;
        let mut response = client
            .get(url)
            .send()
            .await
            .map_err(|e| log::warn!("SLMC relay: request failed: {e}"))
            .ok()?;
        if !response.status().is_success() {
            log::warn!("SLMC relay: answered {}", response.status());
            return None;
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.ok()? {
            if bytes.len() + chunk.len() > RELAY_MAX_BYTES {
                log::warn!("SLMC relay: answer too large");
                return None;
            }
            bytes.extend_from_slice(&chunk);
        }
        let read = read_relay(&bytes);
        if read.is_none() {
            log::warn!("SLMC relay: answer not readable ({} bytes)", bytes.len());
        }
        read
    })
}

/// How a row is drawn: the board's colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shade {
    /// White (0).
    Normal,
    /// Green (1): no damage at the landing point.
    Safe,
    /// Red (2): an access list at the landing point.
    Restricted,
    /// Grey (3): a normal region with nobody on it.
    Empty,
    /// Light blue (4).
    Neutral,
    /// Dark blue (5).
    NeutralEmpty,
    /// Orange (6).
    Continent,
    /// Dark orange (7).
    ContinentEmpty,
}

/// One line of the window.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub region: Region,
    /// The people there; None until the map or the board told.
    pub count: Option<u32>,
    /// False while the count is the board's, not the map's.
    pub live: bool,
    pub down: bool,
}

impl Row {
    /// The board's colour rule: restricted, else safe, else the region's
    /// colour, dark when nobody is there.
    pub(crate) fn shade(&self) -> Shade {
        match self.region.parcel {
            Parcel::Restricted => return Shade::Restricted,
            Parcel::Safe => return Shade::Safe,
            Parcel::Combat => {}
        }
        let empty = self.down || self.count == Some(0);
        match (self.region.kind, empty) {
            (Kind::Normal, false) => Shade::Normal,
            (Kind::Normal, true) => Shade::Empty,
            (Kind::Neutral, false) => Shade::Neutral,
            (Kind::Neutral, true) => Shade::NeutralEmpty,
            (Kind::Continent, false) => Shade::Continent,
            (Kind::Continent, true) => Shade::ContinentEmpty,
        }
    }
}

/// Every region asked by name and a known one's people, each at most once
/// a minute (the map's own throttle), as the Region Tracker asks.
pub(crate) fn refresh(world: &mut World, regions: &[Region]) {
    for r in regions {
        world.map.want_named_region(&r.region);
        if let Some(key) = world.map.region_by_name(&r.region) {
            world.map.want_agents(key);
        }
    }
}

/// The lines of the window, the busiest first as on the board.
pub(crate) fn rows(world: &World, regions: &[Region]) -> Vec<Row> {
    let own = world.main_origin().map(|(x, y)| (x / 256, y / 256));
    let mut rows: Vec<Row> = regions
        .iter()
        .map(|r| {
            let s = status(&world.map, &r.region, own);
            let board = r.board_count.map(|(n, _)| n);
            let (count, live) = match (s.state, s.agents) {
                (RegionState::Down, _) => (Some(0), true),
                (RegionState::Online, Some(n)) => (Some(n), true),
                _ => (board, false),
            };
            Row {
                region: r.clone(),
                count,
                live,
                down: s.state == RegionState::Down,
            }
        })
        .collect();
    sort(&mut rows);
    rows
}

/// The most people first; a count not known goes last; equal counts keep
/// the list's order.
fn sort(rows: &mut [Row]) {
    rows.sort_by(|a, b| match (a.count, b.count) {
        (Some(x), Some(y)) => y.cmp(&x),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(kind: Kind, parcel: Parcel, count: Option<u32>, down: bool) -> Row {
        let mut region = Region::new("a", "a", kind);
        region.parcel = parcel;
        Row {
            region,
            count,
            live: true,
            down,
        }
    }

    #[test]
    fn the_regions_list_is_read_three_by_three_with_its_colour() {
        let Some(List::Regions(list)) = parse("Ash Company., Alpha, 6, Harbor Watch., Beta, 4, TPC, Gamma, 0") else {
            panic!("a regions list");
        };
        assert_eq!(
            list.iter()
                .map(|r| (r.army.as_str(), r.region.as_str(), r.kind))
                .collect::<Vec<_>>(),
            [
                ("Ash Company.", "Alpha", Kind::Continent),
                ("Harbor Watch.", "Beta", Kind::Neutral),
                ("TPC", "Gamma", Kind::Normal),
            ]
        );
        // a leading empty field, a stray one, a region named twice
        let Some(List::Regions(list)) = parse(",A, R1, 0, junk, B, R2, 4, C, r1, 6") else {
            panic!("a regions list");
        };
        assert_eq!(list.iter().map(|r| r.region.as_str()).collect::<Vec<_>>(), ["R1", "R2"]);
        assert_eq!(parse(""), None);
        assert_eq!(parse("no list here"), None);
    }

    #[test]
    fn the_board_list_keeps_its_landing_points_and_skips_a_line_out_of_step() {
        let text = "4, Ash Company., Alpha, 6, <100, 50, 22>, 1764950000, \
                    garbage, 2, Iron Order, Delta, 1, <128.000000, 128.000000, 10.000000>, 1764950100";
        let Some(List::Board(entries)) = parse(text) else {
            panic!("a board list");
        };
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].traffic, 4);
        assert_eq!(entries[0].landing, [100.0, 50.0, 22.0]);
        assert_eq!(entries[1].region, "Delta");
        assert_eq!(entries[1].color, 1);
        assert_eq!(entries[1].unix, 1_764_950_100);
    }

    /// The shape a live board's `SLMC-board` reply has (names made up):
    /// punctuation and brackets in army names, a landing point written
    /// without decimals, and many lines in one reply.
    #[test]
    fn a_live_board_reply_is_read_whole() {
        let text = "3, Copper Legion- Prime [New], Region A, 0, <11,14,26>, 1796496753, \
                    3, Red Wing., Region B, 6, <128.000000, 128.000000, 10.000000>, 1796496772, \
                    2, - The Grand Union -, Region C, 0, <128.000000, 128.000000, 10.000000>, 1796496724, \
                    0, - // S T O R M, Region D, 6, <128.000000, 128.000000, 10.000000>, 1796496049, \
                    0, Watch., Region E, 4, <128.000000, 128.000000, 10.000000>, 1796495205, \
                    0, [Iron-Order], Region F, 0, <247.000000, 234.000000, 29.000000>, 1796495127";
        let Some(List::Board(entries)) = parse(text) else {
            panic!("a board list");
        };
        assert_eq!(entries.len(), 6);
        assert_eq!(entries[0].army, "Copper Legion- Prime [New]");
        assert_eq!(entries[0].landing, [11.0, 14.0, 26.0]);
        assert_eq!(entries[3].army, "- // S T O R M");
        assert_eq!(entries[5].army, "[Iron-Order]");
        assert_eq!(entries[5].landing, [247.0, 234.0, 29.0]);
        let mut s = Settings::default();
        assert!(s.receive(text, 1));
        assert_eq!(s.regions.len(), 6);
        assert_eq!(s.regions[1].kind, Kind::Continent);
        assert_eq!(s.regions[4].kind, Kind::Neutral);
        assert_eq!(s.regions[0].board_count, Some((3, 1_796_496_753)));
    }

    #[test]
    fn the_board_completes_the_regions_and_a_new_regions_list_keeps_it() {
        let mut s = Settings::default();
        assert!(s.receive("A, Alpha, 0, B, Beta, 4", 10));
        assert!(s.receive("3, A, alpha, 2, <1, 2, 3>, 99, 1, C, Gamma, 6, <128,128,10>, 98", 11));
        assert_eq!(s.regions.len(), 3, "Gamma comes from the board");
        assert_eq!(s.regions[0].parcel, Parcel::Restricted);
        assert_eq!(s.regions[0].landing, [1.0, 2.0, 3.0]);
        assert_eq!(s.regions[0].board_count, Some((3, 99)));
        assert_eq!(s.regions[2].kind, Kind::Continent);
        // the next regions list drops Gamma and keeps Alpha's board data
        assert!(s.receive("A, Alpha, 0, B, Beta, 4", 12));
        assert_eq!(s.regions.len(), 2);
        assert_eq!(s.regions[0].landing, [1.0, 2.0, 3.0]);
        assert_eq!(s.updated, 12);
        // the same list again changes nothing but the time
        let before = s.regions.clone();
        s.receive("A, Alpha, 0, B, Beta, 4", 13);
        assert_eq!(s.regions, before);
        assert!(!s.receive("unreadable", 14));
        assert_eq!(s.updated, 13);
    }

    #[test]
    fn shades_follow_the_boards_colour_rule() {
        assert_eq!(row(Kind::Normal, Parcel::Combat, Some(3), false).shade(), Shade::Normal);
        assert_eq!(row(Kind::Normal, Parcel::Combat, Some(0), false).shade(), Shade::Empty);
        assert_eq!(row(Kind::Neutral, Parcel::Combat, Some(1), false).shade(), Shade::Neutral);
        assert_eq!(row(Kind::Neutral, Parcel::Combat, Some(0), true).shade(), Shade::NeutralEmpty);
        assert_eq!(row(Kind::Continent, Parcel::Combat, Some(2), false).shade(), Shade::Continent);
        assert_eq!(row(Kind::Continent, Parcel::Combat, Some(0), false).shade(), Shade::ContinentEmpty);
        assert_eq!(row(Kind::Continent, Parcel::Safe, Some(0), false).shade(), Shade::Safe);
        assert_eq!(row(Kind::Normal, Parcel::Restricted, Some(5), false).shade(), Shade::Restricted);
        assert_eq!(row(Kind::Normal, Parcel::Combat, None, false).shade(), Shade::Normal);
    }

    #[test]
    fn the_busiest_come_first_and_unknown_counts_last_in_list_order() {
        let mut rows: Vec<Row> = [None, Some(2), Some(0), Some(4), Some(2)]
            .into_iter()
            .enumerate()
            .map(|(i, c)| {
                let mut r = row(Kind::Normal, Parcel::Combat, c, false);
                r.region.army = i.to_string();
                r
            })
            .collect();
        sort(&mut rows);
        let armies: Vec<_> = rows.iter().map(|r| r.region.army.as_str()).collect();
        assert_eq!(armies, ["3", "1", "4", "2", "0"]);
    }

    #[test]
    fn saved_regions_read_back_and_older_fields_default() {
        let mut s = Settings::default();
        s.receive("A, Alpha, 6", 5);
        let json = serde_json::to_string(&s).expect("serialize");
        assert_eq!(serde_json::from_str::<Settings>(&json).expect("read back"), s);
        let short: Region = serde_json::from_str(r#"{"army":"A","region":"B"}"#).expect("short region");
        assert_eq!(short.landing, LANDING);
        assert_eq!(short.parcel, Parcel::Combat);
        assert_eq!(serde_json::from_str::<Settings>("{}").expect("empty"), Settings::default());
    }

    #[test]
    fn refresh_asks_each_region_by_name() {
        let mut world = World::new(std::sync::Arc::new(crate::scene::avatar::AvatarLibrary::load()));
        let list = vec![
            Region::new("A", "Alpha Region", Kind::Normal),
            Region::new("B", "Beta Region", Kind::Neutral),
        ];
        refresh(&mut world, &list);
        let names: Vec<_> = world
            .map
            .take_commands()
            .into_iter()
            .filter_map(|c| match c {
                aurora_net::NetCommand::MapNameRequest { name } => Some(name),
                _ => None,
            })
            .collect();
        assert_eq!(names, ["alpha region", "beta region"]);
    }

    #[test]
    fn the_relays_answer_is_read_and_applied_once() {
        let body = br#"{"regions":"A, Alpha, 0, B, Beta, 4","board":"3, A, alpha, 2, <1,2,3>, 99","updated":500}"#;
        let relayed = read_relay(body).expect("a relay answer");
        assert_eq!(relayed.updated, 500);
        let mut s = Settings::default();
        assert!(s.apply_relay(&relayed));
        assert_eq!(s.updated, 500);
        assert_eq!(s.regions.len(), 2);
        assert_eq!(s.regions[0].parcel, Parcel::Restricted);
        assert_eq!(s.regions[0].board_count, Some((3, 99)));
        // the same answer again, or an older one, changes nothing
        assert!(!s.apply_relay(&relayed));
        assert!(!s.apply_relay(&Relayed {
            updated: 400,
            ..relayed.clone()
        }));
        // a short board list keeps the regions it leaves out
        let later = Relayed {
            board: "1, B, Beta, 4, <128,128,10>, 600".into(),
            updated: 600,
            ..relayed
        };
        assert!(s.apply_relay(&later));
        assert_eq!(s.regions.len(), 2);
        assert_eq!(s.regions[0].board_count, Some((3, 99)));
        assert_eq!(s.regions[1].board_count, Some((1, 600)));
    }

    #[test]
    fn an_empty_or_unreadable_relay_answer_changes_nothing() {
        let mut s = Settings::default();
        let empty = read_relay(br#"{"regions":"","board":"","updated":0}"#).expect("an empty answer");
        assert!(!s.apply_relay(&empty));
        assert!(!s.apply_relay(&Relayed {
            regions: "no list here".into(),
            board: String::new(),
            updated: 10,
        }));
        assert_eq!(s, Settings::default());
        assert_eq!(read_relay(b"not json"), None);
        assert_eq!(read_relay(&vec![b' '; RELAY_MAX_BYTES + 1]), None);
    }

    #[test]
    fn only_https_or_a_local_test_relay_is_asked() {
        assert!(usable_relay("https://relay.example/slmc"));
        assert!(usable_relay("http://127.0.0.1:8787/slmc"));
        assert!(usable_relay("http://localhost:8787/slmc"));
        assert!(!usable_relay("http://relay.example/slmc"));
        assert!(!usable_relay("ftp://relay.example/slmc"));
        assert!(!usable_relay(""));
        assert!(usable_relay(vulpex_brand::links::SLMC_RELAY));
    }
}
