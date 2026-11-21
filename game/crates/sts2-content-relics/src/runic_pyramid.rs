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
    fn should_flush(&self, _g: &Game, _me: RelicRef, _player: PlayerId) -> bool {
        false
    }
}}

impl RelicBehavior for RunicPyramid {}
