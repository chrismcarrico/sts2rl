// PORT-STATUS: stub
//! `BattleFriendV2` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/BattleFriendV2.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, SetupSkins, GenerateMoveStateMachine, AfterAddedToRoom, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class BattleFriendV2 : MonsterModel
// {
//     public override int MinInitialHp => 150;
//     public override int MaxInitialHp => 150;
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         MegaSkeletonDataResource data = skeleton.GetData();
//         skeleton.SetSkin(data.FindSkin("v2"));
//         skeleton.SetSlotsToSetupPose();
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         MoveState moveState = new MoveState("NOTHING_MOVE", (IReadOnlyList<Creature> _) => Task.CompletedTask);
//         moveState.FollowUpState = moveState;
//         return new MonsterMoveStateMachine(new _003C_003Ez__ReadOnlySingleElementList<MonsterState>(moveState), moveState);
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await PowerCmd.Apply<BattlewornDummyTimeLimitPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, null, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("hurt");
//         AnimState animState3 = new AnimState("die");
//         AnimState nextState = new AnimState("die_loop", isLooping: true);
//         animState2.NextState = animState;
//         animState3.NextState = nextState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Idle", animState);
//         creatureAnimator.AddAnyState("Dead", animState3);
//         creatureAnimator.AddAnyState("Hit", animState2);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BattleFriendV2;

impl Hooks<CreatureId> for BattleFriendV2 {}

impl MonsterBehavior for BattleFriendV2 {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
