//! The crash window's report for Vulpex (D4): no GitHub. Aurora files
//! crash reports on its own GitHub through its GitHub App; a Vulpex build
//! copies the report instead, for the player to paste where the Vulpex team
//! reads it. Called from `crash/window.rs` while
//! `vulpex_brand::reports::GITHUB` is off.

use crate::theme::Palette;
use crate::ui::widgets::{self, ActionKind};
use egui::{RichText, Vec2};

/// Whether the crash window keeps Aurora's GitHub sending.
pub(crate) fn github() -> bool {
    vulpex_brand::reports::GITHUB
}

/// What the preview says happens to the text.
pub(crate) fn explanation() -> &'static str {
    aurora_i18n::text(if github() {
        "crash-preview-explanation"
    } else {
        "vulpex-crash-preview-explanation"
    })
}

/// The line under the preview once the report is copied.
pub(crate) fn copied(ui: &mut egui::Ui, p: &Palette) {
    let text = aurora_i18n::text(if !crate::links::NEW_ISSUE.is_empty() {
        "vulpex-crash-copied-github"
    } else if !crate::links::DISCORD.is_empty() {
        "vulpex-crash-copied-discord"
    } else {
        "vulpex-crash-copied"
    });
    ui.label(RichText::new(text).color(p.muted));
}

/// The buttons of the preview's row, right to left after Back: Copy the
/// report, then GitHub's bug form and Discord when Vulpex has them. True once
/// copied.
pub(crate) fn buttons(ui: &mut egui::Ui, p: &Palette, title: &str, body: &str, enabled: bool, size: Vec2) -> bool {
    let mut copied = false;
    let copy = aurora_i18n::tr!("vulpex-crash-copy");
    if ui
        .add_enabled_ui(enabled, |ui| {
            widgets::action_button(ui, p, "copy-filled", copy, ActionKind::Primary, size)
        })
        .inner
        .clicked()
    {
        ui.ctx().copy_text(format!("{title}\n\n{body}"));
        copied = true;
    }
    for (icon, label, url) in [
        (
            "brand-github-filled",
            aurora_i18n::tr!("vulpex-open-github"),
            crate::links::NEW_ISSUE,
        ),
        (
            "brand-discord-filled",
            aurora_i18n::tr!("vulpex-open-discord"),
            crate::links::DISCORD,
        ),
    ] {
        if !url.is_empty() && widgets::action_button(ui, p, icon, label, ActionKind::Flat, size).clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
    }
    copied
}
