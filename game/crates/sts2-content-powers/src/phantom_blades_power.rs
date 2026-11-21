// PORT-STATUS: done
//! `PhantomBladesPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PhantomBladesPower.cs`
//
// Hooks overridden in C#: AfterCardEnteredCombat, ModifyDamageAdditive
// Other overrides: Type, StackType, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PhantomBladesPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromCard<Shiv>(),
//         HoverTipFactory.FromKeyword(CardKeyword.Retain)
//     });
//     public override Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (!card.Tags.Contains(CardTag.Shiv))
//         {
//             return Task.CompletedTask;
//         }
//         if (card.Owner != Owner.Player)
//         {
//             return Task.CompletedTask;
//         }
//         CardCmd.ApplyKeyword(card, CardKeyword.Retain);
//         return Task.CompletedTask;
//     }
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         foreach (CardModel item in Owner.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Tags.Contains(CardTag.Shiv)))
//         {
//             CardCmd.ApplyKeyword(item, CardKeyword.Retain);
//         }
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         if (cardSource == null || !cardSource.Tags.Contains(CardTag.Shiv))
//         {
//             return 0m;
//         }
//         if (dealer != Owner)
//         {
//             return 0m;
//         }
//         int num = CombatManager.Instance.History.CardPlaysFinished.Count((CardPlayFinishedEntry e) => e.HappenedThisTurn(CombatState) && e.CardPlay.Card.Tags.Contains(CardTag.Shiv) && e.CardPlay.Card.Owner.Creature == Owner);
//         if (num > 0)
//         {
//             return 0m;
//         }
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PhantomBladesPower;

hooks! { impl Hooks<PowerRef> for PhantomBladesPower {
    fn after_card_entered_combat(&self, cx: &mut Cx, me: PowerRef, card: CardUid) -> R {
        if !shared::shiv::is_shiv(cx.g, card) {
            return Ok(());
        }
        // MP: `if (card.Owner != Owner.Player) return;`
        if Some(cx.card(card).owner) != cx.owner_of(me) {
            return Ok(());
        }
        CardCmd::apply_keyword(cx.g, card, Keywords::RETAIN);
        Ok(())
    }

    fn modify_damage_additive(&self, g: &Game, me: PowerRef, _target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        let Some(card) = card_source else { return Dec::ZERO };
        if !shared::shiv::is_shiv(g, card) {
            return Dec::ZERO;
        }
        if dealer != Some(me.owner) {
            return Dec::ZERO;
        }
        // MP: `e.CardPlay.Card.Owner.Creature == Owner`
        let num = g.card_plays_finished().filter(|(e, p)| e.happened_this_turn(g) && shared::shiv::is_shiv(g, p.card) && g.owner_creature(p.card) == me.owner).count();
        if num > 0 {
            return Dec::ZERO;
        }
        Dec::from_i32(g.power(me).amount)
    }

}}

impl PowerBehavior for PhantomBladesPower {
    fn after_applied(&self, cx: &mut Cx, me: PowerRef, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        // Owner.Player.PlayerCombatState.AllCards
        let player = cx.owner(me);
        for pile in ALL_PILES {
            for c in cx.pc(player).pile(pile).clone() {
                if shared::shiv::is_shiv(cx.g, c) {
                    CardCmd::apply_keyword(cx.g, c, Keywords::RETAIN);
                }
            }
        }
        Ok(())
    }

}
