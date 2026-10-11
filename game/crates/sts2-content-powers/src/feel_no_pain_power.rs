// PORT-STATUS: stub
//! `FeelNoPainPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FeelNoPainPower.cs`
//
// Hooks overridden in C#: AfterCardExhausted
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FeelNoPainPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterCardExhausted(PlayerChoiceContext choiceContext, CardModel card, bool _)
//     {
//         if (card.Owner.Creature == Owner)
//         {
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FeelNoPainPower;

impl Hooks<PowerRef> for FeelNoPainPower {}

impl PowerBehavior for FeelNoPainPower {
    fn ported(&self) -> bool {
        false
    }
}
