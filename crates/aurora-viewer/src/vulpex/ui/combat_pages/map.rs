//! The Map page: the mini-map tools and how the radar reads and looks.
use super::*;

/// What the radar draws and how far it reaches: your level, the prims
/// above and below, the contacts far off.
fn radar_contents(ui: &mut egui::Ui, p: &Palette, t: &mut Tactical) -> bool {
    use crate::combat::tactical_map::{BELOW_LIMIT_MAX, BELOW_LIMIT_MIN, HIDE_HEIGHT_MAX, HIDE_HEIGHT_MIN, LEVEL_BAND_MAX, LEVEL_BAND_MIN};
    slider_row(
        ui,
        tr!("tactical-map-level"),
        tr!("tactical-map-level-help"),
        &mut t.level_band,
        LEVEL_BAND_MIN..=LEVEL_BAND_MAX,
        " m",
    ) | switch_row(
        ui,
        p,
        &mut t.map_limit_below,
        tr!("tactical-map-limit-below"),
        tr!("tactical-map-limit-below-help"),
    ) | under(ui, t.map_limit_below, |ui| {
        slider_row(
            ui,
            tr!("tactical-map-below-limit"),
            tr!("tactical-map-below-limit-help"),
            &mut t.map_below_limit,
            BELOW_LIMIT_MIN..=BELOW_LIMIT_MAX,
            " m",
        )
    }) | switch_row(
        ui,
        p,
        &mut t.map_show_invisible,
        tr!("tactical-map-show-invisible"),
        tr!("tactical-map-show-invisible-help"),
    ) | switch_row(
        ui,
        p,
        &mut t.map_levels,
        tr!("tactical-map-levels"),
        tr!("tactical-map-levels-help"),
    ) | switch_row(
        ui,
        p,
        &mut t.hide_far_height,
        tr!("tactical-map-hide-far"),
        tr!("tactical-map-hide-far-help"),
    ) | under(ui, t.hide_far_height, |ui| {
        slider_row(
            ui,
            tr!("tactical-map-hide-height"),
            tr!("tactical-map-hide-height-help"),
            &mut t.hide_height,
            HIDE_HEIGHT_MIN..=HIDE_HEIGHT_MAX,
            " m",
        )
    })
}

/// How the radar is painted: colours, opacity and the overlays.
fn radar_look(ui: &mut egui::Ui, p: &Palette, t: &mut Tactical) -> bool {
    use crate::combat::tactical_map::{BACKGROUND_MIN, FILL_OPACITY_MIN, OVERLAY_OPACITY_MIN};
    // one overlay: how opaque and in which colour, greyed while it is hidden
    let overlay = |ui: &mut egui::Ui, on: bool, id: &str, opacity: &mut f32, color: &mut [u8; 4]| {
        under(ui, on, |ui| {
            percent_row(ui, tr!("combat-opacity"), "", opacity, OVERLAY_OPACITY_MIN..=1.0)
                | color_row(ui, p, id, tr!("common-color"), color, false)
        })
    };
    switch_row(
        ui,
        p,
        &mut t.map_color_prims,
        tr!("tactical-map-color-prims"),
        tr!("tactical-map-color-prims-help"),
    ) | percent_row(
        ui,
        tr!("tactical-map-background"),
        tr!("tactical-map-background-help"),
        &mut t.map_background,
        BACKGROUND_MIN..=1.0,
    ) | percent_row(
        ui,
        tr!("tactical-map-fill-opacity"),
        tr!("tactical-map-fill-opacity-help"),
        &mut t.map_fill_opacity,
        FILL_OPACITY_MIN..=1.0,
    ) | switch_row(
        ui,
        p,
        &mut t.map_clear_outside,
        tr!("tactical-map-clear-outside"),
        tr!("tactical-map-clear-outside-help"),
    ) | switch_row(ui, p, &mut t.map_grid, tr!("tactical-map-grid"), tr!("tactical-map-grid-help"))
        | overlay(ui, t.map_grid, "map-grid-color", &mut t.map_grid_opacity, &mut t.map_grid_color)
        | switch_row(ui, p, &mut t.map_rings, tr!("tactical-map-rings"), tr!("tactical-map-rings-help"))
        | overlay(ui, t.map_rings, "map-rings-color", &mut t.map_rings_opacity, &mut t.map_rings_color)
        | switch_row(ui, p, &mut t.map_names, tr!("tactical-map-names"), tr!("tactical-map-names-help"))
}

pub(super) fn minimap(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, st: &mut OptionsUi, d: &Settings) -> bool {
    let mut changed = false;
    columns(
        ui,
        &mut (s, st, &mut changed),
        |ui, (s, _, changed)| {
            let off = !s.combat.enabled;
            let t = &mut s.maps.tactical;
            let dt = &d.maps.tactical;
            ui.add_enabled_ui(!off, |ui| {
                if Card::new("map", tr!("tactical-title"))
                    .modified(t.tools_enabled != dt.tools_enabled)
                    .show(ui, p, |ui| {
                        **changed |= switch_row(ui, p, &mut t.tools_enabled, tr!("tactical-tools"), tr!("tactical-tools-note"));
                    })
                {
                    before_tactical(t, tr!("tactical-title"));
                    t.tools_enabled = dt.tools_enabled;
                    **changed = true;
                }
            });
            let off = tools_off(s);
            let t = &mut s.maps.tactical;
            ui.add_enabled_ui(!off, |ui| {
                if Card::new("radar-filled", tr!("tactical-radar-contents-title"))
                    .modified(
                        t.level_band != dt.level_band
                            || t.map_limit_below != dt.map_limit_below
                            || t.map_below_limit != dt.map_below_limit
                            || t.map_show_invisible != dt.map_show_invisible
                            || t.map_levels != dt.map_levels
                            || t.hide_far_height != dt.hide_far_height
                            || t.hide_height != dt.hide_height,
                    )
                    .show(ui, p, |ui| {
                        **changed |= radar_contents(ui, p, t);
                    })
                {
                    before_tactical(t, tr!("tactical-radar-contents-title"));
                    (t.level_band, t.map_limit_below, t.map_below_limit) = (dt.level_band, dt.map_limit_below, dt.map_below_limit);
                    (t.map_show_invisible, t.map_levels) = (dt.map_show_invisible, dt.map_levels);
                    (t.hide_far_height, t.hide_height) = (dt.hide_far_height, dt.hide_height);
                    **changed = true;
                }
            });
        },
        |ui, (s, _, changed)| {
            let off = tools_off(s);
            let t = &mut s.maps.tactical;
            let dt = &d.maps.tactical;
            ui.add_enabled_ui(!off, |ui| {
                if Card::new("palette-filled", tr!("tactical-radar-look-title"))
                    .modified(
                        t.map_color_prims != dt.map_color_prims
                            || t.map_background != dt.map_background
                            || t.map_fill_opacity != dt.map_fill_opacity
                            || t.map_clear_outside != dt.map_clear_outside
                            || t.map_grid != dt.map_grid
                            || t.map_grid_color != dt.map_grid_color
                            || t.map_grid_opacity != dt.map_grid_opacity
                            || t.map_rings != dt.map_rings
                            || t.map_rings_color != dt.map_rings_color
                            || t.map_rings_opacity != dt.map_rings_opacity
                            || t.map_names != dt.map_names,
                    )
                    .show(ui, p, |ui| {
                        **changed |= radar_look(ui, p, t);
                    })
                {
                    before_tactical(t, tr!("tactical-radar-look-title"));
                    (t.map_color_prims, t.map_background) = (dt.map_color_prims, dt.map_background);
                    (t.map_fill_opacity, t.map_clear_outside) = (dt.map_fill_opacity, dt.map_clear_outside);
                    (t.map_grid, t.map_grid_color, t.map_grid_opacity) = (dt.map_grid, dt.map_grid_color, dt.map_grid_opacity);
                    (t.map_rings, t.map_rings_color, t.map_rings_opacity) = (dt.map_rings, dt.map_rings_color, dt.map_rings_opacity);
                    t.map_names = dt.map_names;
                    **changed = true;
                }
            });
        },
    );
    changed
}
