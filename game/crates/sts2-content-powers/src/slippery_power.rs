// PORT-STATUS: stub
//! `SlipperyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SlipperyPower.cs`
//
// Hooks overridden in C#: ModifyHpLostAfterOsty, AfterDamageReceived
// Other overrides: Type, StackType, ShouldScaleInMultiplayer, GetScaledAmountForMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SlipperyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     public override decimal ModifyHpLostAfterOsty(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return amount;
//         }
//         if (amount < 1m)
//         {
//             return amount;
//         }
//         return 1m;
//     }
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && result.UnblockedDamage >= 1)
//         {
//             Flash();
//             await PowerCmd.Decrement(this);
//         }
//     }
//     public override decimal GetScaledAmountForMultiplayer(ICombatState combatState, Creature? applier, decimal amount, Creature target, CardModel? cardSource)
//     {
//         return amount * (decimal)combatState.Players.Count;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SlipperyPower;

impl Hooks<PowerRef> for SlipperyPower {}

impl PowerBehavior for SlipperyPower {
    fn ported(&self) -> bool {
        false
    }
}
