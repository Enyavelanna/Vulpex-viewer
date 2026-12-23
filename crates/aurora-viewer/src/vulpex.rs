//! Vulpex: the fork's own code, kept apart from Aurora's so that syncing with
//! Aurora conflicts only on the short hooks left in Aurora's files.
//!
//! - `brand`: the brand surfaces' colours (splash, login sky, rez effect).
//! - `combat`: the Combat 2.0 model, its network messages and its HUD.
//! - `crash`: the crash window's copy of the report, in place of GitHub.
//! - `fonts`: the display face of the login stage (Roboto Condensed).
//! - `legacy_dirs`: the one-time move of the folders from `KRS\Vulpex` to
//!   `Vulpex\VulpexViewer`.
//! - `login_backdrop`: each saved account's own background picture on the
//!   login stage.
//! - `settings`: the upgrades of older Combat settings.
//! - `slmc`: the SLMC activity list (the regions of the SLMC boards and
//!   their traffic) and the reader script of one's own board.
//! - `staff`: the Vulpex team and the colours of its staff mark.
//! - `theme`: the default skin colours, in the brand palette.
//! - `ui`: the Combat and SLMC activity windows and their pages.
//! - `app_hooks.rs` (with `demo.rs`, the offline demo's Combat scenarios),
//!   `map_export.rs`, `bridge_hooks.rs`, `login_stage.rs` and
//!   `minimap_tests.rs` are children of Aurora modules (`app`,
//!   `world::bridge`, `ui::login::carousel`, `ui::minimap`),
//!   attached there with `#[path]`, because they reach
//!   those modules' private items.
//!
//! Aurora's code reaches these through `crate::combat` (re-exported in
//! `main.rs`) and `crate::ui::combat_*` (re-exported in `ui/mod.rs`).

pub(crate) mod brand;
pub(crate) mod combat;
pub(crate) mod crash;
pub(crate) mod fonts;
pub(crate) mod legacy_dirs;
pub(crate) mod login_backdrop;
pub(crate) mod settings;
pub(crate) mod slmc;
pub(crate) mod staff;
pub(crate) mod theme;
pub(crate) mod ui;
