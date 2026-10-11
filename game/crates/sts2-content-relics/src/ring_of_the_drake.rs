// PORT-STATUS: stub
//! `RingOfTheDrake` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RingOfTheDrake.cs`
//
// Hooks overridden in C#: ModifyHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RingOfTheDrake : RelicModel
// {
//     private const string _turnsKey = "Turns";
//     public override RelicRarity Rarity => RelicRarity.Starter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(2),
//         new DynamicVar("Turns", 3m)
//     });
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner)
//         {
//             return count;
//         }
//         if ((decimal)Owner.PlayerCombatState.TurnNumber > DynamicVars["Turns"].BaseValue)
//         {
//             return count;
//         }
//         return count + DynamicVars.Cards.BaseValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RingOfTheDrake;

impl Hooks<RelicRef> for RingOfTheDrake {}

impl RelicBehavior for RingOfTheDrake {
    fn ported(&self) -> bool {
        false
    }
}
