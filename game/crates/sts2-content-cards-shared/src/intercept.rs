// PORT-STATUS: done
//! `Intercept` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Intercept.cs`
//
// Other overrides: MultiplayerConstraint, GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Intercept : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(9m, ValueProp.Move));
//     public Intercept()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.AnyAlly)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await PowerCmd.Apply<CoveredPower>(choiceContext, cardPlay.Target, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Intercept;

impl Hooks<CardUid> for Intercept {}

// Multiplayer only (`MultiplayerConstraint`, `AnyAlly`): Block for the owner, `CoveredPower` on the teammate.
impl CardBehavior for Intercept {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let p = cx.owner_creature(me);
        CreatureCmd::gain_block_var(cx, p, me, Var::Block, Some(play))?;
        PowerCmd::apply(cx, PowerId::CoveredPower, target, Dec::ONE, Some(p), Some(me))?;
        Ok(())
    }
}
