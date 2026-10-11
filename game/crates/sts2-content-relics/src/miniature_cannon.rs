// PORT-STATUS: stub
//! `MiniatureCannon` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MiniatureCannon.cs`
//
// Hooks overridden in C#: ModifyDamageAdditive
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MiniatureCannon : RelicModel
// {
//     private const string _extraDamageKey = "ExtraDamage";
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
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
//         if (!cardSource.IsUpgraded)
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

pub struct MiniatureCannon;

impl Hooks<RelicRef> for MiniatureCannon {}

impl RelicBehavior for MiniatureCannon {
    fn ported(&self) -> bool {
        false
    }
}
