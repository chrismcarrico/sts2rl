// PORT-STATUS: done
//! `SpectrumShiftPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SpectrumShiftPower.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SpectrumShiftPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner.Player)
//         {
//             List<CardModel> cards = CardFactory.GetDistinctForCombat(player, ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(player.UnlockState, player.RunState.CardMultiplayerConstraint), Amount, player.RunState.Rng.CombatCardGeneration).ToList();
//             await CardPileCmd.AddGeneratedCardsToCombat(cards, PileType.Hand, Owner.Player);
//             Flash();
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SpectrumShiftPower;

hooks! { impl Hooks<PowerRef> for SpectrumShiftPower {
    fn before_hand_draw(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player)`
        if cx.player_of(me.owner) == Some(player) {
            let n = cx.power(me).amount.max(0) as usize;
            // MP: `GetUnlockedCards(.., CardMultiplayerConstraint)`: multiplayer-only cards in co-op.
            let pool = CardFactory::unlocked_cards_for(cx.g, CardPoolId::ColorlessCardPool);
            let cards = CardFactory::get_distinct_for_combat(cx.g, player, &pool, n, Stream::CombatCardGeneration);
            CardPileCmd::add_generated_cards_to_combat(cx, &cards, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for SpectrumShiftPower {}
