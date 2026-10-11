// PORT-STATUS: stub
//! `ParryingShield` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ParryingShield.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ParryingShield : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(10m, ValueProp.Unpowered),
//         new DamageVar(6m, ValueProp.Unpowered)
//     });
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner.Creature) && !((decimal)Owner.Creature.Block < DynamicVars.Block.BaseValue))
//         {
//             Creature creature = Owner.RunState.Rng.CombatTargets.NextItem(Owner.Creature.CombatState.HittableEnemies);
//             if (creature != null)
//             {
//                 VfxCmd.PlayOnCreatureCenter(creature, "vfx/vfx_attack_blunt");
//                 await CreatureCmd.Damage(choiceContext, creature, DynamicVars.Damage, Owner.Creature);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ParryingShield;

impl Hooks<RelicRef> for ParryingShield {}

impl RelicBehavior for ParryingShield {
    fn ported(&self) -> bool {
        false
    }
}
