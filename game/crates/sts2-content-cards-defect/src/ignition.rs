// PORT-STATUS: done
//! `Ignition` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Ignition.cs`
//
// Other overrides: MultiplayerConstraint, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Ignition : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<PlasmaOrb>()
//     });
//     public Ignition()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.AnyAlly)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await OrbCmd.Channel<PlasmaOrb>(choiceContext, cardPlay.Target.Player);
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Ignition;

impl Hooks<CardUid> for Ignition {}

// Multiplayer only (`MultiplayerConstraint`, targets `AnyAlly`: a teammate).
impl CardBehavior for Ignition {
    fn on_play(&self, cx: &mut Cx, _me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        // `OrbCmd.Channel<PlasmaOrb>(ctx, cardPlay.Target.Player)`: the targeted teammate channels it.
        let player = cx.player_of(target).expect("cardPlay.Target.Player");
        OrbCmd::channel(cx, player, OrbId::PlasmaOrb)?;
        Ok(())
    }
}
