// PORT-STATUS: done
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
    fn on_play(&self, cx: &mut Cx, _me: CardUid, _play: &CardPlay) -> R {
        let count = crate::helpers_cards_shared::free_hand_slots(cx.g);
        // `TakeRandom(count, rng)` is `ToList().UnstableShuffle(rng).Take(count)`: the whole list is shuffled.
        let mut cards: Vec<CardUid> = cx.combat().draw.iter().copied().filter(|c| cx.card(*c).rarity() == CardRarity::Rare).collect();
        cx.rng(Stream::CombatCardSelection).shuffle(&mut cards);
        cards.truncate(count.max(0) as usize);
        CardPileCmd::add_many(cx, &cards, PileType::Hand, CardPilePosition::Bottom, None)?;
        Ok(())
    }
}
