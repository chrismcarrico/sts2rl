// PORT-STATUS: done
//! `Discovery` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Discovery.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Discovery : CardModel
// {
//     private CardModel? _mockSelectedCard;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Discovery()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         CardModel cardModel;
//         if (_mockSelectedCard == null)
//         {
//             List<CardModel> cards = CardFactory.GetDistinctForCombat(Owner, Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint), 3, Owner.RunState.Rng.CombatCardGeneration).ToList();
//             cardModel = await CardSelectCmd.FromChooseACardScreen(choiceContext, cards, Owner, canSkip: true);
//         }
//         else
//         {
//             cardModel = _mockSelectedCard;
//         }
//         if (cardModel != null)
//         {
//             cardModel.SetToFreeThisTurn();
//             await CardPileCmd.AddGeneratedCardToCombat(cardModel, PileType.Hand, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
//     public void MockSelectedCard(CardModel card)
//     {
//         AssertMutable();
//         _mockSelectedCard = card;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Discovery;

impl Hooks<CardUid> for Discovery {}

// DROPPED: `_mockSelectedCard` / `MockSelectedCard` (test injection only).
impl CardBehavior for Discovery {
    fn on_play(&self, cx: &mut Cx, _me: CardUid, _play: &CardPlay) -> R {
        let pool = CardFactory::character_cards(cx.g, cx.owner(_me));
        let cards = CardFactory::get_distinct_for_combat(cx.g, cx.owner(_me), &pool, 3, Stream::CombatCardGeneration);
        let card_model = CardSelectCmd::from_choose_a_card_screen(cx, cx.owner(_me), &cards, true)?;
        if let Some(c) = card_model {
            cx.card_mut(c).set_to_free_this_turn();
            CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}
