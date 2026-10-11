// PORT-STATUS: stub
//! `ReflectPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ReflectPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived, AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ReflectPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && result.BlockedDamage > 0 && props.IsPoweredAttack() && dealer != null)
//         {
//             await CreatureCmd.Damage(choiceContext, dealer, result.BlockedDamage, ValueProp.Unpowered, Owner, null);
//         }
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ReflectPower;

impl Hooks<PowerRef> for ReflectPower {}

impl PowerBehavior for ReflectPower {
    fn ported(&self) -> bool {
        false
    }
}
