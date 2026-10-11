// PORT-STATUS: stub
//! `FakeStrikeDummy` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FakeStrikeDummy.cs`
//
// Hooks overridden in C#: ModifyDamageAdditive
// Other overrides: Rarity, MerchantCost
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FakeStrikeDummy : RelicModel
// {
//     private const string _extraDamageKey = "ExtraDamage";
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override int MerchantCost => 50;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("ExtraDamage", 1m));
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

pub struct FakeStrikeDummy;

impl Hooks<RelicRef> for FakeStrikeDummy {}

impl RelicBehavior for FakeStrikeDummy {
    fn ported(&self) -> bool {
        false
    }
}
