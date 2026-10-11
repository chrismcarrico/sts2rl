// PORT-STATUS: blocked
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
    fn ported(&self) -> bool {
        false
    }
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.player_creature(), me, Var::Block, Some(play))?;
        Ok(())
    }
    // BLOCKED(core): card-result-pile-override
    // `GetResultPileTypeForCardPlay()` returns `Hand` where the base returns `Discard`; the engine's
    // `card::result_pile_type_for_card_play` has no per-class override, so the card is discarded.
}
