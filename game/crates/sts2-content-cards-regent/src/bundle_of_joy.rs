// PORT-STATUS: done
//! `BundleOfJoy` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BundleOfJoy.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BundleOfJoy : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public BundleOfJoy()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         IEnumerable<CardModel> distinctForCombat = CardFactory.GetDistinctForCombat(Owner, ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(Owner.UnlockState, RunState.CardMultiplayerConstraint), DynamicVars.Cards.IntValue, Owner.RunState.Rng.CombatCardGeneration);
//         foreach (CardModel item in distinctForCombat)
//         {
//             await CardPileCmd.AddGeneratedCardToCombat(item, PileType.Hand, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;


pub struct BundleOfJoy;

impl Hooks<CardUid> for BundleOfJoy {}

impl CardBehavior for BundleOfJoy {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        // LAZY: the C# enumerable shuffles on the first `MoveNext` and creates each card just before
        // it is added. The shuffle is still the first thing that happens; only creation is eager here.
        let n = cx.card(me).var_int(Var::Cards).max(0) as usize;
        let distinct_for_combat = CardFactory::get_distinct_for_combat(cx.g, cx.owner(me), &CardFactory::unlocked_cards_for(cx.g, CardPoolId::ColorlessCardPool), n, Stream::CombatCardGeneration);
        for item in distinct_for_combat {
            CardPileCmd::add_generated_card_to_combat(cx, item, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}
