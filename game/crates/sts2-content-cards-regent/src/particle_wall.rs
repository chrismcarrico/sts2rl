// PORT-STATUS: done
//! `ParticleWall` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ParticleWall.cs`
//
// Other overrides: CanonicalStarCost, GainsBlock, OnPlay, GetResultPileTypeForCardPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ParticleWall : CardModel
// {
//     public override int CanonicalStarCost => 2;
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(9m, ValueProp.Move));
//     public ParticleWall()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await Cmd.Wait(0.25f);
//     }
//     protected override PileType GetResultPileTypeForCardPlay()
//     {
//         PileType resultPileTypeForCardPlay = base.GetResultPileTypeForCardPlay();
//         if (resultPileTypeForCardPlay != PileType.Discard)
//         {
//             return resultPileTypeForCardPlay;
//         }
//         return PileType.Hand;
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ParticleWall;

impl Hooks<CardUid> for ParticleWall {}

impl CardBehavior for ParticleWall {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        Ok(())
    }
    fn result_pile_type_for_card_play(&self, _g: &Game, _me: CardUid, base: PileType) -> PileType {
        if base != PileType::Discard {
            return base;
        }
        PileType::Hand
    }
}
