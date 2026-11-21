// PORT-STATUS: done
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

hooks! { impl Hooks<RelicRef> for IceCream {
    fn should_player_reset_energy(&self, g: &Game, me: RelicRef, player: PlayerId) -> bool {
        // MP: `if (player != Owner) return ...;`
        if player != g.owner(me) {
            return true;
        }
        if g.combat().turn_number == 1 {
            return true;
        }
        false
    }
}}

impl RelicBehavior for IceCream {}
