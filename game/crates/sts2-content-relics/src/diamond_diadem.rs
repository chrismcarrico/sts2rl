// PORT-STATUS: done
//! `DiamondDiadem` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DiamondDiadem.cs`
//
// Hooks overridden in C#: AfterCardPlayed, BeforeSideTurnEnd, AfterCombatEnd
// Other overrides: ShowCounter, DisplayAmount, Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DiamondDiadem : RelicModel
// {
//     private const string _cardThresholdKey = "CardThreshold";
//     private int _cardsPlayedThisTurn;
//     public override bool ShowCounter => CombatManager.Instance.IsInProgress;
//     public override int DisplayAmount => _cardsPlayedThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public int CardsPlayedThisTurn
//     {
//         get
//         {
//             return _cardsPlayedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _cardsPlayedThisTurn = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("CardThreshold", 2m));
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
//         CardsPlayedThisTurn++;
//         RefreshCounter();
//         return Task.CompletedTask;
//     }
//     public override async Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner.Creature))
//         {
//             if ((decimal)CardsPlayedThisTurn <= DynamicVars["CardThreshold"].BaseValue)
//             {
//                 Flash();
//                 await PowerCmd.Apply<DiamondDiademPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, null);
//             }
//             CardsPlayedThisTurn = 0;
//             RefreshCounter();
//         }
//     }
//     private void RefreshCounter()
//     {
//         Status = (((decimal)CardsPlayedThisTurn <= DynamicVars["CardThreshold"].BaseValue) ? RelicStatus.Active : RelicStatus.Normal);
//         InvokeDisplayAmountChanged();
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         CardsPlayedThisTurn = 0;
//         Status = RelicStatus.Normal;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DiamondDiadem;

/// `_cardsPlayedThisTurn`
const CARDS_PLAYED: usize = 0;

hooks! { impl Hooks<RelicRef> for DiamondDiadem {
    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner) return;`
        if cx.card(play.card).owner != cx.owner(me) {
            return Ok(());
        }
        if !hook::in_progress(cx.g) {
            return Ok(());
        }
        cx.relic_mut(me).expect("relic").state[CARDS_PLAYED] += 1;
        Ok(())
    }
    fn before_side_turn_end(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        let owner = cx.owner_creature(me);
        if participants.contains(&owner) {
            let played = cx.relic(me).expect("relic").state[CARDS_PLAYED];
            if Dec::from_i32(played) <= cx.relic_var(RelicId::DiamondDiadem, Var::CardThreshold) {
                PowerCmd::apply(cx, PowerId::DiamondDiademPower, owner, Dec::ONE, Some(owner), None)?;
            }
            cx.relic_mut(me).expect("relic").state[CARDS_PLAYED] = 0;
        }
        Ok(())
    }
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).expect("relic").state[CARDS_PLAYED] = 0;
        Ok(())
    }
}}

impl RelicBehavior for DiamondDiadem {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        if hook::in_progress(g) {
            Some(g.relic(me)?.state[CARDS_PLAYED])
        } else {
            None
        }
    }
}
