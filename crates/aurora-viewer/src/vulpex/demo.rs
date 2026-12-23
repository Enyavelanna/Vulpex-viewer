//! The offline demo's Combat scenarios (`AURORA_DEMO_COMBAT` and the
//! variables beside it: docs/TESTING.md, "Combat 2.0"), apart from the hooks
//! every session runs. A demo never saves its settings.
use super::*;

/// What the scenarios remember between frames.
#[derive(Default)]
pub(super) struct State {
    /// The last synthetic kill (the `kill-confirm` scenario paces it in real
    /// time, whatever the frame rate is).
    kill_last: Option<Instant>,
    /// The `scoreboard` scenario's last synthetic deaths (None until its
    /// burst happened).
    scoreboard_last: Option<Instant>,
    /// The made-up teams are in the table.
    scoreboard_teams: bool,
    /// The scenario's files saved so far.
    scoreboard_saves: u8,
}

impl App {
    /// The `AURORA_DEMO_COMBAT` scenarios (docs/TESTING.md, "Combat 2.0").
    pub(super) fn vulpex_demo(&mut self) {
        let Ok(scenario) = std::env::var("AURORA_DEMO_COMBAT") else {
            return;
        };
        match scenario.as_str() {
            "vehicle" => self.vulpex_demo_vehicle(),
            "health" => self.vulpex_demo_health(),
            "rez-queue" => self.vulpex_demo_rez_queue(),
            "kill-confirm" => self.vulpex_demo_kill_confirm(),
            "scoreboard" => self.vulpex_demo_scoreboard(),
            // Combat mode off, for the greyed pages and their banner; the demo
            // never saves settings, so the user's own stay as they are.
            "off" => self.settings.combat.enabled = false,
            scenario => self.vulpex_demo_workspace(scenario),
        }
    }

    /// Two made-up combat logs in the demo's own folder, for the History page
    /// (`AURORA_DEMO_COMBAT=history AURORA_DEMO_OPTIONS=combat/7`).
    fn vulpex_demo_history(&self) {
        use crate::combat::{Event, Kind, RecordedEvent, awards::Award};
        let Some(folder) = self.world.chat_log.dir().map(|dir| dir.join("combat")) else {
            return;
        };
        let me = self.world.agent_id;
        let others: Vec<Uuid> = ui::minimap::avatars(&self.world).0.into_iter().map(|(id, ..)| id).take(4).collect();
        let weapons = ["Demo rifle", "Demo pistol", "A demo launcher with quite a long name to cut"];
        for (name, day, deaths) in [
            ("20261220T190000-demo", "2026-12-20", 9_usize),
            ("20261221T200000-demo", "2026-12-21", 23),
        ] {
            let mut text = String::new();
            for n in 0..deaths {
                let Some(other) = others.get(n % others.len().max(1)).copied() else {
                    return;
                };
                let mine = n % 3 != 2;
                let row = RecordedEvent {
                    at: Instant::now(),
                    timestamp: format!("{day} 20:{:02}:00", n * 2),
                    event: Event {
                        actor: if mine { me } else { other },
                        target: if mine { other } else { me },
                        kind: Kind::Death,
                        damage: None,
                        damage_type: None,
                        weapon: Some(weapons[n % weapons.len()].to_owned()),
                        source: None,
                        rezzer: None,
                        target_is_avatar: Some(true),
                    },
                    awards: if n % 6 == 1 { vec![Award::Double] } else { Vec::new() },
                };
                text.push_str(&serde_json::to_string(&row).unwrap_or_default());
                text.push('\n');
            }
            if let Err(e) = std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(folder.join(format!("{name}.jsonl")), text)) {
                log::warn!("demo history: {e}");
            }
        }
    }

    /// The scenarios that share the plaza's markers, pings and deaths: `1`,
    /// `workspace`, `guide`, `callouts`, `sides`, `feed`, `radar`, `navigation`,
    /// `pings`...
    fn vulpex_demo_workspace(&mut self, scenario: &str) {
        let ping_demo = matches!(scenario, "pings" | "ping-wheel");
        let navigation_demo = ping_demo || scenario == "navigation";
        if self.frame_count == 600 {
            self.world.chat_log.set_grid("demo".into());
            self.world.chat_log.login_named(self.world.agent_id, None);
            if scenario == "history" {
                self.vulpex_demo_history();
            }
            self.panels.chat = !navigation_demo && scenario != "guide";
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
                || matches!(
                    scenario,
                    "workspace" | "guide" | "history" | "callouts" | "allies" | "sides" | "feed" | "feed-cards"
                );
            if scenario == "guide" {
                // what a new player finds (`AURORA_DEMO_OPTIONS=combat/guide-<step>`)
                self.settings.combat = Default::default();
                self.settings.maps.tactical = Default::default();
            }
            self.settings.combat.journal = true;
            self.settings.combat.killmarker = !workspace_demo;
            self.settings.combat.kill_confirm = !workspace_demo;
            self.settings.combat.medals = !workspace_demo;
            self.settings.combat.feed = !workspace_demo;
            self.settings.combat.feed_position = crate::combat::Settings::default().feed_position;
            self.settings.maps.tactical.enabled = true;
            if matches!(scenario, "allies" | "sides") {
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
            if matches!(scenario, "feed" | "feed-cards") {
                // The kill feed in its test mode, with its made-up kills.
                self.settings.combat.enabled = true;
                self.settings.combat.feed = true;
                self.settings.combat.feed_test = true;
                self.settings.combat.feed_position = [0.55, 0.22];
                self.settings.combat.feed_style = if scenario == "feed" {
                    crate::combat::feed::STYLE_COMPACT
                } else {
                    crate::combat::feed::STYLE_CARDS
                };
            }
            if scenario == "radar" {
                // The tactical radar zoomed in (about 7 m to the edge of its
                // disc): the demo avatars past it become pins on the bezel. A
                // demo never saves its settings.
                self.settings.maps.mini_scale = 3000.0;
            }
            if scenario == "callouts" {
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
            if scenario == "ping-wheel" {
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
        self.demo_bare_view();
        self.settings.combat.rez_backlog = true;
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
            self.demo_bare_view();
            self.settings.combat.kill_confirm = true;
            log::info!("demo kill-confirm: on");
        }
        // A kill every second and a half in real time, so the pace is the
        // same at every frame rate.
        if self
            .vulpex
            .demo
            .kill_last
            .is_none_or(|last| last.elapsed() >= Duration::from_millis(1500))
            && let Some(target) = self.demo_others().first().copied()
        {
            self.vulpex.demo.kill_last = Some(Instant::now());
            self.demo_record([Self::demo_death(self.world.agent_id, target, None)]);
            log::info!("demo kill-confirm: own kill of {target}");
        }
    }

    /// The `scoreboard` scenario: the nearest avatars take their sides, a
    /// burst of deaths feeds the table (a streak, a suicide, an environment
    /// death, a creature's kill of a player), then it keeps moving every two
    /// seconds, shown whatever the bind is so the captures see it.
    fn vulpex_demo_scoreboard(&mut self) {
        if self.frame_count == 600 {
            self.demo_bare_view();
            self.settings.combat.scoreboard = true;
            self.settings.combat.kill_confirm = false;
            // the Combat window stays for its scoreboard card when asked for
            self.panels.combat = std::env::var("AURORA_DEMO_OPTIONS").is_ok_and(|page| page.starts_with("combat"));
            // Whoever is there alternates hostile and friendly, so the
            // smallest plaza (one avatar) is still a fight: you against
            // them. Anyone from the sixth on stays unmarked.
            let near = self.demo_others();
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
        if self.vulpex.demo.scoreboard_last.is_none() {
            let others = self.demo_others();
            // The plaza's cast is small: evens are hostile, odds friendly
            // (the setup above), so one avatar already gives a fight.
            let (Some(h1), f1) = (others.first().copied(), others.get(1).copied()) else {
                return;
            };
            let h2 = others.get(2).copied();
            let f2 = others.get(3).copied();
            let f3 = others.get(4).copied();
            let unmarked: Vec<Uuid> = others.into_iter().skip(5).collect();
            self.vulpex.demo.scoreboard_last = Some(Instant::now());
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
            events.push(Self::demo_death(Uuid::from_u128(0xC0FFEE), me, None));
            log::info!("demo scoreboard: burst of {} deaths", events.len());
            self.demo_record(events);
            return;
        }
        // Two made-up teams: a table that stands still, to look at.
        if let Ok(mode) = std::env::var("AURORA_DEMO_SCOREBOARD") {
            if !std::mem::replace(&mut self.vulpex.demo.scoreboard_teams, true) {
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
            .demo
            .scoreboard_last
            .is_none_or(|last| last.elapsed() >= Duration::from_millis(2000))
            && let (Some(f1), Some(h1), Some(h2)) = {
                let others = self.demo_others();
                (others.first().copied(), others.get(3).copied(), others.get(4).copied())
            }
        {
            self.vulpex.demo.scoreboard_last = Some(Instant::now());
            let me = self.world.agent_id;
            self.demo_record([Self::demo_death(f1, h1, Some("Rifle")), Self::demo_death(me, h2, Some("SMG"))]);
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

    /// The world view alone, with the crosshair: no window, feed, kill
    /// marker or medal over what the scenario shows.
    fn demo_bare_view(&mut self) {
        let combat = &mut self.settings.combat;
        combat.enabled = true;
        combat.feed = false;
        combat.killmarker = false;
        combat.medals = false;
        self.settings.crosshair.show = true;
        self.panels.chat = false;
        self.panels.minimap = false;
        self.panels.people = false;
        self.panels.combat = false;
    }

    /// The plaza's avatars but ours.
    fn demo_others(&self) -> Vec<Uuid> {
        crate::combat::sides::nearby(&self.world)
            .into_iter()
            .map(|(id, _)| id)
            .filter(|id| *id != self.world.agent_id)
            .collect()
    }

    /// Records made-up deaths as the bridge's would be, and asks for the
    /// names of those in them.
    fn demo_record(&mut self, events: impl IntoIterator<Item = crate::combat::Event>) {
        let now = Instant::now();
        for event in events {
            self.chat_ui
                .wanted_names
                .extend([event.actor, event.target].into_iter().filter(|id| !id.is_nil()));
            self.chat_ui.combat.record(event, self.world.agent_id, &self.settings.combat, now);
        }
    }

    /// A made-up avatar death.
    fn demo_death(actor: Uuid, target: Uuid, weapon: Option<&str>) -> crate::combat::Event {
        crate::combat::Event {
            actor,
            target,
            kind: crate::combat::Kind::Death,
            damage: Some(100.0),
            damage_type: None,
            weapon: weapon.map(String::from),
            source: None,
            rezzer: None,
            target_is_avatar: Some(true),
        }
    }

    /// `AURORA_DEMO_SCOREBOARD_EXPORT=<folder>`: once the `scoreboard`
    /// scenario has fought, the PNG then the CSV are saved there, without the
    /// dialog; with `AURORA_DEMO_SCOREBOARD_RESET=1` the table then empties,
    /// with `confirm` its confirmation opens.
    pub(super) fn vulpex_demo_scoreboard_export(&mut self, ctx: &egui::Context, p: &Palette) {
        use crate::combat::scoreboard_export::Format;
        let Some(folder) = std::env::var_os("AURORA_DEMO_SCOREBOARD_EXPORT").map(std::path::PathBuf::from) else {
            return;
        };
        if self.frame_count < 1000 || self.vulpex.demo.scoreboard_last.is_none() || self.vulpex.combat_window.scoreboard().busy() {
            return;
        }
        let step = self.vulpex.demo.scoreboard_saves;
        self.vulpex.demo.scoreboard_saves = step.saturating_add(1);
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

    /// `AURORA_DEMO_OPTIONS=combat/…`: a Combat window page or the editor.
    pub(in crate::app) fn vulpex_demo_options(&mut self, value: &str) {
        let Some(page) = value.strip_prefix("combat") else {
            return;
        };
        let window = &mut self.vulpex.combat_window;
        match page {
            "/editor" => window.open_editor(),
            "/editor-layers" => window.show_editor_layers(),
            "/editor-map" => window.show_editor_map(),
            "/editor-set" => window.show_editor_set(),
            _ => {}
        }
        self.panels.settings = false;
        let guide = page.strip_prefix("/guide-").and_then(|s| s.parse::<usize>().ok());
        if let Some(step) = guide {
            window.guide.open_later(step);
        }
        self.panels.combat = !page.starts_with("/editor") && guide.is_none();
        self.vulpex.combat_window.tab = page
            .strip_prefix('/')
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0)
            .min(crate::ui::combat_window::HISTORY_TAB);
    }
}
