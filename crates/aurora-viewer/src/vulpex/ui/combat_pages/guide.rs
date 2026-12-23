//! The setup guide: a window of short steps that explain what Combat can do
//! and let the person try and switch each part, in any order. It opens by
//! itself once, on the first login, and again from the Overview. It changes
//! nothing on its own: every step holds the same rows as the pages of the
//! Combat window.
use super::*;
use crate::combat::sides::Class;
use crate::combat::tactical::{Context, SharingMode};
use crate::combat::{award_notecard, awards::Award};
use crate::keybinds::{self, Action, Binding, Input, KeyBindings, Mods};
use crate::ui::combat_cards::{HELP_SIZE, confirm, step_row, undo_strip};
use crate::ui::combat_window::{HISTORY_TAB, SIDES_TAB};
use crate::ui::{combat_sides, crosshair, widgets};
use crate::world::{World, bridge};
use egui::{RichText, vec2};

pub(crate) const WINDOW: &str = "combat_guide";
/// The column of the steps: wide enough for the longest French name.
const STEPS_W: f32 = 196.0;
/// The room of the Back and Next buttons under a step.
const NAV_H: f32 = 44.0;

const START: usize = 0;
const FEED: usize = 1;
const AIM: usize = 2;
const HEALTH: usize = 3;
const SIDES: usize = 4;
const PINGS: usize = 5;
const AWARDS: usize = 6;
const KEYS: usize = 7;
const MORE: usize = 8;
/// Frames of the world before the guide opens by itself: the windows of the
/// login (Conversations) are up by then, and it opens in front of them.
const SETTLE: u8 = 30;
const STEPS: usize = 9;

/// Aurora's own shortcuts that matter in a fight, beside the ping's and the
/// scoreboard's keys.
const FIGHT_KEYS: [Action; 5] = [
    Action::Mouselook,
    Action::Down,
    Action::AlwaysRun,
    Action::PushToTalk,
    Action::Minimap,
];

/// The icon and the name of each step.
fn steps() -> [(&'static str, &'static str); STEPS] {
    [
        ("bulb-filled", tr!("combat-guide-start")),
        ("list-details-filled", tr!("combat-feed")),
        ("crosshair", tr!("combat-guide-aim")),
        ("shield-filled", tr!("combat-hp")),
        ("heart-handshake", tr!("combat-page-sides")),
        ("flag-filled", tr!("tactical-pings")),
        ("award-filled", tr!("combat-page-awards")),
        ("keyboard-filled", tr!("combat-guide-keys")),
        ("star-filled", tr!("combat-guide-more")),
    ]
}

/// The worn bridge, as the guide tells it: it brings the kills and carries
/// the pings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Link {
    Ready,
    #[default]
    Starting,
    /// It failed, was taken off, or does not answer: it can be repaired.
    Stopped,
    /// Turned off in Preferences.
    Off,
}

impl From<bridge::QueryState> for Link {
    fn from(state: bridge::QueryState) -> Self {
        use bridge::QueryState as Q;
        match state {
            Q::Ready => Link::Ready,
            Q::Starting => Link::Starting,
            Q::Silent | Q::Failed | Q::Detached => Link::Stopped,
            Q::Off => Link::Off,
        }
    }
}

/// What a button of the guide asks of the rest of the viewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ask {
    /// A page of the Combat window.
    Combat(usize),
    /// Aurora's crosshair settings.
    Crosshair,
    /// Aurora's list of shortcuts.
    Shortcuts,
    RepairBridge,
}

#[derive(Default)]
pub(crate) struct Guide {
    pub open: bool,
    pub link: Link,
    /// The shortcut, and which of its two keys, that waits for a key.
    pub capture: Option<(Action, usize)>,
    step: usize,
    /// It opens by itself on this step once the world has settled, in this
    /// many frames.
    waiting: Option<(usize, u8)>,
    /// "Use this set" would replace medals of the person's own: it asks.
    confirm_awards: bool,
}

impl Guide {
    /// Opens on the first step, in front; one already open stays where it is.
    pub fn start(&mut self, ctx: &egui::Context) {
        if !self.open {
            self.step = START;
        }
        to_front(ctx, WINDOW, &mut self.open);
    }

    /// Asks for the guide by itself, on a step: the first login opens the
    /// first one, the offline demo's captures any.
    pub fn open_later(&mut self, step: usize) {
        self.waiting = Some((step.min(STEPS - 1), SETTLE));
    }

    /// A frame of the world: the guide asked for by itself opens once the
    /// login's windows are up.
    pub fn settle(&mut self, ctx: &egui::Context) {
        match self.waiting {
            Some((step, 0)) => {
                self.waiting = None;
                self.start(ctx);
                self.step = step;
            }
            Some((step, frames)) => {
                self.waiting = Some((step, frames - 1));
                ctx.request_repaint();
            }
            None => {}
        }
    }

    /// The keys step is on screen: a key it waits for is its own.
    pub fn takes_keys(&self) -> bool {
        self.open && self.step == KEYS
    }

    /// Leaves the step shown: its preview ends, and a key it waited for is
    /// no longer taken.
    fn leave(&mut self, s: &mut Settings) {
        match self.step {
            FEED => s.combat.feed_test = false,
            HEALTH => s.combat.hp_bar.test = false,
            AWARDS => self.confirm_awards = false,
            KEYS => {
                self.capture = None;
                s.combat.capture_scoreboard = false;
                s.maps.tactical.session.capture_key = false;
            }
            _ => {}
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, p: &Palette, s: &mut Settings, world: &World, r: &mut OptionsResult) -> Option<Ask> {
        if !self.open {
            return None;
        }
        let (mut open, mut next, mut ask) = (true, self.step, None);
        let mut done = false;
        let room = ctx.content_rect();
        let size = vec2(900.0, 700.0).min(room.size() - vec2(40.0, 80.0));
        widgets::Floater::new(WINDOW, tr!("combat-guide-title"), room.center() - size / 2.0, size)
            .steady_size()
            .show(ctx, p, &mut open, |ui| {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(STEPS_W);
                        for (step, (icon, label)) in steps().into_iter().enumerate() {
                            if widgets::pill_tab(ui, p, icon, label, None, false, self.step == step, true).clicked() {
                                next = step;
                            }
                        }
                    });
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        let height = (ui.available_height() - NAV_H).max(0.0);
                        let page = egui::Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), height));
                        crate::ui::scroll_area::ScrollArea::vertical()
                            .id_salt((WINDOW, self.step))
                            .auto_shrink([false, false])
                            .max_height(height)
                            .show(ui, |ui| ask = self.page(ui, p, s, world, r));
                        undo_line(ui, p, s, page, r);
                        ui.add_space(8.0);
                        done = navigation(ui, p, &mut next);
                    });
                });
            });
        if next != self.step {
            self.leave(s);
            self.step = next;
        }
        if done || !open {
            self.leave(s);
            self.open = false;
        }
        ask
    }

    fn page(&mut self, ui: &mut egui::Ui, p: &Palette, s: &mut Settings, world: &World, r: &mut OptionsResult) -> Option<Ask> {
        // the switch this step waits for; the pings list their own
        let needs = match self.step {
            FEED | AIM | HEALTH | PINGS => Some(HUD_TAB),
            SIDES => Some(SIDES_TAB),
            AWARDS => Some(AWARDS_TAB),
            _ => None,
        };
        if let Some(tab) = needs {
            r.changed |= notice(ui, p, s, tab);
        }
        let mut ask = None;
        ui.add_enabled_ui(s.combat.enabled || needs.is_none(), |ui| match self.step {
            FEED => feed(ui, p, s, r),
            AIM => ask = aim(ui, p, s, r),
            HEALTH => health(ui, p, s, r),
            SIDES => ask = sides(ui, p, s, r),
            PINGS => ask = pings(ui, p, s, world, self.link, r),
            AWARDS => ask = self.awards(ui, p, s, r),
            KEYS => ask = self.keys(ui, p, s),
            MORE => ask = more(ui, p, s, r),
            _ => ask = start(ui, p, s, self.link, r),
        });
        ask
    }

    fn awards(&mut self, ui: &mut egui::Ui, p: &Palette, s: &mut Settings, r: &mut OptionsResult) -> Option<Ask> {
        lead(ui, p, tr!("combat-guide-awards-title"), tr!("combat-guide-awards-text"));
        let c = &mut s.combat;
        Card::new("star-filled", tr!("combat-rewards")).show(ui, p, |ui| {
            r.changed |= switch_row(ui, p, &mut c.medals, tr!("combat-medals"), "");
            r.changed |= switch_row(ui, p, &mut c.voices, tr!("combat-voices"), "");
            let on = c.voices;
            r.changed |= under(ui, on, |ui| {
                percent_row(ui, tr!("combat-volume"), "", &mut c.voice_volume, 0.0..=1.0)
            });
            if button(ui, p, "player-play-filled", tr!("combat-guide-example")) {
                r.combat_preview = Some(Award::Penta.slot());
            }
        });
        gap(ui);
        let mut import = false;
        let set = award_notecard::default_set();
        Card::new("award-filled", tr!("combat-guide-set"))
            .help(tr!("combat-guide-set-help"))
            .show(ui, p, |ui| match &set {
                Ok(medals) => {
                    let used = award_notecard::in_use(&s.combat, medals);
                    if used {
                        good(ui, p, tr!("combat-guide-set-used"));
                        if !s.combat.medals && !s.combat.voices {
                            warn(ui, p, tr!("combat-guide-set-off"));
                        }
                    } else if button(ui, p, "file-import", tr!("combat-guide-set-use")) {
                        if award_notecard::replaces_own(&s.combat, medals) {
                            self.confirm_awards = true;
                        } else {
                            import = true;
                        }
                    }
                }
                Err(reason) => warn(ui, p, reason),
            });
        if self.confirm_awards {
            let (title, body, ok) = (
                tr!("combat-guide-set-replace-title"),
                tr!("combat-guide-set-replace-body"),
                tr!("combat-guide-set-use"),
            );
            if let Some(yes) = confirm(ui.ctx(), p, "guide-awards", title, body, "file-import", ok) {
                self.confirm_awards = false;
                import = yes;
            }
        }
        if import && let Ok(medals) = &set {
            let step = Undo::combat(&s.combat, tr!("combat-guide-set-undo"), Instant::now());
            undo::record(&mut s.maps.tactical, step);
            award_notecard::apply(&mut s.combat, medals);
            r.changed = true;
        }
        gap(ui);
        link(ui, p, tr!("combat-guide-awards-open")).then_some(Ask::Combat(AWARDS_TAB))
    }

    fn keys(&mut self, ui: &mut egui::Ui, p: &Palette, s: &mut Settings) -> Option<Ask> {
        lead(ui, p, tr!("combat-guide-keys-title"), tr!("combat-guide-keys-text"));
        Card::new("swords", tr!("combat-guide-keys-combat")).show(ui, p, |ui| {
            let (ping, board) = (s.maps.tactical.input(), s.combat.scoreboard_input());
            let waiting = s.maps.tactical.session.capture_key;
            if key_row(ui, tr!("ping-key"), &ping.label(), waiting) {
                self.wait_for_nothing(s);
                s.maps.tactical.session.capture_key = !waiting;
            }
            shared_key(ui, p, &s.keybinds, &ping);
            let waiting = s.combat.capture_scoreboard;
            if key_row(ui, tr!("combat-scoreboard-key"), &board.label(), waiting) {
                self.wait_for_nothing(s);
                s.combat.capture_scoreboard = !waiting;
            }
            shared_key(ui, p, &s.keybinds, &board);
            if ping == board {
                warn(ui, p, tr!("combat-guide-key-same"));
            }
        });
        gap(ui);
        Card::new("walk", tr!("combat-guide-keys-viewer"))
            .help(tr!("combat-guide-keys-viewer-help"))
            .show(ui, p, |ui| {
                for action in FIGHT_KEYS {
                    let keys = s.keybinds.get(action);
                    let mut pressed = None;
                    field_row(ui, keybinds::label(action), "", |ui| {
                        // from the right edge: the second key first
                        for slot in [1, 0] {
                            let label = keys[slot].as_ref().map_or_else(|| "—".to_owned(), Binding::label);
                            if key_button(ui, &label, self.capture == Some((action, slot))) {
                                pressed = Some(slot);
                            }
                        }
                        false
                    });
                    if let Some(slot) = pressed {
                        let waited = self.capture == Some((action, slot));
                        self.wait_for_nothing(s);
                        self.capture = (!waited).then_some((action, slot));
                    }
                    let rivals: Vec<&str> = keys
                        .iter()
                        .flatten()
                        .flat_map(|key| s.keybinds.rivals(action, key))
                        .map(keybinds::label)
                        .collect();
                    if !rivals.is_empty() {
                        warn(ui, p, &tr!("combat-guide-key-shared", actions = rivals.join(", ")));
                    }
                }
            });
        gap(ui);
        link(ui, p, tr!("combat-guide-keys-open")).then_some(Ask::Shortcuts)
    }

    /// One key at a time: the one that waited no longer does.
    fn wait_for_nothing(&mut self, s: &mut Settings) {
        self.capture = None;
        s.combat.capture_scoreboard = false;
        s.maps.tactical.session.capture_key = false;
    }
}

/// Opens a window in front, also when it was open behind another one: a
/// button of the guide never seems to do nothing.
pub(crate) fn to_front(ctx: &egui::Context, id: &str, open: &mut bool) {
    widgets::open_floater(ctx, id, open);
    widgets::bring_floater_front(ctx, id);
}

/// Back, how far along, and Next. True when the guide is finished or skipped.
fn navigation(ui: &mut egui::Ui, p: &Palette, step: &mut usize) -> bool {
    let mut done = false;
    let at = *step;
    let size = vec2(110.0, 30.0);
    ui.horizontal(|ui| {
        let flat = widgets::ActionKind::Flat;
        if at == START {
            done = widgets::action_button(ui, p, "x", tr!("combat-guide-skip"), flat, size).clicked();
        } else if widgets::action_button(ui, p, "arrow-left", tr!("common-back"), flat, size).clicked() {
            *step = at - 1;
        }
        muted(ui, p, &tr!("combat-guide-progress", step = at + 1, total = STEPS));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let primary = widgets::ActionKind::Primary;
            if at + 1 == STEPS {
                done |= widgets::action_button(ui, p, "check", tr!("combat-feed-test-done"), primary, size).clicked();
            } else if widgets::action_button(ui, p, "arrow-right", tr!("common-next"), primary, size).clicked() {
                *step = at + 1;
            }
        });
    });
    done
}

/// The undo of the award set, over the bottom of the page.
fn undo_line(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, page: egui::Rect, r: &mut OptionsResult) {
    let text = undo::current(&mut s.maps.tactical, Instant::now()).map(|u| u.text.clone());
    if let Some(text) = text
        && undo_strip(ui, p, page, &text)
        && let Some(step) = s.maps.tactical.session.undo.take()
    {
        r.changed |= step.restore(Some(&mut s.combat), &mut s.maps.tactical);
    }
}

fn start(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, state: Link, r: &mut OptionsResult) -> Option<Ask> {
    let mut ask = None;
    lead(ui, p, tr!("combat-guide-start-title"), tr!("combat-guide-start-text"));
    Card::new("swords", tr!("combat-mode")).show(ui, p, |ui| {
        let help = tr!("combat-guide-mode-help");
        r.changed |= switch_row(ui, p, &mut s.combat.enabled, tr!("combat-mode"), help);
    });
    gap(ui);
    Card::new("bolt-filled", tr!("combat-guide-bridge"))
        .help(tr!("combat-guide-bridge-help"))
        .show(ui, p, |ui| {
            let (text, action) = bridge_words(state);
            match state {
                Link::Ready => good(ui, p, text),
                Link::Starting => muted(ui, p, text),
                Link::Stopped | Link::Off => {
                    if notice_action(ui, p, text, action) {
                        ask = mend_bridge(s, state, r);
                    }
                }
            }
        });
    ask
}

/// What the bridge does now, and the button that puts it right.
fn bridge_words(state: Link) -> (&'static str, &'static str) {
    match state {
        Link::Ready => (tr!("combat-guide-bridge-ready"), ""),
        Link::Starting => (tr!("combat-guide-bridge-starting"), ""),
        Link::Stopped => (tr!("combat-guide-bridge-stopped"), tr!("combat-guide-bridge-repair")),
        Link::Off => (tr!("combat-guide-bridge-off"), tr!("combat-guide-turn-on")),
    }
}

/// Turns the bridge on, or asks for its repair.
fn mend_bridge(s: &mut Settings, state: Link, r: &mut OptionsResult) -> Option<Ask> {
    if state == Link::Off {
        s.use_bridge = true;
        r.changed = true;
        return None;
    }
    Some(Ask::RepairBridge)
}

fn feed(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, r: &mut OptionsResult) {
    lead(ui, p, tr!("combat-guide-feed-title"), tr!("combat-guide-feed-text"));
    let c = &mut s.combat;
    Card::new("list-details-filled", tr!("combat-feed")).show(ui, p, |ui| {
        r.changed |= switch_row(ui, p, &mut c.feed, tr!("combat-feed-switch"), "");
        r.changed |= switch_row(ui, p, &mut c.feed_test, tr!("combat-feed-test"), tr!("combat-feed-test-help"));
        let on = c.feed || c.feed_test;
        r.changed |= under(ui, on, |ui| {
            let mut any = hud::feed_style_row(ui, p, c);
            any |= slider_row(ui, tr!("combat-size"), "", &mut c.feed_size, 9.0..=32.0, "");
            any | hud::feed_filter_row(ui, p, c)
        });
    });
}

fn aim(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, r: &mut OptionsResult) -> Option<Ask> {
    let mut ask = None;
    lead(ui, p, tr!("combat-guide-aim-title"), tr!("combat-guide-aim-text"));
    aim_preview(ui, p, s);
    gap(ui);
    Card::new("plus", tr!("combat-killmarker")).show(ui, p, |ui| {
        let c = &mut s.combat;
        r.changed |= switch_row(ui, p, &mut c.killmarker, tr!("combat-killmarker-switch"), "");
        let on = c.killmarker;
        r.changed |= under(ui, on, |ui| hud::marker_rows(ui, p, c));
        r.changed |= switch_row(ui, p, &mut c.kill_confirm, tr!("combat-kill-confirm-switch"), "");
    });
    gap(ui);
    Card::new("crosshair", tr!("ui-options-crosshair")).show(ui, p, |ui| {
        r.changed |= switch_row(ui, p, &mut s.crosshair.show, tr!("ui-options-crosshair-show"), "");
        if button(ui, p, "settings-filled", tr!("combat-guide-crosshair-open")) {
            ask = Some(Ask::Crosshair);
        }
    });
    ask
}

/// The crosshair as it is set, with the kill marker flashing round it, also
/// while it is off: one sees it before choosing.
fn aim_preview(ui: &mut egui::Ui, p: &Palette, s: &Settings) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 80.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, ui.visuals().window_corner_radius, p.navy);
    let picture = crosshair::picture(ui.ctx(), &s.crosshair);
    crosshair::draw(&painter, rect.center(), &s.crosshair, picture.as_ref());
    let every = f64::from(s.combat.marker_seconds.clamp(0.05, 2.0)) + 0.8;
    let age = ui.input(|i| i.time).rem_euclid(every) as f32;
    crate::combat::ui::kill_marker(&painter, rect.center(), &s.combat, age);
    ui.ctx().request_repaint();
}

fn health(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, r: &mut OptionsResult) {
    lead(ui, p, tr!("combat-guide-hp-title"), tr!("combat-hp-help"));
    let b = &mut s.combat.hp_bar;
    Card::new("shield-filled", tr!("combat-hp")).show(ui, p, |ui| {
        r.changed |= switch_row(ui, p, &mut b.enabled, tr!("combat-hp-switch"), "");
        r.changed |= switch_row(ui, p, &mut b.test, tr!("combat-hp-test"), tr!("combat-hp-test-help"));
        let on = b.enabled || b.test;
        r.changed |= under(ui, on, |ui| {
            let mut any = hud::hp_look_row(ui, p, b);
            any |= switch_row(ui, p, &mut b.vehicle, tr!("combat-hp-vehicle"), "");
            any |= switch_row(ui, p, &mut b.health, tr!("combat-hp-health"), "");
            any |= switch_row(ui, p, &mut b.hide_full, tr!("combat-hp-hide-full"), "");
            any | switch_row(ui, p, &mut b.mouselook_only, tr!("combat-hp-mouselook-only"), "")
        });
    });
}

fn sides(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, r: &mut OptionsResult) -> Option<Ask> {
    let mut ask = None;
    let t = &mut s.maps.tactical;
    lead(ui, p, tr!("combat-guide-sides-title"), tr!("combat-guide-sides-text"));
    ui.add_enabled_ui(t.tools_enabled, |ui| {
        Card::new("heart-handshake", tr!("combat-guide-sides-kinds")).show(ui, p, |ui| {
            for (class, text) in [
                (Class::Friendly, tr!("combat-guide-sides-friendly")),
                (Class::Hostile, tr!("combat-guide-sides-hostile")),
                (Class::Unmarked, tr!("combat-guide-sides-unmarked")),
            ] {
                ui.horizontal(|ui| {
                    combat_sides::class_icon(ui, class, combat_sides::class_colour(t, class), combat_sides::class_tooltip(class));
                    ui.add(egui::Label::new(RichText::new(text).color(p.ink)).wrap());
                });
            }
        });
        gap(ui);
        Card::new("users-group", tr!("combat-guide-sides-choose"))
            .help(tr!("combat-guide-sides-choose-help"))
            .show(ui, p, |ui| {
                let help = tr!("sides-worn-group-help");
                r.changed |= switch_row(ui, p, &mut t.sides.active_group, tr!("sides-worn-group"), help);
                if button(ui, p, "heart-handshake", tr!("combat-guide-sides-open")) {
                    ask = Some(Ask::Combat(SIDES_TAB));
                }
            });
    });
    ask
}

/// What a ping between friends needs: pings, the bridge, sharing both ways,
/// and someone friendly here.
fn ping_steps(t: &Tactical, state: Link, friendly_here: usize) -> [bool; 4] {
    [
        t.tools_enabled && t.pings_enabled,
        state == Link::Ready,
        t.sending() && t.receiving(),
        friendly_here > 0,
    ]
}

fn pings(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, world: &World, state: Link, r: &mut OptionsResult) -> Option<Ask> {
    let mut ask = None;
    let key = s.maps.tactical.input().label();
    lead(ui, p, tr!("combat-guide-pings-title"), tr!("combat-guide-pings-text"));
    Card::new("flag-filled", &tr!("combat-guide-pings-use", key = key)).show(ui, p, |ui| {
        muted(ui, p, tr!("ping-gesture-help"));
        muted(ui, p, tr!("tactical-cooldown"));
    });
    gap(ui);
    let context = Context::from_world(world, &s.maps.tactical);
    let here = crate::ui::combat_sharing::friendly_here(&context);
    let done = ping_steps(&s.maps.tactical, state, here);
    Card::new("share", tr!("combat-guide-pings-share"))
        .help(tr!("combat-guide-pings-share-help"))
        .show(ui, p, |ui| {
            let t = &mut s.maps.tactical;
            if step_row(ui, p, 1, done[0], tr!("combat-guide-pings-on"), tr!("combat-guide-turn-on")) {
                (t.tools_enabled, t.pings_enabled) = (true, true);
                r.changed = true;
            }
            let (text, action) = bridge_words(state);
            if step_row(ui, p, 2, done[1], text, action) {
                ask = mend_bridge(s, state, r);
            }
            let both = tr!("combat-guide-pings-both");
            if step_row(ui, p, 3, done[2], both, tr!("combat-guide-turn-on")) {
                s.maps.tactical.set_sharing_mode(SharingMode::Both);
                r.changed = true;
            }
            let friends = tr!("combat-guide-pings-friends", count = here);
            if step_row(ui, p, 4, done[3], &friends, tr!("combat-guide-sides-open")) {
                ask = Some(Ask::Combat(SIDES_TAB));
            }
            ui.add_space(4.0);
            if done == [true; 4] {
                good(ui, p, tr!("combat-guide-pings-ready"));
            }
        });
    ask
}

fn more(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, r: &mut OptionsResult) -> Option<Ask> {
    let mut ask = None;
    lead(ui, p, tr!("combat-guide-more-title"), tr!("combat-guide-more-text"));
    let key = s.combat.scoreboard_input().label();
    Card::new("list-details-filled", tr!("combat-scoreboard"))
        .help(&tr!("combat-guide-scoreboard-help", key = key))
        .show(ui, p, |ui| {
            r.changed |= switch_row(ui, p, &mut s.combat.scoreboard, tr!("combat-scoreboard-switch"), "");
        });
    gap(ui);
    Card::new("history", tr!("combat-journal-title"))
        .help(tr!("combat-guide-journal-help"))
        .show(ui, p, |ui| {
            r.changed |= switch_row(ui, p, &mut s.combat.journal, tr!("combat-journal"), "");
            if link(ui, p, tr!("combat-history-view")) {
                ask = Some(Ask::Combat(HISTORY_TAB));
            }
        });
    gap(ui);
    Card::new("map", tr!("combat-guide-map"))
        .help(tr!("combat-guide-map-help"))
        .show(ui, p, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (icon, label, tab) in [
                    ("map", tr!("combat-guide-map-open"), MINIMAP_TAB),
                    ("map-pin-filled", tr!("combat-guide-markers-open"), PINGS_TAB),
                ] {
                    if button(ui, p, icon, label) {
                        ask = Some(Ask::Combat(tab));
                    }
                }
            });
        });
    ask
}

/// The title of a step and what the feature is for.
fn lead(ui: &mut egui::Ui, p: &Palette, title: &str, text: &str) {
    ui.label(RichText::new(title).strong().size(17.0).color(p.ink));
    ui.add_space(2.0);
    muted(ui, p, text);
    gap(ui);
}

fn button(ui: &mut egui::Ui, p: &Palette, icon: &str, label: &str) -> bool {
    widgets::action_button(ui, p, icon, label, widgets::ActionKind::Flat, vec2(0.0, 28.0)).clicked()
}

/// The way to every setting of a step.
fn link(ui: &mut egui::Ui, p: &Palette, label: &str) -> bool {
    button(ui, p, "settings-filled", label)
}

fn good(ui: &mut egui::Ui, p: &Palette, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(HELP_SIZE).color(p.success)).wrap());
}

fn warn(ui: &mut egui::Ui, p: &Palette, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(HELP_SIZE).color(p.warn)).wrap());
}

fn key_button(ui: &mut egui::Ui, label: &str, waiting: bool) -> bool {
    ui.button(if waiting { tr!("ping-key-press") } else { label }).clicked()
}

fn key_row(ui: &mut egui::Ui, name: &str, key: &str, waiting: bool) -> bool {
    field_row(ui, name, "", |ui| key_button(ui, key, waiting))
}

/// The viewer's shortcuts on the same key as `input`. The chat field's and
/// the inventory's only work there: they do not count.
fn shared_with(keys: &KeyBindings, input: &Input) -> Vec<Action> {
    let mut users = keys.users(&Binding::captured(input.clone(), Mods::default()));
    users.retain(|action| !keybinds::is_chat(*action) && !keybinds::is_inventory(*action));
    users
}

fn shared_key(ui: &mut egui::Ui, p: &Palette, keys: &KeyBindings, input: &Input) {
    let names: Vec<&str> = shared_with(keys, input).into_iter().map(keybinds::label).collect();
    if !names.is_empty() {
        warn(ui, p, &tr!("combat-guide-key-shared", actions = names.join(", ")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at_step(step: usize) -> Guide {
        Guide {
            open: true,
            step,
            ..Default::default()
        }
    }

    #[test]
    fn the_guide_waits_for_the_world_to_settle() {
        let ctx = egui::Context::default();
        let mut guide = Guide::default();
        guide.settle(&ctx);
        assert!(!guide.open, "nobody asked");
        guide.open_later(PINGS);
        for _ in 0..SETTLE {
            guide.settle(&ctx);
            assert!(!guide.open);
        }
        guide.settle(&ctx);
        assert!(guide.open && guide.step == PINGS);
        guide.open = false;
        guide.settle(&ctx);
        assert!(!guide.open, "it opens by itself once");
    }

    #[test]
    fn a_ping_between_friends_needs_the_four_steps() {
        let mut t = Tactical::default();
        assert_eq!(ping_steps(&t, Link::Starting, 0), [false; 4], "a new player");
        t.pings_enabled = true;
        t.set_sharing_mode(SharingMode::Send);
        assert_eq!(
            ping_steps(&t, Link::Ready, 0),
            [true, true, false, false],
            "sending alone hears no one"
        );
        t.set_sharing_mode(SharingMode::Both);
        assert_eq!(ping_steps(&t, Link::Ready, 2), [true; 4]);
        t.tools_enabled = false;
        assert!(!ping_steps(&t, Link::Ready, 2)[0], "pings need the mini-map tools");
    }

    #[test]
    fn leaving_a_step_ends_its_preview_and_the_wait_for_a_key() {
        let mut s = Settings::default();
        let mut guide = at_step(FEED);
        s.combat.feed_test = true;
        guide.leave(&mut s);
        assert!(!s.combat.feed_test);
        let mut guide = at_step(HEALTH);
        s.combat.hp_bar.test = true;
        guide.leave(&mut s);
        assert!(!s.combat.hp_bar.test);
        let mut guide = at_step(KEYS);
        assert!(guide.takes_keys());
        guide.capture = Some((Action::Mouselook, 0));
        s.combat.capture_scoreboard = true;
        s.maps.tactical.session.capture_key = true;
        guide.leave(&mut s);
        assert!(guide.capture.is_none() && !s.combat.capture_scoreboard && !s.maps.tactical.session.capture_key);
    }

    #[test]
    fn a_key_the_viewer_already_uses_is_named() {
        let keys = KeyBindings::default();
        let s = Settings::default();
        // the keys Combat comes with are free
        assert!(shared_with(&keys, &s.maps.tactical.input()).is_empty());
        assert!(shared_with(&keys, &s.combat.scoreboard_input()).is_empty());
        let mouselook = Input::Key("KeyM".into());
        assert_eq!(shared_with(&keys, &mouselook), [Action::Mouselook]);
    }

    /// Every step draws, whatever is on or off, and changes nothing by itself.
    #[test]
    fn every_step_draws_and_changes_nothing() {
        let ctx = egui::Context::default();
        let p = crate::theme::Theme::default().palette();
        let world = World::new(std::sync::Arc::new(crate::scene::avatar::AvatarLibrary::load()));
        for enabled in [true, false] {
            let mut s = Settings::default();
            s.combat.enabled = enabled;
            let before = (s.combat.clone(), s.use_bridge, s.maps.tactical.sharing_mode());
            for step in 0..STEPS {
                let mut guide = at_step(step);
                let mut r = OptionsResult::default();
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1280.0, 800.0))),
                    ..Default::default()
                };
                crate::ui::login::test_output(ctx.run_ui(input, |ui| {
                    assert_eq!(guide.show(ui.ctx(), &p, &mut s, &world, &mut r), None);
                }));
                assert!(guide.open && !r.changed, "step {step}");
            }
            assert_eq!(before, (s.combat.clone(), s.use_bridge, s.maps.tactical.sharing_mode()));
        }
    }
}
