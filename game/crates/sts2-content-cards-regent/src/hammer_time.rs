// PORT-STATUS: done
//! `HammerTime` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/HammerTime.cs`
//
// Other overrides: MultiplayerConstraint, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class HammerTime : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
//     public HammerTime()
//         : base(2, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<HammerTimePower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::cmd::power::apply_self;

/// Multiplayer only (`CardMultiplayerConstraint.MultiplayerOnly`): `HammerTimePower` on the owner (the
/// power makes the owner's forges forge for every other living player too).
pub struct HammerTime;

impl Hooks<CardUid> for HammerTime {}

impl CardBehavior for HammerTime {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        apply_self(cx, me, PowerId::HammerTimePower, Dec::ONE)?;
        Ok(())
    }
}
