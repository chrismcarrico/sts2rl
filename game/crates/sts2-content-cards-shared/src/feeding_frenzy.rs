// PORT-STATUS: done
//! `FeedingFrenzy` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/FeedingFrenzy.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class FeedingFrenzy : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(5m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public FeedingFrenzy()
//         : base(0, CardType.Skill, CardRarity.Event, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         decimal baseValue = DynamicVars.Strength.BaseValue;
//         await PowerCmd.Apply<FeedingFrenzyPower>(choiceContext, Owner.Creature, baseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Strength.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FeedingFrenzy;

impl Hooks<CardUid> for FeedingFrenzy {}

impl CardBehavior for FeedingFrenzy {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let base_value = cx.card(me).var(Var::StrengthPower);
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::FeedingFrenzyPower, base_value)?;
        Ok(())
    }
}
