// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for NecroMasteryPower {
    fn after_current_hp_changed(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, delta: Dec) -> R {
        // MP: `creature.PetOwner == Owner.Player`
        let owner_player = cx.player_of(me.owner);
        if !(delta >= Dec::ZERO) && cx.creature(creature).monster_id() == Some(MonsterId::Osty) && owner_player.is_some() && cx.creature(creature).pet_owner == owner_player {
            let enemies = cx.hittable_enemies();
            let amount = -delta * Dec::from_i32(cx.power(me).amount);
            CreatureCmd::damage(cx, &enemies, amount, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for NecroMasteryPower {}
