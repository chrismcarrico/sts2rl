// PORT-STATUS: done
//! `ToricToughnessPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ToricToughnessPower.cs`
//
// Hooks overridden in C#: AfterBlockCleared
// Other overrides: Type, StackType, InstanceType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ToricToughnessPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(0m, ValueProp.Unpowered));
//     public void SetBlock(decimal block)
//     {
//         AssertMutable();
//         DynamicVars.Block.BaseValue = block;
//     }
//     public override async Task AfterBlockCleared(Creature creature)
//     {
//         if (creature == Owner)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner, DynamicVars.Block, null);
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `DynamicVars.Block.BaseValue` of this instance (`SetBlock(block)`; canonical 0), in 1/10000ths:
/// the `ToricToughness` card stores the block it actually gained, which can be fractional.
pub const BLOCK_X10000: usize = 0;

pub struct ToricToughnessPower;

hooks! { impl Hooks<PowerRef> for ToricToughnessPower {
    fn after_block_cleared(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId) -> R {
        if creature == me.owner {
            // CreatureCmd.GainBlock(Owner, DynamicVars.Block, null): `BlockVar(0m, ValueProp.Unpowered)`.
            let block = Dec::from_i32(cx.power(me).data[BLOCK_X10000]) / dec!(10000);
            CreatureCmd::gain_block(cx, me.owner, block, ValueProp::UNPOWERED, None)?;
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ToricToughnessPower {}
