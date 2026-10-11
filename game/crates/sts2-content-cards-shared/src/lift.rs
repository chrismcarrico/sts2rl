// PORT-STATUS: done
//! `Lift` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Lift.cs`
//
// Other overrides: MultiplayerConstraint, GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Lift : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(11m, ValueProp.Move));
//     public override bool GainsBlock => true;
//     public Lift()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.AnyAlly)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.GainBlock(cardPlay.Target, DynamicVars.Block, cardPlay);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Lift;

impl Hooks<CardUid> for Lift {}

// Multiplayer only (`MultiplayerConstraint`): cannot appear in single player; ported literally.
impl CardBehavior for Lift {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        CreatureCmd::gain_block_var(cx, target, me, Var::Block, Some(play))?;
        Ok(())
    }
}
