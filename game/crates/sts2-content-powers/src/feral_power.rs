// PORT-STATUS: done
//! `FeralPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FeralPower.cs`
//
// Hooks overridden in C#: ModifyCardPlayResultPileTypeAndPosition, AfterModifyingCardPlayResultPileOrPosition, AfterSideTurnStart
// Other overrides: Type, StackType, DisplayAmount, InitInternalData, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FeralPower : PowerModel
// {
//     private class Data
//     {
//         public int zeroCostAttacksPlayed;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => Math.Max(0, Amount - GetInternalData<Data>().zeroCostAttacksPlayed);
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         SetZeroCostAttacksPlayed(CombatManager.Instance.History.Entries.OfType<CardPlayStartedEntry>().Count((CardPlayStartedEntry e) => e.CardPlay.Card.Type == CardType.Attack && e.CardPlay.Card.Owner.Creature == Owner && e.CardPlay.Resources.EnergyValue == 0 && e.HappenedThisTurn(CombatState)));
//         return Task.CompletedTask;
//     }
//     public override (PileType, CardPilePosition) ModifyCardPlayResultPileTypeAndPosition(CardModel card, bool isAutoPlay, ResourceInfo resources, PileType pileType, CardPilePosition position)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return (pileType, position);
//         }
//         if (card.Type != CardType.Attack)
//         {
//             return (pileType, position);
//         }
//         if (resources.EnergyValue > 0)
//         {
//             return (pileType, position);
//         }
//         if (GetInternalData<Data>().zeroCostAttacksPlayed >= Amount)
//         {
//             return (pileType, position);
//         }
//         return (PileType.Hand, CardPilePosition.Top);
//     }
//     public override Task AfterModifyingCardPlayResultPileOrPosition(CardModel card, PileType pileType, CardPilePosition position)
//     {
//         Flash();
//         SetZeroCostAttacksPlayed(GetInternalData<Data>().zeroCostAttacksPlayed + 1);
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         SetZeroCostAttacksPlayed(0);
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     private void SetZeroCostAttacksPlayed(int value)
//     {
//         GetInternalData<Data>().zeroCostAttacksPlayed = value;
//         InvokeDisplayAmountChanged();
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FeralPower;

/// `Data.zeroCostAttacksPlayed`
const ZERO_COST_ATTACKS_PLAYED: usize = 0;

hooks! { impl Hooks<PowerRef> for FeralPower {
    fn modify_card_play_result_pile_type_and_position(&self, g: &Game, me: PowerRef, card: CardUid, _is_auto_play: bool, resources: &ResourceInfo,
                                                      pile: PileType, position: CardPilePosition) -> (PileType, CardPilePosition) {
        // MP: `if (card.Owner.Creature != Owner)`
        if g.owner_creature(card) != me.owner {
            return (pile, position);
        }
        if g.card(card).ty() != CardType::Attack {
            return (pile, position);
        }
        if resources.energy_value > 0 {
            return (pile, position);
        }
        if g.power(me).data[ZERO_COST_ATTACKS_PLAYED] >= g.power(me).amount {
            return (pile, position);
        }
        (PileType::Hand, CardPilePosition::Top)
    }

    fn after_modifying_card_play_result_pile_or_position(&self, cx: &mut Cx, me: PowerRef, _card: CardUid, _pile: PileType, _position: CardPilePosition) -> R {
        cx.power_mut(me).data[ZERO_COST_ATTACKS_PLAYED] += 1;
        Ok(())
    }

    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        cx.power_mut(me).data[ZERO_COST_ATTACKS_PLAYED] = 0;
        Ok(())
    }
}}

impl PowerBehavior for FeralPower {
    fn after_applied(&self, cx: &mut Cx, me: PowerRef, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        let g: &Game = cx.g;
        let count = g
            .card_plays_started()
            // MP: `e.CardPlay.Card.Owner.Creature == Owner`
            .filter(|(e, play)| {
                g.card(play.card).ty() == CardType::Attack && g.owner_creature(play.card) == me.owner && play.resources.energy_value == 0 && e.happened_this_turn(g)
            })
            .count() as i32;
        cx.power_mut(me).data[ZERO_COST_ATTACKS_PLAYED] = count;
        Ok(())
    }

    fn display_amount(&self, g: &Game, me: PowerRef) -> i32 {
        (g.power(me).amount - g.power(me).data[ZERO_COST_ATTACKS_PLAYED]).max(0)
    }
}
