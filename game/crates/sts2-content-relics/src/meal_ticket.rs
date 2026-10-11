// PORT-STATUS: done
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

use crate::helpers_relics_run as helpers;

pub struct MealTicket;

hooks! { impl Hooks<RelicRef> for MealTicket {
    fn after_room_entered(&self, cx: &mut Cx, _me: RelicRef, room: &RoomInfo) -> R {
        if !cx.is_dead(cx.player_creature()) && room.room_type == RoomType::Shop {
            let heal = cx.relic_var(RelicId::MealTicket, Var::Heal);
            CreatureCmd::heal(cx, cx.player_creature(), heal)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for MealTicket {
    fn is_allowed(&self, g: &Game) -> bool {
        helpers::is_before_act3_treasure_chest(g)
    }
}
