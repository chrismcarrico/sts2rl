// PORT-STATUS: done
//! `Pantograph` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Pantograph.cs`
//
// Hooks overridden in C#: AfterRoomEntered, BeforeCombatStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Pantograph : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(25m));
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (Owner.Creature.IsDead)
//         {
//             return Task.CompletedTask;
//         }
//         bool flag = Owner.RunState.Map.BossMapPoint.parents.Contains(Owner.RunState.CurrentMapPoint);
//         Status = (flag ? RelicStatus.Active : RelicStatus.Normal);
//         return Task.CompletedTask;
//     }
//     public override async Task BeforeCombatStart()
//     {
//         if (!Owner.Creature.IsDead && Owner.RunState.CurrentRoom.RoomType == RoomType.Boss)
//         {
//             Flash();
//             await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.BaseValue);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Pantograph;

hooks! { impl Hooks<RelicRef> for Pantograph {
    // DROPPED(AfterRoomEntered): only sets `Status` (pulse when the boss is next).
    fn before_combat_start(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // `Owner.RunState.CurrentRoom.RoomType`
        if !cx.is_dead(cx.owner_creature(_me)) && cx.combat().room_type == RoomType::Boss {
            let heal = cx.relic_var(RelicId::Pantograph, Var::Heal);
            CreatureCmd::heal(cx, cx.owner_creature(_me), heal)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for Pantograph {}
