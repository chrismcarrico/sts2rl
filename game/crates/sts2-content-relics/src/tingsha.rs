// PORT-STATUS: stub
//! `Tingsha` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Tingsha.cs`
//
// Hooks overridden in C#: AfterCardDiscarded
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Tingsha : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(3m, ValueProp.Unpowered));
//     public override async Task AfterCardDiscarded(PlayerChoiceContext choiceContext, CardModel card)
//     {
//         if (card.Owner == Owner && Owner.Creature.Side == Owner.Creature.CombatState.CurrentSide)
//         {
//             Flash();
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

pub struct Tingsha;

impl Hooks<RelicRef> for Tingsha {}

impl RelicBehavior for Tingsha {
    fn ported(&self) -> bool {
        false
    }
}
