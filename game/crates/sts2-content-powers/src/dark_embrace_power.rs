// PORT-STATUS: stub
//! `DarkEmbracePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DarkEmbracePower.cs`
//
// Hooks overridden in C#: AfterCardExhausted, AfterSideTurnEnd
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DarkEmbracePower : PowerModel
// {
//     private class Data
//     {
//         public int etherealCount;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task AfterCardExhausted(PlayerChoiceContext choiceContext, CardModel card, bool causedByEthereal)
//     {
//         if (card.Owner.Creature == Owner)
//         {
//             if (causedByEthereal)
//             {
//                 GetInternalData<Data>().etherealCount++;
//             }
//             else
//             {
//                 await CardPileCmd.Draw(choiceContext, Amount, Owner.Player);
//             }
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             Data data = GetInternalData<Data>();
//             await CardPileCmd.Draw(choiceContext, Amount * data.etherealCount, Owner.Player);
//             data.etherealCount = 0;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DarkEmbracePower;

impl Hooks<PowerRef> for DarkEmbracePower {}

impl PowerBehavior for DarkEmbracePower {
    fn ported(&self) -> bool {
        false
    }
}
