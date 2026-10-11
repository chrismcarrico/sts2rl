// PORT-STATUS: stub
//! `SpectrumShiftPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SpectrumShiftPower.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SpectrumShiftPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner.Player)
//         {
//             List<CardModel> cards = CardFactory.GetDistinctForCombat(player, ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(player.UnlockState, player.RunState.CardMultiplayerConstraint), Amount, player.RunState.Rng.CombatCardGeneration).ToList();
//             await CardPileCmd.AddGeneratedCardsToCombat(cards, PileType.Hand, Owner.Player);
//             Flash();
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SpectrumShiftPower;

impl Hooks<PowerRef> for SpectrumShiftPower {}

impl PowerBehavior for SpectrumShiftPower {
    fn ported(&self) -> bool {
        false
    }
}
