//! The armour of the vehicle you are seated in, which the health bar shows
//! (`hp_bar`). SLMC vehicles carry LBA armour (Listen Based Armour v2,
//! github.com/Krutchen/SLMCLBA): its `handlehp()` writes the hit points in
//! the floating text of one prim, `[LBA]`, then `[hp/max]`, then a bar
//! (LBA-v.2.32.lsl). LLCS2 Armor writes `▰▰▱ hp ⁄ max` instead
//! (wiki.secondlife.com/wiki/User:Nexii_Malthus/LLCS2_Armor). Both are read
//! from the floating text every viewer already receives, as it is shown
//! (`ui::hud::hover_text`, so RLVa's @showhovertext hides it here too):
//! nothing is asked of the simulator or of the vehicle.
//!
//! The vehicle is the linkset of the prim our avatar sits on (its parent in
//! the object updates): another tank, even the same model next to us, is
//! another linkset. Its root is read first, then its prims in link order;
//! the first armour text found is the vehicle's. Some vehicles carry their
//! armour on a separate object while driven (a VOS tank on the grid,
//! 2026-12-06: its 19 prims showed no text while the `[LBA]` text still
//! floated over it): then the armour is the one shown by an attachment we
//! wear (HUDs left out), else the nearest armour text of an object of the
//! vehicle's owner within `NEAR` metres of the seat's root, never one
//! known to be another owner's (`owners_agree`).
//!
//! Vulpex only: Firestorm has no such bar. Nothing is written or sent.
use crate::world::World;
use uuid::Uuid;

/// How far from the seat's root a separate armour object may be.
const NEAR: f32 = 12.0;

/// The armour read from one floating text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Armour {
    pub hp: f32,
    pub max: f32,
}

/// The armour a floating text shows, if it is an LBA or an LLCS2 one.
pub(crate) fn parse(text: &str) -> Option<Armour> {
    if text.contains("[LBA]") {
        // the first bracket holding "number/number": [250/250]
        return text
            .split('[')
            .skip(1)
            .filter_map(|part| part.split_once(']'))
            .find_map(|(inside, _)| {
                let (hp, max) = inside.split_once('/')?;
                armour(hp, max)
            });
    }
    if text.contains(['▰', '▱']) {
        // "▰▰▱ 3000 ⁄ 5000": the number before and after the fraction slash
        let (before, after) = text.split_once('⁄')?;
        return armour(before.split_whitespace().last()?, after.split_whitespace().next()?);
    }
    None
}

fn armour(hp: &str, max: &str) -> Option<Armour> {
    let hp: f32 = hp.trim().parse().ok().filter(|v: &f32| v.is_finite())?;
    let max: f32 = max.trim().parse().ok().filter(|v: &f32| v.is_finite() && *v > 0.0)?;
    Some(Armour {
        hp: hp.clamp(0.0, max),
        max,
    })
}

/// The vehicle our avatar is seated in, and its armour: None when standing,
/// or when no prim of the seat's linkset shows an armour text.
pub(crate) fn seated(world: &World) -> Option<(Uuid, Armour)> {
    let objects = &world.objects;
    let root_index = seat_root_index(world)?;
    let root = objects.get(root_index)?;
    let armour = std::iter::once(root_index)
        .chain(objects.children_of(&root.key).iter().copied())
        .filter_map(|i| objects.get(i))
        .filter(|o| !o.is_avatar() && !o.text.is_empty())
        .find_map(|o| shown(world, o))
        .or_else(|| alongside(world, root_index).map(|(_, armour, _)| armour))?;
    Some((root.full_id, armour))
}

/// Where a prim is in its region, for a prim of an object rezzed in the
/// world (None for an attachment's).
fn region_position(world: &World, index: usize) -> Option<(aurora_net::RegionHandle, glam::Vec3)> {
    let objects = &world.objects;
    let o = objects.get(index)?;
    let root_index = objects.linkset_root(index);
    let root = objects.get(root_index)?;
    if root.parent_id != 0 {
        return None;
    }
    let at = if root_index == index {
        o.position
    } else {
        root.position + root.rotation * o.position
    };
    Some((root.key.region, at))
}

/// The armour in a prim's floating text, read as it is shown.
fn shown(world: &World, o: &crate::world::objects::Object) -> Option<Armour> {
    parse(&crate::ui::hud::hover_text(world, o.full_id, false, &o.text))
}

/// Two objects may belong together unless both owners are known and
/// differ. An object update's owner is not always filled (Firestorm reads
/// it with an object's sound and particles, to mute them), so a nil owner
/// is unknown, not another owner: the VOS tank's armour piece read as its
/// owner's for one update, then as another's, while it followed the hull.
fn owners_agree(a: Uuid, b: Uuid) -> bool {
    a.is_nil() || b.is_nil() || a == b
}

/// A prim of an attachment we wear on the body (not a HUD).
fn worn_by_us(world: &World, index: usize) -> bool {
    let objects = &world.objects;
    let root_index = objects.linkset_root(index);
    objects
        .get(root_index)
        .and_then(|root| objects.parent_of(root))
        .and_then(|i| objects.get(i))
        .is_some_and(|avatar| avatar.is_avatar() && avatar.full_id == world.agent_id)
        && world.hud_root(index).is_none()
}

/// The armour text of a separate object that goes with the vehicle whose
/// root is `root_index`: the nearest one of the same owner within `NEAR`
/// metres of that root, outside its linkset. The index of the prim, its
/// armour and its distance.
fn alongside(world: &World, root_index: usize) -> Option<(usize, Armour, f32)> {
    let objects = &world.objects;
    if let Some(worn) = objects
        .texted()
        .filter(|(i, _)| worn_by_us(world, *i))
        .find_map(|(i, o)| Some((i, shown(world, o)?, 0.0)))
    {
        return Some(worn);
    }
    let root = objects.get(root_index)?;
    let (region, centre) = region_position(world, root_index)?;
    objects
        .texted()
        .filter(|(i, o)| owners_agree(o.owner_id, root.owner_id) && objects.linkset_root(*i) != root_index)
        .filter_map(|(i, o)| {
            let (r, at) = region_position(world, i)?;
            let distance = at.distance(centre);
            (r == region && distance <= NEAR).then_some((i, o, distance))
        })
        .filter_map(|(i, o, distance)| Some((i, shown(world, o)?, distance)))
        .min_by(|a, b| a.2.total_cmp(&b.2))
}

/// The root prim of the linkset our avatar sits on, if any.
fn seat_root_index(world: &World) -> Option<usize> {
    let objects = &world.objects;
    let avatar = objects.get(objects.index_of_uuid(&world.agent_id)?)?;
    let seat = objects.parent_of(avatar)?;
    let root_index = objects.linkset_root(seat);
    objects.get(root_index).filter(|root| !root.is_avatar())?;
    Some(root_index)
}

/// The id of the linkset our avatar sits on, armoured or not.
pub(crate) fn seat_root(world: &World) -> Option<Uuid> {
    let index = seat_root_index(world)?;
    world.objects.get(index).map(|root| root.full_id)
}

/// The floating text of a stock LBA v2.32 prim (`handlehp()`), for the demo
/// and the tests.
pub(crate) fn lba_text(hp: f32, max: f32) -> String {
    let filled = ((hp / max).clamp(0.0, 1.0) * 10.0).ceil() as usize;
    format!(
        "[LBA] \n [{}/{}] \n [{}{}]",
        hp as i64,
        max as i64,
        "█".repeat(filled),
        "-".repeat(10 - filled)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stock_lba_text_gives_its_hit_points() {
        assert_eq!(parse(&lba_text(250.0, 250.0)), Some(Armour { hp: 250.0, max: 250.0 }));
        assert_eq!(parse("[LBA] \n [180/250] \n [████████--]"), Some(Armour { hp: 180.0, max: 250.0 }));
        // a maker's own colours or extra lines around the same brackets
        assert_eq!(parse("Tank Mk II\n[LBA]\n[ 40 / 300 ]"), Some(Armour { hp: 40.0, max: 300.0 }));
    }

    #[test]
    fn an_llcs2_text_gives_its_hit_points() {
        assert_eq!(parse("▰▰▰▱▱ 3000 ⁄ 5000"), Some(Armour { hp: 3000.0, max: 5000.0 }));
    }

    #[test]
    fn other_texts_are_not_armour() {
        for text in [
            "",
            "Free sit",
            "[250/250]",
            "[LBA]",
            "[LBA] [abc/250]",
            "[LBA] [10/0]",
            "[LBA] [NaN/250]",
            "3000 ⁄ 5000",
            "▰▰▱",
        ] {
            assert_eq!(parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn an_unknown_owner_is_not_another_owner() {
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        assert!(owners_agree(a, a));
        assert!(owners_agree(a, Uuid::nil()));
        assert!(owners_agree(Uuid::nil(), b));
        assert!(!owners_agree(a, b));
    }

    #[test]
    fn hit_points_stay_within_the_maximum() {
        assert_eq!(parse("[LBA] [-5/100]").map(|a| a.hp), Some(0.0));
        assert_eq!(parse("[LBA] [150/100]").map(|a| a.hp), Some(100.0));
    }
}
