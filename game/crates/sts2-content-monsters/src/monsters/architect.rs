// PORT-STATUS: done
//! `Architect` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Architect.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Architect : MonsterModel
// {
//     public override int MinInitialHp => 9999;
//     public override int MaxInitialHp => 9999;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("NOTHING", (IReadOnlyList<Creature> _) => Task.CompletedTask, new HiddenIntent());
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("attack");
//         AnimState animState3 = new AnimState("hurt");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Idle", animState);
//         creatureAnimator.AddAnyState("Attack", animState2);
//         creatureAnimator.AddAnyState("Hit", animState3);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Architect;

impl Hooks<CreatureId> for Architect {}

impl MonsterBehavior for Architect {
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
