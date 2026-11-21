// PORT-STATUS: done
//! `RingingPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RingingPower.cs`
//
// Hooks overridden in C#: AfterCardEnteredCombat, AfterSideTurnEnd, ShouldPlay
// Other overrides: Type, StackType, AfterApplied, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RingingPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         IEnumerable<CardModel> allCards = Owner.Player.PlayerCombatState.AllCards;
//         foreach (CardModel item in allCards)
//         {
//             if (item.Affliction == null)
//             {
//                 await CardCmd.Afflict<Ringing>(item, 1m);
//             }
//         }
//     }
//     public override async Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card.Owner == Owner.Player && card.Affliction == null)
//         {
//             await CardCmd.Afflict<Ringing>(card, 1m);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             await PowerCmd.Remove(this);
//         }
//     }
//     public override Task AfterRemoved(Creature oldOwner)
//     {
//         IEnumerable<CardModel> enumerable = oldOwner.Player?.PlayerCombatState?.AllCards ?? Array.Empty<CardModel>();
//         foreach (CardModel item in enumerable)
//         {
//             if (item.Affliction is Ringing)
//             {
//                 CardCmd.ClearAffliction(item);
//             }
//         }
//         return Task.CompletedTask;
//     }
//     public override bool ShouldPlay(CardModel card, AutoPlayType _)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return true;
//         }
//         if (!(card.Affliction is Ringing))
//         {
//             return true;
//         }
//         return !CombatManager.Instance.History.CardPlaysStarted.Any((CardPlayStartedEntry e) => e.HappenedThisTurn(CombatState) && e.CardPlay.Card.Owner.Creature == Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_powers_shared::{clear_afflictions, has_affliction};

pub struct RingingPower;

hooks! { impl Hooks<PowerRef> for RingingPower {
    fn after_card_entered_combat(&self, cx: &mut Cx, me: PowerRef, card: CardUid) -> R {
        // MP: `if (card.Owner == Owner.Player && card.Affliction == null)`
        if cx.player_of(me.owner) == Some(cx.card(card).owner) && cx.card(card).afflict.is_none() {
            CardCmd::afflict(cx, AfflictionId::Ringing, card, Dec::ONE)?;
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }

    fn should_play(&self, g: &Game, me: PowerRef, card: CardUid, _auto_play_type: AutoPlayType) -> bool {
        // MP: `if (card.Owner.Creature != Owner) return true;`
        if g.owner_creature(card) != me.owner {
            return true;
        }
        if !has_affliction(g, card, AfflictionId::Ringing) {
            return true;
        }
        // MP: `e.CardPlay.Card.Owner.Creature == Owner`
        !g.card_plays_started().any(|(e, play)| e.happened_this_turn(g) && g.owner_creature(play.card) == me.owner)
    }
}}

impl PowerBehavior for RingingPower {
    fn after_applied(&self, cx: &mut Cx, me: PowerRef, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        // `Owner.Player.PlayerCombatState.AllCards` (throws in C# when the owner is not a player).
        if let Some(p) = cx.player_of(me.owner) {
            for c in cx.g.combat_cards_of(p) {
                if cx.card(c).afflict.is_none() {
                    CardCmd::afflict(cx, AfflictionId::Ringing, c, Dec::ONE)?;
                }
            }
        }
        Ok(())
    }

    fn after_removed(&self, cx: &mut Cx, _me: PowerRef, old_owner: CreatureId) -> R {
        // oldOwner.Player?.PlayerCombatState?.AllCards ?? empty
        if let Some(p) = cx.player_of(old_owner) {
            clear_afflictions(cx.g, p, AfflictionId::Ringing);
        }
        Ok(())
    }
}
