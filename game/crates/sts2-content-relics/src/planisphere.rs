// PORT-STATUS: done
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

use crate::helpers_relics_run as helpers;

pub struct Planisphere;

hooks! { impl Hooks<RelicRef> for Planisphere {
    fn after_room_entered(&self, cx: &mut Cx, _me: RelicRef, _room: &RoomInfo) -> R {
        if !cx.is_dead(cx.player_creature()) && cx.in_run() {
            // `Owner.RunState.CurrentMapPoint`
            let unknown = match (run::current_map_point(cx.g), cx.run().map.as_ref()) {
                (Some(p), Some(m)) => m.p(p).ty == sts2_core::map::MapPointType::Unknown,
                _ => false,
            };
            if unknown {
                let heal = cx.relic_var(RelicId::Planisphere, Var::Heal);
                CreatureCmd::heal(cx, cx.player_creature(), heal)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for Planisphere {
    fn is_allowed(&self, g: &Game) -> bool {
        helpers::is_before_act3_treasure_chest(g)
    }
}
