// PORT-STATUS: done
//! `WellLaidPlansPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/WellLaidPlansPower.cs`
//
// Hooks overridden in C#: BeforeFlushLate
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class WellLaidPlansPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeFlushLate(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner.Player || !Hook.ShouldFlush(player.Creature.CombatState, player))
//         {
//             return;
//         }
//         List<CardModel> list = (await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 0, Amount), context: choiceContext, player: Owner.Player, filter: RetainFilter, source: this)).ToList();
//         if (list.Count == 0)
//         {
//             return;
//         }
//         foreach (CardModel item in list)
//         {
//             item.GiveSingleTurnRetain();
//         }
//     }
//     private bool RetainFilter(CardModel card)
//     {
//         return !card.ShouldRetainThisTurn;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `RetainFilter`
fn retain_filter(g: &Game, card: CardUid) -> bool {
    !card::should_retain_this_turn(g, card)
}

pub struct WellLaidPlansPower;

hooks! { impl Hooks<PowerRef> for WellLaidPlansPower {
    fn before_flush_late(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player != Owner.Player || !Hook.ShouldFlush(player.Creature.CombatState, player)) return;`
        if cx.owner_of(me) != Some(player) || !hook::should_flush(cx.g, player) {
            return Ok(());
        }
        let amount = cx.power(me).amount;
        let list = CardSelectCmd::from_hand(cx, player, Prefs::range(Prompt::Source, 0, amount), Some(&retain_filter), ModelRef::Power(me))?;
        if list.is_empty() {
            return Ok(());
        }
        for item in list {
            // item.GiveSingleTurnRetain()
            cx.card_mut(item).single_turn_retain = true;
        }
        Ok(())
    }

}}

impl PowerBehavior for WellLaidPlansPower {}
