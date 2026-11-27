// PORT-STATUS: done
//! `PaelsEye` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaelsEye.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterSideTurnStart, ShouldTakeExtraTurn, BeforeSideTurnEndEarly, AfterTakingExtraTurn, AfterCombatEnd
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaelsEye : RelicModel
// {
//     private bool _usedThisCombat;
//     private bool _wasOwnerPartOfLastPlayerTurn = true;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     private bool UsedThisCombat
//     {
//         get
//         {
//             return _usedThisCombat;
//         }
//         set
//         {
//             AssertMutable();
//             _usedThisCombat = value;
//         }
//     }
//     private bool WasOwnerPartOfLastPlayerTurn
//     {
//         get
//         {
//             return _wasOwnerPartOfLastPlayerTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _wasOwnerPartOfLastPlayerTurn = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public override Task AfterObtained()
//     {
//         WasOwnerPartOfLastPlayerTurn = CombatManager.Instance.IsPartOfPlayerTurn(Owner);
//         return Task.CompletedTask;
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (!CombatManager.Instance.IsInProgress)
//         {
//             return Task.CompletedTask;
//         }
//         if (UsedThisCombat)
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
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     public override Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (side != Owner.Creature.Side)
//         {
//             return Task.CompletedTask;
//         }
//         if (UsedThisCombat)
//         {
//             return Task.CompletedTask;
//         }
//         if (participants.Contains(Owner.Creature))
//         {
//             Status = RelicStatus.Active;
//             WasOwnerPartOfLastPlayerTurn = true;
//         }
//         else
//         {
//             Status = RelicStatus.Normal;
//             WasOwnerPartOfLastPlayerTurn = false;
//         }
//         return Task.CompletedTask;
//     }
//     public override bool ShouldTakeExtraTurn(Player player)
//     {
//         if (!UsedThisCombat && !AnyCardsPlayedThisTurn() && WasOwnerPartOfLastPlayerTurn)
//         {
//             return player == Owner;
//         }
//         return false;
//     }
//     public override async Task BeforeSideTurnEndEarly(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner.Creature) || UsedThisCombat || AnyCardsPlayedThisTurn() || !WasOwnerPartOfLastPlayerTurn)
//         {
//             return;
//         }
//         foreach (CardModel item in CardPile.GetCards(Owner, PileType.Hand).ToList())
//         {
//             await CardCmd.Exhaust(choiceContext, item);
//         }
//     }
//     public override Task AfterTakingExtraTurn(Player player)
//     {
//         if (player != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         Status = RelicStatus.Normal;
//         UsedThisCombat = true;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         Status = RelicStatus.Normal;
//         UsedThisCombat = false;
//         return Task.CompletedTask;
//     }
//     private bool AnyCardsPlayedThisTurn()
//     {
//         PlayerCombatState? playerCombatState = Owner.PlayerCombatState;
//         if (playerCombatState != null && playerCombatState.TurnNumber == 1 && Owner.Relics.Any((RelicModel r) => r is WhisperingEarring))
//         {
//             return true;
//         }
//         return CombatManager.Instance.History.CardPlaysFinished.Any((CardPlayFinishedEntry e) => e.Actor == Owner.Creature && e.HappenedThisTurn(Owner.Creature.CombatState) && !e.CardPlay.IsAutoPlay);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaelsEye;

/// `_usedThisCombat`
const USED_THIS_COMBAT: usize = 0;
/// `!_wasOwnerPartOfLastPlayerTurn` (stored inverted: the C# field starts out true).
const WAS_NOT_PART_OF_LAST_PLAYER_TURN: usize = 1;

// DROPPED(BeforeCardPlayed): only sets `Status`.
// MP-OK: its `cardPlay.Card.Owner != Owner` filter only guards that `Status` change.

/// `AnyCardsPlayedThisTurn()`
fn any_cards_played_this_turn(g: &Game, me: RelicRef) -> bool {
    // MP: `Owner.PlayerCombatState.TurnNumber == 1 && Owner.Relics.Any(r => r is WhisperingEarring)`
    if g.combat.is_some() && g.combat().turn_number == 1 && g.has_relic_of(g.owner(me), RelicId::WhisperingEarring) {
        return true;
    }
    let owner = g.owner_creature(me);
    g.card_plays_finished().any(|(e, play)| e.actor == Some(owner) && e.happened_this_turn(g) && !play.is_auto_play)
}

hooks! { impl Hooks<RelicRef> for PaelsEye {
    fn after_side_turn_start(&self, cx: &mut Cx, me: RelicRef, side: CombatSide, participants: &[CreatureId]) -> R {
        if side != cx.creature(cx.owner_creature(me)).side {
            return Ok(());
        }
        if cx.relic(me).unwrap().state[USED_THIS_COMBAT] != 0 {
            return Ok(());
        }
        let part = participants.contains(&cx.owner_creature(me));
        cx.relic_mut(me).unwrap().state[WAS_NOT_PART_OF_LAST_PLAYER_TURN] = (!part) as i32;
        Ok(())
    }
    fn should_take_extra_turn(&self, g: &Game, me: RelicRef, player: PlayerId) -> bool {
        let st = g.relic(me).unwrap().state;
        // MP: `return player == Owner;` when the conditions hold
        st[USED_THIS_COMBAT] == 0 && !any_cards_played_this_turn(g, me) && st[WAS_NOT_PART_OF_LAST_PLAYER_TURN] == 0 && player == g.owner(me)
    }
    fn before_side_turn_end_early(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        let st = cx.relic(me).unwrap().state;
        if !participants.contains(&cx.owner_creature(me)) || st[USED_THIS_COMBAT] != 0 || any_cards_played_this_turn(cx.g, me) || st[WAS_NOT_PART_OF_LAST_PLAYER_TURN] != 0 {
            return Ok(());
        }
        // MP: `CardPile.GetCards(Owner, PileType.Hand)`
        let hand: Vec<CardUid> = cx.pc(cx.owner(me)).hand.clone();
        for item in hand {
            CardCmd::exhaust(cx, item, false)?;
        }
        Ok(())
    }
    fn after_taking_extra_turn(&self, cx: &mut Cx, me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player != Owner) return;`
        if player != cx.owner(me) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[USED_THIS_COMBAT] = 1;
        Ok(())
    }
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[USED_THIS_COMBAT] = 0;
        Ok(())
    }
}}

impl RelicBehavior for PaelsEye {
    fn after_obtained(&self, cx: &mut Cx, me: RelicRef) -> R {
        // `CombatManager.Instance.IsPartOfPlayerTurn(Owner)`: a combat exists and it is the player side's turn
        // (the only player is always among the players taking an extra turn).
        // MP-APPROX: the engine gives an extra turn to every player at once (no per-player extra-turn
        // set), so every player is part of each player turn.
        let part = cx.combat.as_deref().is_some_and(|c| c.side == CombatSide::Player);
        cx.relic_mut(me).unwrap().state[WAS_NOT_PART_OF_LAST_PLAYER_TURN] = (!part) as i32;
        Ok(())
    }
}
