// PORT-STATUS: stub
//! `Quasar` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Quasar.cs`
//
// Other overrides: CanonicalStarCost, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Quasar : CardModel
// {
//     public override int CanonicalStarCost => 2;
//     public Quasar()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         List<CardModel> cards = CardFactory.GetDistinctForCombat(Owner, ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint), 3, Owner.RunState.Rng.CombatCardGeneration).ToList();
//         if (IsUpgraded)
//         {
//             CardCmd.Upgrade(cards, CardPreviewStyle.HorizontalLayout);
//         }
//         CardModel cardModel = await CardSelectCmd.FromChooseACardScreen(choiceContext, cards, Owner, canSkip: true);
//         if (cardModel != null)
//         {
//             await CardPileCmd.AddGeneratedCardToCombat(cardModel, PileType.Hand, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Quasar;

impl Hooks<CardUid> for Quasar {}

impl CardBehavior for Quasar {
    fn ported(&self) -> bool {
        false
    }
}
