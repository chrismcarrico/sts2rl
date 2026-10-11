// PORT-STATUS: stub
//! `UnceasingTop` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/UnceasingTop.cs`
//
// Hooks overridden in C#: AfterHandEmptied
// Other overrides: FlashSfx, Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class UnceasingTop : RelicModel
// {
//     public override string FlashSfx => "event:/sfx/ui/relic_activate_draw";
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override async Task AfterHandEmptied(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner && IsValidPhase(player.PlayerCombatState.Phase))
//         {
//             Flash();
//             await CardPileCmd.Draw(choiceContext, player);
//         }
//     }
//     private static bool IsValidPhase(PlayerTurnPhase phase)
//     {
//         if ((uint)(phase - 2) <= 2u)
//         {
//             return true;
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct UnceasingTop;

impl Hooks<RelicRef> for UnceasingTop {}

impl RelicBehavior for UnceasingTop {
    fn ported(&self) -> bool {
        false
    }
}
