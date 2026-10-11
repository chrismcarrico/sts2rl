// PORT-STATUS: stub
//! `DoubleDamagePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DoubleDamagePower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DoubleDamagePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (dealer != Owner && !Owner.Pets.Contains(dealer))
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         return 2m;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DoubleDamagePower;

impl Hooks<PowerRef> for DoubleDamagePower {}

impl PowerBehavior for DoubleDamagePower {
    fn ported(&self) -> bool {
        false
    }
}
