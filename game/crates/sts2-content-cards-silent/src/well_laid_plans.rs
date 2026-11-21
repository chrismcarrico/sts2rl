// PORT-STATUS: done
//! `WellLaidPlans` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/WellLaidPlans.cs`
//
// Other overrides: MultiplayerConstraint, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class WellLaidPlans : CardModel
// {
//     private const string _retainAmount = "RetainAmount";
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.SingleplayerOnly;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Retain));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("RetainAmount", 1m));
//     public WellLaidPlans()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<WellLaidPlansPower>(choiceContext, Owner.Creature, DynamicVars["RetainAmount"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["RetainAmount"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WellLaidPlans;

impl Hooks<CardUid> for WellLaidPlans {}

impl CardBehavior for WellLaidPlans {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::WellLaidPlansPower, p, cx.card(me).var(Var::RetainAmount), Some(p), Some(me))?;
        Ok(())
    }
}
