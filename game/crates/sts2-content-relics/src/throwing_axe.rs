// PORT-STATUS: stub
//! `ThrowingAxe` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ThrowingAxe.cs`
//
// Hooks overridden in C#: AfterRoomEntered, ModifyCardPlayCount, AfterModifyingCardPlayCount, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ThrowingAxe : RelicModel
// {
//     private bool _usedThisCombat;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     private bool UsedThisCombat
//     {
//         get
//         {
//             return _usedThisCombat;
//         }
//         set
//         {
//             AssertMutable();
//             _usedThisCombat = value;
//         }
//     }
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is CombatRoom))
//         {
//             return Task.CompletedTask;
//         }
//         UsedThisCombat = false;
//         Status = RelicStatus.Active;
//         return Task.CompletedTask;
//     }
//     public override int ModifyCardPlayCount(CardModel card, Creature? target, int playCount)
//     {
//         if (UsedThisCombat)
//         {
//             return playCount;
//         }
//         if (card.Owner != Owner)
//         {
//             return playCount;
//         }
//         return playCount + 1;
//     }
//     public override Task AfterModifyingCardPlayCount(CardModel card)
//     {
//         UsedThisCombat = true;
//         Flash();
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         UsedThisCombat = false;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ThrowingAxe;

impl Hooks<RelicRef> for ThrowingAxe {}

impl RelicBehavior for ThrowingAxe {
    fn ported(&self) -> bool {
        false
    }
}
