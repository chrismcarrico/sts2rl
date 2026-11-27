// PORT-STATUS: done
//! `EyeWithTeeth` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/EyeWithTeeth.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, ShouldDisappearFromDoom, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class EyeWithTeeth : MonsterModel
// {
//     private const int _distractAmount = 3;
//     public override int MinInitialHp => 6;
//     public override int MaxInitialHp => MinInitialHp;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Magic;
//     public override bool ShouldDisappearFromDoom => false;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<IllusionPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("DISTRACT_MOVE", DistractMove, new StatusIntent(3));
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task DistractMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(AttackSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Attack", 0.7f);
//         VfxCmd.PlayOnCreatureCenters(targets, "vfx/vfx_attack_slash");
//         await CardPileCmd.AddToCombatAndPreview<Dazed>(targets, PileType.Discard, 3, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("attack");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Attack", animState2);
//         creatureAnimator.AddAnyState("Dead", state, () => !CombatState.GetTeammatesOf(Creature).Any((Creature t) => t != null && t.IsPrimaryEnemy && t.IsAlive));
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_misc::add_to_combat_and_preview_targets;

pub struct EyeWithTeeth;

/// `_distractAmount`
const DISTRACT_AMOUNT: i32 = 3;

// MP-OK: `GetTeammatesOf(Creature)` in the animator's Dead condition: enemy side, animation only.
impl Hooks<CreatureId> for EyeWithTeeth {}

impl MonsterBehavior for EyeWithTeeth {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let distract = b.mv("DISTRACT_MOVE", distract_move, vec![Intent::Status(DISTRACT_AMOUNT.into())]);
            b.follow(distract, distract);
            b.initial(distract);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::IllusionPower, me, Dec::ONE, Some(me), None)?;
        Ok(())
    }

    fn should_disappear_from_doom(&self) -> bool {
        false
    }
}

fn distract_move(cx: &mut Cx, _me: CreatureId, targets: &[CreatureId]) -> R {
    // MP: `AddToCombatAndPreview<..>(targets, ...)`: every targeted player gets the cards.
    add_to_combat_and_preview_targets(cx, targets, CardId::Dazed, PileType::Discard, DISTRACT_AMOUNT)?;
    Ok(())
}
