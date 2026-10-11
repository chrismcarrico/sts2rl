// PORT-STATUS: stub
//! `GamblingChip` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/GamblingChip.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class GamblingChip : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             List<CardModel> list = (await CardSelectCmd.FromHandForDiscard(choiceContext, Owner, new CardSelectorPrefs(SelectionScreenPrompt, 0, 999999999), null, this)).ToList();
//             if (list.Count != 0)
//             {
//                 await CardCmd.DiscardAndDraw(choiceContext, list, list.Count);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GamblingChip;

impl Hooks<RelicRef> for GamblingChip {}

impl RelicBehavior for GamblingChip {
    fn ported(&self) -> bool {
        false
    }
}
