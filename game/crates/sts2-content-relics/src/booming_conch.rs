// PORT-STATUS: done
//! `BoomingConch` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BoomingConch.cs`
//
// Hooks overridden in C#: ModifyHandDraw, AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BoomingConch : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(2),
//         new EnergyVar(1)
//     });
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner)
//         {
//             return count;
//         }
//         if (Owner.PlayerCombatState.TurnNumber > 1)
//         {
//             return count;
//         }
//         AbstractRoom? currentRoom = player.RunState.CurrentRoom;
//         if (currentRoom == null || currentRoom.RoomType != RoomType.Elite)
//         {
//             return count;
//         }
//         return count + (decimal)DynamicVars.Cards.IntValue;
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             AbstractRoom? currentRoom = combatState.RunState.CurrentRoom;
//             if (currentRoom != null && currentRoom.RoomType == RoomType.Elite)
//             {
//                 Flash();
//                 await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BoomingConch;

/// `RunState.CurrentRoom?.RoomType == RoomType.Elite` (the current room is the combat room).
fn in_elite_room(g: &Game) -> bool {
    combat::room_info(g).room_type == RoomType::Elite
}

hooks! { impl Hooks<RelicRef> for BoomingConch {
    fn modify_hand_draw(&self, g: &Game, me: RelicRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner) return cardsToDraw;`
        if player != g.owner(me) {
            return count;
        }
        if g.combat().turn_number > 1 {
            return count;
        }
        if !in_elite_room(g) {
            return count;
        }
        count + Dec::from_i32(g.relic_var(RelicId::BoomingConch, Var::Cards).trunc_i32())
    }
    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) && cx.combat().turn_number <= 1 && in_elite_room(cx.g) {
            PlayerCmd::gain_energy(cx, cx.owner(_me), cx.relic_var(RelicId::BoomingConch, Var::Energy))?;
        }
        Ok(())
    }
}}

impl RelicBehavior for BoomingConch {}
