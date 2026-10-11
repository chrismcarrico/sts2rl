// PORT-STATUS: done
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

/// `ModelDb.AllCharacters` order, which `UnlockState.Characters` keeps (every character is
/// treated as unlocked).
const ALL_CHARACTERS: [CharacterId; 5] =
    [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Regent, CharacterId::Necrobinder, CharacterId::Defect];

impl Hooks<CardUid> for Splash {}

// DROPPED: `_mockGeneratedCard` / `MockGeneratedCard` (test injection only).
impl CardBehavior for Splash {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        // Owner.UnlockState.CharacterCardPools
        let mut list: Vec<CardPoolId> = ALL_CHARACTERS.iter().filter_map(|c| c.def().card_pool).collect();
        if list.len() > 1 {
            let own = cx.player.character.def().card_pool;
            if let Some(i) = list.iter().position(|p| Some(*p) == own) {
                list.remove(i);
            }
        }
        let cards: Vec<CardId> =
            list.iter().flat_map(|p| CardFactory::unlocked_cards(*p)).filter(|c| c.def().ty == CardType::Attack).collect();
        let list2 = CardFactory::get_distinct_for_combat(cx.g, &cards, 3, Stream::CombatCardGeneration);
        if cx.card(me).is_upgraded() {
            for &item in &list2 {
                CardCmd::upgrade(cx.g, item);
            }
        }
        let card_model = CardSelectCmd::from_choose_a_card_screen(cx, &list2, true)?;
        if let Some(c) = card_model {
            cx.card_mut(c).set_to_free_this_turn();
            CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}
