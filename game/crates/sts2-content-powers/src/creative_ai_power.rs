// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for CreativeAiPower {
    fn before_hand_draw(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player != Owner.Player) return;`
        if cx.owner_of(me) != Some(player) {
            return Ok(());
        }
        let mut i = 0;
        while i < cx.power(me).amount {
            let pool: Vec<CardId> = CardFactory::character_cards(cx.g, player).into_iter().filter(|c| c.def().ty == CardType::Power).collect();
            let card_model = CardFactory::get_distinct_for_combat(cx.g, player, &pool, 1, Stream::CombatCardGeneration).first().copied();
            if let Some(c) = card_model {
                CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
            }
            i += 1;
        }
        Ok(())
    }
}}

impl PowerBehavior for CreativeAiPower {}
