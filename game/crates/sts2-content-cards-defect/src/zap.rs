// PORT-STATUS: done
//! `Zap` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Zap.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Zap : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<LightningOrb>()
//     });
//     public Zap()
//         : base(1, CardType.Skill, CardRarity.Basic, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await OrbCmd.Channel<LightningOrb>(choiceContext, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Zap;

impl Hooks<CardUid> for Zap {}

impl CardBehavior for Zap {
    fn on_play(&self, cx: &mut Cx, _me: CardUid, _play: &CardPlay) -> R {
        OrbCmd::channel(cx, cx.owner(_me), OrbId::LightningOrb)?;
        Ok(())
    }
}
