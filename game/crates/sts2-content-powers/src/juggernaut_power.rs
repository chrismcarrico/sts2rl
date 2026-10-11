// PORT-STATUS: stub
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

impl Hooks<PowerRef> for JuggernautPower {}

impl PowerBehavior for JuggernautPower {
    fn ported(&self) -> bool {
        false
    }
}
