// PORT-STATUS: stub
//! `BlackHolePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BlackHolePower.cs`
//
// Hooks overridden in C#: AfterCardPlayed, AfterStarsGained
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BlackHolePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Resources.StarsSpent > 0 && cardPlay.Card.Owner == Owner.Player && cardPlay.IsLastInSeries)
//         {
//             await DealDamageToAllEnemies();
//         }
//     }
//     public override async Task AfterStarsGained(int amount, Player gainer)
//     {
//         if (amount > 0 && gainer == Owner.Player)
//         {
//             await DealDamageToAllEnemies();
//         }
//     }
//     private async Task DealDamageToAllEnemies()
//     {
//         Flash();
//         await CreatureCmd.Damage(new BlockingPlayerChoiceContext(), CombatState.HittableEnemies, Amount, ValueProp.Unpowered, Owner, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BlackHolePower;

impl Hooks<PowerRef> for BlackHolePower {}

impl PowerBehavior for BlackHolePower {
    fn ported(&self) -> bool {
        false
    }
}
