// PORT-STATUS: done
//! `VitalSparkPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/VitalSparkPower.cs`
//
// Hooks overridden in C#: BeforeCombatStart, AfterCardEnteredCombat, AfterCardPlayed, AfterPowerAmountChanged
// Other overrides: Type, StackType, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class VitalSparkPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("AfflictionTitle", ModelDb.Affliction<Tainted>().Title.GetFormattedText()));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromAffliction<Tainted>(Amount);
//     public override async Task BeforeCombatStart()
//     {
//         foreach (Creature item in Owner.CombatState.Allies.ToList())
//         {
//             if (!item.IsPlayer)
//             {
//                 continue;
//             }
//             IEnumerable<CardModel> enumerable = item.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Type == CardType.Skill);
//             foreach (CardModel item2 in enumerable)
//             {
//                 await CardCmd.Afflict<Tainted>(item2, Amount);
//             }
//         }
//     }
//     public override async Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card.Affliction == null && card.Type == CardType.Skill)
//         {
//             await CardCmd.Afflict<Tainted>(card, Amount);
//         }
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Affliction is Tainted)
//         {
//             Flash();
//             await PowerCmd.Apply<TaintedPower>(choiceContext, cardPlay.Card.Owner.Creature, Amount, null, null);
//         }
//     }
//     public override Task AfterRemoved(Creature oldOwner)
//     {
//         if (oldOwner.CombatState == null)
//         {
//             return Task.CompletedTask;
//         }
//         foreach (Creature item in oldOwner.CombatState.Allies.ToList())
//         {
//             if (!item.IsPlayer)
//             {
//                 continue;
//             }
//             IEnumerable<CardModel> enumerable = item.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Affliction is Tainted);
//             foreach (CardModel item2 in enumerable)
//             {
//                 CardCmd.ClearAffliction(item2);
//             }
//         }
//         return Task.CompletedTask;
//     }
//     public override Task AfterPowerAmountChanged(PlayerChoiceContext choiceContext, PowerModel power, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         if (power != this)
//         {
//             return Task.CompletedTask;
//         }
//         foreach (Creature item in Owner.CombatState.Allies.ToList())
//         {
//             if (!item.IsPlayer)
//             {
//                 continue;
//             }
//             IEnumerable<CardModel> enumerable = item.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Affliction is Tainted);
//             foreach (CardModel item2 in enumerable)
//             {
//                 item2.Affliction.Amount = Amount;
//             }
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VitalSparkPower;

/// `foreach (item in Owner.CombatState.Allies) if (item.IsPlayer) item.Player.PlayerCombatState.AllCards.Where(pred)`.
// MP: every player among `CombatState.Allies`, in order, each with their own cards.
fn all_cards_where(g: &Game, pred: impl Fn(&CardInst) -> bool) -> Vec<CardUid> {
    let mut out = Vec::new();
    for &item in &g.combat().allies {
        let Some(p) = g.player_of(item) else { continue };
        for pile in ALL_PILES {
            for &c in g.pc(p).pile(pile) {
                if pred(g.card(c)) {
                    out.push(c);
                }
            }
        }
    }
    out
}

fn is_tainted(c: &CardInst) -> bool {
    c.afflict.as_ref().is_some_and(|a| a.id == AfflictionId::Tainted)
}

hooks! { impl Hooks<PowerRef> for VitalSparkPower {
    fn before_combat_start(&self, cx: &mut Cx, me: PowerRef) -> R {
        // MP: `Owner.CombatState.Allies` that are players.
        let cards = all_cards_where(cx.g, |c| c.ty() == CardType::Skill);
        for c in cards {
            let amount = cx.power(me).amount;
            CardCmd::afflict(cx, AfflictionId::Tainted, c, Dec::from_i32(amount))?;
        }
        Ok(())
    }

    fn after_card_entered_combat(&self, cx: &mut Cx, me: PowerRef, card: CardUid) -> R {
        if cx.card(card).afflict.is_none() && cx.card(card).ty() == CardType::Skill {
            let amount = cx.power(me).amount;
            CardCmd::afflict(cx, AfflictionId::Tainted, card, Dec::from_i32(amount))?;
        }
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        if is_tainted(cx.card(play.card)) {
            let amount = cx.power(me).amount;
            // MP: `cardPlay.Card.Owner.Creature`
            let target = cx.owner_creature(play.card);
            PowerCmd::apply(cx, PowerId::TaintedPower, target, Dec::from_i32(amount), None, None)?;
        }
        Ok(())
    }

    fn after_power_amount_changed(&self, cx: &mut Cx, me: PowerRef, power: PowerRef, _amount: Dec, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if power != me {
            return Ok(());
        }
        let amount = cx.power(me).amount;
        // MP: `Owner.CombatState.Allies` that are players.
        for c in all_cards_where(cx.g, is_tainted) {
            cx.card_mut(c).afflict.as_mut().expect("affliction").amount = amount;
        }
        Ok(())
    }
}}

impl PowerBehavior for VitalSparkPower {
    fn after_removed(&self, cx: &mut Cx, _me: PowerRef, old_owner: CreatureId) -> R {
        // `oldOwner.CombatState == null`
        if !cx.creature(old_owner).in_combat {
            return Ok(());
        }
        // MP: `oldOwner.CombatState.Allies` that are players.
        for c in all_cards_where(cx.g, is_tainted) {
            CardCmd::clear_affliction(cx.g, c);
        }
        Ok(())
    }
}
