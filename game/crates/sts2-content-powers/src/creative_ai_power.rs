// PORT-STATUS: stub
//! `CreativeAiPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CreativeAiPower.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CreativeAiPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player != Owner.Player)
//         {
//             return;
//         }
//         for (int i = 0; i < Amount; i++)
//         {
//             CardModel cardModel = CardFactory.GetDistinctForCombat(player, from c in player.Character.CardPool.GetUnlockedCards(player.UnlockState, player.RunState.CardMultiplayerConstraint)
//                 where c.Type == CardType.Power
//                 select c, 1, player.RunState.Rng.CombatCardGeneration).FirstOrDefault();
//             if (cardModel != null)
//             {
//                 await CardPileCmd.AddGeneratedCardToCombat(cardModel, PileType.Hand, Owner.Player);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CreativeAiPower;

impl Hooks<PowerRef> for CreativeAiPower {}

impl PowerBehavior for CreativeAiPower {
    fn ported(&self) -> bool {
        false
    }
}
