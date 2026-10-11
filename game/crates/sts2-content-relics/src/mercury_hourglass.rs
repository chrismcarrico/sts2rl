// PORT-STATUS: stub
//! `MercuryHourglass` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MercuryHourglass.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MercuryHourglass : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(3m, ValueProp.Unpowered));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner)
//         {
//             Flash();
//             await CreatureCmd.Damage(choiceContext, player.Creature.CombatState.HittableEnemies, DynamicVars.Damage, Owner.Creature);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MercuryHourglass;

impl Hooks<RelicRef> for MercuryHourglass {}

impl RelicBehavior for MercuryHourglass {
    fn ported(&self) -> bool {
        false
    }
}
