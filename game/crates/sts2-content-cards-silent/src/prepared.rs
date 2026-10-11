// PORT-STATUS: stub
//! `Prepared` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Prepared.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Prepared : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     public Prepared()
//         : base(0, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         int cardCount = DynamicVars.Cards.IntValue;
//         await CardPileCmd.Draw(choiceContext, cardCount, Owner);
//         await CardCmd.Discard(choiceContext, await CardSelectCmd.FromHandForDiscard(choiceContext, Owner, new CardSelectorPrefs(CardSelectorPrefs.DiscardSelectionPrompt, cardCount), null, this));
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Prepared;

impl Hooks<CardUid> for Prepared {}

impl CardBehavior for Prepared {
    fn ported(&self) -> bool {
        false
    }
}
