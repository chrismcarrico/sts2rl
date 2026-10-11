// PORT-STATUS: stub
//! `Bellows` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Bellows.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Bellows : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (Owner.PlayerCombatState.TurnNumber > 1)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         CardCmd.Upgrade(PileType.Hand.GetPile(Owner).Cards, CardPreviewStyle.HorizontalLayout);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Bellows;

impl Hooks<RelicRef> for Bellows {}

impl RelicBehavior for Bellows {
    fn ported(&self) -> bool {
        false
    }
}
