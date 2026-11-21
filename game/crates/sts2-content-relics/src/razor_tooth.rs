// PORT-STATUS: done
//! `RazorTooth` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RazorTooth.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RazorTooth : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         CardType type = cardPlay.Card.Type;
//         if ((uint)(type - 1) > 1u)
//         {
//             return Task.CompletedTask;
//         }
//         if (!cardPlay.Card.IsUpgradable)
//         {
//             return Task.CompletedTask;
//         }
//         CardCmd.Upgrade(cardPlay.Card);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RazorTooth;

hooks! { impl Hooks<RelicRef> for RazorTooth {
    fn after_card_played(&self, cx: &mut Cx, _me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner) return;`
        if cx.card(play.card).owner != cx.owner(_me) {
            return Ok(());
        }
        // `(uint)(type - 1) > 1u`: neither Attack nor Skill.
        if !matches!(cx.card(play.card).ty(), CardType::Attack | CardType::Skill) {
            return Ok(());
        }
        if !cx.card(play.card).is_upgradable() {
            return Ok(());
        }
        CardCmd::upgrade(cx.g, play.card);
        Ok(())
    }
}}

impl RelicBehavior for RazorTooth {}
