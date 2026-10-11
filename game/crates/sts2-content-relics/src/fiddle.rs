// PORT-STATUS: stub
//! `Fiddle` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Fiddle.cs`
//
// Hooks overridden in C#: ModifyHandDrawLate, ShouldDraw, AfterPreventingDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Fiddle : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public override decimal ModifyHandDrawLate(Player player, decimal count)
//     {
//         if (player != Owner)
//         {
//             return count;
//         }
//         return count + (decimal)DynamicVars.Cards.IntValue;
//     }
//     public override bool ShouldDraw(Player player, bool fromHandDraw)
//     {
//         if (fromHandDraw)
//         {
//             return true;
//         }
//         if (player != Owner)
//         {
//             return true;
//         }
//         if (player.Creature.Side != player.Creature.CombatState.CurrentSide)
//         {
//             return true;
//         }
//         return false;
//     }
//     public override Task AfterPreventingDraw()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Fiddle;

impl Hooks<RelicRef> for Fiddle {}

impl RelicBehavior for Fiddle {
    fn ported(&self) -> bool {
        false
    }
}
