// PORT-STATUS: stub
//! `ThornsPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ThornsPower.cs`
//
// Hooks overridden in C#: BeforeDamageReceived
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ThornsPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeDamageReceived(PlayerChoiceContext choiceContext, Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && dealer != null && (props.IsPoweredAttack() || cardSource is Omnislice))
//         {
//             Flash();
//             await CreatureCmd.Damage(choiceContext, dealer, Amount, ValueProp.Unpowered | ValueProp.SkipHurtAnim, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ThornsPower;

impl Hooks<PowerRef> for ThornsPower {}

impl PowerBehavior for ThornsPower {
    fn ported(&self) -> bool {
        false
    }
}
