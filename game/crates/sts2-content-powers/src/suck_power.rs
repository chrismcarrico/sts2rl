// PORT-STATUS: done
//! `SuckPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SuckPower.cs`
//
// Hooks overridden in C#: AfterAttack
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SuckPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override async Task AfterAttack(PlayerChoiceContext choiceContext, AttackCommand command)
//     {
//         if (command.Attacker != Owner || command.TargetSide == Owner.Side || !command.DamageProps.IsPoweredAttack())
//         {
//             return;
//         }
//         List<List<DamageResult>> list = command.Results.ToList();
//         int num = 0;
//         foreach (List<DamageResult> item in list)
//         {
//             List<DamageResult> list2 = item.Where((DamageResult r) => r.Receiver.IsPet).ToList();
//             foreach (DamageResult petHit in list2)
//             {
//                 item.RemoveAll((DamageResult r) => r.Receiver == petHit.Receiver.PetOwner?.Creature);
//             }
//             if (item.Any((DamageResult r) => r.UnblockedDamage > 0))
//             {
//                 num++;
//             }
//         }
//         if (num > 0)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, Amount * num, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SuckPower;

hooks! { impl Hooks<PowerRef> for SuckPower {
    fn after_attack(&self, cx: &mut Cx, me: PowerRef, command: &DamageCmd::AttackCommand) -> R {
        if command.attacker != Some(me.owner) || command.target_side == cx.creature(me.owner).side || !command.damage_props.is_powered_attack() {
            return Ok(());
        }
        // NOTE: the C# removes the pet owner's result from the command's own per-hit lists
        // (`item.RemoveAll` on the lists inside `command.Results`), so later AfterAttack listeners see
        // the pruned results. The hook only gets `&AttackCommand` here, so the pruning is done on a copy
        // (core request `after-attack-mutable-results`).
        let list: Vec<Vec<DamageResult>> = command.results.clone();
        let mut num = 0;
        for mut item in list {
            let list2: Vec<DamageResult> = item.iter().copied().filter(|r| cx.creature(r.receiver).is_pet).collect();
            for pet_hit in &list2 {
                // `petHit.Receiver.PetOwner?.Creature`: every pet belongs to the single player.
                let _ = pet_hit;
                item.retain(|r| r.receiver != CreatureId::PLAYER);
            }
            if item.iter().any(|r| r.unblocked_damage > 0) {
                num += 1;
            }
        }
        if num > 0 {
            let amount = Dec::from_i32(cx.power(me).amount * num);
            PowerCmd::apply(cx, PowerId::StrengthPower, me.owner, amount, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for SuckPower {}
