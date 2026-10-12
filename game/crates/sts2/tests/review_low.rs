//! Regression tests for the LOW findings of the engine review (`port/review/core-*.md`).
//! Most of these states cannot be reached by current content, so several tests drive the
//! engine directly.
#![allow(unused_imports)]

use sts2::core::api::{add_potion_silently, Action, Context, SandboxCombat, SandboxSpec, Sim};
use sts2::core::dotnet::Dec;
use sts2::core::exec::{ChoiceItem, SelectKind};
use sts2::core::gen::{CardId, CharacterId, EnchantmentId, EventId, MonsterId, OrbId, PotionId, PowerId, RelicId};
use sts2::core::state::{CardUid, CreatureId};

fn sandbox(seed: &str, character: CharacterId, deck: &[(CardId, u8)], relics: &[RelicId]) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new(seed, character);
    spec.deck = Some(deck.to_vec());
    spec.relics = Some(relics.to_vec());
    Sim::sandbox(&spec)
}

/// `OrbQueue.BeforeTurnEnd` iterates `Orbs.ToList()` and triggers each orb object, queued or not:
/// an orb removed by an earlier trigger of the same loop still fires its passive.
#[test]
fn orb_removed_during_the_orb_loop_still_fires_its_passive() {
    use sts2::core::orbs;
    let mut sim = sandbox("ORBLOOP", CharacterId::Defect, &[(CardId::StrikeDefect, 0); 5], &[]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    sim.with_cx(|cx| {
        orbs::channel(cx, OrbId::FrostOrb)?;
        orbs::channel(cx, OrbId::GlassOrb)
    });
    let enemy = sim.g.combat().enemies[0];
    let hp = sim.g.creature(enemy).hp;
    let snapshot = sim.g.combat().orbs.clone();
    // Both orbs leave the queue after the snapshot was taken (what `RemoveSlots` or an evoke
    // from inside an earlier orb's trigger would do).
    sim.g.combat_mut().orbs.clear();
    sim.with_cx(|cx| orbs::trigger_snapshot(cx, &snapshot, false));
    assert_eq!(sim.g.creature(CreatureId::PLAYER).block, 2, "Frost passive");
    assert_eq!(sim.g.creature(enemy).hp, hp - 4, "Glass passive");
    assert!(sim.g.combat().orbs.is_empty());
    assert!(sim.g.combat().detached_orb.is_none());
}

/// `CombatManager.StartTurn` passes the `creaturesStartingTurn` list it captured at its top to
/// `Hook.AfterSideTurnStart`: a creature that joined the side later in `StartTurn` is not a
/// participant, so its Plating does not tick this turn.
#[test]
fn after_side_turn_start_uses_the_start_turn_snapshot() {
    use sts2::core::cmd::power;
    use sts2::core::combat;
    use sts2::core::types::CombatSide;
    let mut sim = sandbox("PARTICIPANTS", CharacterId::Ironclad, &[(CardId::StrikeIronclad, 0); 5], &[]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy, MonsterId::BigDummy]));
    let (old, joined) = (sim.g.combat().enemies[0], sim.g.combat().enemies[1]);
    sim.with_cx(|cx| {
        power::apply(cx, PowerId::PlatingPower, old, Dec::from_i32(5), None, None)?;
        power::apply(cx, PowerId::PlatingPower, joined, Dec::from_i32(5), None, None)?;
        // The enemy side's second turn; `joined` was added after the snapshot was taken.
        cx.combat_mut().side = CombatSide::Enemy;
        cx.combat_mut().round = 2;
        combat::rest_of_start_turn(cx, &[old])
    });
    assert_eq!(sim.g.power_amount(old, PowerId::PlatingPower), 4);
    assert_eq!(sim.g.power_amount(joined, PowerId::PlatingPower), 5);
}
