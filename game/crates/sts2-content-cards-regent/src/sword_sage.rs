// PORT-STATUS: done
//! `SwordSage` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SwordSage.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SwordSage : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             List<IHoverTip> list = new List<IHoverTip>();
//             list.AddRange(HoverTipFactory.FromCardWithCardHoverTips<SovereignBlade>());
//             list.Add(HoverTipFactory.Static(StaticHoverTip.ReplayStatic));
//             return new _003C_003Ez__ReadOnlyList<IHoverTip>(list);
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<SwordSagePower>(1m));
//     public SwordSage()
//         : base(2, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<SwordSagePower>(choiceContext, Owner.Creature, DynamicVars["SwordSagePower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::cmd::power::apply_self;

pub struct SwordSage;

impl Hooks<CardUid> for SwordSage {}

impl CardBehavior for SwordSage {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        apply_self(cx, me, PowerId::SwordSagePower, cx.card(me).var(Var::SwordSagePower))?;
        Ok(())
    }
}
