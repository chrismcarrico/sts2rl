// PORT-STATUS: done
//! `ConfusedPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ConfusedPower.cs`
//
// Hooks overridden in C#: AfterCardDrawn
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ConfusedPower : PowerModel
// {
//     private int _testEnergyCostOverride = -1;
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public int TestEnergyCostOverride
//     {
//         private get
//         {
//             return _testEnergyCostOverride;
//         }
//         set
//         {
//             TestMode.AssertOn();
//             AssertMutable();
//             _testEnergyCostOverride = value;
//         }
//     }
//     public override Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card.Owner != Owner.Player)
//         {
//             return Task.CompletedTask;
//         }
//         if (card.EnergyCost.Canonical < 0)
//         {
//             return Task.CompletedTask;
//         }
//         int cost = NextEnergyCost();
//         card.EnergyCost.SetThisCombat(cost);
//         NCard.FindOnTable(card)?.PlayRandomizeCostAnim();
//         return Task.CompletedTask;
//     }
//     private int NextEnergyCost()
//     {
//         if (TestEnergyCostOverride >= 0)
//         {
//             return TestEnergyCostOverride;
//         }
//         return Owner.Player.RunState.Rng.CombatEnergyCosts.NextInt(4);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ConfusedPower;

hooks! { impl Hooks<PowerRef> for ConfusedPower {
    fn after_card_drawn(&self, cx: &mut Cx, me: PowerRef, card: CardUid, _from_hand_draw: bool) -> R {
        // MP: `if (card.Owner != Owner.Player) return;`
        if cx.player_of(me.owner) != Some(cx.card(card).owner) {
            return Ok(());
        }
        if cx.card(card).cost.canonical < 0 {
            return Ok(());
        }
        // NextEnergyCost(): `TestEnergyCostOverride` is test-only (default -1).
        let cost = cx.rng(Stream::CombatEnergyCosts).next_int(4);
        cx.card_mut(card).cost.set_this_combat(cost, false);
        Ok(())
    }
}}

impl PowerBehavior for ConfusedPower {}
