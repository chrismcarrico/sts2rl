// PORT-STATUS: stub
//! `ImbalancedPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ImbalancedPower.cs`
//
// Hooks overridden in C#: AfterDamageGiven
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ImbalancedPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterDamageGiven(PlayerChoiceContext choiceContext, Creature? dealer, DamageResult result, ValueProp props, Creature target, CardModel? cardSource)
//     {
//         if (dealer == Owner && result.WasFullyBlocked)
//         {
//             Flash();
//             if (!(Owner.Monster is BowlbugRock bowlbugRock))
//             {
//                 await CreatureCmd.Stun(Owner);
//             }
//             else
//             {
//                 bowlbugRock.IsOffBalance = true;
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ImbalancedPower;

impl Hooks<PowerRef> for ImbalancedPower {}

impl PowerBehavior for ImbalancedPower {
    fn ported(&self) -> bool {
        false
    }
}
