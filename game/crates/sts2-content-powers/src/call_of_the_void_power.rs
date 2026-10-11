// PORT-STATUS: stub
//! `CallOfTheVoidPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CallOfTheVoidPower.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CallOfTheVoidPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Ethereal));
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player != Owner.Player)
//         {
//             return;
//         }
//         IReadOnlyList<CardModel> readOnlyList = Owner.Player.Character.CardPool.GetUnlockedCards(player.UnlockState, player.RunState.CardMultiplayerConstraint).Where((CardModel c) =>
//         {
//             CardRarity rarity = c.Rarity;
//             bool flag = ((rarity == CardRarity.Basic || rarity == CardRarity.Ancient) ? true : false);
//             return !flag;
//         }).ToList();
//         if (readOnlyList.Count > 0)
//         {
//             CardModel[] array = new CardModel[Amount];
//             Rng combatCardGeneration = Owner.Player.RunState.Rng.CombatCardGeneration;
//             for (int num = 0; num < Amount; num++)
//             {
//                 CardCmd.ApplyKeyword(array[num] = CardFactory.GetDistinctForCombat(player, readOnlyList, 1, combatCardGeneration).First(), CardKeyword.Ethereal);
//             }
//             Flash();
//             await CardPileCmd.AddGeneratedCardsToCombat(array, PileType.Hand, Owner.Player);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CallOfTheVoidPower;

impl Hooks<PowerRef> for CallOfTheVoidPower {}

impl PowerBehavior for CallOfTheVoidPower {
    fn ported(&self) -> bool {
        false
    }
}
