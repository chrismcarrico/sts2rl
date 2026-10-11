// PORT-STATUS: stub
//! `ColorlessPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/ColorlessPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class ColorlessPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Common;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         List<CardModel> cards = CardFactory.GetDistinctForCombat(Owner, ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint), 3, Owner.RunState.Rng.CombatCardGeneration).ToList();
//         CardModel cardModel = await CardSelectCmd.FromChooseACardScreen(choiceContext, cards, Owner, canSkip: true);
//         if (cardModel != null)
//         {
//             cardModel.SetToFreeThisTurn();
//             await CardPileCmd.AddGeneratedCardToCombat(cardModel, PileType.Hand, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ColorlessPotion;

impl Hooks<PotionRef> for ColorlessPotion {}

impl PotionBehavior for ColorlessPotion {
    fn ported(&self) -> bool {
        false
    }
}
