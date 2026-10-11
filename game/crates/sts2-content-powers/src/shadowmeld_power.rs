// PORT-STATUS: stub
//! `ShadowmeldPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ShadowmeldPower.cs`
//
// Hooks overridden in C#: ModifyBlockMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ShadowmeldPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override decimal ModifyBlockMultiplicative(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (Owner != target)
//         {
//             return 1m;
//         }
//         return (decimal)Math.Pow(2.0, Amount);
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ShadowmeldPower;

impl Hooks<PowerRef> for ShadowmeldPower {}

impl PowerBehavior for ShadowmeldPower {
    fn ported(&self) -> bool {
        false
    }
}
