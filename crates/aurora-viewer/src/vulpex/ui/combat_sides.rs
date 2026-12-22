//! The Sides tab of the Combat window: who stands with you and who stands
//! against you. The group you wear can be friendly by its member list, a
//! group title around you can be marked friendly or hostile, and a
//! resident's stance set by name always overrides their groups. Friendly
//! residents receive your pings, may send you theirs, and the mini-map
//! draws every class in its own colour and shape. The rules live in
//! `combat/sides.rs`; the pings are sent by `app/bridge.rs`.
use crate::ui::{
    combat_cards::{badge, color_row, columns, confirm, gap, muted, switch_row},
    combat_sharing::{tile, title},
};
use crate::{
    combat::{
        sides::{AUDIENCE, Class, Sides, Stance},
        tactical::{Context, Nearby, Settings, distance_text},
    },
    theme::Palette,
    ui::widgets,
};
use aurora_i18n::tr;
use egui::{RichText, vec2};
use std::collections::BTreeMap;
use uuid::Uuid;

/// The stances of a segmented selector, in its order.
const STANCES: [Stance; 3] = [Stance::Auto, Stance::Friendly, Stance::Hostile];

/// The tab's own state: the search of the residents list.
#[derive(Default)]
pub(crate) struct View {
    search: String,
    editor: Option<ColorDraft>,
    /// "Clear marks" was pressed: its confirmation is open.
    confirm_clear: bool,
    /// Profile pictures already loaded, filled by the window each frame.
    pub(crate) pics: std::collections::HashMap<Uuid, egui::TextureHandle>,
    /// Residents whose picture the list wants; the viewer drains it.
    pub(crate) wanted: std::collections::HashSet<Uuid>,
}

/// One resident of the list.
struct Entry {
    id: Uuid,
    name: String,
    detail: String,
    distance: Option<f32>,
    /// Their stance by name, over their groups.
    stance: Stance,
    /// The effective side after group rules.
    class: Class,
    away: bool,
    title: Option<String>,
}

/// One group title of the list: how many residents around wear it.
struct TitleRow {
    /// What the row is called: the title, or the name of the group it belongs to.
    label: String,
    /// The titles a stance on this row is set on: all the role titles of a
    /// known group, or the one title.
    titles: Vec<String>,
    count: usize,
    here: bool,
}

/// Something is declared: a resident's stance or a title's, the worn group,
/// or another friendly group.
fn declared(cfg: &Settings) -> bool {
    cfg.recipients.values().any(|on| *on)
        || !cfg.sides.hostile.is_empty()
        || cfg.sides.active_group
        || !cfg.sides.groups.is_empty()
        || !cfg.sides.friendly_titles.is_empty()
        || !cfg.sides.hostile_titles.is_empty()
}

/// The residents with a stance of their own, friendly or hostile.
fn count_marks(cfg: &Settings) -> usize {
    cfg.recipients.values().filter(|on| **on).count() + cfg.sides.hostile.len()
}

/// The shape of a class on the mini-map, so a side stays readable without
/// the colours. The names are the Tabler icons of `ui/icons.rs`; the filled
/// variants are registered by its `svg_list!`.
fn class_icon_name(class: Class) -> &'static str {
    match class {
        Class::Friendly => "circle-check-filled",
        Class::Hostile => "alert-triangle-filled",
        Class::Unmarked => "help-circle-filled",
    }
}

/// The colour a class is drawn in, the user's own setting.
fn class_colour(cfg: &Settings, class: Class) -> egui::Color32 {
    match class {
        Class::Friendly => crate::combat::color(cfg.sides.friendly_color),
        Class::Hostile => crate::combat::color(cfg.sides.hostile_color),
        Class::Unmarked => crate::combat::color(cfg.sides.unmarked_color),
    }
}

/// The accessibility name of a class, for the shape's tooltip.
fn class_tooltip(class: Class) -> String {
    match class {
        Class::Friendly => tr!("sides-class-friendly").to_owned(),
        Class::Hostile => tr!("sides-class-hostile").to_owned(),
        Class::Unmarked => tr!("sides-class-unmarked").to_owned(),
    }
}

/// A class shape in its own colour, with its name on hover.
fn class_icon(ui: &mut egui::Ui, class: Class, colour: egui::Color32, tip: &str) {
    if let Some(picture) = crate::ui::icons::global(class_icon_name(class)) {
        ui.add(egui::Image::new((picture.id(), egui::Vec2::splat(14.0))).tint(colour))
            .on_hover_text(tip);
    }
}

/// A summary badge with the shape of its class before it.
fn class_badge(ui: &mut egui::Ui, p: &Palette, cfg: &Settings, class: Class, text: &str) {
    class_icon(ui, class, class_colour(cfg, class), &class_tooltip(class));
    badge(ui, p, text, class_colour(cfg, class));
}

/// How many residents around you fall in each class.
fn classes(cfg: &Settings, context: &Context) -> (usize, usize, usize) {
    let ticked = |id: &Uuid| cfg.recipients.get(id) == Some(&true);
    let mut counts = (0, 0, 0);
    for n in &context.nearby {
        match cfg
            .sides
            .classify(&n.id, ticked(&n.id), n.title.as_deref(), context.friendly.contains(&n.id))
        {
            Class::Friendly => counts.0 += 1,
            Class::Hostile => counts.1 += 1,
            Class::Unmarked => counts.2 += 1,
        }
    }
    counts
}

/// The explicit stances first: hostile, then friendly, then the rest.
fn stance_rank(stance: Stance) -> usize {
    match stance {
        Stance::Hostile => 0,
        Stance::Friendly => 1,
        Stance::Auto => 2,
    }
}

/// True when a setting changed.
pub(crate) fn show(
    ui: &mut egui::Ui,
    p: &Palette,
    cfg: &mut Settings,
    context: &Context,
    available: bool,
    view: &mut View,
    goto: &mut Option<usize>,
) -> bool {
    // Each card says whether it changed a setting.
    let mut changed = false;
    changed |= ColorDraft::show(&mut view.editor, ui.ctx(), p, cfg);
    let declared_before = declared(cfg);
    ui.add_enabled_ui(available, |ui| {
        changed |= header(ui, p, cfg, context);
        ui.add_space(10.0);
        ui.add_enabled_ui(cfg.sides.enabled, |ui| {
            // the residents, the longest list, have a column with the short
            // pings card; the groups go under the colours
            columns(
                ui,
                &mut (&mut *cfg, &mut changed),
                |ui, (cfg, changed)| {
                    **changed |= legend(ui, p, cfg);
                    gap(ui);
                    **changed |= groups(ui, p, cfg, context);
                },
                |ui, (cfg, changed)| {
                    pings_card(ui, p, cfg, goto);
                    gap(ui);
                    **changed |= residents(ui, p, cfg, context, view);
                },
            );
        });
    });
    // The first mark turns the sharing of pings on, so that it is shared at once.
    if !declared_before && declared(cfg) && cfg.sides.enabled {
        cfg.share = true;
        if cfg.ping_audience == 0 {
            cfg.ping_audience = AUDIENCE;
        }
        changed = true;
    }
    changed
}

/// True when the master switch flipped. The badges count the residents
/// around you by the class the rules give them now.
fn header(ui: &mut egui::Ui, p: &Palette, cfg: &mut Settings, context: &Context) -> bool {
    let mut changed = false;
    widgets::surface(ui, p, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            changed |= widgets::switch(ui, p, &mut cfg.sides.enabled).changed();
            ui.label(RichText::new(tr!("sides-title")).strong().size(15.0).color(p.ink));
            let (friendly, hostile, unmarked) = classes(cfg, context);
            class_badge(ui, p, cfg, Class::Friendly, &tr!("sides-summary-friendly", count = friendly));
            class_badge(ui, p, cfg, Class::Hostile, &tr!("sides-summary-hostile", count = hostile));
            class_badge(ui, p, cfg, Class::Unmarked, &tr!("sides-summary-unmarked", count = unmarked));
        });
        ui.add_space(4.0);
        muted(ui, p, tr!("sides-overview"));
        if context.friendly_loading {
            muted(ui, p, tr!("sides-group-loading"));
        }
    });
    changed
}

/// Where your pings go, read-only: the Sharing page holds the choice.
fn pings_card(ui: &mut egui::Ui, p: &Palette, cfg: &Settings, goto: &mut Option<usize>) {
    widgets::surface(ui, p, |ui| {
        ui.set_width(ui.available_width());
        title(ui, p, "share", tr!("sides-pings"), None);
        ui.add_space(4.0);
        let state = if cfg.sending() && cfg.ping_audience == AUDIENCE {
            tr!("sides-pings-state-sending")
        } else {
            tr!("sides-pings-state-off")
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr!("sides-pings-state", state = state)).color(p.ink));
            if widgets::action_button(
                ui,
                p,
                "share",
                tr!("sides-manage-sharing"),
                widgets::ActionKind::Flat,
                egui::vec2(0.0, 28.0),
            )
            .clicked()
            {
                *goto = Some(crate::ui::combat_window::SHARING_TAB);
            }
        });
        if !cfg.pings_enabled {
            ui.add(egui::Label::new(RichText::new(tr!("sides-pings-off")).color(p.warn)).wrap());
        }
    });
}

/// True when a mini-map colour changed. The shape before each row keeps the
/// classes apart without the colours; the swatch is the colour the mini-map
/// draws the class in.
fn legend(ui: &mut egui::Ui, p: &Palette, cfg: &mut Settings) -> bool {
    let mut changed = false;
    widgets::surface(ui, p, |ui| {
        ui.set_width(ui.available_width());
        title(ui, p, "map", tr!("sides-minimap"), None);
        ui.add_space(4.0);
        muted(ui, p, tr!("sides-legend-help"));
        ui.add_space(6.0);
        let friendly = cfg.sides.friendly_color;
        changed |= legend_row(
            ui,
            p,
            Class::Friendly,
            "sides-color-friendly",
            tr!("sides-color-friendly"),
            friendly,
            &mut cfg.sides.friendly_color,
        );
        let hostile = cfg.sides.hostile_color;
        changed |= legend_row(
            ui,
            p,
            Class::Hostile,
            "sides-color-hostile",
            tr!("sides-color-hostile"),
            hostile,
            &mut cfg.sides.hostile_color,
        );
        let unmarked = cfg.sides.unmarked_color;
        changed |= legend_row(
            ui,
            p,
            Class::Unmarked,
            "sides-color-unmarked",
            tr!("sides-color-unmarked"),
            unmarked,
            &mut cfg.sides.unmarked_color,
        );
    });
    changed
}

/// One class of the legend: its shape in its colour, its name, and the
/// colour itself. True when that colour changed.
fn legend_row(ui: &mut egui::Ui, p: &Palette, class: Class, id: &str, label: &str, colour: [u8; 4], value: &mut [u8; 4]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        class_icon(ui, class, crate::combat::color(colour), &class_tooltip(class));
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            changed = color_row(ui, p, id, label, value, false);
        });
    });
    changed
}

/// True when the worn group or a group title changed.
fn groups(ui: &mut egui::Ui, p: &Palette, cfg: &mut Settings, context: &Context) -> bool {
    let mut changed = false;
    widgets::surface(ui, p, |ui| {
        ui.set_width(ui.available_width());
        title(ui, p, "users-group", tr!("sides-groups"), None);
        ui.add_space(4.0);
        muted(ui, p, tr!("sides-groups-help"));
        ui.add_space(6.0);
        // The group you wear, friendly by its member list.
        match &context.active_group {
            None => muted(ui, p, tr!("sharing-no-group")),
            Some(group) => {
                ui.label(RichText::new(&group.name).strong().color(p.ink));
                let line = match &group.members {
                    None => tr!("sides-group-loading").to_owned(),
                    Some(members) => tr!(
                        "sharing-group-members",
                        count = members.len().to_string(),
                        nearby = context.nearby.iter().filter(|n| members.contains(&n.id)).count().to_string()
                    ),
                };
                muted(ui, p, &line);
                if switch_row(
                    ui,
                    p,
                    &mut cfg.sides.active_group,
                    tr!("sides-worn-group"),
                    tr!("sides-worn-group-help"),
                ) {
                    changed = true;
                }
            }
        }
        // One group switch for pings and marker sets: the sets follow the friendly group.
        changed |= cfg.share_group != cfg.sides.active_group;
        cfg.share_group = cfg.sides.active_group;
        ui.add_space(10.0);
        changed |= group_titles(ui, p, cfg, context);
    });
    changed
}

/// One row per group title around you, and the titles you marked whose
/// bearers are not around any more. True when a title's stance changed.
fn group_titles(ui: &mut egui::Ui, p: &Palette, cfg: &mut Settings, context: &Context) -> bool {
    let mut changed = false;
    // The titles folded as the rules fold them, and how many residents wear each.
    let mut around: BTreeMap<String, usize> = BTreeMap::new();
    for n in &context.nearby {
        let folded = Sides::folded(n.title.as_deref().unwrap_or_default());
        if folded.is_empty() {
            continue;
        }
        *around.entry(folded).or_default() += 1;
    }
    // Residents show the title of their role, not the name of their group:
    // the roles of the group you wear tell which titles are that group's.
    let mut rows: Vec<TitleRow> = Vec::new();
    let mut covered: std::collections::BTreeSet<&String> = std::collections::BTreeSet::new();
    if let Some(group) = &context.active_group
        && !group.titles.is_empty()
    {
        let count: usize = group.titles.iter().filter_map(|t| around.get(t)).sum();
        let marked = group.titles.iter().any(|t| cfg.sides.title_stance(t) != Stance::Auto);
        if count > 0 || marked {
            rows.push(TitleRow {
                label: group.name.clone(),
                titles: group.titles.iter().cloned().collect(),
                count,
                here: count > 0,
            });
        }
        covered.extend(group.titles.iter());
    }
    for (title, count) in &around {
        if !covered.contains(title) {
            rows.push(TitleRow {
                label: title.clone(),
                titles: vec![title.clone()],
                count: *count,
                here: true,
            });
        }
    }
    // A stance you set on a title that nobody around wears any more.
    for title in cfg.sides.friendly_titles.iter().chain(cfg.sides.hostile_titles.iter()) {
        if !around.contains_key(title) && !covered.contains(title) {
            rows.push(TitleRow {
                label: title.clone(),
                titles: vec![title.clone()],
                count: 0,
                here: false,
            });
        }
    }
    // The marked titles first, the ones around you before the ones away,
    // then the fullest groups, then by name.
    rows.sort_by(|a, b| {
        stance_rank(row_stance(&cfg.sides, a))
            .cmp(&stance_rank(row_stance(&cfg.sides, b)))
            .then(usize::from(b.here).cmp(&usize::from(a.here)))
            .then(b.count.cmp(&a.count))
            .then_with(|| a.label.cmp(&b.label))
    });
    if rows.is_empty() {
        muted(ui, p, tr!("sides-groups-none"));
        return changed;
    }
    crate::ui::scroll_area::ScrollArea::vertical()
        .id_salt("sides-groups")
        .max_height(380.0)
        .show(ui, |ui| {
            for row in &rows {
                let before = row_stance(&cfg.sides, row);
                let mut stance = before;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&row.label).color(if row.here { p.ink } else { p.muted }));
                    if row.here {
                        badge(ui, p, &tr!("sides-groups-count", count = row.count), p.violet);
                    } else {
                        badge(ui, p, tr!("sides-not-here"), p.muted_dim);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let options = [
                            (tr!("sides-group-none"), true),
                            (tr!("sides-stance-friendly"), true),
                            (tr!("sides-stance-hostile"), true),
                        ];
                        ui.push_id(("sides-title-stance", row.label.as_str()), |ui| {
                            let mut index = STANCES.iter().position(|s| *s == stance).unwrap_or(0);
                            if widgets::segmented(ui, p, &mut index, &options) {
                                stance = STANCES[index];
                            }
                        });
                    });
                });
                if stance != before {
                    for title in &row.titles {
                        cfg.sides.set_title_stance(title, stance);
                    }
                    changed = true;
                }
                ui.add_space(4.0);
            }
        });
    changed
}

/// The residents around, then the ones with a stance of their own who are
/// not here any more.
fn entries(cfg: &Settings, context: &Context) -> Vec<Entry> {
    let ticked = |id: &Uuid| cfg.recipients.get(id) == Some(&true);
    let mut out: Vec<Entry> = context
        .nearby
        .iter()
        .map(|n: &Nearby| {
            let stance = cfg.sides.stance(&n.id, ticked(&n.id));
            Entry {
                id: n.id,
                name: n.name.clone(),
                detail: distance_text(n),
                distance: n.distance,
                stance,
                class: cfg
                    .sides
                    .classify(&n.id, ticked(&n.id), n.title.as_deref(), context.friendly.contains(&n.id)),
                away: false,
                title: n.title.clone(),
            }
        })
        .collect();
    // The residents with a stance of their own who are not here stay in the list.
    let named = cfg
        .recipients
        .iter()
        .filter(|(_, on)| **on)
        .map(|(id, _)| (*id, Stance::Friendly))
        .chain(cfg.sides.hostile.iter().map(|id| (*id, Stance::Hostile)))
        .chain(
            cfg.sides
                .custom
                .keys()
                .filter(|id| !ticked(id) && !cfg.sides.hostile.contains(id))
                .map(|id| (*id, Stance::Auto)),
        );
    for (id, stance) in named {
        if context.nearby.iter().any(|n| n.id == id) {
            continue;
        }
        out.push(Entry {
            id,
            name: context.name_of(&id),
            detail: tr!("sharing-away").to_owned(),
            distance: None,
            stance,
            class: match stance {
                Stance::Friendly => Class::Friendly,
                Stance::Hostile => Class::Hostile,
                Stance::Auto => Class::Unmarked,
            },
            away: true,
            title: None,
        });
    }
    // An explicit hostile first, then an explicit friendly, then the rest:
    // the nearest first, the ones away last, then by name.
    out.sort_by(|a, b| {
        stance_rank(a.stance)
            .cmp(&stance_rank(b.stance))
            .then(usize::from(a.away).cmp(&usize::from(b.away)))
            .then(a.distance.unwrap_or(f32::MAX).total_cmp(&b.distance.unwrap_or(f32::MAX)))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    out
}

/// The question before the marks go, then their removal, with an undo:
/// residents who are away can only be marked again once they are in range.
/// True when they were removed.
fn confirm_clear(ctx: &egui::Context, p: &Palette, cfg: &mut Settings, context: &Context, view: &mut View) -> bool {
    let friendly: Vec<Uuid> = cfg.recipients.iter().filter(|(_, on)| **on).map(|(id, _)| *id).collect();
    let marks = count_marks(cfg);
    let away = friendly
        .iter()
        .chain(cfg.sides.hostile.iter())
        .filter(|id| !context.nearby.iter().any(|n| n.id == **id))
        .count();
    let body = if away > 0 {
        tr!("sides-clear-confirm-away", away = away)
    } else {
        String::new()
    };
    let title = tr!("sides-clear-confirm-title", count = marks);
    let answer = confirm(ctx, p, "sides-clear", &title, &body, "eraser", tr!("sides-clear-confirm"));
    let Some(yes) = answer else { return false };
    view.confirm_clear = false;
    if !yes || marks == 0 {
        return false;
    }
    let text = tr!("combat-undo-sides", count = marks);
    let step = crate::combat::undo::Undo::tactical(cfg, text, std::time::Instant::now());
    crate::combat::undo::record(cfg, step);
    cfg.recipients.clear();
    cfg.sides.hostile.clear();
    true
}

/// True when a resident's stance changed.
fn residents(ui: &mut egui::Ui, p: &Palette, cfg: &mut Settings, context: &Context, view: &mut View) -> bool {
    let mut changed = false;
    widgets::surface(ui, p, |ui| {
        ui.set_width(ui.available_width());
        let marks = count_marks(cfg);
        ui.horizontal(|ui| {
            title(ui, p, "users", tr!("sides-residents"), Some(marks));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // With their words: two icons alone were told apart by their
                // tooltips only.
                let size = vec2(0.0, 24.0);
                let flat = widgets::ActionKind::Flat;
                if widgets::action_button_if(ui, p, "user-minus", tr!("sides-clear-short"), flat, size, marks > 0)
                    .on_hover_text(tr!("sides-clear"))
                    .clicked()
                {
                    view.confirm_clear = true;
                }
                let ticked = |id: &Uuid| cfg.recipients.get(id) == Some(&true);
                let to_mark = context
                    .nearby
                    .iter()
                    .filter(|n| cfg.sides.stance(&n.id, ticked(&n.id)) != Stance::Friendly)
                    .count();
                if widgets::action_button_if(ui, p, "user-plus", tr!("sides-add-nearby-short"), flat, size, to_mark > 0)
                    .on_hover_text(tr!("sides-add-nearby"))
                    .clicked()
                {
                    let text = tr!("combat-undo-sides-marked", count = to_mark);
                    let step = crate::combat::undo::Undo::tactical(cfg, text, std::time::Instant::now());
                    crate::combat::undo::record(cfg, step);
                    for n in &context.nearby {
                        cfg.sides.set_stance(&mut cfg.recipients, n.id, Stance::Friendly);
                    }
                    changed = true;
                }
            });
        });
        if view.confirm_clear {
            changed |= confirm_clear(ui.ctx(), p, cfg, context, view);
        }
        muted(ui, p, tr!("sides-personal-help"));
        ui.add_space(6.0);
        widgets::search_field(ui, p, &mut view.search, tr!("sharing-search"), 220.0);
        ui.add_space(6.0);
        // The search reads the name and the group title.
        let query = view.search.to_lowercase();
        let list: Vec<Entry> = entries(cfg, context)
            .into_iter()
            .filter(|e| {
                query.is_empty()
                    || e.name.to_lowercase().contains(&query)
                    || e.title.as_deref().is_some_and(|t| t.to_lowercase().contains(&query))
            })
            .collect();
        if list.is_empty() {
            let text = if context.nearby.is_empty() && query.is_empty() {
                tr!("sides-nobody-nearby")
            } else {
                tr!("sides-no-match")
            };
            ui.add_space(12.0);
            ui.vertical_centered(|ui| muted(ui, p, text));
            ui.add_space(12.0);
            return;
        }
        crate::ui::scroll_area::ScrollArea::vertical()
            .id_salt("sides-residents")
            .max_height(380.0)
            .show(ui, |ui| {
                for e in list {
                    changed |= resident_row(ui, p, cfg, view, &e);
                    ui.add_space(4.0);
                }
            });
    });
    changed
}

/// Both entry points edit a draft. Cancelling leaves the resident and the palette alone.
pub(crate) struct ColorDraft {
    pub(crate) ids: Vec<Uuid>,
    name: String,
    color: [u8; 4],
    palette: Vec<[u8; 4]>,
}

impl ColorDraft {
    pub(crate) fn new(cfg: &Settings, ids: &[Uuid], name: String) -> Self {
        let mut color = ids
            .first()
            .and_then(|id| cfg.sides.custom_color(id))
            .unwrap_or(cfg.sides.unmarked_color);
        color[3] = 255;
        Self {
            ids: ids.to_vec(),
            name,
            color,
            palette: cfg.sides.palette.clone(),
        }
    }

    pub(crate) fn show(slot: &mut Option<Self>, ctx: &egui::Context, p: &Palette, cfg: &mut Settings) -> bool {
        let Some(draft) = slot else { return false };
        let mut apply = false;
        let mut cancel = false;
        let mut reset = false;
        let modal = widgets::Modal::new(egui::Id::unique(("side-color", &draft.ids))).show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new(&draft.name).strong());
            muted(ui, p, tr!("sides-map-color-help"));
            ui.horizontal(|ui| {
                widgets::color_button(ui, p, ("custom", &draft.ids), &mut draft.color, false);
                let saved = draft.palette.iter().position(|c| *c == draft.color);
                if let Some(i) = saved {
                    if ui.button(tr!("sides-remove")).clicked() {
                        draft.palette.remove(i);
                    }
                } else if ui
                    .add_enabled(
                        draft.palette.len() < crate::combat::sides::MAX_SWATCHES,
                        egui::Button::new(tr!("sides-save")),
                    )
                    .clicked()
                {
                    draft.palette.push(draft.color);
                }
            });
            muted(ui, p, tr!("sides-saved"));
            ui.horizontal_wrapped(|ui| {
                for &color in &draft.palette {
                    let swatch = RichText::new("■").size(21.0).color(crate::combat::color(color));
                    if ui
                        .add(egui::Button::new(swatch).selected(color == draft.color))
                        .on_hover_text(widgets::color::format_hex(color, false))
                        .clicked()
                    {
                        draft.color = color;
                    }
                }
            });
            ui.horizontal(|ui| {
                apply = widgets::primary_button_sized(ui, p, tr!("common-apply"), vec2(0.0, 26.0)).clicked();
                cancel = ui.button(tr!("common-cancel")).clicked();
                if draft.ids.iter().any(|id| cfg.sides.custom.contains_key(id)) {
                    reset = ui.button(tr!("sides-reset-color")).clicked();
                }
            });
        });
        if apply {
            for &id in &draft.ids {
                cfg.sides.set_custom(id, draft.color);
            }
            cfg.sides.palette = std::mem::take(&mut draft.palette);
        }
        if reset {
            for id in &draft.ids {
                cfg.sides.custom.remove(id);
            }
        }
        if apply || reset {
            cfg.mark_unsaved();
        }
        if apply || reset || cancel || modal.should_close() {
            *slot = None;
        }
        apply || reset
    }
}

pub(crate) fn contact_menu(ui: &mut egui::Ui, p: &Palette, cfg: &mut Settings, editor: &mut Option<ColorDraft>, ids: &[Uuid], name: &str) {
    use crate::ui::menu;
    for (icon, label, stance) in [
        ("circle-check-filled", tr!("sides-stance-friendly"), Stance::Friendly),
        ("alert-triangle-filled", tr!("sides-stance-hostile"), Stance::Hostile),
    ] {
        let enabled = stance != Stance::Hostile || cfg.sides.can_mark_hostile(ids);
        if menu::item_if(ui, p, icon, label, enabled) {
            for &id in ids {
                assign(cfg, id, stance);
            }
        }
    }
    if menu::item(ui, p, "palette-filled", tr!("sides-custom")) {
        *editor = Some(ColorDraft::new(cfg, ids, name.to_owned()));
    }
    if ids
        .iter()
        .any(|id| cfg.sides.hostile.contains(id) || cfg.recipients.get(id) == Some(&true))
        && menu::item(ui, p, "eraser", tr!("sides-unmark"))
    {
        for &id in ids {
            assign(cfg, id, Stance::Auto);
        }
    }
}

fn assign(cfg: &mut Settings, id: Uuid, stance: Stance) {
    cfg.sides.set_stance(&mut cfg.recipients, id, stance);
    cfg.mark_unsaved();
    if stance == Stance::Friendly && !id.is_nil() {
        cfg.share = true;
        cfg.ping_audience = AUDIENCE;
    }
}

/// True when the row's stance changed.
fn resident_row(ui: &mut egui::Ui, p: &Palette, cfg: &mut Settings, view: &mut View, e: &Entry) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let custom = cfg.sides.custom_color(&e.id);
        view.wanted.insert(e.id);
        match view.pics.get(&e.id) {
            Some(t) => {
                let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(30.0), egui::Sense::hover());
                let [w, h] = t.size();
                ui.painter().image(t.id(), rect, widgets::square_crop(w, h), widgets::PICTURE_TINT);
            }
            None => tile(ui, p, e.id, &e.name),
        }
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                class_icon(ui, e.class, class_colour(cfg, e.class), &class_tooltip(e.class));
                if let Some(color) = custom {
                    ui.label(RichText::new("■").color(crate::combat::color(color)))
                        .on_hover_text(tr!("sides-custom"));
                }
                let colour = if e.away { p.muted } else { p.ink };
                let name = widgets::elided_label(ui, RichText::new(&e.name).color(colour), 200.0);
                ui.add(name);
            });
            // The distance and the group title they wear.
            let mut line = e.detail.clone();
            if let Some(title) = &e.title {
                if !line.is_empty() {
                    line.push_str(" · ");
                }
                line.push_str(title);
            }
            if !line.is_empty() {
                ui.label(RichText::new(line).size(11.0).color(p.muted));
            }
            let hint = match e.stance {
                Stance::Auto => match e.class {
                    Class::Friendly => tr!("sides-group-friendly"),
                    Class::Hostile => tr!("sides-group-hostile"),
                    Class::Unmarked => tr!("sides-no-mark"),
                },
                _ => tr!("sides-hint-set"),
            };
            muted(ui, p, hint);
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.push_id(("sides-stance", e.id), |ui| {
                if widgets::icon_button(ui, p, "eraser", tr!("sides-unmark"), e.stance != Stance::Auto) {
                    assign(cfg, e.id, Stance::Auto);
                    changed = true;
                }
                let options = [(tr!("sides-stance-friendly"), true), (tr!("sides-stance-hostile"), true)];
                let mut index = match e.stance {
                    Stance::Friendly => 0,
                    Stance::Hostile => 1,
                    Stance::Auto => 2,
                };
                if widgets::segmented(ui, p, &mut index, &options) {
                    assign(cfg, e.id, if index == 0 { Stance::Friendly } else { Stance::Hostile });
                    changed = true;
                }
                if ui.add(egui::Button::new(tr!("sides-custom")).selected(custom.is_some())).clicked() {
                    view.editor = Some(ColorDraft::new(cfg, &[e.id], e.name.clone()));
                }
            });
        });
    });
    changed
}

/// A row's stance: Hostile when any of its titles is hostile (it wins, as in
/// the model), else Friendly when any is friendly, else Auto.
fn row_stance(sides: &crate::combat::sides::Sides, row: &TitleRow) -> Stance {
    let mut found = Stance::Auto;
    for title in &row.titles {
        match sides.title_stance(title) {
            Stance::Hostile => return Stance::Hostile,
            Stance::Friendly => found = Stance::Friendly,
            Stance::Auto => {}
        }
    }
    found
}
