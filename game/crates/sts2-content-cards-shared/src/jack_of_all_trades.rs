// PORT-STATUS: done
//! `JackOfAllTrades` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/JackOfAllTrades.cs`
//
// Other overrides: CanonicalKeywords, OnUpgrade, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class JackOfAllTrades : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     public JackOfAllTrades()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         IEnumerable<CardModel> distinctForCombat = CardFactory.GetDistinctForCombat(Owner, from c in ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint)
//             where !(c is JackOfAllTrades)
//             select c, DynamicVars.Cards.IntValue, Owner.RunState.Rng.CombatCardGeneration);
//         foreach (CardModel item in distinctForCombat.ToList())
//         {
//             await CardPileCmd.AddGeneratedCardToCombat(item, PileType.Hand, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct JackOfAllTrades;

impl Hooks<CardUid> for JackOfAllTrades {}

impl CardBehavior for JackOfAllTrades {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let pool: Vec<CardId> =
            CardFactory::unlocked_cards_for(cx.g, CardPoolId::ColorlessCardPool).into_iter().filter(|c| *c != CardId::JackOfAllTrades).collect();
        let count = cx.card(me).var_int(Var::Cards).max(0) as usize;
        // `.ToList()`: all cards are created before the first is added.
        let distinct_for_combat = CardFactory::get_distinct_for_combat(cx.g, cx.owner(me), &pool, count, Stream::CombatCardGeneration);
        for item in distinct_for_combat {
            CardPileCmd::add_generated_card_to_combat(cx, item, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}
