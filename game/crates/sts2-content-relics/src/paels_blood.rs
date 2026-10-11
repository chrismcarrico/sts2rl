// PORT-STATUS: stub
//! `PaelsBlood` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaelsBlood.cs`
//
// Hooks overridden in C#: ModifyHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaelsBlood : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner)
//         {
//             return count;
//         }
//         return count + (decimal)DynamicVars.Cards.IntValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaelsBlood;

impl Hooks<RelicRef> for PaelsBlood {}

impl RelicBehavior for PaelsBlood {
    fn ported(&self) -> bool {
        false
    }
}
