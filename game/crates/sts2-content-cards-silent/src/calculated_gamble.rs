// PORT-STATUS: done
//! `CalculatedGamble` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CalculatedGamble.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CalculatedGamble : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public CalculatedGamble()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         IEnumerable<CardModel> cards = PileType.Hand.GetPile(Owner).Cards;
//         int cardsToDraw = cards.Count();
//         await CardCmd.DiscardAndDraw(choiceContext, cards, cardsToDraw);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Retain);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CalculatedGamble;

impl Hooks<CardUid> for CalculatedGamble {}

impl CardBehavior for CalculatedGamble {
    fn on_play(&self, cx: &mut Cx, _me: CardUid, _play: &CardPlay) -> R {
        // `DiscardAndDraw` snapshots the (live) hand with `ToList()` before discarding.
        let cards = cx.pc(cx.owner(_me)).hand.clone();
        let cards_to_draw = cards.len() as i32;
        CardCmd::discard_and_draw(cx, &cards, cards_to_draw)?;

        Ok(())
    }
}
