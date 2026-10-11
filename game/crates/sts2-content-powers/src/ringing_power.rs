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

use crate::helpers_powers_shared::{all_cards, clear_afflictions, has_affliction};

pub struct RingingPower;

hooks! { impl Hooks<PowerRef> for RingingPower {
    fn after_card_entered_combat(&self, cx: &mut Cx, me: PowerRef, card: CardUid) -> R {
        if cx.creature(me.owner).is_player && cx.card(card).afflict.is_none() {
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
        if g.player_creature() != me.owner {
            return true;
        }
        if !has_affliction(g, card, AfflictionId::Ringing) {
            return true;
        }
        // e.CardPlay.Card.Owner.Creature == Owner: always true here (the owner is the player).
        !g.card_plays_started().any(|(e, _)| e.happened_this_turn(g))
    }
}}

impl PowerBehavior for RingingPower {
    fn after_applied(&self, cx: &mut Cx, me: PowerRef, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        // `Owner.Player.PlayerCombatState.AllCards` (throws in C# when the owner is not a player).
        if cx.creature(me.owner).is_player {
            for c in all_cards(cx.g) {
                if cx.card(c).afflict.is_none() {
                    CardCmd::afflict(cx, AfflictionId::Ringing, c, Dec::ONE)?;
                }
            }
        }
        Ok(())
    }

    fn after_removed(&self, cx: &mut Cx, _me: PowerRef, old_owner: CreatureId) -> R {
        // oldOwner.Player?.PlayerCombatState?.AllCards ?? empty
        if cx.creature(old_owner).is_player {
            clear_afflictions(cx.g, AfflictionId::Ringing);
        }
        Ok(())
    }
}
