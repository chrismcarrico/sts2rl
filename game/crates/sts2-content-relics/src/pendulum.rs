// PORT-STATUS: stub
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

impl Hooks<RelicRef> for Pendulum {}

impl RelicBehavior for Pendulum {
    fn ported(&self) -> bool {
        false
    }
}
