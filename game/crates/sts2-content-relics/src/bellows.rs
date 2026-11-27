// PORT-STATUS: done
//! `Bellows` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Bellows.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Bellows : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (Owner.PlayerCombatState.TurnNumber > 1)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         CardCmd.Upgrade(PileType.Hand.GetPile(Owner).Cards, CardPreviewStyle.HorizontalLayout);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Bellows;

hooks! { impl Hooks<RelicRef> for Bellows {
    fn after_player_turn_start(&self, cx: &mut Cx, me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player != Owner) return ...;`
        if player != cx.owner(me) {
            return Ok(());
        }
        if cx.combat().turn_number > 1 {
            return Ok(());
        }
        // MP: `PileType.Hand.GetPile(Owner)`
        let hand = cx.pc(cx.owner(me)).hand.clone();
        CardCmd::upgrade_many(cx.g, &hand);
        Ok(())
    }
}}

impl RelicBehavior for Bellows {}
