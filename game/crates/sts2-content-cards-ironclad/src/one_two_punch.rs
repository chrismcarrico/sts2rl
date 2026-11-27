// PORT-STATUS: done
//! `OneTwoPunch` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/OneTwoPunch.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class OneTwoPunch : CardModel
// {
//     private const string _attacksKey = "Attacks";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Attacks", 1m));
//     public OneTwoPunch()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<OneTwoPunchPower>(choiceContext, Owner.Creature, DynamicVars["Attacks"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["Attacks"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct OneTwoPunch;

impl Hooks<CardUid> for OneTwoPunch {}

impl CardBehavior for OneTwoPunch {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::OneTwoPunchPower, cx.owner_creature(me), cx.card(me).var(Var::Attacks), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
