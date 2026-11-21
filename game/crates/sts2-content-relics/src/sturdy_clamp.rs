// PORT-STATUS: done
//! `SturdyClamp` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SturdyClamp.cs`
//
// Hooks overridden in C#: ShouldClearBlock, AfterPreventingBlockClear
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SturdyClamp : RelicModel
// {
//     private const int _maxRetainedBlock = 10;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(10m, ValueProp.Unpowered));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override bool ShouldClearBlock(Creature creature)
//     {
//         if (creature != Owner.Creature)
//         {
//             return true;
//         }
//         return false;
//     }
//     public override async Task AfterPreventingBlockClear(AbstractModel preventer, Creature creature)
//     {
//         if (this != preventer || creature != Owner.Creature)
//         {
//             return;
//         }
//         int block = creature.Block;
//         if (block != 0)
//         {
//             if (block > 10)
//             {
//                 await CreatureCmd.LoseBlock(creature, block - 10);
//             }
//             Flash();
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SturdyClamp;

/// `_maxRetainedBlock`
const MAX_RETAINED_BLOCK: i32 = 10;

hooks! { impl Hooks<RelicRef> for SturdyClamp {
    fn should_clear_block(&self, g: &Game, _me: RelicRef, creature: CreatureId) -> bool {
        if creature != g.owner_creature(_me) {
            return true;
        }
        false
    }

    // `this != preventer`: the engine only calls the preventer.
    fn after_preventing_block_clear(&self, cx: &mut Cx, _me: RelicRef, creature: CreatureId) -> R {
        if creature != cx.owner_creature(_me) {
            return Ok(());
        }
        let block = cx.creature(creature).block;
        if block != 0 {
            if block > MAX_RETAINED_BLOCK {
                CreatureCmd::lose_block(cx, creature, Dec::from_i32(block - MAX_RETAINED_BLOCK))?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for SturdyClamp {}
