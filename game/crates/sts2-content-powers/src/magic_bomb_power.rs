// PORT-STATUS: stub
//! `MagicBombPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MagicBombPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd, AfterDeath
// Other overrides: Type, StackType, InstanceType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class MagicBombPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner) && Applier != null && !Applier.IsDead)
//         {
//             Flash();
//             await Cmd.Wait(0.25f);
//             await CreatureCmd.Damage(choiceContext, Owner, Amount, ValueProp.Unpowered, Owner, null);
//             await PowerCmd.Remove(this);
//         }
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && creature == Applier)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MagicBombPower;

impl Hooks<PowerRef> for MagicBombPower {}

impl PowerBehavior for MagicBombPower {
    fn ported(&self) -> bool {
        false
    }
}
