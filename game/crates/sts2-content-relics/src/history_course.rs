// PORT-STATUS: done
//! `HistoryCourse` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/HistoryCourse.cs`
//
// Hooks overridden in C#: AfterAutoPrePlayPhaseEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class HistoryCourse : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override async Task AfterAutoPrePlayPhaseEntered(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner || Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             return;
//         }
//         CardModel cardModel = CombatManager.Instance.History.CardPlaysFinished.LastOrDefault((CardPlayFinishedEntry e) =>
//         {
//             bool flag = e.CardPlay.Card.Owner == Owner && e.HappenedLastPlayerTurn(Owner);
//             bool flag2 = flag;
//             if (flag2)
//             {
//                 CardType type = e.CardPlay.Card.Type;
//                 bool flag3 = (uint)(type - 1) <= 1u;
//                 flag2 = flag3;
//             }
//             return flag2 && !e.CardPlay.Card.IsDupe;
//         })?.CardPlay.Card;
//         if (cardModel != null)
//         {
//             Flash();
//             await CardCmd.AutoPlay(choiceContext, cardModel.CreateDupe(), null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HistoryCourse;

hooks! { impl Hooks<RelicRef> for HistoryCourse {
    fn after_auto_pre_play_phase_entered(&self, cx: &mut Cx, me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player != Owner || Owner.PlayerCombatState.TurnNumber == 1) return;`
        let owner = cx.owner(me);
        if player != owner || cx.combat().turn_number == 1 {
            return Ok(());
        }
        let card = cx
            .card_plays_finished()
            .filter(|(e, play)| {
                // MP: `e.CardPlay.Card.Owner == Owner && e.HappenedLastPlayerTurn(Owner)`
                cx.card(play.card).owner == owner && e.happened_last_player_turn(cx.g) && matches!(cx.card(play.card).ty(), CardType::Attack | CardType::Skill) && !cx.card(play.card).is_dupe
            })
            .last()
            .map(|(_, play)| play.card);
        if let Some(card) = card {
            let dupe = card::create_dupe(cx.g, card);
            CardCmd::auto_play(cx, dupe, None, AutoPlayType::Default, false)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for HistoryCourse {}
