// PORT-STATUS: stub
//! `Planisphere` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Planisphere.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Planisphere : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(5m));
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override async Task AfterRoomEntered(AbstractRoom _)
//     {
//         if (!Owner.Creature.IsDead)
//         {
//             MapPoint? currentMapPoint = Owner.RunState.CurrentMapPoint;
//             if (currentMapPoint != null && currentMapPoint.PointType == MapPointType.Unknown)
//             {
//                 Flash();
//                 await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.BaseValue);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Planisphere;

impl Hooks<RelicRef> for Planisphere {}

impl RelicBehavior for Planisphere {
    fn ported(&self) -> bool {
        false
    }
}
