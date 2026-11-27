// PORT-STATUS: done
//! `PhilosophersStone` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PhilosophersStone.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, AfterCreatureAddedToCombat, AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PhilosophersStone : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<StrengthPower>(1m),
//         new EnergyVar(1)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<StrengthPower>(),
//         HoverTipFactory.ForEnergy(this)
//     });
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount + (decimal)DynamicVars.Energy.IntValue;
//     }
//     public override Task AfterCreatureAddedToCombat(Creature creature)
//     {
//         if (creature.Side == Owner.Creature.Side)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         return PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), creature, DynamicVars["StrengthPower"].BaseValue, null, null);
//     }
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room is CombatRoom)
//         {
//             IEnumerable<Creature> targets = from c in Owner.Creature.CombatState.GetOpponentsOf(Owner.Creature)
//                 where c.IsAlive
//                 select c;
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), targets, DynamicVars["StrengthPower"].BaseValue, null, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PhilosophersStone;

hooks! { impl Hooks<RelicRef> for PhilosophersStone {
    fn modify_max_energy(&self, g: &Game, me: RelicRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner) return amount;`
        if player != g.owner(me) {
            return amount;
        }
        amount + Dec::from_i32(g.relic_var(RelicId::PhilosophersStone, Var::Energy).trunc_i32())
    }
    fn after_creature_added_to_combat(&self, cx: &mut Cx, _me: RelicRef, creature: CreatureId) -> R {
        if cx.creature(creature).side == cx.creature(cx.owner_creature(_me)).side {
            return Ok(());
        }
        PowerCmd::apply(cx, PowerId::StrengthPower, creature, cx.relic_var(RelicId::PhilosophersStone, Var::StrengthPower), None, None)?;
        Ok(())
    }
    fn after_room_entered(&self, cx: &mut Cx, _me: RelicRef, room: &RoomInfo) -> R {
        if room.is_combat {
            let targets: Vec<CreatureId> = cx.opponents_of(cx.owner_creature(_me)).into_iter().filter(|c| cx.is_alive(*c)).collect();
            PowerCmd::apply_all(cx, PowerId::StrengthPower, &targets, cx.relic_var(RelicId::PhilosophersStone, Var::StrengthPower), None, None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for PhilosophersStone {}
