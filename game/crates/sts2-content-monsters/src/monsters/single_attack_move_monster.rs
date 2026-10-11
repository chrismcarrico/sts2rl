// PORT-STATUS: stub
//! `SingleAttackMoveMonster` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/SingleAttackMoveMonster.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class SingleAttackMoveMonster : MonsterModel
// {
//     public override LocString Title => MonsterModel.L10NMonsterLookup("BIG_DUMMY.name");
//     public override int MinInitialHp => 999;
//     public override int MaxInitialHp => 999;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("POKE", PokeMove, new SingleAttackIntent(1));
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task PokeMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(1m).FromMonster(this).Execute(null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SingleAttackMoveMonster;

impl Hooks<CreatureId> for SingleAttackMoveMonster {}

impl MonsterBehavior for SingleAttackMoveMonster {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
