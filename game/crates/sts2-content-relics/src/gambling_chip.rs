// PORT-STATUS: done
//! `GamblingChip` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/GamblingChip.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class GamblingChip : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             List<CardModel> list = (await CardSelectCmd.FromHandForDiscard(choiceContext, Owner, new CardSelectorPrefs(SelectionScreenPrompt, 0, 999999999), null, this)).ToList();
//             if (list.Count != 0)
//             {
//                 await CardCmd.DiscardAndDraw(choiceContext, list, list.Count);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GamblingChip;

hooks! { impl Hooks<RelicRef> for GamblingChip {
    fn after_player_turn_start(&self, cx: &mut Cx, me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner && TurnNumber <= 1)`
        if player == cx.owner(me) && cx.combat().turn_number <= 1 {
            let list = CardSelectCmd::from_hand_for_discard(cx, cx.owner(me), Prefs::range(Prompt::Source, 0, 999_999_999), None, ModelRef::Relic(me))?;
            if !list.is_empty() {
                CardCmd::discard_and_draw(cx, &list, list.len() as i32)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for GamblingChip {}
