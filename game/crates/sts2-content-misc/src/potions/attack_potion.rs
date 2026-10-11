// PORT-STATUS: stub
//! `AttackPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/AttackPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class AttackPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Common;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         List<CardModel> cards = CardFactory.GetDistinctForCombat(Owner, from c in Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint)
//             where c.Type == CardType.Attack
//             select c, 3, Owner.RunState.Rng.CombatCardGeneration).ToList();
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

pub struct AttackPotion;

impl Hooks<PotionRef> for AttackPotion {}

impl PotionBehavior for AttackPotion {
    fn ported(&self) -> bool {
        false
    }
}
