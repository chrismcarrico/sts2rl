// PORT-STATUS: done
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

/// `IsValidPhase(phase)`: `(uint)(phase - 2) <= 2u`, i.e. AutoPrePlay, Play or AutoPostPlay.
fn is_valid_phase(phase: TurnPhase) -> bool {
    matches!(phase, TurnPhase::AutoPrePlay | TurnPhase::Play | TurnPhase::AutoPostPlay)
}

hooks! { impl Hooks<RelicRef> for UnceasingTop {
    fn after_hand_emptied(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner && IsValidPhase(player.PlayerCombatState.Phase))`
        if player == cx.owner(_me) && is_valid_phase(cx.combat().phase) {
            CardPileCmd::draw_one(cx, player)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for UnceasingTop {}
