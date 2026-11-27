// PORT-STATUS: done
//! `Prophesize` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Prophesize.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Prophesize : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(6));
//     public Prophesize()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.AttackAnimDelay);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Prophesize;

impl Hooks<CardUid> for Prophesize {}

impl CardBehavior for Prophesize {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        Ok(())
    }
}
