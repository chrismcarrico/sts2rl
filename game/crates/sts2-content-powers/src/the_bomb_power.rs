// PORT-STATUS: done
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

/// `DynamicVars.Damage.BaseValue` of this instance, as a delta over the canonical 40
/// (`SetDamage(damage)`: the `TheBomb` card writes this slot right after applying the power).
pub const DAMAGE_DELTA: usize = 0;

pub struct TheBombPower;

hooks! { impl Hooks<PowerRef> for TheBombPower {
    fn before_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        if cx.power(me).amount > 1 {
            PowerCmd::decrement(cx, me)?;
            return Ok(());
        }
        let enemies = cx.hittable_enemies();
        // CreatureCmd.Damage(ctx, HittableEnemies, DynamicVars.Damage, Owner): `DamageVar(40m, ValueProp.Unpowered)`.
        let damage = cx.power_var(PowerId::TheBombPower, Var::Damage) + Dec::from_i32(cx.power(me).data[DAMAGE_DELTA]);
        CreatureCmd::damage(cx, &enemies, damage, ValueProp::UNPOWERED, Some(me.owner), None)?;
        PowerCmd::remove(cx, me)
    }
}}

impl PowerBehavior for TheBombPower {}
