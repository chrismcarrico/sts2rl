// PORT-STATUS: done
//! `Byrdpip` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Byrdpip.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, IsHealthBarVisible, SetupSkins, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Byrdpip : MonsterModel
// {
//     public override int MinInitialHp => 9999;
//     public override int MaxInitialHp => 9999;
//     public override bool IsHealthBarVisible => false;
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         string skinName = ((!IsMutable) ? MegaCrit.Sts2.Core.Models.Relics.Byrdpip.SkinOptions[0] : Creature.PetOwner.GetRelic<MegaCrit.Sts2.Core.Models.Relics.Byrdpip>().Skin);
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
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: `PetOwner.GetRelic` only picks the pet's skin (display).

pub struct Byrdpip;

impl Hooks<CreatureId> for Byrdpip {}

impl MonsterBehavior for Byrdpip {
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
