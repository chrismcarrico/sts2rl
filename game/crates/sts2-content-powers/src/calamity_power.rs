// PORT-STATUS: done
//! `CalamityPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CalamityPower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CalamityPower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> amountsForPlayedCards = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Type != CardType.Attack)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().amountsForPlayedCards.Add(cardPlay.Card, Amount);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (!GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var _))
//         {
//             return;
//         }
//         List<CardModel> list = CardFactory.GetForCombat(Owner.Player, from c in Owner.Player.Character.CardPool.GetUnlockedCards(Owner.Player.UnlockState, Owner.Player.RunState.CardMultiplayerConstraint)
//             where c.Type == CardType.Attack
//             select c, Amount, Owner.Player.RunState.Rng.CombatCardGeneration).ToList();
//         foreach (CardModel item in list)
//         {
//             await CardPileCmd.AddGeneratedCardToCombat(item, PileType.Hand, Owner.Player);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

// `Data.amountsForPlayedCards` (a `Dictionary<CardModel, int>`) is `cards`.

pub struct CalamityPower;

hooks! { impl Hooks<PowerRef> for CalamityPower {
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner.Creature != Owner) return;`
        if cx.owner_creature(play.card) != me.owner {
            return Ok(());
        }
        if cx.card(play.card).ty() != CardType::Attack {
            return Ok(());
        }
        // `Dictionary.Add` throws on a duplicate key.
        assert!(!cx.power(me).cards.iter().any(|(c, _)| *c == play.card), "An item with the same key has already been added.");
        let amount = cx.power(me).amount;
        cx.power_mut(me).cards.push((play.card, amount));
        Ok(())
    }
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        let Some(i) = cx.power(me).cards.iter().position(|(k, _)| *k == play.card) else { return Ok(()) };
        cx.power_mut(me).cards.remove(i);
        // `Owner.Player`: only cards whose owner's creature is `Owner` were remembered, so it is a player.
        let player = cx.player_of(me.owner).expect("Owner.Player");
        let pool: Vec<CardId> = CardFactory::character_cards(cx.g, player).into_iter().filter(|c| c.def().ty == CardType::Attack).collect();
        // The current `Amount`, not the value remembered for the card.
        let count = cx.power(me).amount.max(0) as usize;
        let list = CardFactory::get_for_combat(cx.g, player, &pool, count, Stream::CombatCardGeneration);
        for item in list {
            CardPileCmd::add_generated_card_to_combat(cx, item, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for CalamityPower {}
