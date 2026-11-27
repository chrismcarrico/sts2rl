// PORT-STATUS: done
//! `VelvetChoker` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/VelvetChoker.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, ShouldPlay, AfterCardPlayed, AfterRoomEntered, AfterCombatEnd, BeforeSideTurnStart
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class VelvetChoker : RelicModel
// {
//     private int _cardsPlayedThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool ShowCounter => CombatManager.Instance.IsInProgress;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsCanonical)
//             {
//                 return _cardsPlayedThisTurn;
//             }
//             return 0;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(6),
//         new EnergyVar(1)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     private bool ShouldPreventCardPlay => _cardsPlayedThisTurn >= DynamicVars.Cards.IntValue;
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount + DynamicVars.Energy.BaseValue;
//     }
//     public override bool ShouldPlay(CardModel card, AutoPlayType _)
//     {
//         if (card.Owner != Owner)
//         {
//             return true;
//         }
//         return !ShouldPreventCardPlay;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner)
//         {
//             _cardsPlayedThisTurn++;
//         }
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is CombatRoom))
//         {
//             return Task.CompletedTask;
//         }
//         _cardsPlayedThisTurn = 0;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         _cardsPlayedThisTurn = 0;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         _cardsPlayedThisTurn = 0;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VelvetChoker;

/// `_cardsPlayedThisTurn`
const CARDS_PLAYED_THIS_TURN: usize = 0;

hooks! { impl Hooks<RelicRef> for VelvetChoker {
    fn modify_max_energy(&self, g: &Game, me: RelicRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner) return amount;`
        if player != g.owner(me) {
            return amount;
        }
        amount + g.relic_var(RelicId::VelvetChoker, Var::Energy)
    }
    fn should_play(&self, g: &Game, me: RelicRef, card: CardUid, _auto_play_type: AutoPlayType) -> bool {
        // MP: `if (card.Owner != Owner) return true;`
        if g.card(card).owner != g.owner(me) {
            return true;
        }
        // `!ShouldPreventCardPlay`
        !(g.relic(me).unwrap().state[CARDS_PLAYED_THIS_TURN] >= g.relic_var(RelicId::VelvetChoker, Var::Cards).trunc_i32())
    }
    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner == Owner) _cardsPlayedThisTurn++;`
        if cx.card(play.card).owner == cx.owner(me) {
            cx.relic_mut(me).unwrap().state[CARDS_PLAYED_THIS_TURN] += 1;
        }
        Ok(())
    }
    fn after_room_entered(&self, cx: &mut Cx, me: RelicRef, room: &RoomInfo) -> R {
        if !room.is_combat {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[CARDS_PLAYED_THIS_TURN] = 0;
        Ok(())
    }
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[CARDS_PLAYED_THIS_TURN] = 0;
        Ok(())
    }
    fn before_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[CARDS_PLAYED_THIS_TURN] = 0;
        Ok(())
    }
}}

impl RelicBehavior for VelvetChoker {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        if !hook::in_progress(g) {
            return None;
        }
        Some(g.relic(me).unwrap().state[CARDS_PLAYED_THIS_TURN])
    }
}
