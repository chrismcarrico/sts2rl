// PORT-STATUS: done
//! `PainfulStabsPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PainfulStabsPower.cs`
//
// Hooks overridden in C#: ShouldCreatureBeRemovedFromCombatAfterDeath, AfterAttack
// Other overrides: Type, StackType, ShouldPowerBeRemovedAfterOwnerDeath
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PainfulStabsPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Wound>();
//     public override bool ShouldPowerBeRemovedAfterOwnerDeath()
//     {
//         return false;
//     }
//     public override bool ShouldCreatureBeRemovedFromCombatAfterDeath(Creature creature)
//     {
//         return creature != Owner;
//     }
//     public override async Task AfterAttack(PlayerChoiceContext choiceContext, AttackCommand command)
//     {
//         if (command.Attacker != Owner || command.TargetSide == Owner.Side || !command.DamageProps.IsPoweredAttack())
//         {
//             return;
//         }
//         List<DamageResult> list = command.Results.SelectMany((List<DamageResult> r) => r).ToList();
//         if (!list.Any((DamageResult r) => r.UnblockedDamage > 0))
//         {
//             return;
//         }
//         Dictionary<Creature, List<DamageResult>> damageResultsByCreature = new Dictionary<Creature, List<DamageResult>>();
//         foreach (DamageResult item in list)
//         {
//             if (item.Receiver.IsPlayer)
//             {
//                 if (!damageResultsByCreature.ContainsKey(item.Receiver))
//                 {
//                     damageResultsByCreature.Add(item.Receiver, new List<DamageResult>());
//                 }
//                 damageResultsByCreature[item.Receiver].Add(item);
//             }
//         }
//         bool anyWoundApplied = false;
//         foreach (Creature key in damageResultsByCreature.Keys)
//         {
//             int num = damageResultsByCreature[key].Count((DamageResult r) => r.UnblockedDamage > 0);
//             anyWoundApplied |= num > 0;
//             await CardPileCmd.AddToCombatAndPreview<Wound>(key, PileType.Discard, Amount * num, null);
//         }
//         if (anyWoundApplied)
//         {
//             Flash();
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PainfulStabsPower;

hooks! { impl Hooks<PowerRef> for PainfulStabsPower {
    fn should_creature_be_removed_from_combat_after_death(&self, _g: &Game, me: PowerRef, creature: CreatureId) -> bool {
        creature != me.owner
    }

    fn after_attack(&self, cx: &mut Cx, me: PowerRef, command: &mut DamageCmd::AttackCommand) -> R {
        if command.attacker != Some(me.owner) || command.target_side == cx.creature(me.owner).side || !command.damage_props.is_powered_attack() {
            return Ok(());
        }
        let list: Vec<DamageResult> = command.all_results().cloned().collect();
        if !list.iter().any(|r| r.unblocked_damage > 0) {
            return Ok(());
        }
        // Dictionary<Creature, List<DamageResult>> in insertion order.
        let mut damage_results_by_creature: Vec<(CreatureId, Vec<DamageResult>)> = Vec::new();
        for item in &list {
            if cx.creature(item.receiver).is_player {
                if !damage_results_by_creature.iter().any(|(c, _)| *c == item.receiver) {
                    damage_results_by_creature.push((item.receiver, Vec::new()));
                }
                let entry = damage_results_by_creature.iter_mut().find(|(c, _)| *c == item.receiver).expect("entry");
                entry.1.push(item.clone());
            }
        }
        for (key, results) in &damage_results_by_creature {
            let num = results.iter().filter(|r| r.unblocked_damage > 0).count() as i32;
            let amount = cx.power(me).amount;
            // MP: `AddToCombatAndPreview<Wound>(key, ...)`: the wounds go to each hit player.
            let p = cx.player_of(*key).expect("a player receiver");
            CardPileCmd::add_to_combat_and_preview(cx, p, CardId::Wound, PileType::Discard, amount * num, false, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for PainfulStabsPower {
    fn should_power_be_removed_after_owner_death(&self, _g: &Game, _me: PowerRef) -> bool {
        false
    }
}
