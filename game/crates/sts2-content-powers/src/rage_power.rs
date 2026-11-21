// PORT-STATUS: done
//! `RagePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RagePower.cs`
//
// Hooks overridden in C#: AfterCardPlayed, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RagePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner.Player && cardPlay.Card.Type == CardType.Attack)
//         {
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RagePower;

hooks! { impl Hooks<PowerRef> for RagePower {
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner == Owner.Player && cardPlay.Card.Type == CardType.Attack`
        if Some(cx.card(play.card).owner) == cx.owner_of(me) && cx.card(play.card).ty() == CardType::Attack {
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::gain_block(cx, me.owner, amount, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for RagePower {}
