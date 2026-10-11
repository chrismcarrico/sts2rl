// PORT-STATUS: stub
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

impl Hooks<RelicRef> for UndyingSigil {}

impl RelicBehavior for UndyingSigil {
    fn ported(&self) -> bool {
        false
    }
}
