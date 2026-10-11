// PORT-STATUS: stub
//! `EmotionChip` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/EmotionChip.cs`
//
// Hooks overridden in C#: AfterDamageReceived, AfterPlayerTurnStart, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class EmotionChip : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     private bool LostHpInPreviousTurn => CombatManager.Instance.History.Entries.OfType<DamageReceivedEntry>().Any((DamageReceivedEntry e) => e.Receiver == Owner.Creature && !e.Result.WasFullyBlocked && e.HappenedLastPlayerTurn(Owner));
//     public override Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!CombatManager.Instance.IsInProgress)
//         {
//             return Task.CompletedTask;
//         }
//         if (target != Owner.Creature)
//         {
//             return Task.CompletedTask;
//         }
//         if (result.UnblockedDamage <= 0)
//         {
//             return Task.CompletedTask;
//         }
//         Status = RelicStatus.Active;
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner)
//         {
//             return;
//         }
//         Status = RelicStatus.Normal;
//         if (!LostHpInPreviousTurn)
//         {
//             return;
//         }
//         Flash();
//         foreach (OrbModel orb in Owner.PlayerCombatState.OrbQueue.Orbs)
//         {
//             await OrbCmd.Passive(choiceContext, orb, null);
//             await Cmd.Wait(0.25f);
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EmotionChip;

impl Hooks<RelicRef> for EmotionChip {}

impl RelicBehavior for EmotionChip {
    fn ported(&self) -> bool {
        false
    }
}
