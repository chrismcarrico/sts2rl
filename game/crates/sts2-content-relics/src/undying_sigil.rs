// PORT-STATUS: done
//! `UndyingSigil` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/UndyingSigil.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class UndyingSigil : RelicModel
// {
//     private const string _damageDecrease = "DamageDecrease";
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("DamageDecrease", 0.5m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (dealer == null)
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         if (target != Owner.Creature)
//         {
//             return 1m;
//         }
//         if (dealer == Owner.Creature)
//         {
//             return 1m;
//         }
//         if (dealer.CurrentHp > dealer.GetPowerAmount<DoomPower>())
//         {
//             return 1m;
//         }
//         return DynamicVars["DamageDecrease"].BaseValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct UndyingSigil;

hooks! { impl Hooks<RelicRef> for UndyingSigil {
    fn modify_damage_multiplicative(&self, g: &Game, _me: RelicRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        let Some(dealer) = dealer else { return Dec::ONE };
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        if target != Some(g.owner_creature(_me)) {
            return Dec::ONE;
        }
        if dealer == g.owner_creature(_me) {
            return Dec::ONE;
        }
        if g.creature(dealer).hp > g.power_amount(dealer, PowerId::DoomPower) {
            return Dec::ONE;
        }
        g.relic_var(RelicId::UndyingSigil, Var::DamageDecrease)
    }
}}

impl RelicBehavior for UndyingSigil {}
