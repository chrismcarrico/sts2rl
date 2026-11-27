// PORT-STATUS: done
//! `Pocketwatch` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Pocketwatch.cs`
//
// Hooks overridden in C#: AfterCardPlayed, ModifyHandDraw, AfterModifyingHandDraw, BeforeSideTurnStart, AfterSideTurnStart, AfterCombatEnd
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Pocketwatch : RelicModel
// {
//     private const string _cardThresholdKey = "CardThreshold";
//     private int _cardsPlayedThisTurn;
//     private int _cardsPlayedLastTurn;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool ShowCounter => CombatManager.Instance.IsInProgress;
//     public override int DisplayAmount => _cardsPlayedThisTurn;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("CardThreshold", 3m),
//         new CardsVar(3)
//     });
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (!CombatManager.Instance.IsInProgress)
//         {
//             return Task.CompletedTask;
//         }
//         _cardsPlayedThisTurn++;
//         RefreshCounter();
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner)
//         {
//             return count;
//         }
//         if (Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             return count;
//         }
//         if ((decimal)_cardsPlayedLastTurn > DynamicVars["CardThreshold"].BaseValue)
//         {
//             return count;
//         }
//         return count + DynamicVars.Cards.BaseValue;
//     }
//     public override Task AfterModifyingHandDraw()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         _cardsPlayedLastTurn = _cardsPlayedThisTurn;
//         _cardsPlayedThisTurn = 0;
//         return Task.CompletedTask;
//     }
//     public override Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         RefreshCounter();
//         return Task.CompletedTask;
//     }
//     private void RefreshCounter()
//     {
//         Status = (((decimal)_cardsPlayedThisTurn <= DynamicVars["CardThreshold"].BaseValue) ? RelicStatus.Active : RelicStatus.Normal);
//         InvokeDisplayAmountChanged();
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         _cardsPlayedThisTurn = 0;
//         _cardsPlayedLastTurn = 0;
//         Status = RelicStatus.Normal;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Pocketwatch;

/// `_cardsPlayedThisTurn`
const CARDS_PLAYED_THIS_TURN: usize = 0;
/// `_cardsPlayedLastTurn`
const CARDS_PLAYED_LAST_TURN: usize = 1;
// DROPPED(AfterModifyingHandDraw): Flash only.
// DROPPED(AfterSideTurnStart): `RefreshCounter()` sets the status only.

hooks! { impl Hooks<RelicRef> for Pocketwatch {
    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner) return;`
        if cx.card(play.card).owner != cx.owner(me) {
            return Ok(());
        }
        if !hook::in_progress(cx.g) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[CARDS_PLAYED_THIS_TURN] += 1;
        Ok(())
    }

    fn modify_hand_draw(&self, g: &Game, me: RelicRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner) return ...;`
        if player != g.owner(me) {
            return count;
        }
        if g.combat().turn_number == 1 {
            return count;
        }
        if Dec::from_i32(g.relic(me).unwrap().state[CARDS_PLAYED_LAST_TURN]) > g.relic_var(RelicId::Pocketwatch, Var::CardThreshold) {
            return count;
        }
        count + g.relic_var(RelicId::Pocketwatch, Var::Cards)
    }

    fn before_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        let r = cx.relic_mut(me).unwrap();
        r.state[CARDS_PLAYED_LAST_TURN] = r.state[CARDS_PLAYED_THIS_TURN];
        r.state[CARDS_PLAYED_THIS_TURN] = 0;
        Ok(())
    }

    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        let r = cx.relic_mut(me).unwrap();
        r.state[CARDS_PLAYED_THIS_TURN] = 0;
        r.state[CARDS_PLAYED_LAST_TURN] = 0;
        Ok(())
    }
}}

impl RelicBehavior for Pocketwatch {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        if !hook::in_progress(g) {
            return None;
        }
        Some(g.relic(me).unwrap().state[CARDS_PLAYED_THIS_TURN])
    }
}
