//! Passive region asset-backlog state for the Combat crosshair.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use aurora_net::estate::{SimStats, sim_stat::PENDING_DOWNLOADS};

/// A region normally sends SimStats about once a second. Do not keep an old
/// warning up indefinitely if those reports stop arriving.
const STALE_AFTER: Duration = Duration::from_secs(5);

/// The last simulator report for the current region.
#[derive(Default)]
pub(crate) struct State {
    region: Option<u64>,
    sample: Option<Arc<SimStats>>,
    sampled_at: Option<Instant>,
    active: bool,
}

impl State {
    pub(crate) fn observe(&mut self, region: Option<u64>, stats: Option<&Arc<SimStats>>, now: Instant) {
        if region != self.region {
            self.region = region;
            // Keep the old Arc only for its identity: if the old region's
            // report is briefly presented again, it is not a fresh sample.
            self.sampled_at = None;
            self.active = false;
        }
        let Some(stats) = stats else {
            self.sample = None;
            self.sampled_at = None;
            self.active = false;
            return;
        };
        let is_new = self.sample.as_ref().is_none_or(|previous| !Arc::ptr_eq(previous, stats));
        if is_new {
            self.active = stats.get(PENDING_DOWNLOADS).is_some_and(|pending| pending > 0.0);
            self.sample = Some(Arc::clone(stats));
            self.sampled_at = Some(now);
        } else if self.sampled_at.is_some_and(|at| now.saturating_duration_since(at) >= STALE_AFTER) {
            self.active = false;
        }
    }

    pub(crate) fn active(&self) -> bool {
        self.active
    }
}

/// Whether the desktop crosshair is drawn in the current view. The warning
/// belongs to that crosshair, never to an ordinary third-person view.
pub(crate) fn crosshair_visible(
    mouselook: bool,
    alt_cursor_free: bool,
    flycam: bool,
    flycam_crosshair: bool,
    vr_active: bool,
    show: bool,
) -> bool {
    show && !vr_active && if mouselook { !alt_cursor_free } else { flycam && flycam_crosshair }
}

/// Top-centre anchor for the warning, clear of the crosshair's lowest mark.
pub(crate) fn warning_anchor(center: egui::Pos2, crosshair_size: f32) -> egui::Pos2 {
    center + egui::vec2(0.0, crosshair_size * 0.5 + 18.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(values: &[(u32, f32)]) -> Arc<SimStats> {
        Arc::new(SimStats {
            values: values.to_vec(),
            object_capacity: 15_000,
        })
    }

    #[test]
    fn pending_downloads_gate_the_warning() {
        let mut state = State::default();
        let now = Instant::now();
        let queued = stats(&[(PENDING_DOWNLOADS, 2.0)]);
        state.observe(Some(1), Some(&queued), now);
        assert!(state.active());

        let clear = stats(&[(PENDING_DOWNLOADS, 0.0)]);
        state.observe(Some(1), Some(&clear), now);
        assert!(!state.active());
    }

    #[test]
    fn an_unchanged_report_eventually_goes_stale() {
        let mut state = State::default();
        let now = Instant::now();
        let queued = stats(&[(PENDING_DOWNLOADS, 2.0)]);
        state.observe(Some(1), Some(&queued), now);
        state.observe(Some(1), Some(&queued), now + std::time::Duration::from_secs(4));
        assert!(state.active());
        state.observe(Some(1), Some(&queued), now + std::time::Duration::from_secs(5));
        assert!(!state.active());
    }

    #[test]
    fn a_region_change_cannot_reuse_the_previous_regions_report() {
        let now = Instant::now();
        let queued = stats(&[(PENDING_DOWNLOADS, 2.0)]);
        let mut state = State::default();
        state.observe(Some(1), Some(&queued), now);
        assert!(state.active());
        state.observe(Some(2), Some(&queued), now + Duration::from_secs(1));
        assert!(!state.active());
    }

    #[test]
    fn the_warning_anchor_clears_the_largest_crosshair() {
        let anchor = warning_anchor(egui::pos2(100.0, 200.0), 128.0);
        assert_eq!(anchor, egui::pos2(100.0, 282.0));
    }

    #[test]
    fn the_warning_requires_a_visible_crosshair() {
        assert!(crosshair_visible(true, false, false, false, false, true), "mouselook combat");
        assert!(
            !crosshair_visible(false, false, false, false, false, true),
            "ordinary third-person view"
        );
        assert!(!crosshair_visible(true, true, false, false, false, true), "Alt grab tool");
        assert!(crosshair_visible(false, false, true, true, false, true), "flycam crosshair");
        assert!(
            !crosshair_visible(false, false, true, false, false, true),
            "disabled flycam crosshair"
        );
        assert!(!crosshair_visible(true, false, false, false, true, true), "VR mirror");
        assert!(!crosshair_visible(true, false, false, false, false, false), "hidden crosshair");
    }

    #[test]
    fn the_warning_is_enabled_by_default() {
        assert!(crate::combat::Settings::default().rez_backlog);
    }
}
