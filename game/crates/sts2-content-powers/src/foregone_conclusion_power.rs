// PORT-STATUS: stub
//! `ForegoneConclusionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ForegoneConclusionPower.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ForegoneConclusionPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner.Player)
//         {
//             await CardPileCmd.ShuffleIfNecessary(choiceContext, Owner.Player);
//             await CardPileCmd.Add(await CardSelectCmd.FromCombatPile(choiceContext, PileType.Draw.GetPile(Owner.Player), Owner.Player, new CardSelectorPrefs(SelectionScreenPrompt, Amount)), PileType.Hand);
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ForegoneConclusionPower;

impl Hooks<PowerRef> for ForegoneConclusionPower {}

impl PowerBehavior for ForegoneConclusionPower {
    fn ported(&self) -> bool {
        false
    }
}
