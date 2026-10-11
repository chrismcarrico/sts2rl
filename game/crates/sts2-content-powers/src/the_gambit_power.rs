// PORT-STATUS: stub
//! `TheGambitPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TheGambitPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TheGambitPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? _, CardModel? __)
//     {
//         if (target == Owner && props.IsPoweredAttack() && result.UnblockedDamage > 0)
//         {
//             await PowerCmd.Remove(this);
//             Flash();
//             await CreatureCmd.Kill(Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheGambitPower;

impl Hooks<PowerRef> for TheGambitPower {}

impl PowerBehavior for TheGambitPower {
    fn ported(&self) -> bool {
        false
    }
}
