// PORT-STATUS: done
//! `ConsumingShadow` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ConsumingShadow.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ConsumingShadow : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[3]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<DarkOrb>(),
//         HoverTipFactory.Static(StaticHoverTip.Evoke)
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new RepeatVar(2),
//         new PowerVar<ConsumingShadowPower>(1m)
//     });
//     public ConsumingShadow()
//         : base(2, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         for (int i = 0; i < DynamicVars.Repeat.IntValue; i++)
//         {
//             await OrbCmd.Channel<DarkOrb>(choiceContext, Owner);
//         }
//         await PowerCmd.Apply<ConsumingShadowPower>(choiceContext, Owner.Creature, DynamicVars["ConsumingShadowPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Repeat.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ConsumingShadow;

impl Hooks<CardUid> for ConsumingShadow {}

impl CardBehavior for ConsumingShadow {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        let mut i = 0;
        while i < cx.card(me).var_int(Var::Repeat) {
            OrbCmd::channel(cx, cx.owner(me), OrbId::DarkOrb)?;
            i += 1;
        }
        PowerCmd::apply(cx, PowerId::ConsumingShadowPower, owner, cx.card(me).var(Var::ConsumingShadowPower), Some(owner), Some(me))?;
        Ok(())
    }
}
