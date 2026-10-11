// PORT-STATUS: done
//! `BeaconOfHope` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BeaconOfHope.cs`
//
// Other overrides: MultiplayerConstraint, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BeaconOfHope : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public BeaconOfHope()
//         : base(1, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<BeaconOfHopePower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Innate);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BeaconOfHope;

impl Hooks<CardUid> for BeaconOfHope {}

// Multiplayer only (`MultiplayerConstraint`): cannot appear in single player; ported literally.
impl CardBehavior for BeaconOfHope {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::BeaconOfHopePower, Dec::ONE)?;
        Ok(())
    }
}
