// PORT-STATUS: done
//! `ChainsOfBindingPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ChainsOfBindingPower.cs`
//
// Hooks overridden in C#: AfterCardDrawn, BeforeCardPlayed, ShouldPlay, BeforeSideTurnEnd
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ChainsOfBindingPower : PowerModel
// {
//     private class Data
//     {
//         public bool boundCardPlayed;
//     }
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromAffliction<Bound>();
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card.Owner == Owner.Player && CombatState.CurrentSide == Owner.Side && ModelDb.Affliction<Bound>().CanAfflict(card))
//         {
//             int num = CombatManager.Instance.History.Entries.OfType<CardAfflictedEntry>().Count((CardAfflictedEntry e) => e.HappenedThisTurn(CombatState) && e.Actor == Owner && e.Affliction is Bound);
//             if (num < Amount)
//             {
//                 await CardCmd.AfflictAndPreview<Bound>(new _003C_003Ez__ReadOnlySingleElementList<CardModel>(card), Amount, CardPreviewStyle.None);
//             }
//         }
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         CardModel card = cardPlay.Card;
//         if (card.IsDupe)
//         {
//             return Task.CompletedTask;
//         }
//         if (card.Owner.Creature != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (!(card.Affliction is Bound))
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().boundCardPlayed = true;
//         return Task.CompletedTask;
//     }
//     public override bool ShouldPlay(CardModel card, AutoPlayType autoPlayType)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return true;
//         }
//         if (!(card.Affliction is Bound))
//         {
//             return true;
//         }
//         return !GetInternalData<Data>().boundCardPlayed;
//     }
//     public override Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().boundCardPlayed = false;
//         IEnumerable<CardModel> enumerable = Owner.Player?.PlayerCombatState?.AllCards ?? Array.Empty<CardModel>();
//         foreach (CardModel item in enumerable)
//         {
//             if (item.Affliction is Bound)
//             {
//                 CardCmd.ClearAffliction(item);
//             }
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: history entries are filtered by the power owner.

use crate::helpers_powers_shared::{clear_afflictions, has_affliction};

pub struct ChainsOfBindingPower;

/// `Data.boundCardPlayed`
const BOUND_CARD_PLAYED: usize = 0;

hooks! { impl Hooks<PowerRef> for ChainsOfBindingPower {
    fn after_card_drawn(&self, cx: &mut Cx, me: PowerRef, card: CardUid, _from_hand_draw: bool) -> R {
        // MP: `card.Owner == Owner.Player`
        if cx.player_of(me.owner) == Some(cx.card(card).owner) && cx.combat().side == cx.creature(me.owner).side && CardCmd::can_afflict(cx.g, AfflictionId::Bound, card) {
            let amount = cx.power(me).amount;
            let num = cx
                .history()
                .iter()
                .filter(|e| e.happened_this_turn(cx.g) && e.actor == Some(me.owner) && matches!(e.kind, HistoryKind::CardAfflicted { affliction: AfflictionId::Bound, .. }))
                .count() as i32;
            if num < amount {
                CardCmd::afflict_and_preview(cx, AfflictionId::Bound, &[card], Dec::from_i32(amount))?;
            }
        }
        Ok(())
    }

    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        let card = play.card;
        if cx.card(card).is_dupe {
            return Ok(());
        }
        // MP: `if (card.Owner.Creature != Owner) return;`
        if cx.owner_creature(card) != me.owner {
            return Ok(());
        }
        if !has_affliction(cx.g, card, AfflictionId::Bound) {
            return Ok(());
        }
        cx.power_mut(me).data[BOUND_CARD_PLAYED] = 1;
        Ok(())
    }

    fn should_play(&self, g: &Game, me: PowerRef, card: CardUid, _auto_play_type: AutoPlayType) -> bool {
        // MP: `if (card.Owner.Creature != Owner) return true;`
        if g.owner_creature(card) != me.owner {
            return true;
        }
        if !has_affliction(g, card, AfflictionId::Bound) {
            return true;
        }
        g.power(me).data[BOUND_CARD_PLAYED] == 0
    }

    fn before_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        cx.power_mut(me).data[BOUND_CARD_PLAYED] = 0;
        // Owner.Player?.PlayerCombatState?.AllCards ?? empty
        if let Some(p) = cx.player_of(me.owner) {
            clear_afflictions(cx.g, p, AfflictionId::Bound);
        }
        Ok(())
    }
}}

impl PowerBehavior for ChainsOfBindingPower {}
