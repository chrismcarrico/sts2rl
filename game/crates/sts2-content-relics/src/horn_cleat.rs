// PORT-STATUS: stub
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

impl Hooks<RelicRef> for HornCleat {}

impl RelicBehavior for HornCleat {
    fn ported(&self) -> bool {
        false
    }
}
