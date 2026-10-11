// PORT-STATUS: stub
//! `DivineRight` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DivineRight.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DivineRight : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Starter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StarsVar(3));
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room is CombatRoom)
//         {
//             await PlayerCmd.GainStars(DynamicVars.Stars.BaseValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DivineRight;

impl Hooks<RelicRef> for DivineRight {}

impl RelicBehavior for DivineRight {
    fn ported(&self) -> bool {
        false
    }
}
