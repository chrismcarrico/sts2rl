// PORT-STATUS: stub
//! `SpiritOfAshPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SpiritOfAshPower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SpiritOfAshPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromKeyword(CardKeyword.Ethereal),
//         HoverTipFactory.Static(StaticHoverTip.Block)
//     });
//     public override async Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner.Player && cardPlay.Card.Keywords.Contains(CardKeyword.Ethereal))
//         {
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SpiritOfAshPower;

impl Hooks<PowerRef> for SpiritOfAshPower {}

impl PowerBehavior for SpiritOfAshPower {
    fn ported(&self) -> bool {
        false
    }
}
