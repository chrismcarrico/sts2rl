// PORT-STATUS: done
//! `Stack` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Stack.cs`
//
// Other overrides: VisualCardPool, GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Stack : CardModel
// {
//     public override CardPoolModel VisualCardPool => ModelDb.CardPool<DefectCardPool>();
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedBlockVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? _) => PileType.Discard.GetPile(card.Owner).Cards.Count())
//     });
//     public Stack()
//         : base(1, CardType.Skill, CardRarity.Event, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.CalculatedBlock.Calculate(cardPlay.Target), DynamicVars.CalculatedBlock.Props, cardPlay);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.CalculationBase.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Stack;

impl Hooks<CardUid> for Stack {}

impl CardBehavior for Stack {
    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        Dec::from_i32(g.combat().pcs[0].discard.len() as i32)
    }
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let amount = vars::calculate(cx.g, me, Var::CalculatedBlock, play.target);
        let props = cx.card(me).var_def(Var::CalculatedBlock).props;
        let p = cx.owner_creature(me);
        CreatureCmd::gain_block(cx, p, amount, props, Some(play))?;
        Ok(())
    }
}
