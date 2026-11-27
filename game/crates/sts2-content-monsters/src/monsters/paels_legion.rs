// PORT-STATUS: done
//! `PaelsLegion` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/PaelsLegion.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, IsHealthBarVisible, SetupSkins, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class PaelsLegion : MonsterModel
// {
//     public const string blockTrigger = "BlockTrigger";
//     public const string sleepTrigger = "SleepTrigger";
//     public const string wakeUpTrigger = "WakeUpTrigger";
//     public override int MinInitialHp => 9999;
//     public override int MaxInitialHp => 9999;
//     public override bool IsHealthBarVisible => false;
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         string skinName = ((!IsMutable) ? MegaCrit.Sts2.Core.Models.Relics.PaelsLegion.SkinOptions[0] : Creature.PetOwner.GetRelic<MegaCrit.Sts2.Core.Models.Relics.PaelsLegion>().Skin);
//         MegaSkeletonDataResource data = skeleton.GetData();
//         skeleton.SetSkin(data.FindSkin(skinName));
//         skeleton.SetSlotsToSetupPose();
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         MoveState moveState = new MoveState("NOTHING_MOVE", (IReadOnlyList<Creature> _) => Task.CompletedTask);
//         moveState.FollowUpState = moveState;
//         return new MonsterMoveStateMachine(new _003C_003Ez__ReadOnlySingleElementList<MonsterState>(moveState), moveState);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("block");
//         AnimState nextState = new AnimState("block_loop");
//         AnimState state = new AnimState("sleep");
//         AnimState state2 = new AnimState("wake_up")
//         {
//             NextState = animState
//         };
//         animState2.NextState = nextState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Idle", animState);
//         creatureAnimator.AddAnyState("BlockTrigger", animState2);
//         creatureAnimator.AddAnyState("SleepTrigger", state);
//         creatureAnimator.AddAnyState("WakeUpTrigger", state2);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: `PetOwner.GetRelic` only picks the pet's skin (display).

pub struct PaelsLegion;

impl Hooks<CreatureId> for PaelsLegion {}

impl MonsterBehavior for PaelsLegion {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let nothing = b.mv("NOTHING_MOVE", nothing_move, vec![]);
            b.follow(nothing, nothing);
            b.initial(nothing);
        })
    }
}

fn nothing_move(_cx: &mut Cx, _me: CreatureId, _targets: &[CreatureId]) -> R {
    Ok(())
}
