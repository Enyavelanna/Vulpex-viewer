//! The Vulpex team's staff mark (`world::staff::Mark::Vulpex`): the team's
//! avatar keys, and the warm colours their mark is drawn in. The mark is
//! Aurora's northern light (`ui/nameplate/aurora.rs`) in Copper, Peach and
//! Apricot, with the Vulpex fox as the tag's icon and "Vulpex Team" as its
//! words (`ui/nameplate/mark.rs`). Aurora's own team keeps its mark.
//!
//! Like Aurora's, the list ships with the viewer: nothing is sent to the
//! grid or read from it, and no other viewer sees the mark.

use crate::theme::{Palette, hex};
use uuid::Uuid;
use vulpex_brand::colors::{APRICOT, COPPER, PEACH};

/// The team's avatar keys.
const TEAM: &[Uuid] = &[uuid::uuid!("0cc876f0-902c-439b-8d6e-024bf08a1492")];

/// The testers' avatar keys: the team's mark, with their own words.
const TESTERS: &[Uuid] = &[uuid::uuid!("01549ceb-caa6-4a57-891d-ec77979b7476")];

/// The Vulpex mark of `id`, if any; a team member who is also a tester
/// keeps the team's.
pub(crate) fn mark(id: &Uuid) -> Option<crate::world::staff::Mark> {
    use crate::world::staff::Mark;
    if is_staff(id) {
        Some(Mark::Vulpex)
    } else if !id.is_nil() && TESTERS.contains(id) {
        Some(Mark::VulpexTester)
    } else {
        None
    }
}

/// Whether `id` is a member of the Vulpex team. With
/// `AURORA_DEMO_STAFF=vulpex`, the residents the demo marks as Aurora's team
/// (`demo_staff.rs`) count as Vulpex's instead.
pub(crate) fn is_staff(id: &Uuid) -> bool {
    !id.is_nil() && (TEAM.contains(id) || (demo() && crate::demo::staff::is_staff(id)))
}

fn demo() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("AURORA_DEMO_STAFF").is_ok_and(|v| v.trim().eq_ignore_ascii_case("vulpex")))
}

/// The palette the Vulpex mark is drawn with: the northern light's stops
/// (`Palette::borealis`, green to violet) turned Copper, Peach, Apricot and
/// back to Copper. The high-contrast palette is left as it is.
pub(crate) fn palette(p: &Palette) -> Palette {
    if p.high_contrast {
        return *p;
    }
    Palette {
        success: hex(COPPER),
        teal: hex(PEACH),
        indigo_light: hex(APRICOT),
        violet: hex(COPPER),
        ..*p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_team_is_marked_by_key() {
        assert!(!is_staff(&Uuid::nil()));
        assert!(!is_staff(&Uuid::from_u128(1)));
        for (i, id) in TEAM.iter().enumerate() {
            assert!(!id.is_nil());
            assert!(is_staff(id));
            assert!(!TEAM[i + 1..].contains(id), "{id} twice");
        }
    }

    #[test]
    fn testers_get_their_own_mark() {
        use crate::world::staff::Mark;
        for id in TESTERS {
            assert!(!is_staff(id), "{id} is on both lists");
            assert_eq!(mark(id), Some(Mark::VulpexTester));
        }
        assert_eq!(mark(&TEAM[0]), Some(Mark::Vulpex));
        assert_eq!(mark(&Uuid::nil()), None);
    }

    #[test]
    fn the_light_is_warm() {
        let p = palette(&crate::theme::Theme::default().palette());
        assert_eq!(p.borealis(), [hex(COPPER), hex(PEACH), hex(APRICOT), hex(COPPER)]);
    }

    #[test]
    fn high_contrast_keeps_its_colours() {
        let mut p = crate::theme::Theme::default().palette();
        p.high_contrast = true;
        assert_eq!(palette(&p).borealis(), p.borealis());
    }
}
