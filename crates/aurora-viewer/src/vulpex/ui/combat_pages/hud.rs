//! The HUD page: health bar, kill feed, kill marker, sounds and log; and the Awards page.
use super::*;

/// `goto` asks the window to open another tab (History).
pub(super) fn feedback(
    ui: &mut egui::Ui,
    p: &Palette,
    s: &mut Settings,
    d: &Settings,
    r: &mut OptionsResult,
    goto: &mut Option<usize>,
) -> bool {
    let mut changed = false;
    columns(
        ui,
        &mut (s, &mut changed, r),
        // the health bar is as long as the cards of a kill and the log together
        |ui, (s, changed, r)| {
            **changed |= hp_bar_card(ui, p, s, d, r);
        },
        |ui, (s, changed, r)| {
            let c = &mut s.combat;
            let dc = &d.combat;
            let feed = |c: &crate::combat::Settings| {
                (
                    (c.feed, c.feed_size, c.feed_opacity, c.feed_seconds, c.feed_entries),
                    (c.feed_position, c.feed_medals, c.feed_style, c.feed_filter),
                    (c.feed_avatars_only, c.feed_always_mine, c.feed_damage, c.feed_snap),
                )
            };
            if Card::new("list-details-filled", tr!("combat-feed"))
                .modified(feed(c) != feed(dc))
                .show(ui, p, |ui| {
                    **changed |= switch_row(ui, p, &mut c.feed, tr!("combat-feed-switch"), "");
                    **changed |= switch_row(ui, p, &mut c.feed_test, tr!("combat-feed-test"), tr!("combat-feed-test-help"));
                    let on = c.feed;
                    **changed |= under(ui, on, |ui| {
                        section(ui, p, tr!("combat-feed-section-look"));
                        let mut any = feed_style_row(ui, p, c);
                        any |= slider_row(ui, tr!("combat-size"), "", &mut c.feed_size, 9.0..=32.0, "");
                        any |= percent_row(ui, tr!("combat-opacity"), "", &mut c.feed_opacity, 0.1..=1.0);
                        any |= slider_row(ui, tr!("combat-duration"), "", &mut c.feed_seconds, 1.0..=30.0, " s");
                        any |= slider_row(ui, tr!("combat-entries"), "", &mut c.feed_entries, 1..=20, "");
                        section(ui, p, tr!("combat-feed-section-filters"));
                        any |= feed_filter_row(ui, p, c);
                        any |= switch_row(ui, p, &mut c.feed_always_mine, tr!("combat-feed-always-mine"), "");
                        any |= switch_row(ui, p, &mut c.feed_avatars_only, tr!("combat-feed-avatars-only"), "");
                        section(ui, p, tr!("combat-feed-section-contents"));
                        any |= switch_row(ui, p, &mut c.feed_damage, tr!("combat-feed-damage"), tr!("combat-feed-damage-help"));
                        any |= switch_row(ui, p, &mut c.feed_medals, tr!("combat-feed-medals"), tr!("combat-feed-medals-help"));
                        section(ui, p, tr!("combat-feed-section-position"));
                        any |= switch_row(ui, p, &mut c.feed_snap, tr!("combat-feed-snap"), "");
                        any |= slider_row(ui, tr!("combat-horizontal"), "", &mut c.feed_position[0], 0.0..=1.0, "");
                        any | slider_row(ui, tr!("combat-vertical"), "", &mut c.feed_position[1], 0.0..=1.0, "")
                    });
                })
            {
                before_combat(&mut s.maps.tactical, c, tr!("combat-feed"));
                (c.feed, c.feed_size, c.feed_opacity, c.feed_seconds, c.feed_entries) =
                    (dc.feed, dc.feed_size, dc.feed_opacity, dc.feed_seconds, dc.feed_entries);
                (c.feed_position, c.feed_medals, c.feed_style, c.feed_filter) =
                    (dc.feed_position, dc.feed_medals, dc.feed_style, dc.feed_filter);
                (c.feed_avatars_only, c.feed_always_mine, c.feed_damage, c.feed_snap) =
                    (dc.feed_avatars_only, dc.feed_always_mine, dc.feed_damage, dc.feed_snap);
                **changed = true;
            }
            gap(ui);
            let marker = (c.killmarker, c.marker_size, c.marker_seconds, c.marker_opacity, c.marker_color);
            let marker_default = (dc.killmarker, dc.marker_size, dc.marker_seconds, dc.marker_opacity, dc.marker_color);
            if Card::new("plus", tr!("combat-killmarker"))
                .modified(marker != marker_default)
                .show(ui, p, |ui| {
                    **changed |= switch_row(ui, p, &mut c.killmarker, tr!("combat-killmarker-switch"), "");
                    let on = c.killmarker;
                    **changed |= under(ui, on, |ui| marker_rows(ui, p, c));
                })
            {
                before_combat(&mut s.maps.tactical, c, tr!("combat-killmarker"));
                (c.killmarker, c.marker_size, c.marker_seconds, c.marker_opacity, c.marker_color) = marker_default;
                **changed = true;
            }
            gap(ui);
            let sound = (c.kill_sound, c.kill_asset.clone(), c.kill_volume);
            if Card::new("volume", tr!("combat-kill-sound"))
                .modified(sound != (dc.kill_sound, dc.kill_asset.clone(), dc.kill_volume))
                .show(ui, p, |ui| {
                    **changed |= switch_row(ui, p, &mut c.kill_sound, tr!("combat-kill-sound-switch"), "");
                    let on = c.kill_sound;
                    let mut test = None;
                    **changed |= under(ui, on, |ui| {
                        let (any, play) = asset_row(ui, p, tr!("combat-asset"), &mut c.kill_asset, tr!("combat-test-sound"));
                        test = play;
                        any | percent_row(ui, tr!("combat-volume"), "", &mut c.kill_volume, 0.0..=1.0)
                    });
                    if let Some(id) = test {
                        r.combat_test_sound = Some((id, c.kill_volume));
                    }
                })
            {
                before_combat(&mut s.maps.tactical, c, tr!("combat-kill-sound"));
                (c.kill_sound, c.kill_asset, c.kill_volume) = (dc.kill_sound, dc.kill_asset.clone(), dc.kill_volume);
                **changed = true;
            }
            gap(ui);
            if Card::new("crosshair", tr!("combat-kill-confirm"))
                .modified(c.kill_confirm != dc.kill_confirm)
                .show(ui, p, |ui| {
                    **changed |= switch_row(ui, p, &mut c.kill_confirm, tr!("combat-kill-confirm-switch"), "");
                })
            {
                before_combat(&mut s.maps.tactical, c, tr!("combat-kill-confirm"));
                c.kill_confirm = dc.kill_confirm;
                **changed = true;
            }
            gap(ui);
            if Card::new("history", tr!("combat-journal-title"))
                .modified(c.journal != dc.journal)
                .show(ui, p, |ui| {
                    **changed |= switch_row(ui, p, &mut c.journal, tr!("combat-journal"), "");
                    let (view, flat) = (tr!("combat-history-view"), crate::ui::widgets::ActionKind::Flat);
                    if crate::ui::widgets::action_button(ui, p, "history", view, flat, egui::vec2(0.0, 28.0)).clicked() {
                        *goto = Some(crate::ui::combat_window::HISTORY_TAB);
                    }
                })
            {
                before_combat(&mut s.maps.tactical, c, tr!("combat-journal-title"));
                c.journal = dc.journal;
                **changed = true;
            }
        },
    );
    changed
}

/// The kill feed's style, here and in the guide.
pub(super) fn feed_style_row(ui: &mut egui::Ui, p: &Palette, c: &mut crate::combat::Settings) -> bool {
    let mut style = usize::from(c.feed_style.min(crate::combat::feed::STYLE_CARDS));
    let styles = [(tr!("combat-feed-style-compact"), false), (tr!("combat-feed-style-cards"), false)];
    let changed = field_row(ui, tr!("combat-feed-style"), "", |ui| {
        crate::ui::widgets::segmented(ui, p, &mut style, &styles)
    });
    c.feed_style = style as u8;
    changed
}

/// Whose kills the feed lists, here and in the guide.
pub(super) fn feed_filter_row(ui: &mut egui::Ui, p: &Palette, c: &mut crate::combat::Settings) -> bool {
    let mut filter = usize::from(c.feed_filter.min(crate::combat::feed::FILTER_FRIENDLY));
    let filters = [
        (tr!("combat-feed-filter-all"), false),
        (tr!("combat-feed-filter-mine"), false),
        (tr!("combat-feed-filter-friendly"), false),
    ];
    let changed = field_row(ui, tr!("combat-feed-filter"), tr!("combat-feed-filter-help"), |ui| {
        crate::ui::widgets::segmented(ui, p, &mut filter, &filters)
    });
    c.feed_filter = filter as u8;
    changed
}

/// The kill marker's look, here and in the guide.
pub(super) fn marker_rows(ui: &mut egui::Ui, p: &Palette, c: &mut crate::combat::Settings) -> bool {
    let mut any = slider_row(ui, tr!("combat-size"), "", &mut c.marker_size, 4.0..=80.0, "");
    any |= slider_row(ui, tr!("combat-duration"), "", &mut c.marker_seconds, 0.05..=2.0, " s");
    any |= percent_row(ui, tr!("combat-opacity"), "", &mut c.marker_opacity, 0.0..=1.0);
    any | color_row(ui, p, "hitmarker-color", tr!("common-color"), &mut c.marker_color, true)
}

/// The health bar's style, here and in the guide.
pub(super) fn hp_look_row(ui: &mut egui::Ui, p: &Palette, b: &mut crate::combat::hp_bar::Style) -> bool {
    let mut look = usize::from(b.look.min(crate::combat::hp_bar::LOOK_NUMBERS));
    let looks = [
        (tr!("combat-hp-look-bar"), false),
        (tr!("combat-hp-look-segments"), false),
        (tr!("combat-hp-look-ring"), false),
        (tr!("combat-hp-look-numbers"), false),
    ];
    let changed = field_row(ui, tr!("combat-hp-look"), "", |ui| {
        crate::ui::widgets::segmented(ui, p, &mut look, &looks)
    });
    b.look = look as u8;
    changed
}

/// The health bar: what it shows, its look, colours, effects, when it
/// shows, where, and its sounds (`combat::hp_bar`).
pub(super) fn hp_bar_card(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, d: &Settings, r: &mut OptionsResult) -> bool {
    use crate::combat::hp_bar::{self, Style};
    let mut changed = false;
    let c = &mut s.combat;
    let db = &d.combat.hp_bar;
    let modified = Style {
        test: false,
        ..c.hp_bar.clone()
    } != *db;
    let reset = Card::new("shield-filled", tr!("combat-hp"))
        .help(tr!("combat-hp-help"))
        .modified(modified)
        .show(ui, p, |ui| {
            let b = &mut c.hp_bar;
            changed |= switch_row(ui, p, &mut b.enabled, tr!("combat-hp-switch"), "");
            changed |= switch_row(ui, p, &mut b.test, tr!("combat-hp-test"), tr!("combat-hp-test-help"));
            let on = b.enabled || b.test;
            let mut test = None;
            changed |= under(ui, on, |ui| {
                section(ui, p, tr!("combat-hp-section-sources"));
                let mut any = switch_row(ui, p, &mut b.vehicle, tr!("combat-hp-vehicle"), tr!("combat-hp-vehicle-help"));
                any |= switch_row(ui, p, &mut b.health, tr!("combat-hp-health"), tr!("combat-hp-health-help"));

                section(ui, p, tr!("combat-hp-section-look"));
                any |= hp_look_row(ui, p, b);
                if b.look == hp_bar::LOOK_SEGMENTS {
                    any |= slider_row(ui, tr!("combat-hp-segments"), "", &mut b.segments, 2..=40, "");
                }
                if b.look != hp_bar::LOOK_NUMBERS {
                    any |= slider_row(ui, tr!("combat-hp-width"), "", &mut b.width, 40.0..=800.0, " px");
                    any |= slider_row(ui, tr!("combat-hp-height"), "", &mut b.height, 2.0..=48.0, " px");
                }
                any |= slider_row(ui, tr!("combat-hp-text-size"), "", &mut b.text_size, 8.0..=40.0, "");
                let mut numbers = usize::from(b.numbers.min(hp_bar::NUMBERS_BOTH));
                let options = [
                    (tr!("combat-hp-numbers-none"), false),
                    (tr!("combat-hp-numbers-value"), false),
                    (tr!("combat-hp-numbers-percent"), false),
                    (tr!("combat-hp-numbers-both"), false),
                ];
                any |= field_row(ui, tr!("combat-hp-numbers"), "", |ui| {
                    crate::ui::widgets::segmented(ui, p, &mut numbers, &options)
                });
                b.numbers = numbers as u8;
                any |= switch_row(ui, p, &mut b.label, tr!("combat-hp-label"), "");
                if b.label {
                    any |= name_row(
                        ui,
                        tr!("combat-hp-vehicle-name"),
                        tr!("combat-hp-vehicle-label"),
                        &mut b.vehicle_name,
                    );
                    any |= name_row(ui, tr!("combat-hp-health-name"), tr!("combat-hp-health-label"), &mut b.health_name);
                }
                any |= switch_row(ui, p, &mut b.panel, tr!("combat-hp-panel"), "");
                any |= percent_row(ui, tr!("combat-opacity"), "", &mut b.opacity, 0.1..=1.0);

                section(ui, p, tr!("combat-hp-section-colors"));
                any |= switch_row(ui, p, &mut b.themed, tr!("combat-hp-themed"), tr!("combat-hp-themed-help"));
                if !b.themed {
                    any |= color_row(ui, p, "hp-high", tr!("combat-hp-high"), &mut b.colors[0], true);
                    any |= color_row(ui, p, "hp-mid", tr!("combat-hp-mid"), &mut b.colors[1], true);
                    any |= color_row(ui, p, "hp-low", tr!("combat-hp-low"), &mut b.colors[2], true);
                }
                any |= percent_row(ui, tr!("combat-hp-mid-at"), "", &mut b.mid_at, 0.05..=0.95);
                any |= percent_row(ui, tr!("combat-hp-low-at"), "", &mut b.low_at, 0.0..=0.9);
                if b.low_at > b.mid_at {
                    b.low_at = b.mid_at;
                }
                any |= switch_row(ui, p, &mut b.blend, tr!("combat-hp-blend"), tr!("combat-hp-blend-help"));

                section(ui, p, tr!("combat-hp-section-effects"));
                any |= switch_row(ui, p, &mut b.trail, tr!("combat-hp-trail"), tr!("combat-hp-trail-help"));
                any |= switch_row(ui, p, &mut b.flash, tr!("combat-hp-flash"), "");
                if b.flash {
                    any |= color_row(ui, p, "hp-flash", tr!("combat-hp-flash-color"), &mut b.flash_color, true);
                }
                any |= switch_row(ui, p, &mut b.shake, tr!("combat-hp-shake"), "");
                any |= switch_row(ui, p, &mut b.pulse, tr!("combat-hp-pulse"), "");

                section(ui, p, tr!("combat-hp-section-visibility"));
                any |= switch_row(ui, p, &mut b.hide_full, tr!("combat-hp-hide-full"), "");
                any |= switch_row(ui, p, &mut b.mouselook_only, tr!("combat-hp-mouselook-only"), "");

                section(ui, p, tr!("combat-feed-section-position"));
                any |= switch_row(ui, p, &mut b.snap, tr!("combat-hp-snap"), "");
                any |= slider_row(ui, tr!("combat-horizontal"), "", &mut b.position[0], 0.0..=1.0, "");
                any |= slider_row(ui, tr!("combat-vertical"), "", &mut b.position[1], 0.0..=1.0, "");

                section(ui, p, tr!("combat-hp-section-sounds"));
                any |= switch_row(ui, p, &mut b.damage_sound, tr!("combat-hp-hit-sound"), "");
                if b.damage_sound {
                    let (a, play) = asset_row(ui, p, tr!("combat-asset"), &mut b.damage_asset, tr!("combat-test-sound"));
                    any |= a | percent_row(ui, tr!("combat-volume"), "", &mut b.damage_volume, 0.0..=1.0);
                    test = play.map(|id| (id, b.damage_volume)).or(test);
                }
                any |= switch_row(ui, p, &mut b.low_sound, tr!("combat-hp-low-sound"), tr!("combat-hp-low-sound-help"));
                if b.low_sound {
                    let (a, play) = asset_row(ui, p, tr!("combat-asset"), &mut b.low_asset, tr!("combat-test-sound"));
                    any |= a | percent_row(ui, tr!("combat-volume"), "", &mut b.low_volume, 0.0..=1.0);
                    test = play.map(|id| (id, b.low_volume)).or(test);
                }
                any
            });
            if test.is_some() {
                r.combat_test_sound = test;
            }
        });
    if reset {
        before_combat(&mut s.maps.tactical, c, tr!("combat-hp"));
        c.hp_bar = Style {
            test: c.hp_bar.test,
            ..db.clone()
        };
        changed = true;
    }
    changed
}

/// A name the person gives a source of the health bar; empty keeps
/// `default`, shown greyed in the empty field.
pub(super) fn name_row(ui: &mut egui::Ui, label: &str, default: &str, value: &mut String) -> bool {
    field_row(ui, label, "", |ui| {
        ui.add(
            egui::TextEdit::singleline(value)
                .hint_text(default)
                .char_limit(crate::combat::hp_bar::NAME_CHARS)
                .desired_width(180.0),
        )
        .changed()
    })
}

pub(super) fn awards(
    ui: &mut egui::Ui,
    p: &Palette,
    s: &mut Settings,
    st: &mut OptionsUi,
    defaults: &Settings,
    r: &mut OptionsResult,
) -> bool {
    let mut changed = false;
    let d = &defaults.combat;
    columns(
        ui,
        &mut (&mut *s, &mut changed),
        |ui, (s, changed)| {
            let c = &mut s.combat;
            if Card::new("star-filled", tr!("combat-rewards"))
                .modified(c.voices != d.voices || c.medals != d.medals || c.voice_volume != d.voice_volume)
                .show(ui, p, |ui| {
                    **changed |= switch_row(ui, p, &mut c.voices, tr!("combat-voices"), "");
                    let on = c.voices;
                    **changed |= under(ui, on, |ui| {
                        percent_row(ui, tr!("combat-volume"), "", &mut c.voice_volume, 0.0..=1.0)
                    });
                    **changed |= switch_row(ui, p, &mut c.medals, tr!("combat-medals"), "");
                })
            {
                before_combat(&mut s.maps.tactical, c, tr!("combat-rewards"));
                (c.voices, c.medals, c.voice_volume) = (d.voices, d.medals, d.voice_volume);
                **changed = true;
            }
        },
        |ui, (s, changed)| {
            let c = &mut s.combat;
            let banner = (c.chips, c.banner_scale, c.banner_seconds, c.banner_top, c.banner_calm);
            let banner_default = (d.chips, d.banner_scale, d.banner_seconds, d.banner_top, d.banner_calm);
            if Card::new("eye-filled", tr!("combat-banner-title"))
                .modified(banner != banner_default)
                .show(ui, p, |ui| {
                    **changed |= switch_row(ui, p, &mut c.chips, tr!("combat-banner-chips"), tr!("combat-banner-chips-help"));
                    **changed |= slider_row(ui, tr!("combat-banner-scale"), "", &mut c.banner_scale, 0.5..=2.0, "");
                    **changed |= slider_row(ui, tr!("combat-banner-seconds"), "", &mut c.banner_seconds, 1.0..=8.0, " s");
                    **changed |= slider_row(ui, tr!("combat-banner-top"), "", &mut c.banner_top, 0.0..=400.0, "");
                    **changed |= switch_row(ui, p, &mut c.banner_calm, tr!("combat-banner-calm"), tr!("combat-banner-calm-help"));
                })
            {
                before_combat(&mut s.maps.tactical, c, tr!("combat-banner-title"));
                (c.chips, c.banner_scale, c.banner_seconds, c.banner_top, c.banner_calm) = banner_default;
                **changed = true;
            }
        },
    );
    gap(ui);
    changed |= crate::ui::combat_rewards::show(ui, *p, &mut s.combat, st, r);
    changed
}
