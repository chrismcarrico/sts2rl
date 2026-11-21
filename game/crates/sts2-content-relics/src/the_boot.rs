// PORT-STATUS: done
//! `TheBoot` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/TheBoot.cs`
//
// Hooks overridden in C#: ModifyHpLostAfterOstyLate, AfterModifyingHpLostAfterOsty
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class TheBoot : RelicModel
// {
//     private const int _damageMinimum = 5;
//     private const string _damageMinimumKey = "DamageMinimum";
//     private const string _damageThresholdKey = "DamageThreshold";
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("DamageMinimum", 5m),
//         new DynamicVar("DamageThreshold", 4m)
//     });
//     public override decimal ModifyHpLostAfterOstyLate(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (dealer != Owner.Creature && dealer != Owner.Osty)
//         {
//             return amount;
//         }
//         if (target == Owner.Creature)
//         {
//             return amount;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return amount;
//         }
//         if (amount < 1m)
//         {
//             return amount;
//         }
//         if (amount >= DynamicVars["DamageMinimum"].BaseValue)
//         {
//             return amount;
//         }
//         return DynamicVars["DamageMinimum"].BaseValue;
//     }
//     public override Task AfterModifyingHpLostAfterOsty()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheBoot;

// DROPPED(AfterModifyingHpLostAfterOsty): Flash only.

hooks! { impl Hooks<RelicRef> for TheBoot {
    fn modify_hp_lost_after_osty_late(&self, g: &Game, _me: RelicRef, target: CreatureId, amount: Dec, props: ValueProp, dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        // `dealer != Owner.Creature && dealer != Owner.Osty` (a null dealer equals a missing Osty, as in C#).
        let osty = if g.combat.is_some() { g.osty_of(g.owner(_me)) } else { None };
        if dealer != Some(g.owner_creature(_me)) && dealer != osty {
            return amount;
        }
        if target == g.owner_creature(_me) {
            return amount;
        }
        if !props.is_powered_attack() {
            return amount;
        }
        if amount < Dec::ONE {
            return amount;
        }
        let minimum = g.relic_var(RelicId::TheBoot, Var::DamageMinimum);
        if amount >= minimum {
            return amount;
        }
        minimum
    }
}}

impl RelicBehavior for TheBoot {}
