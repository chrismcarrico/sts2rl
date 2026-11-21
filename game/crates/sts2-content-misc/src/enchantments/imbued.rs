// PORT-STATUS: done
//! `Imbued` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Imbued.cs`
//
// Hooks overridden in C#: AfterAutoPrePlayPhaseEntered
// Other overrides: ShouldStartAtBottomOfDrawPile, ShowAmount, CanEnchantCardType
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Imbued : EnchantmentModel
// {
//     public override bool ShouldStartAtBottomOfDrawPile => true;
//     public override bool ShowAmount => false;
//     public override bool CanEnchantCardType(CardType cardType)
//     {
//         return cardType == CardType.Skill;
//     }
//     public override async Task AfterAutoPrePlayPhaseEntered(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Card.Owner && player.PlayerCombatState.TurnNumber <= 1)
//         {
//             await CardCmd.AutoPlay(choiceContext, Card, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Imbued;

hooks! { impl Hooks<CardUid> for Imbued {
    fn after_auto_pre_play_phase_entered(&self, cx: &mut Cx, me: CardUid, player: PlayerId) -> R {
        // MP: `if (player == Card.Owner && player.PlayerCombatState.TurnNumber <= 1)`
        // MP-APPROX: `PlayerCombatState.TurnNumber` is per player in C#; the engine keeps one turn number for the fight.
        if player == cx.card(me).owner && cx.combat().turn_number <= 1 {
            CardCmd::auto_play(cx, me, None, AutoPlayType::Default, false)?;
        }
        Ok(())
    }
}}

impl EnchantmentBehavior for Imbued {
    fn should_start_at_bottom_of_draw_pile(&self) -> bool {
        true
    }

    fn can_enchant_card_type(&self, ty: CardType) -> bool {
        ty == CardType::Skill
    }
}
