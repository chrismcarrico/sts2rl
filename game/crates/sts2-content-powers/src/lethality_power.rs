// PORT-STATUS: done
//! `LethalityPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/LethalityPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class LethalityPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         if (cardSource.Owner.Creature != Owner)
//         {
//             return 1m;
//         }
//         CardPile pile;
//         if (cardSource != null)
//         {
//             pile = cardSource.Pile;
//             if (pile != null && pile.Type == PileType.Play && cardSource.CurrentPlayIndex > 0)
//             {
//                 return 1m;
//             }
//         }
//         int num = CombatManager.Instance.History.CardPlaysStarted.Count((CardPlayStartedEntry e) => e.HappenedThisTurn(CombatState) && e.CardPlay.Card.Type == CardType.Attack && e.CardPlay.Card.Owner.Creature == Owner);
//         pile = cardSource.Pile;
//         int num2 = ((pile != null && pile.Type == PileType.Play) ? 1 : 0);
//         if (num > num2)
//         {
//             return 1m;
//         }
//         return 1m + (decimal)Amount / 100m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LethalityPower;

hooks! { impl Hooks<PowerRef> for LethalityPower {
    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, _target: Option<CreatureId>, _amount: Dec, props: ValueProp, _dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        let Some(card_source) = card_source else { return Dec::ONE };
        // MP: `if (cardSource.Owner.Creature != Owner) return 1m;`
        if g.owner_creature(card_source) != me.owner {
            return Dec::ONE;
        }
        let in_play = g.card(card_source).pile == PileType::Play;
        if in_play && g.card(card_source).current_play_index > 0 {
            return Dec::ONE;
        }
        // MP: `... && e.CardPlay.Card.Owner.Creature == Owner`
        let num = g
            .card_plays_started()
            .filter(|(e, play)| e.happened_this_turn(g) && g.card(play.card).ty() == CardType::Attack && g.owner_creature(play.card) == me.owner)
            .count() as i32;
        let num2 = if in_play { 1 } else { 0 };
        if num > num2 {
            return Dec::ONE;
        }
        Dec::ONE + Dec::from_i32(g.power(me).amount) / dec!(100)
    }
}}

impl PowerBehavior for LethalityPower {}
