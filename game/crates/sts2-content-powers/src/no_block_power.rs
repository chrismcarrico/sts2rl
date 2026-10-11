// PORT-STATUS: done
//! `NoBlockPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/NoBlockPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd, ModifyBlockMultiplicative
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class NoBlockPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
//     public override decimal ModifyBlockMultiplicative(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         if (props.HasFlag(ValueProp.Unpowered))
//         {
//             return 1m;
//         }
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         return 0m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NoBlockPower;

hooks! { impl Hooks<PowerRef> for NoBlockPower {
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        if side == CombatSide::Enemy {
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
    fn modify_block_multiplicative(&self, _g: &Game, me: PowerRef, target: CreatureId, _block: Dec, props: ValueProp,
                                   card_source: Option<CardUid>, _play: Option<&CardPlay>) -> Dec {
        if target != me.owner {
            return Dec::ONE;
        }
        if props.contains(ValueProp::UNPOWERED) {
            return Dec::ONE;
        }
        if card_source.is_none() {
            return Dec::ONE;
        }
        Dec::ZERO
    }
}}

impl PowerBehavior for NoBlockPower {}
