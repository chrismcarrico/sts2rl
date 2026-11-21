// PORT-STATUS: done
//! `IterationPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/IterationPower.cs`
//
// Hooks overridden in C#: AfterCardDrawn
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class IterationPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card.Owner.Creature == Owner && card.Type == CardType.Status)
//         {
//             int num = CombatManager.Instance.History.Entries.OfType<CardDrawnEntry>().Count((CardDrawnEntry e) => e.HappenedThisTurn(CombatState) && e.Actor == Owner && e.Card.Type == CardType.Status);
//             if (num <= 1)
//             {
//                 Flash();
//                 await CardPileCmd.Draw(choiceContext, Amount, Owner.Player);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: history entries are filtered by the power owner (`e.Actor == Owner`).

pub struct IterationPower;

hooks! { impl Hooks<PowerRef> for IterationPower {
    fn after_card_drawn(&self, cx: &mut Cx, me: PowerRef, card: CardUid, _from_hand_draw: bool) -> R {
        // MP: `card.Owner.Creature == Owner && card.Type == CardType.Status`
        if cx.owner_creature(card) == me.owner && cx.card(card).ty() == CardType::Status {
            let g: &Game = cx.g;
            let num = g
                .history()
                .iter()
                .filter(|e| match &e.kind {
                    HistoryKind::CardDrawn { card, .. } => e.happened_this_turn(g) && e.actor == Some(me.owner) && g.card(*card).ty() == CardType::Status,
                    _ => false,
                })
                .count();
            if num <= 1 {
                let amount = Dec::from_i32(cx.power(me).amount);
                CardPileCmd::draw(cx, cx.owner(me), amount, false)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for IterationPower {}
