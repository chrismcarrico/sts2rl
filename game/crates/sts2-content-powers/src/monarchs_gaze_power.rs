// PORT-STATUS: stub
//! `MonarchsGazePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MonarchsGazePower.cs`
//
// Hooks overridden in C#: AfterDamageGiven
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class MonarchsGazePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterDamageGiven(PlayerChoiceContext choiceContext, Creature? dealer, DamageResult _, ValueProp props, Creature target, CardModel? cardSource)
//     {
//         if (dealer == Owner && props.IsPoweredAttack())
//         {
//             await PowerCmd.Apply<MonarchsGazeStrengthDownPower>(choiceContext, target, Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MonarchsGazePower;

impl Hooks<PowerRef> for MonarchsGazePower {}

impl PowerBehavior for MonarchsGazePower {
    fn ported(&self) -> bool {
        false
    }
}
