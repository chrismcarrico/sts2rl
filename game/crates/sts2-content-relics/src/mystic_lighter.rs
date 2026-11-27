// PORT-STATUS: done
//! `MysticLighter` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MysticLighter.cs`
//
// Hooks overridden in C#: ModifyDamageAdditive
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MysticLighter : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(9m, ValueProp.Unpowered));
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         if (cardSource?.Enchantment == null)
//         {
//             return 0m;
//         }
//         if (cardSource.Owner != Owner)
//         {
//             return 0m;
//         }
//         return DynamicVars.Damage.IntValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MysticLighter;

hooks! { impl Hooks<RelicRef> for MysticLighter {
    fn modify_damage_additive(&self, g: &Game, _me: RelicRef, _target: Option<CreatureId>, _amount: Dec, props: ValueProp, _dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        let Some(card_source) = card_source else { return Dec::ZERO };
        if g.card(card_source).enchant.is_none() {
            return Dec::ZERO;
        }
        // MP: `if (cardSource.Owner != Owner) return 0m;`
        if g.card(card_source).owner != g.owner(_me) {
            return Dec::ZERO;
        }
        Dec::from_i32(g.relic_var(RelicId::MysticLighter, Var::Damage).trunc_i32())
    }
}}

impl RelicBehavior for MysticLighter {}
