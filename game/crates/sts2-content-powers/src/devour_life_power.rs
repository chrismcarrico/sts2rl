// PORT-STATUS: stub
//! `DevourLifePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DevourLifePower.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DevourLifePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromCard<Soul>(),
//         HoverTipFactory.Static(StaticHoverTip.SummonStatic)
//     });
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card is Soul && cardPlay.Card.Owner.Creature == Owner)
//         {
//             await OstyCmd.Summon(choiceContext, cardPlay.Card.Owner, Amount, this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DevourLifePower;

impl Hooks<PowerRef> for DevourLifePower {}

impl PowerBehavior for DevourLifePower {
    fn ported(&self) -> bool {
        false
    }
}
