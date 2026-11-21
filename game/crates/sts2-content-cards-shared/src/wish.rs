// PORT-STATUS: done
//! `Wish` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Wish.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Wish : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Wish()
//         : base(0, CardType.Skill, CardRarity.Ancient, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         CardModel cardModel = (await CardSelectCmd.FromCombatPile(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 1), context: choiceContext, pile: PileType.Draw.GetPile(Owner), player: Owner)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await CardPileCmd.Add(cardModel, PileType.Hand);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Retain);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Wish;

impl Hooks<CardUid> for Wish {}

impl CardBehavior for Wish {
    fn on_play(&self, cx: &mut Cx, _me: CardUid, _play: &CardPlay) -> R {
        let card_model = CardSelectCmd::from_combat_pile(cx, cx.owner(_me), PileType::Draw, Prefs::source(1), None)?.first().copied();
        if let Some(c) = card_model {
            CardPileCmd::add_to(cx, c, PileType::Hand)?;
        }
        Ok(())
    }
}
