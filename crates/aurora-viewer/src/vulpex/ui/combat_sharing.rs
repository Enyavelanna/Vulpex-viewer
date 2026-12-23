//! The Sharing tab of the Combat window: who receives your pings and marker
//! sets, whom you accept them from, what is on its way and what arrived.
//! The rules themselves live in `vulpex/app_hooks.rs`; this page only shows them.
use crate::ui::combat_cards::{badge, columns, gap, muted};
use crate::{
    combat::{
        sets::MarkerSet,
        tactical::{Context, Settings, SharingMode},
    },
    theme::Palette,
    ui::widgets,
};
use aurora_i18n::tr;
use egui::{RichText, Vec2, vec2};
use std::collections::BTreeSet;
use uuid::Uuid;

/// True when a setting changed.
/// `goto` asks the window to open another tab (the Sides one).
pub(crate) fn show(
    ui: &mut egui::Ui,
    p: &Palette,
    cfg: &mut Settings,
    context: &Context,
    available: bool,
    goto: &mut Option<usize>,
) -> bool {
    // Each card says whether it changed a setting: sending a set or
    // dismissing a received one touches the session only.
    let mut changed = false;
    ui.add_enabled_ui(available, |ui| {
        changed |= header(ui, p, cfg, context);
        ui.add_space(10.0);
        ui.add_enabled_ui(cfg.share, |ui| {
            columns(
                ui,
                cfg,
                |ui, _| who_card(ui, p, context, goto),
                |ui, cfg| send_card(ui, p, cfg, context),
            );
            gap(ui);
            changed |= inbox_card(ui, p, cfg, context);
        });
    });
    changed
}

/// The members of the active group, when they are known.
fn group_members(context: &Context) -> Option<&BTreeSet<Uuid>> {
    context.active_group.as_ref().and_then(|g| g.members.as_ref())
}

fn teammate_ids(cfg: &Settings) -> BTreeSet<Uuid> {
    cfg.recipients.iter().filter(|(_, on)| **on).map(|(id, _)| *id).collect()
}

/// The friendly residents of our region, the ones a ping can reach.
pub(crate) fn friendly_here(context: &Context) -> usize {
    context.friendly.intersection(&context.here).count()
}

/// How many residents your pings reach; None while the group loads.
fn ping_reach(cfg: &Settings, context: &Context) -> Option<usize> {
    if cfg.ping_audience != crate::combat::sides::AUDIENCE {
        return Some(0);
    }
    (!context.friendly_loading).then(|| friendly_here(context))
}

/// How many residents a marker set reaches; None while the group loads.
fn set_reach(cfg: &Settings, context: &Context) -> Option<usize> {
    let mut ids = teammate_ids(cfg);
    if cfg.sides.active_group {
        ids.extend(group_members(context)?.iter().copied());
    }
    ids.retain(|id| *id != context.me && context.here.contains(id) && !cfg.sides.hostile.contains(id));
    Some(ids.len())
}

/// Why a set cannot be sent to `reach` residents (None: still loading);
/// None when it can.
fn refusal(send_enabled: bool, reach: Option<usize>) -> Option<&'static str> {
    if !send_enabled {
        return Some(tr!("sharing-send-off"));
    }
    match reach {
        None => Some(tr!("sharing-group-loading")),
        Some(0) => Some(tr!("sharing-send-nobody")),
        Some(_) => None,
    }
}

pub(super) fn title(ui: &mut egui::Ui, p: &Palette, icon: &str, text: &str, count: Option<usize>) {
    ui.horizontal(|ui| {
        if let Some(picture) = crate::ui::icons::global(icon) {
            ui.add(egui::Image::new((picture.id(), Vec2::splat(16.0))).tint(p.muted));
        }
        ui.label(RichText::new(text).strong().size(14.0).color(p.ink));
        if let Some(n) = count {
            badge(ui, p, &n.to_string(), p.violet);
        }
    });
}

/// True when a setting changed.
fn header(ui: &mut egui::Ui, p: &Palette, cfg: &mut Settings, context: &Context) -> bool {
    let mut changed = false;
    widgets::surface(ui, p, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(tr!("sharing-mode")).strong().size(15.0).color(p.ink));
        ui.add_space(4.0);
        // One choice instead of a switch and two pills: Off, Receive, Send, Send and receive.
        let modes = [SharingMode::Off, SharingMode::Receive, SharingMode::Send, SharingMode::Both];
        let mut selected = modes.iter().position(|m| *m == cfg.sharing_mode()).unwrap_or(0);
        let choices = [
            (tr!("sharing-mode-off"), false),
            (tr!("sharing-mode-receive"), false),
            (tr!("sharing-mode-send"), false),
            (tr!("sharing-mode-both"), false),
        ];
        if widgets::segmented(ui, p, &mut selected, &choices) {
            cfg.set_sharing_mode(modes[selected]);
            changed = true;
        }
        ui.add_space(4.0);
        muted(ui, p, &summary(cfg, context));
    });
    changed
}

/// The banner under the mode control: what the current mode does right now.
fn summary(cfg: &Settings, context: &Context) -> String {
    let mode = cfg.sharing_mode();
    if mode == SharingMode::Off {
        return tr!("sharing-state-off").to_owned();
    }
    let sends = matches!(mode, SharingMode::Send | SharingMode::Both);
    if sends && ping_reach(cfg, context).is_none() {
        return tr!("sharing-state-loading").to_owned();
    }
    let count = friendly_here(context);
    if count == 0 {
        return tr!("sharing-state-nobody").to_owned();
    }
    match mode {
        SharingMode::Both => tr!("sharing-state-both", count = count),
        SharingMode::Send => tr!("sharing-state-send", count = count),
        _ => tr!("sharing-state-receive").to_owned(),
    }
}

/// Initials on a coloured tile, the colour picked from the resident's id.
pub(super) fn tile(ui: &mut egui::Ui, p: &Palette, id: Uuid, name: &str) {
    let colors = [p.violet, p.teal, p.indigo, p.amber, p.rose];
    let color = colors[id.as_bytes()[0] as usize % colors.len()];
    let initials: String = name
        .split_whitespace()
        .filter_map(|w| w.chars().find(|c| c.is_alphanumeric()))
        .take(2)
        .flat_map(char::to_uppercase)
        .collect();
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, ui.visuals().window_corner_radius, color.gamma_multiply(0.85));
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        if initials.is_empty() { "?".into() } else { initials },
        egui::FontId::proportional(12.5),
        p.on_accent,
    );
}

/// Who receives: the friendly residents, kept in the Sides tab, with the way there.
fn who_card(ui: &mut egui::Ui, p: &Palette, context: &Context, goto: &mut Option<usize>) {
    widgets::surface(ui, p, |ui| {
        ui.set_width(ui.available_width());
        title(ui, p, "heart-handshake", tr!("sharing-who"), Some(friendly_here(context)));
        muted(ui, p, tr!("sharing-who-help"));
        ui.add_space(6.0);
        if widgets::action_button(
            ui,
            p,
            "heart-handshake",
            tr!("sharing-manage-sides"),
            widgets::ActionKind::Flat,
            vec2(0.0, 28.0),
        )
        .clicked()
        {
            *goto = Some(crate::ui::combat_window::SIDES_TAB);
        }
    });
}

fn send_card(ui: &mut egui::Ui, p: &Palette, cfg: &mut Settings, context: &Context) {
    widgets::surface(ui, p, |ui| {
        ui.set_width(ui.available_width());
        title(ui, p, "send-filled", tr!("sharing-send-title"), None);
        let name = cfg.active_set_name();
        let selected = cfg.markers.iter().filter(|m| m.selected).count();
        muted(
            ui,
            p,
            &tr!(
                "sharing-send-set",
                name = if name.is_empty() { "—".to_owned() } else { name },
                count = cfg.markers.len().to_string(),
                selected = selected.to_string()
            ),
        );
        let reach = set_reach(cfg, context);
        let reason = refusal(cfg.send_enabled, reach);
        let can = reason.is_none() && cfg.available();
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            let size = vec2(0.0, 28.0);
            if widgets::action_button_if(
                ui,
                p,
                "send-filled",
                tr!("tactical-send"),
                widgets::ActionKind::Primary,
                size,
                can && selected > 0,
            )
            .clicked()
            {
                cfg.send_markers(true);
            }
            if widgets::action_button_if(
                ui,
                p,
                "share",
                tr!("tactical-send-set"),
                widgets::ActionKind::Flat,
                size,
                can && !cfg.markers.is_empty(),
            )
            .clicked()
            {
                cfg.send_markers(false);
            }
        });
        if let Some(reason) = reason {
            muted(ui, p, reason);
        } else if let Some(n) = reach {
            muted(ui, p, &tr!("sharing-send-reach", count = n));
        }
        if !cfg.session.set_outgoing.is_empty() && cfg.session.set_total > 0 {
            let done = cfg.session.set_total - cfg.session.set_outgoing.len().min(cfg.session.set_total);
            let text = tr!(
                "sharing-progress",
                done = done.to_string(),
                total = cfg.session.set_total.to_string()
            );
            ui.add_space(4.0);
            widgets::progress(
                ui,
                p,
                "sharing-progress",
                done as f32 / cfg.session.set_total as f32,
                ui.available_width(),
                &text,
                None,
            );
        }
        if cfg.session.share_error {
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(tr!("tactical-share-error")).color(p.warn)).wrap());
        }
    });
}

/// Adds a received set to this region's, the active one staying active.
/// False when there is no region to hold it.
fn keep(cfg: &mut Settings, set: MarkerSet) -> bool {
    let Some(key) = cfg.current_region.clone() else {
        return false;
    };
    let region = cfg.library.region_mut(&key, &cfg.current_region_name);
    let active = region.active;
    region.add_layered(set.name, &set.markers, &set.layers);
    region.active = active;
    true
}

/// True when a received set was kept (the library changed).
fn inbox_card(ui: &mut egui::Ui, p: &Palette, cfg: &mut Settings, context: &Context) -> bool {
    let mut changed = false;
    widgets::surface(ui, p, |ui| {
        ui.set_width(ui.available_width());
        let count = cfg.session.inbox.previews.len();
        title(ui, p, "inbox", tr!("sharing-inbox"), (count > 0).then_some(count));
        if !cfg.receive_enabled {
            muted(ui, p, tr!("sharing-summary-not-receiving"));
        }
        if count == 0 {
            muted(ui, p, tr!("sharing-inbox-empty"));
            return;
        }
        let in_region = cfg.current_region.is_some();
        let mut remove = None;
        for (index, set) in cfg.session.inbox.previews.iter().enumerate() {
            ui.add_space(4.0);
            widgets::surface(ui, p, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(&set.name).strong().color(p.ink));
                let sender = cfg
                    .session
                    .inbox
                    .senders
                    .get(&set.id)
                    .map(|id| context.name_of(id))
                    .unwrap_or_else(|| "…".into());
                let shapes: BTreeSet<&str> = set.markers.iter().map(|m| m.shape().label()).collect();
                muted(
                    ui,
                    p,
                    &tr!(
                        "sharing-inbox-line",
                        sender = sender,
                        count = set.markers.len().to_string(),
                        shapes = shapes.into_iter().collect::<Vec<_>>().join(", ")
                    ),
                );
                ui.horizontal(|ui| {
                    let save = widgets::action_button_if(
                        ui,
                        p,
                        "download-filled",
                        tr!("tactical-import-copy"),
                        widgets::ActionKind::Primary,
                        vec2(0.0, 26.0),
                        in_region,
                    );
                    let save = if in_region {
                        save
                    } else {
                        save.on_disabled_hover_text(tr!("tactical-set-region-required"))
                    };
                    if save.clicked() {
                        remove = Some((index, true));
                    }
                    if widgets::action_button(ui, p, "x", tr!("sharing-dismiss"), widgets::ActionKind::Flat, vec2(0.0, 26.0)).clicked() {
                        remove = Some((index, false));
                    }
                });
            });
        }
        if let Some((index, save)) = remove {
            let set = cfg.session.inbox.previews.remove(index);
            cfg.session.inbox.senders.remove(&set.id);
            changed |= save && keep(cfg, set);
        }
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::{sets::RegionKey, tactical::Layer};

    #[test]
    fn a_set_reaches_only_those_of_the_region() {
        let id = Uuid::from_u128;
        let mut cfg = Settings::default();
        cfg.sides.active_group = false;
        for n in [2, 3, 4] {
            cfg.recipients.insert(id(n), true);
        }
        cfg.sides.hostile.insert(id(3));
        let mut context = Context {
            me: id(1),
            ..Context::default()
        };
        assert_eq!(set_reach(&cfg, &context), Some(0), "all of them elsewhere");
        assert_eq!(refusal(true, Some(0)), Some(tr!("sharing-send-nobody")));
        context.here = [1, 2, 3, 9].map(id).into();
        assert_eq!(set_reach(&cfg, &context), Some(1));
        assert_eq!(refusal(true, Some(1)), None);
        assert_eq!(refusal(false, Some(1)), Some(tr!("sharing-send-off")));
        assert_eq!(refusal(true, None), Some(tr!("sharing-group-loading")));
    }

    #[test]
    fn a_received_set_keeps_its_layers_and_leaves_the_active_set_alone() {
        let mut cfg = Settings::default();
        let layer = |name: &str| Layer {
            name: name.into(),
            ..Layer::default()
        };
        let layers = vec![layer("a"), layer("b"), layer("c"), layer("d")];
        let received = || MarkerSet {
            id: Uuid::new_v4(),
            name: "Attack".into(),
            markers: Vec::new(),
            layers: layers.clone(),
        };
        assert!(!keep(&mut cfg, received()), "no region to hold it");
        let key = RegionKey {
            grid: "grid".into(),
            region: 1,
        };
        cfg.enter_region(key.clone(), "Region");
        let mine = cfg.library.region_mut(&key, "Region").add("Mine".into(), &[]);
        assert!(keep(&mut cfg, received()));
        let region = cfg.library.region(&key).expect("region");
        assert_eq!(region.active, Some(mine));
        assert_eq!(region.sets[1].layers, layers);
    }
}
