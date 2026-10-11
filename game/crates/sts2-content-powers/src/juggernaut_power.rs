// PORT-STATUS: done
//! `JuggernautPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/JuggernautPower.cs`
//
// Hooks overridden in C#: AfterBlockGained
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class JuggernautPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterBlockGained(Creature creature, decimal amount, ValueProp props, CardModel? cardSource)
//     {
//         if (!(amount <= 0m) && creature == Owner)
//         {
//             IReadOnlyList<Creature> hittableEnemies = CombatState.HittableEnemies;
//             if (hittableEnemies.Count != 0)
//             {
//                 Creature target = Owner.Player.RunState.Rng.CombatTargets.NextItem(hittableEnemies);
//                 Flash();
//                 await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), target, Amount, ValueProp.Unpowered, Owner, null);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct JuggernautPower;

hooks! { impl Hooks<PowerRef> for JuggernautPower {
    fn after_block_gained(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, amount: Dec, _props: ValueProp, _card_source: Option<CardUid>) -> R {
        if !(amount <= Dec::ZERO) && creature == me.owner {
            let hittable_enemies = cx.hittable_enemies();
            if !hittable_enemies.is_empty() {
                let target = cx.rng(Stream::CombatTargets).next_item(&hittable_enemies).expect("non-empty");
                let amount = Dec::from_i32(cx.power(me).amount);
                CreatureCmd::damage_one(cx, target, amount, ValueProp::UNPOWERED, Some(me.owner), None)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for JuggernautPower {}
