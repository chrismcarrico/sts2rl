// PORT-STATUS: done
//! `LightningRod` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/LightningRod.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class LightningRod : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<LightningOrb>()
//     });
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(4m, ValueProp.Move),
//         new PowerVar<LightningRodPower>(2m)
//     });
//     public LightningRod()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await PowerCmd.Apply<LightningRodPower>(choiceContext, Owner.Creature, DynamicVars["LightningRodPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LightningRod;

impl Hooks<CardUid> for LightningRod {}

impl CardBehavior for LightningRod {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        CreatureCmd::gain_block_var(cx, owner, me, Var::Block, Some(play))?;
        PowerCmd::apply(cx, PowerId::LightningRodPower, owner, cx.card(me).var(Var::LightningRodPower), Some(owner), Some(me))?;
        Ok(())
    }
}
