// PORT-STATUS: done
//! `Flanking` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Flanking.cs`
//
// Other overrides: MultiplayerConstraint, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Flanking : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     public Flanking()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PowerCmd.Apply<FlankingPower>(choiceContext, cardPlay.Target, 2m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Flanking;

impl Hooks<CardUid> for Flanking {}

impl CardBehavior for Flanking {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        // Multiplayer only (`MultiplayerConstraint`); ported literally.
        let target = play.target.expect("cardPlay.Target");
        PowerCmd::apply(cx, PowerId::FlankingPower, target, Dec::from_i32(2), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
