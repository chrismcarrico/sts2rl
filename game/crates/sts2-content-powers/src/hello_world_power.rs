// PORT-STATUS: stub
//! `HelloWorldPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HelloWorldPower.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HelloWorldPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner.Player && AmountOnTurnStart >= 1)
//         {
//             Flash();
//             IEnumerable<CardModel> distinctForCombat = CardFactory.GetDistinctForCombat(Owner.Player, from c in Owner.Player.Character.CardPool.GetUnlockedCards(Owner.Player.UnlockState, Owner.Player.RunState.CardMultiplayerConstraint)
//                 where c.Rarity == CardRarity.Common
//                 select c, AmountOnTurnStart, Owner.Player.RunState.Rng.CombatCardGeneration);
//             await CardPileCmd.AddGeneratedCardsToCombat(distinctForCombat, PileType.Hand, Owner.Player);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HelloWorldPower;

impl Hooks<PowerRef> for HelloWorldPower {}

impl PowerBehavior for HelloWorldPower {
    fn ported(&self) -> bool {
        false
    }
}
