// PORT-STATUS: done
//! `LegSweep` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/LegSweep.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class LegSweep : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<WeakPower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(11m, ValueProp.Move),
//         new PowerVar<WeakPower>(2m)
//     });
//     public LegSweep()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await PowerCmd.Apply<WeakPower>(choiceContext, cardPlay.Target, DynamicVars.Weak.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//         DynamicVars.Weak.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LegSweep;

impl Hooks<CardUid> for LegSweep {}

impl CardBehavior for LegSweep {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        PowerCmd::apply(cx, PowerId::WeakPower, target, cx.card(me).var(Var::WeakPower), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
