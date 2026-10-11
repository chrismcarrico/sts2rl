// PORT-STATUS: stub
//! `PaperCutsPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PaperCutsPower.cs`
//
// Hooks overridden in C#: AfterDamageGiven
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PaperCutsPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterDamageGiven(PlayerChoiceContext choiceContext, Creature? dealer, DamageResult result, ValueProp props, Creature target, CardModel? cardSource)
//     {
//         if (dealer == Owner && target.IsPlayer && props.IsPoweredAttack() && result.UnblockedDamage > 0)
//         {
//             await CreatureCmd.LoseMaxHp(choiceContext, target, Amount, isFromCard: false);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaperCutsPower;

impl Hooks<PowerRef> for PaperCutsPower {}

impl PowerBehavior for PaperCutsPower {
    fn ported(&self) -> bool {
        false
    }
}
