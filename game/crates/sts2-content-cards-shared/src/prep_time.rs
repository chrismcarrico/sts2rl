// PORT-STATUS: done
//! `PrepTime` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/PrepTime.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class PrepTime : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<PrepTimePower>(4m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<VigorPower>());
//     public PrepTime()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<PrepTimePower>(choiceContext, Owner.Creature, DynamicVars["PrepTimePower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["PrepTimePower"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PrepTime;

impl Hooks<CardUid> for PrepTime {}

impl CardBehavior for PrepTime {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let amount = cx.card(me).var(Var::PrepTimePower);
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::PrepTimePower, amount)?;
        Ok(())
    }
}
