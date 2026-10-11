// PORT-STATUS: stub
//! `StampedePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/StampedePower.cs`
//
// Hooks overridden in C#: AfterAutoPostPlayPhaseEntered
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class StampedePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterAutoPostPlayPhaseEntered(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner.Player)
//         {
//             return;
//         }
//         CardPile hand = PileType.Hand.GetPile(Owner.Player);
//         for (int i = 0; i < Amount; i++)
//         {
//             List<CardModel> items = hand.Cards.Where((CardModel c) => c.Type == CardType.Attack && !c.Keywords.Contains(CardKeyword.Unplayable)).ToList();
//             CardModel cardModel = Owner.Player.RunState.Rng.Shuffle.NextItem(items);
//             if (cardModel != null)
//             {
//                 await CardCmd.AutoPlay(choiceContext, cardModel, null);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StampedePower;

impl Hooks<PowerRef> for StampedePower {}

impl PowerBehavior for StampedePower {
    fn ported(&self) -> bool {
        false
    }
}
