// PORT-STATUS: done
//! `Scrawl` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Scrawl.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Scrawl : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Scrawl()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         int num = CardPile.MaxCardsInHand - Owner.PlayerCombatState.Hand.Cards.Count;
//         await CardPileCmd.Draw(choiceContext, num, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Retain);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Scrawl;

impl Hooks<CardUid> for Scrawl {}

impl CardBehavior for Scrawl {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let num = crate::helpers_cards_shared::free_hand_slots(cx.g, me);
        CardPileCmd::draw(cx, cx.owner(me), Dec::from_i32(num), false)?;
        Ok(())
    }
}
