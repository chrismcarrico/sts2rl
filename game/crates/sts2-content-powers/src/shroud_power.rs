// PORT-STATUS: stub
//! `ShroudPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ShroudPower.cs`
//
// Hooks overridden in C#: AfterPowerAmountChanged
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ShroudPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     public override async Task AfterPowerAmountChanged(PlayerChoiceContext choiceContext, PowerModel power, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         if (applier == Owner && power is DoomPower)
//         {
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ShroudPower;

impl Hooks<PowerRef> for ShroudPower {}

impl PowerBehavior for ShroudPower {
    fn ported(&self) -> bool {
        false
    }
}
