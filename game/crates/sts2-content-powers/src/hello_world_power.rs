// PORT-STATUS: done
//! `HelloWorldPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HelloWorldPower.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HelloWorldPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner.Player && AmountOnTurnStart >= 1)
//         {
//             Flash();
//             IEnumerable<CardModel> distinctForCombat = CardFactory.GetDistinctForCombat(Owner.Player, from c in Owner.Player.Character.CardPool.GetUnlockedCards(Owner.Player.UnlockState, Owner.Player.RunState.CardMultiplayerConstraint)
//                 where c.Rarity == CardRarity.Common
//                 select c, AmountOnTurnStart, Owner.Player.RunState.Rng.CombatCardGeneration);
//             await CardPileCmd.AddGeneratedCardsToCombat(distinctForCombat, PileType.Hand, Owner.Player);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HelloWorldPower;

hooks! { impl Hooks<PowerRef> for HelloWorldPower {
    fn before_hand_draw(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        let amount_on_turn_start = cx.power(me).amount_on_turn_start;
        // MP: `if (player == Owner.Player && AmountOnTurnStart >= 1)`
        if cx.player_of(me.owner) == Some(player) && amount_on_turn_start >= 1 {
            let pool: Vec<CardId> =
                CardFactory::character_cards(cx.g, player).into_iter().filter(|c| c.def().rarity == CardRarity::Common).collect();
            let distinct_for_combat = CardFactory::get_distinct_for_combat(cx.g, player, &pool, amount_on_turn_start as usize, Stream::CombatCardGeneration);
            CardPileCmd::add_generated_cards_to_combat(cx, &distinct_for_combat, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for HelloWorldPower {}
