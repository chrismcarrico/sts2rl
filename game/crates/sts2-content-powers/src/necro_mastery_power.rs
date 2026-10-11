// PORT-STATUS: stub
//! `NecroMasteryPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/NecroMasteryPower.cs`
//
// Hooks overridden in C#: AfterCurrentHpChanged
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class NecroMasteryPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCurrentHpChanged(Creature creature, decimal delta)
//     {
//         if (!(delta >= 0m) && creature.Monster is Osty && creature.PetOwner == Owner.Player)
//         {
//             await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), creature.CombatState.HittableEnemies, -delta * (decimal)Amount, ValueProp.Unblockable | ValueProp.Unpowered, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NecroMasteryPower;

impl Hooks<PowerRef> for NecroMasteryPower {}

impl PowerBehavior for NecroMasteryPower {
    fn ported(&self) -> bool {
        false
    }
}
