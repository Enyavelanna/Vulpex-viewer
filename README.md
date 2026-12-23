<div align="center">
  <img src="assets/branding/vulpex-fox.svg" width="112" height="112" alt="Vulpex fox mark">

  # Vulpex Viewer

  **Turn Second Life into an FPS.**

  A Second Life viewer for the **Second Life Military Community (SLMC)**, built on [Aurora Viewer](https://github.com/Aurora-Viewer/Aurora-Viewer).

  **Pre-release · Alpha builds available**

  [Website](https://vulpex.krssystems.xyz) · [Download the alpha](https://vulpex.krssystems.xyz/#/downloads) · [Get started](#get-started) · [Try the offline demo](#try-the-viewer-offline) · [Project status](#project-status) · [Report a bug](#report-a-bug)
</div>

Vulpex is a viewer for SL combat. It puts the kill feed, scoreboard, pings, medals and health bar where you can use them: without leaving mouselook. Every tool can be switched on or off, and a guide walks you through them on your first login.

Vulpex started as a pull request to [Aurora Viewer](https://github.com/Aurora-Viewer/Aurora-Viewer). Then the kill feed, pings and medals grew into a viewer of their own. Aurora still does the rest: inventory, chat, building and photos.

## Project status

Vulpex is an alpha. It runs, but it’s rough around the edges, and some features don’t always play nicely together. Nothing game-breaking has turned up so far. The current **v0.1.7-alpha** release has portable Windows and Linux builds on the [Vulpex website](https://vulpex.krssystems.xyz/#/downloads). Grid checks on December 4 covered death attribution and event delivery through the worn helper, pings and replies between two residents, group membership, and marker transfers. The circular radar has had separate offline demo checks. [Combat test notes](docs/TESTING.md#combat-20)

### Newer than v0.1.7-alpha

This source is ahead of the download. These changes are in the code here and will reach players with the next release:

- **Combat guide:** nine short, optional steps that open on your first login.
- **Combat history:** your past sessions, read from the combat logs saved on your PC.
- **Ready-made award set:** sounds and pictures for all 11 awards, in one click.
- **Sharing stays in your region:** pings and marker sets only go to residents in the region you are in.
- Larger help text in the Combat window, and links to the website, the privacy policy and the bug report form.

## Get started

The **Combat guide** opens on your first login and covers the steps below. It changes nothing until you click. Open it again from **Combat → Overview**. In v0.1.7-alpha, which has no guide, use the Combat window directly.

1. Open **Me → Advanced → Combat**, or use the **Combat** toolbar button. **Combat mode** is on from the start; its own button switches every combat tool off and on.
2. In **HUD**, turn on the kill feed and its test mode, then drag the sample entries where you want them. Turn test mode off when you’re done.
3. In **Pings & Markers**, turn on **Pings**. Aim at a spot and tap **B**. Hold the same key to choose a callout. Nobody else sees your pings until you turn sharing on.
4. In **Sides**, set who is friendly and who is hostile: automatically from the group titles worn around you, or by name.
5. To share pings, set **Sharing** to **Send and receive**. Your friends do the same, and you mark each other friendly. Pings travel through the bridge, a small badge Vulpex makes and wears for you, and only reach your region.
6. Hold **Tab** to see the session scoreboard fill as the fight develops. Click a side’s name to rename it, and save the table as a picture or a spreadsheet from its own buttons.

![The Combat guide open on its Welcome step, with the list of steps on the left](docs/screenshots/vulpex-combat-guide.png)

## Find an active SLMC region

Open **SLMC activity** to find a fight. Cards show the army, population, traffic against the busiest region and whether landing is safe or restricted. Pick one and confirm to teleport. The list refreshes every two minutes. If refresh fails, the last result stays up as **Stale**; check its age before you go. Open **Quiet regions** for less busy spots.

![SLMC activity showing player counts for active regions and the expanded Quiet regions list](docs/screenshots/vulpex-slmc-activity.png)

## Read the region on the tactical radar

The mini-map gives you the area around your avatar, with your look direction at the top. Rings, a compass and a lettered grid make callouts easier. It marks buildings near your height, residents by side and recent deaths as danger zones. The space outside the circle still works for the world underneath.

Out-of-range pings and tracked locations pin to the rim; a hollow diamond marks a place ping. Labels leave room for the direction arrow. Shift the view up or down by up to 30 metres, lower floor opacity to see below, and toggle the grid, contact names, range rings and level markers. The cell indicator shows your height shift. A wide roof on columns reads as a deck, leaving rooms and passages below visible.

![Tactical radar showing building outlines and passages around the avatar in grid cell A7](docs/screenshots/vulpex-radar.png)

## Call positions and set your sides

Tap **B** to mark the spot you’re aiming at. With automatic Contact on, aim at a resident and it becomes a Contact. Hold **B** for the wheel: Ping, Contact, Objective or Help / Regroup. Tap a teammate’s ping to reply **On my way**. Tap your own to cancel it. The default hold is 250 ms; pings last eight seconds. Rebind the key, timings, sounds and off-screen guides in settings.

![Opening the ping wheel, highlighting callouts, and placing a ping](docs/recordings/ping-wheel.gif)

The group titles worn by the residents around you set your sides, and the members of the group you wear are friendly too. Set a resident by name to Friendly or Hostile to override their group, for a third party who joins either side. The radar draws friendly, hostile and unmarked residents in their own colors. Pings go to the friendly residents your stance selects. Saved marker sets go to explicitly selected residents and your friendly worn group. The Sharing page shows outgoing progress and incoming sets you can save as a copy or dismiss.

## Track your health or vehicle armor

Open **Combat → HUD → Health bar**, turn on the preview and drag it where you want it. On damage-enabled land, it reads your Combat 2.0 health. Sit in a supported LBA or LLCS2 vehicle and it switches to armor, even when a separate object reports it. If the vehicle hides its text while you drive, the last reading dims and says **last seen**.

Pick a bar, segments, ring or numbers. Add a damage trail; tune colors, labels, hit sounds, flash and shake. Set a low-health threshold, pulse or sound. Hide the display at full health, or show it only in mouselook.

| Continuous bar | Segments |
| --- | --- |
| ![Continuous bar at 100 percent](docs/screenshots/vulpex-health-bar.png) | ![Segments at 100 percent](docs/screenshots/vulpex-health-segments.png) |
| **Ring** | **Numbers** |
| ![Ring at 100 percent](docs/screenshots/vulpex-health-ring.png) | ![Numbers at 100 percent](docs/screenshots/vulpex-health-numbers.png) |

## Follow combat and review the session

The kill marker and sound react to a death the simulator credits to you. The **kill feed** shows the region, your side or just your events. It calls out friendly fire, environmental deaths and self-inflicted ones. Choose compact lines or cards, set how long they stay up and filter out non-avatar events.

![Move the kill feed in test mode](docs/recordings/kill-feed-position.gif)

**Award Studio** covers Double through Pentakill and one-life streaks at 10, 20, 30 and 50 kills. Revenge, Domination and Shutdown are in too. If one kill earns several awards, the highest-priority one gets the banner and sound; smaller badges can show the rest. Rename medals, preview your own sounds and textures, adjust family volume or use a fade-only banner.

![Double kill, Triple kill, 30-kill streak, Domination, and Revenge medals](docs/recordings/combat-award-medals.gif)

Turn on **Keep a combat log** in **Combat → HUD** to save timestamped events and awards as local JSON Lines. **Combat → History** reads them back: kills, deaths, medals and weapons for each session. The files stay on your PC. The log flags gaps in received events, because a missing death can break a streak. Zoomed aim sensitivity has its own setting in **Overview**.

## Read the session on the scoreboard

Hold **Tab** to see kills, deaths and K/D for everyone who fought since you arrived, split by side. The table stays up only while you hold it. Your row is highlighted; each team gets a total. A teamkill takes one kill from its author, and the score can go negative. Rebind Tab or a mouse button in **Combat → Overview**. The scoreboard stays on your PC. Nobody else sees your numbers.

Click a team name to change it for your screen; the name is kept in exports. The **Reset scores** button asks before clearing the table. Save a PNG or CSV from the buttons on the board. In mouselook, hold **Alt** to reach them with the mouse. The board resets when you change region, so save what you want to keep.

![Session scoreboard with the two team tables over made-up demo kills](docs/screenshots/vulpex-scoreboard.png)

## Keep a map for the next visit

A named **marker set** belongs to a region. Reopen or duplicate it next time. Draw routes, zones, lettered pins and notes, or measure a distance. Sort markers into layers, lock finished work, snap to the grid and undo mistakes. Quick edits work on the mini-map too.

![Killwater region editor with yellow zones, arrows, a freehand path, and the map and marker set export controls](docs/screenshots/combat-region-editor.png)

Send selected markers or the whole set to your side with **Sharing**. Export JSON to hand off markers and layers. Save a PNG with a pin legend, or transparent annotations for another image. Include the map appearance if the next person needs the same terrain, parcel lines and grid.

![Draw and reshape zones in the region editor](docs/recordings/region-editor.gif)

## The Vulpex interface

The login screen pairs the fox and wordmark with a copper glow, light shafts and rising embers. The background drifts; turn on **Reduce motion** to keep it still. Give each saved account its own picture; its portrait stays in the account picker. Copper and apricot carry into the HUD, chat, name tags and rez effect. The **Vulpex** northern-lights preset keeps copper below apricot. Vulpex team members get the fox mark and **Vulpex Team** tag; Aurora contributors keep theirs.

![Vulpex login screen with demo account labels](docs/screenshots/vulpex-login.png)

## Try the viewer offline

Want to try Vulpex without building it? Get the current alpha from the [website](https://vulpex.krssystems.xyz/#/downloads).

Clone the public fork. On Windows, **aurora-tools.cmd** helps set up the development environment. The Cargo package and demo variables keep Aurora’s names. [Linux](docs/LINUX.md) · [macOS](docs/MACOS.md)

~~~powershell
git clone https://github.com/Enyavelanna/Vulpex-viewer.git
cd Vulpex-viewer
~~~

After setup, launch a simulated session from PowerShell. This example opens the tactical radar without a grid login.

~~~powershell
$env:AURORA_DEMO = "1"
$env:AURORA_DEMO_COMBAT = "radar"
cargo run -p aurora-viewer
~~~

Replace **radar** with **1** for the general combat demo, **feed-cards** for sample feed entries, **ping-wheel** for callouts, **scoreboard** for the session scoreboard with two made-up teams, **guide** for the Combat window as a new player finds it, or **callouts** for a populated region map. For the last scenario, set **AURORA_DEMO_OPTIONS** to **combat/editor** to open the editor directly. Use a fresh shell for an ordinary launch.

### Windows tester packages

From a clean checkout with the Windows build prerequisites installed, run the repository’s packaging script. The default output directory is **.scratch/dist**.

~~~powershell
./scripts/vulpex-package.ps1
~~~

The portable x64 ZIP includes **Vulpex.cmd**, **vulpex.exe**, the assets, licenses, app-local Visual C++ runtime, and the exact committed source. A SHA-256 checksum is written beside the ZIP. [Packaging script](scripts/vulpex-package.ps1)

The packaging check recognizes the Vulpex name in the executable’s version output.

## Report a bug

Use the [Vulpex bug form](https://github.com/Enyavelanna/Vulpex-viewer/issues/new?template=vulpex_bug.yml). Issues are public, so remove names, chat and passwords first. Bugs you also see in Aurora Viewer itself belong with [Aurora](https://github.com/Aurora-Viewer/Aurora-Viewer/issues).

What Vulpex stores and sends is in the [privacy policy](https://vulpex.krssystems.xyz/#/privacy).

## Changes inherited from Aurora

Recent Aurora updates let you set download concurrency, import Firestorm chat transcripts and lists on OpenSim, and add a confirmation before deleting inventory in an object. Conversations keep following the newest line after a teleport; Escape recentres the camera or cancels follow, not both. A calling card shows its resident’s name. Waves reflect what their own slope looks at. A separate voice device keeps playing while the main output reopens. Name tags follow heads during frame generation. The renderer skips pipeline builds for settings that are already out of date.

## Credits and license

Vulpex is an independent community fork built on the work of the Aurora Viewer contributors. Vulpex is unaffiliated with Linden Lab. The viewer is licensed under GPL-3.0-or-later. [License](LICENSE) · [Third-party notices](NOTICE.md) · [Trademarks](TRADEMARKS.md)

## A huge thank-you to the Aurora Viewer developers and contributors

Vulpex started with an idea for a pull request because Aurora was already a viewer worth building on. To everyone who wrote the code, tracked down a bug, tested a build, translated the interface, or helped another resident get started, thank you. Your work gave us a place to build something for the Second Life Military Community. We’re proud to build on what you made.

[Meet the Aurora Viewer contributors](https://github.com/Aurora-Viewer/Aurora-Viewer/graphs/contributors)
