// PORT-STATUS: done
//! `MysteriousKnight` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/MysteriousKnight.cs`
//
// Other overrides: AfterAddedToRoom
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public class MysteriousKnight : FlailKnight
// {
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 6m, Creature, null);
//         await PowerCmd.Apply<PlatingPower>(new ThrowingPlayerChoiceContext(), Creature, 6m, Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::monsters::flail_knight::FlailKnight;

pub struct MysteriousKnight;

// `MysteriousKnight : FlailKnight`: the move graph is FlailKnight's (FlailKnight overrides no hooks).
impl Hooks<CreatureId> for MysteriousKnight {}

impl MonsterBehavior for MysteriousKnight {
    fn graph(&self, g: &Game, me: CreatureId) -> &'static MoveGraph {
        MonsterBehavior::graph(&FlailKnight, g, me)
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        // base.AfterAddedToRoom()
        MonsterBehavior::after_added_to_room(&FlailKnight, cx, me)?;
        PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(6), Some(me), None)?;
        PowerCmd::apply(cx, PowerId::PlatingPower, me, Dec::from_i32(6), Some(me), None)?;
        Ok(())
    }
}
