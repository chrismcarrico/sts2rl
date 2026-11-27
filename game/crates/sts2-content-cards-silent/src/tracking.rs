// PORT-STATUS: done
//! `Tracking` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Tracking.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Tracking : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<WeakPower>());
//     public Tracking()
//         : base(2, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         if (Owner.Creature.HasPower<TrackingPower>())
//         {
//             await PowerCmd.Apply<TrackingPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//         }
//         else
//         {
//             await PowerCmd.Apply<TrackingPower>(choiceContext, Owner.Creature, 2m, Owner.Creature, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Tracking;

impl Hooks<CardUid> for Tracking {}

impl CardBehavior for Tracking {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        if cx.has_power(p, PowerId::TrackingPower) {
            PowerCmd::apply(cx, PowerId::TrackingPower, p, Dec::from_i32(1), Some(p), Some(me))?;
        } else {
            PowerCmd::apply(cx, PowerId::TrackingPower, p, Dec::from_i32(2), Some(p), Some(me))?;
        }

        Ok(())
    }
}
