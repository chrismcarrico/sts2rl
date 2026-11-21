// PORT-STATUS: done
//! `CuriousPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CuriousPower.cs`
//
// Hooks overridden in C#: TryModifyEnergyCostInCombat
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CuriousPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool TryModifyEnergyCostInCombat(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (card.Owner.Creature != Owner)
//         {
//             return false;
//         }
//         if (card.Type != CardType.Power)
//         {
//             return false;
//         }
//         if (originalCost <= 0m)
//         {
//             return false;
//         }
//         modifiedCost = originalCost - (decimal)Amount;
//         if (modifiedCost < 0m)
//         {
//             modifiedCost = 0m;
//         }
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CuriousPower;

hooks! { impl Hooks<PowerRef> for CuriousPower {
    fn try_modify_energy_cost_in_combat(&self, g: &Game, me: PowerRef, card: CardUid, original_cost: Dec) -> Option<Dec> {
        // MP: `if (card.Owner.Creature != Owner) return false;`
        if g.owner_creature(card) != me.owner {
            return None;
        }
        if g.card(card).ty() != CardType::Power {
            return None;
        }
        if original_cost <= Dec::ZERO {
            return None;
        }
        let mut modified_cost = original_cost - Dec::from_i32(g.power(me).amount);
        if modified_cost < Dec::ZERO {
            modified_cost = Dec::ZERO;
        }
        Some(modified_cost)
    }
}}

impl PowerBehavior for CuriousPower {}
