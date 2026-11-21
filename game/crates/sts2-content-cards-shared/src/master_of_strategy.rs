// PORT-STATUS: done
//! `MasterOfStrategy` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/MasterOfStrategy.cs`
//
// Other overrides: CanonicalKeywords, OnUpgrade, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class MasterOfStrategy : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public MasterOfStrategy()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MasterOfStrategy;

impl Hooks<CardUid> for MasterOfStrategy {}

impl CardBehavior for MasterOfStrategy {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        Ok(())
    }
}
