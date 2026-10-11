// PORT-STATUS: done
//! `BlockNextTurnPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BlockNextTurnPower.cs`
//
// Hooks overridden in C#: AfterBlockCleared
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BlockNextTurnPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterBlockCleared(Creature creature)
//     {
//         if (creature == Owner)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BlockNextTurnPower;

hooks! { impl Hooks<PowerRef> for BlockNextTurnPower {
    fn after_block_cleared(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId) -> R {
        if creature == me.owner {
            let amount = cx.power(me).amount;
            CreatureCmd::gain_block(cx, me.owner, Dec::from_i32(amount), ValueProp::UNPOWERED, None)?;
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for BlockNextTurnPower {}
