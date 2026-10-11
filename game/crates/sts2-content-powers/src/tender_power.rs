// PORT-STATUS: stub
//! `TenderPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TenderPower.cs`
//
// Hooks overridden in C#: AfterCardPlayed, AfterSideTurnEnd
// Other overrides: Type, StackType, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TenderPower : PowerModel
// {
//     private int _cardsPlayedThisTurn;
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => CardsPlayedThisTurn;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<StrengthPower>(),
//         HoverTipFactory.FromPower<DexterityPower>()
//     });
//     private int CardsPlayedThisTurn
//     {
//         get
//         {
//             return _cardsPlayedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _cardsPlayedThisTurn = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner.Player)
//         {
//             CardsPlayedThisTurn++;
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, -1m, Applier, null, silent: true);
//             await PowerCmd.Apply<DexterityPower>(choiceContext, Owner, -1m, Applier, null, silent: true);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, CardsPlayedThisTurn, Applier, null, silent: true);
//             await PowerCmd.Apply<DexterityPower>(choiceContext, Owner, CardsPlayedThisTurn, Applier, null, silent: true);
//             CardsPlayedThisTurn = 0;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TenderPower;

impl Hooks<PowerRef> for TenderPower {}

impl PowerBehavior for TenderPower {
    fn ported(&self) -> bool {
        false
    }
}
