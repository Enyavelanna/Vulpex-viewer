//! The kill-confirmation line under the crosshair: `You FRAGGED Someone`.
//! The flavour words are the owner's list and are English-only on purpose;
//! only "You" is translated.
use std::time::Instant;

use aurora_i18n::tr;
use uuid::Uuid;

const FADE_IN: f32 = 0.12;
const HOLD: f32 = 1.5;
const FADE_OUT: f32 = 0.38;
const TOTAL: f32 = FADE_IN + HOLD + FADE_OUT;
/// Size of the line, and the space between its three runs.
const SIZE: f32 = 15.0;
const SPACING: f32 = 6.0;

/// The flavour words of a kill, exactly as the owner ordered them. Never
/// translated and never sorted: their order is theirs.
const WORDS: [&str; 67] = [
    "FRAGGED",
    "GIBBED",
    "ELIMINATED",
    "OBLITERATED",
    "SHREDDED",
    "DOMINATED",
    "HUMILIATED",
    "DOWNED",
    "NEUTRALIZED",
    "TERMINATED",
    "EXECUTED",
    "VAPORIZED",
    "FLATLINED",
    "DEREZ'D",
    "WRECKED",
    "SMOKED",
    "DELETED",
    "DOMED",
    "CAPPED",
    "GUTTED",
    "BLASTED",
    "DISINTEGRATED",
    "SHUT DOWN",
    "SILENCED",
    "DENIED",
    "BONKED",
    "BOOPED",
    "YEETED",
    "FOLDED",
    "COOKED",
    "BODIED",
    "SPLATTERED",
    "PANCAKED",
    "GOOFED",
    "BAMBOOZLED",
    "OOF'D",
    "RATIO'D",
    "VIBE-CHECKED",
    "UNINSTALLED",
    "YOINKED",
    "SCREWED",
    "SCUFFED",
    "SCHOOLED",
    "CLOWNED",
    "DUCKED",
    "SNACKED",
    "SPANKED",
    "ZAPPED",
    "TOASTED",
    "EVICTED",
    "CLAPPED",
    "RAW-DOGGED",
    "SMASHED",
    "POUNDED",
    "NAILED",
    "STROKE-CHECKED",
    "RAIL'D",
    "BENT",
    "BAP'D",
    "NOMMED",
    "CRONCHED",
    "GLOMPED",
    "FLOOFED",
    "PAW-SLAPPED",
    "SNUGGLED",
    "UWU'D",
    "YEET'D (ÒwÓ)",
];

/// The line on screen: who died, which word says it, and when it appeared.
#[derive(Clone, Copy)]
pub(crate) struct Show {
    pub(crate) target: Uuid,
    pub(crate) word: usize,
    pub(crate) at: Instant,
}

#[derive(Default)]
pub(crate) struct State {
    pub(crate) show: Option<Show>,
    /// The word of the last line shown, never repeated twice in a row.
    last_index: Option<usize>,
}

impl State {
    /// Your kill: which word says it, and the timer starts again.
    pub(crate) fn record_kill(&mut self, target: Uuid, now: Instant) {
        let word = pick(self.last_index);
        self.show = Some(Show { target, word, at: now });
        self.last_index = Some(word);
    }

    /// The line under the crosshair, at `at`, gone once its two seconds are over.
    pub(crate) fn draw(
        &mut self,
        ctx: &egui::Context,
        world: &crate::world::World,
        p: &crate::theme::Palette,
        at: egui::Pos2,
        now: Instant,
    ) {
        let Some(show) = self.show else {
            return;
        };
        let Some(alpha) = alpha(now.saturating_duration_since(show.at).as_secs_f32()) else {
            self.show = None;
            return;
        };
        let name = world.social.display_name_of(&show.target);
        let mut painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("vulpex-kill-confirm")));
        let font = egui::FontId::proportional(SIZE);
        let you: String = tr!("combat-kill-confirm-you").to_owned();
        let word = WORDS[show.word];
        // The galleys keep the colours they were laid out with; the whole line
        // fades through the painter, as the kill feed's rows do.
        let runs: Vec<(String, egui::Color32)> = vec![(you, p.ink), (word.to_owned(), p.amber), (name, p.muted)];
        let galleys: Vec<_> = runs
            .iter()
            .map(|(text, color)| painter.layout_no_wrap(text.clone(), font.clone(), *color))
            .collect();
        let width: f32 = galleys.iter().map(|g| g.size().x).sum::<f32>() + SPACING * (galleys.len() - 1) as f32;
        painter.set_opacity(alpha);
        // A dark first pass, so the line reads over a bright scene, as the
        // rez-queue warning does.
        let mut x = at.x - width / 2.0;
        for ((text, _), galley) in runs.iter().zip(&galleys) {
            let pos = egui::pos2(x, at.y);
            painter.text(
                pos + egui::vec2(1.0, 1.0),
                egui::Align2::LEFT_TOP,
                text.as_str(),
                font.clone(),
                p.navy,
            );
            painter.galley(pos, galley.clone(), egui::Color32::PLACEHOLDER);
            x += galley.size().x + SPACING;
        }
        ctx.request_repaint();
    }
}

/// Which word a kill takes: never the last one shown. The entropy comes from a
/// fresh UUID, as the chat commands' dice do; a bounded retry avoids the last
/// word without a loop on a repeat streak.
fn pick(last: Option<usize>) -> usize {
    let count = WORDS.len();
    for _ in 0..8 {
        let i = (Uuid::new_v4().as_u128() >> 64) as usize % count;
        if Some(i) != last {
            return i;
        }
    }
    // Eight hits on the same word: step aside by one, whatever it is.
    (last.unwrap_or(0) + 1) % count
}

/// The opacity of a line of this age, `None` once it is gone.
fn alpha(age: f32) -> Option<f32> {
    if age >= TOTAL {
        return None;
    }
    let a = if age < FADE_IN {
        age / FADE_IN
    } else if age < FADE_IN + HOLD {
        1.0
    } else {
        (TOTAL - age) / FADE_OUT
    };
    Some(a.clamp(0.0, 1.0))
}

/// Centred under the crosshair's lowest mark, below the rez-queue warning's slot.
pub(crate) fn anchor(center: egui::Pos2, crosshair_size: f32) -> egui::Pos2 {
    super::rez_backlog::warning_anchor(center, crosshair_size) + egui::vec2(0.0, 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn the_flavour_list_is_the_owners_sixty_seven_words_in_order() {
        assert_eq!(WORDS.len(), 67);
        assert_eq!(WORDS[0], "FRAGGED");
        assert_eq!(WORDS[66], "YEET'D (ÒwÓ)");
    }

    #[test]
    fn a_word_never_comes_twice_in_a_row() {
        let mut last = None;
        for _ in 0..5_000 {
            let word = pick(last);
            assert_ne!(Some(word), last);
            last = Some(word);
        }
    }

    #[test]
    fn recorded_kills_never_repeat_their_word() {
        let mut state = State::default();
        let now = Instant::now();
        let mut previous = None;
        for n in 0..1_000u128 {
            state.record_kill(Uuid::from_u128(n), now + Duration::from_secs(n as u64));
            let word = state.show.expect("a line").word;
            assert_ne!(Some(word), previous);
            previous = Some(word);
        }
    }

    #[test]
    fn the_line_fades_in_holds_and_fades_out_over_two_seconds() {
        assert_eq!(alpha(0.0), Some(0.0), "silent at the very first frame");
        assert!(alpha(0.06).unwrap() > 0.0 && alpha(0.06).unwrap() < 1.0, "rising");
        assert_eq!(alpha(FADE_IN), Some(1.0), "fully in at 0.12 s");
        assert_eq!(alpha(FADE_IN + HOLD / 2.0), Some(1.0), "held at full");
        assert_eq!(alpha(FADE_IN + HOLD), Some(1.0), "still full when the fade-out starts");
        let late = alpha(TOTAL - 0.001).expect("still leaving");
        assert!(late > 0.0 && late < 1.0);
        assert_eq!(alpha(TOTAL), None, "gone at 2.0 s");
        assert_eq!(alpha(3.0), None);
    }

    #[test]
    fn a_new_kill_replaces_the_line_and_restarts_the_timer() {
        let mut state = State::default();
        let now = Instant::now();
        state.record_kill(Uuid::from_u128(2), now);
        let first = state.show.expect("a line");
        state.record_kill(Uuid::from_u128(3), now + Duration::from_secs(1));
        let second = state.show.expect("a line");
        assert_eq!(second.target, Uuid::from_u128(3), "the new target");
        assert_eq!(second.at, now + Duration::from_secs(1), "the timer restarted");
        // an age that would have been past the first line's fade-out is alive again
        assert!(alpha(1.9).is_some());
        assert_ne!(first.word, second.word, "never the same word twice");
    }

    #[test]
    fn the_anchor_clears_the_crosshair_and_the_rez_queue_slot() {
        let at = anchor(egui::pos2(100.0, 200.0), 128.0);
        // the rez warning sits at 128 / 2 + 18 = 82 below the centre; ours follows it
        assert_eq!(at, egui::pos2(100.0, 302.0));
    }
}
