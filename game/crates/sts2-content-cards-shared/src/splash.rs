// PORT-STATUS: stub
//! `Splash` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Splash.cs`
//
// Other overrides: OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Splash : CardModel
// {
//     private CardModel? _mockGeneratedCard;
//     public Splash()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         CardModel cardModel;
//         if (_mockGeneratedCard == null)
//         {
//             List<CardPoolModel> list = Owner.UnlockState.CharacterCardPools.ToList();
//             if (list.Count > 1)
//             {
//                 list.Remove(Owner.Character.CardPool);
//             }
//             IEnumerable<CardModel> cards = from c in list.SelectMany((CardPoolModel c) => c.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint))
//                 where c.Type == CardType.Attack
//                 select c;
//             List<CardModel> list2 = CardFactory.GetDistinctForCombat(Owner, cards, 3, Owner.RunState.Rng.CombatCardGeneration).ToList();
//             if (IsUpgraded)
//             {
//                 foreach (CardModel item in list2)
//                 {
//                     CardCmd.Upgrade(item);
//                 }
//             }
//             cardModel = await CardSelectCmd.FromChooseACardScreen(choiceContext, list2, Owner, canSkip: true);
//         }
//         else
//         {
//             cardModel = _mockGeneratedCard;
//             if (IsUpgraded)
//             {
//                 CardCmd.Upgrade(cardModel);
//             }
//         }
//         if (cardModel != null)
//         {
//             cardModel.SetToFreeThisTurn();
//             await CardPileCmd.AddGeneratedCardToCombat(cardModel, PileType.Hand, Owner);
//         }
//     }
//     public void MockGeneratedCard(CardModel card)
//     {
//         AssertMutable();
//         _mockGeneratedCard = card;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Splash;

impl Hooks<CardUid> for Splash {}

impl CardBehavior for Splash {
    fn ported(&self) -> bool {
        false
    }
}
