// PORT-STATUS: done
//! `FreeSkillPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FreeSkillPower.cs`
//
// Hooks overridden in C#: TryModifyEnergyCostInCombatLate, BeforeCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FreeSkillPower : PowerModel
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
//         if (card.Type != CardType.Skill)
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
//         if (cardPlay.Card.Owner.Creature == Owner && cardPlay.Card.Type == CardType.Skill)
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

pub struct FreeSkillPower;

hooks! { impl Hooks<PowerRef> for FreeSkillPower {
    fn try_modify_energy_cost_in_combat_late(&self, g: &Game, me: PowerRef, card: CardUid, _original_cost: Dec) -> Option<Dec> {
        // MP: `if (card.Owner.Creature != Owner)`
        if g.owner_creature(card) != me.owner {
            return None;
        }
        if g.card(card).ty() != CardType::Skill {
            return None;
        }
        if !matches!(g.card(card).pile, PileType::Hand | PileType::Play) {
            return None;
        }
        Some(Dec::ZERO)
    }

    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner.Creature == Owner && cardPlay.Card.Type == CardType.Skill`
        if cx.owner_creature(play.card) == me.owner && cx.card(play.card).ty() == CardType::Skill {
            if matches!(cx.card(play.card).pile, PileType::Hand | PileType::Play) {
                PowerCmd::decrement(cx, me)?;
            }
        }
        Ok(())
    }

}}

impl PowerBehavior for FreeSkillPower {}
