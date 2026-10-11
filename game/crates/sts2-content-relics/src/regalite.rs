// PORT-STATUS: stub
//! `Regalite` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Regalite.cs`
//
// Hooks overridden in C#: AfterCardGeneratedForCombat
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Regalite : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(2m, ValueProp.Unpowered));
//     public override async Task AfterCardGeneratedForCombat(CardModel card, Player? creator)
//     {
//         if (creator != null && creator == Owner)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null, fast: true);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Regalite;

impl Hooks<RelicRef> for Regalite {}

impl RelicBehavior for Regalite {
    fn ported(&self) -> bool {
        false
    }
}
