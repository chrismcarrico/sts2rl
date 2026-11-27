// PORT-STATUS: done
//! `SecretWeapon` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SecretWeapon.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SecretWeapon : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public SecretWeapon()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         CardModel cardModel = (await CardSelectCmd.FromCombatPile(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 1), context: choiceContext, pile: PileType.Draw.GetPile(Owner), player: Owner, filter: (CardModel c) => c.Type == CardType.Attack)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await CardPileCmd.Add(cardModel, PileType.Hand);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SecretWeapon;

impl Hooks<CardUid> for SecretWeapon {}

impl CardBehavior for SecretWeapon {
    fn on_play(&self, cx: &mut Cx, _me: CardUid, _play: &CardPlay) -> R {
        let filter = |g: &Game, c: CardUid| g.card(c).ty() == CardType::Attack;
        let card_model = CardSelectCmd::from_combat_pile(cx, cx.owner(_me), PileType::Draw, Prefs::source(1), Some(&filter))?.first().copied();
        if let Some(c) = card_model {
            CardPileCmd::add_to(cx, c, PileType::Hand)?;
        }
        Ok(())
    }
}
