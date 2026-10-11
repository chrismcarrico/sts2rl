// PORT-STATUS: done
//! `BigDummy` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/BigDummy.cs`
//
// Other overrides: VisualsPath, MinInitialHp, MaxInitialHp, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class BigDummy : MonsterModel
// {
//     public override LocString Title => MonsterModel.L10NMonsterLookup("BIG_DUMMY.name");
//     protected override string VisualsPath => SceneHelper.GetScenePath("creature_visuals/defect");
//     public override int MinInitialHp => 9999;
//     public override int MaxInitialHp => 9999;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("NOTHING", NothingMove, new HiddenIntent());
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private Task NothingMove(IReadOnlyList<Creature> targets)
//     {
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BigDummy;

impl Hooks<CreatureId> for BigDummy {}

impl MonsterBehavior for BigDummy {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let nothing = b.mv("NOTHING", nothing_move, vec![Intent::Hidden]);
            b.follow(nothing, nothing);
            b.initial(nothing);
        })
    }
}

fn nothing_move(_cx: &mut Cx, _me: CreatureId, _targets: &[CreatureId]) -> R {
    Ok(())
}
