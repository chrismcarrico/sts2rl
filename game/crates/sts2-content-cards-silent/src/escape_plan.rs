// PORT-STATUS: done
//! `EscapePlan` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/EscapePlan.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class EscapePlan : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(3m, ValueProp.Move));
//     public EscapePlan()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         CardModel cardModel = (await CardPileCmd.Draw(choiceContext, 1m, Owner)).FirstOrDefault();
//         if (cardModel != null && cardModel.Type == CardType.Skill)
//         {
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EscapePlan;

impl Hooks<CardUid> for EscapePlan {}

impl CardBehavior for EscapePlan {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let drawn = CardPileCmd::draw(cx, cx.owner(me), Dec::from_i32(1), false)?;
        if let Some(&c) = drawn.first() {
            if cx.card(c).ty() == CardType::Skill {
                CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
            }
        }

        Ok(())
    }
}
