// PORT-STATUS: done
//! `SpikedGauntlets` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SpikedGauntlets.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, TryModifyEnergyCostInCombat
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SpikedGauntlets : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount + (decimal)DynamicVars.Energy.IntValue;
//     }
//     public override bool TryModifyEnergyCostInCombat(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (card.Owner.Creature != Owner.Creature)
//         {
//             return false;
//         }
//         if (card.Type != CardType.Power)
//         {
//             return false;
//         }
//         modifiedCost = originalCost + 1m;
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SpikedGauntlets;

hooks! { impl Hooks<RelicRef> for SpikedGauntlets {
    fn modify_max_energy(&self, g: &Game, me: RelicRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner) return amount;`
        if player != g.owner(me) {
            return amount;
        }
        amount + Dec::from_i32(g.relic_var(RelicId::SpikedGauntlets, Var::Energy).trunc_i32())
    }
    fn try_modify_energy_cost_in_combat(&self, g: &Game, me: RelicRef, card: CardUid, original_cost: Dec) -> Option<Dec> {
        // MP: `if (card.Owner.Creature != Owner.Creature) return false;`
        if g.card(card).owner.creature() != g.owner_creature(me) {
            return None;
        }
        if g.card(card).ty() != CardType::Power {
            return None;
        }
        Some(original_cost + Dec::ONE)
    }
}}

impl RelicBehavior for SpikedGauntlets {}
