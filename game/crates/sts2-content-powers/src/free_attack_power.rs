// PORT-STATUS: done
//! `FreeAttackPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FreeAttackPower.cs`
//
// Hooks overridden in C#: TryModifyEnergyCostInCombatLate, BeforeCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FreeAttackPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool TryModifyEnergyCostInCombatLate(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (card.Owner.Creature != Owner)
//         {
//             return false;
//         }
//         if (card.Type != CardType.Attack)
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
//         modifiedCost = 0m;
//         return true;
//     }
//     public override async Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature == Owner && cardPlay.Card.Type == CardType.Attack)
//         {
//             bool flag;
//             switch (cardPlay.Card.Pile?.Type)
//             {
//             case PileType.Hand:
//             case PileType.Play:
//                 flag = true;
//                 break;
//             default:
//                 flag = false;
//                 break;
//             }
//             if (flag)
//             {
//                 await PowerCmd.Decrement(this);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FreeAttackPower;

hooks! { impl Hooks<PowerRef> for FreeAttackPower {
    fn try_modify_energy_cost_in_combat_late(&self, g: &Game, me: PowerRef, card: CardUid, _original_cost: Dec) -> Option<Dec> {
        // MP: `if (card.Owner.Creature != Owner)`
        if g.owner_creature(card) != me.owner {
            return None;
        }
        if g.card(card).ty() != CardType::Attack {
            return None;
        }
        let flag = matches!(g.card(card).pile, PileType::Hand | PileType::Play);
        if !flag {
            return None;
        }
        Some(Dec::ZERO)
    }

    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner.Creature == Owner && cardPlay.Card.Type == CardType.Attack`
        if cx.owner_creature(play.card) == me.owner && cx.card(play.card).ty() == CardType::Attack {
            let flag = matches!(cx.card(play.card).pile, PileType::Hand | PileType::Play);
            if flag {
                PowerCmd::decrement(cx, me)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for FreeAttackPower {}
