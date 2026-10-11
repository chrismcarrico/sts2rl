// PORT-STATUS: stub
//! `FestivePopper` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FestivePopper.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FestivePopper : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(9m, ValueProp.Unpowered));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner)
//         {
//             ICombatState combatState = player.Creature.CombatState;
//             if (Owner.PlayerCombatState.TurnNumber == 1)
//             {
//                 Flash();
//                 VfxCmd.PlayOnCreatureCenters(combatState.HittableEnemies, "vfx/vfx_attack_slash");
//                 await CreatureCmd.Damage(choiceContext, combatState.HittableEnemies, DynamicVars.Damage, Owner.Creature);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FestivePopper;

impl Hooks<RelicRef> for FestivePopper {}

impl RelicBehavior for FestivePopper {
    fn ported(&self) -> bool {
        false
    }
}
