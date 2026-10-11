// PORT-STATUS: done
//! `Guardbot` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Guardbot.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Guardbot : MonsterModel
// {
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 17, 16);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 21, 20);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     public override Task AfterAddedToRoom()
//     {
//         base.AfterAddedToRoom();
//         if (TestMode.IsOff)
//         {
//             NCreature creatureNode = NCombatRoom.Instance.GetCreatureNode(Creature);
//             FabricatorNormal.SetBotFallPosition(creatureNode);
//         }
//         return Task.CompletedTask;
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("GUARD_MOVE", GuardMove, new DefendIntent());
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task GuardMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.6f);
//         List<Creature> list = Creature.CombatState.Enemies.Where((Creature c) => c.Monster is Fabricator).ToList();
//         foreach (Creature item in list)
//         {
//             await CreatureCmd.GainBlock(item, 15m, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Guardbot;

impl Hooks<CreatureId> for Guardbot {}

impl MonsterBehavior for Guardbot {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let guard = b.mv("GUARD_MOVE", guard_move, vec![Intent::Defend]);
            b.follow(guard, guard);
            b.initial(guard);
        })
    }
    // DROPPED: AfterAddedToRoom: only positions the creature node (FabricatorNormal.SetBotFallPosition).
}

fn guard_move(cx: &mut Cx, _me: CreatureId, _targets: &[CreatureId]) -> R {
    let list: Vec<CreatureId> = cx.enemies().into_iter().filter(|c| cx.creature(*c).monster_id() == Some(MonsterId::Fabricator)).collect();
    for item in list {
        CreatureCmd::gain_block(cx, item, Dec::from_i32(15), ValueProp::UNPOWERED, None)?;
    }
    Ok(())
}
