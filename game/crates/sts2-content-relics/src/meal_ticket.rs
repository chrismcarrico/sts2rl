// PORT-STATUS: stub
//! `MealTicket` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MealTicket.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MealTicket : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(15m));
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!Owner.Creature.IsDead && room is MerchantRoom)
//         {
//             Flash();
//             await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.BaseValue);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MealTicket;

impl Hooks<RelicRef> for MealTicket {}

impl RelicBehavior for MealTicket {
    fn ported(&self) -> bool {
        false
    }
}
