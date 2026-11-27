// PORT-STATUS: done
//! `DevourLife` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DevourLife.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DevourLife : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromCard<Soul>(),
//         HoverTipFactory.Static(StaticHoverTip.SummonStatic)
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<DevourLifePower>(1m));
//     public DevourLife()
//         : base(1, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<DevourLifePower>(choiceContext, Owner.Creature, DynamicVars["DevourLifePower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["DevourLifePower"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DevourLife;

impl Hooks<CardUid> for DevourLife {}

impl CardBehavior for DevourLife {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::DevourLifePower, cx.owner_creature(me), cx.card(me).var(Var::DevourLifePower), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
