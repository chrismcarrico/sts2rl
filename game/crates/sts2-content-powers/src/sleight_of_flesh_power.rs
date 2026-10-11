// PORT-STATUS: stub
//! `SleightOfFleshPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SleightOfFleshPower.cs`
//
// Hooks overridden in C#: AfterPowerAmountChanged
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SleightOfFleshPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => Array.Empty<DynamicVar>();
//     public override async Task AfterPowerAmountChanged(PlayerChoiceContext choiceContext, PowerModel power, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         if (!(amount == 0m) && power.GetTypeForAmount(amount) == PowerType.Debuff && power.Owner.IsEnemy && applier == Owner && !(power is ITemporaryPower))
//         {
//             Flash();
//             await CreatureCmd.Damage(choiceContext, power.Owner, Amount, ValueProp.Unpowered, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SleightOfFleshPower;

impl Hooks<PowerRef> for SleightOfFleshPower {}

impl PowerBehavior for SleightOfFleshPower {
    fn ported(&self) -> bool {
        false
    }
}
