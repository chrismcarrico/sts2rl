// PORT-STATUS: stub
//! `MultiAttackMoveMonster` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/MultiAttackMoveMonster.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class MultiAttackMoveMonster : MonsterModel
// {
//     public const int repeat = 5;
//     public override LocString Title => MonsterModel.L10NMonsterLookup("BIG_DUMMY.name");
//     public override int MinInitialHp => 999;
//     public override int MaxInitialHp => 999;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("POKE", PokeMove, new MultiAttackIntent(1, 5));
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task PokeMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(1m).WithHitCount(5).FromMonster(this)
//             .Execute(null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MultiAttackMoveMonster;

impl Hooks<CreatureId> for MultiAttackMoveMonster {}

impl MonsterBehavior for MultiAttackMoveMonster {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
