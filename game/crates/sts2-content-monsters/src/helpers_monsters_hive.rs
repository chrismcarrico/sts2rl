//! Helpers shared by the `monsters-hive` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::monsters::{bowlbug_rock, slumbering_beetle, tunneler};

use sts2_core::shared::hive::{BOWLBUG_ROCK_DIZZY_MOVE, SLUMBERING_BEETLE_WAKE_UP_MOVE, TUNNELER_STILL_DIZZY_MOVE};

/// Extra registrations (custom stun moves, ...).
pub fn register(r: &mut Registry) {
    r.stun_move(BOWLBUG_ROCK_DIZZY_MOVE, bowlbug_rock::dizzy_move);
    r.stun_move(TUNNELER_STILL_DIZZY_MOVE, tunneler::still_dizzy_move);
    r.stun_move(SLUMBERING_BEETLE_WAKE_UP_MOVE, slumbering_beetle::wake_up_move);
}

// ------------------------------------------------------------------ DecimillipedeSegment (abstract base)

/// `DecimillipedeSegment._starterMoveIdx` (set by the encounter).
pub const SEGMENT_STARTER_MOVE_IDX: usize = 0;

const WRITHE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 6, 5);
const WRITHE_REPEAT: i32 = 2;
const CONSTRICT_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 9, 8);
const BULK_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 7, 6);
const BULK_STRENGTH: i32 = 2;

fn segment_build(b: &mut GraphBuilder, starter: i32) {
    let writhe = b.mv("WRITHE_MOVE", writhe_move, vec![Intent::MultiAttack(WRITHE_DAMAGE.into(), WRITHE_REPEAT.into())]);
    let bulk = b.mv("BULK_MOVE", bulk_move, vec![Intent::SingleAttack(BULK_DAMAGE.into()), Intent::Buff]);
    let constrict = b.mv("CONSTRICT_MOVE", constrict_move, vec![Intent::SingleAttack(CONSTRICT_DAMAGE.into()), Intent::Debuff]);
    // `DeadState`: `ReattachPower.AfterDeath` looks it up by id.
    let dead = b.mv("DEAD_MOVE", dead_move, vec![]);
    let reattach = b.mv("REATTACH_MOVE", reattach_move, vec![Intent::Heal]);
    b.must_perform_once(reattach);
    b.follow(constrict, bulk);
    b.follow(bulk, writhe);
    b.follow(writhe, constrict);
    let rand = b.random("RAND");
    b.follow(dead, reattach);
    b.follow(reattach, rand);
    b.branch(rand, writhe, MoveRepeatType::CannotRepeat, 1.0);
    b.branch(rand, bulk, MoveRepeatType::CannotRepeat, 1.0);
    b.branch(rand, constrict, MoveRepeatType::CannotRepeat, 1.0);
    b.initial(match starter {
        0 => writhe,
        1 => bulk,
        _ => constrict,
    });
}

/// `DecimillipedeSegment.GenerateMoveStateMachine()`
pub fn segment_graph(g: &Game, me: CreatureId) -> &'static MoveGraph {
    match g.monster(me).state[SEGMENT_STARTER_MOVE_IDX] % 3 {
        0 => graph!(|b| { segment_build(b, 0) }),
        1 => graph!(|b| { segment_build(b, 1) }),
        _ => graph!(|b| { segment_build(b, 2) }),
    }
}

/// `DecimillipedeSegment.AfterAddedToRoom()`
pub fn segment_after_added_to_room(cx: &mut Cx, me: CreatureId) -> R {
    let def = cx.monster(me).id.def();
    let mut max_hp = Dec::from_i32(cx.creature(me).max_hp);
    if max_hp % dec!(2) == dec!(1) {
        max_hp += Dec::ONE;
    }
    // MP-APPROX: `ScaleHpForMultiplayer` (the base `DecimillipedeSegment` C# is not in a header):
    // taken as scaling the bounds the HP wraps between (`MaxInitialHp` / `MinInitialHp`), which the
    // spawn HP was scaled from.
    let hi = crate::helpers_monsters_misc::scale_hp(cx.g, Dec::from_i32(cx.asc(def.max_hp)));
    let lo = crate::helpers_monsters_misc::scale_hp(cx.g, Dec::from_i32(cx.asc(def.min_hp)));
    let others: Vec<CreatureId> = cx.teammates_of(me).into_iter().filter(|&c| c != me).collect();
    while others.iter().any(|&c| Dec::from_i32(cx.creature(c).max_hp) == max_hp) {
        max_hp += dec!(2);
        if max_hp > hi {
            max_hp = lo;
        }
    }
    CreatureCmd::set_max_and_current_hp(cx, me, max_hp)?;
    PowerCmd::apply(cx, PowerId::ReattachPower, me, dec!(25), Some(me), None)?;
    Ok(())
}

fn writhe_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    monster::multi_attack(cx, me, cx.asc(WRITHE_DAMAGE), WRITHE_REPEAT)
}

fn bulk_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    monster::multi_attack(cx, me, cx.asc(BULK_DAMAGE), 1)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(BULK_STRENGTH), Some(me), None)?;
    Ok(())
}

fn constrict_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    monster::multi_attack(cx, me, cx.asc(CONSTRICT_DAMAGE), 1)?;
    PowerCmd::apply_all(cx, PowerId::WeakPower, targets, Dec::ONE, Some(me), None)?;
    Ok(())
}

fn dead_move(_cx: &mut Cx, _me: CreatureId, _targets: &[CreatureId]) -> R {
    Ok(())
}

fn reattach_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    let power = cx.get_power(me, PowerId::ReattachPower).expect("ReattachPower");
    shared::reattach::do_reattach(cx, power)
}
