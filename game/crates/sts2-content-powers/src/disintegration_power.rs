// PORT-STATUS: stub
//! `DisintegrationPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DisintegrationPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEndLate
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DisintegrationPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterSideTurnEndLate(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await CreatureCmd.Damage(choiceContext, Owner, Amount, ValueProp.Unpowered, Owner, null);
//             VfxCmd.PlayOnCreatureCenter(Owner, "vfx/vfx_attack_blunt");
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DisintegrationPower;

impl Hooks<PowerRef> for DisintegrationPower {}

impl PowerBehavior for DisintegrationPower {
    fn ported(&self) -> bool {
        false
    }
}
