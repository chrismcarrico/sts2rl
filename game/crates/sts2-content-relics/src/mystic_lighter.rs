// PORT-STATUS: stub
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

impl Hooks<RelicRef> for MysticLighter {}

impl RelicBehavior for MysticLighter {
    fn ported(&self) -> bool {
        false
    }
}
