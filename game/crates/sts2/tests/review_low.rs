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
