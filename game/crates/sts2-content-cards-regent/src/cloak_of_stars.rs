// PORT-STATUS: done
//! `CloakOfStars` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CloakOfStars.cs`
//
// Other overrides: CanonicalStarCost, GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CloakOfStars : CardModel
// {
//     public override int CanonicalStarCost => 1;
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(7m, ValueProp.Move));
//     public CloakOfStars()
//         : base(0, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CloakOfStars;

impl Hooks<CardUid> for CloakOfStars {}

impl CardBehavior for CloakOfStars {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        Ok(())
    }
}
