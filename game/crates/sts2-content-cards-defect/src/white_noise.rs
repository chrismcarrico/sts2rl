// PORT-STATUS: done
//! `WhiteNoise` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/WhiteNoise.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class WhiteNoise : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public WhiteNoise()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         CardModel cardModel = CardFactory.GetDistinctForCombat(Owner, from c in Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint)
//             where c.Type == CardType.Power
//             select c, 1, Owner.RunState.Rng.CombatCardGeneration).FirstOrDefault();
//         if (cardModel != null)
//         {
//             cardModel.SetToFreeThisTurn();
//             await CardPileCmd.AddGeneratedCardToCombat(cardModel, PileType.Hand, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WhiteNoise;

impl Hooks<CardUid> for WhiteNoise {}

impl CardBehavior for WhiteNoise {
    fn on_play(&self, cx: &mut Cx, _me: CardUid, _play: &CardPlay) -> R {
        let pool: Vec<CardId> = CardFactory::character_cards(cx.g, cx.owner(_me)).into_iter().filter(|c| c.def().ty == CardType::Power).collect();
        let card_model = CardFactory::get_distinct_for_combat(cx.g, cx.owner(_me), &pool, 1, Stream::CombatCardGeneration).first().copied();
        if let Some(c) = card_model {
            cx.card_mut(c).set_to_free_this_turn();
            CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}
