// PORT-STATUS: done
//! `BrilliantScarf` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BrilliantScarf.cs`
//
// Hooks overridden in C#: TryModifyEnergyCostInCombatLate, TryModifyStarCost, BeforeSideTurnStart, AfterCardPlayed, AfterCombatEnd
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BrilliantScarf : RelicModel
// {
//     private int _cardsPlayedThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool ShowCounter
//     {
//         get
//         {
//             if (CombatManager.Instance.IsInProgress)
//             {
//                 return CardsPlayedThisTurn < DynamicVars.Cards.IntValue;
//             }
//             return false;
//         }
//     }
//     public override int DisplayAmount => CardsPlayedThisTurn;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(5));
//     private int CardsPlayedThisTurn
//     {
//         get
//         {
//             return _cardsPlayedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _cardsPlayedThisTurn = value;
//             UpdateDisplay();
//         }
//     }
//     private void UpdateDisplay()
//     {
//         int intValue = DynamicVars.Cards.IntValue;
//         Status = ((CardsPlayedThisTurn == intValue - 1) ? RelicStatus.Active : RelicStatus.Normal);
//         InvokeDisplayAmountChanged();
//     }
//     public override bool TryModifyEnergyCostInCombatLate(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (!ShouldModifyCost(card))
//         {
//             return false;
//         }
//         modifiedCost = 0m;
//         return true;
//     }
//     public override bool TryModifyStarCost(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (!ShouldModifyCost(card))
//         {
//             return false;
//         }
//         modifiedCost = 0m;
//         return true;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         CardsPlayedThisTurn = 0;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (!CombatManager.Instance.IsInProgress)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.IsAutoPlay)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         CardsPlayedThisTurn++;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         CardsPlayedThisTurn = 0;
//         return Task.CompletedTask;
//     }
//     private bool ShouldModifyCost(CardModel card)
//     {
//         if (!CombatManager.Instance.IsInProgress)
//         {
//             return false;
//         }
//         if (card.Owner.Creature != Owner.Creature)
//         {
//             return false;
//         }
//         if ((decimal)CardsPlayedThisTurn != DynamicVars.Cards.BaseValue - 1m)
//         {
//             return false;
//         }
//         bool flag;
//         switch (card.Pile?.Type)
//         {
//         case PileType.Hand:
//         case PileType.Play:
//             flag = true;
//             break;
//         default:
//             flag = false;
//             break;
//         }
//         if (!flag)
//         {
//             return false;
//         }
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BrilliantScarf;

/// `_cardsPlayedThisTurn`
const CARDS_PLAYED: usize = 0;

/// `ShouldModifyCost(card)`
fn should_modify_cost(g: &Game, me: RelicRef, card: CardUid) -> bool {
    if !hook::in_progress(g) {
        return false;
    }
    // MP: `if (card.Owner.Creature != Owner.Creature) return false;`
    if g.card(card).owner.creature() != g.owner_creature(me) {
        return false;
    }
    let played = g.relic(me).map_or(0, |r| r.state[CARDS_PLAYED]);
    if Dec::from_i32(played) != g.relic_var(RelicId::BrilliantScarf, Var::Cards) - Dec::ONE {
        return false;
    }
    matches!(g.card(card).pile, PileType::Hand | PileType::Play)
}

hooks! { impl Hooks<RelicRef> for BrilliantScarf {
    fn try_modify_energy_cost_in_combat_late(&self, g: &Game, me: RelicRef, card: CardUid, _original_cost: Dec) -> Option<Dec> {
        if !should_modify_cost(g, me, card) {
            return None;
        }
        Some(Dec::ZERO)
    }
    fn try_modify_star_cost(&self, g: &Game, me: RelicRef, card: CardUid, _original_cost: Dec) -> Option<Dec> {
        if !should_modify_cost(g, me, card) {
            return None;
        }
        Some(Dec::ZERO)
    }
    fn before_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        cx.relic_mut(me).expect("relic").state[CARDS_PLAYED] = 0;
        Ok(())
    }
    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        if !hook::in_progress(cx.g) {
            return Ok(());
        }
        if play.is_auto_play {
            return Ok(());
        }
        // MP: `if (cardPlay.Card.Owner != Owner) return;`
        if cx.card(play.card).owner != cx.owner(me) {
            return Ok(());
        }
        cx.relic_mut(me).expect("relic").state[CARDS_PLAYED] += 1;
        Ok(())
    }
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).expect("relic").state[CARDS_PLAYED] = 0;
        Ok(())
    }
}}

impl RelicBehavior for BrilliantScarf {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        let played = g.relic(me)?.state[CARDS_PLAYED];
        if hook::in_progress(g) && played < g.relic_var(RelicId::BrilliantScarf, Var::Cards).trunc_i32() {
            Some(played)
        } else {
            None
        }
    }
}
