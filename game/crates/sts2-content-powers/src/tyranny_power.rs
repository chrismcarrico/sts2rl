// PORT-STATUS: stub
//! `TyrannyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TyrannyPower.cs`
//
// Hooks overridden in C#: ModifyHandDraw, AfterPlayerTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TyrannyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner.Player)
//         {
//             return count;
//         }
//         return count + (decimal)Amount;
//     }
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner.Player)
//         {
//             return;
//         }
//         foreach (CardModel item in await CardSelectCmd.FromHand(choiceContext, player, new CardSelectorPrefs(CardSelectorPrefs.ExhaustSelectionPrompt, Amount), null, this))
//         {
//             await CardCmd.Exhaust(choiceContext, item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TyrannyPower;

impl Hooks<PowerRef> for TyrannyPower {}

impl PowerBehavior for TyrannyPower {
    fn ported(&self) -> bool {
        false
    }
}
