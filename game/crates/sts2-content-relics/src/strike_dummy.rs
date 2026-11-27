// PORT-STATUS: done
//! `StrikeDummy` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/StrikeDummy.cs`
//
// Hooks overridden in C#: ModifyDamageAdditive
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class StrikeDummy : RelicModel
// {
//     private const string _extraDamageKey = "ExtraDamage";
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("ExtraDamage", 3m));
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         if (cardSource == null)
//         {
//             return 0m;
//         }
//         if (!cardSource.Tags.Contains(CardTag.Strike))
//         {
//             return 0m;
//         }
//         if (dealer != Owner.Creature && cardSource.Owner != Owner)
//         {
//             return 0m;
//         }
//         return DynamicVars["ExtraDamage"].BaseValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StrikeDummy;

hooks! { impl Hooks<RelicRef> for StrikeDummy {
    fn modify_damage_additive(&self, g: &Game, _me: RelicRef, _target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        let Some(card_source) = card_source else { return Dec::ZERO };
        if !g.card(card_source).tags().contains(Tags::STRIKE) {
            return Dec::ZERO;
        }
        // MP: `if (dealer != Owner.Creature && cardSource.Owner != Owner) return 0m;`
        if dealer != Some(g.owner_creature(_me)) && g.card(card_source).owner != g.owner(_me) {
            return Dec::ZERO;
        }
        g.relic_var(RelicId::StrikeDummy, Var::ExtraDamage)
    }
}}

impl RelicBehavior for StrikeDummy {}
