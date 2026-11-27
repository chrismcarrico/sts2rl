// PORT-STATUS: done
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

/// `LostHpInPreviousTurn`
fn lost_hp_in_previous_turn(g: &Game, me: RelicRef) -> bool {
    let owner = g.owner_creature(me);
    g.history().iter().any(|e| match &e.kind {
        HistoryKind::DamageReceived { result, .. } => result.receiver == owner && !result.was_fully_blocked && e.happened_last_player_turn(g),
        _ => false,
    })
}

// DROPPED(AfterDamageReceived): only sets `Status = RelicStatus.Active` and flashes.
// DROPPED(AfterCombatEnd): only resets `Status`.
hooks! { impl Hooks<RelicRef> for EmotionChip {
    fn after_player_turn_start(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player != Owner) return;`
        if player != cx.owner(_me) {
            return Ok(());
        }
        if !lost_hp_in_previous_turn(cx.g, _me) {
            return Ok(());
        }
        // `foreach (OrbModel orb in Owner.PlayerCombatState.OrbQueue.Orbs)`: the live queue (passives never change it).
        let mut i = 0;
        while i < cx.pc(player).orbs.len() {
            let orb = cx.pc(player).orbs[i].uid;
            OrbCmd::passive(cx, orb, None)?;
            i += 1;
        }
        Ok(())
    }
}}

impl RelicBehavior for EmotionChip {}
