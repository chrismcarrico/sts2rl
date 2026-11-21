// PORT-STATUS: done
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
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let cards = CardFactory::get_distinct_for_combat(cx.g, cx.owner(me), &CardFactory::unlocked_cards_for(cx.g, CardPoolId::ColorlessCardPool), 3, Stream::CombatCardGeneration);
        if cx.card(me).is_upgraded() {
            CardCmd::upgrade_many(cx.g, &cards);
        }
        let card_model = CardSelectCmd::from_choose_a_card_screen(cx, cx.owner(me), &cards, true)?;
        if let Some(card_model) = card_model {
            CardPileCmd::add_generated_card_to_combat(cx, card_model, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}
