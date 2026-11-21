// PORT-STATUS: done
//! `DexterityPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DexterityPower.cs`
//
// Hooks overridden in C#: ModifyBlockAdditive
// Other overrides: Type, StackType, AllowNegative
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DexterityPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool AllowNegative => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override decimal ModifyBlockAdditive(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (cardSource != null)
//         {
//             if (cardSource.Owner.Creature != Owner)
//             {
//                 return 0m;
//             }
//         }
//         else if (Owner != target)
//         {
//             return 0m;
//         }
//         if (!props.IsPoweredCardOrMonsterMoveBlock())
//         {
//             return 0m;
//         }
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DexterityPower;

hooks! { impl Hooks<PowerRef> for DexterityPower {
    fn modify_block_additive(&self, g: &Game, me: PowerRef, target: CreatureId, _block: Dec, props: ValueProp, card_source: Option<CardUid>, _play: Option<&CardPlay>) -> Dec {
        if let Some(card) = card_source {
            // MP: `if (cardSource.Owner.Creature != Owner) return 0;`
            if g.owner_creature(card) != me.owner {
                return Dec::ZERO;
            }
        } else if me.owner != target {
            return Dec::ZERO;
        }
        if !props.is_powered_card_or_monster_move_block() {
            return Dec::ZERO;
        }
        Dec::from_i32(g.power(me).amount)
    }
}}

impl PowerBehavior for DexterityPower {}
