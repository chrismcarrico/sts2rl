// PORT-STATUS: stub
//! `Metamorphosis` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Metamorphosis.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Metamorphosis : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public Metamorphosis()
//         : base(2, CardType.Skill, CardRarity.Event, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         IEnumerable<CardModel> forCombat = CardFactory.GetForCombat(Owner, from c in Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint)
//             where c.Type == CardType.Attack
//             select c, DynamicVars.Cards.IntValue, Owner.RunState.Rng.CombatCardGeneration);
//         foreach (CardModel item in forCombat)
//         {
//             item.SetToFreeThisCombat();
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardToCombat(item, PileType.Draw, Owner, CardPilePosition.Random));
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Metamorphosis;

impl Hooks<CardUid> for Metamorphosis {}

impl CardBehavior for Metamorphosis {
    fn ported(&self) -> bool {
        false
    }
}
