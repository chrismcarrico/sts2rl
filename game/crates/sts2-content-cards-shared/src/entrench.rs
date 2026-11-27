// PORT-STATUS: done
//! `Entrench` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Entrench.cs`
//
// Other overrides: VisualCardPool, GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Entrench : CardModel
// {
//     public override CardPoolModel VisualCardPool => ModelDb.CardPool<IroncladCardPool>();
//     public override bool GainsBlock => true;
//     public Entrench()
//         : base(2, CardType.Skill, CardRarity.Event, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, Owner.Creature.Block, ValueProp.Unpowered | ValueProp.Move, cardPlay);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Entrench;

impl Hooks<CardUid> for Entrench {}

impl CardBehavior for Entrench {
    fn on_play(&self, cx: &mut Cx, _me: CardUid, play: &CardPlay) -> R {
        let p = cx.owner_creature(_me);
        let block = Dec::from_i32(cx.creature(p).block);
        CreatureCmd::gain_block(cx, p, block, ValueProp::UNPOWERED | ValueProp::MOVE, Some(play))?;
        Ok(())
    }
}
