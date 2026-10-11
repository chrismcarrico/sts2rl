// PORT-STATUS: stub
//! `DragonFruit` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DragonFruit.cs`
//
// Hooks overridden in C#: AfterGoldGained
// Other overrides: Rarity, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DragonFruit : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(1m));
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override async Task AfterGoldGained(Player player)
//     {
//         if (player == Owner)
//         {
//             Flash();
//             await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DragonFruit;

impl Hooks<RelicRef> for DragonFruit {}

impl RelicBehavior for DragonFruit {
    fn ported(&self) -> bool {
        false
    }
}
