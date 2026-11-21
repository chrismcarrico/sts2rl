// PORT-STATUS: done
//! `Parse` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Parse.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Parse : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Ethereal);
//     public Parse()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.IntValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Parse;

impl Hooks<CardUid> for Parse {}

impl CardBehavior for Parse {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        CardPileCmd::draw(cx, cx.owner(me), Dec::from_i32(cx.card(me).var_int(Var::Cards)), false)?;
        Ok(())
    }
}
