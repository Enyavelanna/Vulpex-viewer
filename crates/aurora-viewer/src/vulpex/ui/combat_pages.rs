//! The tabs of the Combat window, each a dashboard of cards
//! (`combat_cards`). They edit the settings directly: Combat's settings
//! live in this window and nowhere else.
use crate::combat::undo::{self, Undo};
use crate::ui::combat_cards::{
    Card, asset_row, color_row, columns, field_row, gap, muted, notice_action, percent_row, section, slider_row, switch_row, under,
};
use crate::ui::combat_window::{AWARDS_TAB, MINIMAP_TAB, PINGS_TAB, SHARING_TAB};
use crate::ui::options::{OptionsResult, OptionsUi};
use crate::{combat::tactical::Settings as Tactical, settings::Settings, theme::Palette};
use aurora_i18n::tr;
use std::time::Instant;

pub(crate) mod guide;
pub(crate) mod history;
mod hud;
mod map;
mod overview;
mod pings;

/// The HUD page.
const HUD_TAB: usize = 1;

/// One tab. True when a setting changed.
pub(crate) fn show(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, st: &mut OptionsUi, r: &mut OptionsResult, tab: usize) -> bool {
    let d = st.defaults.take().unwrap_or_else(|| Box::new(Settings::default()));
    let mut changed = notice(ui, p, s, tab);
    ui.add_enabled_ui(s.combat.enabled || tab == 0, |ui| {
        let available = s.combat.enabled && s.maps.tactical.tools_enabled;
        changed |= match tab {
            0 => overview::overview(ui, p, s, &mut st.combat_scoreboard, &d, &mut st.combat_goto),
            HUD_TAB => hud::feedback(ui, p, s, &d, r, &mut st.combat_goto),
            AWARDS_TAB => hud::awards(ui, p, s, st, &d, r),
            MINIMAP_TAB => map::minimap(ui, p, s, st, &d),
            PINGS_TAB => {
                let mut changed = pings::pings(ui, p, s, st, &d, r);
                gap(ui);
                changed |= pings::marker_sets(ui, p, s, st, &d);
                changed
            }
            SHARING_TAB => {
                crate::ui::combat_sharing::show(ui, p, &mut s.maps.tactical, &st.tactical_context, available, &mut st.combat_goto)
            }
            _ => crate::ui::combat_sides::show(
                ui,
                p,
                &mut s.maps.tactical,
                &st.tactical_context,
                available,
                &mut st.combat_sides,
                &mut st.combat_goto,
            ),
        };
    });
    st.defaults = Some(d);
    changed
}

/// A greyed tab says which switch is off and offers it: the first one
/// missing, since the next only counts once it is on. True when it was
/// turned on.
fn notice(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, tab: usize) -> bool {
    let t = &s.maps.tactical;
    let Some(off) = missing(tab, s.combat.enabled, t.tools_enabled, t.pings_enabled) else {
        return false;
    };
    let (text, action) = off.words();
    let pressed = notice_action(ui, p, text, action);
    if pressed {
        match off {
            Missing::Mode => s.combat.enabled = true,
            Missing::Tools => s.maps.tactical.tools_enabled = true,
            Missing::Pings => s.maps.tactical.pings_enabled = true,
        }
    }
    gap(ui);
    pressed
}

/// The switch a tab waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Missing {
    /// Combat mode.
    Mode,
    /// The combat mini-map tools.
    Tools,
    /// Pings.
    Pings,
}

/// The first switch that is off among those the tab needs, in the order
/// they depend on each other. Every tab needs Combat mode; the mini-map,
/// the marker sets, the pings, Sharing and Sides need the mini-map tools;
/// the Pings tab needs pings. The overview holds these switches itself.
fn missing(tab: usize, mode: bool, tools: bool, pings: bool) -> Option<Missing> {
    if !mode {
        Some(Missing::Mode)
    } else if !tools && tab >= MINIMAP_TAB && tab != AWARDS_TAB {
        Some(Missing::Tools)
    } else if !pings && tab == PINGS_TAB {
        Some(Missing::Pings)
    } else {
        None
    }
}

impl Missing {
    /// What the banner says, and its button: the first blocker wins.
    fn words(self) -> (&'static str, &'static str) {
        match self {
            Missing::Mode => (tr!("combat-mode-off-banner"), tr!("combat-turn-on-mode")),
            Missing::Tools => (tr!("combat-tools-off-banner"), tr!("combat-turn-on-tools")),
            Missing::Pings => (tr!("combat-pings-off-banner"), tr!("combat-turn-on-pings")),
        }
    }
}

/// A card's Combat settings are about to go back to their defaults: keep
/// them for "Undo".
fn before_combat(t: &mut Tactical, c: &crate::combat::Settings, card: &str) {
    undo::record(t, Undo::combat(c, tr!("combat-undo-reset", card = card.to_owned()), Instant::now()));
}

/// The same for a card of the mini-map tools.
fn before_tactical(t: &mut Tactical, card: &str) {
    let step = Undo::tactical(t, tr!("combat-undo-reset", card = card.to_owned()), Instant::now());
    undo::record(t, step);
}

/// The mini-map tools can work: Combat mode and their own switch.
fn tools_off(s: &Settings) -> bool {
    !s.combat.enabled || !s.maps.tactical.tools_enabled
}

#[cfg(test)]
mod tests {
    use super::overview::overview_switches;
    use super::*;

    #[test]
    fn the_overview_counts_every_switch_it_draws() {
        let on = |s: &Settings| overview_switches(&s.combat, &s.maps.tactical).iter().filter(|v| **v).count();
        // the one the count used to leave out
        let mut s = Settings::default();
        s.maps.tactical.tools_enabled = true;
        let with = on(&s);
        s.maps.tactical.tools_enabled = false;
        assert_eq!(with, on(&s) + 1, "the mini-map tools count");
    }

    #[test]
    fn a_greyed_tab_names_the_first_switch_that_is_off() {
        // Combat mode comes first, on every page
        for tab in 0..6 {
            assert_eq!(missing(tab, false, false, false), Some(Missing::Mode), "tab {tab}");
            assert_eq!(missing(tab, true, true, true), None, "tab {tab}");
        }
        // the overview and the HUD do not wait for the mini-map tools
        for tab in 0..2 {
            assert_eq!(missing(tab, true, false, false), None, "tab {tab}");
        }
        // the map, the pings and markers, Sides and Sharing do
        for tab in 2..6 {
            assert_eq!(missing(tab, true, false, true), Some(Missing::Tools), "tab {tab}");
        }
        // pings only matter on their own tab, once the tools are on
        assert_eq!(missing(3, true, true, false), Some(Missing::Pings));
        assert_eq!(missing(3, true, false, false), Some(Missing::Tools));
        for tab in [2, 4, 5] {
            assert_eq!(missing(tab, true, true, false), None, "tab {tab}");
        }
    }
}
