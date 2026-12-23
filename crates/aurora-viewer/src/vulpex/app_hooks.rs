//! Vulpex's part of the frame loop: the Combat state the `App` keeps and the
//! code Aurora's `app.rs` calls at its hooks, one line each. A child of
//! `app` (attached with `#[path]`) so it reaches the `App`'s private fields.
use super::*;
use uuid::Uuid;

mod demo;

/// The `App`'s Vulpex state, one field of the `App` (`self.vulpex`).
pub(super) struct Vulpex {
    /// The bridge's Combat subscription: (worn bridge, on, when asked).
    pub(super) combat_subscription: Option<(uuid::Uuid, bool, Instant)>,
    /// The ping key held down, and where (the ping wheel after `hold_ms`).
    pub(super) tactical_press: Option<crate::combat::ping_ui::Press>,
    /// The last Combat autosave tick.
    pub(super) combat_saved: Instant,
    /// The region of the last frame, to empty the scoreboard on a change.
    pub(super) region: Option<u64>,
    /// The offline demo's scenarios.
    demo: demo::State,
    pub(super) combat_window: ui::combat_window::CombatWindow,
    pub(super) slmc_window: ui::slmc_window::SlmcWindow,
    /// The SLMC window's requests to the SLMC relay (vulpex/slmc.rs).
    pub(super) slmc_relay: crate::vulpex::slmc::Relay,
    /// The picture of the annotated map being made on a worker
    /// (vulpex/map_export.rs): its message when it is done, None when the
    /// person cancelled.
    pub(super) map_export: Option<std::sync::mpsc::Receiver<Option<String>>>,
}

impl Default for Vulpex {
    fn default() -> Self {
        Self {
            combat_subscription: None,
            tactical_press: None,
            combat_saved: Instant::now(),
            region: None,
            demo: Default::default(),
            combat_window: Default::default(),
            slmc_window: Default::default(),
            slmc_relay: Default::default(),
            map_export: None,
        }
    }
}

impl App {
    /// "Report a bug" (login screen, top bar, Help menu) while Vulpex has no
    /// bug tracker of its own (D4): the version goes to the clipboard for the
    /// report, and the Vulpex Discord opens when there is one. False when
    /// `links::NEW_ISSUE` is set: Aurora's route then opens it.
    pub(super) fn vulpex_report_bug(&self) -> bool {
        if !crate::links::NEW_ISSUE.is_empty() {
            return false;
        }
        self.copy_version();
        if !crate::links::DISCORD.is_empty() {
            log::info!("bug report: opening the Vulpex Discord");
            self.egui_ctx.open_url(egui::OpenUrl::new_tab(crate::links::DISCORD));
        }
        true
    }

    /// Logout: the journal is written out and the session's Combat state,
    /// the maps that drew it and the bridge's Combat data are cleared.
    pub(super) fn vulpex_logout(&mut self) {
        self.chat_ui.combat.journal.flush(&self.chat_ui.combat.history);
        self.chat_ui.combat = Default::default();
        self.minimap_ui = Default::default();
        self.people_map_ui = Default::default();
        self.bridge_runtime.clear_combat();
        self.settings.maps.tactical.reset_session();
        self.vulpex.tactical_press = None;
    }

    /// The ping wheel is open: the mouse, the wheel and the name tags are its.
    pub(super) fn vulpex_wheel_open(&self) -> bool {
        self.vulpex
            .tactical_press
            .is_some_and(|press| press.wheel(self.settings.maps.tactical.hold_ms))
    }

    /// Mouselook turn rate while zoomed (Combat's zoomed aim sensitivity).
    pub(super) fn vulpex_zoom_look_scale(&self) -> f32 {
        let zoom = if self.settings.combat.enabled {
            self.settings.combat.zoom_sensitivity
        } else {
            0.0
        };
        self.camera.zoom_look_scale(&self.settings.camera, zoom)
    }

    /// The medal pictures to load.
    pub(super) fn vulpex_medal_images(&self) -> Vec<uuid::Uuid> {
        if !(self.settings.combat.medals
            || self.chat_ui.combat.preview_medal.is_some()
            || self.panels.combat
            || self.vulpex.combat_window.guide.open)
        {
            return Vec::new();
        }
        self.settings
            .combat
            .medal_textures
            .iter()
            .filter_map(|s| crate::combat::asset_id(s).id())
            .collect()
    }

    /// Start of the frame: what Combat switches off, the region change, the
    /// autosave and the demo scenarios (`AURORA_DEMO_COMBAT`).
    pub(super) fn vulpex_frame_start(&mut self) {
        self.settings.maps.tactical.combat_enabled = self.settings.combat.enabled;
        if !self.settings.combat.enabled {
            self.chat_ui.combat.voices.clear();
            self.chat_ui.combat.medals.clear();
            self.chat_ui.combat.medal_started = None;
            self.chat_ui.combat.voice_after = None;
            self.chat_ui.combat.last_kill = None;
            self.chat_ui.combat.preview_medal = None;
        }
        if !self.settings.maps.tactical.available() {
            self.settings.maps.tactical.stop_tools();
            self.vulpex.tactical_press = None;
        }
        if !self.settings.maps.tactical.pings_enabled {
            self.vulpex.tactical_press = None;
            self.settings.maps.tactical.session.aimed_ping = None;
        }
        if self
            .vulpex
            .tactical_press
            .is_some_and(|press| press.region != self.world.main_region)
        {
            self.vulpex.tactical_press = None;
        }
        // The scoreboard is session-scoped: another region empties it.
        if self.vulpex.region != self.world.main_region {
            self.vulpex.region = self.world.main_region;
            self.chat_ui.combat.scoreboard.reset();
        }
        if !(self.settings.combat.enabled && self.settings.combat.scoreboard && self.in_world()) {
            self.chat_ui.combat.scoreboard_view.close();
        }
        // the one region change detection of the frame: the bridge reads the result
        if let Some(region) = self.world.main_region {
            let key = crate::combat::sets::RegionKey {
                grid: self.settings.login_uri(),
                region,
            };
            self.settings.maps.tactical.enter_region(key, &self.world.region_name());
        }
        // Combat autosave: once a second, the working copy goes into its set
        // and the file is written when a Combat setting was marked unsaved
        // (the window close and the logout save on their own).
        if self.vulpex.combat_saved.elapsed() >= Duration::from_secs(1) {
            if self.panels.minimap
                && self.settings.maps.tactical.available()
                && !self.demo
                && let Some(handle) = self.world.main_region
            {
                for object in self.world.objects.minimap_unknown_names(handle, Instant::now()) {
                    self.send(NetCommand::RequestObjectProperties { handle, object });
                }
            }
            // who wears which title, for the sides of those who leave
            if self.settings.combat.enabled {
                let nearby = crate::combat::sides::nearby(&self.world);
                self.chat_ui.combat.scoreboard.note_titles(nearby);
            }
            self.settings.maps.tactical.save_set();
            if std::mem::take(&mut self.settings.maps.tactical.session.unsaved) && !self.demo {
                self.settings.save();
            }
            self.vulpex.combat_saved = Instant::now();
        }
        if self.demo {
            self.vulpex_demo();
        }
    }

    /// The frame's Combat events from the bridge: the kill sound, the
    /// record, the journal and the voices.
    pub(super) fn vulpex_network_events(&mut self) {
        let now = Instant::now();
        let lost = self.bridge_runtime.take_combat_loss();
        self.chat_ui.combat.note_loss(lost);
        if lost > 0 {
            self.world.system_message(aurora_i18n::tr!("combat-loss", count = lost));
        }
        for mut event in self.bridge_runtime.take_combat_events() {
            if !self.settings.combat.active() {
                continue;
            }
            if event.weapon.is_none() {
                event.weapon = event
                    .rezzer
                    .and_then(|id| self.known_object_name(&id))
                    .or_else(|| event.source.and_then(|id| self.known_object_name(&id)));
            }
            let cfg = &self.settings.combat;
            if event.own_kill(self.world.agent_id)
                && cfg.kill_sound
                && let Some(id) = crate::combat::asset_id(&cfg.kill_asset).id()
            {
                self.scene.sounds.play_ui_gain(self.audio_engine.as_ref(), id, cfg.kill_volume);
            }
            self.chat_ui
                .wanted_names
                .extend([event.actor, event.target].into_iter().filter(|id| !id.is_nil()));
            let target = event.target;
            self.chat_ui.combat.record(event, self.world.agent_id, cfg, now);
            crate::combat::tactical_map::mark_danger(&mut self.settings.maps.tactical, &self.world, target, now);
        }
        if self.settings.combat.journal
            && let Some(folder) = self.world.chat_log.dir()
        {
            self.chat_ui.combat.journal.open(&folder.join("combat"));
        }
        self.chat_ui.combat.journal.poll(&self.chat_ui.combat.history);
        if self.chat_ui.combat.journal.error.is_some() && !self.chat_ui.combat.journal.warned {
            self.chat_ui.combat.journal.warned = true;
            self.world.system_message(aurora_i18n::tr!("combat-journal-error"));
        }
        if let Some((id, gain)) = self.chat_ui.combat.voice(&self.settings.combat, now) {
            self.scene.sounds.play_ui_gain(self.audio_engine.as_ref(), id, gain);
        }
        // the health bar's hit and low sounds, asked for while it drew
        let bar = &self.settings.combat.hp_bar;
        for cue in std::mem::take(&mut self.chat_ui.combat.hp_bar.cues) {
            let (on, asset, volume) = match cue {
                crate::combat::hp_bar::Cue::Hit => (bar.damage_sound, &bar.damage_asset, bar.damage_volume),
                crate::combat::hp_bar::Cue::Low => (bar.low_sound, &bar.low_asset, bar.low_volume),
            };
            if on && let Some(id) = crate::combat::asset_id(asset).id() {
                self.scene.sounds.play_ui_gain(self.audio_engine.as_ref(), id, volume);
            }
        }
    }

    /// The Combat mode switch (toolbar and Advanced menu).
    pub(super) fn vulpex_toggle_combat_mode(&mut self) {
        self.settings.combat.enabled = !self.settings.combat.enabled;
        self.settings.save();
    }

    /// Before Preferences draw: what the Combat search results need of the world.
    pub(super) fn vulpex_options_before(&mut self, open: bool) {
        if open && (!self.options_ui.query.is_empty() || self.options_ui.modified_view) {
            self.options_ui.tactical_context = crate::combat::tactical::Context::from_world(&self.world, &self.settings.maps.tactical);
        }
    }

    /// After Preferences drew: a medal preview asked for there.
    pub(super) fn vulpex_options_after(&mut self, res: &mut ui::options::OptionsResult) {
        if let Some(slot) = res.combat_preview.take() {
            self.vulpex_preview_award(slot);
        }
    }

    /// A medal's banner and announcement, as a kill would show them.
    fn vulpex_preview_award(&mut self, slot: usize) {
        let Some(&award) = crate::combat::awards::Award::ALL.get(slot) else {
            return;
        };
        self.chat_ui.combat.preview_award(award, Instant::now());
        if let Some(asset) = self.settings.combat.announcement_assets.get(slot)
            && let Some(id) = crate::combat::asset_id(asset).id()
        {
            self.scene
                .sounds
                .play_ui_gain(self.audio_engine.as_ref(), id, self.settings.combat.voice_gain(award));
        }
    }

    /// Combat: the colour of each friendly and hostile resident's name tag
    /// (Combat > Sides), when the player turned it on.
    pub(super) fn vulpex_side_tags(&self) -> std::collections::HashMap<uuid::Uuid, [u8; 4]> {
        let tactical = &self.settings.maps.tactical;
        let mut colors = std::collections::HashMap::new();
        if !(self.settings.combat.enabled && self.settings.combat.side_tags && tactical.available()) {
            return colors;
        }
        let sides = &tactical.sides;
        let (friendly, hostile) = sides.resolve(&self.world, &tactical.recipients, crate::combat::sides::nearby(&self.world));
        colors.extend(friendly.into_iter().map(|id| (id, sides.friendly_color)));
        colors.extend(hostile.into_iter().map(|id| (id, sides.hostile_color)));
        colors
    }

    /// Combat: no name tags over the crosshair in mouselook (unless the
    /// player asks to keep them) nor under the ping wheel, whose centre says
    /// what a release will do.
    pub(super) fn vulpex_avatar_tags(&self, tags: ui::hud::AvatarTags) -> ui::hud::AvatarTags {
        let combat = &self.settings.combat;
        if combat.enabled && self.camera.mouselook() && !combat.mouselook_tags || self.vulpex_wheel_open() {
            ui::hud::AvatarTags::Hidden
        } else {
            tags
        }
    }
}

/// The fields of the `App` the world overlay draws from. Built field by field
/// at its hook, because the frame still holds other fields of the `App` there.
pub(super) struct Overlay<'a> {
    pub(super) world: &'a World,
    pub(super) settings: &'a mut crate::settings::Settings,
    pub(super) combat: &'a mut crate::combat::State,
    pub(super) ui_images: &'a std::collections::HashMap<uuid::Uuid, egui::TextureHandle>,
    pub(super) avatar_pics: &'a std::collections::HashMap<uuid::Uuid, egui::TextureHandle>,
    pub(super) press: Option<crate::combat::ping_ui::Press>,
    pub(super) mouselook: bool,
    pub(super) crosshair: bool,
    /// The mouse is the person's: out of mouselook, or Alt held there.
    pub(super) cursor: bool,
}

impl Overlay<'_> {
    /// Over the world view: the markers and pings, the kill feed, the
    /// medals, and the ping wheel or the hint of the aimed ping.
    pub(super) fn draw(self, ctx: &egui::Context, p: &Palette, projector: &ui::hud::Projector) {
        let Overlay {
            world,
            settings,
            combat,
            ui_images,
            avatar_pics,
            press,
            mouselook,
            crosshair,
            cursor,
        } = self;
        let stats = world.main_region.and_then(|handle| world.estate.stats_snapshot_of(handle));
        combat.rez_backlog.observe(world.main_region, stats, Instant::now());
        settings.maps.tactical.prune();
        crate::combat::tactical::world_overlay(ctx, p, projector, world, &mut settings.maps.tactical, mouselook);
        let tactical = &settings.maps.tactical;
        let feed_friendly = if settings.combat.feed && tactical.available() {
            tactical
                .sides
                .resolve(world, &tactical.recipients, crate::combat::sides::nearby(world))
                .0
        } else {
            Default::default()
        };
        // The friendly colour the person picked.
        let friendly_color = crate::combat::color(tactical.sides.friendly_color);
        let feed_moved = crate::combat::ui::overlays(
            ctx,
            p,
            world,
            combat,
            &mut settings.combat,
            &feed_friendly,
            friendly_color,
            ui_images,
            avatar_pics,
            mouselook,
        );
        if feed_moved {
            settings.maps.tactical.mark_unsaved();
        }
        if let Some(press) = press
            && press.wheel(settings.maps.tactical.hold_ms)
        {
            if let Some(point) = press.point {
                let position = crate::combat::tactical::to_local(world, point);
                if let Some((at, _)) = projector.project(position) {
                    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("ping-preview")));
                    painter.circle_stroke(at, 10.0, egui::Stroke::new(1.5, p.muted));
                }
            }
            crate::combat::ping_ui::wheel(ctx, p, &settings.maps.tactical, press.center, press.point.is_some());
        } else if let Some(id) = settings.maps.tactical.session.aimed_ping {
            let at = if mouselook {
                ctx.content_rect().center()
            } else {
                ctx.input(|i| i.pointer.hover_pos()).unwrap_or(ctx.content_rect().center())
            };
            crate::combat::ping_ui::target_hint(ctx, p, &settings.maps.tactical, id, at);
        }
        let under = (crosshair && settings.combat.enabled)
            .then(|| {
                let demo = ui::crosshair::demo(&settings.crosshair);
                let crosshair = demo.as_ref().unwrap_or(&settings.crosshair);
                crosshair.show.then_some(crosshair.size)
            })
            .flatten();
        if let Some(size) = under {
            let center = ctx.content_rect().center();
            if settings.combat.rez_backlog && combat.rez_backlog.active() {
                let at = crate::combat::rez_backlog::warning_anchor(center, size);
                let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("vulpex-rez-queue")));
                let font = egui::FontId::proportional(13.0);
                let text = aurora_i18n::tr!("combat-rez-queue");
                painter.text(at + egui::vec2(1.0, 1.0), egui::Align2::CENTER_TOP, text, font.clone(), p.navy);
                painter.text(at, egui::Align2::CENTER_TOP, text, font, p.warn);
            }
            if settings.combat.kill_confirm {
                let at = crate::combat::kill_confirm::anchor(center, size);
                combat.kill_confirm.draw(ctx, world, p, at, Instant::now());
            }
        }
        if settings.combat.enabled && settings.combat.scoreboard && combat.scoreboard_view.active(Instant::now()) {
            let renamed = crate::combat::ui::scoreboard(ctx, p, world, combat, &mut settings.combat, &settings.maps.tactical, cursor);
            if renamed {
                settings.maps.tactical.mark_unsaved();
            }
        }
    }
}

impl App {
    /// The Combat window, its region editor's map, the map export, its
    /// test sound and medal previews.
    pub(super) fn vulpex_windows(&mut self, ctx: &egui::Context, p: &Palette) {
        if self.vulpex.combat_window.editor_open() {
            let images = self.minimap_ui.editor_images(
                ctx,
                &self.world,
                &mut self.map_tiles,
                &self.settings.maps,
                self.settings.maps.tactical.map_view,
            );
            self.vulpex.combat_window.map_images(images);
        }
        self.vulpex.combat_window.set_exporting(self.vulpex.map_export.is_some());
        let rows = self.chat_ui.combat.scoreboard.len();
        let board = self.vulpex.combat_window.scoreboard();
        board.rows = rows;
        board.poll();
        // The guide opens by itself once, in the world, never over a demo.
        if matches!(self.screen, Screen::World) {
            if !self.settings.combat.guide_seen && !self.demo {
                self.settings.combat.guide_seen = true;
                self.settings.maps.tactical.mark_unsaved();
                self.vulpex.combat_window.guide.open_later(0);
            }
            self.vulpex.combat_window.guide.settle(ctx);
        }
        self.vulpex.combat_window.guide.link = self.bridge_runtime.query_state(Instant::now()).into();
        let result = self.vulpex.combat_window.show(
            ctx,
            p,
            &mut self.settings,
            &self.world,
            &self.ui_images,
            &self.avatar_pics,
            &mut self.panels.combat,
        );
        let wanted = self.vulpex.combat_window.take_wanted_pics();
        self.chat_ui.combat.wanted_pics.extend(wanted);
        let names = self.vulpex.combat_window.take_wanted_names();
        self.chat_ui.wanted_names.extend(names);
        if result.changed {
            self.settings.maps.tactical.mark_unsaved();
        }
        if let Some(ask) = self.vulpex.combat_window.take_guide_ask() {
            self.vulpex_guide_ask(ctx, ask);
        }
        self.vulpex_slmc(ctx, p);
        if self.demo {
            self.vulpex_demo_scoreboard_export(ctx, p);
        }
        // The Sharing tab shows who is in the active group.
        if self.panels.combat && self.vulpex.combat_window.tab == crate::ui::combat_window::SHARING_TAB {
            self.world.group_data.ensure_members(self.world.groups.active);
        }
        // The Sides page names a title by its group: the roles give the titles.
        if self.panels.combat && self.vulpex.combat_window.tab == crate::ui::combat_window::SIDES_TAB {
            self.world.group_data.ensure_members(self.world.groups.active);
            self.world.group_data.ensure_roles(self.world.groups.active);
        }
        if let Some(request) = self.vulpex.combat_window.take_award_request() {
            self.award_notecard_request(request);
        }
        if let Some(job) = self.vulpex.combat_window.take_export() {
            self.export_marker_map(job);
        }
        // from the window's card or from the table itself
        let asked = self.vulpex.combat_window.scoreboard().request.take();
        match asked.or(self.chat_ui.combat.scoreboard_view.request.take()) {
            Some(crate::combat::scoreboard_export::Request::Reset) => {
                self.chat_ui.combat.scoreboard.reset();
                self.vulpex.combat_window.scoreboard().note = None;
            }
            Some(crate::combat::scoreboard_export::Request::Save(format)) => self.save_scoreboard(ctx, p, format, None),
            None => {}
        }
        if let Some((id, volume)) = result.combat_test_sound {
            self.scene.sounds.play_ui_gain(self.audio_engine.as_ref(), id, volume);
        }
        if let Some(slot) = result.combat_preview {
            self.vulpex_preview_award(slot);
        }
    }

    /// Where the guide leads outside the Combat window.
    fn vulpex_guide_ask(&mut self, ctx: &egui::Context, ask: crate::ui::combat_pages::guide::Ask) {
        use crate::ui::combat_pages::guide::Ask;
        match ask {
            Ask::Crosshair => self.options_ui.open_setting("crosshair.show".to_owned()),
            Ask::Shortcuts => self.options_ui.open(ui::options::Page::Shortcuts, 0),
            Ask::RepairBridge => {
                self.bridge_runtime.retry(Instant::now());
                return;
            }
            // the Combat window opened it itself
            Ask::Combat(_) => return,
        }
        crate::ui::combat_pages::guide::to_front(ctx, ui::options::WINDOW, &mut self.panels.settings);
    }

    /// Saves the scoreboard as it stands, at `path` or where the person says.
    fn save_scoreboard(
        &mut self,
        ctx: &egui::Context,
        p: &Palette,
        format: crate::combat::scoreboard_export::Format,
        path: Option<std::path::PathBuf>,
    ) {
        let sheet = crate::combat::scoreboard_export::Sheet::new(
            &self.world,
            &self.chat_ui.combat,
            &self.settings.combat,
            &self.settings.maps.tactical,
            p,
        );
        self.vulpex.combat_window.scoreboard().save(ctx, sheet, format, path);
    }

    /// The Awards page's notecard: saved in the inventory's notecard folder,
    /// or read from a notecard the person chose. Like the build layout's.
    fn award_notecard_request(&mut self, request: crate::ui::combat_award_notecard::Request) {
        use crate::ui::combat_award_notecard::Request;
        use aurora_net::inventory::notecard::Notecard;
        let notes = &mut self.vulpex.combat_window.award_notes;
        match request {
            Request::Export { name, text } => {
                let data = Notecard::default().encode(&text);
                let parent = self
                    .world
                    .inventory
                    .folders
                    .values()
                    .find(|folder| !folder.library && folder.info.type_default == 7)
                    .map_or(self.world.inventory.root, |folder| folder.info.id);
                match data {
                    Ok(data) if !parent.is_nil() && notes.pending_save.is_none() => {
                        let request = uuid::Uuid::new_v4();
                        notes.pending_save = Some(request);
                        notes.message = aurora_i18n::tr!("notecard-saving").into();
                        self.send(NetCommand::CreateNotecardItem {
                            request,
                            parent,
                            name,
                            data,
                            permissions: None,
                        });
                    }
                    Err(reason) => notes.message = reason,
                    Ok(_) => notes.message = aurora_i18n::tr!("session-saving-is-unavailable-in-this-region").into(),
                }
            }
            Request::Load(id) => {
                if self.world.inventory.can_preview(7)
                    && notes.pending_load.is_none()
                    && crate::ui::combat_award_notecard::usable(&self.world, id)
                    && let Some(item) = self.world.inventory.items.get(&id).cloned()
                {
                    notes.pending_load = Some(id);
                    notes.message = aurora_i18n::tr!("build-layout-loading").into();
                    self.send(NetCommand::PreviewInventoryItem(item));
                }
            }
        }
    }

    /// Escape ends a shape being drawn on the map; true when it took the key.
    pub(super) fn vulpex_escape_cancels_drawing(&mut self, event: &WindowEvent) -> bool {
        if self.settings.maps.tactical.session.draw.is_some()
            && matches!(event, WindowEvent::KeyboardInput { event: ke, .. }
                if ke.state == ElementState::Pressed && ke.physical_key == PhysicalKey::Code(winit::keyboard::KeyCode::Escape))
        {
            self.settings.maps.tactical.session.clear_stroke();
            return true;
        }
        false
    }

    /// Escape leaves a side's name as it was; true when it took the key.
    pub(super) fn vulpex_scoreboard_escape(&mut self) -> bool {
        self.chat_ui.combat.scoreboard_view.edit.take().is_some()
    }

    /// The ping key: its capture in the Combat window, then a tap (ping,
    /// answer, contact) or a hold (the wheel). True when it took the key.
    pub(super) fn vulpex_ping_key(&mut self, code: KeyCode, input: &Input, pressed: bool, repeat: bool, typing: bool, mods: Mods) -> bool {
        if pressed && !repeat && !Input::is_modifier(code) {
            let key = (code != KeyCode::Escape).then(|| Input::key(code));
            if self.vulpex_capture_bind(key) {
                return true;
            }
        }
        if self.vulpex_scoreboard_input(input, pressed, repeat, typing, mods) {
            return true;
        }
        self.vulpex_ping_input(input, pressed, repeat, typing, mods)
    }

    /// A bind the Combat window waits for takes this key or button: the
    /// scoreboard's first, then the ping's; or a shortcut of the viewer the
    /// guide waits for. None (Escape) leaves it as it was. False when no
    /// bind was waiting.
    fn vulpex_capture_bind(&mut self, input: Option<Input>) -> bool {
        if let Some((action, slot)) = self.vulpex.combat_window.guide.capture.take() {
            if let Some(input) = input {
                let mods = self.binding_mods(matches!(input, Input::Mouse(_)));
                let binding = crate::keybinds::Binding::captured(input, mods);
                self.settings.keybinds.set(action, slot, Some(binding));
                self.settings.maps.tactical.mark_unsaved();
            }
            return true;
        }
        let combat = &mut self.settings.combat;
        let tactical = &mut self.settings.maps.tactical;
        let scoreboard = std::mem::take(&mut combat.capture_scoreboard);
        let ping = std::mem::take(&mut tactical.session.capture_key);
        if !scoreboard && !ping {
            return false;
        }
        if let Some(input) = input {
            let bind = match input {
                Input::Key(key) => key,
                Input::Mouse(button) => format!("{}{button}", crate::combat::tactical::MOUSE_KEY_PREFIX),
            };
            if scoreboard {
                combat.scoreboard_bind = bind;
            } else {
                tactical.key = bind;
            }
            tactical.mark_unsaved();
        }
        true
    }

    /// The ping mouse button (middle, back, forward, extra), when it is the
    /// bound one: its capture in the Combat window, then the same tap or hold
    /// as the key. True when it took the button.
    pub(super) fn vulpex_ping_mouse(&mut self, button: MouseButton, pressed: bool) -> bool {
        let Some(input) = Input::mouse(button) else {
            return false;
        };
        if pressed && self.vulpex_capture_bind(Some(input.clone())) {
            return true;
        }
        let typing = self.egui_ctx.egui_wants_keyboard_input() || egui::Popup::is_any_open(&self.egui_ctx);
        let mods = Mods {
            ctrl: self.ctrl,
            alt: self.alt,
            shift: self.shift,
        };
        if self.vulpex_scoreboard_input(&input, pressed, false, typing, mods) {
            return true;
        }
        self.vulpex_ping_input(&input, pressed, false, typing, mods)
    }

    /// The scoreboard's key or mouse button: held down, it shows the table
    /// over the world; released, the table fades out. True when it took the
    /// input. Nothing while typing in chat, and no modifier alone.
    fn vulpex_scoreboard_input(&mut self, input: &Input, pressed: bool, repeat: bool, typing: bool, mods: Mods) -> bool {
        // The release always ends a hold, whatever has the focus by then:
        // a key that came up behind a focused widget or a held modifier
        // must never leave the table stuck on screen.
        if !pressed && self.chat_ui.combat.scoreboard_view.held() && *input == self.settings.combat.scoreboard_input() {
            self.chat_ui.combat.scoreboard_view.release(Instant::now());
            return true;
        }
        // Still held while a side's name is typed: its repeats are not the
        // field's, where Tab would end the typing.
        if repeat && self.chat_ui.combat.scoreboard_view.held() && *input == self.settings.combat.scoreboard_input() {
            return true;
        }
        if !(self.in_world()
            && self.settings.combat.enabled
            && self.settings.combat.scoreboard
            && *input == self.settings.combat.scoreboard_input()
            && !typing
            && !mods.ctrl
            // Alt+Tab is the OS's window switch (Windows, most Linux
            // desktops): the key under Alt is left to it, everywhere. Tab
            // alone shows the table in mouselook too, and holding Alt there
            // still frees the mouse for the table's buttons
            && !mods.alt
            && !mods.shift
            // (the table itself may be under the mouse, still fading)
            && (!self.ui_takes_pointer() || self.chat_ui.combat.scoreboard_view.active(Instant::now())))
        {
            return false;
        }
        let now = Instant::now();
        if pressed && !repeat {
            self.chat_ui.combat.scoreboard_view.press(now);
        } else if !pressed {
            self.chat_ui.combat.scoreboard_view.release(now);
        }
        true
    }

    fn vulpex_ping_input(&mut self, input: &Input, pressed: bool, repeat: bool, typing: bool, mods: Mods) -> bool {
        if !(self.in_world()
            && self.settings.maps.tactical.pings_enabled
            && self.settings.maps.tactical.available()
            && *input == self.settings.maps.tactical.input()
            && ((!typing && !mods.ctrl && !mods.alt && !mods.shift && !self.ui_takes_pointer()) || self.vulpex.tactical_press.is_some()))
        {
            return false;
        }
        if pressed && !repeat && self.vulpex.tactical_press.is_none() {
            let point = self.gfx.as_ref().and_then(|g| {
                let pixel = if self.camera.mouselook() {
                    let s = g.window.inner_size();
                    (s.width as f32 * 0.5, s.height as f32 * 0.5)
                } else {
                    self.cursor_pos
                };
                let ray = g.renderer.cursor_ray(pixel.0, pixel.1)?;
                self.scene.tactical_pick(&self.world, ray, self.settings.draw_distance)
            });
            let target = self.settings.maps.tactical.session.aimed_ping;
            let upgrade = self
                .settings
                .maps
                .tactical
                .recent_tap(Instant::now())
                .filter(|id| target.is_none_or(|target| target == *id));
            let contact = point.is_some_and(|(_, contact)| contact);
            let point = point.map(|(point, _)| {
                let (x, y) = ui::minimap::to_global(&self.world, point);
                [x, y, point.z as f64]
            });
            let rect = self.egui_ctx.content_rect();
            let center = if self.camera.mouselook() {
                rect.center()
            } else {
                let cursor = self.egui_ctx.input(|i| i.pointer.hover_pos()).unwrap_or(rect.center());
                // Leave enough room for all four sectors and the footer.
                egui::pos2(
                    cursor.x.clamp(rect.left() + 156.0, (rect.right() - 156.0).max(rect.left() + 156.0)),
                    cursor.y.clamp(rect.top() + 148.0, (rect.bottom() - 218.0).max(rect.top() + 148.0)),
                )
            };
            self.vulpex.tactical_press = Some(crate::combat::ping_ui::Press {
                since: Instant::now(),
                point,
                center,
                target,
                contact,
                upgrade,
                region: self.world.main_region,
            });
        } else if !pressed && let Some(press) = self.vulpex.tactical_press.take() {
            let kind = if press.wheel(self.settings.maps.tactical.hold_ms) {
                crate::combat::tactical::wheel_selection(&self.egui_ctx, press.center)
            } else if press.upgrade.is_some() {
                self.settings
                    .maps
                    .tactical
                    .tap(press.point, press.contact, press.upgrade, Instant::now());
                None
            } else if let Some(id) = press.target {
                self.settings.maps.tactical.respond(id, Instant::now());
                None
            } else {
                self.settings.maps.tactical.tap(press.point, press.contact, None, Instant::now());
                None
            };
            if let Some(kind) = kind
                && let Some(point) = press.point
            {
                self.settings.maps.tactical.ping(point, kind);
            }
            self.mouselook_alt_cursor();
        }
        true
    }

    /// Mouse buttons under the ping wheel: the right button closes it, and
    /// nothing fires, grabs or drags the camera through it. True when taken.
    pub(super) fn vulpex_mouse_button(&mut self, button: MouseButton, state: ElementState) -> bool {
        if state != ElementState::Pressed || !self.vulpex_wheel_open() {
            return false;
        }
        if button == MouseButton::Right {
            self.vulpex.tactical_press = None;
            self.mouselook_alt_cursor();
        }
        true
    }

    /// The bridge's Combat traffic, after Aurora's queries: the group
    /// members the colours, friendly residents and pings need, the tactical
    /// pings and sets sent and received (`combat::transport`), and the Combat
    /// subscription.
    pub(super) fn vulpex_bridge(&mut self, endpoint: &Option<aurora_net::bridge::Endpoint>) {
        self.vulpex_tactical_traffic(endpoint.as_ref());
        for ping in &self.settings.maps.tactical.session.pings {
            if !ping.own() {
                self.world.social.want_name(ping.sender);
            }
            for responder in &ping.responders {
                self.world.social.want_name(*responder);
            }
        }
        self.vulpex_combat_subscription(endpoint.as_ref());
    }

    fn vulpex_tactical_traffic(&mut self, endpoint: Option<&aurora_net::bridge::Endpoint>) {
        let worn = self.world.groups.active;
        let cfg = &mut self.settings.maps.tactical;
        // the worn group's list also says who may send marker sets
        if cfg.sides.active_group {
            self.world.group_data.ensure_members(worn);
        }
        if cfg.available() && cfg.sides.enabled {
            for group in cfg.sides.friendly_groups(worn) {
                self.world.group_data.ensure_members(group);
            }
        }
        let friendly = if cfg.available() {
            cfg.sides
                .resolve(&self.world, &cfg.recipients, crate::combat::sides::nearby(&self.world))
                .0
        } else {
            Default::default()
        };
        let here = crate::combat::sides::in_region(&self.world);
        let peers = crate::combat::transport::Peers {
            here: &here,
            me: self.world.agent_id,
            group: self
                .world
                .group_data
                .get(&worn)
                .filter(|g| cfg.sides.active_group && g.members_complete),
            friendly: &friendly,
            friendly_ready: !cfg.sides.group_loading(&self.world),
        };
        let now = Instant::now();
        // Expiry must also run when the minimap window is closed.
        cfg.prune();
        if !cfg.pings_enabled {
            cfg.session.stop_pings();
        }
        for (sender, payload) in std::mem::take(&mut self.bridge_runtime.vulpex.tactical) {
            cfg.receive(sender, &payload, &peers, now);
        }
        let packets = cfg.send(&peers, endpoint.is_some(), now);
        if std::mem::take(&mut cfg.session.sound_pending)
            && cfg.ping_sound
            && let Some(id) = crate::combat::asset_id(&cfg.sound_asset).id()
        {
            self.scene.sounds.play_ui_gain(self.audio_engine.as_ref(), id, cfg.sound_volume);
        }
        if let Some(endpoint) = endpoint {
            for crate::combat::transport::Packet { targets, payload } in packets {
                self.send(NetCommand::BridgeQuery {
                    request: Uuid::new_v4(),
                    endpoint: endpoint.clone(),
                    query: aurora_net::bridge::query::Query::Tactical { targets, payload },
                });
            }
        }
    }

    /// Tells the worn bridge whether to relay the deaths: when it changes,
    /// for a new bridge, and every ten seconds.
    fn vulpex_combat_subscription(&mut self, endpoint: Option<&aurora_net::bridge::Endpoint>) {
        let Some(endpoint) = endpoint else {
            self.vulpex.combat_subscription = None;
            return;
        };
        let enabled = self.settings.combat.active();
        let now = Instant::now();
        if enabled && self.vulpex.combat_subscription.is_some_and(|(_, was, _)| !was) && self.chat_ui.combat.received > 0 {
            self.chat_ui.combat.awards.invalidate();
        }
        let due = self
            .vulpex
            .combat_subscription
            .is_none_or(|(epoch, previous, at)| epoch != endpoint.token || previous != enabled || now.duration_since(at).as_secs() >= 10);
        if due {
            self.vulpex.combat_subscription = Some((endpoint.token, enabled, now));
            self.send(NetCommand::BridgeQuery {
                request: Uuid::new_v4(),
                endpoint: endpoint.clone(),
                query: aurora_net::bridge::query::Query::Combat(enabled),
            });
        }
    }
}

impl App {
    /// The SLMC activity window, and its lists from the SLMC relay: asked
    /// every two minutes while the window is open, on a worker thread. The
    /// list is kept in the settings (shown at the next start until the relay
    /// answers) without writing them for it.
    fn vulpex_slmc(&mut self, ctx: &egui::Context, p: &Palette) {
        // AURORA_DEMO_SLMC opens the window once, with the demo's list
        // unless it is `relay`
        static DEMO_OPEN: std::sync::Once = std::sync::Once::new();
        if crate::vulpex::slmc::demo_open() {
            DEMO_OPEN.call_once(|| self.panels.slmc = true);
        }
        let demo = crate::vulpex::slmc::demo_list();
        let relay = if demo { None } else { crate::vulpex::slmc::relay_url() };
        if !self.panels.slmc {
            self.vulpex.slmc_relay.closed();
        } else if let Some(url) = &relay
            && let Some(answer) = self.vulpex.slmc_relay.poll(url)
            && self.settings.slmc.apply_relay(&answer)
        {
            self.vulpex.slmc_window.invalidate();
        }
        let source = ui::slmc_window::Source {
            configured: demo || relay.is_some(),
            failed: relay.is_some() && self.vulpex.slmc_relay.failed,
        };
        self.vulpex
            .slmc_window
            .show(ctx, p, &self.settings, &mut self.world, &mut self.panels.slmc, source);
    }
}
