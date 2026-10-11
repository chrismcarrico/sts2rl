// PORT-STATUS: stub
//! `StratagemPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/StratagemPower.cs`
//
// Hooks overridden in C#: AfterShuffle
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class StratagemPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterShuffle(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner.Player)
//         {
//             return;
//         }
//         Flash();
//         foreach (CardModel item in await CardSelectCmd.FromCombatPile(choiceContext, PileType.Draw.GetPile(Owner.Player), Owner.Player, new CardSelectorPrefs(SelectionScreenPrompt, Amount)))
//         {
//             await CardPileCmd.Add(item, PileType.Hand);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StratagemPower;

impl Hooks<PowerRef> for StratagemPower {}

impl PowerBehavior for StratagemPower {
    fn ported(&self) -> bool {
        false
    }
}
