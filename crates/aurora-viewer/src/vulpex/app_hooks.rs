//! Vulpex's part of the frame loop: the Combat state the `App` keeps and the
//! code Aurora's `app.rs` calls at its hooks, one line each. A child of
//! `app` (attached with `#[path]`) so it reaches the `App`'s private fields.
use super::*;
use uuid::Uuid;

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
    /// The demo's last synthetic kill (the `kill-confirm` scenario paces it
    /// in real time, whatever the frame rate is).
    pub(super) demo_kill_last: Option<Instant>,
    /// The `scoreboard` scenario's last synthetic deaths, and whether its
    /// burst happened (None until then).
    pub(super) demo_scoreboard_last: Option<Instant>,
    /// The made-up teams are in the table.
    pub(super) demo_scoreboard_teams: bool,
    /// The scenario's files saved so far.
    pub(super) demo_scoreboard_saves: u8,
    pub(super) combat_window: ui::combat_window::CombatWindow,
    pub(super) slmc_window: ui::slmc_window::SlmcWindow,
    /// The SLMC window's requests to the SLMC relay (vulpex/slmc.rs).
    pub(super) slmc_relay: crate::vulpex::slmc::Relay,
    /// The picture of the annotated map being made on a worker
    /// (vulpex/map_export.rs): its message when it is done.
    pub(super) map_export: Option<std::sync::mpsc::Receiver<String>>,
}

impl Default for Vulpex {
    fn default() -> Self {
        Self {
            combat_subscription: None,
            tactical_press: None,
            combat_saved: Instant::now(),
            region: None,
            demo_kill_last: None,
            demo_scoreboard_last: None,
            demo_scoreboard_teams: false,
            demo_scoreboard_saves: 0,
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
        if !(self.settings.combat.medals || self.chat_ui.combat.preview_medal.is_some() || self.panels.combat) {
            return Vec::new();
        }
        self.settings
            .combat
            .medal_textures
            .iter()
            .filter_map(|s| uuid::Uuid::parse_str(s).ok())
            .filter(|id| !id.is_nil())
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
        if self.demo && std::env::var_os("AURORA_DEMO_COMBAT").is_some() {
            self.vulpex_demo();
        }
    }

    /// The `AURORA_DEMO_COMBAT` scenarios (docs/TESTING.md, "Combat 2.0").
    fn vulpex_demo(&mut self) {
        if std::env::var("AURORA_DEMO_COMBAT").is_ok_and(|value| value == "vehicle") {
            self.vulpex_demo_vehicle();
            return;
        }
        if std::env::var("AURORA_DEMO_COMBAT").is_ok_and(|value| value == "health") {
            self.vulpex_demo_health();
            return;
        }
        if std::env::var("AURORA_DEMO_COMBAT").is_ok_and(|value| value == "rez-queue") {
            self.vulpex_demo_rez_queue();
            return;
        }
        if std::env::var("AURORA_DEMO_COMBAT").is_ok_and(|value| value == "kill-confirm") {
            self.vulpex_demo_kill_confirm();
            return;
        }
        if std::env::var("AURORA_DEMO_COMBAT").is_ok_and(|value| value == "scoreboard") {
            self.vulpex_demo_scoreboard();
            return;
        }
        // Combat mode off, for the greyed pages and their banner; the demo
        // never saves settings, so the user's own stay as they are.
        if std::env::var("AURORA_DEMO_COMBAT").is_ok_and(|value| value == "off") {
            self.settings.combat.enabled = false;
            return;
        }
        let ping_demo = std::env::var("AURORA_DEMO_COMBAT").is_ok_and(|value| matches!(value.as_str(), "pings" | "ping-wheel"));
        let navigation_demo = ping_demo || std::env::var("AURORA_DEMO_COMBAT").is_ok_and(|value| value == "navigation");
        if self.frame_count == 600 {
            self.world.chat_log.set_grid("demo".into());
            self.world.chat_log.login_named(self.world.agent_id, None);
            self.panels.chat = !navigation_demo;
            self.panels.minimap = true;
            self.panels.people = false;
            let rect = self.egui_ctx.content_rect();
            ui::widgets::place_floater(
                &self.egui_ctx,
                "conversations",
                egui::pos2(16.0, (rect.bottom() - 364.0).max(80.0)),
                egui::vec2(760.0, 300.0),
            );
            let workspace_demo = navigation_demo
                || std::env::var("AURORA_DEMO_COMBAT").is_ok_and(|value| {
                    matches!(
                        value.as_str(),
                        "workspace" | "callouts" | "allies" | "sides" | "feed" | "feed-cards"
                    )
                });
            self.settings.combat.journal = true;
            self.settings.combat.killmarker = !workspace_demo;
            self.settings.combat.kill_confirm = !workspace_demo;
            self.settings.combat.medals = !workspace_demo;
            self.settings.combat.feed = !workspace_demo;
            self.settings.combat.feed_position = crate::combat::Settings::default().feed_position;
            self.settings.maps.tactical.enabled = true;
            if std::env::var("AURORA_DEMO_COMBAT").is_ok_and(|value| matches!(value.as_str(), "allies" | "sides")) {
                // The nearest demo avatar is friendly by name and the next one
                // hostile by name; the others follow their groups. A third
                // one's group title is marked hostile.
                self.settings.combat.enabled = true;
                self.settings.maps.tactical.tools_enabled = true;
                let near: Vec<Uuid> = ui::minimap::avatars(&self.world).0.into_iter().map(|(id, ..)| id).take(3).collect();
                let third_title = near
                    .get(2)
                    .and_then(|id| self.world.objects.avatars().find(|(_, o)| o.full_id == *id))
                    .and_then(|(_, o)| o.group_title());
                let t = &mut self.settings.maps.tactical;
                for (id, stance) in near
                    .into_iter()
                    .zip([crate::combat::sides::Stance::Friendly, crate::combat::sides::Stance::Hostile])
                {
                    t.sides.set_stance(&mut t.recipients, id, stance);
                }
                if let Some(title) = third_title {
                    t.sides.set_title_stance(&title, crate::combat::sides::Stance::Hostile);
                }
                self.panels.minimap = true;
            }
            if let Ok(value) = std::env::var("AURORA_DEMO_COMBAT")
                && matches!(value.as_str(), "feed" | "feed-cards")
            {
                // The kill feed in its test mode, with its made-up kills.
                self.settings.combat.enabled = true;
                self.settings.combat.feed = true;
                self.settings.combat.feed_test = true;
                self.settings.combat.feed_position = [0.55, 0.22];
                self.settings.combat.feed_style = if value == "feed" {
                    crate::combat::feed::STYLE_COMPACT
                } else {
                    crate::combat::feed::STYLE_CARDS
                };
            }
            if std::env::var("AURORA_DEMO_COMBAT").is_ok_and(|value| value == "radar") {
                // The tactical radar zoomed in (about 7 m to the edge of its
                // disc): the demo avatars past it become pins on the bezel. A
                // demo never saves its settings.
                self.settings.maps.mini_scale = 3000.0;
            }
            if std::env::var("AURORA_DEMO_COMBAT").is_ok_and(|value| value == "callouts") {
                let (x, y) = ui::minimap::to_global(&self.world, self.world.agent.position);
                self.settings.maps.tactical.markers = crate::combat::tactical::demo_callouts([x, y], self.world.agent.position.z as f64);
                self.settings.maps.tactical.session.editing = true;
            }
            self.settings.maps.tactical.pings_enabled = navigation_demo || !workspace_demo;
            if navigation_demo {
                self.settings.combat.enabled = true;
                self.settings.maps.tactical.tools_enabled = true;
                self.settings.maps.tactical.offscreen_pings = true;
                self.panels.minimap = false;
                self.settings.maps.tactical.session.pings.clear();
                for (n, (dx, dy, kind)) in [(45.0, 0.0, 1), (46.0, 1.0, 3), (-45.0, 0.0, 2), (0.0, 45.0, 0), (0.0, -45.0, 3)]
                    .into_iter()
                    .enumerate()
                {
                    let (x, y) = crate::ui::minimap::to_global(&self.world, self.world.agent.position);
                    let position = [x + dx, y + dy, self.world.agent.position.z as f64 + 2.0];
                    let marker = self.settings.maps.tactical.ping_marker(uuid::Uuid::new_v4(), kind, position);
                    self.settings.maps.tactical.session.pings.push(crate::combat::tactical::Ping::new(
                        marker,
                        kind,
                        Instant::now() + Duration::from_millis(n as u64),
                    ));
                }
            }
            let (x, y) = ui::minimap::to_global(&self.world, self.world.agent.position);
            self.settings
                .maps
                .tactical
                .add_marker([x + 12.0, y - 8.0, self.world.agent.position.z as f64]);
            self.settings.maps.tactical.markers[0].radius = 6.0;
            for (shape, start, end) in [
                (
                    crate::combat::tactical::Shape::Square,
                    [x - 22.0, y + 10.0, 30.0],
                    [x - 10.0, y + 22.0, 30.0],
                ),
                (
                    crate::combat::tactical::Shape::Line,
                    [x - 22.0, y - 18.0, 30.0],
                    [x + 20.0, y - 12.0, 30.0],
                ),
            ] {
                if let Some(marker) = crate::combat::tactical::Marker::drawn(shape, start, end, self.settings.maps.tactical.colors[2]) {
                    self.settings.maps.tactical.markers.push(marker);
                }
            }
        }
        if ping_demo && self.frame_count == 620 {
            let cfg = &mut self.settings.maps.tactical;
            cfg.seconds = 30.0;
            cfg.distances = true;
            cfg.share = true;
            cfg.send_enabled = true;
            cfg.ping_audience = crate::combat::sides::AUDIENCE;
            let alex = uuid::Uuid::from_u128(0xc201);
            let mika = uuid::Uuid::from_u128(0xc202);
            self.world.social.names.insert(alex, "Alex Rivers".into());
            self.world.social.names.insert(mika, "Mika Stone".into());
            cfg.session.pings.clear();
            let forward = self.camera.forward();
            let right = forward.cross(Vec3::Z).normalize_or(Vec3::Y);
            for (offset, height, kind, sender) in [(-8.0, 6.0, 1, alex), (8.0, 0.0, 3, mika), (0.0, 0.0, 2, uuid::Uuid::nil())] {
                let point = self.camera.position + forward * 32.0 + right * offset + Vec3::Z * height;
                let mut ping = crate::combat::tactical::Ping::new(
                    {
                        let (x, y) = crate::ui::minimap::to_global(&self.world, point);
                        cfg.ping_marker(uuid::Uuid::new_v4(), kind, [x, y, point.z as f64])
                    },
                    kind,
                    Instant::now(),
                );
                ping.sender = sender;
                if ping.own() {
                    ping.responders.insert(alex);
                    ping.sharing = crate::combat::pings::ShareState::Attempted;
                }
                cfg.session.pings.push(ping);
            }
            if std::env::var("AURORA_DEMO_COMBAT").is_ok_and(|value| value == "ping-wheel") {
                self.vulpex.tactical_press = Some(crate::combat::ping_ui::Press {
                    since: Instant::now() - Duration::from_secs(1),
                    point: cfg.session.pings.last().map(|p| p.marker.position),
                    center: self.egui_ctx.content_rect().center(),
                    target: None,
                    upgrade: None,
                    contact: false,
                    region: self.world.main_region,
                });
            }
        }
        if !navigation_demo && self.frame_count >= 600 && self.frame_count.is_multiple_of(60) {
            let kind = "DEATH";
            let report = serde_json::json!({"event":kind,"owner":self.world.agent_id,"target":crate::demo::DEMO_FRIEND,"damage":25.0,"type":5,"weapon":"Demo weapon"});
            if let Some(event) = crate::combat::wire::official(&report, Some(true), Some("Demo weapon".into())) {
                crate::combat::tactical_map::mark_danger(&mut self.settings.maps.tactical, &self.world, event.target, Instant::now());
                self.chat_ui
                    .combat
                    .record(event, self.world.agent_id, &self.settings.combat, Instant::now());
            }
            if (self.frame_count - 600).is_multiple_of(240) {
                let (x, y) = ui::minimap::to_global(&self.world, self.world.agent.position);
                self.settings.maps.tactical.session.pings.clear();
                self.settings.maps.tactical.ping(
                    [x + 8.0, y + 5.0, self.world.agent.position.z as f64],
                    ((self.frame_count - 600) / 240) as usize % 4,
                );
            }
        }
    }

    /// `AURORA_DEMO_COMBAT=vehicle`: our avatar sits on the nearest prim of
    /// the plaza (frame 300), which shows the floating text of a stock LBA
    /// v2.32 armour losing hit points every two seconds from frame 360, so
    /// the vehicle armour bar fills, turns amber, then red, and its edge
    /// lights at each drop.
    fn vulpex_demo_vehicle(&mut self) {
        const MAX: f32 = 250.0;
        const STEPS: [f32; 6] = [250.0, 250.0, 180.0, 120.0, 60.0, 25.0];
        match self.frame_count {
            240 => {
                self.settings.combat.enabled = true;
                self.settings.combat.hp_bar.enabled = true;
            }
            300 => self.demo_sit_on_nearest_prim(),
            frame if frame >= 360 && (frame - 360).is_multiple_of(120) => {
                let hp = STEPS[((frame - 360) / 120) as usize % STEPS.len()];
                let objects = &mut self.world.objects;
                let root = objects
                    .index_of_uuid(&self.world.agent_id)
                    .and_then(|i| objects.get(i))
                    .and_then(|avatar| objects.parent_of(avatar))
                    .map(|seat| objects.linkset_root(seat));
                if let Some(o) = root.and_then(|i| objects.get_mut(i)) {
                    let left = hp / MAX;
                    // LBA's own colour: red to green with the hit points left
                    o.text_color = [((1.0 - left) * 255.0) as u8, (left * 255.0) as u8, 0, 255];
                    o.text = crate::combat::vehicle::lba_text(hp, MAX);
                }
                log::info!(
                    "demo vehicle: armour set to {hp}/{MAX}, read {:?}",
                    crate::combat::vehicle::seated(&self.world).map(|(_, armour)| armour)
                );
            }
            _ => {}
        }
    }

    /// `AURORA_DEMO_COMBAT=health`: damage is turned on for the demo region
    /// (frame 240) and our Combat 2.0 health falls every two seconds from
    /// frame 360, as HealthMessages would set it, so the health bar shows
    /// our own hit points while standing.
    fn vulpex_demo_health(&mut self) {
        const STEPS: [f32; 6] = [100.0, 100.0, 80.0, 55.0, 30.0, 12.0];
        match self.frame_count {
            240 => {
                self.settings.combat.enabled = true;
                self.settings.combat.hp_bar.enabled = true;
                if let Some(info) = self
                    .world
                    .main_region
                    .and_then(|handle| self.world.regions.get_mut(&handle))
                    .and_then(|region| region.info.as_mut())
                {
                    std::sync::Arc::make_mut(info).region_flags |= aurora_net::region_flags::ALLOW_DAMAGE;
                }
            }
            frame if frame >= 360 && (frame - 360).is_multiple_of(120) => {
                self.world.health = STEPS[((frame - 360) / 120) as usize % STEPS.len()];
                log::info!(
                    "demo health: set to {}, damage here {}",
                    self.world.health,
                    crate::combat::hp_bar::damage_here(&self.world)
                );
            }
            _ => {}
        }
    }

    /// `AURORA_DEMO_COMBAT=rez-queue`: a fresh simulator report starts an
    /// asset-download backlog at frame 600 and clears it at frame 660.
    fn vulpex_demo_rez_queue(&mut self) {
        let pending = match self.frame_count {
            600 => 3.0,
            660 => 0.0,
            _ => return,
        };
        self.settings.combat.enabled = true;
        self.settings.combat.rez_backlog = true;
        self.settings.combat.feed = false;
        self.settings.combat.killmarker = false;
        self.settings.combat.medals = false;
        self.settings.crosshair.show = true;
        self.panels.chat = false;
        self.panels.minimap = false;
        self.panels.people = false;
        self.panels.combat = false;
        if let Some(handle) = self.world.main_region {
            self.world.apply(NetEvent::Estate(aurora_net::estate::EstateEvent::Stats {
                handle,
                stats: Arc::new(crate::demo::region::stats(pending)),
            }));
            log::info!("demo rez queue: pending downloads {pending}");
        }
    }

    /// `AURORA_DEMO_COMBAT=kill-confirm`: our own kill of a demo avatar every
    /// 90 frames from 600, so the line under the crosshair is always alive and
    /// the capture also sees a new kill replace an old one.
    fn vulpex_demo_kill_confirm(&mut self) {
        if self.frame_count == 600 {
            self.settings.combat.enabled = true;
            self.settings.combat.kill_confirm = true;
            self.settings.combat.feed = false;
            self.settings.combat.killmarker = false;
            self.settings.combat.medals = false;
            self.settings.crosshair.show = true;
            self.panels.chat = false;
            self.panels.minimap = false;
            self.panels.people = false;
            self.panels.combat = false;
            log::info!("demo kill-confirm: on");
        }
        // A kill every second and a half in real time, so the pace is the
        // same at every frame rate.
        if self
            .vulpex
            .demo_kill_last
            .is_none_or(|last| last.elapsed() >= Duration::from_millis(1500))
            && let Some(target) = crate::combat::sides::nearby(&self.world)
                .into_iter()
                .find_map(|(id, _)| (id != self.world.agent_id).then_some(id))
        {
            self.vulpex.demo_kill_last = Some(Instant::now());
            let event = crate::combat::Event {
                actor: self.world.agent_id,
                target,
                kind: crate::combat::Kind::Death,
                damage: Some(100.0),
                damage_type: None,
                weapon: None,
                source: None,
                rezzer: None,
                target_is_avatar: Some(true),
            };
            self.chat_ui
                .combat
                .record(event, self.world.agent_id, &self.settings.combat, Instant::now());
            self.chat_ui.wanted_names.extend([target]);
            log::info!("demo kill-confirm: own kill of {target}");
        }
    }

    /// The `scoreboard` scenario: the nearest avatars take their sides, a
    /// burst of deaths feeds the table (a streak, a suicide, an environment
    /// death, a creature's kill of a player), then it keeps moving every two
    /// seconds, shown whatever the bind is so the captures see it.
    fn vulpex_demo_scoreboard(&mut self) {
        if self.frame_count == 600 {
            self.settings.combat.enabled = true;
            self.settings.combat.scoreboard = true;
            self.settings.combat.feed = false;
            self.settings.combat.killmarker = false;
            self.settings.combat.medals = false;
            self.settings.combat.kill_confirm = false;
            self.settings.crosshair.show = true;
            self.panels.chat = false;
            self.panels.minimap = false;
            self.panels.people = false;
            // the Combat window stays for its scoreboard card when asked for
            self.panels.combat = std::env::var("AURORA_DEMO_OPTIONS").is_ok_and(|page| page.starts_with("combat"));
            // Whoever is there alternates hostile and friendly, so the
            // smallest plaza (one avatar) is still a fight: you against
            // them. Anyone from the sixth on stays unmarked.
            let near: Vec<Uuid> = crate::combat::sides::nearby(&self.world)
                .into_iter()
                .map(|(id, _)| id)
                .filter(|id| *id != self.world.agent_id)
                .collect();
            let t = &mut self.settings.maps.tactical;
            for (i, id) in near.into_iter().take(6).enumerate() {
                let stance = if i % 2 == 0 {
                    crate::combat::sides::Stance::Hostile
                } else {
                    crate::combat::sides::Stance::Friendly
                };
                t.sides.set_stance(&mut t.recipients, id, stance);
            }
            log::info!("demo scoreboard: on");
        }
        self.chat_ui.combat.scoreboard_view.force = !self.panels.combat;
        self.chat_ui.combat.scoreboard_view.demo_cursor = matches!(
            std::env::var("AURORA_DEMO_SCOREBOARD").as_deref(),
            Ok("cursor" | "rename" | "confirm")
        );
        self.vulpex.combat_window.scoreboard().reveal = self.panels.combat;
        // The scripted burst once the scene is settled.
        if self.vulpex.demo_scoreboard_last.is_none() {
            let others: Vec<Uuid> = crate::combat::sides::nearby(&self.world)
                .into_iter()
                .map(|(id, _)| id)
                .filter(|id| *id != self.world.agent_id)
                .collect();
            // The plaza's cast is small: evens are hostile, odds friendly
            // (the setup above), so one avatar already gives a fight.
            let (Some(h1), f1) = (others.first().copied(), others.get(1).copied()) else {
                return;
            };
            let h2 = others.get(2).copied();
            let f2 = others.get(3).copied();
            let f3 = others.get(4).copied();
            let unmarked: Vec<Uuid> = others.into_iter().skip(5).collect();
            self.vulpex.demo_scoreboard_last = Some(Instant::now());
            let me = self.world.agent_id;
            let mut events = vec![
                // One hostile falls six times: my Shutdown threshold.
                Self::demo_death(me, h1, Some("Rifle")),
                Self::demo_death(me, h1, Some("Rifle")),
                Self::demo_death(me, h1, Some("Rifle")),
                Self::demo_death(me, h1, Some("Rifle")),
                Self::demo_death(me, h1, Some("Rifle")),
                Self::demo_death(me, h1, Some("Rifle")),
                // Their answer, twice.
                Self::demo_death(h1, me, Some("SMG")),
            ];
            if let Some(f1) = f1 {
                events.push(Self::demo_death(f1, h1, Some("Pistol")));
            }
            if let Some(h2) = h2 {
                events.push(Self::demo_death(me, h2, Some("SMG")));
                if let Some(f2) = f2 {
                    events.push(Self::demo_death(h2, f2, None));
                    events.push(Self::demo_death(f2, f2, None));
                }
            }
            if let Some(f3) = f3 {
                events.push(Self::demo_death(f3, h1, Some("Pistol")));
            }
            for id in unmarked.iter().take(2) {
                events.push(Self::demo_death(Uuid::nil(), *id, None));
            }
            // A creature's death is no row; its kill of a player is.
            events.push(Self::demo_death_target(Uuid::from_u128(0xC0FFEE), me, None, Some(true)));
            for event in &mut events {
                self.chat_ui
                    .wanted_names
                    .extend([event.actor, event.target].into_iter().filter(|id| !id.is_nil()));
                self.chat_ui.combat.record(
                    std::mem::replace(event, Self::demo_death(Uuid::nil(), Uuid::nil(), None)),
                    self.world.agent_id,
                    &self.settings.combat,
                    Instant::now(),
                );
            }
            log::info!("demo scoreboard: burst of {} deaths", events.len());
            return;
        }
        // Two made-up teams: a table that stands still, to look at.
        if let Ok(mode) = std::env::var("AURORA_DEMO_SCOREBOARD") {
            if !std::mem::replace(&mut self.vulpex.demo_scoreboard_teams, true) {
                self.vulpex_demo_scoreboard_teams();
                let view = &mut self.chat_ui.combat.scoreboard_view;
                view.sure = mode == "confirm";
                view.edit = (mode == "rename").then(|| crate::combat::scoreboard::Edit {
                    side: 0,
                    text: "Red Foxes".to_owned(),
                    fresh: true,
                });
            }
            return;
        }
        // Then a couple of deaths every two seconds, in real time.
        if self
            .vulpex
            .demo_scoreboard_last
            .is_none_or(|last| last.elapsed() >= Duration::from_millis(2000))
            && let (Some(f1), Some(h1), Some(h2)) = {
                let others: Vec<Uuid> = crate::combat::sides::nearby(&self.world)
                    .into_iter()
                    .map(|(id, _)| id)
                    .filter(|id| *id != self.world.agent_id)
                    .collect();
                (others.first().copied(), others.get(3).copied(), others.get(4).copied())
            }
        {
            self.vulpex.demo_scoreboard_last = Some(Instant::now());
            let me = self.world.agent_id;
            let mut events = [Self::demo_death(f1, h1, Some("Rifle")), Self::demo_death(me, h2, Some("SMG"))];
            for event in &mut events {
                self.chat_ui
                    .wanted_names
                    .extend([event.actor, event.target].into_iter().filter(|id| !id.is_nil()));
                self.chat_ui.combat.record(
                    std::mem::replace(event, Self::demo_death(Uuid::nil(), Uuid::nil(), None)),
                    self.world.agent_id,
                    &self.settings.combat,
                    Instant::now(),
                );
            }
        }
    }

    /// `AURORA_DEMO_SCOREBOARD`: four against four in place of the plaza's
    /// few, one of them a team killer.
    fn vulpex_demo_scoreboard_teams(&mut self) {
        use crate::combat::sides::Stance;
        let me = self.world.agent_id;
        let id = |n: u128| Uuid::from_u128(0x5C0E_0000 + n);
        let names = [
            "Kira Moon",
            "Dax Holm",
            "Jun Harker",
            "Orion Example",
            "Rook Ansel",
            "Mira Stone",
            "Tess With A Very Long Display Name",
        ];
        let tactical = &mut self.settings.maps.tactical;
        for (n, name) in names.into_iter().enumerate() {
            let who = id(n as u128);
            self.world.social.names.insert(who, name.to_owned());
            let stance = if n < 3 { Stance::Friendly } else { Stance::Hostile };
            tactical.sides.set_stance(&mut tactical.recipients, who, stance);
        }
        let (kira, dax, jun) = (id(0), id(1), id(2));
        let (orion, rook, mira, tess) = (id(3), id(4), id(5), id(6));
        // who, whom, how many times; Jun kills two allies and no enemy
        let kills = [
            (kira, orion, 5),
            (kira, tess, 3),
            (me, rook, 4),
            (me, mira, 2),
            (dax, tess, 5),
            (jun, dax, 2),
            (orion, kira, 5),
            (rook, me, 3),
            (rook, jun, 1),
            (mira, dax, 3),
        ];
        self.chat_ui.combat.scoreboard.reset();
        for (actor, target, times) in kills {
            for _ in 0..times {
                self.chat_ui
                    .combat
                    .scoreboard
                    .record(&Self::demo_death(actor, target, Some("Rifle")));
            }
        }
    }

    /// A synthetic avatar death for the `scoreboard` demo.
    fn demo_death(actor: Uuid, target: Uuid, weapon: Option<&str>) -> crate::combat::Event {
        Self::demo_death_target(actor, target, weapon, Some(true))
    }

    /// The same, for a target that may be a creature.
    fn demo_death_target(actor: Uuid, target: Uuid, weapon: Option<&str>, avatar: Option<bool>) -> crate::combat::Event {
        crate::combat::Event {
            actor,
            target,
            kind: crate::combat::Kind::Death,
            damage: Some(100.0),
            damage_type: None,
            weapon: weapon.map(String::from),
            source: None,
            rezzer: None,
            target_is_avatar: avatar,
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
                && let crate::ui::combat_cards::AssetId::Id(id) = crate::ui::combat_cards::asset_id(&cfg.kill_asset)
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
            if on && let crate::ui::combat_cards::AssetId::Id(id) = crate::ui::combat_cards::asset_id(asset) {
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
            && let Ok(id) = uuid::Uuid::parse_str(asset)
            && !id.is_nil()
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
        if crosshair && settings.combat.enabled && settings.combat.rez_backlog && combat.rez_backlog.active() {
            let demo = ui::crosshair::demo(&settings.crosshair);
            let crosshair = demo.as_ref().unwrap_or(&settings.crosshair);
            if crosshair.show {
                let at = crate::combat::rez_backlog::warning_anchor(ctx.content_rect().center(), crosshair.size);
                let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("vulpex-rez-queue")));
                let font = egui::FontId::proportional(13.0);
                let text = aurora_i18n::tr!("combat-rez-queue");
                painter.text(at + egui::vec2(1.0, 1.0), egui::Align2::CENTER_TOP, text, font.clone(), p.navy);
                painter.text(at, egui::Align2::CENTER_TOP, text, font, p.warn);
            }
        }
        if crosshair && settings.combat.enabled && settings.combat.kill_confirm {
            let demo = ui::crosshair::demo(&settings.crosshair);
            let crosshair = demo.as_ref().unwrap_or(&settings.crosshair);
            if crosshair.show {
                let at = crate::combat::kill_confirm::anchor(ctx.content_rect().center(), crosshair.size);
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
        if result.changed {
            self.settings.maps.tactical.mark_unsaved();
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

    /// `AURORA_DEMO_SCOREBOARD_EXPORT=<folder>`: once the `scoreboard`
    /// scenario has fought, the PNG then the CSV are saved there, without the
    /// dialog; with `AURORA_DEMO_SCOREBOARD_RESET=1` the table then empties,
    /// with `confirm` its confirmation opens.
    fn vulpex_demo_scoreboard_export(&mut self, ctx: &egui::Context, p: &Palette) {
        use crate::combat::scoreboard_export::Format;
        let Some(folder) = std::env::var_os("AURORA_DEMO_SCOREBOARD_EXPORT").map(std::path::PathBuf::from) else {
            return;
        };
        if self.frame_count < 1000 || self.vulpex.demo_scoreboard_last.is_none() || self.vulpex.combat_window.scoreboard().busy() {
            return;
        }
        let step = self.vulpex.demo_scoreboard_saves;
        self.vulpex.demo_scoreboard_saves = step.saturating_add(1);
        match step {
            0 => self.save_scoreboard(ctx, p, Format::Png, Some(folder.join("scoreboard.png"))),
            1 => self.save_scoreboard(ctx, p, Format::Csv, Some(folder.join("scoreboard.csv"))),
            2 => match std::env::var("AURORA_DEMO_SCOREBOARD_RESET").as_deref() {
                Ok("confirm") => self.vulpex.combat_window.scoreboard().confirm = true,
                Ok(_) => {
                    self.vulpex.combat_window.scoreboard().request = Some(crate::combat::scoreboard_export::Request::Reset);
                }
                Err(_) => {}
            },
            _ => {}
        }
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
                    && let Some(item) = self
                        .world
                        .inventory
                        .items
                        .get(&id)
                        .filter(|item| {
                            item.asset_type == 7
                                && crate::world::inventory::actions::held(&self.world.inventory, item)
                                    & crate::world::inventory::actions::COPY
                                    != 0
                                && !self.world.inventory.in_folder_type(id, 14)
                        })
                        .cloned()
                {
                    notes.pending_load = Some(id);
                    notes.message = aurora_i18n::tr!("build-layout-loading").into();
                    self.send(NetCommand::PreviewInventoryItem(item));
                }
            }
        }
    }

    /// `AURORA_DEMO_OPTIONS=combat/…`: a Combat window page or the editor.
    pub(super) fn vulpex_demo_options(&mut self, value: &str) {
        let Some(page) = value.strip_prefix("combat") else {
            return;
        };
        if page == "/editor" {
            self.vulpex.combat_window.open_editor();
        }
        if page == "/editor-layers" {
            self.vulpex.combat_window.show_editor_layers();
        }
        if page == "/editor-map" {
            self.vulpex.combat_window.show_editor_map();
        }
        if page == "/editor-set" {
            self.vulpex.combat_window.show_editor_set();
        }
        self.panels.settings = false;
        self.panels.combat = !page.starts_with("/editor");
        self.vulpex.combat_window.tab = page
            .strip_prefix('/')
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0)
            .min(crate::ui::combat_window::AWARDS_TAB);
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
        // The scoreboard's bind waits for its key first, like the ping's.
        if self.settings.combat.capture_scoreboard && pressed && !repeat && !Input::is_modifier(code) {
            self.settings.combat.capture_scoreboard = false;
            self.settings.maps.tactical.session.capture_key = false;
            if code != winit::keyboard::KeyCode::Escape {
                self.settings.combat.scoreboard_bind = format!("{code:?}");
                self.settings.maps.tactical.mark_unsaved();
            }
            return true;
        }
        if self.settings.maps.tactical.session.capture_key && pressed && !repeat && !Input::is_modifier(code) {
            self.settings.maps.tactical.session.capture_key = false;
            self.settings.combat.capture_scoreboard = false;
            if code != winit::keyboard::KeyCode::Escape {
                self.settings.maps.tactical.key = format!("{code:?}");
                self.settings.maps.tactical.mark_unsaved();
            }
            return true;
        }
        if self.vulpex_scoreboard_input(input, pressed, repeat, typing, mods) {
            return true;
        }
        self.vulpex_ping_input(input, pressed, repeat, typing, mods)
    }

    /// The ping mouse button (middle, back, forward, extra), when it is the
    /// bound one: its capture in the Combat window, then the same tap or hold
    /// as the key. True when it took the button.
    pub(super) fn vulpex_ping_mouse(&mut self, button: MouseButton, pressed: bool) -> bool {
        let Some(input) = Input::mouse(button) else {
            return false;
        };
        if self.settings.combat.capture_scoreboard && pressed {
            let Input::Mouse(name) = &input else {
                return false;
            };
            self.settings.combat.capture_scoreboard = false;
            self.settings.maps.tactical.session.capture_key = false;
            self.settings.combat.scoreboard_bind = format!("{}{name}", crate::combat::tactical::MOUSE_KEY_PREFIX);
            self.settings.maps.tactical.mark_unsaved();
            return true;
        }
        if self.settings.maps.tactical.session.capture_key && pressed {
            let Input::Mouse(name) = &input else {
                return false;
            };
            self.settings.maps.tactical.session.capture_key = false;
            self.settings.combat.capture_scoreboard = false;
            self.settings.maps.tactical.key = format!("{}{name}", crate::combat::tactical::MOUSE_KEY_PREFIX);
            self.settings.maps.tactical.mark_unsaved();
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
    /// members the colours, friendly residents and pings need, the tactical pings
    /// and sets sent and received, and the Combat subscription.
    pub(super) fn vulpex_bridge(&mut self, endpoint: &Option<aurora_net::bridge::Endpoint>) {
        let group = self.world.groups.active;
        // the worn group's list also says who may send marker sets
        if self.settings.maps.tactical.sides.active_group {
            self.world.group_data.ensure_members(group);
        }
        let friendly_groups = {
            let t = &self.settings.maps.tactical;
            if t.available() && t.sides.enabled {
                t.sides.friendly_groups(group)
            } else {
                Default::default()
            }
        };
        for g in &friendly_groups {
            self.world.group_data.ensure_members(*g);
        }
        let group_members = if self.settings.maps.tactical.sides.active_group {
            self.world.group_data.get(&group).filter(|g| g.members_complete)
        } else {
            None
        };
        // Sides tab: the friendly residents, less those hostile by name.
        let friendly_ids = {
            let t = &self.settings.maps.tactical;
            if t.available() {
                t.sides
                    .resolve(&self.world, &t.recipients, crate::combat::sides::nearby(&self.world))
                    .0
            } else {
                Default::default()
            }
        };
        let friendly_ready = !self.settings.maps.tactical.sides.group_loading(&self.world);
        {
            use base64::{Engine, engine::general_purpose::STANDARD};
            let cfg = &mut self.settings.maps.tactical;
            // Expiry must also run when the minimap window is closed.
            cfg.prune();
            if !cfg.pings_enabled {
                cfg.session.stop_pings();
            }
            for (sender, payload) in std::mem::take(&mut self.bridge_runtime.vulpex.tactical) {
                if !cfg.available() || !cfg.receiving() || payload.len() > 640 {
                    continue;
                }
                // a resident hostile by name is not trusted, even inside the worn group
                let selected = !cfg.sides.hostile.contains(&sender)
                    && (cfg.recipients.get(&sender) == Some(&true) || group_members.is_some_and(|g| g.members.contains_key(&sender)));
                // A friendly resident may send pings (not marker sets, which only the selected can).
                let friendly = friendly_ids.contains(&sender);
                if !selected
                    && !friendly
                    && !cfg
                        .session
                        .pings
                        .iter()
                        .any(|p| p.sender == sender || p.own() && p.recipients.contains(&sender))
                {
                    continue;
                }
                let Ok(bytes) = STANDARD.decode(&payload) else {
                    cfg.session.share_error = true;
                    continue;
                };
                if let Ok(message) = serde_json::from_slice::<crate::combat::pings::Message>(&bytes) {
                    use crate::combat::pings::Action;
                    let participant = match &message.action {
                        Action::Place { .. } => false,
                        Action::Acknowledge { id } => cfg
                            .session
                            .pings
                            .iter()
                            .any(|p| p.own() && p.marker.id == *id && p.recipients.contains(&sender)),
                        Action::Cancel { id } | Action::Contact { id } => {
                            cfg.session.pings.iter().any(|p| p.sender == sender && p.marker.id == *id)
                        }
                    };
                    if selected || friendly || participant {
                        cfg.accept_ping(sender, message, Instant::now());
                    }
                } else if !selected {
                    continue;
                } else if let Ok(chunk) = serde_json::from_slice::<crate::combat::transfer::Chunk>(&bytes) {
                    cfg.session.share_error |= cfg.session.inbox.accept(sender, chunk, Instant::now()).is_err();
                } else {
                    cfg.session.share_error = true;
                }
            }
            let outgoing: Vec<_> = if cfg.available()
                && cfg.may_send()
                && endpoint.is_some()
                && (cfg.ping_audience != crate::combat::sides::AUDIENCE || friendly_ready)
            {
                cfg.session.outgoing.drain(..cfg.session.outgoing.len().min(1)).collect()
            } else {
                if !cfg.available() || !cfg.may_send() {
                    cfg.session.stop_sharing();
                }
                Vec::new()
            };
            let mut commands = Vec::new();
            if cfg.available()
                && cfg.may_send()
                && let Some(endpoint) = endpoint.as_ref()
            {
                let mut payloads = Vec::new();
                for (marker, kind) in outgoing {
                    if !cfg.session.pings.iter().any(|p| p.marker.id == marker.id) {
                        continue;
                    }
                    let id = marker.id;
                    let encoded = serde_json::to_vec(&crate::combat::pings::Message::new(crate::combat::pings::Action::Place {
                        id,
                        position: marker.position,
                        kind,
                    }));
                    let Ok(bytes) = encoded else {
                        cfg.session.share_error = true;
                        continue;
                    };
                    if !marker.valid() || bytes.len() > 480 {
                        cfg.session.share_error = true;
                        continue;
                    }
                    payloads.push((bytes, true, Some(id), None));
                }
                // A response/cancel keeps its original recipients even when the
                // player subsequently changes the placement audience.
                if let Some(control) = cfg.session.ping_controls.pop_front()
                    && let Ok(bytes) = serde_json::to_vec(&control.message)
                {
                    payloads.push((bytes, true, None, Some(control.targets)));
                }
                if (!cfg.sides.active_group || group_members.is_some())
                    && cfg
                        .session
                        .last_set_send
                        .is_none_or(|at| at.elapsed() >= Duration::from_millis(100))
                    && let Some(chunk) = cfg.session.set_outgoing.pop_front()
                {
                    cfg.session.last_set_send = Some(Instant::now());
                    payloads.push((chunk.into_bytes(), false, None, None));
                }
                for (bytes, ping, ping_id, explicit_targets) in payloads {
                    if bytes.len() <= 480 {
                        let payload = STANDARD.encode(bytes);
                        let recipients: std::collections::BTreeSet<Uuid> = cfg
                            .recipients
                            .iter()
                            .filter(|(_, on)| **on && !ping)
                            .map(|(id, _)| *id)
                            .chain(group_members.filter(|_| !ping).into_iter().flat_map(|g| g.members.keys().copied()))
                            .chain(
                                friendly_ids
                                    .iter()
                                    .copied()
                                    .filter(|_| ping && cfg.ping_audience == crate::combat::sides::AUDIENCE),
                            )
                            .filter(|id| *id != self.world.agent_id && !id.is_nil() && !cfg.sides.hostile.contains(id))
                            .collect();
                        let recipients: Vec<_> = explicit_targets.unwrap_or_else(|| recipients.into_iter().collect());
                        let invalid_recipients = recipients.is_empty() || recipients.len() > 512;
                        if let Some(id) = ping_id
                            && let Some(own) = cfg.session.pings.iter_mut().find(|p| p.own() && p.marker.id == id)
                        {
                            own.recipients = if invalid_recipients {
                                Default::default()
                            } else {
                                recipients.iter().copied().collect()
                            };
                            own.sharing = if invalid_recipients {
                                crate::combat::pings::ShareState::Failed
                            } else {
                                crate::combat::pings::ShareState::Attempted
                            };
                        }
                        if invalid_recipients {
                            cfg.session.share_error = true;
                            if !ping {
                                cfg.session.set_outgoing.clear();
                            }
                            continue;
                        }
                        let batch_size = ((700 - payload.len()) / 37).clamp(1, 16);
                        for targets in recipients.chunks(batch_size) {
                            commands.push(NetCommand::BridgeQuery {
                                request: Uuid::new_v4(),
                                endpoint: endpoint.clone(),
                                query: aurora_net::bridge::query::Query::Tactical {
                                    targets: targets.to_vec(),
                                    payload: payload.clone(),
                                },
                            });
                        }
                    }
                }
            }
            if std::mem::take(&mut cfg.session.sound_pending)
                && cfg.ping_sound
                && let crate::ui::combat_cards::AssetId::Id(id) = crate::ui::combat_cards::asset_id(&cfg.sound_asset)
            {
                self.scene.sounds.play_ui_gain(self.audio_engine.as_ref(), id, cfg.sound_volume);
            }
            for command in commands {
                self.send(command);
            }
        }
        for ping in &self.settings.maps.tactical.session.pings {
            if !ping.own() {
                self.world.social.want_name(ping.sender);
            }
            for responder in &ping.responders {
                self.world.social.want_name(*responder);
            }
        }
        if let Some(endpoint) = endpoint.as_ref() {
            let enabled = self.settings.combat.active();
            let now = Instant::now();
            if enabled && self.vulpex.combat_subscription.is_some_and(|(_, was, _)| !was) && self.chat_ui.combat.received > 0 {
                self.chat_ui.combat.awards.invalidate();
            }
            if self.vulpex.combat_subscription.is_none_or(|(epoch, previous, at)| {
                epoch != endpoint.token || previous != enabled || now.duration_since(at).as_secs() >= 10
            }) {
                self.vulpex.combat_subscription = Some((endpoint.token, enabled, now));
                self.send(NetCommand::BridgeQuery {
                    request: Uuid::new_v4(),
                    endpoint: endpoint.clone(),
                    query: aurora_net::bridge::query::Query::Combat(enabled),
                });
            }
        } else {
            self.vulpex.combat_subscription = None;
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
