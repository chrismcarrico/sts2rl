// PORT-STATUS: stub
//! `TheBombPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TheBombPower.cs`
//
// Hooks overridden in C#: BeforeSideTurnEnd
// Other overrides: Type, StackType, InstanceType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TheBombPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(40m, ValueProp.Unpowered));
//     public void SetDamage(decimal damage)
//     {
//         AssertMutable();
//         DynamicVars.Damage.BaseValue = damage;
//     }
//     public override async Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return;
//         }
//         if (Amount > 1)
//         {
//             await PowerCmd.Decrement(this);
//             return;
//         }
//         Flash();
//         await Cmd.CustomScaledWait(0.2f, 0.4f);
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NFireSmokePuffVfx.Create(hittableEnemy));
//         }
//         await Cmd.CustomScaledWait(0.2f, 0.4f);
//         await CreatureCmd.Damage(choiceContext, CombatState.HittableEnemies, DynamicVars.Damage, Owner);
//         await PowerCmd.Remove(this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheBombPower;

impl Hooks<PowerRef> for TheBombPower {}

impl PowerBehavior for TheBombPower {
    fn ported(&self) -> bool {
        false
    }
}
