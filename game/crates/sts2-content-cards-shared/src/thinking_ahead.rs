// PORT-STATUS: done
//! `ThinkingAhead` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ThinkingAhead.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ThinkingAhead : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public ThinkingAhead()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//         CardModel cardModel = (await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 1), context: choiceContext, player: Owner, filter: null, source: this)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await CardPileCmd.Add(cardModel, PileType.Draw, CardPilePosition.Top);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ThinkingAhead;

impl Hooks<CardUid> for ThinkingAhead {}

impl CardBehavior for ThinkingAhead {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        let card_model = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::source(1), None, ModelRef::Card(me))?.first().copied();
        if let Some(c) = card_model {
            CardPileCmd::add(cx, c, PileType::Draw, CardPilePosition::Top, None)?;
        }
        Ok(())
    }
}
