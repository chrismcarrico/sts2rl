// PORT-STATUS: done
//! `Enlightenment` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Enlightenment.cs`
//
// Other overrides: CanonicalKeywords, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Enlightenment : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Enlightenment()
//         : base(0, CardType.Skill, CardRarity.Event, TargetType.Self)
//     {
//     }
//     protected override Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         foreach (CardModel card in PileType.Hand.GetPile(Owner).Cards)
//         {
//             if (IsUpgraded)
//             {
//                 card.EnergyCost.SetThisCombat(1, reduceOnly: true);
//             }
//             else
//             {
//                 card.EnergyCost.SetThisTurnOrUntilPlayed(1, reduceOnly: true);
//             }
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Enlightenment;

impl Hooks<CardUid> for Enlightenment {}

impl CardBehavior for Enlightenment {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let upgraded = cx.card(me).is_upgraded();
        for card in cx.pc(cx.owner(me)).hand.clone() {
            if upgraded {
                cx.card_mut(card).cost.set_this_combat(1, true);
            } else {
                cx.card_mut(card).cost.set_this_turn_or_until_played(1, true);
            }
        }
        Ok(())
    }
}
