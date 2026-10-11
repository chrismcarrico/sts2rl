// PORT-STATUS: stub
//! `FlameBarrierPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FlameBarrierPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FlameBarrierPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult _, ValueProp props, Creature? dealer, CardModel? __)
//     {
//         if (target == Owner && dealer != null && props.IsPoweredAttack())
//         {
//             await CreatureCmd.Damage(choiceContext, dealer, Amount, ValueProp.Unpowered, Owner, null);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (Owner.Side != side)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FlameBarrierPower;

impl Hooks<PowerRef> for FlameBarrierPower {}

impl PowerBehavior for FlameBarrierPower {
    fn ported(&self) -> bool {
        false
    }
}
