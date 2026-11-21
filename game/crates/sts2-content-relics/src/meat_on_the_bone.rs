// PORT-STATUS: done
//! `MeatOnTheBone` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MeatOnTheBone.cs`
//
// Hooks overridden in C#: BeforeCombatStart, AfterCurrentHpChanged, AfterCombatVictoryEarly
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MeatOnTheBone : RelicModel
// {
//     private const string _hpThresholdKey = "HpThreshold";
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("HpThreshold", 50m),
//         new HealVar(12m)
//     });
//     public override Task BeforeCombatStart()
//     {
//         if (WillHealOnCombatFinished())
//         {
//             Status = RelicStatus.Active;
//         }
//         return Task.CompletedTask;
//     }
//     public override Task AfterCurrentHpChanged(Creature creature, decimal delta)
//     {
//         if (creature != Owner.Creature)
//         {
//             return Task.CompletedTask;
//         }
//         if (!CombatManager.Instance.IsInProgress)
//         {
//             return Task.CompletedTask;
//         }
//         Status = (WillHealOnCombatFinished() ? RelicStatus.Active : RelicStatus.Normal);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCombatVictoryEarly(CombatRoom _)
//     {
//         if (!Owner.Creature.IsDead)
//         {
//             Creature creature = Owner.Creature;
//             if (WillHealOnCombatFinished())
//             {
//                 Status = RelicStatus.Normal;
//                 await CreatureCmd.Heal(creature, DynamicVars.Heal.BaseValue);
//             }
//         }
//     }
//     private bool WillHealOnCombatFinished()
//     {
//         Creature creature = Owner.Creature;
//         int num = (int)((decimal)creature.MaxHp * (DynamicVars["HpThreshold"].BaseValue / 100m));
//         return creature.CurrentHp <= num;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MeatOnTheBone;

// DROPPED(BeforeCombatStart), DROPPED(AfterCurrentHpChanged): Status only.

/// `WillHealOnCombatFinished()`
fn will_heal_on_combat_finished(g: &Game, me: RelicRef) -> bool {
    let creature = g.creature(g.owner_creature(me));
    let num = (Dec::from_i32(creature.max_hp) * (g.relic_var(RelicId::MeatOnTheBone, Var::HpThreshold) / dec!(100))).trunc_i32();
    creature.hp <= num
}

hooks! { impl Hooks<RelicRef> for MeatOnTheBone {
    fn after_combat_victory_early(&self, cx: &mut Cx, _me: RelicRef, _room: &RoomInfo) -> R {
        if !cx.is_dead(cx.owner_creature(_me)) {
            let creature = cx.owner_creature(_me);
            if will_heal_on_combat_finished(cx.g, _me) {
                let heal = cx.relic_var(RelicId::MeatOnTheBone, Var::Heal);
                CreatureCmd::heal(cx, creature, heal)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for MeatOnTheBone {}
