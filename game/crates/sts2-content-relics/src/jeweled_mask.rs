// PORT-STATUS: stub
//! `JeweledMask` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/JeweledMask.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class JeweledMask : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             IReadOnlyList<CardModel> cards = PileType.Draw.GetPile(player).Cards;
//             List<CardModel> list = cards.Where((CardModel c) => c.Type == CardType.Power).ToList();
//             if (list.Count != 0)
//             {
//                 CardModel cardModel = player.RunState.Rng.CombatCardSelection.NextItem(list);
//                 Flash();
//                 cardModel.SetToFreeThisTurn();
//                 await CardPileCmd.Add(cardModel, PileType.Hand);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct JeweledMask;

impl Hooks<RelicRef> for JeweledMask {}

impl RelicBehavior for JeweledMask {
    fn ported(&self) -> bool {
        false
    }
}
