// PORT-STATUS: done
//! `MusicBox` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MusicBox.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed, BeforeSideTurnStart, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MusicBox : RelicModel
// {
//     private bool _wasUsedThisTurn;
//     private CardModel? _cardBeingPlayed;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Ethereal));
//     private bool WasUsedThisTurn
//     {
//         get
//         {
//             return _wasUsedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _wasUsedThisTurn = value;
//         }
//     }
//     private CardModel? CardBeingPlayed
//     {
//         get
//         {
//             return _cardBeingPlayed;
//         }
//         set
//         {
//             AssertMutable();
//             _cardBeingPlayed = value;
//         }
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (CardBeingPlayed != null)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (WasUsedThisTurn)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Type != CardType.Attack)
//         {
//             return Task.CompletedTask;
//         }
//         CardBeingPlayed = cardPlay.Card;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card == CardBeingPlayed)
//         {
//             Flash();
//             CardModel card = cardPlay.Card.CreateClone();
//             CardCmd.ApplyKeyword(card, CardKeyword.Ethereal);
//             await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Hand, Owner);
//             WasUsedThisTurn = true;
//             CardBeingPlayed = null;
//         }
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         WasUsedThisTurn = false;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         WasUsedThisTurn = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MusicBox;

/// `_wasUsedThisTurn`
const WAS_USED_THIS_TURN: usize = 0;
/// `_cardBeingPlayed`: `CardUid.0 + 1`, 0 = null.
const CARD_BEING_PLAYED: usize = 1;

hooks! { impl Hooks<RelicRef> for MusicBox {
    fn before_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        let st = cx.relic(me).expect("relic").state;
        if st[CARD_BEING_PLAYED] != 0 {
            return Ok(());
        }
        // MP: `if (cardPlay.Card.Owner != Owner) return;`
        if cx.card(play.card).owner != cx.owner(me) {
            return Ok(());
        }
        if st[WAS_USED_THIS_TURN] != 0 {
            return Ok(());
        }
        if cx.card(play.card).ty() != CardType::Attack {
            return Ok(());
        }
        cx.relic_mut(me).expect("relic").state[CARD_BEING_PLAYED] = play.card.0 as i32 + 1;
        Ok(())
    }
    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        if cx.relic(me).expect("relic").state[CARD_BEING_PLAYED] == play.card.0 as i32 + 1 {
            let card = card::create_clone(cx.g, play.card);
            CardCmd::apply_keyword(cx.g, card, Keywords::ETHEREAL);
            CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Hand, true, CardPilePosition::Bottom)?;
            let st = &mut cx.relic_mut(me).expect("relic").state;
            st[WAS_USED_THIS_TURN] = 1;
            st[CARD_BEING_PLAYED] = 0;
        }
        Ok(())
    }
    fn before_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        cx.relic_mut(me).expect("relic").state[WAS_USED_THIS_TURN] = 0;
        Ok(())
    }
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).expect("relic").state[WAS_USED_THIS_TURN] = 0;
        Ok(())
    }
}}

impl RelicBehavior for MusicBox {}
