//! The Pings page: pings and the marker sets.
use super::*;

pub(super) fn marker_sets(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, st: &mut OptionsUi, defaults: &Settings) -> bool {
    let mut changed = false;
    let off = tools_off(s);
    let d = &defaults.maps.tactical;
    columns(
        ui,
        &mut (s, st, &mut changed),
        |ui, (s, _, changed)| {
            Card::new("map-pin-filled", tr!("combat-page-sets")).show(ui, p, |ui| {
                crate::combat::tactical::sets_panel(ui, p, &mut s.maps.tactical);
            });
            gap(ui);
            let t = &mut s.maps.tactical;
            let modified = (t.enabled, t.labels, t.size) != (d.enabled, d.labels, d.size);
            ui.add_enabled_ui(!off, |ui| {
                if Card::new("eye-filled", tr!("tactical-on-map"))
                    .modified(modified)
                    .show(ui, p, |ui| {
                        **changed |= crate::combat::tactical::marker_display(ui, p, t);
                    })
                {
                    before_tactical(t, tr!("tactical-on-map"));
                    (t.enabled, t.labels, t.size) = (d.enabled, d.labels, d.size);
                    **changed = true;
                }
            });
        },
        |ui, (s, st, changed)| {
            let count = s.maps.tactical.markers.len();
            let card = Card::new("map-pin-filled", tr!("tactical-markers-list"));
            let card = if count > 0 { card.badge(count.to_string()) } else { card };
            card.show(ui, p, |ui| {
                if count == 0 {
                    muted(ui, p, tr!("tactical-markers-empty"));
                }
                **changed |= crate::combat::tactical::marker_list(ui, p, &st.tactical_context, &mut s.maps.tactical);
            });
        },
    );
    changed
}

pub(super) fn pings(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, st: &mut OptionsUi, d: &Settings, r: &mut OptionsResult) -> bool {
    let mut changed = false;
    columns(
        ui,
        &mut (s, st, &mut changed, r),
        |ui, (s, _, changed, _)| {
            let off = tools_off(s);
            let t = &mut s.maps.tactical;
            let dt = &d.maps.tactical;
            ui.add_enabled_ui(!off, |ui| {
                let placing = (t.pings_enabled, t.key.clone(), t.hold_ms, t.seconds);
                if Card::new("flag-filled", tr!("ping-group-placing"))
                    .help(tr!("ping-gesture-help"))
                    .modified(placing != (dt.pings_enabled, dt.key.clone(), dt.hold_ms, dt.seconds))
                    .show(ui, p, |ui| {
                        **changed |= switch_row(ui, p, &mut t.pings_enabled, tr!("tactical-pings"), "");
                        let on = t.pings_enabled;
                        **changed |= under(ui, on, |ui| {
                            field_row(ui, tr!("ping-key"), tr!("tactical-key"), |ui| {
                                let label = if t.session.capture_key {
                                    tr!("ping-key-press").to_owned()
                                } else {
                                    t.input().label()
                                };
                                if ui.button(label).clicked() {
                                    t.session.capture_key = true;
                                }
                                false
                            });
                            let mut any = slider_row(
                                ui,
                                tr!("tactical-hold"),
                                tr!("tactical-hold-help"),
                                &mut t.hold_ms,
                                150.0..=800.0,
                                " ms",
                            );
                            any |= slider_row(
                                ui,
                                tr!("ping-duration"),
                                tr!("ping-duration-help"),
                                &mut t.seconds,
                                1.0..=60.0,
                                " s",
                            );
                            any
                        });
                    })
                {
                    before_tactical(t, tr!("ping-group-placing"));
                    (t.pings_enabled, t.key, t.hold_ms, t.seconds) = (dt.pings_enabled, dt.key.clone(), dt.hold_ms, dt.seconds);
                    **changed = true;
                }
            });
            gap(ui);
            let off = tools_off(s) || !s.maps.tactical.pings_enabled;
            let t = &mut s.maps.tactical;
            ui.add_enabled_ui(!off, |ui| {
                let aiming = (t.auto_contact, t.double_tap, t.aim_fade);
                if Card::new("crosshair", tr!("ping-group-aiming"))
                    .modified(aiming != (dt.auto_contact, dt.double_tap, dt.aim_fade))
                    .show(ui, p, |ui| {
                        **changed |= switch_row(ui, p, &mut t.auto_contact, tr!("ping-auto-contact"), "");
                        **changed |= switch_row(ui, p, &mut t.double_tap, tr!("ping-double-tap"), "");
                        **changed |= switch_row(ui, p, &mut t.aim_fade, tr!("ping-aim-fade"), "");
                    })
                {
                    before_tactical(t, tr!("ping-group-aiming"));
                    (t.auto_contact, t.double_tap, t.aim_fade) = (dt.auto_contact, dt.double_tap, dt.aim_fade);
                    **changed = true;
                }
                gap(ui);
                if Card::new("eye-filled", tr!("ping-group-screen"))
                    .modified((t.offscreen_pings, t.distances, t.label_plate) != (dt.offscreen_pings, dt.distances, dt.label_plate))
                    .show(ui, p, |ui| {
                        **changed |= switch_row(
                            ui,
                            p,
                            &mut t.offscreen_pings,
                            tr!("tactical-offscreen-pings"),
                            tr!("tactical-offscreen-pings-help"),
                        );
                        **changed |= switch_row(ui, p, &mut t.distances, tr!("tactical-distances"), "");
                        let mut percent = (t.label_plate.clamp(0.0, 1.0) * 100.0).round() as i32;
                        let readable = (crate::combat::navigation::READABLE_PLATE * 100.0).round() as i64;
                        let help = tr!("ping-label-plate-help", percent = readable);
                        if slider_row(ui, tr!("ping-label-plate"), &help, &mut percent, 0..=100, " %") {
                            t.label_plate = percent as f32 / 100.0;
                            **changed = true;
                        }
                    })
                {
                    before_tactical(t, tr!("ping-group-screen"));
                    (t.offscreen_pings, t.distances, t.label_plate) = (dt.offscreen_pings, dt.distances, dt.label_plate);
                    **changed = true;
                }
            });
        },
        |ui, (s, st, changed, r)| {
            let off = tools_off(s) || !s.maps.tactical.pings_enabled;
            let t = &mut s.maps.tactical;
            let dt = &d.maps.tactical;
            ui.add_enabled_ui(!off, |ui| {
                if Card::new("palette-filled", tr!("ping-group-kinds"))
                    .modified(t.colors != dt.colors || t.icons != dt.icons)
                    .show(ui, p, |ui| {
                        for kind in 0..4 {
                            field_row(ui, crate::combat::tactical::kind_name(kind), "", |ui| {
                                crate::combat::tactical::kind_style(ui, p, t, kind)
                            });
                        }
                    })
                {
                    before_tactical(t, tr!("ping-group-kinds"));
                    (t.colors, t.icons) = (dt.colors, dt.icons.clone());
                    **changed = true;
                }
                gap(ui);
                let sound = (t.ping_sound, t.sound_asset.clone(), t.sound_volume);
                if Card::new("volume", tr!("ping-group-sound"))
                    .modified(sound != (dt.ping_sound, dt.sound_asset.clone(), dt.sound_volume))
                    .show(ui, p, |ui| {
                        **changed |= switch_row(ui, p, &mut t.ping_sound, tr!("ping-sound"), "");
                        let on = t.ping_sound;
                        let mut test = None;
                        **changed |= under(ui, on, |ui| {
                            let (any, play) = asset_row(ui, p, tr!("combat-sound-uuid"), &mut t.sound_asset, tr!("combat-test-sound"));
                            test = play;
                            any | percent_row(ui, tr!("combat-volume"), "", &mut t.sound_volume, 0.0..=1.0)
                        });
                        if let Some(id) = test {
                            r.combat_test_sound = Some((id, t.sound_volume));
                        }
                    })
                {
                    before_tactical(t, tr!("ping-group-sound"));
                    (t.ping_sound, t.sound_asset, t.sound_volume) = (dt.ping_sound, dt.sound_asset.clone(), dt.sound_volume);
                    **changed = true;
                }
            });
            gap(ui);
            let remaining = t
                .session
                .last_ping
                .map(|at| (3.0 - at.elapsed().as_secs_f32()).max(0.0))
                .unwrap_or(0.0);
            let active = t.session.pings.len();
            let card = Card::new("history", tr!("ping-group-status"));
            let card = if active > 0 { card.badge(active.to_string()) } else { card };
            card.show(ui, p, |ui| {
                let text = if remaining > 0.0 {
                    tr!("ping-cooldown-left", seconds = format!("{remaining:.1}"))
                } else {
                    tr!("tactical-cooldown").to_owned()
                };
                muted(ui, p, &text);
                crate::combat::ping_ui::active(ui, p, t, &st.tactical_context.identities);
            });
        },
    );
    changed
}
