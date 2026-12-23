## Vulpex catalogue: messages of the Vulpex fork, appended to en.ftl at build time (crates/aurora-i18n/build.rs).

ping-you = You
ping-resident = Resident
ping-on-my-way = On my way
ping-on-my-way-action = On my way
ping-responding = { $count } responding
ping-cancel = Cancel ping
ping-local = Only you
ping-queued = Waiting to share
ping-attempted = Shared · responses confirm who joined
ping-failed = Could not share · ping kept for you only
ping-no-surface = No surface in aim
ping-wait = Cooldown
ping-ready = Ready
ping-release = Release
ping-choose = Choose
ping-wheel-help = Release to place · center, Esc or right-click to cancel
ping-gesture-help =
    Tap: place a ping, a Contact when you aim at a resident.
    Double-tap: turn your last ping into a Contact.
    Hold: open the ping wheel.
    Tap on a friendly ping: respond. Tap on your own: cancel it.
ping-active = Active pings and responses
ping-auto-contact = Choose Contact when aiming at a resident
ping-double-tap = Double-tap turns a ping into Contact
ping-aim-fade = Fade pings near the crosshair in mouselook
ping-none = No active pings
combat-preferences-title = Combat 2.0
combat-preferences-about = Everything for Combat is set here: feedback, awards and tactical tools. The combat log can also be read in Conversations.
combat-asset = Sound UUID
tactical-title = Combat mini-map
tactical-icon-pin = Pin
tactical-icon-person = Person
tactical-icon-team = Team
tactical-icon-danger = Danger
tactical-icon-objective = Flag
tactical-enemy = Contact
tactical-objective = Objective
tactical-help = Help / Regroup
tactical-ping = Ping
tactical-markers = Map markers and zones
tactical-pings = Pings
tactical-labels = Show labels
tactical-distances = Show distances
tactical-key = Ping key: click, then press a key or a mouse button (middle, back, forward). Esc cancels.
tactical-hold = Hold time for the wheel
tactical-add = Add marker here
tactical-remove = Remove
tactical-send = Send selected markers
combat-title = Combat
combat-journal = Keep a combat log
combat-kill-sound = Kill sound
combat-volume = Volume
combat-feed = Kill feed
combat-size = Size
combat-duration = Duration
combat-opacity = Opacity
combat-entries = Lines shown
combat-horizontal = Horizontal position
combat-vertical = Vertical position
combat-shift-walk = Shift inverts run / walk
combat-shift-walk-help = While Combat mode is on, holding Shift flips your pace: with Always run on you walk, with it off you run. Release it to go back.
combat-zoom-sensitivity = Zoomed aim sensitivity
combat-zoom-sensitivity-help = While zoomed in mouselook (right button held), slow the turn so the view moves across the screen as fast as it does unzoomed. 0 % keeps the normal turn rate.
combat-zoom-sensitivity-slider = Slow-down
combat-alt-cam-sensitivity = Alt-camera speed
combat-alt-cam-sensitivity-help = How fast the camera follows the mouse in the Alt drags (orbit, zoom, pan) in third person and in the object view. It is separate from Mouse › Sensitivity, which stays for aiming; 1 × is the Second Life viewer's rate.
combat-alt-cam-sensitivity-slider = Speed
combat-killmarker-switch = Show a marker on a confirmed kill
combat-kill-sound-switch = Play a sound on your kills
combat-feed-switch = Show the kill feed on screen
combat-killmarker = Kill marker
combat-kill-confirm = Kill confirmation
combat-kill-confirm-switch = Name your kills under the crosshair
combat-kill-confirm-you = You
combat-scoreboard = Scoreboard
combat-scoreboard-switch = Show the session scoreboard while the key is held
combat-scoreboard-key = Scoreboard key
combat-scoreboard-friendly = Friendly
combat-scoreboard-hostile = Hostile
combat-scoreboard-you = You
combat-scoreboard-help = Hold the key to see everyone who fought in this session, side by side: kills, deaths and their ratio. Killing someone of your own side takes a kill away. Click a side’s name to change it. Nothing is sent anywhere.
combat-scoreboard-kills = K
combat-scoreboard-deaths = D
combat-scoreboard-ratio = K/D
combat-scoreboard-total = Total
combat-scoreboard-rename = Rename this side, on your screen only
combat-scoreboard-rename-keys = Enter keeps the name, Escape leaves it as it was. Empty brings the usual name back.
combat-scoreboard-count = { $count ->
    [0] Nobody has fought in this session yet.
    [one] { $count } resident in the table.
   *[other] { $count } residents in the table.
    }
combat-scoreboard-save-title = Save the scoreboard
combat-scoreboard-save-png = Save as PNG…
combat-scoreboard-save-csv = Save as CSV…
combat-scoreboard-reset = Reset scores
combat-scoreboard-reset-title = Reset the scoreboard?
combat-scoreboard-reset-body = Everyone’s kills and deaths go back to zero, on your screen only. This cannot be undone. Your medals and the combat log stay.
combat-rez-queue = REZ QUEUE — CANNOT SHOOT
combat-rez-queue-warning = Rez queue warning
combat-rez-queue-warning-help = Shows beneath the crosshair while the region reports pending asset downloads. It disappears when the queue clears or its reports become unavailable.
combat-hp = Health bar
combat-hp-help = One bar for the hit points that count. Seated in a vehicle with LBA or LLCS2 armor, it shows the vehicle’s armor: Combat 2.0 does not damage you while you sit in it. Anywhere else where damage is on, it shows your own Combat 2.0 health. Nothing is asked of the vehicle or the region.
combat-hp-switch = Show the health bar
combat-hp-test = Preview and move on screen
combat-hp-test-help = Shows a sample bar that keeps losing hit points, so you see every change at once. Drag it wherever you want it.
combat-hp-test-hint = Drag the bar where you want it
combat-hp-section-sources = What it shows
combat-hp-vehicle = Vehicle armor (LBA, LLCS2)
combat-hp-vehicle-help = The armor written over the vehicle you sit in, never over another one nearby.
combat-hp-health = My Combat 2.0 health
combat-hp-health-help = Where damage is on, when you are not seated in an armored vehicle.
combat-hp-vehicle-label = Vehicle
combat-hp-health-label = Health
combat-hp-last-seen = last seen
combat-hp-section-look = Look
combat-hp-look = Style
combat-hp-look-bar = Bar
combat-hp-look-segments = Segments
combat-hp-look-ring = Ring
combat-hp-look-numbers = Numbers
combat-hp-segments = Number of segments
combat-hp-width = Width
combat-hp-height = Thickness
combat-hp-text-size = Text size
combat-hp-numbers = Numbers
combat-hp-numbers-none = None
combat-hp-numbers-value = 180 / 250
combat-hp-numbers-percent = %
combat-hp-numbers-both = Both
combat-hp-label = Show the name
combat-hp-vehicle-name = Name in a vehicle
combat-hp-health-name = Name for my health
combat-hp-panel = Glass panel behind
combat-hp-section-colors = Colors
combat-hp-themed = Theme colors
combat-hp-themed-help = The theme’s green, amber and red. Turn off to pick your own.
combat-hp-high = High
combat-hp-mid = Medium
combat-hp-low = Low
combat-hp-mid-at = Medium from
combat-hp-low-at = Low from
combat-hp-blend = Blend the colors
combat-hp-blend-help = The color slides from one to the next instead of changing at once.
combat-hp-section-effects = Effects
combat-hp-trail = Damage trail
combat-hp-trail-help = The lost part stays a moment after a hit, then drains away, so you see how much it took.
combat-hp-flash = Flash on a hit
combat-hp-flash-color = Flash color
combat-hp-shake = Shake on a hit
combat-hp-pulse = Pulse when low
combat-hp-section-visibility = When it shows
combat-hp-hide-full = Hide when full
combat-hp-mouselook-only = Only in mouselook
combat-hp-snap = Pull to the edges and the middle
combat-hp-section-sounds = Sounds
combat-hp-hit-sound = Sound on a hit
combat-hp-low-sound = Sound when low
combat-hp-low-sound-help = Plays once when the hit points fall under the low mark.
combat-suicide = suicide
combat-environment = environment
combat-journal-error = The combat log could not be saved. This session’s events are still available.
combat-loss = { $count ->
    [one] Combat: { $count } event was missed. Kill streaks may be inaccurate.
   *[other] Combat: { $count } events were missed. Kill streaks may be inaccurate.
    }
combat-rewards = Award announcements and medals
combat-voices = Award announcement sounds
combat-medals = Medal banner
combat-mode = Combat mode
tactical-tools-note = Turns on the combat tools of the mini-map: the radar, markers and pings.
ping-group-placing = Placing pings
ping-key = Ping key
ping-key-press = Press a key or button · Esc cancels
tactical-hold-help = How long to hold the key before the ping wheel opens.
ping-duration = Ping duration
ping-duration-help = How long a ping stays on screen and on the mini-map.
ping-group-aiming = Aiming
ping-group-screen = On screen
ping-group-kinds = Ping types
ping-group-sound = Ping sound
ping-sound = Play a sound for pings
ping-group-status = Status
ping-cooldown-left = Next ping in { $seconds } s
sharing-summary-not-receiving = Not receiving
sharing-group-loading = Loading the group’s members…
sharing-no-group = No active group. Choose one in your groups.
sharing-away = Not nearby
sharing-search = Search residents
sharing-group-members = { $count } members · { $nearby } nearby
sharing-send-title = Send marker sets
sharing-send-set = Active set: { $name } · { $count } markers · { $selected } selected
sharing-send-off = Sending is off.
sharing-send-nobody = Nobody in this region would receive it: add friendly residents or include your group.
sharing-send-reach = { $count ->
    [one] Goes to { $count } resident.
   *[other] Goes to { $count } residents.
    }
sharing-progress = Sending… { $done } / { $total }
sharing-inbox = Received sets
sharing-inbox-empty = Nothing received yet.
sharing-inbox-line = From { $sender } · { $count } markers · { $shapes }
sharing-dismiss = Dismiss
combat-card-reset = Reset this card to its defaults
combat-undo-reset = { $card } reset
combat-undo-sides = { $count ->
    [one] { $count } mark cleared
   *[other] { $count } marks cleared
    }
combat-undo-sides-marked = { $count ->
    [one] { $count } resident marked friendly
   *[other] { $count } residents marked friendly
    }
combat-undo-set = Set “{ $name }” removed
sides-clear-confirm-title = { $count ->
    [one] Clear { $count } mark?
   *[other] Clear { $count } marks?
    }
sides-clear-confirm-away = { $away ->
    [one] { $away } of them is not nearby. You can only mark them again once they are in range.
   *[other] { $away } of them are not nearby. You can only mark them again once they are in range.
    }
sides-clear-confirm = Clear marks
tactical-remove-set-title = Remove the set “{ $name }”?
tactical-remove-set-body = { $count ->
    [one] Its marker and its layers go with it.
   *[other] Its { $count } markers and its layers go with it.
    }
tactical-remove-set = Remove set
combat-turn-on-mode = Turn on Combat mode
combat-turn-on-tools = Turn on the mini-map tools
combat-turn-on-pings = Turn on pings
combat-overview-count = { $count } of { $total } features on
combat-overview-tactical = Tactical tools
tactical-edit-help = Drag markers on the mini-map to move or reshape them.
tactical-on-map = On the map
tactical-markers-list = Markers
tactical-markers-empty = No marker in this set yet. Add one here, or draw on the mini-map.
combat-editor-pin = Pin
combat-editor-polygon = Zone
combat-editor-arrow = Arrow
combat-editor-route = Route
combat-editor-text = Text
combat-editor-measure = Ruler
combat-editor-redo = Redo
combat-editor-zoom-in = Zoom in
combat-editor-zoom-out = Zoom out
combat-editor-snap-objects = Snap to markers
combat-editor-hint-select = Click to select, drag to move or box-select. Drag a handle to reshape, or a selected name to move it.
combat-editor-hint-pin = Click to place a lettered pin.
combat-editor-hint-circle = Click for a point, or drag from the center to the edge for a circle.
combat-editor-hint-rect = Drag corner to corner. Hold Shift for a square.
combat-editor-hint-polygon = Click the corners. Click the first one, double-click or press Enter to close.
combat-editor-hint-arrow = Drag from the tail to the head.
combat-editor-hint-route = Click the points of the route. Double-click or press Enter to finish.
combat-editor-hint-freehand = Drag to draw freehand.
combat-editor-hint-text = Click to place a text, then type its words.
combat-editor-hint-measure = Click points to measure a distance. Right-click clears.
combat-editor-hint-erase = Click a marker to remove it.
combat-editor-measure-total = { $total } m
combat-editor-selected = { $count } selected
combat-editor-properties = Properties
combat-editor-layers = Layers
combat-editor-set = Set
combat-editor-new-markers = New markers
combat-editor-presets = Presets
combat-editor-fill = Fill
combat-editor-solid = Solid
combat-editor-dashed = Dashed
combat-editor-dotted = Dotted
combat-editor-text-size = Text size
combat-editor-show-name = Show the name on the map
combat-editor-layer = Layer
combat-editor-badge = Letter or number
combat-editor-icon = Icon
combat-editor-duplicate = Duplicate
combat-editor-align = Align
combat-editor-align-left = Align left
combat-editor-align-center = Center horizontally
combat-editor-align-right = Align right
combat-editor-align-top = Align top
combat-editor-align-middle = Center vertically
combat-editor-align-bottom = Align bottom
combat-editor-layers-help = Every marker, front to back. Click to select, double-click to rename. The eye hides, the lock fixes in place, the arrows reorder. New markers go to the layer whose pencil is lit.
combat-editor-layer-visible = Show or hide
combat-editor-layer-locked = Lock or unlock
combat-editor-layer-active = New markers go here
combat-editor-layer-add = Add layer
combat-editor-select-all = Select all
combat-editor-clear = Clear the set
combat-layer-zones = Zones
combat-layer-routes = Routes
combat-layer-callouts = Callouts
combat-preset-spawn = Spawn
combat-preset-objective = Objective
combat-preset-danger = Danger
combat-preset-cover = Cover
combat-preset-attack = Attack path
combat-preset-callout = Callout
combat-editor-name-hint = Name (optional)
combat-editor-text-placeholder = Text
combat-editor-row-up = Bring forward
combat-editor-row-down = Send backward
combat-editor-label-reset = Put the name back in place
combat-minimap-add-pin = Add a pin here
combat-minimap-add-point = Add a point here
combat-editor-objects = Objects
combat-editor-parcels = Parcel lines
tactical-marker-hide = Hide on the map
tactical-marker-show = Show on the map
tactical-send-tick = Include when sending the selected markers
combat-editor-export-title = Picture of the map
combat-editor-export-help = Saves the terrain, the markers, a legend of the pins, the scale and the north as a PNG, to share.
combat-editor-export-with-title = Region and set name
combat-editor-export-with-legend = Legend of the pins
combat-editor-export-image = Save the picture…
combat-editor-exporting = Saving the picture…
combat-export-legend = Legend
combat-editor-file-title = Set file
combat-editor-file-help = Keeps a whole set, its layers included, in a file, or brings one in as a new set.
combat-editor-export-set = Export the set…
combat-editor-import-set = Import a set…
combat-editor-file-saved = Saved: { $name }
combat-editor-file-failed = The file could not be saved.
combat-editor-file-imported = Imported: { $name }
combat-editor-file-unreadable = This file is not a marker set Vulpex can read.
combat-page-feedback = Feedback
combat-journal-title = Combat log
combat-page-rewards = Awards
combat-page-sharing = Sharing
combat-page-sets = Marker sets
tactical-local = Only me
tactical-send-set = Send the whole set
tactical-import-copy = Save as a copy
tactical-tools = Combat mini-map tools
tactical-edit = Edit markers on the mini-map
tactical-set-default = New set
tactical-set-new = New set
tactical-set-numbered = Set { $number }
tactical-set-name = Name
tactical-set-duplicate = Duplicate set
tactical-set-unassigned = Markers without a set
tactical-set-assign = Save as a new set for this region
tactical-set-region-required = Enter a region to manage its marker sets.
combat-reward-studio = Award studio
combat-reward-no-image = No image
combat-reward-sound-ready = Sound
combat-reward-image-ready = Medal
combat-reward-family-rapid = Combos
combat-reward-family-streak = Streaks
combat-reward-family-rivalry = Events
combat-reward-complete = Sound + image
combat-reward-sound-only = Sound
combat-reward-image-only = Image
combat-reward-empty = Not configured
combat-reward-optional-sound = Sound UUID (optional)
combat-reward-optional-image = Medal image UUID (optional)
combat-reward-behaviour = Trigger
combat-reward-confirmed = Confirmed kill
combat-reward-rule-double = 2 kills, less than 5 seconds apart.
combat-reward-rule-triple = 3 kills in a row, each less than 5 seconds after the last.
combat-reward-rule-revenge = You kill someone who has killed you 5 times in a row.
combat-reward-rule-dominating = You kill the same person 5 times in a row, and they never kill you in between.
combat-editor-open = Open region editor
combat-editor-title = Region marker editor
combat-editor-select = Select / move
combat-editor-undo = Undo
combat-editor-fit = Fit region
combat-editor-help = Pick a tool on the left, or press its key. Space or right-drag pans, the wheel zooms, Esc cancels. Changes are saved to the active set.
tactical-offscreen-pings = Off-screen ping arrows
tactical-offscreen-pings-help = Show arrows at the edge of the view for pings you cannot see. Up to four directions; close directions are grouped.
ping-label-plate = Label background
ping-label-plate-help = How opaque the plate behind a ping’s label is. At 0 % the label is in the ping’s color, with no background. From { $percent } % it reads over any wall.
combat-editor-round = Point / round zone
combat-editor-radius = Radius
combat-editor-radius-zero = Radius 0 = a point marker.
combat-editor-width = Width
combat-editor-height = Height
combat-editor-angle = Angle
combat-editor-rectangle = Rectangle
combat-editor-freehand = Freehand
combat-editor-erase = Eraser
combat-editor-grid = Grid
combat-editor-snap = Snap to grid
combat-editor-hatch = Hatched zone
combat-sound-uuid = Sound UUID
combat-asset-wrong = This is not an asset UUID: nothing will play or show. A UUID has 36 characters, like 01234567-89ab-cdef-0123-456789abcdef.
combat-test-sound = Play this sound
combat-medal-image-uuid = Medal image UUID
combat-test-reward = Test sound and medal
combat-rules = Award rules
combat-rules-about = Combos: kills less than 5 seconds apart. Streaks: 10, 20, 30 and 50 kills without dying. Events: Revenge, Domination, and Shutdown when you end someone’s streak of 5 kills or more. One kill gives one announcement, the biggest medal (streak, then event, then combo); the others appear as small chips. Only confirmed deaths count. A missed event resets what is no longer certain.
combat-award-double = Double kill
combat-award-triple = Triple kill
combat-award-revenge = Revenge
combat-award-dominating = Domination
tactical-line = Line
tactical-map-level = Your level
tactical-map-level-help = How far above and below you blocks and avatars count as your level. Farther ones are another level.
tactical-map-grid = Grid
tactical-map-grid-help = Draw the lettered grid and the cell names (A1…) on the map. Your cell stays at the bottom of the disc.
tactical-map-names = Names
tactical-map-names-help = Write the friendly residents' names and the others' distance beside them on the map.
tactical-map-rings = Range rings
tactical-map-rings-help = Draw the rings and their distances inside the radar.
tactical-map-levels = Other levels
tactical-map-levels-help = Show at the bottom of the radar how far the builds above ↑ and below ↓ your level are.
tactical-map-meters = { $value } m
tactical-map-build-up = ↑ { $distance } m
tactical-map-build-down = ↓ { $distance } m
tactical-map-hide-far = Hide contacts far above or below
tactical-map-hide-far-help = Hide the dots of the residents who are much higher or lower than you, such as other maps stacked over the same sim. Contacts whose height is unknown stay shown.
tactical-map-hide-height = Hiding distance
tactical-map-hide-height-help = Residents at least this many meters above or below you are not drawn on the radar.
tactical-map-background = Radar background
tactical-map-background-help = How solid the dark ground of the radar is. Lower, the world shows through a little behind it.
tactical-map-fill-opacity = Block opacity
tactical-map-fill-opacity-help = How solid the gray fills of buildings and walls are. Lower, you see the scene behind the radar through them. Their edges stay sharp.
tactical-map-clear-outside = Clear past the sim edge
tactical-map-clear-outside-help = Draw the radar's ground only over the sim you are on. Past its edge nothing is painted, so the world shows through.
tactical-map-show-invisible = Show invisible objects
tactical-map-show-invisible-help = Draw the objects whose every face is see-through, such as hidden triggers and invisible walls. Off, the radar leaves them out. Phantom objects always show, faintly.
tactical-map-color-prims = Color the prims
tactical-map-color-prims-help = Color the radar's prims by owner and kind, as the mini-map does: yours, a group's, physical, scripted. Off, they are all one neutral gray.
tactical-map-limit-below = Limit how far below
tactical-map-limit-below-help = Stop drawing the prims that are far under you. Off, everything below you is drawn, faded the further down it is.
tactical-map-below-limit = Depth limit
tactical-map-below-limit-help = Prims at least this many meters under you are not drawn on the radar.
tactical-cooldown = One ping every 3 seconds
tactical-draw-help = Click the start, then the end · Esc to cancel

tactical-share-error = Sending failed or did not finish. Check the recipients, the region and the markers, then try again.
combat-menu-ping = Send a ping
combat-menu-draw = Draw a shape
combat-editor-map = Map
combat-map-title = What lies under the markers
combat-map-help = Pick a look, then change any piece. The picture of the map follows these choices.
combat-map-preset-tactical = Tactical
combat-map-preset-detailed = Detailed
combat-map-preset-clean = Clean
combat-map-ground = Ground
combat-map-ground-shaded = Terrain
combat-map-ground-flat = Plain
combat-map-dim = Brightness
combat-map-dim-help = Darken the ground so the markers stand out.
combat-map-objects-help = The buildings and things standing on the region.
combat-map-parcels-help = The borders between parcels.
combat-editor-export-transparent = Markers only, on a transparent picture
combat-editor-export-transparent-help = No ground: place the drawing on another image.
combat-editor-file-with-view = Keep how the map looks
combat-editor-file-with-view-help = The file also holds the ground, objects, parcel lines and grid; importing it applies them.
combat-award-quad = Quadruple kill
combat-award-penta = Pentakill
combat-award-streak10 = 10-kill streak
combat-award-streak20 = 20-kill streak
combat-award-streak30 = 30-kill streak
combat-award-streak50 = 50-kill streak
combat-award-shutdown = Shutdown
combat-reward-rule-quad = 4 kills in a row, each less than 5 seconds after the last.
combat-reward-rule-penta = 5 kills in a row, each less than 5 seconds after the last.
combat-reward-rule-streak10 = 10 kills without dying.
combat-reward-rule-streak20 = 20 kills without dying.
combat-reward-rule-streak30 = 30 kills without dying.
combat-reward-rule-streak50 = 50 kills without dying.
combat-reward-rule-shutdown = You kill someone who was on a streak of 5 kills or more.
combat-reward-off = Off
combat-reward-family-on = Medals of this family
combat-reward-family-on-help = Off: none of them is announced, shown or listed.
combat-reward-family-volume = Volume
combat-reward-family-volume-help = How loud this family sounds, against the general volume.
combat-reward-enabled = This medal is on
combat-reward-enabled-help = Off: it is no longer announced, shown or listed.
combat-reward-name = Name
combat-reward-name-reset = Back to the default name
combat-banner-title = Banner
combat-banner-chips = Show the other medals
combat-banner-chips-help = When a kill earns several medals, the biggest is announced and the others sit under it, small.
combat-banner-scale = Size
combat-banner-seconds = Duration
combat-banner-top = Distance from the top
combat-banner-calm = Calm animation
combat-banner-calm-help = The banner only fades: it does not slide or grow.
combat-feed-medals = Medals of everyone
combat-feed-medals-help = List the medals earned by anyone on the region, in the kill feed and the combat log.
combat-page-sides = Sides
tactical-sides = Sides
sides-title = Sides
sides-pings = Pings
sides-pings-off = Pings are off. Turn them on in Pings & Markers.
sides-summary-friendly = { $count ->
    [one] { $count } friendly
   *[other] { $count } friendly
    }
sides-summary-hostile = { $count ->
    [one] { $count } hostile
   *[other] { $count } hostile
    }
sides-summary-unmarked = { $count ->
    [one] { $count } unmarked
   *[other] { $count } unmarked
    }
sides-legend-help = Colors and shapes used on the mini-map
sides-color-friendly = Friendly
sides-color-hostile = Hostile
sides-color-unmarked = Unmarked
sides-class-friendly = Friendly resident
sides-class-hostile = Hostile resident
sides-class-unmarked = Unmarked resident
sides-groups = Groups around me
sides-groups-help = Groups shown on the residents near you. A resident's own stance always overrides their group.
sides-groups-none = No groups around you.
sides-groups-count = { $count ->
    [one] { $count } resident
   *[other] { $count } residents
    }
sides-not-here = not here
sides-worn-group = My worn group is friendly
sides-worn-group-help = Everyone in the group you wear is friendly, unless you mark them otherwise.
sides-group-loading = Loading group members…
sides-residents = Residents
sides-personal-help = A personal mark overrides groups. Clear it to follow group rules again.
sides-group-none = None
sides-custom = Custom
sides-stack = Everyone here ({ $count })
sides-unmark = Clear mark
sides-map-color-help = Only the tactical mini-map color changes. Side and ping sharing stay the same.
sides-reset-color = Use side color
sides-saved = Saved colors (up to 10)
sides-save = Save color
sides-remove = Remove color
sides-group-friendly = Group: Friendly
sides-group-hostile = Group: Hostile
sides-no-mark = Unmarked
sides-overview = Friendly residents share pings. Custom colors only affect the tactical mini-map.
sides-stance-friendly = Friendly
sides-stance-hostile = Hostile
sides-hint-set = Set by you
sides-nobody-nearby = Nobody is nearby.
sides-no-match = No resident matches.
sides-add-nearby = Mark everyone around friendly
sides-add-nearby-short = Mark all friendly
sides-clear = Clear marks
sides-clear-short = Clear marks
sides-minimap = Mini-map
combat-feed-style = Style
combat-feed-style-compact = Compact
combat-feed-style-cards = Cards
combat-feed-filter = Show
combat-feed-filter-help = Whose kills the feed lists.
combat-feed-filter-all = Everyone
combat-feed-filter-mine = Only me
combat-feed-filter-friendly = Friendly and me
combat-feed-always-mine = Always show my kills and deaths
combat-feed-avatars-only = Avatars only
combat-feed-damage = Name the damage type
combat-feed-damage-help = Shows Fire or Slashing instead of a number. Custom types stay numbers.
combat-feed-snap = Snap to the edges when moved
combat-feed-test = Test mode: move the feed
combat-feed-test-help = Shows made-up kills that you can drag wherever you want on the screen.
combat-feed-test-hint = Drag the feed where you want it
combat-feed-test-done = Done
combat-feed-friendly = friendly fire
damage-impact = Impact
damage-generic = Generic
damage-acid = Acid
damage-bludgeoning = Bludgeoning
damage-cold = Cold
damage-electric = Electric
damage-fire = Fire
damage-force = Force
damage-necrotic = Necrotic
damage-piercing = Piercing
damage-poison = Poison
damage-psychic = Psychic
damage-radiant = Radiant
damage-slashing = Slashing
damage-sonic = Sonic
damage-emotional = Emotional
sharing-who = Who receives
sharing-who-help = Only residents in your region receive anything. Your pings go to friendly residents, and you accept theirs. Marker sets go to the residents ticked in the Sides tab and to your worn group when it is friendly.
sharing-manage-sides = Manage sides
combat-feed-section-look = Look
combat-feed-section-filters = Which kills
combat-feed-section-contents = What a line shows
combat-feed-section-position = Position

# The crash window without GitHub (crates/aurora-viewer/src/vulpex/crash.rs)
vulpex-crash-preview-explanation = This text stays on this computer until you copy it. Paste it where the Vulpex team reads reports.
vulpex-crash-copy = Copy the report
vulpex-crash-copied = Report copied. Send it to the Vulpex team.
vulpex-crash-copied-discord = Report copied. Paste it in the Vulpex Discord.
vulpex-crash-copied-github = Report copied. Paste it in a new GitHub issue. Anyone can read it there.
vulpex-open-discord = Open Discord
vulpex-open-github = Open GitHub

# The login screen's version label (crates/aurora-viewer/src/ui/login/chrome.rs)
vulpex-login-version = Vulpex Viewer v{ $value0 }
vulpex-login-enter-key = Enter
vulpex-login-keys-hint = to log in   ·   ← →  another account
vulpex-login-keys-hint-add = to add an account
vulpex-login-background = Background picture
vulpex-login-background-choose = Choose a picture…
vulpex-login-background-reset = Use the profile picture

# The window title (crates/aurora-viewer/src/cli.rs)
vulpex-window-title = { "Vulpex Viewer " }{ $version }
vulpex-window-title-named = { "Vulpex Viewer " }{ $version }{ " - " }{ $t }

# The northern lights' brand preset (crates/aurora-viewer/src/ui/weather_window.rs)
vulpex-weather-northern-lights-colours-choice-tip = Green throughout, green under violet, under red as in a strong storm, or Vulpex's copper under apricot

# The Vulpex team's staff mark (crates/aurora-viewer/src/vulpex/staff.rs)
vulpex-nameplate-staff = Vulpex Team
vulpex-nameplate-staff-tooltip = A member of the Vulpex Viewer team
vulpex-nameplate-tester = Vulpex Tester
vulpex-nameplate-tester-tooltip = A Vulpex Viewer tester

# The SLMC activity window (crates/aurora-viewer/src/vulpex/ui/slmc_window.rs)
slmc-title = SLMC activity
slmc-waiting = No SLMC list yet. It is fetched every two minutes while this window is open.
slmc-relay-missing = This build has no SLMC relay set, so there is no list to show.
slmc-relay-failed = The SLMC list could not be fetched. Vulpex tries again every two minutes.
slmc-relay-stale = The last fetch failed: this is the last list received.
slmc-age-now = just now
slmc-age-minutes = { $minutes } min ago
slmc-age-hours = { $hours } h ago
slmc-status-normal = Combat region
slmc-status-neutral = Neutral region
slmc-status-continent = Continent region
slmc-status-safe = Safe land: no damage at the landing point
slmc-status-restricted = Restricted: an access list at the landing point
slmc-board-count = Count from the region's board: the map has not answered yet
slmc-click-teleport = Click to teleport
slmc-players-total = { $count ->
    [one] 1 player
   *[other] { $count } players
}
slmc-regions-active = { $count ->
    [one] 1 active region
   *[other] { $count } active regions
}
slmc-players = { $count ->
    [one] player
   *[other] players
}
slmc-live = Live
slmc-stale = Stale
slmc-live-tip = The list is fetched every two minutes while this window is open.
slmc-busiest = Busiest region
slmc-quiet = Quiet regions ({ $count })
slmc-tag-continent = Continent
slmc-tag-neutral = Neutral
slmc-tag-safe = Safe land
slmc-tag-restricted = Restricted
slmc-footer = Updated every 2 minutes · source: SLMC boards
combat-menu-markers = Markers
# Combat window pages (phase 2)
combat-page-hud = HUD
combat-page-map = Map
combat-page-pings-markers = Pings & Markers
sharing-mode = Sharing
sharing-mode-off = Off
sharing-mode-receive = Receive
sharing-mode-send = Send
sharing-mode-both = Send and receive
sharing-state-off = Sharing is off. You send and receive nothing.
sharing-state-both = { $count ->
    [one] Sending to { $count } friendly resident in this region and receiving from them.
   *[other] Sending to { $count } friendly residents in this region and receiving from them.
}
sharing-state-send = { $count ->
    [one] Sending to { $count } friendly resident in this region. You accept nothing.
   *[other] Sending to { $count } friendly residents in this region. You accept nothing.
}
sharing-state-receive = Receiving from friendly residents. You send nothing.
sharing-state-nobody = No friendly resident is in this region.
sharing-state-loading = Loading group members…
sides-pings-state = Pings: { $state }
sides-pings-state-sending = Sending to friendly residents
sides-pings-state-off = Not sending
combat-mode-off-banner = Combat mode is off. Nothing is sent or received.
combat-tools-off-banner = The mini-map tools are off. Pings and sharing need them.
combat-pings-off-banner = Pings are off. Turn them on to send or receive.
sides-manage-sharing = Manage sharing
tactical-radar-contents-title = What the radar shows
tactical-radar-look-title = How the radar looks
combat-page-awards = Awards
combat-award-export-button = Export to notecard
combat-award-load-button = Load from notecard
combat-award-notecard-export-title = Export awards to a notecard
combat-award-notecard-load-title = Load awards from a notecard
combat-award-notecard-export-help = Saves the names, switches, sound UUIDs and image UUIDs of the eleven medals in a notecard. Give it to a friend, or load it on another account.
combat-award-notecard-load-help = Pick a notecard made with Export. The medals in it replace yours; the family switches and volumes stay.
combat-award-notecard-export = Export
combat-award-notecard-load = Load
combat-award-notecard-default-name = Vulpex awards
combat-award-notecard-saved = Saved in your Notecards folder.
combat-award-notecard-loaded = { $count ->
    [one] Loaded { $count } medal.
   *[other] Loaded { $count } medals.
}
combat-award-notecard-invalid = This is not a Vulpex awards notecard, or an id in it is wrong. Nothing was changed.
combat-name-tags = Name tags
combat-name-tags-help = Combat only. Keep the name tags over residents in mouselook, and color the tags of friendly and hostile residents with their side's color (Combat > Sides).
combat-mouselook-tags = Keep name tags in mouselook
combat-side-tags = Color name tags by side
combat-page-history = History
combat-history-title = Past sessions
combat-history-help = Read from the combat logs saved on this PC. Only sessions with the log turned on are here.
combat-history-folder = Open folder
combat-history-refresh = Refresh
combat-history-view = View past sessions
combat-history-failed = The combat logs could not be opened.
combat-history-loading = Reading the combat logs…
combat-history-empty = No session yet. Your next fight will appear here.
combat-history-empty-off = No session yet. Turn on the combat log to keep your next fights.
combat-history-sessions = Sessions
combat-history-row = { $date } · { $kills } K / { $deaths } D
combat-history-score = { $kills } K / { $deaths } D
combat-history-kills = Kills
combat-history-deaths = Deaths
combat-history-ratio = K/D
combat-history-length = First to last death
combat-history-minutes = { $count } min
combat-history-medals = Medals
combat-history-weapons = Your weapons
combat-history-residents = Other residents
combat-history-more = { $count ->
    [one] and { $count } more
   *[other] and { $count } more
}
combat-history-note = Team kills count as kills here, because the log does not keep sides.
combat-history-unread = { $count ->
    [one] { $count } line of this log could not be read.
   *[other] { $count } lines of this log could not be read.
}

# The setup guide
combat-guide-title = Combat guide
combat-guide-open = Open the guide
combat-guide-skip = Skip
combat-guide-progress = Step { $step } of { $total }
combat-guide-turn-on = Turn on
combat-guide-start = Welcome
combat-guide-aim = Kill marker & crosshair
combat-guide-keys = Keys
combat-guide-more = More tools
combat-guide-start-title = Welcome to Vulpex Combat
combat-guide-start-text = A short tour of the combat tools. Everything here is optional: turn on what you like, skip the rest, and take the steps in any order. You can open this guide again from Combat › Overview.
combat-guide-mode-help = The main switch. While it is off, no combat tool runs and nothing is sent or received.
combat-guide-bridge = Vulpex bridge
combat-guide-bridge-help = A small badge your avatar wears. It reads the kills of the region and carries your pings, so the kill feed, the awards and the pings need it. Vulpex makes it and wears it for you; in your inventory it is named “#Aurora Bridge”.
combat-guide-bridge-ready = The Vulpex bridge is worn and working.
combat-guide-bridge-starting = The Vulpex bridge is getting ready. This can take a minute after login.
combat-guide-bridge-stopped = The Vulpex bridge is not answering.
combat-guide-bridge-repair = Repair
combat-guide-bridge-off = The Vulpex bridge is turned off.
combat-guide-feed-title = See who killed whom
combat-guide-feed-text = The kill feed lists the kills of the region on your screen. To place it, turn on the test mode below, drag the feed where you want it, then turn the test mode off.
combat-guide-aim-title = Know when you got the kill
combat-guide-aim-text = The kill marker is a cross that flashes in the middle of your screen when your kill is confirmed. The preview shows it around your crosshair, even while it is off.
combat-guide-crosshair-open = Crosshair settings
combat-guide-hp-title = Keep an eye on your health
combat-guide-sides-title = Tell friends from enemies
combat-guide-sides-text = Sides decides who is with you. It gives the residents on the mini-map their mark, sorts the scoreboard, and chooses who receives your pings. Only you see the sides you set.
combat-guide-sides-kinds = The three sides
combat-guide-sides-friendly = Friendly: on your team. They receive your pings, and you can receive theirs.
combat-guide-sides-hostile = Hostile: against you. They never receive your pings.
combat-guide-sides-unmarked = Unmarked: everyone you have not sorted.
combat-guide-sides-choose = Choose who is who
combat-guide-sides-choose-help = The quickest way is to wear your team’s group. In the Sides tab you can also mark one resident, or everyone who wears a group title. A right-click on the mini-map marks a resident too.
combat-guide-sides-open = Open Sides
combat-guide-pings-title = Show your team where to look
combat-guide-pings-text = A ping marks a place in the world and on the mini-map for a few seconds: an enemy, an objective, or a call for help.
combat-guide-pings-use = Ping with { $key }
combat-guide-pings-share = Share pings with your friends
combat-guide-pings-share-help = Pings travel through the Vulpex bridge you wear, and only inside your region. Your friends need these same four steps, and must mark you as friendly too.
combat-guide-pings-on = Pings are on
combat-guide-pings-both = Sharing sends and receives
combat-guide-pings-friends = { $count ->
    [0] A friendly resident is in this region
    [one] { $count } friendly resident is in this region
   *[other] { $count } friendly residents are in this region
}
combat-guide-pings-ready = Everything is ready on your side.
combat-guide-awards-title = Celebrate your streaks
combat-guide-awards-text = Double kills, streaks, revenge and more can show a medal on your screen and play a sound. Only you see and hear them.
combat-guide-set = Ready-made award set
combat-guide-set-help = A sound and a picture for each of the 11 awards. You can change any of them later.
combat-guide-set-use = Use this set
combat-guide-example = Show an example
combat-guide-set-used = You are using this set.
combat-guide-set-off = Turn on the medal banner or the sounds above to see or hear it.
combat-guide-set-replace-title = Replace your awards?
combat-guide-set-replace-body = Some awards already have a sound, a picture or a name of your own. This set replaces them.
combat-guide-set-undo = Award set applied
combat-guide-awards-open = All award settings
combat-guide-keys-title = Set your keys
combat-guide-keys-text = Click a key, then press the new key or mouse button. Escape keeps the old one.
combat-guide-keys-combat = Combat keys
combat-guide-keys-viewer = Moving and talking
combat-guide-keys-viewer-help = The viewer’s own shortcuts that help in a fight. Each one can have two keys.
combat-guide-keys-open = All shortcuts
combat-guide-key-shared = This key is also used for: { $actions }
combat-guide-key-same = The ping and the scoreboard are on the same key.
combat-guide-more-title = A few more tools
combat-guide-more-text = Useful once the fight has started. As before, turn on only what you want.
combat-guide-scoreboard-help = Hold { $key } to see the kills and deaths of everyone who fought in this session.
combat-guide-journal-help = Keeps your fights in files on this computer, so you can look back at them in History.
combat-guide-map = Mini-map and markers
combat-guide-map-help = Change how the combat mini-map looks, or place your own markers on it.
combat-guide-map-open = Map settings
combat-guide-markers-open = Pings & Markers
