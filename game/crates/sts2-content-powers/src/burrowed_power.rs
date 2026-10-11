// PORT-STATUS: stub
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

impl Hooks<PowerRef> for BurrowedPower {}

impl PowerBehavior for BurrowedPower {
    fn ported(&self) -> bool {
        false
    }
}
