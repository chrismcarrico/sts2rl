// PORT-STATUS: blocked
//! `RupturePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RupturePower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterDamageReceived, AfterCardPlayed
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RupturePower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> playedCards = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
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
//         if (CombatState.CurrentSide != Owner.Side)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().playedCards.Add(cardPlay.Card, 0);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && result.UnblockedDamage > 0 && CombatState.CurrentSide == Owner.Side)
//         {
//             if (cardSource == null || !GetInternalData<Data>().playedCards.ContainsKey(cardSource))
//             {
//                 await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, Amount, Owner, null);
//             }
//             else
//             {
//                 GetInternalData<Data>().playedCards[cardSource] += Amount;
//             }
//         }
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature == Owner && GetInternalData<Data>().playedCards.Remove(cardPlay.Card, out var value))
//         {
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, value, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RupturePower;

// BLOCKED(core): power-keyed-card-map. `Data.playedCards` is a `Dictionary<CardModel, int>` holding one
// entry per card play in flight (plays nest through auto-play, so the size is unbounded). A power has
// four `i32` slots and one remembered card, which cannot hold it.
//
// Until then this behaves as if the dictionary were always empty: Strength is applied at the moment of
// the HP loss instead of being accumulated and applied in `AfterCardPlayed` of the card that caused it.

hooks! { impl Hooks<PowerRef> for RupturePower {
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, _play: &CardPlay) -> R {
        if cx.player_creature() != me.owner {
            return Ok(());
        }
        if cx.combat().side != cx.creature(me.owner).side {
            return Ok(());
        }
        // BLOCKED(core): power-keyed-card-map. `playedCards.Add(cardPlay.Card, 0)`
        Ok(())
    }

    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, result: &DamageResult, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if target == me.owner && result.unblocked_damage > 0 && cx.combat().side == cx.creature(me.owner).side {
            // BLOCKED(core): power-keyed-card-map. C#: only when `cardSource == null || !playedCards.ContainsKey(cardSource)`,
            // else `playedCards[cardSource] += Amount`.
            let amount = Dec::from_i32(cx.power(me).amount);
            PowerCmd::apply(cx, PowerId::StrengthPower, me.owner, amount, Some(me.owner), None)?;
        }
        Ok(())
    }

    fn after_card_played(&self, _cx: &mut Cx, _me: PowerRef, _play: &CardPlay) -> R {
        // BLOCKED(core): power-keyed-card-map. `if (card.Owner.Creature == Owner && playedCards.Remove(card, out value))
        // await PowerCmd.Apply<StrengthPower>(ctx, Owner, value, Owner, null)` (note: applies even when value is 0).
        Ok(())
    }
}}

impl PowerBehavior for RupturePower {
    fn ported(&self) -> bool {
        false
    }
}
