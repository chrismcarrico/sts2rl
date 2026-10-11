// PORT-STATUS: stub
//! `HauntPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HauntPower.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HauntPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card is Soul && cardPlay.Card.Owner.Creature == Owner)
//         {
//             IReadOnlyList<Creature> hittableEnemies = CombatState.HittableEnemies;
//             if (hittableEnemies.Count != 0)
//             {
//                 Creature item = Owner.Player.RunState.Rng.CombatTargets.NextItem(hittableEnemies);
//                 await CreatureCmd.Damage(choiceContext, new _003C_003Ez__ReadOnlySingleElementList<Creature>(item), Amount, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HauntPower;

impl Hooks<PowerRef> for HauntPower {}

impl PowerBehavior for HauntPower {
    fn ported(&self) -> bool {
        false
    }
}
