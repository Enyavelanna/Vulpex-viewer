<div align="center">
  <img src="assets/branding/vulpex-fox.svg" width="112" height="112" alt="Vulpex fox mark">

  # Vulpex Viewer

  **Combat feedback. Team callouts. Maps worth keeping.**

  A Second Life viewer for the **Second Life Military Community (SLMC)**, built on [Aurora Viewer](https://github.com/Aurora-Viewer/Aurora-Viewer).

  **Pre-release · Offline demos available**

  [Get started](#get-started) · [Try the offline demo](#try-the-viewer-offline) · [Project status](#project-status)
</div>

Vulpex is a Second Life viewer for the **Second Life Military Community (SLMC)**. Call a regroup point without leaving mouselook, see who answered, and keep the positions your team will need next time it visits the region. Combat mode is optional and starts off.

Vulpex began as a planned pull request for [Aurora Viewer](https://github.com/Aurora-Viewer/Aurora-Viewer). As the kill feed, callouts, and region editor grew into tools that needed to work together, the project became a dedicated fork. Aurora supplies the Rust viewer underneath, including inventory, conversations, building, and photography.

## Project status

**Pre-release.** The viewer is playable, but this is still a rough build. Some features work well on their own and can behave inconsistently when used together. So far, we have not seen anything game-breaking. On December 4, 2026, the project recorded live-grid checks of death attribution and event delivery through the worn helper, pings and replies between two residents, group membership, and marker transfers. The newer circular radar has separate offline demo validation. [Combat test notes](docs/TESTING.md#combat-20)

## Get started

1. Open **Me → Advanced → Combat**, or use the **Combat** toolbar button. The separate **Combat mode** button switches the features on and off.
2. In **Feedback**, use feed test mode to place sample entries where you can see them. Exit test mode when the layout feels right.
3. Turn on **Combat mini-map tools** and **Pings**. With the audience set to **Only me**, aim at a spot and tap **B**. Hold the same key to choose a callout.
4. In **Sides**, set who is friendly and who is hostile: automatically from the group titles worn around you, or by name. Check sending and receiving under **Sharing** before exchanging pings or marker sets. In-world sharing uses compatible viewers and the worn helper in the same region.

![Tour of the Combat window with identifying details hidden](docs/recordings/combat-window.gif)

## Find an active SLMC region

Open **SLMC activity** to see where residents are gathering. The window shows total players and active regions. Each region card names the army, shows its population, and compares its traffic with the busiest region. Tags identify continent or neutral regions and flag safe or restricted landing points. Select a card and confirm to teleport. Expand **Quiet regions** to browse the quieter destinations.

The viewer refreshes every two minutes while the window is open. Check the age and status before traveling. If a refresh fails, the last list stays visible as **Stale**.

![SLMC activity showing player counts for active regions and the expanded Quiet regions list](docs/screenshots/vulpex-slmc-activity.png)

## Read the region on the tactical radar

The tactical mini-map is a circular overlay centered on your avatar, with your look direction at the top. Range rings, a compass rim, and a lettered grid help you describe positions. Building outlines show structures near your altitude. Contact tags identify avatars, while danger zones show where deaths occurred. The current cell and range sit at the bottom of the disc.

A ping beyond the visible area becomes a pin on the rim. The same applies to a tracked location, so you can turn toward it even when it is outside the current view. Ping names make room for your direction arrow and other contact labels. The space outside the circle stays interactive with the world underneath.

**Read a multi-level build.** The radar groups outlines by level and draws the floor beneath your feet. A broad roof on columns appears as a deck, keeping the walls and passages below readable. From the combat menu, shift the radar view up or down by as much as 30 metres, or lower floor opacity to see rooms below. The cell indicator shows the height shift. You can toggle the grid, contact names, range rings, and other-level indicators individually. A hollow diamond identifies a place ping on the rim, where distance labels make room for each other.

![Tactical radar showing building outlines and passages around the avatar in grid cell A7](docs/screenshots/vulpex-radar.png)

## Call positions and set your sides

**Tap B** to mark a position. If automatic Contact is enabled, aiming at a visible resident places a Contact. **Hold B** for the wheel and choose Ping, Contact, Objective, or Help / Regroup. A teammate can tap your call to reply **On my way**. Tap your own call to cancel it. The default hold is 250 ms and a ping lasts eight seconds. The key, timings, sounds, and off-screen guides are configurable.

![Opening the ping wheel, highlighting callouts, and placing a ping](docs/recordings/ping-wheel.gif)

The group titles worn by the residents around you set your sides, and the members of the group you wear are friendly too. Set a resident by name to Friendly or Hostile to override their group, for a third party who joins either side. The radar draws friendly, hostile and unmarked residents in their own colors. Pings go to the friendly residents your stance selects. Saved marker sets go to explicitly selected residents and your friendly worn group. The Sharing page shows outgoing progress and incoming sets you can save as a copy or dismiss.

## Track your health or vehicle armor

Open **Combat → Feedback → Health bar** and drag the preview into place. On damage-enabled land the display can show your Combat 2.0 health. When you sit in a supported LBA or LLCS2 vehicle, it reads the vehicle’s reported armor, including armor reported by a separate object associated with the vehicle. If the vehicle hides its text while you drive, the previous reading dims and shows **last seen**.

Choose a continuous bar, segments, a ring, or numbers. A damage trail shows how much a hit took. Set your own low-health threshold, then choose a pulse or a sound when you cross it. Colors, labels, hit sounds, flash, and shake are configurable. You can hide the display at full health or show it only in mouselook.

| Continuous bar | Segments |
| --- | --- |
| ![Continuous bar at 100 percent](docs/screenshots/vulpex-health-bar.png) | ![Segments at 100 percent](docs/screenshots/vulpex-health-segments.png) |
| **Ring** | **Numbers** |
| ![Ring at 100 percent](docs/screenshots/vulpex-health-ring.png) | ![Numbers at 100 percent](docs/screenshots/vulpex-health-numbers.png) |

## Follow combat and review the session

The personal kill marker and sound respond to a simulator-confirmed death credited to you. The **kill feed** can cover the region, just your events, or you and the friendly residents. It identifies friendly fire and environmental or self-inflicted deaths. Choose compact rows or cards, set how long they stay on screen, and filter out non-avatar events if you want a quieter feed.

![Move the kill feed in test mode](docs/recordings/kill-feed-position.gif)

**Award Studio** covers rapid combos from Double through Pentakill, streaks at 10, 20, 30, and 50 kills in one life, and rivalry events such as Revenge, Domination, and Shutdown. When one kill earns several awards, one banner and sound take priority. Smaller badges can show the rest. You can rename medals, preview custom Second Life sounds and textures, adjust family volume, or switch to a fade-only banner.

![Double kill, Triple kill, 30-kill streak, Domination, and Revenge medals](docs/recordings/combat-award-medals.gif)

In **Combat → Feedback**, enable **Keep a combat log** to save timestamped events and awards locally in JSON Lines format. These records lay the groundwork for a planned Career feature. The viewer flags gaps in received events because a missing death can affect a streak. Zoomed aim sensitivity is also adjustable independently in **Feedback**.

## Keep a map for the next visit

A ping lasts seconds. A named **marker set** belongs to a region and can be reopened, duplicated, or shared. In **Marker sets**, open the region editor to draw routes, outline zones, place lettered pins, add text, or measure a distance. Organize annotations into layers, lock finished work, snap to the grid, and undo edits. Quick adjustments can also be made directly on the mini-map.

![Killwater region editor with yellow zones, arrows, a freehand path, and the map and marker set export controls](docs/screenshots/combat-region-editor.png)

| To share the map | Use |
| --- | --- |
| Update teammates in the region | Send selected markers or the whole active set through **Sharing**. |
| Hand off an editable layout | Export JSON with markers and layers. Include the map appearance if others should see the same terrain, parcel lines, and grid. |
| Post a briefing image | Export a PNG with a pin legend, or export transparent annotations to place over another image. |

![Draw and reshape zones in the region editor](docs/recordings/region-editor.gif)

## The Vulpex interface

The login screen pairs the Vulpex wordmark with the fox in its own colors. A translucent copper glow and soft shafts of light sit over the background. Each saved account can have its own picture while keeping its portrait in the account selector. The background drifts and embers rise during login. **Reduce motion** keeps the scene still.

Copper and apricot carry through the splash screen, chat and name-tag defaults, mini-map, and rez effect. The **Vulpex** northern-lights preset uses copper below apricot with an ember fringe. Vulpex team members have a fox mark and a **Vulpex Team** tag. Aurora contributors retain their own team mark.

![Vulpex login screen with demo account labels](docs/screenshots/vulpex-login.png)

## Try the viewer offline

Clone the public fork and enter its directory. On Windows, **aurora-tools.cmd** helps set up the development environment. The Cargo package and demo variables retain Aurora’s names. [Linux notes](docs/LINUX.md) · [macOS notes](docs/MACOS.md)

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

Replace **radar** with **1** for the general combat demo, **feed-cards** for sample feed entries, **ping-wheel** for callouts, or **callouts** for a populated region map. For the last scenario, set **AURORA_DEMO_OPTIONS** to **combat/editor** to open the editor directly. Use a fresh shell for an ordinary launch.

### Windows tester packages

From a clean checkout with the Windows build prerequisites installed, run the repository’s packaging script. The default output directory is **.scratch/dist**.

~~~powershell
./scripts/vulpex-package.ps1
~~~

The portable x64 ZIP includes **Vulpex.cmd**, **vulpex.exe**, the assets, licenses, app-local Visual C++ runtime, and the exact committed source. A SHA-256 checksum is written beside the ZIP. [Packaging script](scripts/vulpex-package.ps1)

The packaging check recognizes the Vulpex name in the executable’s version output.

## Changes inherited from Aurora

Recent Aurora updates improve inventory folder retries after changing regions and restore inventory actions in Places. Script and notecard editors received fixes for pasting, error-line navigation, and recompiling. Setting camera smoothing to zero now stops the glide after a zoom drag. Crash reports include the CPU and system memory to help diagnose problems.

## Credits and license

Vulpex is an independent community fork built on the work of the Aurora Viewer contributors. Vulpex is unaffiliated with Linden Lab. The viewer is licensed under GPL-3.0-or-later. [License](LICENSE) · [Third-party notices](NOTICE.md) · [Trademarks](TRADEMARKS.md)

## A huge thank-you to the Aurora Viewer developers and contributors

Vulpex started with an idea for a pull request because Aurora was already a viewer worth building on. To everyone who wrote the code, tracked down a bug, tested a build, translated the interface, or helped another resident get started, thank you. Your work gave us a place to build something for the Second Life Military Community. We’re proud to build on what you made.

[Meet the Aurora Viewer contributors](https://github.com/Aurora-Viewer/Aurora-Viewer/graphs/contributors)
