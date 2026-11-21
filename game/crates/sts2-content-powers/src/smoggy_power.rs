// PORT-STATUS: done
//! `SmoggyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SmoggyPower.cs`
//
// Hooks overridden in C#: AfterCardPlayed, AfterCardEnteredCombat, AfterSideTurnEnd, ShouldPlay
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SmoggyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature != Owner || cardPlay.Card.Type != CardType.Skill)
//         {
//             return;
//         }
//         Flash();
//         IEnumerable<CardModel> allCards = Owner.Player.PlayerCombatState.AllCards;
//         foreach (CardModel item in allCards)
//         {
//             if (item.Type == CardType.Skill && item.Affliction == null)
//             {
//                 await CardCmd.Afflict<Smog>(item, 1m);
//             }
//         }
//     }
//     public override async Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card.Owner == Owner.Player && card.Affliction == null && card.Type == CardType.Skill && CombatManager.Instance.History.CardPlaysStarted.Any((CardPlayStartedEntry e) => e.HappenedThisTurn(CombatState) && e.CardPlay.Card.Type == CardType.Skill && e.CardPlay.Card.Owner.Creature == Owner))
//         {
//             await CardCmd.Afflict<Smog>(card, 1m);
//         }
//     }
//     public override Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         IEnumerable<CardModel> enumerable = Owner.Player?.PlayerCombatState?.AllCards ?? Array.Empty<CardModel>();
//         foreach (CardModel item in enumerable)
//         {
//             if (item.Affliction is Smog)
//             {
//                 CardCmd.ClearAffliction(item);
//             }
//         }
//         return Task.CompletedTask;
//     }
//     public override bool ShouldPlay(CardModel card, AutoPlayType _)
//     {
//         if (card.Owner != Owner.Player)
//         {
//             return true;
//         }
//         return !(card.Affliction is Smog);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_powers_shared::{clear_afflictions, has_affliction};

pub struct SmoggyPower;

hooks! { impl Hooks<PowerRef> for SmoggyPower {
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner.Creature != Owner || ...) return;`
        if cx.owner_creature(play.card) != me.owner || cx.card(play.card).ty() != CardType::Skill {
            return Ok(());
        }
        // `Owner.Player.PlayerCombatState.AllCards`
        let p = cx.card(play.card).owner;
        for c in cx.g.combat_cards_of(p) {
            if cx.card(c).ty() == CardType::Skill && cx.card(c).afflict.is_none() {
                CardCmd::afflict(cx, AfflictionId::Smog, c, Dec::ONE)?;
            }
        }
        Ok(())
    }

    fn after_card_entered_combat(&self, cx: &mut Cx, me: PowerRef, card: CardUid) -> R {
        // MP: `card.Owner == Owner.Player && ... e.CardPlay.Card.Owner.Creature == Owner`
        if cx.player_of(me.owner) == Some(cx.card(card).owner)
            && cx.card(card).afflict.is_none()
            && cx.card(card).ty() == CardType::Skill
            && cx.card_plays_started().any(|(e, p)| e.happened_this_turn(cx.g) && cx.card(p.card).ty() == CardType::Skill && cx.owner_creature(p.card) == me.owner)
        {
            CardCmd::afflict(cx, AfflictionId::Smog, card, Dec::ONE)?;
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        // Owner.Player?.PlayerCombatState?.AllCards ?? empty
        if let Some(p) = cx.player_of(me.owner) {
            clear_afflictions(cx.g, p, AfflictionId::Smog);
        }
        Ok(())
    }

    fn should_play(&self, g: &Game, me: PowerRef, card: CardUid, _auto_play_type: AutoPlayType) -> bool {
        // MP: `if (card.Owner != Owner.Player) return true;`
        if g.player_of(me.owner) != Some(g.card(card).owner) {
            return true;
        }
        !has_affliction(g, card, AfflictionId::Smog)
    }
}}

impl PowerBehavior for SmoggyPower {}
