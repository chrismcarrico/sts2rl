// PORT-STATUS: done
//! `VoidFormPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/VoidFormPower.cs`
//
// Hooks overridden in C#: BeforePowerAmountChanged, TryModifyEnergyCostInCombatLate, TryModifyStarCost, AfterCardPlayed, BeforeSideTurnStart
// Other overrides: Type, StackType, InitInternalData, BeforeApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class VoidFormPower : PowerModel
// {
//     private class Data
//     {
//         public int cardsPlayedThisTurn;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforePowerAmountChanged(PowerModel power, decimal amount, Creature target, Creature? applier, CardModel? cardSource)
//     {
//         if (power != this)
//         {
//             return Task.CompletedTask;
//         }
//         HideTemporaryZeroCostVisual();
//         return Task.CompletedTask;
//     }
//     public override Task BeforeApplied(Creature target, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         HideTemporaryZeroCostVisual();
//         return Task.CompletedTask;
//     }
//     public override bool TryModifyEnergyCostInCombatLate(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (ShouldSkip(card))
//         {
//             return false;
//         }
//         modifiedCost = 0m;
//         return true;
//     }
//     public override bool TryModifyStarCost(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (ShouldSkip(card))
//         {
//             return false;
//         }
//         modifiedCost = 0m;
//         return true;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature == Owner && cardPlay != null && !cardPlay.IsAutoPlay && cardPlay.IsLastInSeries)
//         {
//             GetInternalData<Data>().cardsPlayedThisTurn++;
//         }
//         return Task.CompletedTask;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().cardsPlayedThisTurn = 0;
//         return Task.CompletedTask;
//     }
//     private bool ShouldSkip(CardModel card)
//     {
//         bool flag = card.Owner.Creature != Owner;
//         bool flag2 = flag;
//         if (!flag2)
//         {
//             bool flag3;
//             switch (card.Pile?.Type)
//             {
//             case PileType.Hand:
//             case PileType.Play:
//                 flag3 = true;
//                 break;
//             default:
//                 flag3 = false;
//                 break;
//             }
//             flag2 = !flag3;
//         }
//         if (!flag2)
//         {
//             return GetInternalData<Data>().cardsPlayedThisTurn >= Amount;
//         }
//         return true;
//     }
//     private void HideTemporaryZeroCostVisual()
//     {
//         GetInternalData<Data>().cardsPlayedThisTurn = 999999999;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `Data.cardsPlayedThisTurn`
const CARDS_PLAYED_THIS_TURN: usize = 0;

pub struct VoidFormPower;

/// `ShouldSkip(card)`
fn should_skip(g: &Game, me: PowerRef, card: CardUid) -> bool {
    // MP: `bool flag = card.Owner.Creature != Owner;`
    if g.owner_creature(card) != me.owner {
        return true;
    }
    if !matches!(g.card(card).pile, PileType::Hand | PileType::Play) {
        return true;
    }
    g.power(me).data[CARDS_PLAYED_THIS_TURN] >= g.power(me).amount
}

/// `HideTemporaryZeroCostVisual()`. Despite the name this is gameplay state: nothing is free for
/// the rest of the turn in which the power is applied or stacked.
fn hide_temporary_zero_cost_visual(g: &mut Game, me: PowerRef) {
    g.power_mut(me).data[CARDS_PLAYED_THIS_TURN] = 999999999;
}

hooks! { impl Hooks<PowerRef> for VoidFormPower {
    fn before_power_amount_changed(&self, cx: &mut Cx, me: PowerRef, power: PowerRef, _amount: Dec, _target: CreatureId, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if power != me {
            return Ok(());
        }
        hide_temporary_zero_cost_visual(cx.g, me);
        Ok(())
    }
    fn try_modify_energy_cost_in_combat_late(&self, g: &Game, me: PowerRef, card: CardUid, _original_cost: Dec) -> Option<Dec> {
        if should_skip(g, me, card) {
            return None;
        }
        Some(Dec::ZERO)
    }
    fn try_modify_star_cost(&self, g: &Game, me: PowerRef, card: CardUid, _original_cost: Dec) -> Option<Dec> {
        if should_skip(g, me, card) {
            return None;
        }
        Some(Dec::ZERO)
    }
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner.Creature == Owner && !cardPlay.IsAutoPlay && cardPlay.IsLastInSeries`
        if cx.owner_creature(play.card) == me.owner && !play.is_auto_play && play.is_last_in_series() {
            cx.power_mut(me).data[CARDS_PLAYED_THIS_TURN] += 1;
        }
        Ok(())
    }
    fn before_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        cx.power_mut(me).data[CARDS_PLAYED_THIS_TURN] = 0;
        Ok(())
    }
}}

impl PowerBehavior for VoidFormPower {
    fn before_applied(&self, cx: &mut Cx, me: PowerRef, _target: CreatureId, _amount: Dec, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        hide_temporary_zero_cost_visual(cx.g, me);
        Ok(())
    }
}
