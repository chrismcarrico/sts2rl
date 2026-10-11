// PORT-STATUS: stub
//! `Anointed` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Anointed.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Anointed : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Anointed()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         int count = CardPile.MaxCardsInHand - PileType.Hand.GetPile(Owner).Cards.Count;
//         List<CardModel> cards = PileType.Draw.GetPile(Owner).Cards.Where((CardModel c) => c.Rarity == CardRarity.Rare).TakeRandom(count, Owner.RunState.Rng.CombatCardSelection).ToList();
//         await CardPileCmd.Add(cards, PileType.Hand);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Retain);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Anointed;

impl Hooks<CardUid> for Anointed {}

impl CardBehavior for Anointed {
    fn ported(&self) -> bool {
        false
    }
}
