// PORT-STATUS: stub
//! `MawBank` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MawBank.cs`
//
// Hooks overridden in C#: AfterRoomEntered, AfterItemPurchased
// Other overrides: Rarity, ShouldFlashOnPlayer, IsUsedUp
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MawBank : RelicModel
// {
//     private bool _hasItemBeenBought;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(12));
//     public override bool ShouldFlashOnPlayer => false;
//     public override bool IsUsedUp => HasItemBeenBought;
//     [SavedProperty]
//     public bool HasItemBeenBought
//     {
//         get
//         {
//             return _hasItemBeenBought;
//         }
//         set
//         {
//             AssertMutable();
//             _hasItemBeenBought = value;
//             if (IsUsedUp)
//             {
//                 Status = RelicStatus.Disabled;
//             }
//         }
//     }
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (Owner.RunState.BaseRoom == room && !HasItemBeenBought)
//         {
//             Flash();
//             await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//         }
//     }
//     public override Task AfterItemPurchased(Player player, MerchantEntry itemPurchased, int goldSpent)
//     {
//         if (player != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (HasItemBeenBought)
//         {
//             return Task.CompletedTask;
//         }
//         if (goldSpent <= 0)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         HasItemBeenBought = true;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MawBank;

impl Hooks<RelicRef> for MawBank {}

impl RelicBehavior for MawBank {
    fn ported(&self) -> bool {
        false
    }
}
