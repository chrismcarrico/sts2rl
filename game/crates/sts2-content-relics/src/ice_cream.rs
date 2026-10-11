// PORT-STATUS: stub
//! `IceCream` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/IceCream.cs`
//
// Hooks overridden in C#: ShouldPlayerResetEnergy
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class IceCream : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool ShouldPlayerResetEnergy(Player player)
//     {
//         if (player != Owner)
//         {
//             return true;
//         }
//         if (Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             return true;
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct IceCream;

impl Hooks<RelicRef> for IceCream {}

impl RelicBehavior for IceCream {
    fn ported(&self) -> bool {
        false
    }
}
