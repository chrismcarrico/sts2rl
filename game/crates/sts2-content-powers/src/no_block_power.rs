// PORT-STATUS: stub
//! `NoBlockPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/NoBlockPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd, ModifyBlockMultiplicative
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class NoBlockPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
//     public override decimal ModifyBlockMultiplicative(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         if (props.HasFlag(ValueProp.Unpowered))
//         {
//             return 1m;
//         }
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         return 0m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NoBlockPower;

impl Hooks<PowerRef> for NoBlockPower {}

impl PowerBehavior for NoBlockPower {
    fn ported(&self) -> bool {
        false
    }
}
