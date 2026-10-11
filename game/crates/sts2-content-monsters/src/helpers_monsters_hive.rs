//! Helpers shared by the `monsters-hive` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::monsters::{bowlbug_rock, slumbering_beetle, tunneler};

/// `BowlbugRock.DizzyMove` as a registered stun move (`CreatureCmd.Stun(Creature, DizzyMove)`).
pub const BOWLBUG_ROCK_DIZZY_MOVE: &str = "BowlbugRock.DizzyMove";
/// `Tunneler.StillDizzyMove` as a registered stun move (used by `BurrowedPower`).
pub const TUNNELER_STILL_DIZZY_MOVE: &str = "Tunneler.StillDizzyMove";
/// `SlumberingBeetle.WakeUpMove` as a registered stun move (used by `SlumberPower`).
pub const SLUMBERING_BEETLE_WAKE_UP_MOVE: &str = "SlumberingBeetle.WakeUpMove";

/// Extra registrations (custom stun moves, ...).
pub fn register(r: &mut Registry) {
    r.stun_move(BOWLBUG_ROCK_DIZZY_MOVE, bowlbug_rock::dizzy_move);
    r.stun_move(TUNNELER_STILL_DIZZY_MOVE, tunneler::still_dizzy_move);
    r.stun_move(SLUMBERING_BEETLE_WAKE_UP_MOVE, slumbering_beetle::wake_up_move);
}

/// `Creature.SlotName` (only names listed in the encounter's `Slots` survive in the engine).
pub fn slot_name(g: &Game, c: CreatureId) -> Option<&'static str> {
    let slot = g.creature(c).slot;
    if slot < 0 {
        return None;
    }
    g.combat().encounter.map(|e| e.def().slots[slot as usize])
}

/// `DamageCmd.Attack(damage).WithHitCount(hits).FromMonster(this).Execute(null)`
pub fn attack(cx: &mut Cx, me: CreatureId, damage: i32, hits: i32) -> R {
    DamageCmd::attack(Dec::from_i32(damage)).with_hit_count(hits).from_monster(me).execute(cx)?;
    Ok(())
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
    // `decimal maxHp = Creature.MaxHp`: integral throughout, so plain integer arithmetic.
    let mut max_hp: i32 = cx.creature(me).max_hp;
    if max_hp % 2 == 1 {
        max_hp += 1;
    }
    // `ScaleHpForMultiplayer` is the identity for one player.
    let others: Vec<CreatureId> = cx.teammates_of(me).into_iter().filter(|&c| c != me).collect();
    while others.iter().any(|&c| cx.creature(c).max_hp == max_hp) {
        max_hp += 2;
        if max_hp > cx.asc(def.max_hp) {
            max_hp = cx.asc(def.min_hp);
        }
    }
    CreatureCmd::set_max_and_current_hp(cx, me, Dec::from_i32(max_hp))?;
    PowerCmd::apply(cx, PowerId::ReattachPower, me, dec!(25), Some(me), None)?;
    Ok(())
}

fn writhe_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(WRITHE_DAMAGE), WRITHE_REPEAT)
}

fn bulk_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(BULK_DAMAGE), 1)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(BULK_STRENGTH), Some(me), None)?;
    Ok(())
}

fn constrict_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(CONSTRICT_DAMAGE), 1)?;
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
