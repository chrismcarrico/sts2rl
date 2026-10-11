// PORT-STATUS: stub
//! `SlowPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SlowPower.cs`
//
// Hooks overridden in C#: AfterCardPlayed, ModifyDamageMultiplicative, AfterModifyingDamageAmount, AfterSideTurnStart
// Other overrides: Type, StackType, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SlowPower : PowerModel
// {
//     private const string _slowAmountKey = "SlowAmount";
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => DynamicVars["SlowAmount"].IntValue * 10;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("SlowAmount", 0m));
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         DynamicVars["SlowAmount"].BaseValue++;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         return 1m + 0.1m * DynamicVars["SlowAmount"].BaseValue;
//     }
//     public override Task AfterModifyingDamageAmount(CardModel? cardSource)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         DynamicVars["SlowAmount"].BaseValue = 0m;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SlowPower;

impl Hooks<PowerRef> for SlowPower {}

impl PowerBehavior for SlowPower {
    fn ported(&self) -> bool {
        false
    }
}
