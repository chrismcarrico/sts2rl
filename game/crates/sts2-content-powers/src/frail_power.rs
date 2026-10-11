// PORT-STATUS: done
//! `FrailPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FrailPower.cs`
//
// Hooks overridden in C#: ModifyBlockMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FrailPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override decimal ModifyBlockMultiplicative(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (Owner != target)
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredCardOrMonsterMoveBlock())
//         {
//             return 1m;
//         }
//         return 0.75m;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             await PowerCmd.TickDownDuration(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FrailPower;

hooks! { impl Hooks<PowerRef> for FrailPower {
    fn modify_block_multiplicative(&self, _g: &Game, me: PowerRef, target: CreatureId, _block: Dec, props: ValueProp, _card_source: Option<CardUid>, _play: Option<&CardPlay>) -> Dec {
        if me.owner != target {
            return Dec::ONE;
        }
        if !props.is_powered_card_or_monster_move_block() {
            return Dec::ONE;
        }
        dec!(0.75)
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        if side == CombatSide::Enemy {
            PowerCmd::tick_down_duration(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for FrailPower {}
