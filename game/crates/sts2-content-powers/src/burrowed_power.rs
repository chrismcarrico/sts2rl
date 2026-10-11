// PORT-STATUS: done
//! `BurrowedPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BurrowedPower.cs`
//
// Hooks overridden in C#: ShouldClearBlock, AfterBlockBroken
// Other overrides: Type, StackType, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BurrowedPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override bool ShouldClearBlock(Creature creature)
//     {
//         if (Owner != creature)
//         {
//             return true;
//         }
//         return false;
//     }
//     public override async Task AfterBlockBroken(Creature creature)
//     {
//         if (creature == Owner)
//         {
//             MonsterModel monster = creature.Monster;
//             if (monster is Tunneler tunneler)
//             {
//                 await tunneler.GetStunned();
//                 await CreatureCmd.Stun(Owner, tunneler.StillDizzyMove, "BITE_MOVE");
//                 await PowerCmd.Remove<BurrowedPower>(Owner);
//             }
//         }
//     }
//     public override async Task AfterRemoved(Creature oldOwner)
//     {
//         await CreatureCmd.LoseBlock(oldOwner, 999999999m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BurrowedPower;

use crate::helpers_monsters_hive::{TUNNELER_IS_STUNNED, TUNNELER_STILL_DIZZY_MOVE};

hooks! { impl Hooks<PowerRef> for BurrowedPower {
    fn should_clear_block(&self, _g: &Game, me: PowerRef, creature: CreatureId) -> bool {
        if me.owner != creature {
            return true;
        }
        false
    }

    fn after_block_broken(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId) -> R {
        if creature == me.owner {
            if cx.creature(creature).monster_id() == Some(MonsterId::Tunneler) {
                // `tunneler.GetStunned()`: `IsStunned = true` (plus an animation).
                cx.monster_mut(creature).state[TUNNELER_IS_STUNNED] = 1;
                // `CreatureCmd.Stun(Owner, tunneler.StillDizzyMove, "BITE_MOVE")`
                monster::stun_internal_with(cx.g, me.owner, Some(TUNNELER_STILL_DIZZY_MOVE), Some("BITE_MOVE"));
                PowerCmd::remove_by_id(cx, me.owner, PowerId::BurrowedPower)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for BurrowedPower {
    fn after_removed(&self, cx: &mut Cx, _me: PowerRef, old_owner: CreatureId) -> R {
        CreatureCmd::lose_block(cx, old_owner, Dec::from_i32(999_999_999))
    }
}
