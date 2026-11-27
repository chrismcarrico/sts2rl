// PORT-STATUS: done
//! `Pendulum` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Pendulum.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart, AfterCombatEnd
// Other overrides: FlashSfx, Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Pendulum : RelicModel
// {
//     private const string _turnsKey = "Turns";
//     private bool _isActivating;
//     private int _turnsSeen;
//     public override string FlashSfx => "event:/sfx/ui/relic_activate_draw";
//     public override RelicRarity Rarity => RelicRarity.Common;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return TurnsSeen;
//             }
//             return DynamicVars["Turns"].IntValue;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(1),
//         new DynamicVar("Turns", 3m)
//     });
//     private bool IsActivating
//     {
//         get
//         {
//             return _isActivating;
//         }
//         set
//         {
//             AssertMutable();
//             _isActivating = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     [SavedProperty]
//     public int TurnsSeen
//     {
//         get
//         {
//             return _turnsSeen;
//         }
//         set
//         {
//             AssertMutable();
//             _turnsSeen = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner)
//         {
//             TurnsSeen = (TurnsSeen + 1) % DynamicVars["Turns"].IntValue;
//             Status = ((TurnsSeen == DynamicVars["Turns"].IntValue - 1) ? RelicStatus.Active : RelicStatus.Normal);
//             if (TurnsSeen == 0)
//             {
//                 TaskHelper.RunSafely(DoActivateVisuals());
//                 await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//             }
//         }
//     }
//     private async Task DoActivateVisuals()
//     {
//         IsActivating = true;
//         Flash();
//         await Cmd.Wait(1f);
//         IsActivating = false;
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Pendulum;

/// `TurnsSeen` (`[SavedProperty]`)
const TURNS_SEEN: usize = 0;
// DROPPED: `_isActivating` / `DoActivateVisuals`: flash and counter animation only.
// DROPPED(AfterCombatEnd): Status only.

hooks! { impl Hooks<RelicRef> for Pendulum {
    fn after_player_turn_start(&self, cx: &mut Cx, me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner) { ... }`
        if player != cx.owner(me) {
            return Ok(());
        }
        let turns = cx.relic_var(RelicId::Pendulum, Var::Turns).trunc_i32();
        let r = cx.relic_mut(me).unwrap();
        r.state[TURNS_SEEN] = (r.state[TURNS_SEEN] + 1) % turns;
        if r.state[TURNS_SEEN] == 0 {
            let cards = cx.relic_var(RelicId::Pendulum, Var::Cards);
            CardPileCmd::draw(cx, cx.owner(me), cards, false)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for Pendulum {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        Some(g.relic(me).unwrap().state[TURNS_SEEN])
    }
}
