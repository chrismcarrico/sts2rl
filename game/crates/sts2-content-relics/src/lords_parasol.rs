// PORT-STATUS: blocked
//! `LordsParasol` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LordsParasol.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LordsParasol : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is MerchantRoom merchantRoom))
//         {
//             return Task.CompletedTask;
//         }
//         TaskHelper.RunSafely(PurchaseEverything(merchantRoom.GetLocalInventory()));
//         return Task.CompletedTask;
//     }
//     private async Task PurchaseEverything(MerchantInventory inventory)
//     {
//         if (inventory.Player != Owner)
//         {
//             return;
//         }
//         bool uiBlocked = false;
//         try
//         {
//             if (TestMode.IsOff)
//             {
//                 NRun.Instance.GlobalUi.TopBar.Map.Disable();
//                 NRun.Instance.GlobalUi.TopBar.Deck.Disable();
//                 NMapScreen.Instance.SetTravelEnabled(enabled: false);
//                 await NRun.Instance.AwaitProcessFrame();
//                 uiBlocked = true;
//                 NMerchantRoom.Instance.Inventory.BlockInput();
//                 await Cmd.Wait(0.75f);
//                 NMerchantRoom.Instance.Inventory.Open();
//                 await Cmd.Wait(1f);
//             }
//             foreach (MerchantCardEntry characterCardEntry in inventory.CharacterCardEntries)
//             {
//                 if (!characterCardEntry.IsStocked)
//                 {
//                     string text = characterCardEntry.CreationResult?.Card.Id.Entry ?? "NULL";
//                     SentryService.CaptureMessage("LordsParasol tried to buy an out-of-stock character card: " + text);
//                 }
//                 else
//                 {
//                     await characterCardEntry.OnTryPurchaseWrapper(inventory, ignoreCost: true);
//                     await Cmd.Wait(0.25f);
//                 }
//             }
//             foreach (MerchantCardEntry colorlessCardEntry in inventory.ColorlessCardEntries)
//             {
//                 if (!colorlessCardEntry.IsStocked)
//                 {
//                     string text2 = colorlessCardEntry.CreationResult?.Card.Id.Entry ?? "NULL";
//                     SentryService.CaptureMessage("LordsParasol tried to buy an out-of-stock colorless card: " + text2);
//                 }
//                 else
//                 {
//                     await colorlessCardEntry.OnTryPurchaseWrapper(inventory, ignoreCost: true);
//                     await Cmd.Wait(0.25f);
//                 }
//             }
//             foreach (MerchantRelicEntry relicEntry in inventory.RelicEntries)
//             {
//                 NRun.Instance.GlobalUi.TopBar.Map.Enable();
//                 NRun.Instance.GlobalUi.TopBar.Deck.Enable();
//                 await relicEntry.OnTryPurchaseWrapper(inventory, ignoreCost: true);
//                 NRun.Instance.GlobalUi.TopBar.Deck.Disable();
//                 NRun.Instance.GlobalUi.TopBar.Map.Disable();
//                 await Cmd.Wait(0.25f);
//             }
//             foreach (MerchantPotionEntry potionEntry in inventory.PotionEntries)
//             {
//                 await potionEntry.OnTryPurchaseWrapper(inventory, ignoreCost: true);
//                 await Cmd.Wait(0.25f);
//             }
//         }
//         finally
//         {
//             if (uiBlocked)
//             {
//                 NMerchantRoom.Instance.Inventory.UnblockInput();
//                 NRun.Instance.GlobalUi.TopBar.Map.Enable();
//                 NRun.Instance.GlobalUi.TopBar.Deck.Enable();
//                 NMapScreen.Instance.SetTravelEnabled(enabled: true);
//             }
//         }
//         if (inventory.CardRemovalEntry != null)
//         {
//             NMapScreen.Instance.SetTravelEnabled(enabled: false);
//             await inventory.CardRemovalEntry.OnTryPurchaseWrapper(inventory, ignoreCost: true, cancelable: false);
//             NMapScreen.Instance.SetTravelEnabled(enabled: true);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LordsParasol;

hooks! { impl Hooks<RelicRef> for LordsParasol {
    fn after_room_entered(&self, _cx: &mut Cx, _me: RelicRef, room: &RoomInfo) -> R {
        if room.room_type != RoomType::Shop {
            return Ok(());
        }
        // BLOCKED(core): merchant-purchase-ignore-cost. `PurchaseEverything(inventory)` calls
        // `OnTryPurchaseWrapper(inventory, ignoreCost: true)` on every character card, colorless card,
        // relic and potion entry, then on the card-removal entry (`cancelable: false`); `shop::try_purchase`
        // is private and has no `ignoreCost`.
        Ok(())
    }
}}

impl RelicBehavior for LordsParasol {
    fn ported(&self) -> bool {
        false
    }
}
