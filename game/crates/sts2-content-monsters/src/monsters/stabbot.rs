// PORT-STATUS: stub
//! `Stabbot` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Stabbot.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Stabbot : MonsterModel
// {
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 19, 18);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 24, 23);
//     private int StabDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 12, 11);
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
//         MoveState moveState = new MoveState("STAB_MOVE", StabMove, new SingleAttackIntent(StabDamage), new DebuffIntent());
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task StabMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(StabDamage).FromMonster(this).WithAttackerAnim("Attack", 0.6f)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await PowerCmd.Apply<FrailPower>(new ThrowingPlayerChoiceContext(), targets, 1m, Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Stabbot;

impl Hooks<CreatureId> for Stabbot {}

impl MonsterBehavior for Stabbot {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
