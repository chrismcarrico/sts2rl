// PORT-STATUS: done
//! `FastenPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FastenPower.cs`
//
// Hooks overridden in C#: ModifyBlockAdditive, AfterModifyingBlockAmount
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class FastenPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override decimal ModifyBlockAdditive(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (Owner != target)
//         {
//             return 0m;
//         }
//         if (!props.IsPoweredCardOrMonsterMoveBlock())
//         {
//             return 0m;
//         }
//         if (cardSource != null && !cardSource.Tags.Contains(CardTag.Defend))
//         {
//             return 0m;
//         }
//         return Amount;
//     }
//     public override Task AfterModifyingBlockAmount(decimal modifiedBlock, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FastenPower;

// DROPPED(AfterModifyingBlockAmount): only `Flash()`.
hooks! { impl Hooks<PowerRef> for FastenPower {
    fn modify_block_additive(&self, g: &Game, me: PowerRef, target: CreatureId, _block: Dec, props: ValueProp,
                             card_source: Option<CardUid>, _play: Option<&CardPlay>) -> Dec {
        if me.owner != target {
            return Dec::ZERO;
        }
        if !props.is_powered_card_or_monster_move_block() {
            return Dec::ZERO;
        }
        if let Some(c) = card_source {
            if !g.card(c).tags().contains(Tags::DEFEND) {
                return Dec::ZERO;
            }
        }
        Dec::from_i32(g.power(me).amount)
    }
}}

impl PowerBehavior for FastenPower {}
