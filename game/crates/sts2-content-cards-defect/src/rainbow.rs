// PORT-STATUS: done
//! `Rainbow` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Rainbow.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Rainbow : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[4]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<LightningOrb>(),
//         HoverTipFactory.FromOrb<FrostOrb>(),
//         HoverTipFactory.FromOrb<DarkOrb>()
//     });
//     public Rainbow()
//         : base(2, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await OrbCmd.Channel<LightningOrb>(choiceContext, Owner);
//         await OrbCmd.Channel<FrostOrb>(choiceContext, Owner);
//         await OrbCmd.Channel<DarkOrb>(choiceContext, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Rainbow;

impl Hooks<CardUid> for Rainbow {}

impl CardBehavior for Rainbow {
    fn on_play(&self, cx: &mut Cx, _me: CardUid, _play: &CardPlay) -> R {
        OrbCmd::channel(cx, cx.owner(_me), OrbId::LightningOrb)?;
        OrbCmd::channel(cx, cx.owner(_me), OrbId::FrostOrb)?;
        OrbCmd::channel(cx, cx.owner(_me), OrbId::DarkOrb)?;
        Ok(())
    }
}
