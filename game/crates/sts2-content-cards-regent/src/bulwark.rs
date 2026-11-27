// PORT-STATUS: done
//! `Bulwark` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Bulwark.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Bulwark : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(12m, ValueProp.Move),
//         new ForgeVar(10)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
//     public Bulwark()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await ForgeCmd.Forge(DynamicVars.Forge.IntValue, Owner, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//         DynamicVars.Forge.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::forge_var;

pub struct Bulwark;

impl Hooks<CardUid> for Bulwark {}

impl CardBehavior for Bulwark {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        forge_var(cx, me)
    }
}
