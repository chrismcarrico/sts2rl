// PORT-STATUS: done
//! `RunicPyramid` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RunicPyramid.cs`
//
// Hooks overridden in C#: ShouldFlush
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RunicPyramid : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool ShouldFlush(Player player)
//     {
//         if (player != Owner)
//         {
//             return true;
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RunicPyramid;

hooks! { impl Hooks<RelicRef> for RunicPyramid {
    fn should_flush(&self, g: &Game, me: RelicRef, player: PlayerId) -> bool {
        // MP: `if (player != Owner) return true; return false;`
        player != g.owner(me)
    }
}}

impl RelicBehavior for RunicPyramid {}
