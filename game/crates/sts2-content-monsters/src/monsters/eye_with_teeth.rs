// PORT-STATUS: stub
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

pub struct EyeWithTeeth;

impl Hooks<CreatureId> for EyeWithTeeth {}

impl MonsterBehavior for EyeWithTeeth {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
