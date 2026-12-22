//! The session scoreboard as a file the person keeps: a CSV for a
//! spreadsheet, or a PNG to share. Everything is copied when the button is
//! pressed, then a worker asks where to save, makes the file and writes it,
//! so the frame loop never waits and later deaths do not change the file.
//! Nothing leaves this PC.
use std::{fmt::Write as _, path::PathBuf, sync::mpsc};

use aurora_i18n::tr;
use uuid::Uuid;

use super::{
    State,
    export::{self, esc, rgb},
    scoreboard,
};
use crate::{theme::Palette, world::World};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
    Csv,
    Png,
}

impl Format {
    fn extension(self) -> &'static str {
        match self {
            Format::Csv => "csv",
            Format::Png => "png",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Format::Csv => "CSV",
            Format::Png => "PNG",
        }
    }
}

/// What the scoreboard's card asks of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Request {
    Reset,
    Save(Format),
}

/// How a save ended.
enum Outcome {
    Saved(PathBuf),
    Failed,
    Cancelled,
}

/// The scoreboard's buttons in the Combat window.
#[derive(Default)]
pub(crate) struct Panel {
    /// Residents in the table this frame.
    pub(crate) rows: usize,
    /// "Reset" was pressed: its confirmation is open.
    pub(crate) confirm: bool,
    /// The demo keeps the card in view: it sits below the fold.
    pub(crate) reveal: bool,
    pub(crate) request: Option<Request>,
    /// The last save's message, and whether it went well.
    pub(crate) note: Option<(String, bool)>,
    job: Option<mpsc::Receiver<Outcome>>,
}

impl Panel {
    /// A file is being made: one at a time.
    pub(crate) fn busy(&self) -> bool {
        self.job.is_some()
    }

    /// Saves `sheet` on a worker, at `path` or where the person says.
    pub(crate) fn save(&mut self, ctx: &egui::Context, sheet: Sheet, format: Format, path: Option<PathBuf>) {
        if self.busy() {
            return;
        }
        self.note = None;
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new().name("vulpex-scoreboard-export".into()).spawn(move || {
            let path = path.or_else(|| {
                rfd::FileDialog::new()
                    .set_title(tr!("combat-scoreboard-save-title"))
                    .set_file_name(sheet.file_name(format))
                    .add_filter(format.name(), &[format.extension()])
                    .save_file()
            });
            let _ = tx.send(path.map_or(Outcome::Cancelled, |path| sheet.write(format, path)));
            ctx.request_repaint();
        });
        match spawned {
            Ok(_) => self.job = Some(rx),
            Err(e) => {
                log::warn!("scoreboard export: cannot start the worker: {e}");
                self.note = Some((tr!("combat-editor-file-failed").to_owned(), false));
            }
        }
    }

    /// Takes the worker's word once the file is written (or not).
    pub(crate) fn poll(&mut self) {
        let Some(job) = &self.job else {
            return;
        };
        let outcome = match job.try_recv() {
            Ok(outcome) => outcome,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Outcome::Failed,
        };
        self.job = None;
        self.note = match outcome {
            Outcome::Saved(path) => {
                let name = path.display().to_string();
                Some((tr!("combat-editor-file-saved", name = name).to_owned(), true))
            }
            Outcome::Failed => Some((tr!("combat-editor-file-failed").to_owned(), false)),
            Outcome::Cancelled => None,
        };
    }
}

/// One resident of the file.
struct Line {
    id: Uuid,
    mine: bool,
    name: String,
    /// Less the kills of the resident's own side, as on the table.
    kills: i64,
    team_kills: u32,
    deaths: u32,
    ratio: Option<f64>,
    streak: u64,
    weapon: String,
}

struct Side {
    /// The side in the CSV: the same in every language and whatever its
    /// name, so files of several people add up.
    key: &'static str,
    label: String,
    color: [u8; 4],
    lines: Vec<Line>,
}

/// The picture's colours, from the theme.
struct Look {
    ground: [u8; 4],
    ink: [u8; 4],
    muted: [u8; 4],
    accent: [u8; 4],
    warn: [u8; 4],
}

/// The picture's words, in the person's language.
struct Words {
    title: &'static str,
    heads: [&'static str; 3],
    total: &'static str,
}

/// The table as it stood when the button was pressed.
pub(crate) struct Sheet {
    region: String,
    when: chrono::DateTime<chrono::Local>,
    sides: [Side; 2],
    look: Look,
    words: Words,
}

impl Sheet {
    pub(crate) fn new(world: &World, state: &State, cfg: &super::Settings, tactical: &super::tactical::Settings, p: &Palette) -> Self {
        let me = world.agent_id;
        let lines = |rows: Vec<scoreboard::Score>| {
            rows.into_iter()
                .map(|score| Line {
                    id: score.row.id,
                    mine: score.row.id == me,
                    // "You" would name whoever opens the file
                    name: if score.row.id == me {
                        world.own_name()
                    } else {
                        world.social.display_name_of(&score.row.id)
                    },
                    kills: score.kills,
                    team_kills: score.team_kills,
                    deaths: score.row.deaths,
                    ratio: score.ratio(),
                    streak: scoreboard::streak(state, me, &score),
                    weapon: score.row.last_weapon.clone().unwrap_or_default(),
                })
                .collect()
        };
        let [ours, theirs] = state.scoreboard.by_side(world, tactical);
        let [friendly, hostile] = cfg.scoreboard_names();
        Self {
            region: world.region_name(),
            when: chrono::Local::now(),
            sides: [
                Side {
                    key: "friendly",
                    label: friendly,
                    color: tactical.sides.friendly_color,
                    lines: lines(ours),
                },
                Side {
                    key: "hostile",
                    label: hostile,
                    color: tactical.sides.hostile_color,
                    lines: lines(theirs),
                },
            ],
            look: Look {
                ground: p.panel.to_opaque().to_array(),
                ink: p.ink.to_array(),
                muted: p.muted.to_array(),
                accent: p.violet.to_array(),
                warn: p.warn.to_array(),
            },
            words: Words {
                title: tr!("combat-scoreboard"),
                heads: [
                    tr!("combat-scoreboard-kills"),
                    tr!("combat-scoreboard-deaths"),
                    tr!("combat-scoreboard-ratio"),
                ],
                total: tr!("combat-scoreboard-total"),
            },
        }
    }

    fn file_name(&self, format: Format) -> String {
        let stem = format!("Scoreboard {} {}", self.region, self.when.format("%Y-%m-%d %H-%M-%S"));
        format!("{}.{}", export::file_stem(&stem), format.extension())
    }

    fn write(&self, format: Format, path: PathBuf) -> Outcome {
        let bytes = match format {
            Format::Csv => Ok(self.csv().into_bytes()),
            Format::Png => self.png(&crate::ui::fonts::export_faces()),
        };
        let written = bytes.and_then(|bytes| {
            crate::atomic_file::write(&path, &bytes)
                .map(|()| bytes.len())
                .map_err(|e| e.to_string())
        });
        match written {
            Ok(len) => {
                log::info!("scoreboard export: {} saved ({len} bytes)", format.name());
                Outcome::Saved(path)
            }
            Err(e) => {
                log::warn!("scoreboard export: {} failed: {e}", format.name());
                Outcome::Failed
            }
        }
    }

    /// The table for a spreadsheet. The mark at the start tells Excel the
    /// text is UTF-8.
    fn csv(&self) -> String {
        let mut out = String::from("\u{feff}Side,Team,Name,Resident ID,Kills,Team kills,Deaths,K/D,Streak,Last weapon\r\n");
        for side in &self.sides {
            for line in &side.lines {
                let _ = write!(
                    out,
                    "{},{},{},{},{},{},{},{},{},{}\r\n",
                    side.key,
                    csv_text(&side.label),
                    csv_text(&line.name),
                    line.id,
                    line.kills,
                    line.team_kills,
                    line.deaths,
                    line.ratio.map(|r| format!("{r:.2}")).unwrap_or_default(),
                    line.streak,
                    csv_text(&line.weapon),
                );
            }
        }
        out
    }

    fn png(&self, fonts: &[Vec<u8>]) -> Result<Vec<u8>, String> {
        let (svg, width, height) = self.svg();
        // our faces stop at the Latin letters for certain: only past them is
        // the search among the computer's fonts worth its time
        let system = svg.chars().any(|c| c > '\u{24f}');
        export::render_svg(&svg, fonts, width, height, system)
    }

    /// The picture and its size in pixels: the table as it shows in the
    /// world, with every resident.
    fn svg(&self) -> (String, u32, u32) {
        const PAD: u32 = 28;
        const TABLE: u32 = 360;
        const GAP: u32 = 28;
        const WIDTH: u32 = 2 * (PAD + TABLE) + GAP;
        const HEAD: u32 = 92;
        const NAMES: u32 = 34;
        const ROW: u32 = 32;
        /// The right edges of the numbers, from the left of a side.
        const COLUMNS: [u32; 3] = [240, 290, 352];
        const BOLD: &str = "font-weight=\"600\"";
        const END: &str = "text-anchor=\"end\"";
        const BOLD_END: &str = "font-weight=\"600\" text-anchor=\"end\"";

        let most = self.sides.iter().map(|side| side.lines.len()).max().unwrap_or(0);
        let height = HEAD + NAMES + (most as u32 + 1) * ROW + PAD;
        // crisp when shared, but a full table stays a reasonable size
        let scale = if most > 200 { 1 } else { 2 };
        let (ink, muted, accent, warn) = (rgb(self.look.ink), rgb(self.look.muted), rgb(self.look.accent), rgb(self.look.warn));
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {WIDTH} {height}\">\
             <rect width=\"{WIDTH}\" height=\"{height}\" fill=\"{}\"/>",
            WIDTH * scale,
            height * scale,
            rgb(self.look.ground)
        );
        let text = |out: &mut String, x: u32, y: u32, size: u32, color: &str, extra: &str, words: &str| {
            let _ = write!(
                out,
                "<text x=\"{x}\" y=\"{y}\" font-size=\"{size}\" fill=\"{color}\" {extra}>{}</text>",
                svg_text(words)
            );
        };
        text(&mut out, PAD, 46, 24, &ink, BOLD, &self.words.title.to_uppercase());
        let place = format!("{}  ·  {}", self.region, self.when.format("%Y-%m-%d %H:%M"));
        text(&mut out, PAD, 70, 13, &muted, "", place.trim_start_matches(['·', ' ']));

        for (i, side) in self.sides.iter().enumerate() {
            let left = PAD + i as u32 * (TABLE + GAP);
            let right = |column: usize| left + COLUMNS[column];
            let color = rgb(side.color);
            // a long name stops before the numbers
            let _ = write!(
                out,
                "<clipPath id=\"names{i}\"><rect x=\"{left}\" y=\"0\" width=\"200\" height=\"{height}\"/></clipPath>"
            );
            let clip = format!("clip-path=\"url(#names{i})\"");
            let bold = format!("{clip} {BOLD}");
            text(&mut out, left + 8, HEAD + 20, 16, &color, &bold, &side.label);
            for (column, head) in self.words.heads.into_iter().enumerate() {
                text(&mut out, right(column), HEAD + 20, 14, &muted, END, head);
            }
            let mut y = HEAD + NAMES;
            let _ = write!(
                out,
                "<rect x=\"{left}\" y=\"{}\" width=\"{TABLE}\" height=\"2\" fill=\"{color}\"/>",
                y - 2
            );
            for line in &side.lines {
                if line.mine {
                    let _ = write!(
                        out,
                        "<rect x=\"{left}\" y=\"{y}\" width=\"{TABLE}\" height=\"{ROW}\" fill=\"{accent}\" fill-opacity=\"0.22\"/>"
                    );
                }
                let base = y + 21;
                text(&mut out, left + 8, base, 15, &ink, &clip, &line.name);
                let kills = if line.kills < 0 { &warn } else { &ink };
                text(&mut out, right(0), base, 15, kills, BOLD_END, &line.kills.to_string());
                text(&mut out, right(1), base, 15, &ink, END, &line.deaths.to_string());
                let ratio = line.ratio.map_or_else(|| "–".to_owned(), |r| format!("{r:.1}"));
                text(&mut out, right(2), base, 15, &ink, END, &ratio);
                y += ROW;
            }
            let _ = write!(
                out,
                "<rect x=\"{left}\" y=\"{y}\" width=\"{TABLE}\" height=\"1\" fill=\"{muted}\" fill-opacity=\"0.4\"/>"
            );
            let kills: i64 = side.lines.iter().map(|line| line.kills).sum();
            let deaths: u64 = side.lines.iter().map(|line| u64::from(line.deaths)).sum();
            text(&mut out, left + 8, y + 21, 15, &muted, "", self.words.total);
            text(&mut out, right(0), y + 21, 15, &muted, END, &kills.to_string());
            text(&mut out, right(1), y + 21, 15, &muted, END, &deaths.to_string());
        }
        out.push_str("</svg>");
        (out, WIDTH * scale, height * scale)
    }
}

/// Words for the picture: XML takes no control character.
fn svg_text(text: &str) -> String {
    esc(&text.chars().filter(|c| !c.is_control()).collect::<String>())
}

/// A CSV field of words others wrote (a resident's name, a weapon's). One
/// that starts like a formula gets an apostrophe: a spreadsheet would run it.
fn csv_text(text: &str) -> String {
    let text: String = text.chars().filter(|c| !c.is_control()).collect();
    let guard = if text.trim_start().starts_with(['=', '+', '-', '@']) {
        "'"
    } else {
        ""
    };
    format!("\"{guard}{}\"", text.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(id: u128, name: &str, kills: i64, deaths: u32) -> Line {
        Line {
            id: Uuid::from_u128(id),
            mine: id == 1,
            name: name.to_owned(),
            kills,
            team_kills: 0,
            deaths,
            ratio: (deaths > 0).then(|| kills as f64 / f64::from(deaths)),
            streak: 0,
            weapon: "Rifle, long".to_owned(),
        }
    }

    fn sheet(hostile: Vec<Line>) -> Sheet {
        let side = |key, color, lines| Side {
            key,
            label: format!("The {key}, \"us\""),
            color,
            lines,
        };
        Sheet {
            region: "Plaza <1> & co".to_owned(),
            when: chrono::Local::now(),
            sides: [
                side("friendly", [64, 196, 255, 255], vec![line(1, "Me Resident", 6, 2)]),
                side("hostile", [255, 90, 90, 255], hostile),
            ],
            look: Look {
                ground: [20, 20, 30, 255],
                ink: [240, 240, 240, 255],
                muted: [150, 150, 150, 255],
                accent: [140, 90, 255, 255],
                warn: [255, 180, 60, 255],
            },
            words: Words {
                title: "Scoreboard",
                heads: ["K", "D", "K/D"],
                total: "Total",
            },
        }
    }

    #[test]
    fn the_csv_has_one_line_a_resident_and_quotes_words() {
        let csv = sheet(vec![line(2, "Say \"hi\"", 3, 0)]).csv();
        let lines: Vec<&str> = csv.trim_start_matches('\u{feff}').split_terminator("\r\n").collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(
            lines[0],
            "Side,Team,Name,Resident ID,Kills,Team kills,Deaths,K/D,Streak,Last weapon"
        );
        assert_eq!(
            lines[1],
            "friendly,\"The friendly, \"\"us\"\"\",\"Me Resident\",00000000-0000-0000-0000-000000000001,6,0,2,3.00,0,\"Rifle, long\""
        );
        // no death: no ratio, rather than a made-up one
        assert_eq!(
            lines[2],
            "hostile,\"The hostile, \"\"us\"\"\",\"Say \"\"hi\"\"\",00000000-0000-0000-0000-000000000002,3,0,0,,0,\"Rifle, long\""
        );
    }

    #[test]
    fn a_name_never_becomes_a_formula_or_a_new_line() {
        for name in ["=1+1", "+1", "-1", "@SUM(A1)", " =1"] {
            assert_eq!(csv_text(name), format!("\"'{name}\""));
        }
        assert_eq!(csv_text("a\r\nb"), "\"ab\"");
        assert_eq!(csv_text("狐 Fox"), "\"狐 Fox\"");
    }

    #[test]
    fn the_file_name_is_safe() {
        let name = sheet(Vec::new()).file_name(Format::Png);
        assert!(name.starts_with("Scoreboard Plaza _1_ _ co "), "{name}");
        assert!(name.ends_with(".png"));
    }

    #[test]
    fn the_picture_is_a_png_of_every_row() {
        let few = sheet(vec![line(2, "A <b> & \u{1}c", 3, 0)]);
        let (svg, width, height) = few.svg();
        assert!(svg.contains("A &lt;b&gt; &amp; c"));
        let png = few.png(&crate::ui::fonts::export_faces()).expect("picture");
        let image = image::load_from_memory(&png).expect("png").to_rgba8();
        assert_eq!(image.dimensions(), (width, height));
        assert_eq!(image.get_pixel(2, 2).0, [20, 20, 30, 255], "the theme's ground");
        // every row is there, with no cut like the overlay's
        let many = sheet((2..52).map(|id| line(id, "Foe", 1, 1)).collect());
        let (svg, _, taller) = many.svg();
        assert_eq!(svg.matches(">Foe<").count(), 50);
        assert_eq!(taller - height, 49 * 32 * 2);
    }

    #[test]
    fn a_full_table_still_makes_a_picture() {
        let full = sheet((2..513).map(|id| line(id, "Foe", 1, 1)).collect());
        assert!(full.png(&crate::ui::fonts::export_faces()).is_ok());
    }
}
