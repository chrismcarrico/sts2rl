// PORT-STATUS: stub
//! `BoneFlute` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BoneFlute.cs`
//
// Hooks overridden in C#: AfterAttack
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BoneFlute : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(2m, ValueProp.Unpowered));
//     public override Task AfterAttack(PlayerChoiceContext choiceContext, AttackCommand command)
//     {
//         if (!(command.Attacker?.Monster is Osty))
//         {
//             return Task.CompletedTask;
//         }
//         if (command.Attacker.PetOwner?.Creature != Owner.Creature)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         return CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BoneFlute;

impl Hooks<RelicRef> for BoneFlute {}

impl RelicBehavior for BoneFlute {
    fn ported(&self) -> bool {
        false
    }
}
