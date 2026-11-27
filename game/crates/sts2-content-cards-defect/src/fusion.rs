// PORT-STATUS: done
//! `Fusion` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Fusion.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Fusion : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<PlasmaOrb>()
//     });
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Fusion()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await OrbCmd.Channel<PlasmaOrb>(choiceContext, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Fusion;

impl Hooks<CardUid> for Fusion {}

impl CardBehavior for Fusion {
    fn on_play(&self, cx: &mut Cx, _me: CardUid, _play: &CardPlay) -> R {
        OrbCmd::channel(cx, cx.owner(_me), OrbId::PlasmaOrb)?;
        Ok(())
    }
}
