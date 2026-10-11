// PORT-STATUS: stub
//! `SneakyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SneakyPower.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SneakyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature != Owner && cardPlay.Card.Type == CardType.Attack)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null, fast: true);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SneakyPower;

impl Hooks<PowerRef> for SneakyPower {}

impl PowerBehavior for SneakyPower {
    fn ported(&self) -> bool {
        false
    }
}
