// PORT-STATUS: done
//! `HornCleat` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/HornCleat.cs`
//
// Hooks overridden in C#: AfterBlockCleared
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class HornCleat : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(14m, ValueProp.Unpowered));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterBlockCleared(Creature creature)
//     {
//         if (creature == Owner.Creature && Owner.PlayerCombatState.TurnNumber == 2)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HornCleat;

hooks! { impl Hooks<RelicRef> for HornCleat {
    fn after_block_cleared(&self, cx: &mut Cx, _me: RelicRef, creature: CreatureId) -> R {
        if creature == cx.owner_creature(_me) && cx.combat().turn_number == 2 {
            let block = cx.relic_var(RelicId::HornCleat, Var::Block);
            CreatureCmd::gain_block(cx, cx.owner_creature(_me), block, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for HornCleat {}
